//! Les villages des USA (lots H1 et H2).
//!
//! Le placement est celui du Japon (`haichi::potential`, `Placed`, la barbe du terrain) ; le plan est celui d'ici : une
//! grand-rue, une rue en croix, des lots de part et d'autre. Une **sorte** de village (`Sorte`) dit dans quelles
//! contrees il se fonde et ce qu'il batit ; en ajouter une, c'est ajouter une ligne a `SORTES` et ses maquettes. Chaque
//! batiment est une maquette peinte une fois dans son propre repere (x le long de la rue, z en s'en eloignant), tournee
//! et posee d'un bloc sur le sol, qui s'y adapte.
use super::contrees::{MANOOMIN, *};
use super::{bourgs, cite, haltes, nations};
use crate::apport::*;
use crate::blocks::*;
use crate::chunk::{idx, Chunk, H};
use crate::gen::{Pays, Seed};
use crate::haichi::{beard_target, potential, Placed, Set, Spread, Template};
use crate::hinagata::{transform, turn_meta};
use crate::ishi::{self, BARDEAUX, BLOCK, CLIN, SLAB, STAIRS};
use crate::mobs::Espece;
use crate::signal::DIRS4;
use crate::trade::Metier;
use crate::util::{hash, Rng};
use crate::woods as w;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Une sorte de village : ou il se fonde, et comment il se batit.
pub struct Sorte {
    pub nom: &'static str,
    pub contrees: &'static [Pays],
    /// Sa part quand plusieurs sortes veulent la meme contree.
    part: u32,
    /// Le sol de ses rues (un bloc sur sept est le second), et ses lampes.
    rue: [B; 2],
    lampe: Lampe,
    /// Le sol s'aplanit sous elle tout entiere : la grande ville (voir `cite`).
    plat: bool,
    /// Un village des nations : il ne se fonde que si `nations::OUVERTES` le veut.
    nation: bool,
    batir: fn(&mut Chantier),
}

impl Sorte {
    pub fn nation(&self) -> bool {
        self.nation
    }

    /// Son mot dans la commande /localiser : le nom, sans accents ni espaces.
    pub fn mot(&self) -> String {
        self.nom.to_lowercase().chars().map(|c| match c {
            'é' | 'è' | 'ê' => 'e',
            'â' | 'à' => 'a',
            'ô' => 'o',
            'ï' => 'i',
            ' ' | '-' | '\'' => '_',
            c => c,
        }).collect()
    }

