//! Les quarante-huit contrees des USA (lot T4) : leurs couleurs et leur climat (`CONTREES`), leur sol, leurs herbes et
//! leurs bois (`TERRAINS`, dans le meme ordre), et laquelle se trouve ou.
use super::regions::Region;
use super::relief::{Colonne, Trait};
use crate::apport::*;
use crate::blocks::*;
use crate::gen::{Biome, Pays, Seed};
use crate::ishi;
use crate::pays::Contree;
use crate::registre::PAYS;
use crate::trees::{ailleurs, Forme};
use crate::util::fbm2;
use crate::woods as w;

#[allow(clippy::too_many_arguments)]
const fn c(k: u32, mot: &'static str, nom: &'static str, famille: Biome, temperature: f32, humidite: f32, herbe: u32, feuillage: u32) -> Contree {
    Contree { numero: PAYS + k, mot, nom, famille, temperature, humidite, pluie: true, mer: false, herbe, feuillage, eau: 0x3F76B4, fond: 0x0A2540 }
}

const fn sec(x: Contree) -> Contree {
    Contree { pluie: false, ..x }
}

const fn eau(eau: u32, fond: u32, x: Contree) -> Contree {
    Contree { eau, fond, ..x }
}

const fn mer(e: u32, f: u32, x: Contree) -> Contree {
    Contree { mer: true, eau: e, fond: f, ..x }
}

macro_rules! rangs {
    ($($nom:ident)*) => { rangs!(@ 0; $($nom)*); };
    (@ $k:expr; $nom:ident $($reste:ident)*) => { pub const $nom: Pays = Pays::Autre(PAYS + $k); rangs!(@ $k + 1; $($reste)*); };
    (@ $k:expr;) => {};
}

rangs! { MAINE NOUVELLE_ANGLETERRE CAP_DE_SABLE MARAIS_SALES PINEDE
    BLANCHES FUMANTES CORNOUILLERS
    BOIS_DU_NORD MANOOMIN GRAND_LAC CHENES SAVANE BAYOU EVERGLADES MANGROVE COTE_DU_GOLFE
    HERBES_HAUTES HERBES_COURTES DUNES_HERBEUSES BADLANDS SAPINS_NOIRS TEXAS
    TREMBLES PINS_TORDUS ALPINE SOMMETS GEYSERS
    GRAND_BASSIN DESERT_DE_SEL PLATEAU_ROUGE GRAND_CANYON SONORA GYPSE_BLANC VALLEE_BRULANTE MESA
    SEQUOIAS GRANITE CASCADES
    FORET_PLUVIALE COTE_DES_SEQUOIAS COLLINES_DOREES CHAPARRAL VALLEE_CENTRALE
    MER_ATLANTIQUE GOLFE PACIFIQUE VARECH }

