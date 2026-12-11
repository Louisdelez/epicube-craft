//! Annuaire des parties en ligne : tout serveur de jeu (serveur dedie, NAS, ou partie hebergee depuis
//! le jeu) s'y annonce, puis donne de ses nouvelles toutes les demi-minutes. Les joueurs y cherchent
//! une partie par nom, mode de jeu ou etiquette.
//!
//! Partie publique : tout le monde la voit et la rejoint directement. Partie privee : seuls les amis
//! de celui qui l'heberge la voient, et la voir ne suffit pas pour entrer (comme dans Fortnite) : il
//! faut une demande acceptee par l'hote, ou une invitation de l'hote acceptee (voir `invitations.rs`).
//! L'adresse d'une partie privee n'est donnee qu'a l'hote et aux joueurs admis ; la reponse aux
//! nouvelles de la partie (`allowed`) dit a son serveur qui il doit laisser entrer.
//!
//! Rien n'est ecrit sur le disque : l'annuaire vit en memoire, et se reconstitue tout seul apres un
//! redemarrage, puisque les serveurs s'annoncent de nouveau.
//!
//! Contrat identique a celui d'Epicube Hub (memes chemins, memes champs), plus `allowed` dans les
//! reponses a l'annonce et aux nouvelles, et `admitted` dans la liste.
use std::collections::{HashMap, HashSet, VecDeque};
use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::compte::PeutEtreJoueur;
use crate::erreur::{Erreur, Resultat};
use crate::invitations::Ticket;
use crate::Etat;

/// Parties qu'une meme adresse peut annoncer, et taille de l'annuaire.
const PAR_HOTE: usize = 8;
const CAPACITE: usize = 5000;
/// Annonces qu'une meme adresse peut faire par minute (une partie s'annonce une fois, puis donne
/// des nouvelles ; elle se reannonce apres un redemarrage ou en passant par le relais).
const ANNONCES_PAR_MINUTE: usize = 20;

/// Ce qu'un serveur dit de lui en s'annoncant, puis a chaque nouvelle.
#[derive(Deserialize, Clone)]
pub struct Annonce {
    pub name: String,
    /// Mode de jeu : son identifiant (« survie », « uhc »...) et son nom affiche.
    pub mode: String,
    #[serde(default)]
    pub mode_name: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub players: u16,
    #[serde(default)]
    pub max_players: u16,
    /// Version du protocole du jeu : un joueur ne peut rejoindre qu'une partie de la sienne.
    pub protocol: u32,
    #[serde(default)]
    pub version: String,
    pub port: u16,
    /// Partie privee : visible des seuls amis de l'hote, et l'on n'y entre que sur demande ou invitation.
    #[serde(default)]
    pub private: bool,
    /// Nombre de mods de la partie.
    #[serde(default)]
    pub mods: u16,
    /// Pseudo de celui qui heberge.
    #[serde(default)]
    pub host_name: String,
    /// La partie passe par le relais de l'annuaire : on la joint a cette adresse (« relais#salle »).
    #[serde(default)]
    pub relay: Option<String>,
    /// Secret recu a l'annonce ; a presenter pour donner des nouvelles ou se retirer.
    #[serde(default)]
    pub secret: String,
}

pub struct Partie {
    pub jeu: String,
    pub info: Annonce,
    secret: String,
    /// Compte de celui qui l'heberge, s'il s'est presente avec son jeton.
    pub proprio: Option<String>,
    hote: IpAddr,
    /// L'annuaire a pu s'y connecter depuis Internet.
    joignable: bool,
    vu: Instant,
    /// Comptes admis dans cette partie : demandes acceptees par l'hote, invitations acceptees.
    pub admis: HashSet<String>,
}

impl Partie {
    /// L'adresse que composent les joueurs : celle du relais, ou celle de la partie.
    pub fn adresse(&self) -> String {
        self.info.relay.clone().unwrap_or_else(|| SocketAddr::new(self.hote, self.info.port).to_string())
    }

    /// Peut-on la rejoindre ? Directement, ou par le relais.
    fn rejoignable(&self) -> bool {
        self.joignable || self.info.relay.is_some()
    }

    fn admis_tries(&self) -> Vec<String> {
        let mut v: Vec<String> = self.admis.iter().cloned().collect();
        v.sort();
        v
    }
}

/// Une partie, telle que les joueurs la voient.
#[derive(Serialize)]
pub struct Vue {
    pub id: String,
    pub name: String,
    pub mode: String,
    pub mode_name: String,
    pub tags: Vec<String>,
    pub players: u16,
    pub max_players: u16,
    pub protocol: u32,
    pub version: String,
    /// Vide pour une partie privee ou celui qui regarde n'est pas (encore) admis.
    pub address: String,
    pub mods: u16,
    pub host_name: String,
    /// Partie privee ; `friend` : celui qui regarde est ami de l'hote (ou l'hote) ; `admitted` : il
    /// peut entrer tout de suite (partie publique, hote, ou demande / invitation acceptee).
    pub private: bool,
    pub friend: bool,
    pub admitted: bool,
}

