//! Les trente-huit contrees de la Suisse (lot A3) : leurs couleurs et leur climat (`CONTREES`), leur sol, leurs
//! herbes et leurs bois (`TERRAINS`, dans le meme ordre), et laquelle se trouve ou. Leurs numeros suivent ceux des
//! USA : 48 a 85.
//!
//! Les cinq etages (blocs au-dessus des lacs) : collines 0 a 30, montagne 30 a 75, sous les cimes 75 a 125, alpage
//! 125 a 170, neiges au-dessus. Monter change la contree, donc la temperature : la neige suit l'altitude.
use super::regions::Region;
use super::relief::{Colonne, Trait};
use crate::apport::*;
use crate::blocks::*;
use crate::flowers::{AZAMI, KIKYO, NADESHIKO, SHIRAYURI, SUZURAN, TANPOPO, TSUBAKI};
use crate::gen::{Biome, Pays, Seed};
use crate::ishi;
use crate::pays::Contree;
use crate::registre::PAYS;
use crate::trees::{ailleurs, Forme};
use crate::util::fbm2;
use crate::woods as w;

/// Le premier numero des contrees suisses, apres les quarante-huit des USA.
pub const PREMIERE: u32 = 48;

#[allow(clippy::too_many_arguments)]
const fn c(k: u32, mot: &'static str, nom: &'static str, famille: Biome, temperature: f32, humidite: f32, herbe: u32, feuillage: u32) -> Contree {
    Contree { numero: PAYS + k, mot, nom, famille, temperature, humidite, pluie: true, mer: false, herbe, feuillage, eau: 0x3A7AA8, fond: 0x0C2A44 }
}

const fn eau(eau: u32, fond: u32, x: Contree) -> Contree {
    Contree { eau, fond, ..x }
}

macro_rules! rangs {
    ($($nom:ident)*) => { rangs!(@ 48; $($nom)*); };
    (@ $k:expr; $nom:ident $($reste:ident)*) => { pub const $nom: Pays = Pays::Autre(PAYS + $k); rangs!(@ $k + 1; $($reste)*); };
    (@ $k:expr;) => {};
}

rangs! { COLLINES_CULTIVEES VERGERS HETRAIE RIVE_ROSEAUX GRAND_LAC COTEAU_VIGNES PLAINE_NOIRE EMMENTAL
    CRETES_SAPINS PATURAGE_BOISE TOURBIERE COMBE FALAISES_BLANCHES
    PRES_NARCISSES SAPINS_EPICEAS MARAIS_ALTITUDE CRETES_CALCAIRES LAC_FALAISES
    VALLEE_GLACIAIRE PESSIERE ALPAGE LANDE_RHODODENDRONS EBOULIS GRAND_GLACIER CIMES
    PLAINE_FLEUVE STEPPE_ROCHEUSE VIGNES_MURS PINEDE_CLAIRE ABRICOTIERS
    MELEZIN AROLES HAUTE_VALLEE_LACS VALLEE_GRANIT
    CHATAIGNERAIE CAMELIAS LAC_DU_SUD PLAINE_DU_SUD }

