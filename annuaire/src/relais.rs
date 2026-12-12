//! Relais des parties hebergees chez les joueurs. Derriere une box, une partie ne peut pas recevoir
//! de connexions : elle en ouvre donc une elle-meme vers ce relais (une connexion sortante, comme
//! vers n'importe quel site), et les joueurs la rejoignent a travers lui. Personne n'a de port a
//! ouvrir ni de box a regler.
//!
//! Tout se dit en une ligne de texte, puis les octets du jeu passent tels quels (meme protocole
//! que le relais d'Epicube Hub, que parlent server/src/party.rs et client/src/net.rs) :
//!   HOST <salle> <secret>   l'hote ouvre (ou reprend) sa salle ; il garde cette connexion ouverte
//!   OK                      reponse du relais (a l'hote quand la salle est ouverte, au joueur quand il est relie)
//!   PING                    l'hote donne signe de vie
//!   CONN <numero>           le relais previent l'hote qu'un joueur arrive
//!   DATA <salle> <numero>   l'hote ouvre une connexion pour ce joueur
//!
//! Le numero d'un joueur est tire au hasard (64 bits) et n'est dit qu'a l'hote : personne d'autre ne peut se
//! presenter a sa place avec `DATA` pour prendre la connexion du joueur.
//!   JOIN <salle>            un joueur demande a entrer dans la salle
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};

/// Sans signe de vie de l'hote pendant ce delai, sa salle ferme.
const MUET: Duration = Duration::from_secs(70);
/// Temps laisse a l'hote pour venir chercher un joueur qui arrive.
const ACCUEIL: Duration = Duration::from_secs(12);
const SALLES: usize = 5000;
const SALLES_PAR_HOTE: usize = 8;
const ATTENTE_PAR_SALLE: usize = 64;

struct Salle {
    secret: String,
    hote: IpAddr,
    /// Vers la connexion de l'hote : les numeros des joueurs qui arrivent.
    prevenir: mpsc::Sender<u64>,
    /// Joueurs qui attendent que l'hote vienne les chercher.
    attente: HashMap<u64, oneshot::Sender<TcpStream>>,
    /// Change a chaque reprise de la salle : l'ancienne connexion de l'hote ne la ferme pas.
    epoque: u64,
}

#[derive(Default)]
pub struct Relais {
    salles: Mutex<HashMap<String, Salle>>,
    /// Adresse publique du relais, telle que les joueurs la composent (« annuaire.exemple.fr:25601 »).
    /// None : pas de relais.
    pub public: Option<String>,
}

/// Nom de salle ou secret : 8 a 64 lettres ou chiffres.
pub fn valide(mot: &str) -> bool {
    (8..=64).contains(&mot.len()) && mot.chars().all(|c| c.is_ascii_alphanumeric())
}

impl Relais {
    pub fn new(public: Option<String>) -> Relais {
        Relais { salles: Mutex::default(), public }
    }

    /// Cette adresse de partie passe-t-elle bien par ce relais ? (« adresse#salle »)
    pub fn possede(&self, adresse: &str) -> bool {
        match (&self.public, adresse.split_once('#')) {
            (Some(public), Some((hote, salle))) => hote == public && valide(salle),
            _ => false,
        }
    }
}

/// La premiere ligne d'une connexion, lue octet par octet sans tampon : rien de ce qui suit (le jeu)
/// n'est avale. Une ligne courte, vite arrivee : sinon ce n'est pas un des notres.
async fn premiere_ligne(flux: &mut TcpStream) -> Option<String> {
    let lire = async {
        let mut texte = Vec::new();
        loop {
            let octet = flux.read_u8().await.ok()?;
            if octet == b'\n' {
                return String::from_utf8(texte).ok();
            }
            if texte.len() >= 200 {
                return None;
            }
            texte.push(octet);
        }
    };
    tokio::time::timeout(Duration::from_secs(10), lire).await.ok().flatten().map(|t| t.trim().to_string())
}

/// Un numero de connexion imprevisible : `DATA` ne vaut que pour qui a recu `CONN`.
fn numero_au_hasard() -> u64 {
    uuid::Uuid::new_v4().as_u64_pair().0
}

/// Ecoute sur `ecoute` jusqu'a la fin du programme.
pub async fn servir(relais: Arc<Relais>, ecoute: TcpListener) {
    loop {
        let Ok((mut flux, pair)) = ecoute.accept().await else { continue };
        let _ = flux.set_nodelay(true);
        let (relais, numero) = (relais.clone(), numero_au_hasard());
        tokio::spawn(async move {
            let Some(ligne) = premiere_ligne(&mut flux).await else { return };
            let mots: Vec<&str> = ligne.split(' ').collect();
            match mots[..] {
                ["HOST", salle, secret] if valide(salle) && valide(secret) => hote(relais, flux, salle.to_string(), secret.to_string(), pair.ip(), numero).await,
                ["JOIN", salle] if valide(salle) => rejoindre(relais, flux, salle.to_string(), numero).await,
                ["DATA", salle, n] if valide(salle) => {
                    let Ok(n) = n.parse::<u64>() else { return };
                    let attend = relais.salles.lock().unwrap_or_else(|e| e.into_inner()).get_mut(salle).and_then(|s| s.attente.remove(&n));
                    if let Some(joueur) = attend {
                        // Le joueur prend la connexion et fait passer les octets dans les deux sens.
                        let _ = joueur.send(flux);
                    }
                }
                _ => {}
            }
        });
    }
}