pub static CONTREES: &[Contree] = &[
    // La cote atlantique.
    c(0, "cote_du_maine", "Côte rocheuse du Maine", Biome::Cedar, 0.35, 0.8, 0x6E9A5A, 0x567F4A),
    c(1, "nouvelle_angleterre", "Forêt d'automne de Nouvelle-Angleterre", Biome::Maple, 0.5, 0.8, 0x8A9E4C, 0xC77A2E),
    c(2, "cap_de_sable", "Cap de sable et tourbières", Biome::Plains, 0.6, 0.8, 0x9DA45A, 0x7C8E48),
    eau(0x4A7A74, 0x16302C, c(3, "marais_sales", "Marais salés", Biome::Swamp, 0.8, 0.9, 0xA3B04E, 0x7A9A44)),
    c(4, "pinede", "Pinède à longues aiguilles", Biome::Forest, 0.9, 0.7, 0xA8AA54, 0x6E9A44),
    // Les Appalaches.
    c(5, "montagnes_blanches", "Montagnes Blanches", Biome::Mountain, 0.3, 0.8, 0x7C9A58, 0x5C8448),
    c(6, "montagnes_fumantes", "Montagnes Fumantes", Biome::Cedar, 0.6, 0.95, 0x5E9C4C, 0x3F7E3C),
    c(7, "vallee_aux_cornouillers", "Vallée aux cornouillers", Biome::Forest, 0.7, 0.8, 0x78B44E, 0x5E9E42),
    // L'interieur est.
    c(8, "bois_du_nord", "Bois du Nord", Biome::Cedar, 0.28, 0.8, 0x6C9656, 0x4C7A44),
    eau(0x3A6A92, 0x0E2438, c(9, "lacs_a_manoomin", "Lacs à manoomin", Biome::Swamp, 0.35, 0.85, 0x7CA052, 0x5C8A46)),
    eau(0x2F6CA8, 0x0A2444, c(10, "grand_lac", "Grand Lac", Biome::Cedar, 0.35, 0.8, 0x74A056, 0x5C8A46)),
    c(11, "chenes_et_hickorys", "Forêt de chênes et de hickorys", Biome::Forest, 0.7, 0.8, 0x7CB04C, 0x5A983C),
    c(12, "savane_a_chenes", "Savane à chênes", Biome::Plains, 0.75, 0.6, 0xA2B654, 0x76A044),
    eau(0x5E7048, 0x1C2614, c(13, "bayou", "Bayou", Biome::Swamp, 0.9, 0.95, 0x6E8C3C, 0x5E7C38)),
    eau(0x6A8260, 0x20301C, c(14, "everglades", "Everglades", Biome::Swamp, 0.95, 0.95, 0xA6A848, 0x7C9A40)),
    eau(0x3E9A92, 0x103A38, c(15, "mangrove_de_floride", "Mangrove de Floride", Biome::Swamp, 0.95, 0.9, 0x7EA644, 0x4E8C34)),
    eau(0x3AA6B8, 0x0E4250, c(16, "cote_du_golfe", "Côte du Golfe", Biome::Plains, 0.9, 0.8, 0xA8B858, 0x7CA648)),
    // Les Grandes Plaines.
    c(17, "herbes_hautes", "Prairie à herbes hautes", Biome::Plains, 0.7, 0.55, 0xB8B04C, 0x8CA044),
    c(18, "herbes_courtes", "Prairie à herbes courtes", Biome::Plains, 0.7, 0.35, 0xC4B866, 0x9AA050),
    c(19, "dunes_herbeuses", "Dunes herbeuses", Biome::Plains, 0.65, 0.35, 0xC8B872, 0x9AA050),
    c(20, "badlands", "Badlands", Biome::Desert, 0.8, 0.25, 0xC0AE6A, 0x94985A),
    c(21, "collines_aux_sapins_noirs", "Collines aux sapins noirs", Biome::Cedar, 0.4, 0.6, 0x86984E, 0x3E6A3C),
    c(22, "plateau_texan", "Plateau texan", Biome::Desert, 0.95, 0.35, 0xB8AC5C, 0x8A9A4C),
    // Les Rocheuses.
    c(23, "foret_de_trembles", "Forêt de trembles", Biome::Maple, 0.4, 0.6, 0x9AA84E, 0xD8B23A),
    c(24, "foret_de_pins_tordus", "Forêt de pins tordus", Biome::Cedar, 0.3, 0.6, 0x7C9452, 0x50783E),
    c(25, "prairie_alpine", "Prairie alpine", Biome::Mountain, 0.25, 0.7, 0x84AC58, 0x5E8A48),
    c(26, "sommets", "Sommets", Biome::Mountain, -0.4, 0.6, 0x8CA470, 0x6A8A58),
    eau(0x2FA7B4, 0x0C4650, c(27, "bassin_des_geysers", "Bassin des geysers", Biome::Volcano, 0.4, 0.5, 0xA4A862, 0x6E8A48)),
    // Les deserts.
    sec(c(28, "grand_bassin", "Grand Bassin d'armoise", Biome::Desert, 0.6, 0.2, 0xB4B080, 0x94A06E)),
    sec(c(29, "desert_de_sel", "Désert de sel", Biome::Desert, 0.8, 0.05, 0xC4BE94, 0xA0A478)),
    sec(c(30, "plateau_rouge", "Plateau rouge et ses arches", Biome::Desert, 1.2, 0.15, 0xBCA660, 0x94984E)),
    eau(0x7A7A4E, 0x2A2A18, sec(c(31, "grand_canyon", "Grand canyon", Biome::Desert, 1.2, 0.15, 0xB4A45C, 0x8E964C))),
    sec(c(32, "desert_de_sonora", "Désert de Sonora", Biome::Desert, 1.8, 0.15, 0xBEB268, 0x949C4E)),
    sec(c(33, "dunes_de_gypse", "Dunes de gypse", Biome::Desert, 1.5, 0.05, 0xD0CCA0, 0xA4A870)),
    sec(c(34, "vallee_brulante", "Vallée brûlante", Biome::Desert, 2.0, 0.0, 0xC0AC70, 0x9C9450)),
    sec(c(35, "mesa_de_pins", "Mesa de pins", Biome::Cedar, 0.7, 0.35, 0xA8A454, 0x5E8440)),
    // La Sierra et les Cascades.
    c(36, "sequoias_geants", "Bois de séquoias géants", Biome::Cedar, 0.5, 0.7, 0x78A04E, 0x4E7E3E),
    c(37, "vallee_de_granite", "Vallée de granite", Biome::Mountain, 0.4, 0.6, 0x8AA654, 0x5A8444),
    c(38, "volcans_des_cascades", "Volcans des Cascades", Biome::Volcano, 0.3, 0.8, 0x6E9A50, 0x46743E),
    // La cote pacifique.
    eau(0x3E7C8E, 0x0E2C36, c(39, "foret_pluviale", "Forêt pluviale tempérée", Biome::Cedar, 0.5, 1.0, 0x4E9444, 0x2E7034)),
    c(40, "cote_des_sequoias", "Côte des séquoias", Biome::Cedar, 0.6, 0.9, 0x5E9A48, 0x3C7438),
    c(41, "collines_dorees", "Collines dorées", Biome::Plains, 0.9, 0.35, 0xD2B454, 0x86984A),
    c(42, "chaparral", "Chaparral", Biome::Desert, 1.0, 0.25, 0xB6A85C, 0x7C8C48),
    c(43, "vallee_centrale", "Vallée centrale", Biome::Plains, 0.9, 0.4, 0xBEB850, 0x8AA046),
    // Les mers.
    mer(0x2C6494, 0x0A2238, c(44, "atlantique", "Atlantique", Biome::Plains, 0.5, 0.8, 0x7CA04E, 0x5C8E44)),
    mer(0x2CA8B4, 0x0C4652, c(45, "golfe", "Golfe et son récif", Biome::Plains, 0.9, 0.8, 0x9CB052, 0x6E9E44)),
    mer(0x2A6A8E, 0x082A3C, c(46, "pacifique", "Pacifique", Biome::Plains, 0.5, 0.8, 0x7CA04E, 0x5C8E44)),
    mer(0x2E7A7C, 0x0A3030, c(47, "varech_geant", "Forêt de varech géant", Biome::Plains, 0.5, 0.8, 0x7CA04E, 0x5C8E44)),
];

