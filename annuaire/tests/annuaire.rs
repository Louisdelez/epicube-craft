//! Essais de bout en bout : un annuaire sur 127.0.0.1, un faux Epicube Hub qui donne les listes
//! d'amis, des jetons signes par une cle d'essai (celle que l'annuaire recoit dans sa `Config` ; la
//! verification de production, elle, n'est pas touchee).
use std::collections::HashMap;
use std::io::Read as _;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// Cle privee d'essai du service de comptes.
const SECRET: [u8; 32] = [42; 32];

struct Compte {
    id: String,
    jeton: String,
}

fn compte(nom: &str) -> Compte {
    let id = shared::account::parse_id(&uuid::Uuid::new_v4().to_string()).unwrap();
    let claims = shared::account::Claims { id, name: nom.into(), key: shared::account::public_of(&[1; 32]), expires: shared::account::now() + 3600 };
    Compte { id: shared::account::format_id(&id), jeton: shared::account::issue(&SECRET, &claims) }
}

/// Le compte qui relit ce que les joueurs signalent.
fn modo() -> Compte {
    let claims = shared::account::Claims { id: [77; 16], name: "Modo".into(), key: shared::account::public_of(&[1; 32]), expires: shared::account::now() + 3600 };
    Compte { id: shared::account::format_id(&[77; 16]), jeton: shared::account::issue(&SECRET, &claims) }
}

type Liens = Arc<Mutex<HashMap<String, Vec<String>>>>;

/// Un faux Epicube Hub : GET /api/friends, la liste d'amis du compte dont le jeton est presente.
async fn faux_hub(liens: Liens) -> String {
    let ecoute = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let adresse = ecoute.local_addr().unwrap();
    let app = Router::new().route(
        "/api/friends",
        get(move |entetes: HeaderMap| {
            let liens = liens.clone();
            async move {
                let jeton = entetes.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer ")).unwrap_or_default();
                let Ok(c) = shared::account::verify(jeton, &shared::account::public_of(&SECRET), None) else {
                    return Err(axum::http::StatusCode::UNAUTHORIZED);
                };
                let id = shared::account::format_id(&c.id);
                let amis: Vec<Value> = liens.lock().unwrap().get(&id).cloned().unwrap_or_default().into_iter().map(|a| json!({ "id": a, "username": "?" })).collect();
                Ok(Json(json!({ "friends": amis, "received": [], "sent": [] })))
            }
        }),
    );
    tokio::spawn(async move { axum::serve(ecoute, app).await.unwrap() });
    format!("http://{adresse}")
}

struct Banc {
    base: String,
    relais: SocketAddr,
    liens: Liens,
    donnees: PathBuf,
}

impl Banc {
    fn amis(&self, a: &Compte, b: &Compte) {
        let mut l = self.liens.lock().unwrap();
        l.entry(a.id.clone()).or_default().push(b.id.clone());
        l.entry(b.id.clone()).or_default().push(a.id.clone());
    }
}

fn dossier() -> PathBuf {
    std::env::temp_dir().join(format!("annuaire-essai-{}", uuid::Uuid::new_v4().simple()))
}

async fn lancer_dans(donnees: PathBuf, expiration: Duration, hub: Option<String>) -> Banc {
    let liens: Liens = Arc::default();
    let hub = match hub {
        Some(h) => h,
        None => faux_hub(liens.clone()).await,
    };
    let http = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let relais = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let (base, adresse_relais) = (format!("http://{}", http.local_addr().unwrap()), relais.local_addr().unwrap());
    let mut config = annuaire::Config::new(donnees.clone(), shared::account::public_of(&SECRET), hub);
    config.relais_public = Some(adresse_relais.to_string());
    config.expiration = expiration;
    // Les amis sont redemandes a chaque fois : un essai voit tout de suite un changement.
    config.cache_amis = Duration::ZERO;
    config.moderateurs = vec![modo().id];
    tokio::spawn(annuaire::servir(config, http, Some(relais)));
    Banc { base, relais: adresse_relais, liens, donnees }
}

async fn lancer() -> Banc {
    lancer_dans(dossier(), Duration::from_secs(80), None).await
}

/// Une requete HTTP : (code, corps JSON).
async fn appel(methode: &str, url: String, jeton: Option<&str>, corps: Option<Value>) -> (u16, Value) {
    let (methode, jeton) = (methode.to_string(), jeton.map(str::to_string));
    tokio::task::spawn_blocking(move || {
        let mut r = ureq::request(&methode, &url);
        if let Some(j) = jeton {
            r = r.set("Authorization", &format!("Bearer {j}"));
        }
        let sortie = match corps {
            Some(c) => r.send_json(c),
            None => r.call(),
        };
        match sortie {
            Ok(rep) => (rep.status(), rep.into_json().unwrap_or(Value::Null)),
            Err(ureq::Error::Status(code, rep)) => (code, rep.into_json().unwrap_or(Value::Null)),
            Err(e) => panic!("{url} : {e}"),
        }
    })
    .await
    .unwrap()
}

