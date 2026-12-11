//! Passerelle WebSocket : un navigateur ne sait pas ouvrir de connexion TCP, la version web du jeu
//! rejoint donc les parties a travers l'annuaire. Le navigateur ouvre un WebSocket sur
//! `/api/relay/ws?to=<adresse>` ; l'annuaire ouvre la connexion vers la partie et fait passer les
//! octets tels quels, dans les deux sens (messages WebSocket binaires).
//!
//! Ce n'est pas un proxy ouvert : on ne joint que les salles du relais et les parties de l'annuaire.
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Query, State, WebSocketUpgrade};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::Etat;

#[derive(Deserialize)]
pub struct Vers {
    /// L'adresse que le jeu aurait composee : « hote:port » ou « relais#salle ».
    to: String,
}

/// Ou se connecter pour cette adresse, et la ligne a dire d'abord (pour une salle du relais).
fn cible(etat: &Etat, vers: &str) -> Option<(SocketAddr, Option<String>)> {
    match vers.split_once('#') {
        Some((_, salle)) => {
            let local = etat.relais_local?;
            etat.relais.possede(vers).then(|| (local, Some(format!("JOIN {salle}\n"))))
        }
        None => etat.annuaire.annoncee(vers).then(|| vers.parse().ok()).flatten().map(|a| (a, None)),
    }
}

/// GET /api/relay/ws?to=... : ouvre le WebSocket vers une partie.
pub async fn ouvrir(State(etat): State<Arc<Etat>>, Query(q): Query<Vers>, ws: WebSocketUpgrade) -> Response {
    let Some((adresse, bonjour)) = cible(&etat, q.to.trim()) else {
        return (StatusCode::NOT_FOUND, "cette partie n'est pas dans l'annuaire").into_response();
    };
    ws.max_message_size(1 << 20).on_upgrade(move |socket| async move {
        let Ok(Ok(mut tcp)) = tokio::time::timeout(Duration::from_secs(8), TcpStream::connect(adresse)).await else { return };
        let _ = tcp.set_nodelay(true);
        if let Some(bonjour) = bonjour {
            let mut reponse = [0u8; 3];
            let dit = async {
                tcp.write_all(bonjour.as_bytes()).await?;
                tcp.read_exact(&mut reponse).await
            };
            if !matches!(tokio::time::timeout(Duration::from_secs(15), dit).await, Ok(Ok(_))) || &reponse != b"OK\n" {
                return;
            }
        }
        relier(socket, tcp).await;
    })
}

async fn relier(mut socket: WebSocket, tcp: TcpStream) {
    let (mut lire, mut ecrire) = tcp.into_split();
    let mut tampon = vec![0u8; 32 * 1024];
    loop {
        tokio::select! {
            msg = socket.recv() => match msg {
                Some(Ok(Message::Binary(octets))) => {
                    if ecrire.write_all(&octets).await.is_err() {
                        break;
                    }
                }
                Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                Some(Ok(_)) => {}
            },
            n = lire.read(&mut tampon) => match n {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if socket.send(Message::Binary(tampon[..n].to_vec().into())).await.is_err() {
                        break;
                    }
                }
            },
        }
    }
}