    pub fn plat(&self) -> bool {
        self.plat
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Lampe {
    /// Une lanterne sur un poteau.
    Poteau,
    /// Le reverbere de fonte.
    Reverbere,
    /// Une lanterne sous une potence rouge : les quartiers d'Asie.
    Potence,
    Aucune,
}

const TERRE: [B; 2] = [crate::tsuika::MICHI, GRAVEL];
const PAVES: [B; 2] = [ishi::NEUVES + (ishi::GRANITE_GRIS_TAILLE - ishi::SEVENTH) as B * 4, ishi::NEUVES + (ishi::GRANITE_GRIS - ishi::SEVENTH) as B * 4];
const HERBE: [B; 2] = [GRASS, crate::tsuika::MICHI];
const ASPHALTE: [B; 2] = [BITUME, BITUME];

const fn sorte(nom: &'static str, contrees: &'static [Pays], part: u32, rue: [B; 2], lampe: Lampe, batir: fn(&mut Chantier)) -> Sorte {
    Sorte { nom, contrees, part, rue, lampe, plat: false, nation: false, batir }
}

/// La sorte d'un donjon qui est une ville (voir `donjons`).
pub(super) const fn ville_de(nom: &'static str, contrees: &'static [Pays], batir: fn(&mut Chantier)) -> Sorte {
    sorte(nom, contrees, 1, TERRE, Lampe::Aucune, batir)
}

/// La sorte d'un petit lieu isole (voir `haltes`).
pub(super) const fn lieu(nom: &'static str, contrees: &'static [Pays]) -> Sorte {
    sorte(nom, contrees, 1, TERRE, Lampe::Aucune, |_| {})
}

const fn nation(nom: &'static str, contrees: &'static [Pays], rue: [B; 2], batir: fn(&mut Chantier)) -> Sorte {
    Sorte { nation: true, ..sorte(nom, contrees, 6, rue, Lampe::Aucune, batir) }
}

/// On en ajoute a la fin : le rang d'une sorte la designe (`SORTES[0]` est la prairie).
pub static SORTES: &[Sorte] = &[
    sorte("ville de la prairie", &[HERBES_HAUTES, HERBES_COURTES, DUNES_HERBEUSES, TEXAS, SAVANE], 10, TERRE, Lampe::Poteau, prairie),
    // L'est (H6).
    sorte("port baleinier", &[MAINE, CAP_DE_SABLE, MARAIS_SALES], 10, PAVES, Lampe::Reverbere, bourgs::port),
    sorte("village de Nouvelle-Angleterre", &[NOUVELLE_ANGLETERRE, BLANCHES, BOIS_DU_NORD], 10, TERRE, Lampe::Reverbere, bourgs::nouvelle_angleterre),
    sorte("hameau des Appalaches", &[FUMANTES, CORNOUILLERS, CHENES, PINEDE], 8, HERBE, Lampe::Poteau, bourgs::appalaches),
    sorte("quartier créole", &[BAYOU, COTE_DU_GOLFE, EVERGLADES, MANGROVE], 10, PAVES, Lampe::Reverbere, bourgs::creole),
    // L'ouest (H7).
    sorte("ville du Far West", &[GRAND_BASSIN, PLATEAU_ROUGE, GRAND_CANYON, SONORA, GYPSE_BLANC, VALLEE_BRULANTE, DESERT_DE_SEL, BADLANDS, HERBES_COURTES], 8, TERRE, Lampe::Poteau, bourgs::far_west),
    sorte("camp de mineurs", &[SAPINS_NOIRS, TREMBLES, PINS_TORDUS, ALPINE, SOMMETS, GRANITE, SEQUOIAS, CASCADES, GEYSERS, MESA], 8, TERRE, Lampe::Poteau, bourgs::mineurs),
    sorte("rancho", &[CHAPARRAL, COLLINES_DOREES, TEXAS, SONORA], 7, TERRE, Lampe::Poteau, bourgs::rancho),
    sorte("village de la vallée centrale", &[VALLEE_CENTRALE], 10, TERRE, Lampe::Poteau, bourgs::vallee),
    sorte("quartier japonais", &[COLLINES_DOREES, COTE_DES_SEQUOIAS, FORET_PLUVIALE], 7, ASPHALTE, Lampe::Potence, bourgs::japantown),
    sorte("quartier chinois", &[COLLINES_DOREES, COTE_DES_SEQUOIAS], 7, ASPHALTE, Lampe::Potence, bourgs::chinatown),
    // La grande ville (H8).
    Sorte { plat: true, ..sorte("ville art déco", &[CHENES, SAVANE, MANOOMIN, GRAND_LAC, NOUVELLE_ANGLETERRE, CORNOUILLERS, HERBES_HAUTES], 4, ASPHALTE, Lampe::Aucune, cite::batir) },
    // Les nations (H3), fermees tant que leurs lecteurs n'ont pas relu (voir `nations`).
    nation("village haudenosaunee", &[NOUVELLE_ANGLETERRE, MANOOMIN, GRAND_LAC], HERBE, nations::haudenosaunee),
    nation("village wampanoag", &[CAP_DE_SABLE, MARAIS_SALES], HERBE, nations::wampanoag),
    nation("village ojibwé", &[MANOOMIN, BOIS_DU_NORD, GRAND_LAC], HERBE, nations::ojibwe),
    nation("ville cherokee", &[FUMANTES, CORNOUILLERS], HERBE, nations::cherokee),
    nation("camp séminole", &[EVERGLADES, MANGROVE], HERBE, nations::seminole),
    nation("campement lakota", &[HERBES_COURTES, BADLANDS, SAPINS_NOIRS], HERBE, nations::lakota),
    nation("campement cheyenne", &[HERBES_COURTES, DUNES_HERBEUSES], HERBE, nations::cheyenne),
    nation("village mandan et hidatsa", &[HERBES_HAUTES, DUNES_HERBEUSES], HERBE, nations::mandan),
    nation("village pueblo", &[MESA, PLATEAU_ROUGE, GYPSE_BLANC], TERRE, nations::pueblo),
    nation("foyers diné", &[PLATEAU_ROUGE, GRAND_CANYON, MESA], TERRE, nations::dine),
    nation("village makah", &[FORET_PLUVIALE], HERBE, nations::makah),
    nation("village chinook", &[FORET_PLUVIALE, CASCADES], HERBE, nations::chinook),
];

/// Les cases du placement : un essai par case de 34 chunks, comme au Japon.
const CASES: Set = Set { name: "villages des USA", spacing: 34, separation: 8, salt: 0x0A5A_1870, spread: Spread::Linear, frequency: 1.0, exclusion: None };
/// Jusqu'ou un village s'etend autour de sa place.
pub(super) const RAYON: i32 = 84;

/// Le coffre d'une maison d'Amerique (voir `gen::chest_loot`).
pub const COFFRE: u8 = 26;
/// Ceux des petits lieux : la cale d'un baleinier, la cabane d'un trappeur, le coeur du labyrinthe.
pub const COFFRE_BALEINIER: u8 = 28;
pub const COFFRE_TRAPPEUR: u8 = 29;
pub const COFFRE_LABYRINTHE: u8 = 30;

// ---------------------------------------------------------------- les maquettes

pub(super) type Case = Option<(B, u8)>;

/// Un batiment dans son repere : la facade est en z = 0 et regarde vers les z negatifs ; y = 0 remplace le dessus du sol.
pub struct Maquette {
    pub dim: [i32; 3],
    pub(super) cases: Vec<Case>,
    /// L'enseigne (la case du panneau, son texte).
    pub(super) textes: Vec<([i32; 3], &'static str)>,
    pub(super) betes: Vec<([i32; 3], Espece)>,
    /// Le metier qu'on y exerce.
    pub(super) metier: Option<Metier>,
    /// La famille de son toit.
    pub(super) toit: usize,
    /// De combien de blocs il descend sous la rue (le metro).
    pub(super) creux: i32,
    /// Il n'a pas de fondations : un pont, une epave.
    pub(super) leger: bool,
}

pub(super) const X: u8 = 0;
pub(super) const MX: u8 = 1;
pub(super) const Z: u8 = 2;
pub(super) const MZ: u8 = 3;

pub(super) const CHENE: w::Essence = w::CHENE_BLANC;

impl Maquette {
    pub(super) fn new(l: i32, h: i32, p: i32) -> Maquette {
        Maquette { dim: [l, h, p], cases: vec![None; (l * h * p) as usize], textes: vec![], betes: vec![], metier: None, toit: BARDEAUX, creux: 0, leger: false }
    }

    /// Le milieu de sa facade, la ou l'on entre (x, z).
    pub(super) fn facade(&self) -> [i32; 2] {
        [self.dim[0] / 2, 0]
    }

    pub(super) fn rang(&self, p: [i32; 3]) -> Option<usize> {
        (0..3).all(|k| (0..self.dim[k]).contains(&p[k])).then(|| ((p[1] * self.dim[2] + p[2]) * self.dim[0] + p[0]) as usize)
    }

    pub(super) fn case(&self, p: [i32; 3]) -> Case {
        self.rang(p).and_then(|k| self.cases[k])
    }

    pub(super) fn met(&mut self, x: i32, y: i32, z: i32, b: B, m: u8) {
        if let Some(k) = self.rang([x, y, z]) {
            self.cases[k] = Some((b, m));
        }
    }

    pub(super) fn mets(&mut self, x: i32, y: i32, z: i32, b: B) {
        self.met(x, y, z, b, 0);
    }

    /// Une boite pleine, bornes comprises.
    pub(super) fn plein(&mut self, a: [i32; 3], z: [i32; 3], b: B) {
        for y in a[1]..=z[1] {
            for k in a[2]..=z[2] {
                for x in a[0]..=z[0] {
                    self.mets(x, y, k, b);
                }
            }
        }
    }

    /// Les quatre murs d'une piece.
    pub(super) fn murs(&mut self, a: [i32; 3], z: [i32; 3], b: B) {
        self.plein(a, [z[0], z[1], a[2]], b);
        self.plein([a[0], a[1], z[2]], z, b);
        self.plein(a, [a[0], z[1], z[2]], b);
        self.plein([z[0], a[1], a[2]], z, b);
    }

    pub(super) fn porte(&mut self, x: i32, y: i32, z: i32, e: w::Essence, dir: u8) {
        self.met(x, y, z, w::door(e), dir << DOOR_FACING);
        self.met(x, y + 1, z, w::door(e), dir << DOOR_FACING | DOOR_UPPER);
    }

    /// Une lanterne pendue au plafond.
    pub(super) fn pend(&mut self, x: i32, y: i32, z: i32) {
        self.met(x, y, z, LANTERN, 1);
    }

    pub(super) fn lit(&mut self, x: i32, y: i32, z: i32, dir: u8) {
        let d = DIRS4[dir as usize];
        self.met(x, y, z, LIT, dir | BED_PAIR);
        self.met(x + d[0], y, z + d[2], LIT, dir | BED_PAIR | BED_HEAD);
    }

    /// Un toit a deux pans, faitage le long de x, du bord avant `z0` au bord arriere `z1`, deborde d'un bloc de chaque
    /// cote s'il y a la place ; les pignons se ferment en `mur`.
    pub(super) fn toit_x(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, mur: B) {
        let mut k = 0;
        while z0 + k <= z1 - k {
            let (a, b) = (z0 + k, z1 - k);
            for x in x0..=x1 {
                if a == b {
                    self.mets(x, y + k, a, forme(self.toit, SLAB));
                } else {
                    self.met(x, y + k, a, forme(self.toit, STAIRS), Z);
                    self.met(x, y + k, b, forme(self.toit, STAIRS), MZ);
                }
            }
            for z in a + 1..b {
                for x in [x0 + 1, x1 - 1] {
                    self.mets(x, y + k, z, mur);
                }
                for x in x0 + 2..x1 - 1 {
                    self.mets(x, y + k, z, AIR);
                }
            }
            k += 1;
        }
    }

    /// De meme, faitage le long de z.
    pub(super) fn toit_z(&mut self, x0: i32, x1: i32, z0: i32, z1: i32, y: i32, mur: B) {
        let mut k = 0;
        while x0 + k <= x1 - k {
            let (a, b) = (x0 + k, x1 - k);
            for z in z0..=z1 {
                if a == b {
                    self.mets(a, y + k, z, forme(self.toit, SLAB));
                } else {
                    self.met(a, y + k, z, forme(self.toit, STAIRS), X);
                    self.met(b, y + k, z, forme(self.toit, STAIRS), MX);
                }
            }
            for x in a + 1..b {
                for z in [z0 + 1, z1 - 1] {
                    self.mets(x, y + k, z, mur);
                }
                for z in z0 + 2..z1 - 1 {
                    self.mets(x, y + k, z, AIR);
                }
            }
            k += 1;
        }
    }

    pub(super) fn enseigne(&mut self, x: i32, y: i32, z: i32, texte: &'static str) {
        self.met(x, y, z, w::wall_sign(CHENE), MZ);
        self.textes.push(([x, y, z], texte));
    }
}

/// Une forme taillee d'une famille de pierre, ou de bardeaux.
pub(super) fn forme(famille: usize, f: u8) -> B {
    ishi::id(famille, f).expect("cette famille a cette forme")
}

pub(super) fn clin(c: u8) -> B {
    ishi::block(CLIN + c as usize)
}

/// Ce que montre l'arriere-boutique d'un metier, et son enseigne.
pub(super) fn etalage(m: Metier) -> (&'static str, [B; 4]) {
    let rang = (m - crate::registre::PAYS) as usize;
    match rang {
        1 => ("BLACKSMITH", [ANVIL, FURNACE, ishi::block(ishi::TOLE_ONDULEE), TARU]),
        2 => ("GENERAL STORE", [TARU, BALLE_COTON, BOOKSHELF, TARU]),
        3 => ("CARPENTER", [w::log(CHENE), w::planks(w::HICKORY), RONDINS, w::planks(w::PONDEROSA)]),
        5 => ("FLOUR & GRAIN", [BOTTE_BLE, TARU, BOTTE_BLE, BOTTE_BLE]),
        6 => ("DRY GOODS", [crate::dyes::wool(14), BALLE_COTON, crate::dyes::wool(11), crate::dyes::wool(4)]),
        7 => ("FURS & TRAPS", [crate::dyes::wool(12), TARU, crate::dyes::wool(8), RONDINS]),
        8 => ("ASSAY OFFICE", [GRAVIER_OR, TARU, BLOC_BORAX, BLOC_TURQUOISE]),
        9 => ("DOCTOR", [BOOKSHELF, TARU, BOOKSHELF, crate::dyes::wool(0)]),
        11 => ("TELEGRAPH", [BOOKSHELF, NOTE, TARU, BOOKSHELF]),
        12 => ("SALOON", [TARU, TARU, TABLE_FERME, TARU]),
        13 => ("FISH & LOBSTER", [TARU, CASIER_HOMARDS, TARU, CASIER_HOMARDS]),
        14 => ("MUSIC", [NOTE, BOOKSHELF, TABOURET, NOTE]),
        15 => ("RAILROAD", [IRON_BLOCK, TARU, w::log(CHENE), TARU]),
        _ => ("OPEN", [TARU; 4]),
    }
}

/// Une boutique de la grand-rue : un trottoir de bois sous un auvent, une fausse facade plus haute que le toit, le
/// comptoir et le poste du metier, et derriere, la chambre de qui la tient.
pub(super) fn boutique(metier: Metier, couleur: u8, graine: u32) -> Maquette {
    let f = super::metiers::fiche(metier).expect("un metier des USA");
    let haut = 7 + (graine % 2) as i32;
    let mut q = Maquette::new(9, haut + 2, 12);
    let (bois, mur, cadre) = (w::planks(CHENE), clin(couleur), clin(if couleur == 0 { 7 } else { 0 }));
    q.plein([0, 0, 0], [8, 0, 11], bois);
    q.plein([0, 1, 0], [8, haut + 1, 11], AIR);
    // L'auvent et ses poteaux.
    for x in [0, 8] {
        q.plein([x, 1, 0], [x, 3, 0], w::fence(CHENE));
    }
    q.plein([0, 4, 0], [8, 4, 1], w::slab(CHENE));
    // Les murs, la fausse facade et sa corniche.
    q.murs([0, 1, 2], [8, 4, 11], mur);
    q.plein([0, 1, 2], [8, haut - 1, 2], mur);
    for x in [0, 8] {
        q.plein([x, 1, 2], [x, haut, 2], cadre);
    }
    q.plein([0, haut, 2], [8, haut, 2], cadre);
    q.plein([2, haut + 1, 2], [6, haut + 1, 2], forme(CLIN + if couleur == 0 { 7 } else { 0 }, SLAB));
    // Le toit plat, sous la facade.
    q.plein([0, 5, 3], [8, 5, 11], forme(BARDEAUX, SLAB));
    // La porte et les vitrines.
    q.porte(4, 1, 2, CHENE, Z);
    for x in [1, 2, 6, 7] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
    }
    q.enseigne(4, 3, 1, etalage(metier).0);
    // Un banc sous l'auvent.
    if graine & 4 == 0 {
        q.met(1, 1, 1, crate::apport::BANC, MZ);
        q.met(2, 1, 1, crate::apport::BANC, MZ);
    }
    // Le comptoir : le poste au milieu, la lampe au bout.
    for x in 2..=5 {
        q.mets(x, 1, 6, w::planks(w::HICKORY));
    }
    q.met(4, 1, 6, f.poste, MZ);
    q.mets(2, 2, 6, LANTERN);
    let decor = etalage(metier).1;
    for (k, (x, z)) in [(1, 4), (7, 5), (7, 4), (1, 5)].into_iter().enumerate() {
        q.mets(x, 1, z, decor[k]);
    }
    q.mets(7, 2, 4, decor[3]);
    q.pend(4, 4, 4);
    // La cloison et la chambre.
    q.plein([1, 1, 8], [7, 4, 8], bois);
    q.porte(6, 1, 8, CHENE, Z);
    q.lit(2, 1, 10, MX);
    q.mets(4, 1, 10, CHEST);
    q.met(4, 1, 10, CHEST, COFFRE);
    q.mets(1, 1, 9, w::planks(CHENE));
    q.mets(1, 2, 9, LANTERN);
    q.plein([4, 2, 11], [5, 3, 11], GLASS);
    q.metier = Some(metier);
    q
}

/// Le saloon : deux niveaux, un balcon, le poele du cuisinier, des tables, un escalier et deux chambres.
pub(super) fn saloon(graine: u32) -> Maquette {
    let mut q = Maquette::new(13, 13, 14);
    let (bois, mur, cadre) = (w::planks(CHENE), clin([14, 1, 12][(graine % 3) as usize]), clin(0));
    q.plein([0, 0, 0], [12, 0, 13], bois);
    q.plein([0, 1, 0], [12, 12, 13], AIR);
    for x in [0, 4, 8, 12] {
        q.plein([x, 1, 0], [x, 4, 0], w::fence(CHENE));
        q.mets(x, 6, 0, w::fence(CHENE));
    }
    q.plein([0, 5, 0], [12, 5, 1], bois);
    q.plein([0, 6, 0], [12, 6, 0], w::fence(CHENE));
    for x in [0, 12] {
        q.mets(x, 6, 1, w::fence(CHENE));
    }
    q.murs([0, 1, 2], [12, 9, 13], mur);
    q.plein([1, 5, 3], [11, 5, 12], bois);
    q.plein([0, 10, 2], [12, 11, 2], mur);
    for x in [0, 12] {
        q.plein([x, 1, 2], [x, 11, 2], cadre);
    }
    q.plein([0, 12, 2], [12, 12, 2], forme(CLIN, SLAB));
    q.plein([0, 10, 3], [12, 10, 13], forme(BARDEAUX, SLAB));
    q.porte(6, 1, 2, w::HICKORY, Z);
    q.porte(6, 6, 2, w::HICKORY, Z);
    for x in [2, 3, 9, 10] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
        q.plein([x, 7, 2], [x, 8, 2], GLASS);
    }
    for z in [5, 9] {
        for x in [0, 12] {
            q.plein([x, 2, z], [x, 3, z + 1], GLASS);
            q.plein([x, 7, z], [x, 8, z], GLASS);
        }
    }
    q.enseigne(6, 3, 1, "SALOON");
    // Le bar, le poele, les tonneaux.
    for x in 2..=6 {
        q.mets(x, 1, 10, w::planks(w::HICKORY));
    }
    q.mets(2, 2, 10, LANTERN);
    q.met(3, 1, 12, POSTE_CUISINIER, MZ);
    q.mets(5, 1, 12, TARU);
    q.mets(1, 1, 12, TARU);
    q.mets(1, 2, 12, TARU);
    // Les tables et leurs tabourets.
    for (x, z) in [(3, 6), (8, 5)] {
        q.mets(x, 1, z, w::fence(w::HICKORY));
        q.mets(x, 2, z, w::plate(w::HICKORY));
        q.met(x - 1, 1, z, w::stairs(CHENE), MX);
        q.met(x + 1, 1, z, w::stairs(CHENE), X);
    }
    for (x, y, z) in [(3, 4, 8), (8, 4, 8), (6, 4, 4), (9, 9, 5), (4, 9, 5)] {
        q.pend(x, y, z);
    }
    // L'escalier, le long du mur de droite, qui monte vers la rue.
    for k in 0..5 {
        q.met(11, 1 + k, 11 - k, w::stairs(CHENE), MZ);
        q.plein([11, 2 + k, 11 - k], [11, 5 + k.min(4), 11 - k], AIR);
        if k > 0 {
            q.plein([11, 1, 11 - k], [11, k, 11 - k], bois);
        }
    }
    q.plein([11, 5, 8], [11, 5, 11], AIR);
    q.met(11, 5, 7, w::stairs(CHENE), MZ);
    // L'etage : le couloir, deux chambres.
    q.plein([10, 6, 8], [10, 6, 12], w::fence(CHENE));
    q.plein([1, 6, 8], [8, 9, 8], bois);
    q.plein([5, 6, 8], [5, 9, 12], bois);
    q.plein([9, 6, 8], [9, 9, 12], bois);
    q.porte(3, 6, 8, CHENE, Z);
    q.porte(7, 6, 8, CHENE, Z);
    q.lit(2, 6, 11, MX);
    q.lit(7, 6, 11, MX);
    for (x, z) in [(4, 12), (8, 12), (2, 4)] {
        q.mets(x, 6, z, w::planks(w::HICKORY));
        q.mets(x, 7, z, LANTERN);
    }
    q.met(8, 6, 4, CHEST, COFFRE);
    q.metier = Some(crate::trade::profession_of_site(POSTE_CUISINIER).unwrap());
    q
}

/// Une maison de planches : un perron, deux lits a courtepointe, un fourneau et sa cheminee de brique.
pub(super) fn maison(couleur: u8, graine: u32) -> Maquette {
    let mut q = Maquette::new(11, 11, 11);
    let (bois, mur, coin) = (w::planks(CHENE), clin(couleur), clin(0));
    // La terre nue autour de la maison reste celle du terrain.
    q.plein([1, 0, 0], [9, 0, 9], bois);
    q.plein([0, 1, 0], [10, 10, 10], AIR);
    q.murs([1, 1, 2], [9, 4, 9], mur);
    for (x, z) in [(1, 2), (9, 2), (1, 9), (9, 9)] {
        q.plein([x, 1, z], [x, 4, z], coin);
    }
    for x in [1, 5, 9] {
        q.plein([x, 1, 0], [x, 3, 0], w::fence(CHENE));
    }
    q.plein([1, 4, 0], [9, 4, 0], w::slab(CHENE));
    q.plein([1, 4, 1], [9, 4, 1], w::slab(CHENE));
    q.toit_x(0, 10, 1, 10, 5, mur);
    q.porte(5, 1, 2, CHENE, Z);
    for x in [3, 7] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
        q.plein([x, 2, 9], [x, 3, 9], GLASS);
    }
    q.plein([9, 2, 4], [9, 3, 4], GLASS);
    // Dedans.
    q.lit(3, 1, 8, MX);
    q.lit(3, 1, 6, MX);
    q.met(7, 1, 8, CHEST, COFFRE);
    q.mets(2, 1, 3, w::planks(w::HICKORY));
    q.mets(2, 2, 3, LANTERN);
    q.mets(7, 1, 5, w::fence(w::HICKORY));
    q.mets(7, 2, 5, w::plate(w::HICKORY));
    q.met(7, 1, 4, w::stairs(CHENE), MZ);
    q.met(8, 1, 7, FURNACE, crate::ro::meta(1, false));
    // Une poutre porte la lampe : le toit est trop haut.
    q.plein([2, 4, 6], [8, 4, 6], w::planks(w::HICKORY));
    q.pend(5, 3, 6);
    let brique = ishi::block(ishi::BRIQUE_ROUGE);
    q.plein([8, 2, 7], [8, 9, 7], brique);
    // Sous le porche, de quoi passer la soiree.
    let siege = if graine & 2 == 0 { crate::apport::FAUTEUIL_BASCULE } else { crate::apport::BANC };
    q.met(7, 1, 1, siege, MZ);
    q.met(8, 1, 1, siege, MZ);
    if graine & 1 == 1 {
        // Un jardinet sous la fenetre.
        q.mets(2, 1, 1, crate::flowers::START + (graine >> 3) % 5);
    }
    q
}