pub static CONTREES: &[Contree] = &[
    // Le Plateau.
    c(48, "collines_cultivees", "Collines cultivées", Biome::Plains, 0.6, 0.7, 0x7CB04C, 0x5E9A40),
    c(49, "vergers_a_hautes_tiges", "Vergers à hautes tiges", Biome::Plains, 0.6, 0.7, 0x84B450, 0x62A044),
    c(50, "hetraie", "Hêtraie", Biome::Forest, 0.55, 0.8, 0x6EA44A, 0x4E8E3A),
    eau(0x3E7EA0, 0x0E2C3C, c(51, "rive_de_roseaux", "Rive de roseaux", Biome::Swamp, 0.6, 0.9, 0x8AA650, 0x6A9244)),
    eau(0x2F72A8, 0x0A2440, c(52, "grand_lac", "Grand Lac", Biome::Plains, 0.6, 0.8, 0x7CAC50, 0x5E9642)),
    c(53, "coteau_de_vignes", "Coteau de vignes", Biome::Plains, 0.7, 0.55, 0x94B04C, 0x78A040),
    c(54, "plaine_noire", "Plaine noire", Biome::Plains, 0.6, 0.75, 0x8AAE4E, 0x6A9A42),
    c(55, "collines_de_l_emmental", "Collines de l'Emmental", Biome::Plains, 0.55, 0.8, 0x72B04A, 0x56963C),
    // Le Jura.
    c(56, "cretes_de_sapins", "Crêtes de sapins", Biome::Cedar, 0.45, 0.8, 0x6C9E4C, 0x3E7040),
    c(57, "paturage_boise", "Pâturage boisé", Biome::Plains, 0.45, 0.75, 0x7EAA50, 0x4E7E42),
    eau(0x5A6E50, 0x1C2418, c(58, "haute_tourbiere", "Haute tourbière", Biome::Swamp, 0.4, 0.9, 0x8C9A54, 0x5E7A44)),
    c(59, "combe_aux_dolines", "Combe aux dolines", Biome::Plains, 0.45, 0.75, 0x80A852, 0x5C8A44),
    c(60, "falaises_blanches", "Falaises blanches", Biome::Mountain, 0.45, 0.7, 0x7AA252, 0x52803E),
    // Les Prealpes.
    c(61, "pres_a_narcisses", "Prés à narcisses", Biome::Plains, 0.5, 0.85, 0x6EB250, 0x58983E),
    c(62, "sapins_et_epiceas", "Forêt de sapins et d'épicéas", Biome::Cedar, 0.4, 0.85, 0x5E9248, 0x34603A),
    eau(0x546C4C, 0x1A2618, c(63, "marais_d_altitude", "Marais d'altitude", Biome::Swamp, 0.4, 0.9, 0x86A052, 0x5C8044)),
    c(64, "cretes_calcaires", "Crêtes calcaires", Biome::Mountain, 0.36, 0.7, 0x7CA456, 0x587E44),
    eau(0x2E8494, 0x0A2C34, c(65, "lac_des_falaises", "Lac des falaises", Biome::Cedar, 0.5, 0.8, 0x6EA24C, 0x4C8040)),
    // Les Hautes Alpes.
    c(66, "vallee_glaciaire", "Vallée glaciaire", Biome::Plains, 0.45, 0.8, 0x72A84E, 0x4C7E40),
    c(67, "pessiere_de_montagne", "Pessière de montagne", Biome::Cedar, 0.35, 0.8, 0x5E8E4A, 0x2E5636),
    c(68, "alpage_fleuri", "Alpage fleuri", Biome::Plains, 0.36, 0.7, 0x86B054, 0x5E8A46),
    c(69, "lande_a_rhododendrons", "Lande à rhododendrons", Biome::Plains, 0.36, 0.75, 0x7A9C50, 0x4E7442),
    c(70, "eboulis_et_moraines", "Éboulis et moraines", Biome::Mountain, 0.36, 0.6, 0x8A9E64, 0x627C50),
    c(71, "grand_glacier", "Grand Glacier", Biome::Snow, -0.5, 0.8, 0x8CA67A, 0x6A8A60),
    c(72, "cimes_eternelles", "Cimes éternelles", Biome::Snow, -0.5, 0.8, 0x8CA67A, 0x6A8A60),
    // Les Grandes vallees.
    eau(0x4E8C9C, 0x123038, c(73, "plaine_du_fleuve", "Plaine du fleuve", Biome::Plains, 0.75, 0.5, 0x96AE52, 0x74983E)),
    c(74, "steppe_rocheuse", "Steppe rocheuse", Biome::Plains, 0.85, 0.25, 0xB0AA5E, 0x8A9A4E),
    c(75, "vignes_en_murs_secs", "Vignes en murs secs", Biome::Plains, 0.85, 0.35, 0xA2AC56, 0x84A046),
    c(76, "pinede_claire", "Pinède claire", Biome::Cedar, 0.7, 0.4, 0x9AA856, 0x5E8448),
    c(77, "vergers_d_abricotiers", "Vergers d'abricotiers", Biome::Plains, 0.8, 0.45, 0x9CB052, 0x76A044),
    // Les Alpes du Sud.
    c(78, "melezin", "Mélézin", Biome::Maple, 0.35, 0.7, 0x86A44E, 0x9CB040),
    c(79, "foret_d_aroles", "Forêt d'aroles", Biome::Cedar, 0.33, 0.7, 0x6E9450, 0x3A6040),
    eau(0x2A7C9C, 0x082A38, c(80, "haute_vallee_aux_lacs", "Haute vallée aux lacs", Biome::Plains, 0.35, 0.75, 0x7EA852, 0x5A8846)),
    c(81, "vallee_de_granit", "Vallée de granit", Biome::Mountain, 0.36, 0.6, 0x86A05C, 0x5E7E4A),
    // Le Tessin.
    c(82, "chataigneraie", "Châtaigneraie", Biome::Forest, 0.8, 0.85, 0x6AA644, 0x4C8E38),
    c(83, "collines_aux_camelias", "Collines aux camélias", Biome::Forest, 0.85, 0.85, 0x6EAC48, 0x4E9238),
    eau(0x2A88B4, 0x0A2E48, c(84, "lac_du_sud", "Lac du Sud", Biome::Plains, 0.85, 0.8, 0x7AB04C, 0x58983E)),
    c(85, "plaine_du_sud", "Plaine du Sud", Biome::Plains, 0.85, 0.7, 0x8CB44E, 0x6CA042),
];

