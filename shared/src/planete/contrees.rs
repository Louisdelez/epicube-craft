//! Ce que chaque milieu de la Terre montre dans le jeu (lots V1 et V6 du plan, `docs/plan-terre/05-surface.md`) : ses
//! couleurs et son climat (`CONTREES`), le bloc de chaque matiere (`bloc`), et ce qui y pousse (`FLORES`) : les especes
//! du pays d'abord, celles du climat sinon. Le meme rang partout : celui de `milieu`.
use super::milieu::{Matiere, Milieu, MILIEUX};
use crate::apport::*;
use crate::blocks::*;
use crate::flowers::*;
use crate::gen::Biome;
use crate::ishi;
use crate::pays::{Contree, Pays};
use crate::registre::PAYS;
use crate::trees::*;
use crate::woods as w;

/// Le premier numero des milieux parmi les contrees : loin des pays.
const PREMIER: u32 = PAYS + 200;

const fn c(k: u32, mot: &'static str, nom: &'static str, famille: Biome, temperature: f32, humidite: f32, herbe: u32, feuillage: u32) -> Contree {
    Contree { numero: PREMIER + k, mot, nom, famille, temperature, humidite, pluie: humidite > 0.2, mer: false, herbe, feuillage: sans_virer(feuillage), eau: 0x3F78CC }
}
/// Un feuillage se teint par son ecart a celui de la plaine (0x77AB2F), et les images des arbres sont deja vertes : un vert froid les bleuirait, celui
/// d'une savane les roussirait en pleines pluies. L'ecart les eclaircit ou les fonce, sans les faire virer.
const fn sans_virer(f: u32) -> u32 {
    let (r, v, b) = (f >> 16 & 255, f >> 8 & 255, f & 255);
    let (rouge, bleu) = (0x77 * v * 11 / (0xAB * 10), 0x2F * v * 11 / (0xAB * 10));
    (if r < rouge { r } else { rouge }) << 16 | v << 8 | if b < bleu { b } else { bleu }
}
const fn eau(eau: u32, x: Contree) -> Contree {
    Contree { eau, ..x }
}
const fn mer(eau: u32, x: Contree) -> Contree {
    Contree { mer: true, eau, ..x }
}