/// Le sol et les plantes d'une contree.
pub struct Terrain {
    /// Le dessus, son remplissage et son epaisseur.
    pub sol: (B, B, i32),
    /// La roche sous la terre, jusqu'a quarante blocs de fond ; STONE : la pierre ordinaire.
    pub roche: B,
    /// Les plantes : combien de colonnes pour mille en portent une, et lesquelles (bloc, poids).
    pub herbes: (u32, &'static [(B, u32)]),
    /// Les arbres : essais pour dix mille colonnes, et lesquels.
    pub arbres: (u32, &'static [(Forme, u32)]),
}

const fn t(sol: (B, B, i32), roche: B, herbes: (u32, &'static [(B, u32)]), arbres: (u32, &'static [(Forme, u32)])) -> Terrain {
    Terrain { sol, roche, herbes, arbres }
}

const G: (B, B, i32) = (GRASS, DIRT, 4);
const S: (B, B, i32) = (SAND, SAND, 4);
const GRIS: B = ishi::NEUVES + (ishi::GRANITE_GRIS - ishi::SEVENTH) as B * 4;
const ROUGE: B = ishi::NEUVES + (ishi::GRES_ROUGE - ishi::SEVENTH) as B * 4;
const CREME: B = ishi::NEUVES + (ishi::GRES_CREME - ishi::SEVENTH) as B * 4;
const CALC: B = ishi::NEUVES + (ishi::CALCAIRE - ishi::SEVENTH) as B * 4;
const ARDO: B = ishi::NEUVES + (ishi::ARDOISE_BLEUE - ishi::SEVENTH) as B * 4;
const H: B = TALLGRASS;

const CHENE: Forme = ailleurs(w::CHENE_BLANC, 0);
const GRAND_CHENE: Forme = ailleurs(w::CHENE_BLANC, 1);
const ERABLE: Forme = ailleurs(w::ERABLE, 0);
const HICKORY: Forme = ailleurs(w::HICKORY, 0);
const PACANIER: Forme = ailleurs(w::PACANIER, 0);
const BOULEAU: Forme = ailleurs(w::BOULEAU_PAPIER, 0);
const PIN_LONG: Forme = ailleurs(w::PIN_LONG, 0);
const CYPRES: Forme = ailleurs(w::CYPRES, 0);
const CORNOUILLER: Forme = ailleurs(w::CORNOUILLER, 0);
const TREMBLE: Forme = ailleurs(w::TREMBLE, 0);
const PONDEROSA: Forme = ailleurs(w::PONDEROSA, 0);
const DOUGLAS: Forme = ailleurs(w::DOUGLAS, 0);
const PETIT_DOUGLAS: Forme = ailleurs(w::DOUGLAS, 1);
const SEQUOIA: Forme = ailleurs(w::SEQUOIA, 1);
const VIEUX_SEQUOIA: Forme = ailleurs(w::SEQUOIA, 2);
const VIEUX_COTIER: Forme = ailleurs(w::SEQUOIA_COTIER, 2);
const VIEUX_DOUGLAS: Forme = ailleurs(w::DOUGLAS, 2);
const POMMIER: Forme = ailleurs(w::POMMIER, 0);
const AVOCATIER: Forme = ailleurs(w::AVOCATIER, 0);
const MIKAN: Forme = ailleurs(w::MIKAN, 0);
const JEUNE_SEQUOIA: Forme = ailleurs(w::SEQUOIA, 0);
const COTIER: Forme = ailleurs(w::SEQUOIA_COTIER, 1);
const JEUNE_COTIER: Forme = ailleurs(w::SEQUOIA_COTIER, 0);
const MESQUITE: Forme = ailleurs(w::MESQUITE, 0);

pub static TERRAINS: [Terrain; 48] = [
    // La cote atlantique.
    t(G, GRIS, (160, &[(H, 8), (WARABI, 3), (CANNEBERGE, 2), (MYRTILLIER, 2)]), (110, &[(PETIT_DOUGLAS, 6), (BOULEAU, 3)])),
    t(G, GRIS, (170, &[(H, 8), (WARABI, 3), (ECHINACEE, 1), (TRILLE, 1)]), (190, &[(ERABLE, 14), (BOULEAU, 4), (CHENE, 4), (POMMIER, 1)])),
    t((GRASS, SAND, 5), STONE, (260, &[(H, 5), (CANNEBERGE, 4), (SPARTINE, 4), (MYRTILLIER, 1), (FIGUIER, 1)]), (14, &[(PIN_LONG, 2), (CHENE, 1)])),
    t((GRASS, DORO, 4), STONE, (620, &[(SPARTINE, 12), (QUENOUILLE, 3)]), (4, &[(PIN_LONG, 1)])),
    t((GRASS, SAND, 5), STONE, (300, &[(H, 16), (BARBON, 6), (SARRACENIE, 2), (RUDBECKIE, 2), (MYRTILLIER, 1)]), (70, &[(PIN_LONG, 8), (CHENE, 1)])),
    // Les Appalaches.
    t(G, GRIS, (150, &[(H, 6), (WARABI, 4), (TRILLE, 1)]), (170, &[(BOULEAU, 4), (PETIT_DOUGLAS, 5), (ERABLE, 2)])),
    t(G, ARDO, (240, &[(H, 5), (WARABI, 5), (RHODODENDRON, 4), (TRILLE, 2)]), (230, &[(CHENE, 4), (ERABLE, 2), (HICKORY, 2), (CORNOUILLER, 1)])),
    t(G, CALC, (280, &[(H, 8), (TRILLE, 2), (RHODODENDRON, 2), (ANCOLIE, 1)]), (110, &[(CORNOUILLER, 14), (CHENE, 4), (HICKORY, 2), (POMMIER, 2)])),
    // L'interieur est.
    t(G, GRIS, (170, &[(H, 10), (WARABI, 12), (TRILLE, 2), (MYRTILLIER, 3)]), (230, &[(PETIT_DOUGLAS, 5), (BOULEAU, 4), (ERABLE, 1)])),
    t((GRASS, TOURBE, 4), STONE, (280, &[(H, 6), (QUENOUILLE, 4), (CANNEBERGE, 2)]), (60, &[(BOULEAU, 4), (PETIT_DOUGLAS, 2)])),
    t(G, GRES_LAC, (160, &[(H, 8), (WARABI, 1)]), (70, &[(BOULEAU, 3), (PETIT_DOUGLAS, 3)])),
    t(G, CALC, (220, &[(H, 9), (WARABI, 2), (TRILLE, 1), (RUDBECKIE, 1)]), (210, &[(CHENE, 5), (HICKORY, 5), (GRAND_CHENE, 1), (ERABLE, 1)])),
    t(G, CALC, (430, &[(H, 9), (BARBON, 4), (RUDBECKIE, 2), (ECHINACEE, 1)]), (16, &[(GRAND_CHENE, 5), (PACANIER, 2)])),
    t((GRASS, DORO, 4), STONE, (260, &[(H, 5), (QUENOUILLE, 4), (SARRACENIE, 1)]), (150, &[(CYPRES, 9), (GRAND_CHENE, 1)])),
    t((GRASS, TOURBE, 3), CALC, (760, &[(SPARTINE, 14), (QUENOUILLE, 3), (SARRACENIE, 1)]), (10, &[(CYPRES, 4), (CHENE, 1)])),
    t((DORO, DORO, 5), CALC, (60, &[(SPARTINE, 1)]), (190, &[(MANGLE, 1)])),
    t((GRASS, SAND, 5), STONE, (240, &[(H, 6), (SPARTINE, 4), (LUPIN, 1)]), (30, &[(GRAND_CHENE, 4), (PACANIER, 4), (PIN_LONG, 4), (MIKAN, 1)])),
    // Les Grandes Plaines.
    t(G, CALC, (820, &[(BARBON, 12), (H, 6), (ECHINACEE, 1), (RUDBECKIE, 1)]), (1, &[(GRAND_CHENE, 1)])),
    t(G, CREME, (560, &[(HERBE_BISON, 12), (H, 4), (RUDBECKIE, 1), (ARMOISE, 1)]), (1, &[(MESQUITE, 1)])),
    t((GRASS, SAND, 6), CREME, (480, &[(HERBE_BISON, 6), (BARBON, 5), (YUCCA, 1)]), (0, &[])),
    t((TERRE_ROUGE, CREME, 3), CREME, (70, &[(HERBE_BISON, 4), (ARMOISE, 3)]), (1, &[(PONDEROSA, 1)])),
    t(G, GRIS, (190, &[(H, 8), (HERBE_BISON, 3), (ANCOLIE, 1)]), (150, &[(PONDEROSA, 6), (PETIT_DOUGLAS, 4)])),
    t((GRASS, DIRT, 3), CALC, (330, &[(HERBE_BISON, 14), (LUPIN, 8), (CASTILLEJA, 4), (YUCCA, 2), (FIGUIER, 2), (AGAVE, 1)]), (18, &[(MESQUITE, 6), (GRAND_CHENE, 1), (PACANIER, 1)])),
    // Les Rocheuses.
    t(G, GRIS, (260, &[(H, 8), (ANCOLIE, 3), (CASTILLEJA, 1)]), (240, &[(TREMBLE, 9), (PETIT_DOUGLAS, 1)])),
    t(G, GRIS, (140, &[(H, 7), (WARABI, 2), (ANCOLIE, 1)]), (230, &[(PIN_TORDU, 7), (PETIT_DOUGLAS, 3)])),
    t(G, GRIS, (520, &[(H, 7), (ANCOLIE, 3), (CASTILLEJA, 3), (LUPIN, 2)]), (5, &[(PETIT_DOUGLAS, 1)])),
    t((STONE, STONE, 1), GRIS, (0, &[]), (0, &[])),
    t((GRASS, GRAVEL, 3), BASALT, (180, &[(H, 6), (HERBE_BISON, 4)]), (16, &[(PIN_TORDU, 1)])),
    // Les deserts.
    t((TERRE_ROUGE_PALE, DIRT, 3), STONE, (330, &[(ARMOISE, 12), (HERBE_BISON, 2)]), (2, &[(PONDEROSA, 1)])),
    t((CROUTE_SEL, CROUTE_SEL, 3), GYPSE, (4, &[(ARMOISE, 1)]), (0, &[])),
    t((AKASUNA, ROUGE, 2), ROUGE, (60, &[(ARMOISE, 5), (YUCCA, 2), (CASTILLEJA, 1)]), (6, &[(MESQUITE, 1)])),
    t((ROUGE, ROUGE, 1), ROUGE, (30, &[(ARMOISE, 4), (YUCCA, 1)]), (2, &[(MESQUITE, 1)])),
    t(S, CREME, (120, &[(CACTUS, 2), (ARMOISE, 4), (YUCCA, 2), (PAVOT, 3), (CASTILLEJA, 1), (FIGUIER, 4), (AGAVE, 3)]), (22, &[(MESQUITE, 1)])),
    t((SABLE_GYPSE, SABLE_GYPSE, 6), GYPSE, (14, &[(YUCCA, 3), (ARMOISE, 1)]), (0, &[])),
    t((TERRE_ROUGE, GRAVEL, 3), CREME, (12, &[(ARMOISE, 1)]), (0, &[])),
    t((GRASS, TERRE_ROUGE, 3), ROUGE, (200, &[(H, 5), (HERBE_BISON, 4), (ARMOISE, 2)]), (90, &[(PONDEROSA, 1)])),
    // La Sierra et les Cascades.
    t(G, GRIS, (200, &[(WARABI, 6), (FOUGERE_EPEE, 3), (H, 4), (LUPIN, 1)]), (76, &[(VIEUX_SEQUOIA, 4), (SEQUOIA, 2), (JEUNE_SEQUOIA, 4), (PONDEROSA, 5), (DOUGLAS, 3)])),
    t(G, GRIS, (320, &[(H, 8), (LUPIN, 2), (CASTILLEJA, 2)]), (70, &[(PONDEROSA, 6), (PETIT_DOUGLAS, 3), (TREMBLE, 1)])),
    t(G, BASALT, (200, &[(H, 5), (WARABI, 4), (LUPIN, 2)]), (190, &[(VIEUX_DOUGLAS, 1), (DOUGLAS, 4), (PETIT_DOUGLAS, 6)])),
    // La cote pacifique.
    t((GRASS, DIRT, 5), STONE, (560, &[(FOUGERE_EPEE, 9), (WARABI, 5), (ZENMAI, 2), (TRILLE, 1)]), (230, &[(VIEUX_DOUGLAS, 4), (DOUGLAS, 6), (JEUNE_COTIER, 1), (ERABLE, 1)])),
    t((GRASS, DIRT, 5), ARDO, (420, &[(FOUGERE_EPEE, 8), (WARABI, 4), (RHODODENDRON, 2), (TRILLE, 1)]), (110, &[(VIEUX_COTIER, 5), (COTIER, 4), (JEUNE_COTIER, 3), (DOUGLAS, 2)])),
    t(G, CREME, (640, &[(H, 14), (PAVOT, 4), (LUPIN, 2)]), (9, &[(GRAND_CHENE, 5), (AVOCATIER, 1)])),
    t((GRASS, DIRT, 3), CREME, (380, &[(ARMOISE, 16), (YUCCA, 4), (PAVOT, 4), (H, 4), (AGAVE, 1), (FIGUIER, 1)]), (45, &[(MESQUITE, 12), (CHENE, 3), (AVOCATIER, 1)])),
    t((GRASS, DIRT, 6), STONE, (340, &[(H, 9), (PAVOT, 4), (LUPIN, 1)]), (3, &[(GRAND_CHENE, 1)])),
    // Les mers.
    t(S, STONE, (0, &[]), (0, &[])),
    t(S, CALC, (0, &[]), (0, &[])),
    t((GRAVEL, GRAVEL, 4), STONE, (0, &[]), (0, &[])),
    t((GRAVEL, GRAVEL, 4), STONE, (0, &[]), (0, &[])),
];

/// Le gres du Grand Lac, la terre claire du Grand Bassin, le pin tordu (la petite forme du ponderosa) et le paletuvier
/// de Floride (celui d'Iriomote : le meme genre d'arbre pousse des deux cotes).
const GRES_LAC: B = CREME;
const TERRE_ROUGE_PALE: B = ARETSUCHI;
const PIN_TORDU: Forme = ailleurs(w::PONDEROSA, 1);
const MANGLE: Forme = crate::trees::HIRUGI;

/// Le rang d'une contree des USA dans `TERRAINS`.
pub fn rang(p: Pays) -> Option<usize> {
    match p {
        Pays::Autre(n) => Some((n.checked_sub(PAYS)?) as usize).filter(|k| *k < TERRAINS.len()),
        _ => None,
    }
}

pub fn terrain(p: Pays) -> &'static Terrain {
    &TERRAINS[rang(p).unwrap_or(17)]
}

/// La contree d'une colonne : sa region, sa place d'est en ouest, sa chaleur, sa hauteur et le trait de son relief.
pub fn contree(seed: Seed, x: i32, z: i32, col: &Colonne) -> Pays {
    let l = &col.lieu;
    let (c, p) = (l.chaleur, l.part);
    let h = col.h - seed.sea();
    // Une grande tache de foret ou de clairiere, la meme pour toute la region.
    let tache = || fbm2(x as f64 / 260.0, z as f64 / 260.0, seed.wrapping_add(0x1C01), 3);
    match col.trait_ {
        Trait::Golfe => return GOLFE,
        Trait::GrandLac => return GRAND_LAC,
        Trait::Badlands => return BADLANDS,
        Trait::Dunes => return DUNES_HERBEUSES,
        Trait::CollinesNoires => return SAPINS_NOIRS,
        Trait::Geysers => return GEYSERS,
        Trait::Sel => return DESERT_DE_SEL,
        Trait::Gypse => return GYPSE_BLANC,
        Trait::ValleeBrulante => return VALLEE_BRULANTE,
        Trait::Volcan => return if h > 92 { SOMMETS } else { CASCADES },
        Trait::Canyon => return GRAND_CANYON,
        Trait::Mer => {
            let pacifique = matches!(l.region, Region::Pacifique) || l.region == Region::Ocean && p < 0.5 + tache() as f64 * 0.12;
            return if c > 0.9 && !pacifique {
                GOLFE
            } else if !pacifique {
                MER_ATLANTIQUE
            } else if h > -27 && (0.25..0.85).contains(&c) && tache() > -0.25 {
                VARECH
            } else {
                PACIFIQUE
            };
        }
        Trait::Auge | Trait::Aucun => {}
    }
    match l.region {
        Region::Atlantique | Region::Ocean => {
            if c > 0.94 || c > 0.88 && p < 0.35 {
                MANGROVE
            } else if c > 0.85 {
                EVERGLADES
            } else if c > 0.7 {
                if p < 0.35 { MARAIS_SALES } else { PINEDE }
            } else if c > 0.55 {
                if p < 0.3 { MARAIS_SALES } else if p > 0.75 { CHENES } else { PINEDE }
            } else if c > 0.4 && p < 0.42 {
                CAP_DE_SABLE
            } else if c < 0.3 && p < 0.5 {
                MAINE
            } else {
                NOUVELLE_ANGLETERRE
            }
        }
        Region::Appalaches => {
            if c < 0.33 {
                BLANCHES
            } else if h < 32 {
                CORNOUILLERS
            } else {
                FUMANTES
            }
        }
        Region::Interieur => {
            if c > 0.91 {
                COTE_DU_GOLFE
            } else if c > 0.77 {
                BAYOU
            } else if c < 0.3 {
                if h < 7 || tache() > 0.2 { MANOOMIN } else { BOIS_DU_NORD }
            } else if p > 0.62 + tache() as f64 * 0.3 {
                SAVANE
            } else {
                CHENES
            }
        }
        Region::Plaines => {
            if c > 0.72 && p > 0.3 {
                TEXAS
            } else if p < 0.46 + tache() as f64 * 0.2 {
                HERBES_HAUTES
            } else {
                HERBES_COURTES
            }
        }
        Region::Rocheuses => {
            if h > 148 {
                SOMMETS
            } else if h > 112 {
                ALPINE
            } else if tache() > 0.06 {
                TREMBLES
            } else {
                PINS_TORDUS
            }
        }
        Region::Deserts => {
            if c < 0.36 {
                if h > 92 { PINS_TORDUS } else { GRAND_BASSIN }
            } else if c < 0.68 {
                if h > 74 || h > 58 && tache() > 0.02 { MESA } else { PLATEAU_ROUGE }
            } else {
                SONORA
            }
        }
        Region::Sierra => {
            if c < 0.45 {
                CASCADES
            } else if h > 138 {
                SOMMETS
            } else if col.trait_ == Trait::Auge || h > 100 {
                GRANITE
            } else if h < 26 {
                COLLINES_DOREES
            } else {
                SEQUOIAS
            }
        }
        Region::Pacifique => {
            if c < 0.32 {
                FORET_PLUVIALE
            } else if p < 0.5 && h < 22 {
                VALLEE_CENTRALE
            } else if c < 0.52 {
                COTE_DES_SEQUOIAS
            } else if c < 0.72 {
                COLLINES_DOREES
            } else {
                CHAPARRAL
            }
        }
    }
}

/// Le dessus d'une colonne, son remplissage et son epaisseur. `raide` : une pente ou la terre ne tient pas.
pub fn dessus(seed: Seed, x: i32, z: i32, h: i32, p: Pays, raide: bool) -> (B, B, i32) {
    let t = terrain(p);
    let mer = seed.sea();
    let grain = || fbm2(x as f64 / 9.0, z as f64 / 9.0, seed.wrapping_add(0x1C02), 2);
    let (top, fill, n) = t.sol;
    if h < mer {
        // Les fonds : du sable pres du bord, la vase des marais, des graviers au large.
        return match p {
            BAYOU | EVERGLADES | MARAIS_SALES | MANGROVE | MANOOMIN => (DORO, DORO, 3),
            MAINE | GRAND_CANYON | PACIFIQUE | VARECH | MER_ATLANTIQUE => if grain() > 0.1 { (SAND, SAND, 3) } else { (GRAVEL, GRAVEL, 3) },
            FORET_PLUVIALE | CASCADES | GRANITE | SEQUOIAS | VALLEE_CENTRALE => (GRAVEL, GRAVEL, 3),
            _ => (SAND, SAND, 4),
        };
    }
    if h <= mer + 1 {
        // Les rivages : galets au nord, vase des marais, sable ailleurs.
        match p {
            BAYOU | EVERGLADES | MARAIS_SALES | MANGROVE | MANOOMIN | VALLEE_BRULANTE | DESERT_DE_SEL | GYPSE_BLANC => {}
            MAINE | CASCADES => return if grain() > 0.0 { (GRAVEL, GRAVEL, 3) } else { (GRIS, GRIS, 2) },
            PLATEAU_ROUGE | GRAND_CANYON => return (AKASUNA, AKASUNA, 3),
            _ => return (SAND, SAND, 4),
        }
    }
    if raide && !matches!(p, GYPSE_BLANC | DUNES_HERBEUSES | BADLANDS | GRAND_CANYON | PLATEAU_ROUGE) {
        return (t.roche, t.roche, 2);
    }
    match p {
        SOMMETS if grain() > 0.25 => (GRAVEL, GRIS, 2),
        SOMMETS => (GRIS, GRIS, 2),
        MAINE if grain() > 0.28 => (GRIS, GRIS, 2),
        GRANITE if grain() > 0.2 && h > mer + 60 => (GRIS, GRIS, 2),
        CASCADES if h > mer + 70 => (BASALT, BASALT, 3),
        // Les strates des badlands et des canyons se lisent dans la roche (voir `roche_a`).
        BADLANDS | GRAND_CANYON if raide => (strate(h), strate(h - 1), 1),
        PLATEAU_ROUGE if raide => (ROUGE, ROUGE, 2),
        GEYSERS if grain() > 0.12 => (GYPSE, CALC, 3),
        SONORA if grain() > 0.3 => (GRAVEL, SAND, 3),
        VALLEE_BRULANTE if grain() > 0.05 => (CROUTE_SEL, CROUTE_SEL, 2),
        TEXAS if grain() > 0.34 => (CALC, CALC, 2),
        FORET_PLUVIALE if grain() > 0.22 => (MOSS, DIRT, 4),
        SAVANE | HERBES_HAUTES | HERBES_COURTES => (top, fill, n),
        _ => (top, fill, n),
    }
}

/// Les bandes de couleur des falaises : gres rouge, gres creme, calcaire, terre cuite.
pub fn strate(y: i32) -> B {
    match y.rem_euclid(23) {
        0..=5 => ROUGE,
        6 | 7 => CREME,
        8..=11 => crate::dyes::terracotta(1),
        12 | 13 => CALC,
        14..=18 => ROUGE,
        19 => crate::dyes::terracotta(14),
        _ => CREME,
    }
}

/// La roche d'une colonne a la hauteur `y`, a `fond` blocs sous la surface ; None : la pierre ordinaire.
pub fn roche_a(p: Pays, y: i32, fond: i32) -> Option<B> {
    if fond > 44 {
        return None;
    }
    match p {
        BADLANDS | GRAND_CANYON | PLATEAU_ROUGE => Some(strate(y)),
        _ => Some(terrain(p).roche).filter(|r| *r != STONE),
    }
}

/// La musique d'une contree (lot T14) : celle du paysage qui lui ressemble le plus (les noms d'`audio::region_music`).
/// None : les contrees du Japon ont la leur.
pub fn musique(p: Pays) -> Option<&'static str> {
    rang(p)?;
    Some(match p {
        HERBES_HAUTES | HERBES_COURTES | DUNES_HERBEUSES | VALLEE_CENTRALE | COLLINES_DOREES => "plaine",
        SAVANE | TEXAS | CHAPARRAL | GRAND_BASSIN => "savanna",
        NOUVELLE_ANGLETERRE | CHENES | TREMBLES | PINEDE | FUMANTES => "foret",
        CORNOUILLERS => "fleurs",
        ALPINE => "prairie",
        SOMMETS | BLANCHES => "cimes",
        SONORA | DESERT_DE_SEL | GYPSE_BLANC | VALLEE_BRULANTE => "desert",
        BADLANDS | PLATEAU_ROUGE | GRAND_CANYON | MESA | GEYSERS => "badlands",
        BAYOU | EVERGLADES | MANGROVE | MARAIS_SALES | MANOOMIN => "marais",
        FORET_PLUVIALE | COTE_DES_SEQUOIAS | SEQUOIAS => "lisiere",
        BOIS_DU_NORD | SAPINS_NOIRS | PINS_TORDUS | CASCADES | GRANITE => "taiga",
        CAP_DE_SABLE | COTE_DU_GOLFE | MAINE => "beach",
        _ => "ocean",
    })
}

