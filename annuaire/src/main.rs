//! epicube-craft-annuaire : lit ses reglages dans l'environnement et fait tourner l'annuaire.
//! Variables : voir README.md.
use std::path::PathBuf;

fn variable(nom: &str, defaut: &str) -> String {
    std::env::var(nom).map(|v| v.trim().to_string()).unwrap_or_else(|_| defaut.to_string())
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).init();
    // La cle publique du service de comptes : EPICUBE_CLE_COMPTES, sinon celle inscrite dans le jeu.
    let Some(cle) = shared::account::service_key() else {
        eprintln!("Aucune clé de service de comptes : définissez {}.", shared::account::KEY_ENV);
        std::process::exit(1);
    };
    let mut config = annuaire::Config::new(PathBuf::from(variable("ANNUAIRE_DONNEES", "./donnees")), cle, variable("ANNUAIRE_HUB", "https://epicube.ch"));
    // Le relais : ANNUAIRE_RELAIS est l'adresse d'ecoute (vide : pas de relais), ANNUAIRE_RELAIS_PUBLIC
    // celle que les joueurs composent (« annuaire.exemple.fr:25601 ») ; sans elle, pas de relais.
    let ecoute_relais = variable("ANNUAIRE_RELAIS", "0.0.0.0:25601");
    config.relais_public = Some(variable("ANNUAIRE_RELAIS_PUBLIC", "")).filter(|v| !v.is_empty() && !ecoute_relais.is_empty());
    // Les comptes qui relisent les schemas signales : leurs identifiants, separes par des virgules.
    config.moderateurs = variable("ANNUAIRE_MODERATEURS", "").split(',').filter_map(annuaire::compte::identifiant).collect();
    let http = tokio::net::TcpListener::bind(variable("ANNUAIRE_ADRESSE", "0.0.0.0:8790")).await?;
    let relais = match config.relais_public {
        Some(_) => Some(tokio::net::TcpListener::bind(&ecoute_relais).await?),
        None => None,
    };
    annuaire::servir(config, http, relais).await
}