/// Une maison de terre : la prairie n'a pas d'arbres, on empile ses mottes de gazon ; de l'herbe pousse sur le toit.
pub(super) fn maison_de_terre() -> Maquette {
    let mut q = Maquette::new(9, 7, 9);
    q.plein([0, 0, 0], [8, 0, 8], crate::tsuika::MICHI);
    q.plein([0, 1, 0], [8, 6, 8], AIR);
    q.murs([0, 1, 1], [8, 3, 8], DIRT);
    for z in 1..=8 {
        for x in 0..=8 {
            q.mets(x, 4, z, if x == 0 || x == 8 { GRASS } else { DIRT });
            if (2..=6).contains(&x) {
                q.mets(x, 5, z, GRASS);
            } else if x == 1 || x == 7 {
                q.mets(x, 4, z, GRASS);
            }
        }
    }
    for x in 1..=7 {
        for z in 2..=7 {
            q.mets(x, 4, z, w::planks(w::PONDEROSA));
            if !(2..=6).contains(&x) {
                q.mets(x, 5, z, GRASS);
            }
        }
    }
    q.porte(4, 1, 1, w::PONDEROSA, Z);
    q.mets(2, 2, 1, GLASS);
    q.mets(6, 2, 1, GLASS);
    q.lit(2, 1, 7, MX);
    q.met(6, 1, 7, CHEST, COFFRE);
    q.met(7, 1, 4, FURNACE, crate::ro::meta(1, false));
    q.pend(4, 3, 5);
    q.mets(1, 1, 3, w::planks(w::PONDEROSA));
    q.mets(1, 2, 3, LANTERN);
    q
}

