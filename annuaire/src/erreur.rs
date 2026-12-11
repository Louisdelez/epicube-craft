//! Les refus de l'annuaire : un code HTTP et une phrase pour le joueur, dans `{"error": "..."}`,
//! comme le faisait Epicube Hub (le jeu affiche ce texte tel quel).
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;

#[derive(Debug)]
pub enum Erreur {
    Invalide(String),
    NonConnecte(String),
    Interdit(String),
    Introuvable(String),
    TropVite(String),
    /// Un service dont on depend (Epicube Hub, pour les amis) ne repond pas.
    Indisponible(String),
    Interne(String),
}

pub type Resultat<T> = Result<T, Erreur>;

impl Erreur {
    pub fn invalide(m: impl Into<String>) -> Erreur {
        Erreur::Invalide(m.into())
    }
    pub fn introuvable(m: impl Into<String>) -> Erreur {
        Erreur::Introuvable(m.into())
    }
    pub fn interdit(m: impl Into<String>) -> Erreur {
        Erreur::Interdit(m.into())
    }
    pub fn trop_vite(m: impl Into<String>) -> Erreur {
        Erreur::TropVite(m.into())
    }
}

impl From<std::io::Error> for Erreur {
    fn from(e: std::io::Error) -> Erreur {
        Erreur::Interne(e.to_string())
    }
}

impl IntoResponse for Erreur {
    fn into_response(self) -> Response {
        let (code, texte) = match self {
            Erreur::Invalide(m) => (StatusCode::BAD_REQUEST, m),
            Erreur::NonConnecte(m) => (StatusCode::UNAUTHORIZED, m),
            Erreur::Interdit(m) => (StatusCode::FORBIDDEN, m),
            Erreur::Introuvable(m) => (StatusCode::NOT_FOUND, m),
            Erreur::TropVite(m) => (StatusCode::TOO_MANY_REQUESTS, m),
            Erreur::Indisponible(m) => (StatusCode::SERVICE_UNAVAILABLE, m),
            Erreur::Interne(m) => {
                tracing::error!("erreur interne : {m}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne du serveur".to_string())
            }
        };
        (code, Json(serde_json::json!({ "error": texte }))).into_response()
    }
}