fn annonce(port: u16, prive: bool) -> Value {
    json!({ "name": "Ma partie", "mode": "survie", "mode_name": "Survie", "tags": ["pvp"], "players": 1, "max_players": 8,
            "protocol": 7, "version": "0.19", "port": port, "private": prive, "host_name": "Hote", "secret": "" })
}

/// Un faux serveur de jeu : un port ouvert que l'annuaire peut joindre.
async fn serveur_de_jeu() -> (TcpListener, u16) {
    let l = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    (l, port)
}

fn servers(b: &Banc) -> String {
    format!("{}/api/games/epicube-craft/servers", b.base)
}

/// Annonce une partie privee ou publique pour cet hote : (identifiant, secret).
async fn heberger(b: &Banc, hote: &Compte, port: u16, prive: bool) -> (String, String) {
    let (code, v) = appel("POST", servers(b), Some(&hote.jeton), Some(annonce(port, prive))).await;
    assert_eq!(code, 200, "{v}");
    (v["id"].as_str().unwrap().to_string(), v["secret"].as_str().unwrap().to_string())
}

async fn liste(b: &Banc, qui: Option<&Compte>) -> Vec<Value> {
    let (code, v) = appel("GET", format!("{}?protocol=7", servers(b)), qui.map(|c| c.jeton.as_str()), None).await;
    assert_eq!(code, 200);
    v.as_array().unwrap().clone()
}

#[tokio::test]
async fn sante() {
    let b = lancer().await;
    let r = tokio::task::spawn_blocking(move || ureq::get(&format!("{}/api/health", b.base)).call().unwrap().into_string().unwrap()).await.unwrap();
    assert_eq!(r, "ok");
}

#[tokio::test]
async fn annonce_liste_nouvelles_puis_expiration() {
    // Huit secondes sans nouvelles : sous Windows, essayer un port ferme prend a lui seul deux secondes.
    let b = lancer_dans(dossier(), Duration::from_secs(8), None).await;
    let (_jeu, port) = serveur_de_jeu().await;
    let (code, v) = appel("POST", servers(&b), None, Some(annonce(port, false))).await;
    assert_eq!(code, 200, "{v}");
    assert_eq!(v["reachable"], true);
    assert_eq!(v["address"], format!("127.0.0.1:{port}"));
    assert_eq!(v["relay"], b.relais.to_string());
    assert_eq!(v["allowed"], json!([]));
    let (id, secret) = (v["id"].as_str().unwrap().to_string(), v["secret"].as_str().unwrap().to_string());

    // Une partie injoignable (port ferme) n'est pas listee.
    let ferme = { TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port() };
    let (code, v) = appel("POST", servers(&b), None, Some(annonce(ferme, false))).await;
    assert_eq!((code, v["reachable"].clone()), (200, json!(false)));

    let l = liste(&b, None).await;
    assert_eq!(l.len(), 1);
    assert_eq!(l[0]["id"], id.as_str());
    assert_eq!(l[0]["address"], format!("127.0.0.1:{port}"));
    assert_eq!((l[0]["private"].clone(), l[0]["admitted"].clone()), (json!(false), json!(true)));
    assert!(liste_filtree(&b, "q=surv").await == 1 && liste_filtree(&b, "mode=uhc").await == 0 && liste_filtree(&b, "protocol=8").await == 0);

    // Des nouvelles : 200 avec le bon secret, 404 sinon.
    let mut nouvelles = annonce(port, false);
    nouvelles["players"] = json!(3);
    nouvelles["secret"] = json!(secret);
    let (code, _) = appel("PUT", format!("{}/{id}", servers(&b)), None, Some(nouvelles.clone())).await;
    assert_eq!(code, 200);
    assert_eq!(liste(&b, None).await[0]["players"], 3);
    let mut faux = nouvelles.clone();
    faux["secret"] = json!("autre");
    assert_eq!(appel("PUT", format!("{}/{id}", servers(&b)), None, Some(faux)).await.0, 404);

    // Sans nouvelles, la partie quitte l'annuaire ; ses nouvelles suivantes recoivent 404.
    tokio::time::sleep(Duration::from_millis(8300)).await;
    assert!(liste(&b, None).await.is_empty());
    assert_eq!(appel("PUT", format!("{}/{id}", servers(&b)), None, Some(nouvelles)).await.0, 404);
}

async fn liste_filtree(b: &Banc, filtre: &str) -> usize {
    appel("GET", format!("{}?{filtre}", servers(b)), None, None).await.1.as_array().unwrap().len()
}

#[tokio::test]
async fn retrait() {
    let b = lancer().await;
    let (_jeu, port) = serveur_de_jeu().await;
    let (code, v) = appel("POST", servers(&b), None, Some(annonce(port, false))).await;
    assert_eq!(code, 200);
    let (id, secret) = (v["id"].as_str().unwrap(), v["secret"].as_str().unwrap());
    appel("DELETE", format!("{}/{id}?secret=mauvais", servers(&b)), None, None).await;
    assert_eq!(liste(&b, None).await.len(), 1);
    appel("DELETE", format!("{}/{id}?secret={secret}", servers(&b)), None, None).await;
    assert!(liste(&b, None).await.is_empty());
}

