//! Les villages des USA (lots H1 et H2) : leurs sortes, et les maquettes de la ville de la prairie. Le moteur est commun a
//! tous les pays (`crate::villages`). Une **sorte** de village (`Sorte`) dit dans quelles contrees il se fonde et ce qu'il
//! batit ; en ajouter une, c'est ajouter une ligne a `SORTES` et ses maquettes.
use super::contrees::{MANOOMIN, *};
use super::{bourgs, cite, haltes, nations};
use crate::apport::*;
use crate::blocks::*;
use crate::gen::{Pays, Seed};
use crate::haichi::{Set, Spread};
use crate::ishi::{self, BARDEAUX, BLOCK, CLIN, SLAB, STAIRS};
use crate::trade::Metier;
use crate::util::hash;
use crate::woods as w;
use std::rc::Rc;

pub(crate) use crate::villages::forme;
pub use crate::villages::*;

pub(super) const CHENE: w::Essence = w::CHENE_BLANC;

const TERRE: [B; 2] = [crate::tsuika::MICHI, GRAVEL];
const PAVES: [B; 2] = [ishi::NEUVES + (ishi::GRANITE_GRIS_TAILLE - ishi::SEVENTH) as B * 4, ishi::NEUVES + (ishi::GRANITE_GRIS - ishi::SEVENTH) as B * 4];
const HERBE: [B; 2] = [GRASS, crate::tsuika::MICHI];
const ASPHALTE: [B; 2] = [BITUME, BITUME];

const fn sorte(nom: &'static str, contrees: &'static [Pays], part: u32, rue: [B; 2], lampe: Lampe, batir: fn(&mut Chantier)) -> Sorte {
    let marche = if rue[0] == PAVES[0] { Some(ishi::GRANITE_GRIS_TAILLE) } else { None };
    Sorte { nom, contrees, part, rue, lampe, marche, plat: None, nation: false, batir }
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
    Sorte { plat: Some(&cite::PLAN), ..sorte("ville art déco", &[CHENES, SAVANE, MANOOMIN, GRAND_LAC, NOUVELLE_ANGLETERRE, CORNOUILLERS, HERBES_HAUTES], 4, ASPHALTE, Lampe::Aucune, cite::batir) },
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

/// Le placement : un essai par case de 34 chunks, comme au Japon.
const CASES: Set = Set { name: "villages des USA", spacing: 34, separation: 8, salt: 0x0A5A_1870, spread: Spread::Linear, frequency: 1.0, exclusion: None };
/// Le pas de ses cases.
pub(super) const PAS: i32 = CASES.spacing * 16;

/// Ce que le moteur des villages demande aux USA.
pub static URBANISME: Urbanisme = Urbanisme {
    sortes: SORTES,
    cases: CASES,
    sol: |seed, x, z| {
        let c = super::relief::colonne(seed, x, z);
        (c.h, c.riviere)
    },
    // Les collines de la cote ouest montent davantage, et les terres mouillees du golfe ne sont jamais tout a fait
    // seches : on y batit quand meme (le sol epouse le village).
    tolerance: |p| (if matches!(p, COLLINES_DOREES | COTE_DES_SEQUOIAS | FORET_PLUVIALE | CASCADES | CHAPARRAL) { 30 } else { 18 }, if matches!(p, EVERGLADES | MANGROVE | BAYOU) { 14 } else { 0 }),
    ouverte: |s| !s.nation() || nations::ouvertes(),
    bois: CHENE,
    voie: super::voies::pres,
    halte: |seed, [x0, z0, x1, z1]| !haltes::autour(seed, x0, z0, x1, z1).is_empty(),
    lieux: |seed, [x0, z0, x1, z1]| {
        let mut v = routes(seed, x0, z0, x1, z1);
        v.extend(super::donjons::autour(seed, x0, z0, x1, z1));
        v
    },
};


/// Le coffre d'une maison d'Amerique (voir `gen::chest_loot`).
pub const COFFRE: u8 = 26;
/// Ceux des petits lieux : la cale d'un baleinier, la cabane d'un trappeur, le coeur du labyrinthe.
pub const COFFRE_BALEINIER: u8 = 28;
pub const COFFRE_TRAPPEUR: u8 = 29;
pub const COFFRE_LABYRINTHE: u8 = 30;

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

/// Les petits lieux et les gares qui touchent ce rectangle.
fn routes(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let mut v = haltes::autour(seed, x0, z0, x1, z1);
    v.extend(super::voies::autour(seed, x0, z0, x1, z1).iter().flat_map(|v| v.gares.clone()).filter(|g| {
        let b = &g.batis[0].pose;
        b.lo[0] - 8 <= x1 && b.hi[0] + 8 >= x0 && b.lo[2] - 8 <= z1 && b.hi[2] + 8 >= z0
    }));
    v
}

/// Ce qui est bati, sans les donjons : ce que regarde une merveille (c'est le donjon qui s'ecarte d'elle ; l'inverse
/// tournerait en rond).
pub(super) fn sans_donjons(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    let mut v = villes(seed, x0, z0, x1, z1);
    v.extend(routes(seed, x0, z0, x1, z1));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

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
        crate::villages::oublier();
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
