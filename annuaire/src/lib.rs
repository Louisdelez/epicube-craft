//! L'annuaire d'Epicube Craft : les services en ligne propres au jeu, qui vivaient dans Epicube Hub.
//!   - l'annuaire des parties (`parties.rs`), avec les demandes et invitations pour entrer dans une
//!     partie privee (`invitations.rs`) ;
//!   - le relais, pour heberger sans ouvrir de port (`relais.rs`), et sa passerelle WebSocket pour la
//!     version web du jeu (`passerelle.rs`) ;
//!   - la bibliotheque de skins (`skins.rs`) ;
//!   - la bibliotheque mondiale de schemas des ateliers (`schemas.rs`).
//!
//! Les comptes et la liste d'amis restent ceux du launcher (Epicube Hub), comme sur Steam : les jetons
//! se verifient ici hors ligne, avec la cle publique de `shared::account`, et l'annuaire ne demande a
//! Epicube Hub que qui est ami de qui (`amis.rs`).
//!
//! Contrat HTTP : celui d'Epicube Hub pour les memes routes. Voir README.md.
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, post, put};
use axum::Router;
use tokio::net::TcpListener;

pub mod amis;
pub mod compte;
pub mod erreur;
pub mod invitations;
pub mod parties;
pub mod passerelle;
pub mod relais;
pub mod schemas;
pub mod skins;
pub mod stockage;

/// Taille d'un corps de requete ordinaire (du JSON) ; une image de skin a droit a plus.
const CORPS_MAX: usize = 64 << 10;

/// Reglages de l'annuaire. `main.rs` les lit dans l'environnement ; les essais les choisissent.
#[derive(Clone)]
pub struct Config {
    /// Dossier des donnees gardees (skins, schemas).
    pub donnees: PathBuf,
    /// Cle publique du service de comptes, qui signe les jetons des joueurs.
    pub cle: [u8; 32],
    /// Adresse d'Epicube Hub, a qui l'on demande les listes d'amis.
    pub hub: String,
    /// Adresse publique du relais (« annuaire.exemple.fr:25601 ») ; None : pas de relais.
    pub relais_public: Option<String>,
    /// Sans nouvelles pendant ce delai, une partie quitte l'annuaire.
    pub expiration: Duration,
    /// Une demande ou une invitation sans reponse tombe apres ce delai.
    pub expiration_tickets: Duration,
    /// Duree pendant laquelle on se fie a la liste d'amis donnee par Epicube Hub.
    pub cache_amis: Duration,
    /// Les comptes qui relisent ce que les joueurs signalent.
    pub moderateurs: Vec<String>,
}

impl Config {
    pub fn new(donnees: PathBuf, cle: [u8; 32], hub: String) -> Config {
        Config {
            donnees,
            cle,
            hub,
            relais_public: None,
            expiration: Duration::from_secs(80),
            expiration_tickets: Duration::from_secs(300),
            cache_amis: Duration::from_secs(30),
            moderateurs: Vec::new(),
        }
    }
}

/// Ce que partagent toutes les routes.
pub struct Etat {
    pub cle: [u8; 32],
    pub annuaire: parties::Annuaire,
    pub amis: amis::Amis,
    pub relais: Arc<relais::Relais>,
    /// Ou joindre le relais depuis cette machine (pour la passerelle WebSocket).
    pub relais_local: Option<SocketAddr>,
    pub skins: skins::Skins,
    pub schemas: schemas::Schemas,
}

fn routes(etat: Arc<Etat>) -> Router {
    Router::new()
        .route("/api/health", get(|| async { "ok" }))
        .route("/api/games/{slug}/servers", get(parties::lister).post(parties::annoncer))
        .route("/api/games/{slug}/servers/{id}", put(parties::nouvelles).delete(parties::retirer))
        .route("/api/parties/invitations", post(invitations::inviter))
        .route("/api/parties/invitations/{id}/answer", post(invitations::repondre_invitation))
        .route("/api/parties/requests", post(invitations::demander))
        .route("/api/parties/requests/{id}/answer", post(invitations::repondre_demande))
        .route("/api/parties/inbox", get(invitations::boite))
        .route("/api/relay/ws", get(passerelle::ouvrir))
        .route("/api/skins", get(skins::lister).post(skins::publier).layer(DefaultBodyLimit::max(skins::OCTETS_MAX + 1024)))
        .route("/api/skins/me", get(skins::moi))
        .route("/api/skins/{id}", delete(skins::retirer))
        .route("/api/skins/{id}/png", get(skins::image))
        .route("/api/schemas", get(schemas::lister).post(schemas::publier).layer(DefaultBodyLimit::max(schemas::CORPS_MAX)))
        .route("/api/schemas/{id}", get(schemas::lire).delete(schemas::retirer))
        .route("/api/schemas/{id}/ouvrage", get(schemas::ouvrage))
        .route("/api/schemas/{id}/{geste}", post(schemas::agir))
        .layer(DefaultBodyLimit::max(CORPS_MAX))
        .with_state(etat)
}

/// Fait tourner l'annuaire sur ces ecoutes (HTTP, et relais s'il y en a un) jusqu'a la fin.
pub async fn servir(config: Config, http: TcpListener, relais: Option<TcpListener>) -> std::io::Result<()> {
    std::fs::create_dir_all(&config.donnees)?;
    let relais = relais.filter(|_| config.relais_public.is_some());
    let relais_local = match &relais {
        Some(r) => {
            let mut a = r.local_addr()?;
            if a.ip().is_unspecified() {
                a.set_ip(IpAddr::V4(Ipv4Addr::LOCALHOST));
            }
            Some(a)
        }
        None => None,
    };
    let etat = Arc::new(Etat {
        cle: config.cle,
        annuaire: parties::Annuaire::new(config.expiration, config.expiration_tickets),
        amis: amis::Amis::new(&config.hub, config.cache_amis),
        relais: Arc::new(relais::Relais::new(if relais.is_some() { config.relais_public.clone() } else { None })),
        relais_local,
        skins: skins::Skins::charger(&config.donnees)?,
        schemas: schemas::Schemas::charger(&config.donnees, &config.moderateurs)?,
    });
    if let Some(ecoute) = relais {
        tracing::info!("relais des parties à l'écoute sur {}", ecoute.local_addr()?);
        tokio::spawn(relais::servir(etat.relais.clone(), ecoute));
    } else {
        tracing::warn!("pas de relais : les parties hébergées derrière une box ne seront pas joignables");
    }
    tracing::info!("annuaire à l'écoute sur http://{}", http.local_addr()?);
    // L'adresse de celui qui parle sert a l'annuaire des parties.
    axum::serve(http, routes(etat).into_make_service_with_connect_info::<SocketAddr>()).await
}