pub static CONTREES: [Contree; MILIEUX] = [
    // Le large n'a presque rien dans son eau : elle est d'un bleu profond, un peu plus verte ou la vie foisonne (Jerlov).
    mer(0x2151C2, c(0, "mer_polaire", "Mer polaire", Biome::Plains, -0.3, 0.6, 0x80A46C, 0x5E8A54)),
    mer(0x2255B8, c(1, "mer_froide", "Mer froide", Biome::Plains, 0.3, 0.8, 0x7CA04E, 0x5C8E44)),
    mer(0x1E4BCB, c(2, "mer_temperee", "Mer tempérée", Biome::Plains, 0.6, 0.8, 0x8CAC4E, 0x669644)),
    mer(0x193DD8, c(3, "mer_chaude", "Mer chaude", Biome::Plains, 0.95, 0.8, 0x9CB052, 0x6E9E44)),
    eau(0x5C7A4C, c(4, "amazonie", "Forêt amazonienne", Biome::Forest, 0.95, 1.0, 0x4FAE34, 0x33962A)),
    eau(0x5E7448, c(5, "foret_du_congo", "Forêt du Congo", Biome::Forest, 0.95, 1.0, 0x58A838, 0x3A8E2C)),
    eau(0x4A8E7C, c(6, "jungle_d_asie", "Jungle d'Asie", Biome::Bamboo, 0.95, 1.0, 0x52B43C, 0x369A30)),
    c(7, "cerrado", "Cerrado", Biome::Plains, 0.95, 0.5, 0xB0B24C, 0x86A03E),
    c(8, "savane_d_afrique", "Savane d'Afrique", Biome::Plains, 1.2, 0.35, 0xC6B650, 0x98A244),
    c(9, "foret_de_mousson", "Forêt de mousson", Biome::Forest, 0.95, 0.7, 0x94B446, 0x6C9E38),
    c(10, "savane_australe", "Savane d'Australie", Biome::Plains, 1.2, 0.35, 0xBEAE54, 0x8E9C50),
    c(11, "sahara", "Sahara", Biome::Desert, 2.0, 0.0, 0xC4B26C, 0x9AA052),
    c(12, "kalahari", "Kalahari", Biome::Desert, 1.8, 0.1, 0xC6AE62, 0x9A9C4E),
    c(13, "outback", "Outback", Biome::Desert, 1.8, 0.1, 0xC4A85C, 0x969A56),
    c(14, "desert_d_amerique", "Désert d'Amérique", Biome::Desert, 1.8, 0.1, 0xBEB268, 0x949C4E),
    c(15, "grand_bassin_froid", "Grand Bassin froid", Biome::Desert, 0.6, 0.2, 0xB4B080, 0x94A06E),
    c(16, "plateau_du_colorado", "Plateau du Colorado", Biome::Desert, 1.1, 0.15, 0xB8A45C, 0x8E964C),
    c(17, "atacama", "Atacama", Biome::Desert, 1.0, 0.0, 0xBCAE78, 0x98A062),
    c(18, "gobi", "Déserts d'Asie centrale", Biome::Desert, 0.8, 0.1, 0xBEB27A, 0x98A060),
    c(19, "sahel", "Sahel", Biome::Plains, 1.6, 0.2, 0xCCB65A, 0x9CA44A),
    c(20, "steppe", "Steppe", Biome::Plains, 0.6, 0.35, 0xBCB862, 0x90A050),
    c(21, "grandes_plaines", "Grandes Plaines", Biome::Plains, 0.7, 0.4, 0xBEB45A, 0x92A048),
    c(22, "patagonie", "Patagonie", Biome::Plains, 0.5, 0.3, 0xB8B070, 0x8E9A5A),
    c(23, "bush", "Bush australien", Biome::Plains, 1.2, 0.25, 0xBCAC5C, 0x8C9A5A),
    c(24, "deccan", "Plateau du Deccan", Biome::Plains, 1.2, 0.35, 0xB8B04E, 0x8AA040),
    c(25, "garrigue", "Garrigue et maquis", Biome::Plains, 0.9, 0.4, 0xA8B05A, 0x7A924C),
    c(26, "chaparral_du_pacifique", "Collines à chaparral", Biome::Plains, 0.9, 0.4, 0xBCB054, 0x80944A),
    c(27, "campagne_d_europe", "Bois et prés d'Europe", Biome::Forest, 0.6, 0.8, 0x7EB24C, 0x5C9A3C),
    c(28, "bois_d_europe_centrale", "Bois d'Europe centrale", Biome::Forest, 0.5, 0.7, 0x86B04E, 0x62963E),
    c(29, "montagne_boisee_d_europe", "Montagne boisée d'Europe", Biome::Cedar, 0.4, 0.8, 0x78A850, 0x4E8A40),
    c(30, "foret_subalpine", "Forêt subalpine", Biome::Cedar, 0.3, 0.8, 0x80A854, 0x5A8A48),
    c(31, "japon_du_sud", "Forêts du Japon", Biome::Forest, 0.7, 0.9, 0x7CB24A, 0x549A3A),
    c(32, "japon_du_nord", "Forêts du nord du Japon", Biome::Maple, 0.4, 0.8, 0x80AA52, 0x5E9444),
    c(33, "chine_verte", "Forêts de Chine", Biome::Bamboo, 0.8, 0.8, 0x7CB048, 0x569638),
    c(34, "mandchourie", "Forêts de Mandchourie", Biome::Maple, 0.4, 0.6, 0x8CAA50, 0x669042),
    c(35, "est_de_l_amerique", "Forêts de l'est américain", Biome::Maple, 0.55, 0.8, 0x7EAE4A, 0x5C983A),
    c(36, "sud_de_l_amerique", "Forêts du sud américain", Biome::Forest, 0.85, 0.8, 0x8CB04A, 0x649A3E),
    c(37, "cote_nord_pacifique", "Forêt humide du Pacifique", Biome::Cedar, 0.5, 1.0, 0x569C48, 0x347838),
    c(38, "montagnes_rocheuses", "Montagnes Rocheuses", Biome::Cedar, 0.35, 0.6, 0x8AA254, 0x587E42),
    c(39, "bois_d_eucalyptus", "Bois d'eucalyptus", Biome::Forest, 0.8, 0.6, 0x9CAA52, 0x748C50),
    c(40, "nouvelle_zelande", "Forêts de Nouvelle-Zélande", Biome::Cedar, 0.55, 0.9, 0x6CAA48, 0x448A3A),
    c(41, "foret_valdivienne", "Forêt valdivienne", Biome::Cedar, 0.5, 1.0, 0x66A048, 0x3E8238),
    c(42, "pampa", "Pampa", Biome::Plains, 0.75, 0.6, 0x9CB450, 0x76A042),
    c(43, "foret_tropicale", "Forêts tropicales d'Amérique", Biome::Forest, 0.85, 0.9, 0x66B03E, 0x449632),
    c(44, "hauts_plateaux_d_afrique", "Hauts plateaux d'Afrique", Biome::Plains, 0.7, 0.6, 0x9CB24A, 0x6E9A3C),
    c(45, "taiga_de_siberie", "Taïga de Sibérie", Biome::Cedar, 0.2, 0.6, 0x809E5A, 0x688E4A),
    c(46, "taiga_d_europe", "Taïga d'Europe", Biome::Cedar, 0.25, 0.7, 0x7CA05A, 0x557F48),
    c(47, "taiga_d_amerique", "Taïga d'Amérique", Biome::Cedar, 0.25, 0.7, 0x789C58, 0x4E7A46),
    c(48, "toundra", "Toundra", Biome::Snow, 0.1, 0.5, 0x96A06A, 0x7A8E58),
    c(49, "islande", "Landes d'Islande", Biome::Volcano, 0.3, 0.8, 0x86A85E, 0x6A9450),
    c(50, "alpage_de_la_terre", "Alpages", Biome::Mountain, 0.2, 0.8, 0x84AE58, 0x5E8E48),
    c(51, "tibet", "Hauts plateaux du Tibet", Biome::Mountain, 0.2, 0.3, 0xAAA868, 0x88965A),
    c(52, "puna", "Puna des Andes", Biome::Mountain, 0.3, 0.3, 0xB4AC64, 0x8E9854),
    c(53, "alpine_des_rocheuses", "Prairie alpine des Rocheuses", Biome::Mountain, 0.2, 0.6, 0x90A85A, 0x648848),
    c(54, "iles_australes", "Îles australes", Biome::Snow, 0.2, 0.9, 0x8AA462, 0x6E9254),
    c(55, "grandes_glaces", "Grandes glaces", Biome::Snow, -0.7, 0.4, 0x80B497, 0x60A17B),
];

/// La contree d'un milieu.
#[inline]
pub fn pays(m: Milieu) -> Pays {
    Pays::Autre(PREMIER + (m as usize).min(MILIEUX - 1) as u32)
}