/// L'ecole, blanche, a clocheton : le pupitre devant, des bancs, un poele, et la chambre de l'instituteur.
pub(super) fn ecole() -> Maquette {
    let mut q = Maquette::new(11, 17, 17);
    let (bois, mur) = (w::planks(CHENE), clin(0));
    q.plein([1, 0, 0], [9, 0, 15], bois);
    q.plein([0, 1, 0], [10, 16, 16], AIR);
    q.murs([1, 1, 2], [9, 5, 15], mur);
    q.toit_z(0, 10, 1, 16, 6, mur);
    // Le clocheton, sur la porte.
    q.plein([4, 6, 2], [6, 12, 4], mur);
    q.plein([5, 6, 3], [5, 12, 3], AIR);
    for (x, z) in [(5, 2), (5, 4), (4, 3), (6, 3)] {
        q.plein([x, 10, z], [x, 11, z], w::fence(CHENE));
    }
    q.mets(5, 10, 3, LANTERN);
    q.mets(5, 9, 3, bois);
    for (z, m) in [(2, Z), (4, MZ)] {
        for x in 4..=6 {
            q.met(x, 13, z, forme(BARDEAUX, STAIRS), m);
        }
    }
    q.met(4, 13, 3, forme(BARDEAUX, STAIRS), X);
    q.met(6, 13, 3, forme(BARDEAUX, STAIRS), MX);
    q.mets(5, 13, 3, forme(BARDEAUX, BLOCK));
    q.mets(5, 14, 3, forme(BARDEAUX, BLOCK));
    q.mets(5, 15, 3, w::fence(CHENE));
    q.porte(5, 1, 2, CHENE, Z);
    q.enseigne(5, 3, 1, "SCHOOL");
    for z in [5, 8, 11] {
        for x in [1, 9] {
            q.plein([x, 2, z], [x, 4, z], GLASS);
        }
    }
    // Les bancs, l'allee au milieu, le tableau d'ardoise.
    for z in [4, 6, 8] {
        for x in [2, 3, 7, 8] {
            q.met(x, 1, z, w::stairs(w::HICKORY), MZ);
        }
    }
    q.plein([2, 1, 12], [8, 5, 12], bois);
    q.plein([3, 2, 12], [6, 3, 12], ishi::block(ishi::ARDOISE_BLEUE));
    q.met(5, 1, 10, POSTE_INSTITUTRICE, MZ);
    q.mets(2, 1, 11, BOOKSHELF);
    q.mets(2, 2, 11, LANTERN);
    q.porte(8, 1, 12, CHENE, Z);
    q.lit(3, 1, 14, MX);
    q.met(5, 1, 14, CHEST, COFFRE);
    q.mets(2, 1, 13, BOOKSHELF);
    q.mets(2, 2, 13, LANTERN);
    q.plein([5, 2, 15], [6, 3, 15], GLASS);
    q.metier = crate::trade::profession_of_site(POSTE_INSTITUTRICE);
    q
}

/// La grange rouge : le foin, la barre d'attache, deux stalles, un lit dans la sellerie ; derriere, le corral.
pub(super) fn grange() -> Maquette {
    use super::betes as bt;
    let mut q = Maquette::new(13, 13, 24);
    let (rouge, blanc, bois) = (clin(14), clin(0), w::planks(CHENE));
    q.plein([1, 0, 1], [11, 0, 12], crate::tsuika::MICHI);
    q.plein([0, 1, 0], [12, 12, 13], AIR);
    q.murs([1, 1, 1], [11, 5, 12], rouge);
    for (x, z) in [(1, 1), (11, 1), (1, 12), (11, 12)] {
        q.plein([x, 1, z], [x, 5, z], blanc);
    }
    q.toit_z(0, 12, 0, 13, 6, rouge);
    // Les grandes portes, ouvertes, et leur cadre blanc ; la lucarne du fenil.
    for z in [1, 12] {
        q.plein([4, 1, z], [8, 4, z], blanc);
        q.plein([5, 1, z], [7, 3, z], AIR);
    }
    q.plein([5, 6, 1], [7, 8, 1], blanc);
    q.plein([6, 7, 1], [6, 7, 1], GLASS);
    for (x, z, n) in [(2, 10, 3), (2, 11, 2), (3, 11, 2), (10, 11, 3), (9, 11, 1), (10, 10, 1)] {
        q.plein([x, 1, z], [x, n, z], BOTTE_BLE);
    }
    // La sellerie : le lit, le coffre.
    q.plein([8, 1, 5], [8, 3, 5], bois);
    q.lit(9, 1, 3, X);
    q.met(10, 1, 5, CHEST, COFFRE);
    q.mets(9, 1, 5, bois);
    q.mets(9, 2, 5, LANTERN);
    q.met(3, 1, 4, POSTE_ELEVEUR, X);
    // Le corral.
    for x in 0..=12 {
        q.mets(x, 1, 23, w::fence(CHENE));
    }
    for z in 13..=23 {
        for x in [0, 12] {
            q.mets(x, 1, z, w::fence(CHENE));
        }
    }
    for x in [1, 2, 3, 4, 8, 9, 10, 11] {
        q.mets(x, 1, 13, w::fence(CHENE));
    }
    q.plein([1, 2, 14], [11, 4, 22], AIR);
    q.plein([1, 1, 14], [11, 1, 22], AIR);
    q.mets(2, 1, 21, BOTTE_BLE);
    q.mets(10, 0, 21, WATER);
    q.mets(9, 0, 21, WATER);
    q.betes = vec![([3, 1, 16], bt::VACHE), ([6, 1, 18], bt::VACHE), ([9, 1, 16], bt::VACHE), ([5, 1, 20], bt::MOUTON), ([8, 1, 20], bt::MOUTON)];
    q.metier = crate::trade::profession_of_site(POSTE_ELEVEUR);
    q
}

/// La ferme : le bati du pressoir a graines, un poulailler, et le champ clos de mais, de haricots et de courges.
pub(super) fn ferme(graine: u32) -> Maquette {
    let mut q = Maquette::new(13, 6, 15);
    champ_dans(&mut q, [0, 4], [12, 14], &[[MAIS, HARICOT, COURGE], [BLE, BLE, BLE]][(graine % 2) as usize]);
    q.plein([0, 1, 0], [12, 5, 3], AIR);
    q.plein([1, 0, 0], [5, 0, 3], w::planks(CHENE));
    for (x, z) in [(1, 0), (5, 0), (1, 3), (5, 3)] {
        q.plein([x, 1, z], [x, 3, z], w::fence(CHENE));
    }
    q.plein([1, 4, 0], [5, 4, 3], forme(BARDEAUX, SLAB));
    q.met(3, 1, 2, POSTE_FERMIER, MZ);
    q.mets(2, 1, 3, BOTTE_BLE);
    q.mets(4, 1, 3, TARU);
    // Le poulailler.
    for x in 7..=12 {
        for z in 0..=3 {
            if x == 7 || x == 12 || z == 0 {
                q.mets(x, 1, z, w::fence(CHENE));
            }
        }
    }
    q.met(9, 1, 0, w::gate(CHENE), MZ << DOOR_FACING);
    use super::betes as bt;
    q.betes = vec![([9, 1, 2], bt::POULE), ([10, 1, 2], bt::POULE), ([11, 1, 1], bt::DINDON)];
    q.metier = crate::trade::profession_of_site(POSTE_FERMIER);
    q
}

/// Un champ clos, mur, avec sa rigole au milieu.
pub(super) fn champ_dans(q: &mut Maquette, a: [i32; 2], z: [i32; 2], semis: &[B; 3]) {
    q.plein([a[0], 1, a[1]], [z[0], 3, z[1]], AIR);
    let milieu = (a[0] + z[0]) / 2;
    for k in a[1]..=z[1] {
        for x in a[0]..=z[0] {
            if x == a[0] || x == z[0] || k == a[1] || k == z[1] {
                q.mets(x, 1, k, w::fence(CHENE));
            } else if x == milieu && k > a[1] + 1 && k < z[1] - 1 {
                q.mets(x, 0, k, WATER);
            } else {
                let b = semis[(x - a[0]).rem_euclid(3) as usize];
                q.met(x, 0, k, FARMLAND, 7);
                let m = crate::blocks::crop_meta(CROP_RIPE);
                q.met(x, 1, k, b, m);
                if super::cultures::double_des(b).is_some() {
                    q.met(x, 2, k, b, m | DOOR_UPPER);
                }
            }
        }
    }
    q.met(milieu, 1, a[1], w::gate(CHENE), Z << DOOR_FACING);
}

pub(super) fn champ(graine: u32) -> Maquette {
    let mut q = Maquette::new(13, 4, 13);
    let semis = [[BLE, BLE, BLE], [MAIS, MAIS, MAIS], [MAIS, HARICOT, COURGE], [TOURNESOL, TOURNESOL, TOURNESOL], [COTON, COTON, COTON]][(graine % 5) as usize];
    champ_dans(&mut q, [0, 0], [12, 12], &semis);
    q
}

/// Le chateau d'eau : une cuve de bois cerclee, sur quatre pieds.
pub(super) fn chateau_d_eau() -> Maquette {
    let mut q = Maquette::new(7, 15, 7);
    let bois = w::planks(CHENE);
    for (x, z) in [(1, 1), (5, 1), (1, 5), (5, 5)] {
        q.mets(x, 0, z, ishi::block(ishi::CALCAIRE));
        q.plein([x, 1, z], [x, 6, z], w::log(CHENE));
    }
    for k in 2..=4 {
        for (x, z) in [(k, 1), (k, 5), (1, k), (5, k)] {
            q.mets(x, 3, z, w::fence(CHENE));
        }
    }
    q.plein([0, 7, 0], [6, 7, 6], w::slab(CHENE));
    q.plein([1, 7, 1], [5, 7, 5], bois);
    q.murs([1, 8, 1], [5, 10, 5], w::planks(w::PONDEROSA));
    q.plein([2, 8, 2], [4, 9, 4], WATER);
    q.plein([2, 10, 2], [4, 10, 4], AIR);
    for (a, z) in [(0, 6), (1, 5)] {
        let y = 11 + a;
        for k in a..=z {
            q.met(k, y, a, forme(BARDEAUX, STAIRS), Z);
            q.met(k, y, z, forme(BARDEAUX, STAIRS), MZ);
        }
        for k in a + 1..z {
            q.met(a, y, k, forme(BARDEAUX, STAIRS), X);
            q.met(z, y, k, forme(BARDEAUX, STAIRS), MX);
        }
    }
    q.plein([2, 13, 2], [4, 13, 4], forme(BARDEAUX, SLAB));
    q
}

