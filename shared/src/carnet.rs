//! Les carnets de route (lots H17 des USA et F2 de la Suisse) : un par pays. Chaque pays ecrit ses lignes
//! (`usa::carnet`) ; le serveur les remplit, le client les met en pages, sans savoir de quel pays elles sont.
use crate::gen::Seed;
use crate::items::Id;
use crate::mobs::Espece;
use crate::terre::{nation, Nation, Terre, NATIONS};

pub struct Ligne {
    /// Le mot de la chose (celui du registre), ou celui du lieu.
    pub cle: &'static str,
    /// En francais, en anglais, en japonais.
    pub texte: [&'static str; 3],
    pub relire: bool,
}

/// Le carnet d'un pays. Le rang d'une ligne voyage entre le serveur et le jeu ; sa cle se garde avec la partie.
pub struct Carnet {
    /// On ajoute a la fin.
    pub lignes: &'static [Ligne],
    /// Les lignes `relire` peuvent-elles s'ecrire ?
    pub relues: fn() -> bool,
    /// Le rang d'une ligne par sa cle (une chose, un lieu).
    pub rang: fn(&str) -> Option<usize>,
    /// La ligne d'un objet ou d'un bloc, s'il est du pays ; celle d'une creature.
    pub de_la_chose: fn(Id) -> Option<usize>,
    pub de_la_bete: fn(Espece) -> Option<usize>,
    /// Les mots des lieux ou l'on se tient.
    pub lieux: fn(Seed, i32, i32, i32) -> Vec<String>,
    /// Le lieu que decouvre qui prend un ascenseur.
    pub ascenseur: Option<&'static str>,
}

impl Carnet {
    /// Une ligne qui peut s'ecrire aujourd'hui.
    pub fn visible(&self, k: usize) -> bool {
        self.lignes.get(k).is_some_and(|l| !l.relire || (self.relues)())
    }
}

/// Le carnet qu'on ouvre dans ce monde : celui du pays, ou le premier ecrit si ce pays n'en a pas.
pub fn ouvert(d: Terre) -> Option<(&'static Nation, &'static Carnet)> {
    nation(d).into_iter().chain(NATIONS).find_map(|n| Some((n, n.carnet?)))
}

/// Tous les carnets, celui de ce monde d'abord.
pub fn tous(d: Terre) -> impl Iterator<Item = (&'static Nation, &'static Carnet)> {
    nation(d).into_iter().chain(NATIONS.iter().filter(move |n| n.terre != d)).filter_map(|n| Some((n, n.carnet?)))
}

/// Ce que la partie garde d'une ligne (voir `Nation::retenu`).
pub fn cle(n: &Nation, c: &Carnet, k: usize) -> String {
    n.retenu(c.lignes[k].cle)
}
