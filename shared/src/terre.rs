//! Les mondes d'une partie : le Japon, son Yomi, son Takamagahara, et autant d'autres pays qu'on veut. Un « pays » du
//! code (`gen::Pays`) est une contree d'un monde (un biome) ; un monde entier s'appelle ici une `Terre`.
//!
//! Le reste du jeu ne demande pas « est-ce le monde 0 ? » mais « y fait-il jour ? », « l'eau y bout-elle ? » : un
//! monde de plus repond a ces questions dans sa fiche. Les numeros ne s'ecrivent qu'ici (voir le test
//! `aucun_numero_de_monde_ailleurs`) ; ce qui n'appartient qu'au Japon (ses villages, ses yokai) compare a `JAPON`.
use serde::{Deserialize, Serialize};

/// Le numero d'un monde.
pub type Terre = u32;

/// Le Japon : le premier monde, celui des anciennes parties.
pub const JAPON: Terre = 0;
/// Yomi, le monde souterrain de roche ardente et de lave.
pub const YOMI: Terre = 1;
/// Takamagahara, les iles flottantes dans le vide, repaire du Ryujin.
pub const TAKAMA: Terre = 2;
/// Reserve a la fusee (l'espace).
pub const ASTRAL: Terre = 3;
/// Les mondes que numerote la partie elle-meme (mods, paquets) : a partir d'ici.
pub const LIBRES: Terre = crate::registre::LIBRE;

/// Ce qu'est un monde.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fiche {
    /// Un ciel ou le jour et la nuit se suivent.
    pub jour: bool,
    /// La pluie, la neige et l'orage y tombent.
    pub meteo: bool,
    /// On y dort, et on y renait.
    pub lits: bool,
    /// L'eau s'y evapore, la lave y court (ultraWarm).
    pub chaud: bool,
    /// Un plafond de roche le ferme (hasCeiling) : les cartes s'y brouillent.
    pub plafond: bool,
    /// Des iles dans le vide : ni sol ni mer.
    pub vide: bool,
    /// Combien de blocs du Japon vaut un bloc d'ici (coordinate_scale).
    pub echelle: i32,
}

/// Un pays a la surface de la Terre.
pub const SURFACE: Fiche = Fiche { jour: true, meteo: true, lits: true, chaud: false, plafond: false, vide: false, echelle: 1 };
const SOUTERRAIN: Fiche = Fiche { jour: false, meteo: false, lits: false, chaud: true, plafond: true, vide: false, echelle: 8 };
const CELESTE: Fiche = Fiche { jour: false, meteo: false, lits: false, chaud: false, plafond: false, vide: true, echelle: 1 };

/// Un monde ajoute par un pays ou un mod.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TerreDef {
    pub id: Terre,
    /// Nom complet : « usa », « mod:monde ».
    pub key: String,
    pub name: String,
    pub jour: bool,
    pub meteo: bool,
    pub lits: bool,
    pub chaud: bool,
    pub plafond: bool,
    pub echelle: i32,
    /// Ses couches de bas en haut (bloc, epaisseur), pour un monde plat ; vide : le relief du Japon, sur une autre
    /// graine et sans ses lieux.
    pub couches: Vec<(crate::blocks::B, u16)>,
}

impl Default for TerreDef {
    fn default() -> TerreDef {
        TerreDef { id: 0, key: String::new(), name: String::new(), jour: true, meteo: true, lits: true, chaud: false, plafond: false, echelle: 1, couches: Vec::new() }
    }
}

impl TerreDef {
    pub fn fiche(&self) -> Fiche {
        Fiche { jour: self.jour, meteo: self.meteo, lits: self.lits, chaud: self.chaud, plafond: self.plafond, vide: false, echelle: self.echelle.max(1) }
    }
}

/// La fiche d'un monde. Un monde inconnu (celui d'un mod retire) se lit comme une surface.
#[inline]
pub fn fiche(d: Terre) -> Fiche {
    match d {
        JAPON => SURFACE,
        YOMI => SOUTERRAIN,
        TAKAMA => CELESTE,
        _ => crate::mods::with_terre(d, TerreDef::fiche).unwrap_or(SURFACE),
    }
}

/// Le jour et la nuit s'y suivent-ils ?
#[inline]
pub fn jour(d: Terre) -> bool {
    d == JAPON || fiche(d).jour
}

/// Y pleut-il ?
#[inline]
pub fn meteo(d: Terre) -> bool {
    d == JAPON || fiche(d).meteo
}

/// Peut-on y dormir et y renaitre ?
#[inline]
pub fn lits(d: Terre) -> bool {
    d == JAPON || fiche(d).lits
}

/// L'eau s'y evapore-t-elle ?
#[inline]
pub fn chaud(d: Terre) -> bool {
    d == YOMI || (d != JAPON && fiche(d).chaud)
}

/// Un plafond de roche le ferme-t-il ?
#[inline]
pub fn plafond(d: Terre) -> bool {
    d == YOMI || (d != JAPON && fiche(d).plafond)
}

/// Des iles dans le vide ?
#[inline]
pub fn vide(d: Terre) -> bool {
    d == TAKAMA
}

/// Combien de blocs du Japon vaut un bloc d'ici.
pub fn echelle(d: Terre) -> i32 {
    fiche(d).echelle
}

/// Ce monde existe-t-il dans la partie ?
pub fn existe(d: Terre) -> bool {
    d <= TAKAMA || crate::mods::with_terre(d, |_| ()).is_some()
}