/// Le theme a elle d'une contree (lot O13, `docs/sons-usa.md`) ; en ville, celui de la ville.
pub fn theme(seed: crate::gen::Seed, p: Pays, x: i32, z: i32) -> &'static str {
    if let Some(v) = super::villages::villes(seed, x - 24, z - 24, x + 24, z + 24).iter().find(|v| !v.sorte.nation()) {
        return if v.sorte.mot() == "ville_art_deco" { "usa_ville" } else { "usa_bourg" };
    }
    match p {
        MAINE | CAP_DE_SABLE | MER_ATLANTIQUE => "usa_cote",
        NOUVELLE_ANGLETERRE | BLANCHES => "usa_automne",
        FUMANTES | CORNOUILLERS => "usa_appalaches",
        BOIS_DU_NORD | MANOOMIN | GRAND_LAC => "usa_nord",
        CHENES | SAVANE => "usa_midwest",
        PINEDE | MARAIS_SALES => "usa_sud",
        BAYOU | EVERGLADES | MANGROVE | COTE_DU_GOLFE | GOLFE => "usa_bayou",
        HERBES_HAUTES | HERBES_COURTES | DUNES_HERBEUSES => "usa_plaines",
        BADLANDS | SAPINS_NOIRS => "usa_badlands",
        TEXAS | SONORA | GYPSE_BLANC => "usa_texas",
        TREMBLES | PINS_TORDUS | ALPINE | SOMMETS | GRANITE => "usa_rocheuses",
        GEYSERS | CASCADES => "usa_geysers",
        GRAND_BASSIN | DESERT_DE_SEL | VALLEE_BRULANTE => "usa_desert",
        PLATEAU_ROUGE | GRAND_CANYON | MESA => "usa_canyon",
        SEQUOIAS | FORET_PLUVIALE | COTE_DES_SEQUOIAS => "usa_geants",
        COLLINES_DOREES | CHAPARRAL | VALLEE_CENTRALE => "usa_californie",
        _ => "usa_large",
    }
}