/// Une ligne de l'hote, lue au plus a 201 octets.
async fn ligne_bornee(lecteur: &mut BufReader<TcpStream>, texte: &mut String) -> std::io::Result<usize> {
    lecteur.take(201).read_line(texte).await
}

/// La connexion d'un hote : elle tient sa salle ouverte et l'avertit des joueurs qui arrivent.
async fn hote(relais: Arc<Relais>, flux: TcpStream, nom: String, secret: String, ip: IpAddr, epoque: u64) {
    let (prevenir, mut arrivees) = mpsc::channel::<u64>(ATTENTE_PAR_SALLE);
    {
        let mut salles = relais.salles.lock().unwrap_or_else(|e| e.into_inner());
        match salles.get_mut(&nom) {
            // Reprise apres une coupure : il faut le secret de la salle.
            Some(salle) if salle.secret == secret => {
                (salle.prevenir, salle.epoque, salle.hote) = (prevenir, epoque, ip);
                salle.attente.clear();
            }
            Some(_) => return,
            None => {
                if salles.len() >= SALLES || salles.values().filter(|s| s.hote == ip).count() >= SALLES_PAR_HOTE {
                    return;
                }
                salles.insert(nom.clone(), Salle { secret, hote: ip, prevenir, attente: HashMap::new(), epoque });
            }
        }
    }
    let mut lecteur = BufReader::new(flux);
    if lecteur.get_mut().write_all(b"OK\n").await.is_ok() {
        loop {
            let mut texte = String::new();
            tokio::select! {
                arrive = arrivees.recv() => {
                    let Some(n) = arrive else { break };
                    if lecteur.get_mut().write_all(format!("CONN {n}\n").as_bytes()).await.is_err() {
                        break;
                    }
                }
                // Une ligne lue au plus a 201 octets : une ligne sans fin ne remplit pas la memoire.
                entendu = tokio::time::timeout(MUET, ligne_bornee(&mut lecteur, &mut texte)) => {
                    // Silence trop long, connexion fermee ou ligne demesuree : la salle ferme.
                    if !matches!(entendu, Ok(Ok(n)) if n > 0 && n <= 200) {
                        break;
                    }
                }
            }
        }
    }
    let mut salles = relais.salles.lock().unwrap_or_else(|e| e.into_inner());
    if salles.get(&nom).is_some_and(|s| s.epoque == epoque) {
        salles.remove(&nom);
    }
}

/// Sans un octet dans un sens ni dans l'autre pendant ce delai, une liaison est morte : on la ferme (elle gardait
/// sinon ses deux connexions ouvertes pour toujours).
const INACTIVE: Duration = Duration::from_secs(600);

/// Fait passer les octets dans les deux sens, jusqu'a la fin de l'un, ou `INACTIVE` sans rien.
async fn relier(a: TcpStream, b: TcpStream) {
    let (mut ar, mut aw) = a.into_split();
    let (mut br, mut bw) = b.into_split();
    let (mut tampon_a, mut tampon_b) = (vec![0u8; 16 << 10], vec![0u8; 16 << 10]);
    loop {
        tokio::select! {
            lu = ar.read(&mut tampon_a) => match lu {
                Ok(n) if n > 0 && bw.write_all(&tampon_a[..n]).await.is_ok() => {}
                _ => break,
            },
            lu = br.read(&mut tampon_b) => match lu {
                Ok(n) if n > 0 && aw.write_all(&tampon_b[..n]).await.is_ok() => {}
                _ => break,
            },
            _ = tokio::time::sleep(INACTIVE) => break,
        }
    }
}

/// Un joueur arrive : on previent l'hote, on attend sa connexion, puis on relie les deux.
async fn rejoindre(relais: Arc<Relais>, mut joueur: TcpStream, nom: String, numero: u64) {
    let (amener, amene) = oneshot::channel::<TcpStream>();
    let prevenir = {
        let mut salles = relais.salles.lock().unwrap_or_else(|e| e.into_inner());
        let Some(salle) = salles.get_mut(&nom).filter(|s| s.attente.len() < ATTENTE_PAR_SALLE) else { return };
        salle.attente.insert(numero, amener);
        salle.prevenir.clone()
    };
    let prevenu = prevenir.send(numero).await.is_ok();
    let cote_hote = if prevenu { tokio::time::timeout(ACCUEIL, amene).await.ok().and_then(|r| r.ok()) } else { None };
    let Some(mut cote_hote) = cote_hote else {
        if let Some(salle) = relais.salles.lock().unwrap_or_else(|e| e.into_inner()).get_mut(&nom) {
            salle.attente.remove(&numero);
        }
        return;
    };
    if joueur.write_all(b"OK\n").await.is_ok() {
        relier(joueur, cote_hote).await;
    }
}
