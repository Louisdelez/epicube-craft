//! La memoire rendue au systeme (n° 107 et 119 de l'audit Horizon). Les programmes (le jeu, le serveur dedie)
//! branchent ici leur allocateur ; sans lui (sur le web, dans les essais), rien ne se passe.
use std::sync::OnceLock;

static RENDRE: OnceLock<fn()> = OnceLock::new();

/// Le programme dit comment rendre la memoire libre au systeme.
pub fn brancher(rendre: fn()) {
    let _ = RENDRE.set(rendre);
}

/// Rend au systeme la memoire libre de l'allocateur (apres le depart du dernier joueur, au retour au menu).
pub fn rendre() {
    if let Some(f) = RENDRE.get() {
        f();
    }
}