/// Tout ce que l'annuaire garde en memoire, sous un seul verrou : les parties et ce qui s'y rattache.
#[derive(Default)]
pub struct Interne {
    pub parties: HashMap<String, Partie>,
    /// Demandes pour entrer et invitations, par identifiant.
    pub tickets: HashMap<String, Ticket>,
    /// Annonces recentes par adresse, et demandes / invitations recentes par compte (limites de rythme).
    annonces: HashMap<IpAddr, VecDeque<Instant>>,
    pub envois: HashMap<String, VecDeque<Instant>>,
}

pub struct Annuaire {
    d: Mutex<Interne>,
    /// Sans nouvelles pendant ce delai, une partie quitte l'annuaire (80 s).
    pub expiration: Duration,
    /// Une demande ou une invitation sans reponse tombe apres ce delai (5 min) ; une reponse
    /// positive reste autant dans la boite de reception de l'interesse.
    pub expiration_tickets: Duration,
}

impl Annuaire {
    pub fn new(expiration: Duration, expiration_tickets: Duration) -> Annuaire {
        Annuaire { d: Mutex::default(), expiration, expiration_tickets }
    }

    /// Le contenu, purge de ce qui a expire : parties muettes, et tout ce qui s'y rattachait.
    pub fn ouvrir(&self) -> MutexGuard<'_, Interne> {
        let mut d = self.d.lock().unwrap_or_else(|e| e.into_inner());
        let (exp, exp_t) = (self.expiration, self.expiration_tickets);
        d.parties.retain(|_, p| p.vu.elapsed() < exp);
        let Interne { parties, tickets, annonces, envois } = &mut *d;
        tickets.retain(|_, t| parties.contains_key(&t.partie) && t.vivant(exp_t));
        annonces.retain(|_, v| {
            v.retain(|t| t.elapsed() < Duration::from_secs(60));
            !v.is_empty()
        });
        envois.retain(|_, v| {
            v.retain(|t| t.elapsed() < Duration::from_secs(60));
            !v.is_empty()
        });
        d
    }

    /// Une partie de l'annuaire, joignable directement, repond-elle a cette adresse ? (passerelle web)
    pub fn annoncee(&self, adresse: &str) -> bool {
        self.ouvrir().parties.values().any(|p| p.joignable && p.info.relay.is_none() && p.adresse() == adresse)
    }
}

fn propre(texte: &str, max: usize) -> String {
    texte.trim().chars().filter(|c| !c.is_control()).take(max).collect()
}

/// Identifiant ou etiquette : minuscules, chiffres et tirets.
fn slug(texte: &str, max: usize) -> String {
    texte.trim().to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).take(max).collect::<String>().trim_matches('-').to_string()
}

fn ranger(mut a: Annonce) -> Resultat<Annonce> {
    a.name = propre(&a.name, 40);
    a.mode = slug(&a.mode, 24);
    a.mode_name = propre(&a.mode_name, 32);
    a.version = propre(&a.version, 16);
    a.host_name = propre(&a.host_name, 16);
    a.tags = a.tags.iter().map(|t| slug(t, 20)).filter(|t| !t.is_empty()).take(8).collect();
    a.tags.dedup();
    a.max_players = a.max_players.clamp(1, 1000);
    a.players = a.players.min(a.max_players);
    a.relay = a.relay.map(|r| propre(&r, 80)).filter(|r| !r.is_empty());
    if a.name.is_empty() || a.mode.is_empty() || a.port == 0 {
        return Err(Erreur::invalide("Une partie s'annonce avec un nom, un mode de jeu et un port."));
    }
    if a.mode_name.is_empty() {
        a.mode_name = a.mode.clone();
    }
    Ok(a)
}

impl Partie {
    fn vue(&self, id: &str, ami: bool, admis: bool) -> Vue {
        let i = &self.info;
        Vue {
            id: id.to_string(),
            name: i.name.clone(),
            mode: i.mode.clone(),
            mode_name: i.mode_name.clone(),
            tags: i.tags.clone(),
            players: i.players,
            max_players: i.max_players,
            protocol: i.protocol,
            version: i.version.clone(),
            // L'adresse d'une partie privee n'est donnee qu'a ceux qui peuvent y entrer.
            address: if admis { self.adresse() } else { String::new() },
            mods: i.mods,
            host_name: i.host_name.clone(),
            private: i.private,
            friend: ami,
            admitted: admis,
        }
    }
}

