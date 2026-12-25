//! Ce que tiennent les coffres de la Suisse (lots G3 a G7) : (objet, minimum, maximum, chance). La `table` est la meta
//! du coffre qu'a pose la generation ; le tirage est celui de tous les mondes (`gen::chest_loot`). Les maisons, le
//! chateau, le refuge et l'hospice, les donjons (G16).
use super::donjons;
use crate::apport::*;
use crate::blocks::{GOLD_BLOCK, TORCH};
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

/// Les donjons (G16), a la mesure de ceux du Japon et des USA.
static SEL_: &[Butin] = &[
    (SEL, 8, 24, 1.0),
    (CRISTAL_ROCHE, 2, 7, 0.9),
    (FRANC, 8, 22, 0.8),
    (items::GOLD_INGOT, 2, 7, 0.7),
    (items::DIAMOND, 1, 4, 0.55),
    (items::MAKIMONO, 1, 1, 0.5),
    (MEULE_ALPAGE as Id, 1, 1, 0.3),
    (items::KIN_RINGO, 1, 1, 0.25),
    (items::tool_id(items::PICK, 3), 1, 1, 0.25),
    (items::TAMA_SHARD, 1, 1, 0.1),
];
static COL: &[Butin] = &[
    (items::GOLD_INGOT, 5, 14, 1.0),
    (items::GOLD_NUGGET, 6, 20, 0.8),
    (GOLD_BLOCK as Id, 1, 3, 0.5),
    (CRISTAL_ROCHE, 2, 6, 0.6),
    (items::DIAMOND, 2, 5, 0.55),
    (items::MAKIMONO, 1, 1, 0.5),
    (PITON, 2, 6, 0.5),
    (CORDE, 1, 1, 0.4),
    (items::tool_id(items::PICK, 3), 1, 1, 0.3),
    (items::TAMA_SHARD, 1, 2, 0.15),
    (items::KIN_RINGO_KAMI, 1, 1, 0.04),
];
static FORTERESSE: &[Butin] = &[
    (FRANC, 10, 28, 1.0),
    (items::GOLD_INGOT, 3, 9, 0.8),
    (items::DIAMOND, 2, 5, 0.6),
    (items::MAKIMONO, 1, 1, 0.6),
    (items::ARROW, 12, 32, 0.6),
    (items::DOKYU, 1, 1, 0.5),
    (items::armor_id(1, 3), 1, 1, 0.3),
    (items::tool_id(items::SWORD, 3), 1, 1, 0.3),
    (items::SADDLE, 1, 1, 0.3),
    (items::KIN_RINGO, 1, 1, 0.3),
    (items::TAMA_SHARD, 1, 1, 0.12),
];
static ATELIER: &[Butin] = &[
    (ROUAGE, 6, 16, 1.0),
    (RESSORT, 3, 9, 0.9),
    (MOUVEMENT, 1, 3, 0.7),
    (FRANC, 8, 22, 0.7),
    (items::GOLD_INGOT, 3, 9, 0.7),
    (items::DIAMOND, 1, 4, 0.5),
    (MONTRE_POCHE, 1, 1, 0.35),
    (items::MAKIMONO, 1, 1, 0.5),
    (AUTOMATE_FIGURE as Id, 1, 1, 0.4),
    (items::TAMA_SHARD, 1, 1, 0.12),
];
static SUITE: &[Butin] = &[
    (FRANC, 12, 32, 1.0),
    (items::DIAMOND, 3, 7, 0.8),
    (items::MAKIMONO, 1, 1, 0.7),
    (CHOCOLAT_NOIR, 4, 12, 0.7),
    (LUSTRE as Id, 1, 2, 0.6),
    (MIROIR as Id, 1, 2, 0.5),
    (FAUTEUIL_VELOURS as Id, 1, 3, 0.5),
    (LUNETTES_NEIGE, 1, 1, 0.3),
    (items::KIN_RINGO, 1, 2, 0.4),
    (items::TAMA_SHARD, 1, 2, 0.3),
    (items::KIN_RINGO_KAMI, 1, 1, 0.06),
];
static GLACE: &[Butin] = &[
    (CRISTAL_ROCHE, 4, 12, 1.0),
    (BLOC_CRISTAL as Id, 2, 6, 0.7),
    (items::DIAMOND, 3, 7, 0.8),
    (GLACE_GLACIER as Id, 8, 24, 0.6),
    (items::MAKIMONO, 1, 1, 0.7),
    (PIOLET_ARETE, 1, 1, 0.3),
    (GANTS_GUIDE, 1, 1, 0.4),
    (COUVERTURE_REFUGE, 1, 1, 0.3),
    (items::KIN_RINGO, 1, 1, 0.3),
    (items::TAMA_SHARD, 1, 2, 0.25),
    (items::KIN_RINGO_KAMI, 1, 1, 0.05),
];
static DRAGON: &[Butin] = &[
    (items::GOLD_INGOT, 6, 14, 1.0),
    (GOLD_BLOCK as Id, 1, 2, 0.5),
    (items::DIAMOND, 2, 6, 0.7),
    (CRISTAL_ROCHE, 2, 6, 0.6),
    (items::MAKIMONO, 1, 1, 0.6),
    (items::KIN_RINGO, 1, 1, 0.35),
    (items::TAMA_SHARD, 1, 1, 0.2),
];
/// Ce qu'on a laisse la en partant.
static OUBLI: &[Butin] = &[
    (PAIN_SEIGLE, 1, 4, 0.6),
    (TORCH as Id, 3, 9, 0.6),
    (FRANC, 1, 6, 0.6),
    (items::COAL, 2, 8, 0.5),
    (items::IRON_INGOT, 1, 5, 0.5),
    (ROUAGE, 1, 4, 0.45),
    (CRISTAL_ROCHE, 1, 2, 0.25),
    (items::GOLD_INGOT, 1, 3, 0.25),
    (REMEDE_GENTIANE, 1, 1, 0.2),
    (items::MAKIMONO, 1, 1, 0.08),
    (items::DIAMOND, 1, 1, 0.08),
];

pub(crate) fn table(table: u8) -> Option<&'static [Butin]> {
    Some(match table {
        super::bourgs::COFFRE => MAISON,
        COFFRE_CHATEAU => CHATEAU,
        COFFRE_REFUGE => REFUGE,
        donjons::COFFRE_SEL => SEL_,
        donjons::COFFRE_COL => COL,
        donjons::COFFRE_REITRE => FORTERESSE,
        donjons::COFFRE_MANUFACTURE => ATELIER,
        donjons::COFFRE_HOTEL => SUITE,
        donjons::COFFRE_COEUR => GLACE,
        donjons::COFFRE_OUBLI => OUBLI,
        donjons::COFFRE_DRAGON => DRAGON,
        _ => return None,
    })
}