/// L'eolienne : un pylone de bois, sa roue de pales et sa queue, qui tire l'eau dans un abreuvoir.
pub(super) fn eolienne() -> Maquette {
    let mut q = Maquette::new(7, 16, 7);
    let (pied, pale) = (w::fence(CHENE), w::planks(w::PONDEROSA));
    for y in 1..=10 {
        for (x, z) in if y < 6 { [(2, 2), (4, 2), (2, 4), (4, 4)] } else { [(3, 2), (3, 4), (2, 3), (4, 3)] } {
            q.mets(x, y, z, pied);
        }
        q.mets(3, y, 3, pied);
    }
    for y in [1, 5] {
        for (x, z) in [(3, 2), (3, 4), (2, 3), (4, 3)] {
            q.mets(x, y, z, pied);
        }
    }
    q.plein([3, 11, 2], [3, 11, 5], w::log(CHENE));
    for z in 2..=5 {
        q.met(3, 11, z, w::log(CHENE), 2);
    }
    // La roue : huit pales autour du moyeu, face a la rue.
    q.met(3, 11, 1, w::log(CHENE), 2);
    for (dx, dy) in [(0, 1), (0, 2), (0, 3), (0, -1), (0, -2), (0, -3), (1, 0), (2, 0), (3, 0), (-1, 0), (-2, 0), (-3, 0), (1, 1), (2, 2), (-1, 1), (-2, 2), (1, -1), (2, -2), (-1, -1), (-2, -2)] {
        q.mets(3 + dx, 11 + dy, 1, pale);
    }
    for y in 10..=12 {
        q.mets(3, y, 6, pale);
    }
    // L'abreuvoir.
    for x in 1..=5 {
        q.mets(x, 0, 5, WATER);
        q.mets(x, 0, 6, ishi::block(ishi::CALCAIRE));
        q.mets(x, 0, 4, ishi::block(ishi::CALCAIRE));
    }
    for x in [0, 6] {
        q.mets(x, 0, 5, ishi::block(ishi::CALCAIRE));
    }
    q
}

/// La place : la cloche sous son portique, le puits couvert, un chariot bache, la barre ou l'on attache les chevaux.
pub(super) fn place_centrale(graine: u32) -> Maquette {
    let mut q = Maquette::new(17, 8, 17);
    let sol = crate::tsuika::MICHI;
    for z in 0..17 {
        for x in 0..17 {
            q.mets(x, 0, z, if hash(x, 0x77, z, graine) % 5 == 0 { GRAVEL } else { sol });
        }
    }
    q.plein([0, 1, 0], [16, 7, 16], AIR);
    // La cloche.
    q.plein([7, 0, 7], [9, 0, 9], ishi::block(ishi::CALCAIRE_TAILLE));
    q.met(8, 1, 8, CLOCHE, 0);
    for (x, z) in [(7, 7), (9, 7), (7, 9), (9, 9)] {
        q.plein([x, 1, z], [x, 3, z], w::fence(CHENE));
    }
    for (k, m) in [(7, Z), (9, MZ)] {
        for x in 7..=9 {
            q.met(x, 4, k, forme(BARDEAUX, STAIRS), m);
        }
    }
    q.plein([7, 4, 8], [9, 4, 8], ishi::block(BARDEAUX));
    q.plein([7, 5, 8], [9, 5, 8], forme(BARDEAUX, SLAB));
    // Le puits.
    let pierre = forme(ishi::CALCAIRE, 3);
    for z in 12..=14 {
        for x in 2..=4 {
            q.mets(x, 0, z, ishi::block(ishi::CALCAIRE));
            q.mets(x, 1, z, pierre);
        }
    }
    q.mets(3, 0, 13, WATER);
    q.mets(3, 1, 13, AIR);
    for x in [2, 4] {
        q.plein([x, 2, 13], [x, 3, 13], w::fence(CHENE));
    }
    q.plein([2, 4, 12], [4, 4, 14], forme(BARDEAUX, SLAB));
    // Le chariot bache : le plateau sur ses roues, la bache de toile blanche, le timon.
    let (toile, bois) = (crate::dyes::wool(0), w::planks(w::HICKORY));
    for z in 2..=5 {
        for x in 11..=13 {
            q.mets(x, 1, z, bois);
            q.mets(x, 2, z, AIR);
        }
        for x in [10, 14] {
            q.mets(x, 2, z, w::slab(w::HICKORY));
            q.mets(x, 3, z, toile);
        }
        q.plein([11, 4, z], [13, 4, z], toile);
    }
    for z in [2, 5] {
        for x in [10, 14] {
            q.met(x, 1, z, w::log(w::HICKORY), 1);
        }
    }
    q.mets(12, 2, 4, TARU);
    q.mets(11, 2, 5, BALLE_COTON);
    q.mets(12, 1, 1, w::fence(w::HICKORY));
    q.mets(12, 1, 0, w::fence(w::HICKORY));
    // La barre d'attache et l'auge.
    for x in 11..=14 {
        q.mets(x, 1, 13, w::fence(CHENE));
    }
    for x in 11..=13 {
        q.mets(x, 0, 14, WATER);
    }
    for (x, z) in [(1, 1), (15, 15)] {
        q.plein([x, 1, z], [x, 3, z], w::fence(CHENE));
        q.mets(x, 4, z, LANTERN);
    }
    q
}

// ---------------------------------------------------------------- le village

/// Un batiment pose.
pub struct Bati {
    pub pose: Placed,
    pub(super) gabarit: Template,
    pub maquette: Rc<Maquette>,
}

pub struct Village {
    pub sorte: &'static Sorte,
    /// Sa place : le milieu, et le sol.
    pub site: [i32; 3],
    pub batis: Vec<Bati>,
    /// Les rues : des rectangles (x0, z0, x1, z1) qui suivent le sol.
    pub rues: Vec<[i32; 4]>,
    /// Les reverberes, au bord des rues.
    pub(super) lampes: Vec<[i32; 2]>,
}

/// Le chantier d'un village : son repere (u le long de la grand-rue, v en travers) et ce qui est deja bati.
pub(super) struct Chantier<'a> {
    pub(super) seed: Seed,
    pub(super) graine: u32,
    pub(super) rng: Rng,
    pub(super) site: [i32; 2],
    pub(super) axe: u8,
    pub(super) sol: &'a dyn Fn(i32, i32) -> i32,
    pub(super) v: Village,
}

impl Chantier<'_> {
    /// Du repere du village a celui du monde.
    pub(super) fn monde(&self, u: i32, v: i32) -> [i32; 2] {
        let t = transform([u, 0, v], 0, self.axe);
        [self.site[0] + t[0], self.site[1] + t[2]]
    }

    /// Le rectangle du monde entre deux coins du repere.
    pub(super) fn cadre(&self, a: [i32; 2], b: [i32; 2]) -> [i32; 4] {
        let (p, q) = (self.monde(a[0], a[1]), self.monde(b[0], b[1]));
        [p[0].min(q[0]), p[1].min(q[1]), p[0].max(q[0]), p[1].max(q[1])]
    }

    pub(super) fn hauteur(&self, u: i32, v: i32) -> i32 {
        let p = self.monde(u, v);
        (self.sol)(p[0], p[1])
    }

    /// Pose `q`, la facade vers `tour` (0 : vers les v negatifs, puis par quarts de tour), sur le rectangle dont `coin`
    /// est le plus petit coin. `devant` : le point de la rue qu'il regarde. Non si le sol ne s'y prete pas.
    pub(super) fn poser(&mut self, q: &Rc<Maquette>, coin: [i32; 2], tour: u8, devant: [i32; 2]) -> bool {
        let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
        let bout = [coin[0] + l - 1, coin[1] + p - 1];
        let mer = self.seed.sea();
        let rue = self.hauteur(devant[0], devant[1]);
        let hs = [self.hauteur((coin[0] + bout[0]) / 2, (coin[1] + bout[1]) / 2), self.hauteur(coin[0], coin[1]), self.hauteur(bout[0], bout[1]), self.hauteur(coin[0], bout[1]), self.hauteur(bout[0], coin[1])];
        if !self.v.sorte.plat && (rue <= mer || hs.iter().any(|h| *h < mer || (h - rue).abs() > 9)) {
            return false;
        }
        let y = if self.v.sorte.plat { self.v.site[1] } else { (2 * rue + hs[0]).div_euclid(3) }.max(mer + 1);
        let c = self.cadre(coin, bout);
        let rot = (tour + self.axe) & 3;
        let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
        let t = transform(hi, 0, rot);
        let y = y - q.creux;
        let origin = [c[0] - t[0].min(0), y, c[1] - t[2].min(0)];
        let pose = Placed { t: 0, origin, rot, lo: [c[0], y, c[1]], hi: [c[2], y + hi[1], c[3]], depth: 0, seed: self.graine };
        debug_assert_eq!((pose.world(hi)[0], pose.world(hi)[2]), (origin[0] + t[0], origin[2] + t[2]));
        if self.v.batis.iter().any(|b| b.pose.lo[0] <= c[2] && b.pose.hi[0] >= c[0] && b.pose.lo[2] <= c[3] && b.pose.hi[2] >= c[1]) {
            return false;
        }
        self.v.batis.push(Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: true }, maquette: q.clone() });
        true
    }

    /// Pose `q` sous ce qui est deja bati, a la profondeur qu'il veut (la ligne abandonnee de la grande ville).
    pub(super) fn dessous(&mut self, q: &Rc<Maquette>, coin: [i32; 2]) {
        let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
        let c = self.cadre(coin, [coin[0] + hi[0], coin[1] + hi[2]]);
        let t = transform(hi, 0, self.axe);
        let y = self.v.site[1] - q.creux;
        if y < 3 {
            return;
        }
        let origin = [c[0] - t[0].min(0), y, c[1] - t[2].min(0)];
        let pose = Placed { t: 0, origin, rot: self.axe, lo: [c[0], y, c[1]], hi: [c[2], y + hi[1], c[3]], depth: 0, seed: self.graine };
        self.v.batis.push(Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: false }, maquette: q.clone() });
    }

    /// Une rangee de lots le long d'une rue : `grande` (la grand-rue) ou la rue en croix ; `sens` : vers quel bout ;
    /// `cote` : de quel cote. Part a `debut` et rend ou elle s'arrete, et les maquettes qui n'ont pas trouve de place.
    pub(super) fn rangee(&mut self, grande: bool, sens: i32, cote: i32, debut: i32, recul: i32, lots: Vec<Rc<Maquette>>) -> (i32, Vec<Rc<Maquette>>) {
        let (mut k, mut restent) = (debut, Vec::new());
        let mut fin = debut;
        for q in lots {
            let (l, p) = (q.dim[0], q.dim[2]);
            let mut pose = false;
            for _ in 0..4 {
                if k + l > RAYON - 8 {
                    break;
                }
                let long = if sens > 0 { k } else { -(k + l - 1) };
                let large = if cote > 0 { recul } else { -(recul + p - 1) };
                let milieu = long + l / 2;
                let (coin, devant, tour) = if grande {
                    ([long, large], [milieu, 0], if cote > 0 { 0 } else { 2 })
                } else {
                    ([large, long], [0, milieu], if cote > 0 { 3 } else { 1 })
                };
                if self.poser(&q, coin, tour, devant) {
                    pose = true;
                    break;
                }
                k += 4;
            }
            if pose {
                k += l + 2;
                fin = k;
            } else {
                restent.push(q);
            }
        }
        (fin, restent)
    }
}

