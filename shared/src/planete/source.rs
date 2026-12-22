//! D'ou vient la Terre (lot S4) : le service Terre, que le serveur branche ici (`server::planete`). Le jeu lui demande un
//! cube a une adresse ; lui seul lit les donnees du monde reel. Sans elles, le monde est vide, et l'on n'y va pas.
use crate::chunk::Chunk;
use crate::cube::Cube;
pub use super::horizon::Tuile;
use std::sync::{Arc, OnceLock};

pub trait Source: Send + Sync {
    /// Le cube (cx, cy, cz) du monde plat ; au-dela des aretes d'une face, ce qu'il y a sur la voisine.
    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube;
    /// Le toit de la colonne (voir `cube::toit_genere`).
    fn toit(&self, cx: i32, cz: i32) -> [i32; 256];
    /// Le plan sur lequel on se pose en (x, z), et si c'est de l'eau.
    fn sol(&self, x: i32, z: i32) -> (i32, bool);
    /// Une tuile de l'horizon, emballee pour le voyage (voir `horizon`).
    fn horizon(&self, t: Tuile) -> Option<Vec<u8>>;
    /// Un endroit ou naitre : une terre ferme, basse et temperee ; toujours le meme pour un meme nombre.
    fn naissance(&self, n: u64) -> (f64, f64);
}

static SOURCE: OnceLock<Arc<dyn Source>> = OnceLock::new();

/// Branche le service Terre, une fois pour tout le programme.
pub fn brancher(s: Arc<dyn Source>) {
    let _ = SOURCE.set(s);
}

pub fn source() -> Option<&'static Arc<dyn Source>> {
    SOURCE.get()
}

/// La fiche du monde : son relief ne vient pas d'un generateur, et ceux qui le demandent a une colonne (la couleur du
/// ciel, les naissances) y lisent une plaine au niveau de la mer.
pub const SOL: crate::terre::Sol = crate::terre::Sol {
    chunk: |_, _, _| Chunk::new(),
    colonne: |_, _, _| (0, crate::pays::Pays::Plains),
    dessus: |_, _, _, _, _, _| (crate::blocks::DIRT, crate::blocks::DIRT, 3),
    arbres: |_| (0, &[]),
    habitant: crate::mobs::VILLAGER,
    villages: None,
    lieux: Vec::new,
    chercher: |_, _, _, _| None,
    village: |_, _, _, _| None,
    boites: |_, _| Vec::new(),
    betes: |_, _, _| Vec::new(),
};