/// Une plante seule tient-elle sur ce bloc ? Les plantes seches tiennent aussi sur le sable et les croutes.
pub fn tient(b: B, g: Genre, dessous: B) -> bool {
    let terre = is_dirt(dessous) || matches!(dessous, GRASS | MOSS | FARMLAND);
    match g {
        Genre::Cube | Genre::Sable | Genre::Terre | Genre::Poste | Genre::Lit | Genre::Cloche | Genre::Machine | Genre::Vitre | Genre::Cloture => true,
        // Un meuble pose ses pieds quelque part ; le plafonnier et la moitie haute tiennent ailleurs.
        Genre::Piece | Genre::Plate => true,
        Genre::Meuble => b == PLAFONNIER || dessous == b || crate::blocks::solid(dessous, 0),
        // Le serveur regarde aussi ses cotes (un bras tient au tronc).
        Genre::Cactus => dessous == b || matches!(dessous, SAND | AKASUNA | GRAVEL),
        Genre::Baies => match b {
            AGAVE | FIGUIER => terre || matches!(dessous, SAND | AKASUNA | GRAVEL),
            _ => terre,
        },
        Genre::Fruit => crate::woods::leaves_of(dessous).and_then(super::arbres::fruit) == Some(b),
        Genre::Lacustre => dessous == WATER,
        Genre::Grimpante => true,
        Genre::Seche if b == TETE_JOSUE => dessous == JOSUE || terre || matches!(dessous, SAND | AKASUNA | GRAVEL),
        Genre::Plante => terre,
        Genre::Haute => terre || dessous == b || b == QUENOUILLE && matches!(dessous, SAND | NENDO),
        Genre::Seche => terre || matches!(dessous, SAND | AKASUNA | GRAVEL | SABLE_GYPSE | CROUTE_SEL),
        Genre::Pendante => foliage(dessous) || opaque(dessous) || dessous == b,
        Genre::Culture => dessous == FARMLAND || dessous == b && haut_de(b),
    }
}