/// La ville de la prairie, vers 1870 : dix commerces sur la grand-rue, dont le saloon, des maisons de planches et de
/// terre, l'ecole, la grange, la ferme, le chateau d'eau et l'eolienne. Les treize metiers y ont chacun leur poste.
pub(super) fn prairie(c: &mut Chantier) {
    use super::metiers::tous;
    let g = c.graine;
    let couleurs = [0u8, 4, 3, 8, 5, 12, 11, 0, 13, 1];
    let place = Rc::new(place_centrale(g));
    // Les commerces : le marchand a l'angle, les autres dans un ordre tire au sort.
    let a_part = [POSTE_FERMIER, POSTE_ELEVEUR, POSTE_INSTITUTRICE, POSTE_CUISINIER, POSTE_MARCHAND];
    let mut metiers: Vec<Metier> = tous().take(super::metiers::PRAIRIE).filter(|m| !a_part.contains(&super::metiers::fiche(*m).unwrap().poste)).collect();
    for i in (1..metiers.len()).rev() {
        metiers.swap(i, c.rng.range(0, i as i32 + 1) as usize);
    }
    metiers.insert(0, crate::trade::profession_of_site(POSTE_MARCHAND).unwrap());
    let mut lots: Vec<Rc<Maquette>> = metiers.iter().enumerate().map(|(k, m)| Rc::new(boutique(*m, couleurs[(k + g as usize) % 10], g >> k))).collect();
    lots.insert(1, Rc::new(saloon(g)));
    for k in 0..8 {
        lots.push(Rc::new(if k % 3 == 2 { maison_de_terre() } else { maison(couleurs[(k * 3 + g as usize) % 10], g >> k) }));
    }
    // La rue en croix : l'ecole et la grange, la ferme et les champs, puis ce qui n'a pas trouve de place.
    let croix: [Vec<Rc<Maquette>>; 4] = [
        vec![Rc::new(ecole()), Rc::new(champ(g >> 3))],
        vec![Rc::new(grange()), Rc::new(eolienne())],
        vec![Rc::new(ferme(g)), Rc::new(champ(g >> 5)), Rc::new(maison_de_terre())],
        vec![Rc::new(chateau_d_eau()), Rc::new(maison(0, g)), Rc::new(champ(g >> 7))],
    ];
    deux_rues(c, place, lots, croix);
}

/// Le plan commun des villes et des villages : la place (17 sur 17), la grand-rue et ses `lots` a tour de role des deux
/// cotes, la rue en croix ; ce qui ne trouve pas de place s'essaie plus loin.
pub(super) fn deux_rues(c: &mut Chantier, place: Rc<Maquette>, lots: Vec<Rc<Maquette>>, croix: [Vec<Rc<Maquette>>; 4]) {
    // La place d'abord : elle borde les quatre rues.
    c.poser(&place, [-8, -8], 0, [0, 0]);
    // Les quatre rangees de la grand-rue, a tour de role.
    let mut rangs: [Vec<Rc<Maquette>>; 4] = Default::default();
    for (k, q) in lots.into_iter().enumerate() {
        rangs[k % 4].push(q);
    }
    let cotes = [(1, 1), (-1, -1), (1, -1), (-1, 1)];
    let (mut bouts, mut restent) = ([10i32, 10], Vec::new());
    for (rang, (sens, cote)) in rangs.into_iter().zip(cotes) {
        let (fin, r) = c.rangee(true, sens, cote, 10, 4, rang);
        let b = &mut bouts[(sens < 0) as usize];
        *b = (*b).max(fin);
        restent.extend(r);
    }
    let mut travers = [20i32, 20];
    let mut dehors = Vec::new();
    for (k, (mut rang, (sens, cote))) in croix.into_iter().zip(cotes).enumerate() {
        if k == 3 {
            rang.append(&mut restent);
        }
        let (fin, r) = c.rangee(false, sens, cote, 20, 4, rang);
        let b = &mut travers[(sens < 0) as usize];
        *b = (*b).max(fin);
        dehors.extend(r);
    }
    // Un dernier essai, au bout de la grand-rue.
    for (sens, cote) in cotes {
        let debut = bouts[(sens < 0) as usize];
        let (fin, r) = c.rangee(true, sens, cote, debut, 4, std::mem::take(&mut dehors));
        let b = &mut bouts[(sens < 0) as usize];
        *b = (*b).max(fin);
        dehors = r;
    }
    // Les rues, et leurs reverberes.
    for (a, z) in [([9, -3], [bouts[0], 3]), ([-bouts[1], -3], [-9, 3])] {
        c.v.rues.push(c.cadre(a, z));
    }
    for (a, z) in [([-2, 9], [2, travers[0]]), ([-2, -travers[1]], [2, -9])] {
        c.v.rues.push(c.cadre(a, z));
    }
    for k in (14..bouts[0].max(bouts[1])).step_by(12) {
        for (u, v, ok) in [(k, 3, k < bouts[0]), (-k, -3, k < bouts[1])] {
            if ok {
                c.v.lampes.push(c.monde(u, v));
            }
        }
    }
    for k in (24..travers[0].max(travers[1])).step_by(14) {
        for (u, v, ok) in [(2, k, k < travers[0]), (-2, -k, k < travers[1])] {
            if ok {
                c.v.lampes.push(c.monde(u, v));
            }
        }
    }
}

/// Batit un village de cette sorte autour de ce point, quel que soit le terrain.
pub fn batir(seed: Seed, sorte: &'static Sorte, x: i32, z: i32) -> Village {
    let vues: RefCell<HashMap<(i32, i32), i32>> = Default::default();
    let sol = |x: i32, z: i32| *vues.borrow_mut().entry((x, z)).or_insert_with(|| super::relief::colonne(seed, x, z).h);
    let graine = hash(x, 0x7A1, z, seed.n);
    let v = Village { sorte, site: [x, sol(x, z), z], batis: vec![], rues: vec![], lampes: vec![] };
    let mut c = Chantier { seed, graine, rng: Rng::new(graine as u64), site: [x, z], axe: (graine >> 9 & 1) as u8, sol: &sol, v };
    (sorte.batir)(&mut c);
    c.v
}

/// La sorte de village qui se fonde ici : la contree la veut, et le sol est assez plat et sec.
pub(super) fn fondation(seed: Seed, x: i32, z: i32) -> Option<&'static Sorte> {
    let (h0, p) = super::colonne(seed, x, z);
    // Parmi les sortes qui veulent cette contree, au sort, selon leur part.
    let veulent = || SORTES.iter().filter(|s| s.contrees.contains(&p) && (!s.nation || nations::ouvertes()));
    let total: u32 = veulent().map(|s| s.part).sum();
    if total == 0 {
        return None;
    }
    let mut tire = hash(x, 0x7A3, z, seed.n) % total;
    let sorte = veulent().find(|s| {
        let a_elle = tire < s.part;
        tire = tire.wrapping_sub(s.part);
        a_elle
    })?;
    // Les collines de la cote ouest montent davantage, et les terres mouillees du golfe ne sont jamais tout a fait seches :
    // on y batit quand meme (le sol epouse le village).
    let pente = if matches!(p, COLLINES_DOREES | COTE_DES_SEQUOIAS | FORET_PLUVIALE | CASCADES | CHAPARRAL) { 30 } else { 18 };
    let mut mouille = if matches!(p, EVERGLADES | MANGROVE | BAYOU) { 14 } else { 0 };
    if h0 < seed.sea() - 1 {
        return None;
    }
    let (mut bas, mut haut) = (h0, h0);
    for k in -2..=2 {
        for j in -2..=2 {
            let col = super::relief::colonne(seed, x + k * 24, z + j * 24);
            if col.h <= seed.sea() + 1 || col.riviere && k.abs() <= 1 && j.abs() <= 1 {
                if mouille == 0 {
                    return None;
                }
                mouille -= 1;
            }
            (bas, haut) = (bas.min(col.h), haut.max(col.h));
        }
    }
    (haut - bas <= pente).then_some(sorte)
}

thread_local! {
    static VUS: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Village>>>> = RefCell::default();
}

/// Le pas des cases du placement.
pub(super) const PAS: i32 = CASES.spacing * 16;

/// Le village de cette case du placement.
pub(super) fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Village>> {
    if let Some(v) = VUS.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let (cx, cz) = potential(seed.n, &CASES, gx * CASES.spacing, gz * CASES.spacing);
    let (x, z) = (cx * 16 + 8, cz * 16 + 8);
    let v = fondation(seed, x, z).map(|s| Rc::new(batir(seed, s, x, z)));
    VUS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert((seed, gx, gz), v.clone());
    });
    v
}