#[tokio::test]
async fn partie_privee_visible_des_seuls_amis() {
    let b = lancer().await;
    let (hote, ami, inconnu) = (compte("Hote"), compte("Ami"), compte("Inconnu"));
    b.amis(&hote, &ami);
    let (_jeu, port) = serveur_de_jeu().await;
    heberger(&b, &hote, port, true).await;

    assert!(liste(&b, None).await.is_empty(), "sans compte");
    assert!(liste(&b, Some(&inconnu)).await.is_empty(), "pas ami de l'hote");
    let vue = liste(&b, Some(&ami)).await;
    assert_eq!(vue.len(), 1);
    assert_eq!((vue[0]["private"].clone(), vue[0]["friend"].clone(), vue[0]["admitted"].clone()), (json!(true), json!(true), json!(false)));
    assert_eq!(vue[0]["address"], "", "la voir ne suffit pas pour entrer");
    let vue = liste(&b, Some(&hote)).await;
    assert_eq!((vue[0]["admitted"].clone(), vue[0]["address"].clone()), (json!(true), json!(format!("127.0.0.1:{port}"))));
}

#[tokio::test]
async fn demande_acceptee_par_l_hote() {
    let b = lancer().await;
    let (hote, ami, inconnu) = (compte("Hote"), compte("Ami"), compte("Inconnu"));
    b.amis(&hote, &ami);
    let (_jeu, port) = serveur_de_jeu().await;
    let (partie, secret) = heberger(&b, &hote, port, true).await;
    let demandes = format!("{}/api/parties/requests", b.base);

    // Un inconnu ne peut pas demander ; l'hote non plus (c'est sa partie).
    let (code, v) = appel("POST", demandes.clone(), Some(&inconnu.jeton), Some(json!({ "server": partie }))).await;
    assert_eq!(code, 403, "{v}");
    assert_eq!(appel("POST", demandes.clone(), Some(&hote.jeton), Some(json!({ "server": partie }))).await.0, 400);
    assert_eq!(appel("POST", demandes.clone(), None, Some(json!({ "server": partie }))).await.0, 401);

    let (code, v) = appel("POST", demandes.clone(), Some(&ami.jeton), Some(json!({ "server": partie }))).await;
    assert_eq!(code, 200, "{v}");
    let demande = v["id"].as_str().unwrap().to_string();
    // Redemander rend la meme demande.
    assert_eq!(appel("POST", demandes.clone(), Some(&ami.jeton), Some(json!({ "server": partie }))).await.1["id"], demande.as_str());

    let boite = format!("{}/api/parties/inbox", b.base);
    let (_, v) = appel("GET", boite.clone(), Some(&hote.jeton), None).await;
    assert_eq!(v["requests"].as_array().unwrap().len(), 1, "{v}");
    let r = &v["requests"][0];
    assert_eq!((r["id"].as_str(), r["from"].as_str(), r["username"].as_str(), r["server"].as_str()), (Some(demande.as_str()), Some(ami.id.as_str()), Some("Ami"), Some(partie.as_str())));

    // Seul l'hote repond a la demande.
    let repondre = format!("{demandes}/{demande}/answer");
    assert_eq!(appel("POST", repondre.clone(), Some(&ami.jeton), Some(json!({ "accept": true }))).await.0, 404);
    assert_eq!(appel("POST", repondre.clone(), Some(&hote.jeton), Some(json!({ "accept": true }))).await.0, 200);

    let (_, v) = appel("GET", boite.clone(), Some(&ami.jeton), None).await;
    let a = &v["accepted"][0];
    assert_eq!((a["id"].as_str(), a["kind"].as_str(), a["server"].as_str()), (Some(demande.as_str()), Some("request"), Some(partie.as_str())), "{v}");
    assert_eq!(a["address"], format!("127.0.0.1:{port}"));
    assert!(appel("GET", boite, Some(&hote.jeton), None).await.1["requests"].as_array().unwrap().is_empty());

    // Le serveur de la partie l'apprend a ses prochaines nouvelles.
    let mut nouvelles = annonce(port, true);
    nouvelles["secret"] = json!(secret);
    let (code, v) = appel("PUT", format!("{}/{partie}", servers(&b)), Some(&hote.jeton), Some(nouvelles)).await;
    assert_eq!(code, 200);
    assert_eq!(v["allowed"], json!([ami.id]));
    // Et l'ami voit maintenant l'adresse dans la liste.
    let vue = liste(&b, Some(&ami)).await;
    assert_eq!((vue[0]["admitted"].clone(), vue[0]["address"].clone()), (json!(true), json!(format!("127.0.0.1:{port}"))));
}

