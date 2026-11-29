//! Epicube Craft dans un navigateur : la page charge ce module, qui lance le jeu dans son canevas.
//! Tout le jeu est dans le paquet `client`, le meme que sur ordinateur.
#![cfg(target_arch = "wasm32")]

use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn start() {
    client::run_web();
}