/// Le sol et les plantes d'une contree.
pub struct Terrain {
    /// Le dessus, son remplissage et son epaisseur.
    pub sol: (B, B, i32),
    /// La roche sous la terre ; STONE : la pierre ordinaire.
    pub roche: B,
    /// Les plantes : combien de colonnes pour mille en portent une, et lesquelles (bloc, poids).
    pub herbes: (u32, &'static [(B, u32)]),
    /// Les arbres : essais pour dix mille colonnes, et lesquels.
    pub arbres: (u32, &'static [(Forme, u32)]),
}

const fn t(sol: (B, B, i32), roche: B, herbes: (u32, &'static [(B, u32)]), arbres: (u32, &'static [(Forme, u32)])) -> Terrain {
    Terrain { sol, roche, herbes, arbres }
}

pub(crate) const fn pierre(fam: usize) -> B {
    ishi::NEUVES + (fam - ishi::SEVENTH) as B * 4
}

const G: (B, B, i32) = (GRASS, DIRT, 4);
const H: B = TALLGRASS;
pub(crate) const CALC: B = pierre(ishi::CALCAIRE_JAUNE);
pub(crate) const MOLASSE: B = pierre(ishi::MOLASSE);
pub(crate) const GNEISS: B = pierre(ishi::GNEISS);
pub(crate) const GRANIT: B = pierre(ishi::GRANITE_GRIS);
pub(crate) const ARDOISE: B = pierre(ishi::ARDOISE_NOIRE);
pub(crate) const CALC_GRIS: B = pierre(ishi::CALCAIRE);

const EPICEA: Forme = ailleurs(w::EPICEA, 0);
const GRAND_EPICEA: Forme = ailleurs(w::EPICEA, 1);
const SAPIN: Forme = ailleurs(w::SAPIN_BLANC, 0);
const GRAND_SAPIN: Forme = ailleurs(w::SAPIN_BLANC, 1);
const HETRE: Forme = ailleurs(w::HETRE, 0);
const MELEZE: Forme = ailleurs(w::MELEZE, 0);
const AROLE: Forme = ailleurs(w::AROLE, 0);
const PIN: Forme = ailleurs(w::PIN_SYLVESTRE, 0);
const CHATAIGNIER: Forme = ailleurs(w::CHATAIGNIER, 0);
const NOYER: Forme = ailleurs(w::NOYER, 0);
const TILLEUL: Forme = ailleurs(w::TILLEUL, 0);
const SYCOMORE: Forme = ailleurs(w::SYCOMORE, 0);
const GRAND_SYCOMORE: Forme = ailleurs(w::SYCOMORE, 1);
const FRENE: Forme = ailleurs(w::FRENE, 0);
const CERISIER: Forme = ailleurs(w::CERISIER, 0);
const POMMIER: Forme = ailleurs(w::POMMIER, 0);
const ABRICOTIER: Forme = ailleurs(w::ABRICOTIER, 0);

pub static TERRAINS: [Terrain; 38] = [
    // Le Plateau.
    t(G, MOLASSE, (180, &[(H, 12), (TANPOPO, 2), (NADESHIKO, 1), (AZAMI, 1)]), (14, &[(POMMIER, 2), (CERISIER, 2), (NOYER, 1), (TILLEUL, 1), (HETRE, 1)])),
    t(G, MOLASSE, (200, &[(H, 14), (TANPOPO, 3), (NADESHIKO, 1)]), (90, &[(POMMIER, 6), (CERISIER, 5), (NOYER, 2)])),
    t(G, MOLASSE, (90, &[(H, 3), (WARABI, 3), (SUZURAN, 2)]), (220, &[(HETRE, 14), (FRENE, 2), (SAPIN, 1), (TILLEUL, 1)])),
    t((GRASS, NENDO, 3), MOLASSE, (520, &[(QUENOUILLE, 14), (H, 4), (KAKITSUBATA_SUISSE, 1)]), (12, &[(FRENE, 2), (NOYER, 1)])),
    t((SAND, SAND, 3), MOLASSE, (120, &[(H, 6), (TANPOPO, 1)]), (10, &[(FRENE, 1), (TILLEUL, 1)])),
    t(G, MOLASSE, (160, &[(H, 10), (NADESHIKO, 2), (AZAMI, 1)]), (8, &[(NOYER, 1), (CERISIER, 1)])),
    t((GRASS, TOURBE, 4), MOLASSE, (240, &[(H, 14), (QUENOUILLE, 2), (TANPOPO, 1)]), (6, &[(FRENE, 1), (POMMIER, 1)])),
    t(G, MOLASSE, (200, &[(H, 12), (TANPOPO, 3), (KIKYO, 1)]), (70, &[(SAPIN, 4), (EPICEA, 3), (HETRE, 2), (TILLEUL, 1)])),
    // Le Jura.
    t(G, CALC, (100, &[(H, 6), (WARABI, 3), (MYRTILLIER, 1)]), (200, &[(SAPIN, 10), (GRAND_SAPIN, 2), (EPICEA, 4), (HETRE, 2)])),
    t(G, CALC, (210, &[(H, 14), (TANPOPO, 2), (KIKYO, 2), (AZAMI, 1)]), (36, &[(EPICEA, 6), (SAPIN, 2), (GRAND_SYCOMORE, 1)])),
    t((MOSS, TOURBE, 5), CALC, (360, &[(MYRTILLIER, 4), (QUENOUILLE, 2), (H, 6), (KOKEMOMO, 2)]), (24, &[(PIN, 3), (EPICEA, 2)])),
    t(G, CALC, (220, &[(H, 14), (KIKYO, 2), (AZAMI, 2)]), (10, &[(EPICEA, 2), (SYCOMORE, 1)])),
    t(G, CALC, (120, &[(H, 8), (ANCOLIE, 1), (KIKYO, 1)]), (60, &[(HETRE, 4), (SAPIN, 3), (PIN, 1)])),
    // Les Prealpes.
    t(G, CALC_GRIS, (320, &[(SHIRAYURI, 8), (H, 10), (TANPOPO, 2), (KIKYO, 1)]), (14, &[(SYCOMORE, 2), (GRAND_SYCOMORE, 1), (EPICEA, 1)])),
    t(G, CALC_GRIS, (90, &[(WARABI, 5), (H, 3), (MYRTILLIER, 1)]), (230, &[(SAPIN, 7), (EPICEA, 8), (GRAND_EPICEA, 2), (HETRE, 1)])),
    t((MOSS, TOURBE, 5), ARDOISE, (400, &[(QUENOUILLE, 5), (H, 8), (MYRTILLIER, 2), (KOKEMOMO, 2)]), (20, &[(EPICEA, 2), (PIN, 1)])),
    t(G, CALC_GRIS, (120, &[(H, 8), (ANCOLIE, 1), (KIKYO, 2)]), (30, &[(EPICEA, 3), (PIN, 1)])),
    t(G, CALC_GRIS, (110, &[(H, 6), (WARABI, 2)]), (60, &[(SAPIN, 3), (EPICEA, 3), (HETRE, 1)])),
    // Les Hautes Alpes.
    t(G, GNEISS, (240, &[(H, 14), (TANPOPO, 2), (KIKYO, 1), (AZAMI, 1)]), (14, &[(EPICEA, 2), (FRENE, 1), (SYCOMORE, 1)])),
    t(G, GNEISS, (80, &[(WARABI, 3), (MYRTILLIER, 3), (H, 2)]), (240, &[(EPICEA, 10), (GRAND_EPICEA, 3), (MELEZE, 2), (AROLE, 1)])),
    t(G, GNEISS, (360, &[(H, 12), (KIKYO, 4), (NADESHIKO, 2), (TANPOPO, 2), (SHIRAYURI, 1)]), (0, &[])),
    t(G, GNEISS, (420, &[(RHODODENDRON, 10), (MYRTILLIER, 4), (H, 4), (KOKEMOMO, 2)]), (4, &[(AROLE, 1)])),
    t((GRAVEL, GRAVEL, 3), GNEISS, (40, &[(H, 3), (KIKYO, 1)]), (0, &[])),
    t((GLACE_TASSEE, GLACE_TASSEE, 6), GNEISS, (0, &[]), (0, &[])),
    t((SNOW, GNEISS, 2), GNEISS, (0, &[]), (0, &[])),
    // Les Grandes vallees.
    t(G, GNEISS, (260, &[(H, 10), (QUENOUILLE, 3), (TANPOPO, 1)]), (24, &[(FRENE, 4), (NOYER, 1), (POMMIER, 1)])),
    t((GRASS, GRAVEL, 2), GNEISS, (120, &[(H, 6), (AZAMI, 2), (ARMOISE, 1)]), (8, &[(PIN, 2)])),
    t(G, GNEISS, (140, &[(H, 8), (NADESHIKO, 1)]), (4, &[(NOYER, 1)])),
    t(G, GNEISS, (90, &[(H, 6), (AZAMI, 1)]), (120, &[(PIN, 10), (MELEZE, 1)])),
    t(G, GNEISS, (160, &[(H, 12), (TANPOPO, 2)]), (80, &[(ABRICOTIER, 6), (POMMIER, 2), (CERISIER, 2), (NOYER, 1)])),
    // Les Alpes du Sud.
    t(G, GNEISS, (160, &[(H, 12), (KIKYO, 1), (MYRTILLIER, 1)]), (130, &[(MELEZE, 12), (AROLE, 2), (EPICEA, 1)])),
    t(G, GRANIT, (120, &[(MYRTILLIER, 4), (RHODODENDRON, 3), (H, 4)]), (150, &[(AROLE, 10), (MELEZE, 4)])),
    t(G, GRANIT, (240, &[(H, 14), (KIKYO, 2), (TANPOPO, 1)]), (10, &[(MELEZE, 2), (AROLE, 1)])),
    t((GRASS, GRAVEL, 2), GRANIT, (80, &[(H, 6), (RHODODENDRON, 1)]), (6, &[(AROLE, 1), (MELEZE, 1)])),
    // Le Tessin.
    t(G, GNEISS, (100, &[(WARABI, 6), (H, 4), (SUZURAN, 1)]), (210, &[(CHATAIGNIER, 12), (TILLEUL, 1), (FRENE, 1)])),
    t(G, GNEISS, (200, &[(TSUBAKI, 6), (H, 8), (NADESHIKO, 2)]), (60, &[(CHATAIGNIER, 3), (CERISIER, 1), (MIKAN_SUISSE, 1)])),
    t((SAND, SAND, 3), GNEISS, (120, &[(H, 6), (TSUBAKI, 1)]), (8, &[(CHATAIGNIER, 1)])),
    t(G, GNEISS, (200, &[(H, 12), (TANPOPO, 2), (NADESHIKO, 1)]), (20, &[(NOYER, 2), (CERISIER, 1), (FRENE, 1)])),
];

const KAKITSUBATA_SUISSE: B = crate::flowers::KAKITSUBATA;
/// Les jardins du Tessin portent quelques agrumes, venus d'Asie avec le camelia.
const MIKAN_SUISSE: Forme = ailleurs(w::MIKAN, 0);
const GLACE_TASSEE: B = crate::kori::ASSHUKU;

pub fn rang(p: Pays) -> Option<usize> {
    match p {
        Pays::Autre(n) => Some((n.checked_sub(PAYS + PREMIERE)?) as usize).filter(|k| *k < TERRAINS.len()),
        _ => None,
    }
}

pub fn terrain(p: Pays) -> &'static Terrain {
    &TERRAINS[rang(p).unwrap_or(0)]
}

/// Les cinq etages.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Etage {
    Collines,
    Montagne,
    SousLesCimes,
    Alpage,
    Neiges,
}