/// Le bloc d'une matiere (les roches et les sols du jeu : rien n'a du etre dessine pour l'etape 5).
pub fn bloc(m: Matiere) -> B {
    use Matiere::*;
    match m {
        Mer | Lac => WATER,
        Roche => STONE,
        Terre => DIRT,
        Sable => SAND,
        SableCorail => SABLE_CORAIL,
        Gravier => GRAVEL,
        Neige => SNOW_BLOCK,
        Glace => crate::kori::ASSHUKU,
        GlaceBleue => crate::kori::AOGORI,
        Herbe => GRASS,
        Humus => FUYODO,
        Mousse => MOSS,
        Vase => DORO,
        Argile => NENDO,
        Tourbe => TOURBE,
        TerreRouge => TERRE_ROUGE,
        TerreAride => ARETSUCHI,
        SableRouge => AKASUNA,
        Sel => CROUTE_SEL,
        Calcaire => ishi::block(ishi::CALCAIRE),
        CalcaireJaune => ishi::block(ishi::CALCAIRE_JAUNE),
        GresCreme => ishi::block(ishi::GRES_CREME),
        GresRouge => ishi::block(ishi::GRES_ROUGE),
        Basalte => BASALT,
        Tuf => ishi::block(ishi::OYA),
        Andesite => ishi::block(ishi::ANZAN),
        Granite => ishi::block(ishi::GRANITE_GRIS),
        GraniteRose => ishi::block(ishi::MIKAGE),
        Diorite => ishi::block(ishi::SENRYOKU),
        Gneiss => ishi::block(ishi::GNEISS),
        ArdoiseNoire => ishi::block(ishi::ARDOISE_NOIRE),
        ArdoiseBleue => ishi::block(ishi::ARDOISE_BLEUE),
        Marbre => ishi::block(ishi::MARBRE_BLANC),
        SelGemme => SEL_GEMME,
        Gypse => GYPSE,
        Molasse => ishi::block(ishi::MOLASSE),
    }
}