/// Les villages et les petits lieux qui touchent ce rectangle de colonnes.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let mut v = sans_donjons(seed, x0, z0, x1, z1);
    v.extend(super::donjons::autour(seed, x0, z0, x1, z1));
    v
}

/// Les memes, sans les donjons : ce que regarde une merveille (c'est le donjon qui s'ecarte d'elle ; l'inverse
/// tournerait en rond).
pub(super) fn sans_donjons(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let mut v = villes(seed, x0, z0, x1, z1);
    v.extend(haltes::autour(seed, x0, z0, x1, z1));
    v.extend(super::voies::autour(seed, x0, z0, x1, z1).iter().flat_map(|v| v.gares.clone()).filter(|g| {
        let b = &g.batis[0].pose;
        b.lo[0] - 8 <= x1 && b.hi[0] + 8 >= x0 && b.lo[2] - 8 <= z1 && b.hi[2] + 8 >= z0
    }));
    v
}

/// Les villages seuls.
pub fn villes(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let pas = CASES.spacing * 16;
    let m = RAYON + 32;
    let mut out = Vec::new();
    for gz in (z0 - m).div_euclid(pas)..=(z1 + m).div_euclid(pas) {
        for gx in (x0 - m).div_euclid(pas)..=(x1 + m).div_euclid(pas) {
            let Some(v) = de_la_case(seed, gx, gz) else { continue };
            if (v.site[0] - m..=v.site[0] + m).contains(&x0.clamp(v.site[0] - m, v.site[0] + m)) && x1 >= v.site[0] - m && x0 <= v.site[0] + m && z1 >= v.site[2] - m && z0 <= v.site[2] + m {
                out.push(v);
            }
        }
    }
    out
}

/// Le village le plus proche, a `r` blocs au plus.
pub fn chercher(seed: Seed, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    chercher_sorte(seed, x, z, r, |_| true)
}