/// L'etage d'une hauteur au-dessus des lacs ; la limite ondule de quelques blocs.
pub fn etage(seed: Seed, x: i32, z: i32, h: i32) -> Etage {
    let onde = (fbm2(x as f64 / 90.0, z as f64 / 90.0, seed.wrapping_add(0x5C02), 2) * 9.0) as i32;
    match h + onde {
        ..30 => Etage::Collines,
        30..75 => Etage::Montagne,
        75..125 => Etage::SousLesCimes,
        125..170 => Etage::Alpage,
        _ => Etage::Neiges,
    }
}

/// La contree d'une colonne : sa region, son etage et le trait de son relief.
pub fn contree(seed: Seed, x: i32, z: i32, col: &Colonne) -> Pays {
    let l = &col.lieu;
    let h = col.h - seed.sea();
    let tache = col.tache;
    let e = etage(seed, x, z, h);
    // Une petite tache, plus serree, pour les contrees qui se melent.
    let menu = || fbm2(x as f64 / 70.0, z as f64 / 70.0, seed.wrapping_add(0x5C03), 2) as f64;
    match col.trait_ {
        Trait::Glacier if e >= Etage::Alpage => return GRAND_GLACIER,
        Trait::Lac if h < 0 => return GRAND_LAC,
        Trait::LacFalaises if h < 0 => return LAC_FALAISES,
        Trait::LacDuSud if h < 0 => return LAC_DU_SUD,
        Trait::LacHaut => return HAUTE_VALLEE_LACS,
        _ => {}
    }
    if e == Etage::Neiges {
        return if l.region == Region::HautesAlpes && tache > 0.15 { GRAND_GLACIER } else { CIMES };
    }
    if e == Etage::Alpage {
        return match l.region {
            _ if col.trait_ == Trait::Chemin => ALPAGE,
            Region::Jura | Region::Plateau | Region::Prealpes => if col.trait_ == Trait::CreteCalcaire { CRETES_CALCAIRES } else { ALPAGE },
            Region::AlpesDuSud if tache > 0.3 => VALLEE_GRANIT,
            _ if menu() > 0.32 => LANDE_RHODODENDRONS,
            _ if menu() < -0.38 => EBOULIS,
            _ => ALPAGE,
        };
    }
    match l.region {
        Region::Plateau => match col.trait_ {
            Trait::Emmental => EMMENTAL,
            Trait::PlaineNoire => PLAINE_NOIRE,
            _ if h < 0 => GRAND_LAC,
            _ if h <= 2 => RIVE_ROSEAUX,
            _ if e >= Etage::Montagne => if tache > 0.0 { HETRAIE } else { EMMENTAL },
            _ if tache > 0.28 => HETRAIE,
            _ if tache < -0.3 => VERGERS,
            _ if h > 6 && menu() > 0.35 => COTEAU_VIGNES,
            _ => COLLINES_CULTIVEES,
        },
        Region::Jura => match col.trait_ {
            Trait::Combe => COMBE,
            Trait::Tourbiere => TOURBIERE,
            Trait::Falaise => FALAISES_BLANCHES,
            _ if h < 0 => GRAND_LAC,
            _ if h <= 2 => RIVE_ROSEAUX,
            _ if tache > 0.05 || e == Etage::SousLesCimes => CRETES_SAPINS,
            _ => PATURAGE_BOISE,
        },
        Region::Prealpes => match col.trait_ {
            Trait::CreteCalcaire => CRETES_CALCAIRES,
            Trait::Marais => MARAIS_ALTITUDE,
            Trait::LacFalaises => LAC_FALAISES,
            _ if h < 0 => LAC_FALAISES,
            _ if e == Etage::SousLesCimes => SAPINS_EPICEAS,
            _ if tache > 0.12 => SAPINS_EPICEAS,
            _ => PRES_NARCISSES,
        },
        Region::HautesAlpes => match e {
            _ if h < 0 => LAC_FALAISES,
            Etage::Collines => VALLEE_GLACIAIRE,
            Etage::Montagne if col.trait_ == Trait::Auge || tache < -0.25 => VALLEE_GLACIAIRE,
            _ if menu() < -0.45 => EBOULIS,
            _ => PESSIERE,
        },
        Region::GrandesVallees => match col.trait_ {
            Trait::Terrasses => VIGNES_MURS,
            _ if h < 14 || col.trait_ == Trait::Plaine => PLAINE_FLEUVE,
            _ if e == Etage::SousLesCimes => MELEZIN,
            _ if e == Etage::Montagne => PINEDE_CLAIRE,
            _ if tache > 0.2 => ABRICOTIERS,
            _ if menu() > 0.0 => STEPPE_ROCHEUSE,
            _ => PINEDE_CLAIRE,
        },
        Region::AlpesDuSud => match col.trait_ {
            _ if h < 0 => HAUTE_VALLEE_LACS,
            Trait::Auge => if tache > 0.35 { VALLEE_GRANIT } else { HAUTE_VALLEE_LACS },
            _ if e <= Etage::Montagne => MELEZIN,
            _ if tache > 0.1 => AROLES,
            _ if menu() < -0.4 => VALLEE_GRANIT,
            _ => MELEZIN,
        },
        Region::Tessin => match col.trait_ {
            Trait::Plaine => PLAINE_DU_SUD,
            _ if h < 0 => LAC_DU_SUD,
            _ if e == Etage::SousLesCimes => MELEZIN,
            _ if e == Etage::Collines && tache > 0.05 => CAMELIAS,
            _ => CHATAIGNERAIE,
        },
    }
}