#[tokio::test]
async fn invitation_refusee() {
    let b = lancer().await;
    let (hote, ami, inconnu) = (compte("Hote"), compte("Ami"), compte("Inconnu"));
    b.amis(&hote, &ami);
    let (_jeu, port) = serveur_de_jeu().await;
    let (partie, secret) = heberger(&b, &hote, port, true).await;
    let invitations = format!("{}/api/parties/invitations", b.base);

    // On n'invite que ses amis, et seul l'hote invite.
    assert_eq!(appel("POST", invitations.clone(), Some(&hote.jeton), Some(json!({ "to": inconnu.id, "server": partie }))).await.0, 403);
    assert_eq!(appel("POST", invitations.clone(), Some(&ami.jeton), Some(json!({ "to": hote.id, "server": partie }))).await.0, 403);

    let (code, v) = appel("POST", invitations.clone(), Some(&hote.jeton), Some(json!({ "to": ami.id, "server": partie }))).await;
    assert_eq!(code, 200, "{v}");
    let invitation = v["id"].as_str().unwrap().to_string();

    let boite = format!("{}/api/parties/inbox", b.base);
    let (_, v) = appel("GET", boite.clone(), Some(&ami.jeton), None).await;
    let i = &v["invitations"][0];
    assert_eq!((i["id"].as_str(), i["host"].as_str(), i["host_name"].as_str(), i["name"].as_str(), i["mode_name"].as_str()), (Some(invitation.as_str()), Some(hote.id.as_str()), Some("Hote"), Some("Ma partie"), Some("Survie")), "{v}");
    assert!(appel("GET", boite.clone(), Some(&inconnu.jeton), None).await.1["invitations"].as_array().unwrap().is_empty());

    let repondre = format!("{invitations}/{invitation}/answer");
    assert_eq!(appel("POST", repondre.clone(), Some(&hote.jeton), Some(json!({ "accept": true }))).await.0, 404, "seul l'invite repond");
    assert_eq!(appel("POST", repondre.clone(), Some(&ami.jeton), Some(json!({ "accept": false }))).await.0, 200);
    assert_eq!(appel("POST", repondre, Some(&ami.jeton), Some(json!({ "accept": true }))).await.0, 404, "deja repondu");

    let (_, v) = appel("GET", boite, Some(&ami.jeton), None).await;
    assert!(v["invitations"].as_array().unwrap().is_empty() && v["accepted"].as_array().unwrap().is_empty(), "{v}");
    let mut nouvelles = annonce(port, true);
    nouvelles["secret"] = json!(secret);
    let (_, v) = appel("PUT", format!("{}/{partie}", servers(&b)), Some(&hote.jeton), Some(nouvelles)).await;
    assert_eq!(v["allowed"], json!([]));
}

#[tokio::test]
async fn partie_publique_sans_demande() {
    let b = lancer().await;
    let (hote, ami) = (compte("Hote"), compte("Ami"));
    b.amis(&hote, &ami);
    let (_jeu, port) = serveur_de_jeu().await;
    let (partie, _) = heberger(&b, &hote, port, false).await;
    let (code, _) = appel("POST", format!("{}/api/parties/requests", b.base), Some(&ami.jeton), Some(json!({ "server": partie }))).await;
    assert_eq!(code, 400);
}

#[tokio::test]
async fn hub_injoignable_on_refuse_le_prive_mais_le_public_marche() {
    let ferme = { TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap() };
    let b = lancer_dans(dossier(), Duration::from_secs(80), Some(format!("http://{ferme}"))).await;
    let (hote, ami) = (compte("Hote"), compte("Ami"));
    let (_jeu1, port1) = serveur_de_jeu().await;
    let (_jeu2, port2) = serveur_de_jeu().await;
    let (prive, _) = heberger(&b, &hote, port1, true).await;
    heberger(&b, &hote, port2, false).await;
    let vue = liste(&b, Some(&ami)).await;
    assert_eq!(vue.len(), 1);
    assert_eq!(vue[0]["private"], false);
    assert_eq!(appel("POST", format!("{}/api/parties/requests", b.base), Some(&ami.jeton), Some(json!({ "server": prive }))).await.0, 503);
}

/// Lit une ligne sur une connexion du relais.
async fn ligne(r: &mut BufReader<TcpStream>) -> String {
    let mut t = String::new();
    tokio::time::timeout(Duration::from_secs(5), r.read_line(&mut t)).await.unwrap().unwrap();
    t
}

/// Le cote hote : ouvre la salle, attend un joueur, ouvre sa connexion de donnees.
async fn hote_du_relais(relais: SocketAddr, salle: &str) -> BufReader<TcpStream> {
    let mut controle = BufReader::new(TcpStream::connect(relais).await.unwrap());
    controle.get_mut().write_all(format!("HOST {salle} secretdelasalle\n").as_bytes()).await.unwrap();
    assert_eq!(ligne(&mut controle).await, "OK\n");
    controle
}