/// Adresse de celui qui parle : celle que la passerelle (Caddy...) a notee, quand la demande en vient.
fn appelant(entetes: &HeaderMap, pair: SocketAddr) -> IpAddr {
    let local = match pair.ip() {
        IpAddr::V4(v4) => v4.is_loopback() || v4.is_private(),
        IpAddr::V6(v6) => v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00,
    };
    // La passerelle ajoute la vraie adresse en dernier ; on ne la croit que si c'est bien elle qui parle.
    local
        .then(|| entetes.get("x-forwarded-for").and_then(|v| v.to_str().ok()))
        .flatten()
        .and_then(|liste| liste.rsplit(',').next())
        .and_then(|ip| ip.trim().parse().ok())
        .unwrap_or(pair.ip())
}

/// L'annuaire arrive-t-il a joindre la partie ? C'est ce que devront faire les joueurs.
async fn joignable(hote: IpAddr, port: u16) -> bool {
    let essai = tokio::net::TcpStream::connect(SocketAddr::new(hote, port));
    matches!(tokio::time::timeout(Duration::from_secs(4), essai).await, Ok(Ok(_)))
}

fn reponse(id: &str, p: &Partie, relais: Option<&String>, expiration: Duration) -> Value {
    json!({
        // Adresse du relais, pour une partie que l'on ne peut pas joindre directement.
        "relay": relais,
        "id": id, "secret": p.secret,
        "address": p.adresse(),
        "reachable": p.joignable, "expires_in": expiration.as_secs(),
        // Comptes que le serveur de la partie doit laisser entrer (demandes et invitations acceptees).
        "allowed": p.admis_tries(),
    })
}

/// POST /api/games/{slug}/servers : une partie s'annonce. L'annuaire verifie qu'on peut la joindre.
pub async fn annoncer(
    State(etat): State<Arc<Etat>>,
    Path(jeu): Path<String>,
    ConnectInfo(pair): ConnectInfo<SocketAddr>,
    PeutEtreJoueur(proprio): PeutEtreJoueur,
    entetes: HeaderMap,
    Json(corps): Json<Annonce>,
) -> Resultat<Json<Value>> {
    let mut info = ranger(corps)?;
    // Une partie ne peut se dire relayee que par le relais de cet annuaire.
    info.relay = info.relay.filter(|r| etat.relais.possede(r));
    let jeu = slug(&jeu, 64);
    let hote = appelant(&entetes, pair);
    {
        let mut d = etat.annuaire.ouvrir();
        let recentes = d.annonces.entry(hote).or_default();
        if recentes.len() >= ANNONCES_PAR_MINUTE {
            return Err(Erreur::trop_vite("Trop d'annonces depuis cette adresse : patientez un instant."));
        }
        recentes.push_back(Instant::now());
        let deja = |p: &Partie| p.hote == hote && p.info.port == info.port && p.jeu == jeu;
        let remplace = d.parties.values().any(deja);
        if !remplace && (d.parties.len() >= CAPACITE || d.parties.values().filter(|p| p.hote == hote).count() >= PAR_HOTE) {
            return Err(Erreur::trop_vite("Trop de parties annoncées depuis cette adresse."));
        }
    }
    let ouverte = info.relay.is_some() || joignable(hote, info.port).await;
    let mut d = etat.annuaire.ouvrir();
    let id = uuid::Uuid::new_v4().to_string();
    let proprio = proprio.map(|j| j.id);
    // Le meme serveur qui s'annonce a nouveau (apres un redemarrage, ou en passant par le relais)
    // remplace son ancienne fiche ; s'il est au meme compte, il garde ses admis et ses demandes.
    let anciennes: Vec<String> = d.parties.iter().filter(|(_, p)| p.hote == hote && p.info.port == info.port && p.jeu == jeu).map(|(k, _)| k.clone()).collect();
    let mut admis = HashSet::new();
    for ancienne in anciennes {
        let Some(p) = d.parties.remove(&ancienne) else { continue };
        if p.proprio.is_some() && p.proprio == proprio {
            admis.extend(p.admis);
            for t in d.tickets.values_mut().filter(|t| t.partie == ancienne) {
                t.partie = id.clone();
            }
        }
    }
    let partie = Partie { jeu, secret: uuid::Uuid::new_v4().to_string(), proprio, info, hote, joignable: ouverte, vu: Instant::now(), admis };
    tracing::info!("partie annoncée : {} ({})", partie.info.name, partie.info.mode);
    let sortie = reponse(&id, &partie, etat.relais.public.as_ref(), etat.annuaire.expiration);
    d.parties.insert(id, partie);
    // Les demandes qui n'ont pas suivi (autre compte) tombent.
    let Interne { parties, tickets, .. } = &mut *d;
    tickets.retain(|_, t| parties.contains_key(&t.partie));
    Ok(Json(sortie))
}

