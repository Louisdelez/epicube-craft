//! La memoire rendue au systeme (n° 107 et 119 de l'audit Horizon). Les programmes (le jeu, le serveur dedie)
//! branchent ici leur allocateur ; sans lui (sur le web, dans les essais), rien ne se passe.
use std::sync::OnceLock;

static RENDRE: OnceLock<fn()> = OnceLock::new();
static RENDRE_FIL: OnceLock<fn()> = OnceLock::new();

/// Le programme dit comment rendre la memoire libre au systeme.
pub fn brancher(rendre: fn()) {
    let _ = RENDRE.set(rendre);
}

/// Le programme dit comment un fil rend la memoire libre qu'il garde pour lui (n° 107).
pub fn brancher_fil(rendre: fn()) {
    let _ = RENDRE_FIL.set(rendre);
}

/// n° 107 de l'audit Horizon : un fil de travail au repos depuis 5 s rend au systeme la memoire libre qu'il garde.
pub fn rendre_fil() {
    if let Some(f) = RENDRE_FIL.get() {
        f();
    }
}

/// Rend au systeme la memoire libre de l'allocateur (apres le depart du dernier joueur, au retour au menu).
pub fn rendre() {
    if let Some(f) = RENDRE.get() {
        f();
    }
}