/// Le dessus d'une colonne, son remplissage et son epaisseur. `raide` : une pente ou la terre ne tient pas.
pub fn dessus(seed: Seed, x: i32, z: i32, h: i32, p: Pays, raide: bool) -> (B, B, i32) {
    let t = terrain(p);
    let mer = seed.sea();
    let grain = || fbm2(x as f64 / 9.0, z as f64 / 9.0, seed.wrapping_add(0x5C04), 2);
    let (top, fill, n) = t.sol;
    if h < mer {
        return match p {
            TOURBIERE | MARAIS_ALTITUDE | RIVE_ROSEAUX => (DORO, DORO, 3),
            LAC_FALAISES | HAUTE_VALLEE_LACS | PLAINE_FLEUVE => (GRAVEL, GRAVEL, 3),
            _ => if grain() > 0.15 { (SAND, SAND, 3) } else { (GRAVEL, GRAVEL, 3) },
        };
    }
    if h <= mer + 1 {
        match p {
            TOURBIERE | MARAIS_ALTITUDE | RIVE_ROSEAUX | GRAND_GLACIER | CIMES => {}
            HAUTE_VALLEE_LACS | LAC_FALAISES | VALLEE_GRANIT => return (GRAVEL, GRAVEL, 3),
            _ => return if grain() > 0.0 { (SAND, SAND, 3) } else { (GRAVEL, GRAVEL, 3) },
        }
    }
    let haut = h - mer;
    if raide {
        return match p {
            GRAND_GLACIER => (GLACE_TASSEE, GLACE_TASSEE, 4),
            CIMES if haut > 186 && grain() > -0.1 => (SNOW, t.roche, 1),
            _ => (t.roche, t.roche, 2),
        };
    }
    match p {
        CIMES if haut > 180 || grain() > -0.2 => (SNOW, SNOW, 2 + (haut - 170).clamp(0, 30) / 10),
        CIMES => (t.roche, t.roche, 2),
        GRAND_GLACIER => (SNOW, GLACE_TASSEE, 7),
        EBOULIS if grain() > 0.1 => (t.roche, t.roche, 2),
        VALLEE_GRANIT | FALAISES_BLANCHES if grain() > 0.3 => (t.roche, t.roche, 2),
        STEPPE_ROCHEUSE if grain() > 0.35 => (GRAVEL, GRAVEL, 2),
        PESSIERE | SAPINS_EPICEAS | AROLES if grain() > 0.45 => (MOSS, DIRT, 3),
        _ => (top, fill, n),
    }
}