/// Le village le plus proche dont la sorte plait a `veut`.
pub fn chercher_sorte(seed: Seed, x: i32, z: i32, r: i32, veut: impl Fn(&'static Sorte) -> bool) -> Option<[i32; 3]> {
    let pas = CASES.spacing * 16;
    let (gx, gz) = (x.div_euclid(pas), z.div_euclid(pas));
    let mut mieux: Option<(i64, [i32; 3])> = None;
    for k in 0..=r / pas + 1 {
        for (a, b) in (-k..=k).flat_map(|a| (-k..=k).map(move |b| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == k) {
            if let Some(v) = de_la_case(seed, gx + a, gz + b).filter(|v| veut(v.sorte)) {
                let d = ((v.site[0] - x) as i64).pow(2) + ((v.site[2] - z) as i64).pow(2);
                if d <= (r as i64).pow(2) && mieux.is_none_or(|m| d < m.0) {
                    mieux = Some((d, v.site));
                }
            }
        }
        // Un anneau de plus : une case plus loin peut encore etre plus proche.
        if mieux.is_some_and(|(d, _)| d <= ((k * pas) as i64).pow(2)) {
            break;
        }
    }
    mieux.map(|m| m.1)
}

/// Les boites des batiments qui touchent ce rectangle (le portail les evite).
pub fn boites(seed: Seed, r: [i32; 4]) -> Vec<([i32; 3], [i32; 3])> {
    autour(seed, r[0], r[1], r[2], r[3]).iter().flat_map(|v| v.batis.iter().map(|b| (b.pose.lo, b.pose.hi)).collect::<Vec<_>>()).filter(|(a, b)| a[0] <= r[2] && b[0] >= r[0] && a[2] <= r[3] && b[2] >= r[1]).collect()
}

/// Les betes de ses enclos, pour ce chunk.
pub fn betes(v: &Village, cx: i32, cz: i32) -> Vec<([f64; 3], Espece)> {
    let mut out = Vec::new();
    for b in &v.batis {
        for (p, e) in &b.maquette.betes {
            let q = b.pose.world(*p);
            if (q[0].div_euclid(16), q[2].div_euclid(16)) == (cx, cz) {
                out.push(([q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5], *e));
            }
        }
    }
    out
}

pub fn habitants(seed: Seed, cx: i32, cz: i32) -> Vec<([f64; 3], Espece)> {
    autour(seed, cx * 16, cz * 16, cx * 16 + 15, cz * 16 + 15).iter().flat_map(|v| betes(v, cx, cz)).collect()
}

impl Village {
    /// Cette colonne est-elle a moins de `m` blocs d'un batiment ou d'une rue ? Rien d'autre n'y pousse.
    pub fn tient(&self, x: i32, z: i32, m: i32) -> bool {
        if self.sorte.plat && (x - self.site[0]).abs().max((z - self.site[2]).abs()) <= cite::DEMI + m {
            return true;
        }
        let dans = |a: [i32; 4]| x >= a[0] - m && z >= a[1] - m && x <= a[2] + m && z <= a[3] + m;
        self.rues.iter().any(|r| dans(*r)) || self.batis.iter().any(|b| dans([b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]))
    }

    /// Les lits et les postes qu'il compte.
    pub fn compte(&self) -> (usize, Vec<Metier>) {
        let lits = self.batis.iter().map(|b| b.maquette.cases.iter().filter(|c| matches!(c, Some((LIT, m)) if m & BED_HEAD != 0)).count()).sum();
        (lits, self.batis.iter().filter_map(|b| b.maquette.metier).collect())
    }
}

/// Le sol que la ville veut en (x, z), et combien elle y tient : autour de chaque batiment ; sous une grande ville,
/// partout, et le terrain la rejoint en pente douce.
fn vise(v: &Village, x: i32, z: i32) -> Option<(i32, f32)> {
    if !v.sorte.plat {
        // Ce qui s'enterre (un puits de mine) donne au terrain la hauteur de son entree, pas celle de son fond.
        let creux: Vec<Placed> = v.batis.iter().map(|b| Placed { origin: [b.pose.origin[0], b.pose.origin[1] + b.maquette.creux, b.pose.origin[2]], ..b.pose.clone() }).collect();
        return beard_target(creux.iter().zip(&v.batis).map(|(p, b)| (p, &b.gabarit)), x, z);
    }
    let d = ((x - v.site[0]).abs().max((z - v.site[2]).abs()) - cite::DEMI).max(0) as f32 / cite::PENTE as f32;
    (d < 1.0).then(|| (v.site[1], (1.0 - d) * (1.0 - d) * (1.0 + 2.0 * d)))
}

/// Le terrain qui epouse les batiments : appele quand le sol est pose, avant les plantes. Met `hs` a jour.
pub fn barbe(c: &mut Chunk, v: &Village, cx: i32, cz: i32, mer: i32, hs: &mut [[i32; 16]; 16]) {
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
        let Some((t, poids)) = vise(v, x, z) else { continue };
        let h = hs[lz][lx];
        let neuf = ((h as f32 + (t - h) as f32 * poids).round() as i32).clamp(2, H as i32 - 3);
        if neuf == h {
            continue;
        }
        let dessus = match c.get(lx, h as usize, lz) {
            AIR | WATER | LAVA | ICE => GRASS,
            b if h < mer && neuf >= mer && b != SAND => GRASS,
            b => b,
        };
        let sous = match c.get(lx, (h - 1).max(0) as usize, lz) {
            AIR | WATER | LAVA => DIRT,
            GRASS => DIRT,
            b => b,
        };
        if neuf > h {
            for y in h..neuf {
                c.set(lx, y as usize, lz, sous);
            }
        } else {
            for y in neuf + 1..=h {
                c.set(lx, y as usize, lz, if y <= mer { WATER } else { AIR });
            }
        }
        c.set(lx, neuf as usize, lz, dessus);
        hs[lz][lx] = neuf;
    }
}

/// La hauteur du sol en (x, z) une fois le terrain venu a la ville (voir `barbe`).
pub(super) fn sol_dresse(seed: Seed, v: &Village, x: i32, z: i32) -> i32 {
    let h = super::relief::colonne(seed, x, z).h;
    vise(v, x, z).map_or(h, |(t, poids)| ((h as f32 + (t - h) as f32 * poids).round() as i32).clamp(2, H as i32 - 3))
}

/// Pose sur ce chunk ce qui lui revient du village : les rues, les reverberes, les batiments et leurs fondations.
pub fn dresser(c: &mut Chunk, seed: Seed, v: &Village, cx: i32, cz: i32, mer: i32, hs: &[[i32; 16]; 16]) {
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h) = (cx * 16 + lx as i32, cz * 16 + lz as i32, hs[lz][lx]);
        if v.rues.iter().any(|r| x >= r[0] && z >= r[1] && x <= r[2] && z <= r[3]) && !v.batis.iter().any(|b| b.maquette.creux == 0 && b.pose.covers(x, z)) {
            let y = h.max(mer);
            // La rue suit le sol ; sur l'eau, un ponton.
            c.set(lx, y as usize, lz, if h < mer { w::planks(CHENE) } else { v.sorte.rue[(hash(x, 0x7A2, z, 5) % 7 == 0) as usize] });
            for dy in 1..=3 {
                c.set(lx, (y + dy) as usize, lz, AIR);
            }
            // Une planche au pied de chaque ressaut : on monte la rue sans sauter.
            let plus_haut = DIRS4.iter().any(|d| {
                let (nx, nz) = (x + d[0], z + d[2]);
                let dans = v.rues.iter().any(|r| nx >= r[0] && nz >= r[1] && nx <= r[2] && nz <= r[3]);
                let (kx, kz) = (lx as i32 + d[0], lz as i32 + d[2]);
                let voisin = if (0..16).contains(&kx) && (0..16).contains(&kz) { hs[kz as usize][kx as usize] } else { sol_dresse(seed, v, nx, nz) };
                dans && voisin.max(mer) == y + 1
            });
            if plus_haut && !v.lampes.contains(&[x, z]) {
                c.set(lx, y as usize, lz, v.sorte.rue[1]);
                c.set(lx, y as usize + 1, lz, if v.sorte.rue == PAVES { forme(ishi::GRANITE_GRIS_TAILLE, SLAB) } else { w::slab(CHENE) });
            }
            if v.lampes.contains(&[x, z]) {
                match v.sorte.lampe {
                    Lampe::Reverbere => {
                        c.set(lx, y as usize + 1, lz, REVERBERE);
                        let i = idx(lx, y as usize + 2, lz);
                        (c.b[i], c.m[i]) = (REVERBERE, DOOR_UPPER);
                    }
                    l => {
                        let bois = if l == Lampe::Potence { w::fence(w::SAKURA) } else { w::fence(CHENE) };
                        for dy in 1..=3 {
                            c.set(lx, (y + dy) as usize, lz, bois);
                        }
                        c.set(lx, y as usize + 4, lz, LANTERN);
                    }
                }
            }
        }
        if v.sorte.plat {
            if let Some((sol, pose)) = cite::rue(x - v.site[0], z - v.site[2]) {
                let y = h.max(mer);
                c.set(lx, y as usize, lz, sol);
                for (k, (b, m)) in pose.into_iter().enumerate() {
                    let i = idx(lx, y as usize + 1 + k, lz);
                    (c.b[i], c.m[i]) = (b, m);
                }
            }
        }
        for b in v.batis.iter().filter(|b| b.pose.covers(x, z)) {
            let base = b.pose.origin[1];
            for y in base..=b.pose.hi[1].min(H as i32 - 2) {
                let p = b.pose.local([x, y, z]);
                let Some((bloc, m)) = b.maquette.case(p) else { continue };
                let i = idx(lx, y as usize, lz);
                c.b[i] = bloc;
                // Le coffre garde sa table de butin ; le reste tourne avec le batiment.
                c.m[i] = if bloc == CHEST { m } else { turn_meta(bloc, m, 0, b.pose.rot) };
                if let Some((_, t)) = b.maquette.textes.iter().find(|(q, _)| *q == p) {
                    let mut s = crate::kanban::Sign::default();
                    s.sides[0].lines[1] = t.to_string();
                    c.text.insert(i as u32, s.encode());
                }
            }
            // Les fondations, jusqu'au sol.
            if b.maquette.creux == 0 && !b.maquette.leger && b.maquette.case(b.pose.local([x, base, z])).is_some() {
                for y in (2..base).rev().take(14) {
                    let cur = c.get(lx, y as usize, lz);
                    if !matches!(cur, AIR | WATER | LAVA) && solid(cur, 0) {
                        break;
                    }
                    c.set(lx, y as usize, lz, DIRT);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graine() -> Seed {
        crate::terre::graine(Seed::current(2026), crate::terre::USA)
    }

    /// Les blocs du village, releves dans ses chunks.
    fn releve(seed: Seed, v: &Village) -> HashMap<B, usize> {
        let mut n: HashMap<B, usize> = HashMap::new();
        for cz in (v.site[2] - RAYON).div_euclid(16)..=(v.site[2] + RAYON).div_euclid(16) {
            for cx in (v.site[0] - RAYON).div_euclid(16)..=(v.site[0] + RAYON).div_euclid(16) {
                let c = crate::usa::chunk(seed, cx, cz);
                for i in 0..c.b.len() {
                    let (b, m) = (c.b[i], c.m[i]);
                    if b == LIT && m & BED_HEAD == 0 || b == AIR {
                        continue;
                    }
                    *n.entry(b).or_default() += 1;
                }
            }
        }
        n
    }

    /// H1 : un village se pose sur chaque contree, sans que deux batiments se touchent.
    #[test]
    fn un_village_se_pose_sur_chaque_contree() {
        let seed = graine();
        let mut vues: HashMap<Pays, (usize, i32, i32)> = HashMap::new();
        for k in 0..30_000i32 {
            let (x, z) = (-((hash(k, 1, 0, 11) % 12_000) as i32), (hash(k, 2, 0, 11) % 4_000) as i32 - 2_000);
            let (h, p) = crate::usa::colonne(seed, x, z);
            let n = vues.entry(p).or_default();
            if h <= seed.sea() + 2 || n.0 >= 14 {
                continue;
            }
            let v = batir(seed, &SORTES[0], x, z);
            if v.batis.len() > n.0 {
                *n = (v.batis.len(), x, z);
            }
            for (i, a) in v.batis.iter().enumerate() {
                for b in &v.batis[..i] {
                    let touche = (0..3).step_by(2).all(|k| a.pose.lo[k] <= b.pose.hi[k] && a.pose.hi[k] >= b.pose.lo[k]);
                    assert!(!touche, "deux batiments se touchent en {p:?} ({x} {z})");
                }
            }
        }
        // Les quatre mers et le Grand Lac sont sous l'eau.
        let terres: Vec<Pays> = CONTREES.iter().enumerate().map(|(k, _)| Pays::Autre(crate::registre::PAYS + k as u32)).take(44).filter(|p| *p != GRAND_LAC).collect();
        let maigres: Vec<_> = terres.iter().map(|p| (p.name(), vues.get(p).copied())).filter(|(_, n)| n.is_none_or(|n| n.0 < 8)).collect();
        assert!(maigres.is_empty(), "{maigres:?}");
    }

    /// H2 : les villes de la prairie : on en trouve, chacune a ses treize metiers, une cloche, et un lit pour chacun.
    #[test]
    fn la_ville_de_la_prairie_est_complete() {
        let prairie = |s: &'static Sorte| std::ptr::eq(s, &SORTES[0]);
        let seed = graine();
        let mut villes = Vec::new();
        for k in 0..60 {
            let Some(s) = chercher_sorte(seed, -3000 - k * 253, (k * 197) % 6000 - 3000, 3200, prairie) else { continue };
            if !villes.contains(&s) {
                villes.push(s);
            }
        }
        assert!(villes.len() >= 5, "{} villes", villes.len());
        // Le plan de chacune tient tout entier, quelle que soit la graine.
        let mut manques = Vec::new();
        for g in 0..12u32 {
            let seed = crate::terre::graine(Seed::current(900 + g), crate::terre::USA);
            for k in 0..14 {
                let Some(s) = chercher_sorte(seed, -2500 - k * 611, (k * 397) % 3000 - 1500, 2400, prairie) else { continue };
                let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
                let (lits, metiers) = v.compte();
                if metiers.len() < 13 || lits < 16 {
                    manques.push((g, s, lits, metiers.len(), v.batis.len()));
                }
            }
        }
        assert!(manques.is_empty(), "{} : {manques:?}", manques.len());
        for s in villes.iter().take(5) {
            let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == *s).expect("la ville cherchee");
            let (lits, metiers) = v.compte();
            assert!(lits >= 16 && metiers.len() == 13, "{s:?} : {lits} lits, {} metiers, {} batiments", metiers.len(), v.batis.len());
            let n = releve(seed, &v);
            for f in &crate::usa::metiers::METIERS[..crate::usa::metiers::PRAIRIE] {
                assert!(n.get(&f.poste).is_some_and(|n| *n >= 1), "{s:?} : pas de {}", f.nom);
            }
            // La gare, au bout de la rue, peut avoir son lit a elle.
            assert!(n.get(&LIT).is_some_and(|n| (lits..=lits + 4).contains(n)) && n.get(&CLOCHE) == Some(&1), "{s:?} : {:?}", n.get(&LIT));
            assert!(v.batis.iter().all(|b| b.pose.lo[1] > seed.sea()));
            let betes: usize = (-6..=6).flat_map(|a| (-6..=6).map(move |b| (a, b))).map(|(a, b)| betes(&v, s[0].div_euclid(16) + a, s[2].div_euclid(16) + b).len()).sum();
            assert!(betes >= 8, "{betes} betes");
        }
    }

    /// Le Japon n'a pas de ces villages, et un chunk se genere pareil dans tous les ordres.
    #[test]
    fn un_chunk_de_ville_ne_depend_que_de_la_graine() {
        let seed = graine();
        let s = chercher(seed, -5000, 0, 6000).expect("une ville");
        let (cx, cz) = (s[0].div_euclid(16), s[2].div_euclid(16));
        let a = crate::usa::chunk(seed, cx + 1, cz);
        VUS.with(|c| c.borrow_mut().clear());
        let _ = crate::usa::chunk(seed, cx - 2, cz + 1);
        let b = crate::usa::chunk(seed, cx + 1, cz);
        assert!(a.b == b.b && a.m == b.m);
    }

    /// Ou aller voir : les villes les plus proches et une place dans chaque contree, pour la graine `GRAINE`.
    #[test]
    #[ignore]
    fn ou_aller() {
        let g: i64 = std::env::var("GRAINE").ok().and_then(|g| g.parse().ok()).unwrap_or(7);
        let seed = crate::terre::graine(Seed::new64(g, crate::gen::GEN), crate::terre::USA);
        for k in -3..=3 {
            if let Some(s) = chercher(seed, k * 1500, 0, 3000) {
                let v = autour(seed, s[0], s[2], s[0], s[2]).into_iter().find(|v| v.site == s).unwrap();
                println!("VILLE {} {s:?} {:?}", v.sorte.nom, v.batis.iter().map(|b| (b.pose.lo, b.pose.hi, b.maquette.metier.map(crate::trade::profession_name))).collect::<Vec<_>>());
            }
        }
        for p in (0..CONTREES.len() as u32).map(|k| Pays::Autre(crate::registre::PAYS + k)) {
            let place = (0..160).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).map(|(a, b)| (a * 96, b * 96)).find(|&(x, z)| [(0, 0), (40, 0), (-40, 0), (0, 40), (0, -40)].iter().all(|d| crate::gen::pays_at(seed, x + d.0, z + d.1) == p));
            println!("CONTREE {}|{:?}", p.name(), place.map(|(x, z)| (x, z, (-20..=20).flat_map(|a| (-20..=20).map(move |b| (a, b))).map(|(a, b)| super::super::relief::colonne(seed, x + a, z + b).h).max().unwrap().max(seed.sea()))));
        }
    }
}
