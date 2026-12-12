//! Epicube Craft dans un navigateur : la page charge ce module, qui lance le jeu dans son canevas.
//! Tout le jeu est dans le paquet `client`, le meme que sur ordinateur.
#![cfg(target_arch = "wasm32")]

use wasm_bindgen::prelude::*;

/// Lance le jeu : la page l'appelle (pas au chargement du module, que les fils de maillage chargent aussi).
#[wasm_bindgen]
pub fn start() {
    client::run_web();
}

/// Le travail d'un fil de maillage (`maillage.js`) : un chunk et ses voisins en octets, son maillage en octets.
#[wasm_bindgen]
pub fn maille(job: &[u8]) -> Vec<u8> {
    client::mesh_job(job)
}