async fn accueillir(relais: SocketAddr, salle: &str, controle: &mut BufReader<TcpStream>) -> TcpStream {
    let conn = ligne(controle).await;
    let numero = conn.trim().strip_prefix("CONN ").expect("CONN attendu").to_string();
    let mut donnees = TcpStream::connect(relais).await.unwrap();
    donnees.write_all(format!("DATA {salle} {numero}\n").as_bytes()).await.unwrap();
    donnees
}

#[tokio::test]
async fn relais_relie_un_joueur_a_l_hote() {
    let b = lancer().await;
    let salle = "salle0123456789";
    let mut controle = hote_du_relais(b.relais, salle).await;

    // La partie s'annonce a l'adresse du relais : elle est rejoignable sans etre joignable.
    let mut a = annonce(1, false);
    a["relay"] = json!(format!("{}#{salle}", b.relais));
    let (code, v) = appel("POST", servers(&b), None, Some(a)).await;
    assert_eq!((code, v["reachable"].clone(), v["address"].clone()), (200, json!(true), json!(format!("{}#{salle}", b.relais))));
    assert_eq!(liste(&b, None).await[0]["address"], format!("{}#{salle}", b.relais));

    let joueur = tokio::spawn(async move {
        let mut j = TcpStream::connect(b.relais).await.unwrap();
        j.write_all(format!("JOIN {salle}\n").as_bytes()).await.unwrap();
        let mut ok = [0u8; 3];
        j.read_exact(&mut ok).await.unwrap();
        assert_eq!(&ok, b"OK\n");
        j.write_all(b"bonjour").await.unwrap();
        let mut rep = [0u8; 6];
        j.read_exact(&mut rep).await.unwrap();
        assert_eq!(&rep, b"salut!");
    });
    let mut donnees = accueillir(b.relais, salle, &mut controle).await;
    let mut recu = [0u8; 7];
    tokio::time::timeout(Duration::from_secs(5), donnees.read_exact(&mut recu)).await.unwrap().unwrap();
    assert_eq!(&recu, b"bonjour");
    donnees.write_all(b"salut!").await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), joueur).await.unwrap().unwrap();

    // Une salle inconnue ne relie personne.
    let mut perdu = TcpStream::connect(b.relais).await.unwrap();
    perdu.write_all(b"JOIN inconnue0000\n").await.unwrap();
    let mut rien = Vec::new();
    let lu = tokio::time::timeout(Duration::from_secs(5), perdu.read_to_end(&mut rien)).await.unwrap().unwrap();
    assert_eq!(lu, 0);
}

#[tokio::test]
async fn passerelle_web_vers_une_salle_du_relais() {
    let b = lancer().await;
    let salle = "webweb0123456789";
    let mut controle = hote_du_relais(b.relais, salle).await;
    let url = format!("{}/api/relay/ws?to={}%23{salle}", b.base.replacen("http", "ws", 1), b.relais);
    let navigateur = tokio::spawn(async move {
        let (mut ws, _) = tokio_tungstenite::connect_async(url).await.unwrap();
        ws.send(tokio_tungstenite::tungstenite::Message::Binary(b"depuis le web".to_vec().into())).await.unwrap();
        loop {
            match ws.next().await.unwrap().unwrap() {
                tokio_tungstenite::tungstenite::Message::Binary(o) => {
                    assert_eq!(&o[..], b"vers le web");
                    break;
                }
                _ => continue,
            }
        }
    });
    let mut donnees = accueillir(b.relais, salle, &mut controle).await;
    let mut recu = [0u8; 13];
    tokio::time::timeout(Duration::from_secs(5), donnees.read_exact(&mut recu)).await.unwrap().unwrap();
    assert_eq!(&recu, b"depuis le web");
    donnees.write_all(b"vers le web").await.unwrap();
    tokio::time::timeout(Duration::from_secs(5), navigateur).await.unwrap().unwrap();

    // Une adresse qui n'est ni une salle du relais ni une partie de l'annuaire est refusee.
    let refus = tokio_tungstenite::connect_async(format!("{}/api/relay/ws?to=1.2.3.4:25600", b.base.replacen("http", "ws", 1))).await;
    assert!(refus.is_err());
}

fn png(cote: u32) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend(cote.to_be_bytes());
    png.extend(cote.to_be_bytes());
    png.extend([8, 6, 0, 0, 0, 0, 0, 0, 0, 0]);
    png
}

async fn publier(b: &Banc, jeton: Option<&str>, nom: &str, image: Vec<u8>) -> (u16, Value) {
    let (url, jeton) = (format!("{}/api/skins?name={nom}", b.base), jeton.map(str::to_string));
    tokio::task::spawn_blocking(move || {
        let mut r = ureq::post(&url).set("Content-Type", "image/png");
        if let Some(j) = jeton {
            r = r.set("Authorization", &format!("Bearer {j}"));
        }
        match r.send_bytes(&image) {
            Ok(rep) => (rep.status(), rep.into_json().unwrap_or(Value::Null)),
            Err(ureq::Error::Status(code, rep)) => (code, rep.into_json().unwrap_or(Value::Null)),
            // Un corps trop gros peut etre coupe avant la fin de l'envoi.
            Err(_) => (0, Value::Null),
        }
    })
    .await
    // Sur Mac, ureq panique quand le serveur a deja ferme : la meme coupure.
    .unwrap_or((0, Value::Null))
}

