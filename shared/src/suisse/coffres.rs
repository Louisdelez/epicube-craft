//! Ce que tiennent les coffres de la Suisse (lots G3 a G7) : (objet, minimum, maximum, chance). La `table` est la meta
//! du coffre qu'a pose la generation ; le tirage est celui de tous les mondes (`gen::chest_loot`). Les maisons, le
//! chateau, le refuge et l'hospice ; ceux des donjons viendront avec eux (G16).
use crate::apport::*;
use crate::blocks::TORCH;
use crate::items::{self, Id};
use crate::terre::Butin;

/// Le chateau, le refuge de montagne et l'hospice du col.
pub const COFFRE_CHATEAU: u8 = 28;
pub const COFFRE_REFUGE: u8 = 29;

static MAISON: &[Butin] = &[
    (PAIN_SEIGLE, 1, 4, 0.7),
    (POMME_DE_TERRE, 2, 6, 0.6),
    (FRANC, 1, 5, 0.6),
    (GRAINS_SEIGLE, 2, 6, 0.4),
    (NOIX, 2, 5, 0.4),
    (RACLER_MI_VIEUX, 1, 2, 0.3),
    (SEL, 2, 5, 0.3),
    (items::IRON_INGOT, 1, 3, 0.3),
    (CHOCOLAT_NOIR, 1, 2, 0.2),
    (items::BOOK, 1, 2, 0.2),
    (LAINE_NEZ_NOIR, 1, 3, 0.2),
    (CRISTAL_ROCHE, 1, 1, 0.12),
    (RESSORT, 1, 2, 0.1),
];
static CHATEAU: &[Butin] = &[
    (FRANC, 4, 12, 0.8),
    (items::GOLD_INGOT, 1, 4, 0.5),
    (items::IRON_INGOT, 2, 7, 0.6),
    (items::ARROW, 6, 16, 0.6),
    (items::BOOK, 1, 3, 0.4),
    (CRISTAL_ROCHE, 1, 3, 0.4),
    (SAFRAN, 1, 3, 0.25),
    (items::DOKYU, 1, 1, 0.15),
    (items::DIAMOND, 1, 1, 0.08),
];
static REFUGE: &[Butin] = &[
    (PAIN_SEIGLE, 1, 3, 0.7),
    (ASSIETTE_SECHEE, 1, 1, 0.4),
    (CHOCOLAT_NOIR, 1, 3, 0.6),
    (TORCH as Id, 4, 10, 0.6),
    (REMEDE_GENTIANE, 1, 2, 0.4),
    (CORDE, 1, 1, 0.3),
    (CARTE_COLS, 1, 1, 0.3),
    (GANTS_GUIDE, 1, 1, 0.12),
    (BONNET_NEZ_NOIR, 1, 1, 0.12),
];

pub(crate) fn table(table: u8) -> Option<&'static [Butin]> {
    Some(match table {
        super::bourgs::COFFRE => MAISON,
        COFFRE_CHATEAU => CHATEAU,
        COFFRE_REFUGE => REFUGE,
        _ => return None,
    })
}