/// Une liste au poids : combien sur mille colonnes (les plantes) ou sur cent places (les arbres), et lesquels.
pub type Plantes = (u32, &'static [(B, u32)]);
pub type Bois = (u32, &'static [(Forme, u32)]);

/// Ce qui pousse dans un milieu. Les arbres se tentent sur une place de cinq blocs de cote.
pub struct Flore {
    /// La foret, le fourre, et les arbres isoles de l'herbe.
    pub foret: Bois,
    pub fourre: Bois,
    pub isoles: Bois,
    /// Sous les arbres, dans le fourre, dans l'herbe ; et sur le sable ou le gravier.
    pub sousbois: Plantes,
    pub buissons: Plantes,
    pub pre: Plantes,
    pub sec: Plantes,
}

const fn a(e: w::Essence, v: Forme) -> Forme {
    ailleurs(e, v)
}
const CHENE: Forme = a(w::CHENE_BLANC, 0);
const GRAND_CHENE: Forme = a(w::CHENE_BLANC, 1);
const EPICEA: Forme = a(w::EPICEA, 0);
const GRAND_EPICEA: Forme = a(w::EPICEA, 1);
const SAPIN: Forme = a(w::SAPIN_BLANC, 0);
const HETRE: Forme = a(w::HETRE, 0);
const MELEZE: Forme = a(w::MELEZE, 0);
const PIN: Forme = a(w::PIN_SYLVESTRE, 0);
const FRENE: Forme = a(w::FRENE, 0);
const TILLEUL: Forme = a(w::TILLEUL, 0);
const BOULEAU: Forme = a(w::BOULEAU_PAPIER, 0);
const TREMBLE: Forme = a(w::TREMBLE, 0);
const ERABLE: Forme = a(w::ERABLE, 0);
const HICKORY: Forme = a(w::HICKORY, 0);
const PIN_LONG: Forme = a(w::PIN_LONG, 0);
const PONDEROSA: Forme = a(w::PONDEROSA, 0);
const PIN_TORDU: Forme = a(w::PONDEROSA, 1);
const DOUGLAS: Forme = a(w::DOUGLAS, 0);
const PETIT_DOUGLAS: Forme = a(w::DOUGLAS, 1);
const VIEUX_DOUGLAS: Forme = a(w::DOUGLAS, 2);
const MESQUITE: Forme = a(w::MESQUITE, 0);
const CHATAIGNIER: Forme = a(w::CHATAIGNIER, 0);
const PALMIER: Forme = a(w::PALMIER, 0);
const ACACIA: Forme = a(w::ACACIA, 0);
const BAOBAB: Forme = a(w::BAOBAB, 0);
const FROMAGER: Forme = a(w::FROMAGER, 0);
const EUCALYPTUS: Forme = a(w::EUCALYPTUS, 0);
const OLIVIER: Forme = a(w::OLIVIER, 0);
const AROLE: Forme = a(w::AROLE, 0);
const SYCOMORE: Forme = a(w::SYCOMORE, 0);

const H: B = TALLGRASS;
const RIEN_A: Bois = (0, &[]);
const RIEN_P: Plantes = (0, &[]);

const fn f(foret: Bois, fourre: Bois, isoles: Bois, sousbois: Plantes, buissons: Plantes, pre: Plantes, sec: Plantes) -> Flore {
    Flore { foret, fourre, isoles, sousbois, buissons, pre, sec }
}
const VIDE: Flore = f(RIEN_A, RIEN_A, RIEN_A, RIEN_P, RIEN_P, RIEN_P, RIEN_P);
/// Le sous-bois et les pres d'un pays tempere d'Europe.
const BOIS_EUROPE: Plantes = (170, &[(WARABI, 7), (H, 6), (SUZURAN, 1), (MYRTILLIER, 1)]);
const PRE_EUROPE: Plantes = (300, &[(H, 44), (KAYA, 3), (TANPOPO, 2), (NAZUNA, 2), (AZAMI, 1), (NADESHIKO, 1)]);
const BUISSON_EUROPE: Plantes = (420, &[(H, 14), (WARABI, 4), (MYRTILLIER, 2), (KAYA, 4)]);
const SOUS_JUNGLE: Plantes = (420, &[(WARABI, 12), (ZENMAI, 5), (H, 8)]);
const TAIGA: Plantes = (230, &[(WARABI, 6), (MYRTILLIER, 3), (KOKEMOMO, 2), (H, 6)]);
const PRE_FROID: Plantes = (240, &[(H, 14), (MYRTILLIER, 1), (KOKEMOMO, 1), (NAZUNA, 1)]);
const HERBE_SECHE: Plantes = (420, &[(H, 14), (KARESHIBA, 6), (KARE_SUSUKI, 3), (KAYA, 3)]);
const SABLE_SEC: Plantes = (16, &[(KARESHIBA, 4), (KAREKI, 3), (KARE_SUSUKI, 1)]);

pub static FLORES: [Flore; MILIEUX] = [
    // Les mers : leurs cotes.
    VIDE,
    VIDE,
    VIDE,
    VIDE,
    // Amazonie, Congo, jungle d'Asie.
    f((78, &[(KUSU, 9), (KUSU_BUSH, 5), (GIANT_KUSU, 3), (FROMAGER, 3), (PALMIER, 3)]), (22, &[(KUSU_BUSH, 6), (PALMIER, 2), (KUSU, 1)]), (2, &[(PALMIER, 2), (KUSU, 1)]), SOUS_JUNGLE, (460, &[(H, 8), (WARABI, 6), (ZENMAI, 3)]), (430, &[(H, 14), (KAYA, 5), (WARABI, 1)]), RIEN_P),
    f((76, &[(KUSU, 10), (KUSU_BUSH, 5), (GIANT_KUSU, 2), (FROMAGER, 4), (PALMIER, 1)]), (22, &[(KUSU_BUSH, 6), (KUSU, 1), (ACACIA, 1)]), (2, &[(KUSU, 1), (ACACIA, 1)]), SOUS_JUNGLE, (460, &[(H, 8), (WARABI, 6), (ZENMAI, 3)]), (450, &[(H, 12), (KAYA, 8)]), RIEN_P),
    f((76, &[(KUSU, 9), (KUSU_BUSH, 6), (GIANT_KUSU, 5), (PALMIER, 3)]), (24, &[(KUSU_BUSH, 6), (PALMIER, 2), (KUSU, 1)]), (3, &[(PALMIER, 3), (KUSU, 1)]), SOUS_JUNGLE, (460, &[(H, 8), (WARABI, 6), (ZENMAI, 3)]), (430, &[(H, 14), (KAYA, 5)]), RIEN_P),
    // Cerrado, savane d'Afrique, mousson, savane australe.
    f((30, &[(ACACIA, 3), (KUSU_BUSH, 5), (PALMIER, 1)]), (14, &[(KUSU_BUSH, 5), (ACACIA, 1)]), (2, &[(ACACIA, 1), (PALMIER, 1), (KUSU_BUSH, 2)]), HERBE_SECHE, HERBE_SECHE, (560, &[(H, 16), (KAYA, 8), (KARESHIBA, 3)]), SABLE_SEC),
    f((26, &[(ACACIA, 14), (BAOBAB, 1), (KUSU_BUSH, 3)]), (9, &[(ACACIA, 6), (KUSU_BUSH, 5)]), (1, &[(ACACIA, 14), (BAOBAB, 1)]), HERBE_SECHE, HERBE_SECHE, (620, &[(H, 14), (KAYA, 8), (KARESHIBA, 5), (KARE_SUSUKI, 3)]), SABLE_SEC),
    f((52, &[(KUSU, 5), (KUSU_BUSH, 5), (FROMAGER, 1), (PALMIER, 2)]), (16, &[(KUSU_BUSH, 6), (PALMIER, 1)]), (2, &[(PALMIER, 2), (KUSU, 1)]), (320, &[(H, 8), (WARABI, 5), (KAYA, 2)]), HERBE_SECHE, (470, &[(H, 14), (KAYA, 7), (KARESHIBA, 1)]), SABLE_SEC),
    f((28, &[(EUCALYPTUS, 9), (ACACIA, 3), (PALMIER, 1)]), (10, &[(EUCALYPTUS, 2), (ACACIA, 4)]), (2, &[(EUCALYPTUS, 4), (ACACIA, 1)]), HERBE_SECHE, HERBE_SECHE, (560, &[(H, 12), (KAYA, 6), (KARESHIBA, 6)]), SABLE_SEC),
    // Sahara, Kalahari, outback, desert d'Amerique, Grand Bassin, plateau du Colorado, Atacama, Gobi.
    f((26, &[(PALMIER, 8), (ACACIA, 1)]), (3, &[(ACACIA, 1)]), RIEN_A, (160, &[(H, 3), (KARESHIBA, 3)]), (60, &[(KARESHIBA, 4), (KAREKI, 3)]), (60, &[(KARESHIBA, 5), (KARE_SUSUKI, 2)]), (3, &[(KAREKI, 2), (KARESHIBA, 1)])),
    f((14, &[(ACACIA, 1)]), (5, &[(ACACIA, 1)]), (1, &[(ACACIA, 1)]), HERBE_SECHE, (160, &[(KARESHIBA, 6), (KAREKI, 2), (KARE_SUSUKI, 3)]), (260, &[(KARESHIBA, 8), (KARE_SUSUKI, 5)]), (50, &[(KARESHIBA, 6), (KARE_SUSUKI, 3), (KAREKI, 1)])),
    f((14, &[(EUCALYPTUS, 2), (ACACIA, 1)]), (5, &[(ACACIA, 3), (EUCALYPTUS, 1)]), RIEN_A, HERBE_SECHE, (150, &[(KARESHIBA, 6), (KARE_SUSUKI, 4), (KAREKI, 1)]), (210, &[(KARESHIBA, 8), (KARE_SUSUKI, 6)]), (70, &[(KARESHIBA, 6), (KARE_SUSUKI, 4)])),
    f((14, &[(MESQUITE, 1)]), (7, &[(MESQUITE, 1)]), RIEN_A, (240, &[(ARMOISE, 4), (H, 3), (YUCCA, 1)]), (150, &[(ARMOISE, 6), (YUCCA, 2), (FIGUIER, 3), (AGAVE, 2), (CACTUS, 1)]), (160, &[(HERBE_BISON, 5), (ARMOISE, 3), (YUCCA, 1)]), (40, &[(ARMOISE, 5), (YUCCA, 2), (CACTUS, 2), (FIGUIER, 2), (AGAVE, 1), (PAVOT, 1)])),
    f((20, &[(PIN_TORDU, 3), (MESQUITE, 1)]), (2, &[(MESQUITE, 1)]), RIEN_A, (240, &[(ARMOISE, 5), (HERBE_BISON, 3)]), (380, &[(ARMOISE, 14), (HERBE_BISON, 3)]), (300, &[(HERBE_BISON, 5), (ARMOISE, 4)]), (60, &[(ARMOISE, 5), (KARESHIBA, 1)])),
    f((26, &[(PONDEROSA, 3), (PIN_TORDU, 3), (MESQUITE, 1)]), (5, &[(MESQUITE, 2), (PIN_TORDU, 1)]), RIEN_A, (200, &[(ARMOISE, 4), (HERBE_BISON, 3)]), (190, &[(ARMOISE, 7), (YUCCA, 2), (HERBE_BISON, 2)]), (240, &[(HERBE_BISON, 6), (ARMOISE, 3)]), (34, &[(ARMOISE, 6), (YUCCA, 2), (CASTILLEJA, 1)])),
    f((10, &[(ACACIA, 1)]), RIEN_A, RIEN_A, (90, &[(KARESHIBA, 1)]), (70, &[(KARESHIBA, 4), (CACTUS, 1)]), (90, &[(KARESHIBA, 5), (KARE_SUSUKI, 3)]), (2, &[(KAREKI, 1), (CACTUS, 1)])),
    f((22, &[(TREMBLE, 3), (PIN, 1)]), (1, &[(PIN, 1)]), RIEN_A, (160, &[(H, 5), (KARESHIBA, 3)]), (110, &[(KARESHIBA, 5), (KAREKI, 4)]), (230, &[(KARESHIBA, 8), (KARE_SUSUKI, 4), (H, 3)]), (24, &[(KARESHIBA, 4), (KAREKI, 4)])),
    // Sahel, steppe, Grandes Plaines, Patagonie, bush, Deccan.
    f((22, &[(ACACIA, 14), (BAOBAB, 1)]), (7, &[(ACACIA, 1)]), (1, &[(ACACIA, 1)]), HERBE_SECHE, (320, &[(KARESHIBA, 8), (KARE_SUSUKI, 5), (H, 2)]), (420, &[(KARESHIBA, 9), (KARE_SUSUKI, 6), (H, 4)]), SABLE_SEC),
    f((40, &[(BOULEAU, 4), (TREMBLE, 1), (PIN, 3)]), (2, &[(BOULEAU, 1)]), RIEN_A, PRE_EUROPE, HERBE_SECHE, (600, &[(H, 18), (KAYA, 7), (KARESHIBA, 4), (TANPOPO, 1), (AZAMI, 1)]), SABLE_SEC),
    f((34, &[(CHENE, 3), (HICKORY, 1), (TREMBLE, 1)]), (3, &[(MESQUITE, 2), (CHENE, 1)]), RIEN_A, (300, &[(H, 8), (BARBON, 2)]), (460, &[(HERBE_BISON, 6), (ARMOISE, 3), (H, 3)]), (640, &[(HERBE_BISON, 9), (BARBON, 8), (H, 8), (RUDBECKIE, 1), (ECHINACEE, 1)]), SABLE_SEC),
    f((40, &[(HETRE, 1)]), (1, &[(KUSU_BUSH, 1)]), RIEN_A, (200, &[(H, 5), (WARABI, 2)]), (330, &[(KARESHIBA, 6), (KAREKI, 3), (H, 2)]), (420, &[(KARESHIBA, 8), (KARE_SUSUKI, 6), (H, 6)]), SABLE_SEC),
    f((26, &[(EUCALYPTUS, 5), (ACACIA, 3)]), (9, &[(ACACIA, 3), (EUCALYPTUS, 1)]), (1, &[(EUCALYPTUS, 1)]), HERBE_SECHE, HERBE_SECHE, (430, &[(KARESHIBA, 8), (KARE_SUSUKI, 5), (H, 5)]), SABLE_SEC),
    f((40, &[(KUSU_BUSH, 6), (ACACIA, 4), (PALMIER, 1), (KUSU, 2)]), (12, &[(ACACIA, 3), (KUSU_BUSH, 3)]), (1, &[(ACACIA, 2), (PALMIER, 1)]), HERBE_SECHE, HERBE_SECHE, (460, &[(H, 12), (KARESHIBA, 6), (KAYA, 4)]), SABLE_SEC),
    // Mediterranee, Californie.
    f((42, &[(OLIVIER, 6), (CHENE, 6), (PIN, 5)]), (14, &[(OLIVIER, 5), (CHENE, 1)]), (2, &[(OLIVIER, 3), (PIN, 1)]), (240, &[(H, 6), (KARESHIBA, 3), (WARABI, 1)]), (430, &[(H, 6), (KARESHIBA, 5), (KAYA, 2), (AZAMI, 1)]), (400, &[(H, 14), (KARESHIBA, 6), (NAZUNA, 1), (AZAMI, 1)]), (80, &[(KARESHIBA, 3), (KARE_SUSUKI, 2)])),
    f((40, &[(GRAND_CHENE, 3), (CHENE, 4), (PONDEROSA, 3)]), (10, &[(MESQUITE, 3), (CHENE, 2)]), (2, &[(GRAND_CHENE, 1), (CHENE, 1)]), (240, &[(H, 6), (WARABI, 2), (LUPIN, 1)]), (420, &[(ARMOISE, 9), (YUCCA, 2), (H, 3), (PAVOT, 1)]), (560, &[(H, 14), (PAVOT, 3), (LUPIN, 1), (KARESHIBA, 4)]), SABLE_SEC),
    // Europe : de l'ouest, centrale, montagne, sous les cimes.
    f((56, &[(HETRE, 6), (GRAND_CHENE, 2), (CHENE, 5), (FRENE, 2), (TILLEUL, 1), (BOULEAU, 1), (CHATAIGNIER, 1)]), (12, &[(CHENE, 2), (BOULEAU, 2)]), (1, &[(CHENE, 2), (FRENE, 1), (TILLEUL, 1)]), BOIS_EUROPE, BUISSON_EUROPE, PRE_EUROPE, SABLE_SEC),
    f((58, &[(PIN, 5), (CHENE, 4), (BOULEAU, 4), (HETRE, 2), (EPICEA, 3), (TILLEUL, 2)]), (12, &[(BOULEAU, 2), (PIN, 1)]), (1, &[(CHENE, 1), (TILLEUL, 1), (BOULEAU, 1)]), BOIS_EUROPE, BUISSON_EUROPE, PRE_EUROPE, SABLE_SEC),
    f((62, &[(EPICEA, 8), (GRAND_EPICEA, 2), (SAPIN, 5), (HETRE, 5), (SYCOMORE, 1)]), (12, &[(EPICEA, 2), (HETRE, 1)]), (1, &[(EPICEA, 2), (SYCOMORE, 1)]), BOIS_EUROPE, BUISSON_EUROPE, (330, &[(H, 52), (TANPOPO, 3), (KIKYO, 2), (AZAMI, 1), (NADESHIKO, 1)]), RIEN_P),
    f((50, &[(EPICEA, 6), (MELEZE, 6), (AROLE, 3)]), (10, &[(AROLE, 2), (MELEZE, 1)]), (1, &[(MELEZE, 1), (AROLE, 1)]), (240, &[(MYRTILLIER, 5), (RHODODENDRON, 3), (H, 5), (WARABI, 2)]), (430, &[(RHODODENDRON, 9), (MYRTILLIER, 5), (H, 4)]), (320, &[(H, 40), (KIKYO, 3), (NADESHIKO, 2), (TANPOPO, 2)]), RIEN_P),
    // Japon, Chine, Mandchourie.
    f((62, &[(SUGI, 8), (HINOKI, 6), (KEYAKI, 1), (SAKURA, 1), (SHIRAKABA, 1), (KAEDE, 1)]), (14, &[(HINOKI, 3), (SAKURA, 1)]), (1, &[(SAKURA, 1), (HINOKI, 1), (KEYAKI, 1)]), (220, &[(WARABI, 5), (H, 5), (SASA, 5), (ZENMAI, 1)]), (430, &[(SASA, 6), (H, 6), (KAYA, 3)]), (360, &[(H, 18), (KAYA, 6), (KIKYO, 1), (NADESHIKO, 1), (TANPOPO, 1)]), SABLE_SEC),
    f((58, &[(SHIRAKABA, 7), (TALL_SHIRAKABA, 2), (SUGI, 5), (KAEDE, 3), (KAEDE_ORANGE, 2), (KAEDE_GOLD, 2)]), (12, &[(SHIRAKABA, 1)]), (1, &[(SHIRAKABA, 1), (KAEDE_GOLD, 1)]), (280, &[(SASA, 10), (WARABI, 4), (H, 4)]), (460, &[(SASA, 9), (H, 5)]), (340, &[(H, 18), (KAYA, 3), (SUZURAN, 1), (NAZUNA, 1)]), SABLE_SEC),
    f((62, &[(SLIM_SUGI, 4), (HINOKI, 6), (KEYAKI, 1), (KUSU_BUSH, 2), (KUSU, 2)]), (14, &[(KUSU_BUSH, 3), (HINOKI, 1)]), (1, &[(HINOKI, 1), (SAKURA, 1)]), (240, &[(WARABI, 6), (H, 6), (SASA, 3)]), (430, &[(H, 9), (SASA, 4), (KAYA, 3)]), (360, &[(H, 18), (KAYA, 6), (NADESHIKO, 1)]), SABLE_SEC),
    f((56, &[(PIN, 3), (SHIRAKABA, 4), (KAEDE, 2), (KAEDE_GOLD, 2), (SLIM_SUGI, 4), (TILLEUL, 1)]), (12, &[(SHIRAKABA, 1)]), (1, &[(SHIRAKABA, 1), (PIN, 1)]), (230, &[(WARABI, 5), (H, 6), (MYRTILLIER, 1)]), (420, &[(H, 9), (WARABI, 3), (KAYA, 3)]), (380, &[(H, 18), (KAYA, 5), (SUZURAN, 1)]), SABLE_SEC),
    // Amerique du Nord : est, sud, cote pacifique, Rocheuses.
    f((58, &[(ERABLE, 5), (CHENE, 6), (GRAND_CHENE, 1), (HICKORY, 4), (BOULEAU, 3), (PETIT_DOUGLAS, 2)]), (12, &[(BOULEAU, 1), (CHENE, 1)]), (1, &[(CHENE, 1), (ERABLE, 1)]), (210, &[(WARABI, 6), (H, 5), (TRILLE, 2), (MYRTILLIER, 2)]), (420, &[(H, 8), (MYRTILLIER, 3), (WARABI, 3)]), (360, &[(H, 18), (RUDBECKIE, 2), (ECHINACEE, 1), (BARBON, 3)]), SABLE_SEC),
    f((54, &[(PIN_LONG, 9), (CHENE, 4), (GRAND_CHENE, 2), (HICKORY, 3)]), (12, &[(CHENE, 1), (PIN_LONG, 1)]), (1, &[(GRAND_CHENE, 1), (PIN_LONG, 1)]), (260, &[(H, 9), (WARABI, 3), (BARBON, 3), (RHODODENDRON, 1)]), (430, &[(H, 8), (BARBON, 4), (YUCCA, 1)]), (430, &[(H, 14), (BARBON, 6), (RUDBECKIE, 2)]), SABLE_SEC),
    f((62, &[(DOUGLAS, 8), (VIEUX_DOUGLAS, 3), (PETIT_DOUGLAS, 5), (ERABLE, 1)]), (14, &[(PETIT_DOUGLAS, 1)]), (1, &[(DOUGLAS, 1)]), (460, &[(FOUGERE_EPEE, 9), (WARABI, 5), (ZENMAI, 2), (TRILLE, 1)]), (460, &[(FOUGERE_EPEE, 5), (MYRTILLIER, 3), (H, 5)]), (360, &[(H, 18), (LUPIN, 2)]), RIEN_P),
    f((54, &[(PETIT_DOUGLAS, 6), (PIN_TORDU, 6), (PONDEROSA, 4), (TREMBLE, 4)]), (9, &[(PIN_TORDU, 1), (TREMBLE, 1)]), (1, &[(PONDEROSA, 1)]), (190, &[(H, 7), (MYRTILLIER, 2), (ANCOLIE, 1)]), (400, &[(ARMOISE, 6), (H, 5), (HERBE_BISON, 2)]), (400, &[(H, 14), (HERBE_BISON, 5), (LUPIN, 2), (CASTILLEJA, 1), (ANCOLIE, 1)]), SABLE_SEC),
    // Eucalyptus, Nouvelle-Zelande, Valdivie, pampa, foret atlantique, hauts plateaux d'Afrique.
    f((54, &[(EUCALYPTUS, 14), (ACACIA, 2)]), (12, &[(EUCALYPTUS, 1), (ACACIA, 3)]), (1, &[(EUCALYPTUS, 1)]), (260, &[(H, 8), (WARABI, 5), (KARESHIBA, 3)]), (420, &[(H, 7), (KARESHIBA, 5), (WARABI, 3)]), (430, &[(H, 14), (KARESHIBA, 5), (KAYA, 3)]), SABLE_SEC),
    f((62, &[(HETRE, 8), (KUSU, 3), (KUSU_BUSH, 3), (SLIM_SUGI, 3)]), (14, &[(KUSU_BUSH, 1)]), (1, &[(HETRE, 1)]), (460, &[(WARABI, 9), (ZENMAI, 7), (H, 2)]), (440, &[(KAYA, 5), (WARABI, 5), (H, 4)]), (400, &[(H, 18), (KAYA, 5)]), RIEN_P),
    f((62, &[(HETRE, 10), (SLIM_SUGI, 3), (KUSU_BUSH, 2)]), (14, &[(KUSU_BUSH, 1), (HETRE, 1)]), (1, &[(HETRE, 1)]), (440, &[(WARABI, 9), (ZENMAI, 5), (H, 3)]), (440, &[(WARABI, 5), (H, 5), (KAYA, 2)]), (380, &[(H, 18), (KAYA, 2)]), RIEN_P),
    f((40, &[(KUSU_BUSH, 3), (ACACIA, 2)]), (6, &[(KUSU_BUSH, 1)]), RIEN_A, (300, &[(H, 1)]), HERBE_SECHE, (660, &[(H, 20), (KAYA, 9), (TANPOPO, 1)]), SABLE_SEC),
    f((70, &[(KUSU, 9), (KUSU_BUSH, 5), (GIANT_KUSU, 2), (PALMIER, 2)]), (18, &[(KUSU_BUSH, 4), (PALMIER, 1)]), (1, &[(KUSU, 1), (PALMIER, 1)]), SOUS_JUNGLE, (440, &[(H, 8), (WARABI, 5)]), (420, &[(H, 16), (KAYA, 5)]), RIEN_P),
    f((46, &[(KUSU_BUSH, 5), (ACACIA, 4), (KUSU, 2)]), (12, &[(KUSU_BUSH, 3), (ACACIA, 2)]), (1, &[(ACACIA, 1)]), (320, &[(H, 7), (WARABI, 4)]), (430, &[(H, 9), (KAYA, 4)]), (500, &[(H, 16), (KAYA, 6)]), SABLE_SEC),
    // Les trois taigas.
    f((54, &[(MELEZE, 12), (EPICEA, 3), (PIN, 3), (BOULEAU, 2)]), (8, &[(MELEZE, 1), (BOULEAU, 1)]), (1, &[(MELEZE, 1)]), TAIGA, (420, &[(MYRTILLIER, 5), (H, 6), (KOKEMOMO, 3)]), PRE_FROID, RIEN_P),
    f((58, &[(EPICEA, 9), (PIN, 7), (BOULEAU, 4)]), (9, &[(BOULEAU, 2), (PIN, 1)]), (1, &[(PIN, 1), (BOULEAU, 1)]), TAIGA, (420, &[(MYRTILLIER, 5), (H, 6), (KOKEMOMO, 3)]), PRE_FROID, RIEN_P),
    f((56, &[(PETIT_DOUGLAS, 12), (BOULEAU, 4), (TREMBLE, 2), (PIN_TORDU, 3)]), (9, &[(BOULEAU, 1), (PETIT_DOUGLAS, 1)]), (1, &[(PETIT_DOUGLAS, 1)]), TAIGA, (420, &[(MYRTILLIER, 5), (H, 6), (KOKEMOMO, 3)]), PRE_FROID, RIEN_P),
    // Toundra, Islande, alpages, Tibet, puna, prairies alpines, iles australes, glaces.
    f((20, &[(BOULEAU, 1)]), RIEN_A, RIEN_A, PRE_FROID, (300, &[(H, 7), (MYRTILLIER, 3), (KOKEMOMO, 3)]), (240, &[(H, 14), (KOKEMOMO, 2)]), RIEN_P),
    f((24, &[(BOULEAU, 1)]), RIEN_A, RIEN_A, PRE_FROID, (260, &[(H, 7), (MYRTILLIER, 3)]), (300, &[(H, 20), (KOKEMOMO, 1), (NAZUNA, 1)]), RIEN_P),
    f((24, &[(AROLE, 1), (MELEZE, 1)]), RIEN_A, RIEN_A, PRE_FROID, (400, &[(RHODODENDRON, 7), (MYRTILLIER, 5), (H, 5)]), (320, &[(H, 40), (KIKYO, 3), (NADESHIKO, 2), (TANPOPO, 2)]), RIEN_P),
    f((30, &[(SLIM_SUGI, 1)]), RIEN_A, RIEN_A, PRE_FROID, (260, &[(H, 5), (KARESHIBA, 5)]), (300, &[(H, 9), (KARESHIBA, 6)]), RIEN_P),
    f((24, &[(KUSU_BUSH, 1)]), RIEN_A, RIEN_A, PRE_FROID, (300, &[(KARESHIBA, 6), (H, 4)]), (420, &[(KARESHIBA, 8), (KARE_SUSUKI, 6), (H, 5)]), SABLE_SEC),
    f((30, &[(PETIT_DOUGLAS, 1)]), RIEN_A, RIEN_A, PRE_FROID, (320, &[(H, 6), (MYRTILLIER, 3)]), (400, &[(H, 14), (ANCOLIE, 2), (CASTILLEJA, 2), (LUPIN, 2)]), RIEN_P),
    f((20, &[(KUSU_BUSH, 1)]), RIEN_A, RIEN_A, PRE_FROID, (300, &[(H, 1)]), (420, &[(H, 9), (KAYA, 3)]), RIEN_P),
    VIDE,
];

/// Un tirage au poids. `n` : un nombre au hasard.
pub fn choisir<T: Copy>(v: &[(T, u32)], n: u32) -> Option<T> {
    let total: u32 = v.iter().map(|x| x.1).sum();
    let mut k = n.checked_rem(total)?;
    v.iter().find(|x| {
        let ici = k < x.1;
        k = k.wrapping_sub(x.1);
        ici
    })
    .map(|x| x.0)
}

/// La flore d'un milieu.
#[inline]
pub fn flore(m: Milieu) -> &'static Flore {
    &FLORES[(m as usize).min(MILIEUX - 1)]
}

#[cfg(test)]
mod tests {
    use super::super::milieu::{self as mi, chaud, desert, MATIERES};
    use super::*;

    #[test]
    fn chaque_milieu_a_sa_contree() {
        for (k, c) in CONTREES.iter().enumerate() {
            assert_eq!(c.numero, PREMIER + k as u32, "{}", c.mot);
            assert!(crate::pays::contree(c.numero).is_some_and(|d| d.mot == c.mot));
        }
        // Un mot de commande par milieu, qu'aucun pays ne porte deja.
        let ailleurs: std::collections::HashSet<_> = crate::terre::NATIONS.iter().flat_map(|n| n.contrees).map(|c| c.mot).collect();
        let mots: std::collections::HashSet<_> = CONTREES.iter().map(|c| c.mot).collect();
        assert_eq!(mots.len(), MILIEUX);
        assert_eq!(mots.intersection(&ailleurs).collect::<Vec<_>>(), Vec::<&&str>::new());
        assert_eq!((CONTREES[mi::MATA as usize].mot, CONTREES[mi::GLACES as usize].mot, CONTREES[mi::OUTBACK as usize].mot, CONTREES[mi::ISLANDE as usize].mot), ("foret_tropicale", "grandes_glaces", "outback", "islande"));
    }

    /// V1 : toute combinaison de milieu et de couvert donne des blocs qui existent, et chaque plante tient sur son sol.
    #[test]
    fn chaque_plante_tient_sur_son_sol() {
        for m in MATIERES {
            assert!(crate::props::key(bloc(m)).is_some(), "{m:?}");
        }
        for (k, f) in FLORES.iter().enumerate() {
            for (sols, p) in [(&[GRASS, FUYODO, MOSS, ARETSUCHI][..], f.sousbois), (&[GRASS, ARETSUCHI], f.buissons), (&[GRASS, ARETSUCHI], f.pre), (&[SAND, AKASUNA], f.sec)] {
                for (b, _) in p.1 {
                    for s in sols.iter().filter(|s| *b != CACTUS || **s == SAND || **s == AKASUNA) {
                        assert!(crate::items::support_ok(*b, *s), "{} : {} sur {}", CONTREES[k].mot, crate::items::name(*b), crate::items::name(*s));
                    }
                }
            }
        }
    }

    /// V6 : aucune espece hors de son climat.
    #[test]
    fn aucune_espece_hors_de_son_climat() {
        let especes = |m: Milieu| {
            let f = flore(m);
            [f.foret, f.fourre, f.isoles].iter().flat_map(|b| b.1.iter().map(|a| a.0)).collect::<Vec<_>>()
        };
        for m in 0..MILIEUX as u8 {
            for e in especes(m) {
                match e {
                    PALMIER | BAOBAB | FROMAGER | GIANT_KUSU => assert!(chaud(m) || m == mi::SAHARA, "{} : {}", CONTREES[m as usize].mot, w::essence_name(essence(e))),
                    EPICEA | GRAND_EPICEA | MELEZE | AROLE => assert!(!chaud(m) && !desert(m), "{}", CONTREES[m as usize].mot),
                    EUCALYPTUS => assert!(matches!(m, mi::SAVANE_AUSTRALE | mi::OUTBACK | mi::BUSH | mi::EUCALYPTUS)),
                    SUGI | HINOKI | SAKURA => assert!(matches!(m, mi::JAPON_SUD | mi::JAPON_NORD | mi::CHINE)),
                    _ => {}
                }
            }
        }
    }
}