/// Les mondes de la partie : ceux du Japon, puis ceux qu'ajoutent les pays et les mods.
pub fn toutes() -> Vec<Terre> {
    [JAPON, YOMI, TAKAMA].into_iter().chain(crate::mods::content().terres.iter().map(|t| t.id)).collect()
}

/// Le nom affiche d'un monde.
pub fn nom(d: Terre) -> String {
    match d {
        JAPON => "la Surface".into(),
        YOMI => "Yomi".into(),
        TAKAMA => "Takamagahara".into(),
        _ => crate::mods::with_terre(d, |t| t.name.clone()).unwrap_or_else(|| "ce monde".into()),
    }
}

/// Le mot qui designe un monde dans un fichier ou une commande.
pub fn mot(d: Terre) -> String {
    match d {
        JAPON => "surface".into(),
        YOMI => "yomi".into(),
        TAKAMA => "takama".into(),
        _ => crate::mods::with_terre(d, |t| t.key.clone()).unwrap_or_else(|| d.to_string()),
    }
}

/// Le monde que designe ce mot (ceux de Minecraft aussi).
pub fn du_mot(mot: &str) -> Option<Terre> {
    match mot {
        "surface" | "japon" | "overworld" => Some(JAPON),
        "yomi" | "the_nether" => Some(YOMI),
        "takama" | "takamagahara" | "the_end" => Some(TAKAMA),
        _ => crate::mods::content().terres.iter().find(|t| t.key == mot).map(|t| t.id),
    }
}

/// Le debut du nom des fichiers d'un monde dans le dossier de la partie : rien pour le Japon, comme toujours.
pub fn prefixe(d: Terre) -> String {
    if d == JAPON { String::new() } else { format!("d{d}_") }
}

/// Le monde ou mene un torii dresse dans ce monde-ci.
pub fn jumeau(d: Terre) -> Option<Terre> {
    match d {
        JAPON => Some(YOMI),
        YOMI => Some(JAPON),
        _ => None,
    }
}

/// Le sel de la graine d'un monde : zero pour les trois premiers, dont le relief ne change pas.
pub fn sel(d: Terre) -> u32 {
    if d <= TAKAMA { 0 } else { crate::util::hash(d as i32, 0x7e44, 0, 0x5a1e) | 1 }
}

/// La graine de ce monde, dans une partie de graine `base` : la meme pour les trois premiers ; chaque autre a la sienne.
pub fn graine(base: crate::gen::Seed, d: Terre) -> crate::gen::Seed {
    if d <= TAKAMA {
        return base;
    }
    let s = crate::gen::Seed::new64((base.full ^ (sel(d) as u64) << 32 ^ sel(d) as u64) as i64, crate::gen::GEN);
    if crate::mods::with_terre(d, |t| !t.couches.is_empty()) == Some(true) { s.with_kind(crate::sekai::TATAMI) } else { s }
}

/// A faire avant de generer ce monde, ou d'en lire les contrees : pose ses couches, s'il est plat.
pub fn preparer(base: crate::gen::Seed, d: Terre) {
    if let Some(c) = crate::mods::with_terre(d, |t| t.couches.clone()).filter(|c| !c.is_empty()) {
        crate::sekai::set_couches(graine(base, d), &c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_trois_premiers_mondes_gardent_leurs_regles() {
        assert!(jour(JAPON) && meteo(JAPON) && lits(JAPON) && !chaud(JAPON) && !plafond(JAPON) && !vide(JAPON));
        assert!(!jour(YOMI) && !meteo(YOMI) && !lits(YOMI) && chaud(YOMI) && plafond(YOMI) && !vide(YOMI));
        assert!(!jour(TAKAMA) && !meteo(TAKAMA) && !lits(TAKAMA) && !chaud(TAKAMA) && !plafond(TAKAMA) && vide(TAKAMA));
        assert_eq!([JAPON, YOMI, TAKAMA].map(echelle), [1, 8, 1]);
        assert_eq!([JAPON, YOMI, TAKAMA].map(prefixe), ["", "d1_", "d2_"]);
        for d in [JAPON, YOMI, TAKAMA] {
            assert_eq!((du_mot(&mot(d)), sel(d)), (Some(d), 0));
        }
        assert!(!existe(ASTRAL) && !existe(1000) && sel(1000) != 0 && sel(1000) != sel(1001));
    }

    /// Plus aucun numero de monde ecrit en dur hors de ce fichier.
    #[test]
    fn aucun_numero_de_monde_ailleurs() {
        fn lire(dir: &std::path::Path, out: &mut Vec<String>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    lire(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") && p.file_name().is_some_and(|n| n != "terre.rs") {
                    let texte = std::fs::read_to_string(&p).unwrap();
                    // Les essais peuvent ecrire leurs numeros.
                    let jeu = texte.find("#[cfg(test)]\nmod ").map_or(&texte[..], |i| &texte[..i]);
                    for (n, l) in jeu.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with("//")) {
                        let l = l.replace(' ', "");
                        let fautif = ["dim==", "dim!=", "dim>", "dim<"].iter().any(|op| l.match_indices(op).any(|(i, _)| l[i + op.len()..].trim_start_matches('=').starts_with(|c: char| c.is_ascii_digit())))
                            || l.contains("fordimin0..");
                        if fautif {
                            out.push(format!("{}:{}", p.display(), n + 1));
                        }
                    }
                }
            }
        }
        let racine = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut fautes = Vec::new();
        for d in ["shared/src", "server/src", "client/src"] {
            lire(&racine.join(d), &mut fautes);
        }
        assert!(fautes.is_empty(), "numeros de monde ecrits en dur : {fautes:#?}");
    }
}
