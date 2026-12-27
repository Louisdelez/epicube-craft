//! D'ou vient la Terre (lot S4) : le service Terre, que le serveur branche ici (`server::planete`). Le jeu lui demande un
//! cube a une adresse ; lui seul lit les donnees du monde reel. Sans elles, le monde est vide, et l'on n'y va pas.
use crate::chunk::Chunk;
use crate::cube::Cube;
pub use super::horizon::Tuile;
use super::milieu::Milieu;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

pub trait Source: Send + Sync {
    /// Le nom de ses versions : le meme nom, la meme Terre, partout (voir `server::planete::editions`).
    fn edition(&self) -> String;
    /// Le cube (cx, cy, cz) du monde plat ; au-dela des aretes d'une face, ce qu'il y a sur la voisine.
    fn cube(&self, cx: i32, cy: i32, cz: i32) -> Cube;
    /// Le toit de la colonne (voir `cube::toit_genere`).
    fn toit(&self, cx: i32, cz: i32) -> [i32; 256];
    /// Le plan sur lequel on se pose en (x, z), et si c'est de l'eau.
    fn sol(&self, x: i32, z: i32) -> (i32, bool);
    /// Les milieux de la colonne (voir `milieu`), un tous les quatre blocs, ligne par ligne.
    fn milieux(&self, cx: i32, cz: i32) -> [u8; 16];
    /// Une tuile de l'horizon, emballee pour le voyage (voir `horizon`).
    fn horizon(&self, t: Tuile) -> Option<Vec<u8>>;
    /// Ce qui est bati au lieu numero `i` (voir `lieux::table`), s'il a trouve son terrain.
    fn bourg(&self, i: usize) -> Option<super::bourgs::Resume>;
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

/// Les milieux des colonnes recues ou calculees : de quoi teinter l'herbe, l'eau et le ciel sans relire la recette, que
/// le client d'un serveur distant n'a pas.
type Milieux = HashMap<(i32, i32), [u8; 16]>;
static VUS: OnceLock<RwLock<Milieux>> = OnceLock::new();
/// Assez pour cent joueurs eparpilles, a une douzaine de Mo.
const VUS_MAX: usize = 300_000;

/// Note les milieux d'une colonne (voir `ServerMsg::Toit`).
pub fn noter_milieux(cx: i32, cz: i32, m: [u8; 16]) {
    let mut v = VUS.get_or_init(Default::default).write().unwrap_or_else(|e| e.into_inner());
    if v.len() >= VUS_MAX {
        let mut un = false;
        v.retain(|_, _| {
            un = !un;
            un
        });
    }
    v.insert((cx, cz), m);
}

/// Les milieux d'une colonne, s'ils sont deja notes.
pub fn milieux_notes(cx: i32, cz: i32) -> Option<[u8; 16]> {
    VUS.get()?.read().unwrap_or_else(|e| e.into_inner()).get(&(cx, cz)).copied()
}

/// Le milieu d'un endroit : celui qu'on a note, celui de la recette si elle est la, ou celui de la colonne notee la plus
/// proche.
pub fn milieu_de(x: i32, z: i32) -> Milieu {
    let (cx, cz) = (x >> 4, z >> 4);
    let k = ((z & 15) / 4 * 4 + (x & 15) / 4) as usize;
    let vus = VUS.get_or_init(Default::default);
    if let Some(m) = vus.read().unwrap_or_else(|e| e.into_inner()).get(&(cx, cz)) {
        return m[k];
    }
    if let Some(s) = source() {
        let m = s.milieux(cx, cz);
        noter_milieux(cx, cz, m);
        return m[k];
    }
    let v = vus.read().unwrap_or_else(|e| e.into_inner());
    let pres = (1..=3i32).flat_map(|r| (-r..=r).flat_map(move |i| (-r..=r).map(move |j| (i, j))).filter(move |(i, j)| i.abs().max(j.abs()) == r));
    pres.filter_map(|(i, j)| v.get(&(cx + i, cz + j))).map(|m| m[k]).next().unwrap_or(super::milieu::EUROPE_OUEST)
}

/// La fiche du monde : son relief ne vient pas d'un generateur ; ceux qui le demandent a une colonne (la couleur du ciel
/// et de l'herbe) y lisent le milieu de l'endroit, au niveau de la mer.
pub const SOL: crate::terre::Sol = crate::terre::Sol {
    chunk: |_, _, _| Chunk::new(),
    colonne: |_, x, z| (0, super::contrees::pays(milieu_de(x, z))),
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
