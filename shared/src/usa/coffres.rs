//! Ce que tiennent les coffres des USA (T11, H9, H10) : (objet, minimum, maximum, chance). La `table` est la meta du coffre
//! qu'a pose la generation ; le tirage est celui de tous les mondes (`gen::chest_loot`).
use super::{donjons, villages};
use crate::apport as a;
use crate::blocks::*;
use crate::items::{self, Id};
use crate::terre::Butin;

/// Le coffre d'une maison d'Amerique.
static MAISON: &[Butin] = &[
    (a::PAIN, 1, 4, 0.7),
    (a::EPI_MAIS, 2, 6, 0.6),
    (a::DOLLAR, 1, 5, 0.6),
    (a::HARICOTS, 2, 6, 0.4),
    (a::GRAINS_BLE, 2, 5, 0.4),
    (a::COTON_FIL, 2, 6, 0.4),
    (a::CUIR_BISON, 1, 2, 0.3),
    (a::SEL, 2, 5, 0.3),
    (items::IRON_INGOT, 1, 3, 0.3),
    (a::PEMMICAN, 1, 3, 0.25),
    (items::BOOK, 1, 2, 0.2),
    (a::TURQUOISE, 1, 2, 0.15),
    (a::COUTEAU, 1, 1, 0.1),
    (a::LASSO, 1, 1, 0.08),
];
/// Le coffre au fond d'une mine d'or de la Sierra.
static MINE: &[Butin] = &[
    (items::GOLD_INGOT, 2, 7, 0.8),
    (a::GRAVIER_OR as Id, 2, 8, 0.6),
    (items::IRON_INGOT, 2, 5, 0.5),
    (RAIL as Id, 8, 20, 0.6),
    (TORCH as Id, 4, 12, 0.6),
    (a::HARICOTS, 2, 6, 0.5),
    (a::PAIN, 1, 4, 0.4),
    (a::DOLLAR, 3, 9, 0.5),
    (a::BATEE, 1, 1, 0.3),
    (items::tool_id(items::PICK, 2), 1, 1, 0.25),
    (a::TURQUOISE, 1, 3, 0.2),
    (items::DIAMOND, 1, 1, 0.06),
];
/// Les petits lieux d'Amerique (H9) : la cale d'un baleinier, la cabane d'un trappeur, le coeur du labyrinthe.
static BALEINIER: &[Butin] = &[
    (a::HARPON, 1, 1, 0.7),
    (a::DOLLAR, 2, 8, 0.7),
    (a::PETROLE, 2, 6, 0.6),
    (items::STRING, 3, 9, 0.5),
    (items::BONE, 2, 7, 0.5),
    (a::TOILE_CIREE, 1, 3, 0.4),
    (items::IRON_INGOT, 1, 5, 0.4),
    (items::GOLD_INGOT, 1, 3, 0.2),
    (a::SEL, 2, 6, 0.4),
    (a::IMPERMEABLE, 1, 1, 0.12),
    (items::HOIBAN, 1, 1, 0.2),
];
static TRAPPEUR: &[Butin] = &[
    (a::FOURRURE, 2, 6, 0.8),
    (a::CUIR_BISON, 1, 3, 0.5),
    (a::BOEUF_SECHE, 1, 4, 0.6),
    (a::PEMMICAN, 1, 3, 0.5),
    (items::ARROW, 4, 14, 0.6),
    (a::COUTEAU, 1, 1, 0.35),
    (a::ECORCE_BOULEAU, 1, 4, 0.4),
    (items::COAL, 1, 5, 0.4),
    (a::MANTEAU_BISON, 1, 1, 0.12),
    (a::ATLAS, 1, 1, 0.1),
];
static LABYRINTHE: &[Butin] = &[
    (a::EPI_MAIS, 4, 12, 0.9),
    (a::POP_CORN, 2, 6, 0.6),
    (a::POMME_AMOUR, 1, 4, 0.6),
    (a::DOLLAR, 3, 9, 0.7),
    (a::COURGE_FRUIT, 1, 4, 0.5),
    (a::BALLE, 1, 2, 0.4),
    (a::CHAPEAU, 1, 1, 0.3),
    (items::DIAMOND, 1, 1, 0.12),
    (items::GOLDEN_DAIKON, 1, 2, 0.4),
];
/// Les donjons d'Amerique (H10), a la mesure du kofun, de la cite de Kurayami et de la mine du Japon.
static BANQUE: &[Butin] = &[
    (a::DOLLAR, 8, 24, 1.0),
    (items::GOLD_INGOT, 3, 9, 0.9),
    (GOLD_BLOCK as Id, 1, 2, 0.4),
    (a::TURQUOISE, 2, 6, 0.6),
    (items::DIAMOND, 1, 4, 0.5),
    (items::MAKIMONO, 1, 1, 0.45),
    (items::KIN_RINGO, 1, 1, 0.3),
    (items::SADDLE, 1, 1, 0.3),
    (items::BAJO_GOLD, 1, 1, 0.2),
    (a::CHAPEAU, 1, 1, 0.3),
    (a::LASSO, 1, 1, 0.3),
    (items::TAMA_SHARD, 1, 1, 0.08),
];
static FILON: &[Butin] = &[
    (items::GOLD_INGOT, 5, 14, 1.0),
    (items::GOLD_NUGGET, 6, 20, 0.8),
    (GOLD_BLOCK as Id, 1, 3, 0.5),
    (items::DIAMOND, 2, 5, 0.55),
    (items::MAKIMONO, 1, 1, 0.5),
    (items::tool_id(items::PICK, 3), 1, 1, 0.3),
    // (De la poudre : un bloc d'explosif fait un metre, il ne tiendrait pas dans le coffre.)
    (crate::items::SPORE, 4, 12, 0.5),
    (a::BATEE, 1, 1, 0.4),
    (a::SALOPETTE, 1, 1, 0.4),
    (POWERED_RAIL as Id, 4, 10, 0.5),
    (items::TAMA_SHARD, 1, 2, 0.15),
    (items::KIN_RINGO_KAMI, 1, 1, 0.04),
];
static STATION: &[Butin] = &[
    (a::DOLLAR, 4, 14, 0.9),
    (items::VOLT_DUST, 4, 12, 0.7),
    (items::IRON_INGOT, 3, 9, 0.7),
    (a::PETROLE, 2, 6, 0.5),
    (a::PLAFONNIER as Id, 2, 6, 0.5),
    (a::CHROME as Id, 4, 12, 0.4),
    (items::DIAMOND, 1, 3, 0.35),
    (items::MAKIMONO, 1, 1, 0.35),
    (items::OMINOUS_BOTTLE, 1, 1, 0.15),
    (a::POP_CORN, 2, 6, 0.4),
    (items::KIN_RINGO, 1, 1, 0.15),
];
static SOMMET: &[Butin] = &[
    (items::DIAMOND, 3, 7, 0.9),
    (a::DOLLAR, 10, 30, 0.9),
    (items::MAKIMONO, 1, 1, 0.8),
    (items::TAMA_SHARD, 1, 2, 0.35),
    (items::armor_id(1, 3), 1, 1, 0.3),
    (items::tool_id(items::SWORD, 3), 1, 1, 0.3),
    (a::FRISE_DECO as Id, 8, 20, 0.6),
    (a::VITRAIL_DORE as Id, 6, 16, 0.5),
    (a::CHROME as Id, 8, 20, 0.5),
    (items::KIN_RINGO, 1, 2, 0.4),
    (items::KIN_RINGO_KAMI, 1, 1, 0.06),
    (a::ATLAS, 1, 1, 0.3),
];
static PIRATE: &[Butin] = &[
    (items::GOLD_INGOT, 6, 14, 1.0),
    (GOLD_BLOCK as Id, 1, 2, 0.5),
    (items::DIAMOND, 2, 5, 0.6),
    (a::TURQUOISE, 2, 8, 0.5),
    (items::GUNJO, 4, 12, 0.5),
    (a::HARPON, 1, 1, 0.5),
    (items::HOIBAN, 1, 1, 0.5),
    (items::MAKIMONO, 1, 1, 0.45),
    (items::PEARL, 1, 3, 0.4),
    (items::KIN_RINGO, 1, 1, 0.25),
    (items::TAMA_SHARD, 1, 1, 0.1),
];
static EQUIPE: &[Butin] = &[
    (items::IRON_INGOT, 4, 12, 0.9),
    (items::COAL, 6, 18, 0.8),
    (RAIL as Id, 12, 32, 0.8),
    (POWERED_RAIL as Id, 4, 12, 0.5),
    // (De la poudre : un bloc d'explosif fait un metre, il ne tiendrait pas dans le coffre.)
    (crate::items::SPORE, 4, 12, 0.5),
    (a::BANJO, 1, 1, 0.3),
    (a::PAIN_MAIS, 1, 3, 0.4),
    (items::DIAMOND, 1, 4, 0.45),
    (items::MAKIMONO, 1, 1, 0.4),
    (items::tool_id(items::PICK, 3), 1, 1, 0.2),
    (items::KIN_RINGO, 1, 1, 0.2),
];

/// La table de ce coffre, s'il est d'ici.
pub fn table(t: u8) -> Option<&'static [Butin]> {
    Some(match t {
        villages::COFFRE => MAISON,
        super::grottes::COFFRE_MINE => MINE,
        villages::COFFRE_BALEINIER => BALEINIER,
        villages::COFFRE_TRAPPEUR => TRAPPEUR,
        villages::COFFRE_LABYRINTHE => LABYRINTHE,
        donjons::COFFRE_BANQUE => BANQUE,
        donjons::COFFRE_OR => FILON,
        donjons::COFFRE_METRO => STATION,
        donjons::COFFRE_TOUR => SOMMET,
        donjons::COFFRE_PIRATE => PIRATE,
        donjons::COFFRE_TUNNEL => EQUIPE,
        _ => return None,
    })
}