/// PUT /api/games/{slug}/servers/{id} : des nouvelles d'une partie (joueurs, reglages). 404 : elle
/// doit s'annoncer de nouveau. La reponse donne `allowed`, les comptes que le serveur doit admettre.
pub async fn nouvelles(State(etat): State<Arc<Etat>>, Path((_jeu, id)): Path<(String, String)>, Json(corps): Json<Annonce>) -> Resultat<Json<Value>> {
    let secret = corps.secret.clone();
    let info = ranger(corps)?;
    let mut d = etat.annuaire.ouvrir();
    let p = d.parties.get_mut(&id).filter(|p| p.secret == secret).ok_or_else(|| Erreur::introuvable("Partie inconnue de l'annuaire."))?;
    // Le port et le relais ne changent pas en cours de route : il faudrait verifier de nouveau.
    p.info = Annonce { port: p.info.port, relay: p.info.relay.clone(), ..info };
    p.vu = Instant::now();
    Ok(Json(reponse(&id, p, etat.relais.public.as_ref(), etat.annuaire.expiration)))
}

#[derive(Deserialize)]
pub struct Secret {
    #[serde(default)]
    secret: String,
}

/// DELETE /api/games/{slug}/servers/{id}?secret=... : la partie se retire (avec ses demandes et invitations).
pub async fn retirer(State(etat): State<Arc<Etat>>, Path((_jeu, id)): Path<(String, String)>, Query(q): Query<Secret>) -> Json<Value> {
    let mut d = etat.annuaire.ouvrir();
    if d.parties.get(&id).is_some_and(|p| p.secret == q.secret) {
        d.parties.remove(&id);
        d.tickets.retain(|_, t| t.partie != id);
    }
    Json(json!({ "ok": true }))
}

#[derive(Deserialize)]
pub struct Recherche {
    /// Texte cherche dans le nom, le mode, les etiquettes et le pseudo de l'hote.
    #[serde(default)]
    q: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    tag: String,
    #[serde(default)]
    protocol: Option<u32>,
}

/// Minuscules sans accents, pour que « Créatif » et « creatif » se trouvent.
fn simple(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// GET /api/games/{slug}/servers : les parties que l'on peut voir, les plus peuplees d'abord.
pub async fn lister(State(etat): State<Arc<Etat>>, Path(jeu): Path<String>, PeutEtreJoueur(moi): PeutEtreJoueur, Query(s): Query<Recherche>) -> Json<Vec<Vue>> {
    let jeu = slug(&jeu, 64);
    let mon_id = moi.as_ref().map(|j| j.id.clone());
    // On ne demande a Epicube Hub la liste des amis que s'il y a une partie privee d'un autre a montrer.
    let prive_d_un_autre = mon_id.is_some() && etat.annuaire.ouvrir().parties.values().any(|p| p.jeu == jeu && p.info.private && p.proprio.is_some() && p.proprio != mon_id);
    let amis = match (&moi, prive_d_un_autre) {
        (Some(j), true) => etat.amis.de(j).await,
        _ => None,
    };
    let (q, mode, tag) = (simple(s.q.trim()), slug(&s.mode, 24), slug(&s.tag, 20));
    let d = etat.annuaire.ouvrir();
    let mut sortie: Vec<Vue> = d
        .parties
        .iter()
        .filter(|(_, p)| p.jeu == jeu && p.rejoignable())
        .filter(|(_, p)| s.protocol.is_none_or(|v| v == p.info.protocol))
        .filter(|(_, p)| mode.is_empty() || p.info.mode == mode)
        .filter(|(_, p)| tag.is_empty() || p.info.tags.contains(&tag))
        .filter(|(_, p)| {
            let i = &p.info;
            q.is_empty() || [&i.name, &i.mode, &i.mode_name, &i.host_name].into_iter().chain(&i.tags).any(|champ| simple(champ).contains(&q))
        })
        .filter_map(|(id, p)| {
            let hote = p.proprio.is_some() && p.proprio == mon_id;
            let ami = hote || p.proprio.as_ref().is_some_and(|o| amis.as_ref().is_some_and(|a| a.contains(o)));
            // Une partie privee n'apparait qu'a l'hote et a ses amis.
            if p.info.private && !ami {
                return None;
            }
            let admis = !p.info.private || hote || mon_id.as_ref().is_some_and(|m| p.admis.contains(m));
            Some(p.vue(id, ami, admis))
        })
        .collect();
    sortie.sort_by(|a, b| b.players.cmp(&a.players).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())));
    sortie.truncate(500);
    Json(sortie)
}