/// Une culture de deux blocs de haut (le mais).
pub fn haut_de(b: B) -> bool {
    neuf(b).is_some_and(|n| n.genre == Genre::Culture && n.textures > 8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarante_huit_contrees_numerotees() {
        assert_eq!((CONTREES.len(), TERRAINS.len()), (48, 48));
        assert_eq!((rang(VARECH), rang(MAINE), rang(Pays::Plains)), (Some(47), Some(0), None));
        for (k, c) in CONTREES.iter().enumerate() {
            assert_eq!(c.numero, PAYS + k as u32);
            assert!(TERRAINS[k].herbes.0 == 0 || !TERRAINS[k].herbes.1.is_empty());
        }
    }

    /// T4 : chaque contree se trouve quelque part, et pas en miettes.
    #[test]
    fn toutes_les_contrees_existent() {
        let seed = crate::terre::graine(Seed::current(12345), crate::terre::USA);
        let mut n = [0u32; 48];
        for i in 0..1536 {
            for j in 0..512 {
                n[rang(super::super::colonne(seed, -i * 8, (j - 256) * 16).1).unwrap()] += 1;
            }
        }
        let rares: Vec<_> = n.iter().enumerate().filter(|(_, v)| **v < 350).map(|(k, v)| (CONTREES[k].mot, *v)).collect();
        assert!(rares.is_empty(), "trop rares sur {} : {rares:?}", 1536 * 512);
    }
}