/// La roche d'une colonne a `fond` blocs sous la surface ; None : la pierre ordinaire.
pub fn roche_a(p: Pays, fond: i32) -> Option<B> {
    if fond > 48 {
        return None;
    }
    Some(terrain(p).roche).filter(|r| *r != STONE)
}

/// La musique d'une contree : celle du paysage qui lui ressemble le plus (les noms d'`audio::region_music`).
/// La musique d'une region (A14) : un dossier par region, puis celui du bourg quand on y est. Tant qu'il est vide, la
/// musique de la contree joue (voir `musique`).
pub fn theme(seed: Seed, x: i32, z: i32) -> &'static str {
    if !crate::villages::autour(seed, x - 24, z - 24, x + 24, z + 24).is_empty() {
        return "suisse_bourg";
    }
    match super::regions::lieu(seed, x, z).region {
        Region::Jura => "suisse_jura",
        Region::Plateau => "suisse_plateau",
        Region::Prealpes => "suisse_prealpes",
        Region::HautesAlpes => "suisse_hautes_alpes",
        Region::GrandesVallees => "suisse_grandes_vallees",
        Region::AlpesDuSud => "suisse_alpes_du_sud",
        Region::Tessin => "suisse_tessin",
    }
}

pub fn musique(p: Pays) -> Option<&'static str> {
    rang(p)?;
    Some(match p {
        COLLINES_CULTIVEES | VERGERS | COTEAU_VIGNES | PLAINE_NOIRE | PLAINE_DU_SUD | PLAINE_FLEUVE | ABRICOTIERS | VIGNES_MURS => "plaine",
        HETRAIE | CHATAIGNERAIE | CAMELIAS => "foret",
        PRES_NARCISSES | ALPAGE | PATURAGE_BOISE | EMMENTAL | COMBE | VALLEE_GLACIAIRE | LANDE_RHODODENDRONS => "prairie",
        CRETES_SAPINS | SAPINS_EPICEAS | PESSIERE | MELEZIN | AROLES | PINEDE_CLAIRE => "taiga",
        CIMES | GRAND_GLACIER | EBOULIS | CRETES_CALCAIRES | FALAISES_BLANCHES | VALLEE_GRANIT => "cimes",
        TOURBIERE | MARAIS_ALTITUDE | RIVE_ROSEAUX => "marais",
        STEPPE_ROCHEUSE => "savanna",
        _ => "ocean",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trente_huit_contrees_a_la_suite_des_usa() {
        assert_eq!((CONTREES.len(), TERRAINS.len()), (38, 38));
        for (k, c) in CONTREES.iter().enumerate() {
            assert_eq!(c.numero, PAYS + PREMIERE + k as u32, "{}", c.mot);
        }
        assert_eq!(PLAINE_DU_SUD, Pays::Autre(PAYS + 85));
        assert_eq!(crate::pays::contree(PAYS + 48).map(|c| c.mot), Some("collines_cultivees"));
        // La neige suit l'altitude : les cimes gelent partout, l'alpage pas a son pied.
        for c in CONTREES {
            let froid = c.temperature < crate::pays::FREEZING;
            assert_eq!(froid, matches!(c.mot, "grand_glacier" | "cimes_eternelles"), "{}", c.mot);
        }
    }
}