#[tokio::test]
async fn skins_publies_listes_et_gardes() {
    let b = lancer().await;
    let auteur = compte("Peintre");
    assert_eq!(publier(&b, None, "Sans compte", png(128)).await.0, 401);
    assert_eq!(publier(&b, Some(&auteur.jeton), "Trop petit", png(32)).await.0, 400);
    let mut lourd = png(128);
    lourd.resize(300 << 10, 0);
    assert_ne!(publier(&b, Some(&auteur.jeton), "Trop lourd", lourd).await.0, 200);

    let (code, v) = publier(&b, Some(&auteur.jeton), "Chevalier", png(128)).await;
    assert_eq!(code, 200, "{v}");
    let grand = v["id"].as_str().unwrap().to_string();
    let (code, v) = publier(&b, Some(&auteur.jeton), "Ancien", png(64)).await;
    assert_eq!(code, 200);
    let petit = v["id"].as_str().unwrap().to_string();

    let (_, v) = appel("GET", format!("{}/api/skins", b.base), None, None).await;
    assert_eq!((v["total"].clone(), v["pages"].clone()), (json!(2), json!(1)));
    assert_eq!(v["skins"][0]["id"], petit.as_str(), "les plus recents d'abord");
    assert_eq!((v["skins"][1]["name"].as_str(), v["skins"][1]["author"].as_str(), v["skins"][1]["owner"].as_str()), (Some("Chevalier"), Some("Peintre"), Some(auteur.id.as_str())));
    assert_eq!(appel("GET", format!("{}/api/skins?q=cheva", b.base), None, None).await.1["total"], 1);
    assert_eq!(appel("GET", format!("{}/api/skins?mine={}", b.base, auteur.id), None, None).await.1["total"], 2);
    assert_eq!(appel("GET", format!("{}/api/skins/me", b.base), Some(&auteur.jeton), None).await.1["id"], auteur.id.as_str());

    let url = format!("{}/api/skins/{grand}/png", b.base);
    let image = tokio::task::spawn_blocking(move || {
        let r = ureq::get(&url).call().unwrap();
        assert_eq!(r.content_type(), "image/png");
        let mut o = Vec::new();
        r.into_reader().read_to_end(&mut o).unwrap();
        o
    })
    .await
    .unwrap();
    assert_eq!(image, png(128));

    // Seul l'auteur retire son skin.
    assert_eq!(appel("DELETE", format!("{}/api/skins/{petit}", b.base), Some(&compte("Autre").jeton), None).await.0, 404);
    assert_eq!(appel("DELETE", format!("{}/api/skins/{petit}", b.base), Some(&auteur.jeton), None).await.0, 200);
    assert_eq!(appel("GET", format!("{}/api/skins/{petit}/png", b.base), None, None).await.0, 404);

    // Un autre annuaire sur le meme dossier retrouve la bibliotheque.
    let b2 = lancer_dans(b.donnees.clone(), Duration::from_secs(80), None).await;
    let (_, v) = appel("GET", format!("{}/api/skins", b2.base), None, None).await;
    assert_eq!((v["total"].clone(), v["skins"][0]["id"].clone()), (json!(1), json!(grand)));
    let _ = std::fs::remove_dir_all(&b.donnees);
}


/// Les numeros des joueurs ne se devinent pas : deux arrivees ne portent pas des numeros voisins, et un `DATA`
/// au mauvais numero ne prend pas la connexion du joueur.
#[tokio::test]
async fn relais_numeros_imprevisibles() {
    let b = lancer().await;
    let salle = "devine0123456789";
    let mut controle = hote_du_relais(b.relais, salle).await;
    let mut numeros = Vec::new();
    for _ in 0..2 {
        let mut j = TcpStream::connect(b.relais).await.unwrap();
        j.write_all(format!("JOIN {salle}\n").as_bytes()).await.unwrap();
        let conn = ligne(&mut controle).await;
        let n: u64 = conn.trim().strip_prefix("CONN ").unwrap().parse().unwrap();
        // Un intrus essaie les numeros voisins : le joueur ne lui est pas donne.
        for essai in [n.wrapping_sub(1), n.wrapping_add(1)] {
            let mut intrus = TcpStream::connect(b.relais).await.unwrap();
            intrus.write_all(format!("DATA {salle} {essai}\n").as_bytes()).await.unwrap();
        }
        let mut donnees = TcpStream::connect(b.relais).await.unwrap();
        donnees.write_all(format!("DATA {salle} {n}\n").as_bytes()).await.unwrap();
        let mut ok = [0u8; 3];
        tokio::time::timeout(Duration::from_secs(5), j.read_exact(&mut ok)).await.unwrap().unwrap();
        assert_eq!(&ok, b"OK\n");
        j.write_all(b"x").await.unwrap();
        let mut recu = [0u8; 1];
        tokio::time::timeout(Duration::from_secs(5), donnees.read_exact(&mut recu)).await.unwrap().unwrap();
        numeros.push(n);
    }
    assert!(numeros[0].abs_diff(numeros[1]) > 1_000_000, "{numeros:?}");
}

