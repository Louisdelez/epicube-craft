//! Qui parle : le jeton de compte que le launcher remet au jeu (en-tete `Authorization: Bearer ...`).
//! Il se verifie ici, hors ligne, avec la seule cle publique du service de comptes (voir
//! `shared::account` et docs/comptes.md) : l'annuaire ne contacte pas le launcher pour cela.
use std::sync::Arc;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;

use crate::erreur::Erreur;
use crate::Etat;

/// Le compte qui parle, reconnu a son jeton verifie.
#[derive(Clone)]
pub struct Joueur {
    /// Identifiant du compte, sous sa forme habituelle (8-4-4-4-12, minuscules).
    pub id: String,
    /// Pseudo inscrit dans le jeton.
    pub nom: String,
    /// Le jeton lui-meme : il sert a demander a Epicube Hub la liste des amis de ce joueur.
    pub jeton: String,
}

/// Le compte qui parle, s'il s'est presente avec un jeton valide.
pub struct PeutEtreJoueur(pub Option<Joueur>);

fn reconnaitre(parts: &Parts, etat: &Etat) -> Option<Joueur> {
    let jeton = parts.headers.get("authorization")?.to_str().ok()?.strip_prefix("Bearer ")?.trim();
    let claims = shared::account::verify(jeton, &etat.cle, Some(shared::account::now())).ok()?;
    Some(Joueur { id: shared::account::format_id(&claims.id), nom: claims.name, jeton: jeton.to_string() })
}

impl FromRequestParts<Arc<Etat>> for Joueur {
    type Rejection = Erreur;
    async fn from_request_parts(parts: &mut Parts, etat: &Arc<Etat>) -> Result<Self, Erreur> {
        reconnaitre(parts, etat).ok_or_else(|| Erreur::NonConnecte("Connectez-vous à votre compte Epicube.".into()))
    }
}

impl FromRequestParts<Arc<Etat>> for PeutEtreJoueur {
    type Rejection = Erreur;
    async fn from_request_parts(parts: &mut Parts, etat: &Arc<Etat>) -> Result<Self, Erreur> {
        Ok(PeutEtreJoueur(reconnaitre(parts, etat)))
    }
}

/// Lit un identifiant de compte (avec ou sans tirets) et le remet sous sa forme habituelle.
pub fn identifiant(texte: &str) -> Option<String> {
    shared::account::parse_id(texte.trim()).map(|id| shared::account::format_id(&id))
}