/// Une ligne demesuree de l'hote ferme sa salle, sans etre gardee en memoire.
#[tokio::test]
async fn relais_ligne_sans_fin_ferme_la_salle() {
    let b = lancer().await;
    let mut controle = hote_du_relais(b.relais, "longue0123456789").await;
    let bloc = vec![b'a'; 64 * 1024];
    let mut ecrit = 0usize;
    // Le relais coupe des 201 octets sans fin de ligne : l'ecriture finit par echouer.
    while ecrit < 64 * 1024 * 1024 {
        if controle.get_mut().write_all(&bloc).await.is_err() {
            break;
        }
        ecrit += bloc.len();
    }
    assert!(ecrit < 64 * 1024 * 1024, "le relais a tout accepte");
}

/// La bibliotheque mondiale : on publie, on cherche, on commente ; chacun ne touche qu'a ce qui est a lui ; tout survit a un arret.
#[tokio::test(flavor = "multi_thread")]
async fn la_bibliotheque_de_schemas() {
    use shared::ateliers as at;
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-schemas-{}", uuid::Uuid::new_v4().simple()));
    let b = lancer_dans(dir.clone(), Duration::from_secs(80), None).await;
    let (lea, tom) = (compte("Léa"), compte("Tom"));
    let url = |s: &str| format!("{}/api/schemas{s}", b.base);
    let n = shared::departs::departs().len() as u64;
    let (code, p) = appel("GET", url(""), None, None).await;
    assert_eq!((code, p["total"].as_u64(), p["fiches"][0]["auteur"].as_str()), (200, Some(n), Some("EpicubeCraft")));
    let mut o = shared::departs::departs()[4].ouvrage.clone();
    let publier = |o: &shared::science::ouvrage::Ouvrage, texte: &str| json!({ "ouvrage": shared::account::en_texte(&o.ecrire()), "genre": 1, "categorie": 5, "description": texte, "de": 5 });
    // Sans compte, abime, sans nom : refuse.
    o.nom = "Été en charrette".into();
    assert_eq!(appel("POST", url(""), None, Some(publier(&o, ""))).await.0, 401);
    assert_eq!(appel("POST", url(""), Some(&lea.jeton), Some(json!({ "ouvrage": "AAAA" }))).await.0, 400);
    o.nom = " ".into();
    assert_eq!(appel("POST", url(""), Some(&lea.jeton), Some(publier(&o, ""))).await.0, 400);
    o.nom = "Été en charrette".into();
    let (code, r) = appel("POST", url(""), Some(&lea.jeton), Some(publier(&o, "Elle grince.\u{7}"))).await;
    assert_eq!(code, 200, "{r}");
    let id = r["id"].as_u64().unwrap();
    assert!(id > at::A_NOUS as u64);
    // On la trouve sans accent, dans sa categorie, dans « a l'aide » ; les cubes sont les memes.
    for (q, combien) in [("?q=ete%20en%20ch", 1), ("?q=l%C3%A9a", 1), ("?q=zzz", 0), ("?rayon=1", 1), ("?rayon=2", 0), ("?rayon=9&q=ete", 1), ("?par=1", 1), ("?par=5&page=1", 5), ("?page=9", 0)] {
        let (_, p) = appel("GET", url(q), None, None).await;
        assert_eq!(p["fiches"].as_array().map(Vec::len), Some(combien), "{q}");
    }
    let lu = tokio::task::spawn_blocking({ let u = url(&format!("/{id}/ouvrage")); move || { let mut v = Vec::new(); ureq::get(&u).call().unwrap().into_reader().read_to_end(&mut v).unwrap(); v } }).await.unwrap();
    assert_eq!(shared::science::ouvrage::Ouvrage::lire(&lu).map(|x| at::cle(&x)), { let mut x = o.clone(); x.ranger(); Some(at::cle(&x)) });
    // Tom : il aime, commente, a monte ; il ne peut ni retirer, ni marquer, ni relire les signalements.
    let geste = |g: &str| url(&format!("/{id}/{g}"));
    assert_eq!(appel("POST", geste("aimer"), Some(&tom.jeton), Some(json!({ "aime": true }))).await.0, 200);
    assert_eq!(appel("POST", geste("monter"), Some(&tom.jeton), Some(json!({}))).await.0, 200);
    assert_eq!(appel("POST", geste("dire"), Some(&tom.jeton), Some(json!({ "genre": 2, "texte": "Graisse l'axe." }))).await.0, 200);
    assert_eq!(appel("POST", geste("dire"), Some(&tom.jeton), Some(json!({ "texte": "  " }))).await.0, 400);
    assert_eq!(appel("POST", geste("marquer"), Some(&tom.jeton), Some(json!({ "genre": 0 }))).await.0, 403);
    assert_eq!(appel("POST", geste("blanchir"), Some(&tom.jeton), Some(json!({}))).await.0, 403);
    assert_eq!(appel("POST", geste("nimporte"), Some(&tom.jeton), Some(json!({}))).await.0, 404);
    assert_eq!(appel("DELETE", url(&format!("/{id}")), Some(&tom.jeton), None).await.0, 403);
    assert_eq!(appel("DELETE", url("/3"), Some(&modo().jeton), None).await.0, 404, "ceux du jeu restent");
    assert_eq!(appel("POST", url("/3/aimer"), Some(&tom.jeton), Some(json!({ "aime": true }))).await.0, 200);
    let (_, d) = appel("GET", url(&format!("/{id}")), Some(&lea.jeton), None).await;
    let f = &d["fiche"];
    assert_eq!((f["aiment"].as_u64(), f["montages"].as_u64(), f["propos"].as_u64(), f["mien"].as_bool(), f["description"].as_str()), (Some(1), Some(1), Some(1), Some(true), Some("Elle grince.")), "{d}");
    assert_eq!((d["propos"][0]["texte"].as_str(), d["versions"][0]["id"].as_u64()), (Some("Graisse l'axe."), Some(5)));
    // La nouvelle version garde ce qu'on en a dit, et se dit neuve.
    assert_eq!(appel("POST", url(""), Some(&lea.jeton), Some(publier(&o, "Mieux."))).await.1["id"].as_u64(), Some(id));
    // Cinq comptes la signalent : elle se cache, sauf a Lea et au moderateur, qui la blanchit.
    for k in 0..5 {
        let c = compte(&format!("Joueur{k}"));
        assert_eq!(appel("POST", geste("signaler"), Some(&c.jeton), Some(json!({ "raison": "Bof" }))).await.0, 200);
        // Deux fois du meme compte ne compte qu'une fois ; cachee, elle n'est plus la pour lui.
        assert_eq!(appel("POST", geste("signaler"), Some(&c.jeton), Some(json!({ "raison": "Bof" }))).await.0, if k < 4 { 200 } else { 404 });
        assert_eq!(appel("GET", url(&format!("/{id}")), Some(&tom.jeton), None).await.0, if k < 4 { 200 } else { 404 });
    }
    assert_eq!(appel("GET", geste("ouvrage"), Some(&tom.jeton), None).await.0, 404);
    assert_eq!(appel("GET", url(&format!("/{id}")), Some(&lea.jeton), None).await.0, 200);
    let (_, p) = appel("GET", url(&format!("?rayon={}", at::RAYON_SIGNALES)), Some(&modo().jeton), None).await;
    assert_eq!((p["moderateur"].as_bool(), p["fiches"][0]["signalements"].as_array().map(Vec::len)), (Some(true), Some(5)));
    assert_eq!(appel("POST", geste("blanchir"), Some(&modo().jeton), Some(json!({}))).await.0, 200);
    assert_eq!(appel("GET", url(&format!("/{id}")), Some(&tom.jeton), None).await.0, 200);
    // Un propos se retire par qui l'a ecrit, ou par l'auteur du schema.
    assert_eq!(appel("POST", geste("taire"), Some(&compte("Autre").jeton), Some(json!({ "n": 1 }))).await.0, 403);
    // On n'ecrit pas a la machine.
    let mut refuses = 0;
    for _ in 0..12 {
        refuses += (appel("POST", geste("dire"), Some(&tom.jeton), Some(json!({ "texte": "encore" }))).await.0 == 429) as u32;
    }
    assert!((2..=4).contains(&refuses), "{refuses}");
    // Le service redemarre : tout est la.
    let b2 = lancer_dans(dir.clone(), Duration::from_secs(80), None).await;
    let url2 = |s: &str| format!("{}/api/schemas{s}", b2.base);
    let (_, d) = appel("GET", url2(&format!("/{id}")), Some(&tom.jeton), None).await;
    assert_eq!((d["fiche"]["version"].as_u64(), d["fiche"]["jaime"].as_bool(), d["propos"][0]["texte"].as_str()), (Some(2), Some(true), Some("Graisse l'axe.")), "{d}");
    assert_eq!(appel("GET", url2("/3"), Some(&tom.jeton), None).await.1["fiche"]["jaime"].as_bool(), Some(true));
    assert_eq!(appel("POST", url2(&format!("/{id}/taire")), Some(&lea.jeton), Some(json!({ "n": 1 }))).await.0, 200);
    assert_eq!(appel("DELETE", url2(&format!("/{id}")), Some(&lea.jeton), None).await.0, 200);
    assert_eq!(appel("GET", url2(&format!("/{id}")), Some(&lea.jeton), None).await.0, 404);
    // Son numero ne sert plus jamais.
    assert_eq!(appel("POST", url2(""), Some(&lea.jeton), Some(publier(&o, ""))).await.1["id"].as_u64(), Some(id + 1));
    std::fs::remove_dir_all(&dir).unwrap();
}
