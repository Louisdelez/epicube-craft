//! Les essences de bois (les bois de Minecraft Java 26.3), chacune au nom d'un arbre du Japon :
//! - le hinoki, le cypres des charpentes (le chene) : le bois de tous les jours ;
//! - le sugi, le cedre des grandes forets (l'epicea) ;
//! - le shirakaba, le bouleau blanc des hauts plateaux (le bouleau) ;
//! - le kusu, le camphrier geant du sud (l'arbre de la jungle) ;
//! - le matsu, le pin rouge au tronc tordu (l'acacia) ;
//! - le keyaki, le zelkova sombre des bois profonds (le chene noir) ;
//! - le hirugi, le paletuvier des iles du sud (le paletuvier) ;
//! - le sakura, le cerisier (le cerisier) ;
//! - le yanagi, le saule blafard des revenants (le chene pale) ;
//! - le kaede, l'erable aux trois couleurs d'automne (le peuplier de la 26.3) ;
//! - et le bambou (take), qui n'est pas un arbre : ni bois, ni feuillage, ni pousse, mais sa botte, ses planches,
//!   sa mosaique et toute sa menuiserie (le jeu de bambou de Minecraft) ; sa cloture est la palissade de bambou ;
//! - et les deux champignons geants de Yomi (les tiges carmin et biscornues de Minecraft) : le kurenai, rouge
//!   sang, et l'asagi, bleu-vert ; leurs tiges et leurs hyphes (le bois a six faces d'ecorce), ecorcees ou non, et
//!   toute leur menuiserie ; ni feuillage, ni pousse, ni barque ; ils ne brulent pas, ne font pas de charbon de bois.
//!
//! Les blocs d'une essence sont ranges par forme, seize places par forme : numero = `START` + forme x 16 +
//! essence. Les blocs d'avant gardent leur numero : le tronc, les planches et la menuiserie de hinoki, le
//! feuillage et la pousse de sakura, le feuillage de sugi et le feuillage rouge de kaede.
use crate::blocks::{self, B};

/// Le numero d'une essence : 0 a 12 au Japon et a Yomi, 16 et la suite aux autres pays (`NEUVES`), autant qu'on veut.
pub type Essence = u32;

/// Les essences.
pub const HINOKI: Essence = 0;
pub const SUGI: Essence = 1;
pub const SHIRAKABA: Essence = 2;
pub const KUSU: Essence = 3;
pub const MATSU: Essence = 4;
pub const KEYAKI: Essence = 5;
pub const HIRUGI: Essence = 6;
pub const SAKURA: Essence = 7;
pub const YANAGI: Essence = 8;
pub const KAEDE: Essence = 9;
/// Nombre d'essences d'arbres. Les places suivantes sont gardees au bambou et aux deux tiges de Yomi.
pub const COUNT: Essence = 10;
/// Le bambou, l'essence qui suit les arbres ; et le nombre d'essences qui ont leur menuiserie (arbres et bambou).
pub const TAKE: Essence = 10;
pub const ALL: Essence = 11;
/// Les deux tiges de Yomi, apres le bambou.
pub const KURENAI: Essence = 11;
pub const ASAGI: Essence = 12;
/// Toutes les essences qui ont leur menuiserie : arbres, bambou et tiges de Yomi.
pub const EVERY: Essence = 13;

/// La premiere essence des autres pays (les places 13 a 15 restent libres).
pub const PREMIERE: Essence = 16;

/// Une essence d'un autre pays que le Japon. En ajouter une, c'est ajouter une ligne a `NEUVES` (a la fin : sa place
/// est son numero) et son arbre (`usa::arbres`).
pub struct Neuve {
    /// Le pays qui l'apporte, et son mot : « usa », « chene_blanc ».
    pub pays: &'static str,
    pub mot: &'static str,
    pub nom: &'static str,
    /// L'ecorce (sombre, moyenne, claire), le bois (sombre, moyen, clair), le feuillage (sombre, moyen, clair).
    pub ecorce: [u32; 3],
    pub bois: [u32; 3],
    pub feuilles: [u32; 3],
    /// L'allure de l'ecorce : 0 crevassee, 1 lisse a lenticelles, 2 en longues fibres, 3 en plaques.
    pub allure: u8,
    /// Son feuillage prend la couleur du feuillage de sa contree.
    pub teinte: bool,
    /// Son bois ne brule pas (le sequoia geant).
    pub ignifuge: bool,
}

const fn neuf(mot: &'static str, nom: &'static str, ecorce: [u32; 3], bois: [u32; 3], feuilles: [u32; 3], allure: u8) -> Neuve {
    Neuve { pays: "usa", mot, nom, ecorce, bois, feuilles, allure, teinte: false, ignifuge: false }
}

/// Les quatorze essences des USA (lot T5), puis les arbres des vergers (lots V4 et V7) : le pommier, l'avocatier, et
/// le mikan du Japon.
pub static NEUVES: &[Neuve] = &[
    Neuve { teinte: true, ..neuf("chene_blanc", "chêne blanc", [0x6E675C, 0x8F8778, 0xABA392], [0xA98A5C, 0xC4A470, 0xD8BC8A], [0x3F6A28, 0x568A38, 0x72A84C], 0) },
    neuf("erable_a_sucre", "érable à sucre", [0x584C40, 0x75675A, 0x908272], [0xC79F72, 0xDDBB8E, 0xECD2AA], [0xB0401C, 0xD8622A, 0xF08C3C], 0),
    Neuve { teinte: true, ..neuf("hickory", "hickory", [0x5A5650, 0x7A756C, 0x989288], [0x8A5A38, 0xA87148, 0xC08A5C], [0x4C7226, 0x6A9434, 0x8CB048], 2) },
    Neuve { teinte: true, ..neuf("pacanier", "pacanier", [0x57483A, 0x73614F, 0x8E7B66], [0x7C5234, 0x996844, 0xB48058], [0x3C6424, 0x527F30, 0x6C9A42], 3) },
    neuf("bouleau_a_papier", "bouleau à papier", [0x4A4238, 0xD8D2C4, 0xF2EEE4], [0xCBB287, 0xDEC89F, 0xEEDDBB], [0x5A8A34, 0x7CAE48, 0x9CC862], 1),
    neuf("pin_a_longues_aiguilles", "pin à longues aiguilles", [0x6A4632, 0x8C5F44, 0xA87A5A], [0xC08C4C, 0xD8A862, 0xE8C080], [0x3A6C34, 0x548C46, 0x74A85C], 3),
    neuf("cypres_chauve", "cyprès chauve", [0x6C5A4C, 0x8A7666, 0xA49080], [0xB07C4C, 0xC89660, 0xDCB07C], [0x55803C, 0x729C50, 0x90B468], 2),
    neuf("cornouiller", "cornouiller", [0x55493F, 0x6F6053, 0x8A7A6A], [0xC89A84, 0xDCB4A0, 0xECCDBC], [0xE0A8B8, 0xF4DCE0, 0xFFFFFF], 3),
    neuf("tremble", "tremble", [0x5C5A4C, 0xC4C4AC, 0xDEDEC8], [0xD4CCB0, 0xE4DEC6, 0xF2EEDC], [0xD09418, 0xECB828, 0xFCD850], 1),
    neuf("pin_ponderosa", "pin ponderosa", [0x7A3E22, 0xB0622F, 0xD08848], [0xCC9048, 0xE0AC62, 0xF0C684], [0x35602E, 0x4C7C3C, 0x689850], 3),
    neuf("sapin_de_douglas", "sapin de Douglas", [0x463A32, 0x605044, 0x7A685A], [0xB0683C, 0xC88250, 0xDC9C6A], [0x22492C, 0x32603A, 0x467A4A], 0),
    Neuve { ignifuge: true, ..neuf("sequoia_geant", "séquoia géant", [0x7C3C24, 0xA4532F, 0xC07046], [0x93442C, 0xB05A3A, 0xC8744E], [0x3A6636, 0x528246, 0x6E9E5A], 2) },
    neuf("sequoia_cotier", "séquoia côtier", [0x5C362A, 0x7C4A38, 0x98604A], [0x7E3628, 0x9A4634, 0xB45E46], [0x24502C, 0x366A3A, 0x4C844C], 2),
    neuf("mesquite", "mesquite", [0x3E332A, 0x56483B, 0x706050], [0x7A3C22, 0x94502E, 0xAE683E], [0x6C8040, 0x8A9C54, 0xA8B86E], 0),
    neuf("pommier", "pommier", [0x55483E, 0x71624F, 0x8C7C68], [0xA87A58, 0xC4946C, 0xDCB088], [0x3E7230, 0x5A9440, 0x7EB45A], 3),
    neuf("avocatier", "avocatier", [0x5A5040, 0x786C56, 0x94866C], [0x9C7448, 0xB88E5C, 0xD0AA78], [0x2E5C28, 0x44783A, 0x62984E], 0),
    Neuve { pays: "japon", ..neuf("mikan", "mikan", [0x4E463A, 0x6A604E, 0x847A64], [0xC0A05C, 0xD8BA74, 0xEAD290], [0x2C6430, 0x42823E, 0x60A054], 1) },
    // Les douze essences de la Suisse (lot A4).
    ch(neuf("epicea", "épicéa", [0x4A3A2E, 0x66503E, 0x806650], [0xD2B486, 0xE2C89C, 0xF0DCB8], [0x1E3C26, 0x2C5232, 0x3E6A40], 3)),
    ch(neuf("sapin_blanc", "sapin blanc", [0x6C6A66, 0x8A8884, 0xA8A6A0], [0xD8C8A8, 0xE6D8BC, 0xF2E8D2], [0x1C3628, 0x284A34, 0x3A6044], 1)),
    ch(neuf("hetre", "hêtre", [0x6C6C68, 0x8E8E88, 0xAAAAA2], [0xC89C74, 0xD8B08A, 0xE6C4A2], [0x3E7028, 0x5A8E36, 0x7AAA4C], 1)),
    ch(neuf("meleze", "mélèze", [0x5A3626, 0x7C4A32, 0x9C6444], [0xB06A3E, 0xC88252, 0xDC9C6C], [0x5C8A34, 0x7AA644, 0x9CC05C], 3)),
    ch(neuf("arole", "arole", [0x4E4440, 0x6A5E56, 0x86786C], [0xD8A880, 0xE6BE98, 0xF2D4B4], [0x22422E, 0x30583A, 0x44704A], 0)),
    ch(neuf("pin_sylvestre", "pin sylvestre", [0x8A4A26, 0xB46634, 0xD08A50], [0xD4A86C, 0xE2BE86, 0xEED4A6], [0x2E5A3A, 0x40704A, 0x568A5C], 3)),
    ch(neuf("chataignier", "châtaignier", [0x4E4236, 0x6C5A48, 0x88745E], [0xA0784E, 0xB88E60, 0xCCA67A], [0x3A6A24, 0x548A30, 0x72A644], 2)),
    ch(neuf("noyer", "noyer", [0x6E6A62, 0x8E8A80, 0xAAA69C], [0x5A3A26, 0x6E4A32, 0x845E42], [0x3C6A2A, 0x568838, 0x74A44E], 0)),
    Neuve { teinte: true, ..ch(neuf("tilleul", "tilleul", [0x4E4A42, 0x6A645A, 0x867E72], [0xE2D2B0, 0xEEE0C4, 0xF8EEDC], [0x4A7A2C, 0x66983A, 0x88B452], 0)) },
    Neuve { teinte: true, ..ch(neuf("erable_sycomore", "érable sycomore", [0x7A6E62, 0x9C8E80, 0xB8AC9C], [0xE6D6BA, 0xF0E4CE, 0xFAF2E4], [0x386A26, 0x528634, 0x70A248], 3)) },
    Neuve { teinte: true, ..ch(neuf("frene", "frêne", [0x5E5C54, 0x7C7A70, 0x9A988C], [0xD8C8A4, 0xE6D8BA, 0xF2E8D4], [0x427628, 0x5E9236, 0x80AE4C], 0)) },
    ch(neuf("cerisier", "cerisier", [0x5A3634, 0x784A46, 0x96625C], [0xB2704E, 0xC68862, 0xD8A07C], [0x30602A, 0x487C36, 0x66984A], 1)),
    // Les six essences du reste du monde, pour la Terre (lot V6 du plan de la Terre).
    monde(neuf("palmier", "palmier", [0x6A5640, 0x8A7354, 0xA68E6C], [0xA87C4C, 0xC09660, 0xD4AE7A], [0x3C7A2C, 0x58993A, 0x7CB850], 2)),
    Neuve { teinte: true, ..monde(neuf("acacia", "acacia", [0x4E4234, 0x6C5C48, 0x88765E], [0x9A4A28, 0xB66038, 0xCC7A4C], [0x5C7A2C, 0x78963A, 0x98B452], 0)) },
    monde(neuf("baobab", "baobab", [0x7A6C62, 0x9C8C80, 0xB8A89A], [0xC4A884, 0xD6BE9C, 0xE6D2B4], [0x4C7830, 0x68943E, 0x88B256], 1)),
    Neuve { teinte: true, ..monde(neuf("fromager", "fromager", [0x6E6C62, 0x908E80, 0xACAA9A], [0xCDB79A, 0xDECBB0, 0xECDEC8], [0x2E6E24, 0x468C30, 0x64AA44], 1)) },
    monde(neuf("eucalyptus", "eucalyptus", [0x8C7C6C, 0xC4B8A4, 0xE0D6C4], [0xA85C44, 0xC07458, 0xD48E70], [0x4C6E54, 0x668A6A, 0x86A886], 1)),
    monde(neuf("olivier", "olivier", [0x5C554A, 0x7A7262, 0x989080], [0xA08448, 0xBCA060, 0xD4BA7C], [0x5A6E4C, 0x788C64, 0x9CAE86], 0)),
    // Etape 3, alpage : l'abricotier des Grandes vallees (B2).
    ch(neuf("abricotier", "abricotier", [0x4A3428, 0x664836, 0x82604A], [0xC08452, 0xD49C66, 0xE4B480], [0x3C6A2C, 0x548838, 0x70A44C], 1)),
    // Les richesses de la Terre (docs/plan-terre/08) : les grands genres qui manquaient a ses regions.
    monde(neuf("araucaria", "araucaria", [0x5A5048, 0x7A6E62, 0x988A7C], [0xC89A5E, 0xDCB278, 0xECCA94], [0x1E4A2A, 0x2E6438, 0x46804A], 3)),
    monde(neuf("cedre", "cèdre du Liban", [0x4C4038, 0x6A5C50, 0x887868], [0xB87A48, 0xCE935E, 0xE0AC78], [0x2C5A50, 0x407466, 0x5A9080], 3)),
    monde(neuf("genevrier", "genévrier", [0x6A4838, 0x8C6450, 0xAA8068], [0xA8583C, 0xC07252, 0xD48E6C], [0x3A5C44, 0x52785A, 0x729674], 2)),
    Neuve { teinte: true, ..monde(neuf("aulne", "aulne", [0x4A4844, 0x66645C, 0x848278], [0xB86A3E, 0xCE8454, 0xE09E6E], [0x2E5E26, 0x447A34, 0x609648], 1)) },
    monde(neuf("meranti", "méranti", [0x5E4A3C, 0x806654, 0xA0846E], [0x8E3E2C, 0xAA563E, 0xC27056], [0x24602A, 0x387E38, 0x549A4C], 2)),
    monde(neuf("teck", "teck", [0x7A6C5A, 0x9A8A74, 0xB6A68E], [0x8A5E2C, 0xA6783E, 0xBE9254], [0x4E7E2A, 0x6A9C38, 0x8CB850], 2)),
    monde(neuf("lenga", "lenga", [0x5C5650, 0x7C766E, 0x9A948A], [0xC08A6A, 0xD4A284, 0xE4BC9E], [0x4A6A2A, 0x668638, 0x86A24C], 0)),
    monde(neuf("saxaoul", "saxaoul", [0x8A7C66, 0xAA9A80, 0xC6B69C], [0x9A7A50, 0xB49466, 0xCAAE80], [0x6E7C4A, 0x8C9A62, 0xACB880], 0)),
    monde(neuf("tamaris", "tamaris", [0x523830, 0x704E42, 0x8E6858], [0xB88C64, 0xCEA47A, 0xE0BE96], [0x7E8E6A, 0xD890A0, 0xF0B4C0], 0)),
    monde(neuf("fougere_arborescente", "fougère arborescente", [0x2E221A, 0x443428, 0x5C483A], [0x5A3E28, 0x745238, 0x8E6A4C], [0x2C6C26, 0x449034, 0x66B04A], 2)),
    monde(neuf("jacaranda", "jacaranda", [0x5E5448, 0x7E7262, 0x9C907E], [0xA8765A, 0xC09070, 0xD6AC8C], [0x6A4AA8, 0x8A68C8, 0xAE90E2], 0)),
    monde(neuf("kauri", "kauri", [0x7C7468, 0xA0988A, 0xBEB6A8], [0xC8945A, 0xDAAC74, 0xEAC490], [0x2A5630, 0x3E7040, 0x588C54], 3)),
    monde(neuf("acajou", "acajou", [0x544438, 0x725E4E, 0x907A66], [0x7A2E1E, 0x96432E, 0xB05C42], [0x2A6428, 0x408236, 0x5C9E48], 3)),
    monde(neuf("ebenier", "ébénier", [0x2A2624, 0x3E3936, 0x56504C], [0x241E20, 0x342C2E, 0x483E40], [0x2A5228, 0x3E6E34, 0x588A46], 0)),
    monde(neuf("dragonnier", "dragonnier", [0x8A8074, 0xAAA092, 0xC6BCAE], [0xB04A30, 0xC66644, 0xD8845E], [0x3E6E5A, 0x588A72, 0x7AA88E], 1)),
];

/// Une essence d'aucun des pays du jeu : elle ne pousse que sur la Terre.
const fn monde(n: Neuve) -> Neuve {
    Neuve { pays: "monde", ..n }
}

/// Une essence de la Suisse.
const fn ch(n: Neuve) -> Neuve {
    Neuve { pays: "suisse", ..n }
}

pub const CHENE_BLANC: Essence = 16;
pub const ERABLE: Essence = 17;
pub const HICKORY: Essence = 18;
pub const PACANIER: Essence = 19;
pub const BOULEAU_PAPIER: Essence = 20;
pub const PIN_LONG: Essence = 21;
pub const CYPRES: Essence = 22;
pub const CORNOUILLER: Essence = 23;
pub const TREMBLE: Essence = 24;
pub const PONDEROSA: Essence = 25;
pub const DOUGLAS: Essence = 26;
pub const SEQUOIA: Essence = 27;
pub const SEQUOIA_COTIER: Essence = 28;
pub const MESQUITE: Essence = 29;
pub const POMMIER: Essence = 30;
pub const AVOCATIER: Essence = 31;
pub const MIKAN: Essence = 32;
pub const EPICEA: Essence = 33;
pub const SAPIN_BLANC: Essence = 34;
pub const HETRE: Essence = 35;
pub const MELEZE: Essence = 36;
pub const AROLE: Essence = 37;
pub const PIN_SYLVESTRE: Essence = 38;
pub const CHATAIGNIER: Essence = 39;
pub const NOYER: Essence = 40;
pub const TILLEUL: Essence = 41;
pub const SYCOMORE: Essence = 42;
pub const FRENE: Essence = 43;
pub const CERISIER: Essence = 44;
pub const PALMIER: Essence = 45;
pub const ACACIA: Essence = 46;
pub const BAOBAB: Essence = 47;
pub const FROMAGER: Essence = 48;
pub const EUCALYPTUS: Essence = 49;
pub const OLIVIER: Essence = 50;
pub const ABRICOTIER: Essence = 51;
pub const ARAUCARIA: Essence = 52;
pub const CEDRE: Essence = 53;
pub const GENEVRIER: Essence = 54;
pub const AULNE: Essence = 55;
pub const MERANTI: Essence = 56;
pub const TECK: Essence = 57;
pub const LENGA: Essence = 58;
pub const SAXAOUL: Essence = 59;
pub const TAMARIS: Essence = 60;
pub const FOUGERE_ARBORESCENTE: Essence = 61;
pub const JACARANDA: Essence = 62;
pub const KAURI: Essence = 63;
pub const ACAJOU: Essence = 64;
pub const EBENIER: Essence = 65;
pub const DRAGONNIER: Essence = 66;

/// Les blocs des essences des autres pays : `FORMS` places par essence, l'une apres l'autre.
pub const NEUVES_START: B = crate::apport::BOIS;
pub const NEUVES_END: B = NEUVES_START + NEUVES.len() as B * FORMS as B;

/// La fiche d'une essence d'un autre pays.
#[inline]
pub fn neuve(essence: Essence) -> Option<&'static Neuve> {
    NEUVES.get(essence.checked_sub(PREMIERE)? as usize)
}

/// Les essences des autres pays ; toutes les essences d'arbres ; toutes celles qui ont une barque (les arbres et le
/// bambou) ; toutes celles qui ont leur menuiserie.
pub fn neuves() -> std::ops::Range<Essence> {
    PREMIERE..PREMIERE + NEUVES.len() as Essence
}

pub fn arbres() -> impl Iterator<Item = Essence> {
    (0..COUNT).chain(neuves())
}

pub fn flottantes() -> impl Iterator<Item = Essence> {
    (0..ALL).chain(neuves())
}

pub fn toutes() -> impl Iterator<Item = Essence> {
    (0..EVERY).chain(neuves())
}

/// Les formes ; celles qui n'existent pas encore gardent leur place.
/// Le tronc (la buche) : couche ou debout, son axe dans la meta (voir `AXIS_X`).
pub const LOG: u8 = 0;
/// Le tronc ecorce a la hache : le bois nu sur ses cotes, les cernes a ses bouts.
pub const STRIPPED_LOG: u8 = 1;
/// Le bois (quatre troncs en carre en donnent trois) : l'ecorce sur ses six faces. Et le bois ecorce.
pub const WOOD: u8 = 2;
pub const STRIPPED_WOOD: u8 = 3;
pub const PLANKS: u8 = 4;
/// Le feuillage : la meta dit s'il est venu d'un arbre (voir `LEAF_WILD`).
pub const LEAVES: u8 = 5;
/// La pousse (le plant) : la meta porte son etape (bit 3), comme le jeune cerisier d'avant.
pub const SAPLING: u8 = 6;
/// Le demi-plancher et les marches, tailles dans les planches de l'essence.
pub const SLAB: u8 = 7;
pub const STAIRS: u8 = 8;
/// Le kakine (la cloture) : un poteau et deux traverses vers ses voisins ; on ne le saute pas.
pub const FENCE: u8 = 9;
/// Le kido (le portillon) : il s'ouvre a la main ou au ki, dans le sens ou l'on regarde (meta : celle des portes).
pub const GATE: u8 = 10;
/// La porte fusuma (deux blocs de haut) et la trappe age-buta : la meta des portes (`blocks::DOOR_OPEN`...).
pub const DOOR: u8 = 11;
pub const TRAPDOOR: u8 = 12;
/// Le plancher rossignol (la dalle de pression de bois) et le sceau de bois (le bouton, presse 30 ticks).
pub const PLATE: u8 = 13;
pub const BUTTON: u8 = 14;
/// Le kanban (le panneau) : debout sur son pied, tourne sur seize sens (meta), ou plaque a un mur (`WALL_SIGN`,
/// meta : le sens de sa face). L'ema (le panneau suspendu) : pendu sous un bloc par deux chaines (meta : son sens
/// sur seize, et `EMA_MIDDLE` quand ses chaines se rejoignent au milieu), ou a une potence plantee dans un mur
/// (`WALL_EMA`, meta : le sens de sa face). Les formes murales ne sont pas des objets : voir `kanban`.
pub const SIGN: u8 = 15;
pub const WALL_SIGN: u8 = 16;
pub const EMA: u8 = 17;
pub const WALL_EMA: u8 = 18;
/// Le tana (l'etagere) : trois places en facade (meta : voir `tana`).
pub const SHELF: u8 = 19;
/// Meta d'un ema pendu : ses chaines se rejoignent au milieu de son appui (sous une palissade, une chaine...).
pub const EMA_MIDDLE: u8 = 16;
/// Les feuillages de plus : l'orange et le dore du kaede (places 0 et 1), ceux du satsuki (2 et 3).
pub const MORE_LEAVES: u8 = 20;
/// La mosaique de bambou (deux demi-planchers de bambou l'un sur l'autre), son demi-plancher et ses marches : au
/// bambou seul.
pub const MOSAIC: u8 = 21;
pub const MOSAIC_SLAB: u8 = 22;
pub const MOSAIC_STAIRS: u8 = 23;
pub const FORMS: u8 = 32;

/// Premier numero des blocs des essences, et fin (exclue) de leur plage.
pub const START: B = blocks::LOOM + 1;
pub const END: B = START + FORMS as B * 16;

/// Les feuillages orange et dore du kaede (les feuillages orange et jaune du peuplier).
pub const KAEDE_ORANGE: B = START + MORE_LEAVES as B * 16;
pub const KAEDE_GOLD: B = KAEDE_ORANGE + 1;
/// Les feuillages de l'arbre-satsuki, simple et en fleurs (azalea_leaves, flowering_azalea_leaves) : des
/// feuillages sur un tronc de hinoki, qui lachent un satsuki ou un satsuki en fleurs plutot qu'une pousse.
pub const SATSUKI_LEAVES: B = KAEDE_ORANGE + 2;
pub const SATSUKI_HANA_LEAVES: B = KAEDE_ORANGE + 3;

/// Meta d'un tronc : son axe. 0 debout (y), `AXIS_X` couche d'est en ouest, `AXIS_Z` du nord au sud.
pub const AXIS_X: u8 = 1;
pub const AXIS_Z: u8 = 2;

/// Meta d'un feuillage : venu d'un arbre (pousse ou genere), il se desagrege loin de tout tronc. Sans ce bit,
/// c'est un feuillage pose a la main, ou d'avant : il reste (le `persistent` de Minecraft).
pub const LEAF_WILD: u8 = 1;
/// A combien de feuilles d'un tronc un feuillage tient encore (la distance 6 de Minecraft : a 7, il tombe).
pub const LEAF_REACH: u8 = 6;

/// Le nom de chaque essence, tel qu'on l'ecrit dans le nom des blocs.
pub const NAMES: [&str; COUNT as usize] = ["hinoki", "sugi", "shirakaba", "kusu", "matsu", "keyaki", "hirugi", "sakura", "yanagi", "kaede"];

/// Le bloc de cette forme et de cette essence. Les blocs d'avant gardent leur numero.
pub fn id(form: u8, essence: Essence) -> B {
    match (form, essence) {
        (LOG, HINOKI) => blocks::LOG,
        (PLANKS, HINOKI) => blocks::PLANKS,
        (LEAVES, SAKURA) => blocks::LEAVES,
        (LEAVES, SUGI) => blocks::CEDAR_LEAVES,
        (LEAVES, KAEDE) => blocks::MAPLE_LEAVES,
        (SAPLING, SAKURA) => blocks::SAPLING,
        (SLAB, HINOKI) => blocks::PLANK_SLAB,
        (STAIRS, HINOKI) => blocks::PLANK_STAIRS,
        (DOOR, HINOKI) => blocks::DOOR,
        (TRAPDOOR, HINOKI) => blocks::TRAPDOOR,
        (PLATE, HINOKI) => blocks::PLATE,
        (BUTTON, HINOKI) => blocks::WOOD_BUTTON,
        _ if essence >= PREMIERE => NEUVES_START + (essence - PREMIERE) * FORMS as B + form as B,
        _ => START + form as B * 16 + (essence & 15),
    }
}

/// Les formes qui existent deja pour chaque essence.
const MADE: [u8; 20] = [LOG, STRIPPED_LOG, WOOD, STRIPPED_WOOD, PLANKS, LEAVES, SAPLING, SLAB, STAIRS, FENCE, GATE, DOOR, TRAPDOOR, PLATE, BUTTON, SIGN, WALL_SIGN, EMA, WALL_EMA, SHELF];
/// Les formes du bambou : sa botte (le tronc) et sa botte ecorcee, ses planches, sa mosaique et la menuiserie ; ni
/// bois, ni feuillage, ni pousse, et sa cloture est la palissade de bambou d'avant.
const TAKE_MADE: [u8; 18] = [LOG, STRIPPED_LOG, PLANKS, SLAB, STAIRS, GATE, DOOR, TRAPDOOR, PLATE, BUTTON, SIGN, WALL_SIGN, EMA, WALL_EMA, SHELF, MOSAIC, MOSAIC_SLAB, MOSAIC_STAIRS];
/// Les formes des tiges de Yomi : celles des arbres, sans feuillage ni pousse (leurs chapeaux sont les blocs de
/// reishi, leurs pousses les champignons de `yomi`).
const YOMI_MADE: [u8; 18] = [LOG, STRIPPED_LOG, WOOD, STRIPPED_WOOD, PLANKS, SLAB, STAIRS, FENCE, GATE, DOOR, TRAPDOOR, PLATE, BUTTON, SIGN, WALL_SIGN, EMA, WALL_EMA, SHELF];

/// Cette forme existe-t-elle pour cette essence ?
pub fn made(form: u8, essence: Essence) -> bool {
    match essence {
        TAKE => TAKE_MADE.contains(&form),
        KURENAI | ASAGI => YOMI_MADE.contains(&form),
        e if e < COUNT || neuve(e).is_some() => MADE.contains(&form),
        _ => false,
    }
}

/// Le nom d'une essence, tel qu'on l'ecrit dans le nom des blocs.
pub fn essence_name(essence: Essence) -> &'static str {
    match essence {
        KURENAI => "kurenai",
        ASAGI => "asagi",
        e if e >= PREMIERE => neuve(e).map_or("?", |n| n.nom),
        e => NAMES.get(e as usize).copied().unwrap_or("bambou"),
    }
}

/// Une tige de Yomi : l'essence est-elle l'un des deux champignons geants ?
pub fn is_yomi(essence: Essence) -> bool {
    matches!(essence, KURENAI | ASAGI)
}

/// Une tige ou des hyphes de Yomi, ecorcees ou non (les etiquettes `crimson_stems` et `warped_stems`) : elles
/// font des planches et entrent la ou Minecraft demande `#logs`, mais ne brulent pas.
pub fn is_stem(b: B) -> bool {
    of(b).is_some_and(|(form, e)| is_yomi(e) && LOG_FORMS.contains(&form))
}

/// Les quatre formes du tronc (les etiquettes `*_logs` de Minecraft).
pub const LOG_FORMS: [u8; 4] = [LOG, STRIPPED_LOG, WOOD, STRIPPED_WOOD];

/// La forme et l'essence d'un bloc de bois (les feuillages de plus du kaede sont des `LEAVES` de kaede).
pub fn of(b: B) -> Option<(u8, Essence)> {
    match b {
        blocks::LOG => Some((LOG, HINOKI)),
        blocks::PLANKS => Some((PLANKS, HINOKI)),
        blocks::LEAVES => Some((LEAVES, SAKURA)),
        blocks::CEDAR_LEAVES => Some((LEAVES, SUGI)),
        blocks::MAPLE_LEAVES => Some((LEAVES, KAEDE)),
        blocks::SAPLING => Some((SAPLING, SAKURA)),
        blocks::PLANK_SLAB => Some((SLAB, HINOKI)),
        blocks::PLANK_STAIRS => Some((STAIRS, HINOKI)),
        blocks::DOOR => Some((DOOR, HINOKI)),
        blocks::TRAPDOOR => Some((TRAPDOOR, HINOKI)),
        blocks::PLATE => Some((PLATE, HINOKI)),
        blocks::WOOD_BUTTON => Some((BUTTON, HINOKI)),
        KAEDE_ORANGE | KAEDE_GOLD => Some((LEAVES, KAEDE)),
        SATSUKI_LEAVES | SATSUKI_HANA_LEAVES => Some((LEAVES, HINOKI)),
        _ if (START..END).contains(&b) => {
            let k = b - START;
            let (form, essence) = ((k / 16) as u8, k % 16);
            // Les places des blocs d'avant restent vides.
            (made(form, essence) && id(form, essence) == b).then_some((form, essence))
        }
        _ if (NEUVES_START..NEUVES_END).contains(&b) => {
            let k = b - NEUVES_START;
            let (form, essence) = ((k % FORMS as B) as u8, PREMIERE + k / FORMS as B);
            made(form, essence).then_some((form, essence))
        }
        _ => None,
    }
}

/// Tous les blocs des essences qui ont leur numero dans la plage (ceux d'avant n'y sont pas).
pub fn range_ids() -> impl Iterator<Item = B> {
    (START..END).chain(NEUVES_START..NEUVES_END).filter(|b| of(*b).is_some())
}

fn of_form(b: B, form: u8) -> Option<Essence> {
    of(b).filter(|(f, _)| *f == form).map(|(_, e)| e)
}

/// Le tronc, les planches, le feuillage et la pousse d'une essence.
pub fn log(essence: Essence) -> B {
    id(LOG, essence)
}

/// Le tronc ecorce, le bois et le bois ecorce d'une essence.
pub fn stripped_log(essence: Essence) -> B {
    id(STRIPPED_LOG, essence)
}

pub fn wood(essence: Essence) -> B {
    id(WOOD, essence)
}

pub fn stripped_wood(essence: Essence) -> B {
    id(STRIPPED_WOOD, essence)
}

/// Les quatre formes du tronc d'une essence : le tronc, le tronc ecorce, le bois, le bois ecorce.
pub fn log_forms(essence: Essence) -> [B; 4] {
    LOG_FORMS.map(|form| id(form, essence))
}

/// Ce que devient un tronc ou un bois ecorce a la hache ; rien pour les autres blocs.
pub fn stripped(b: B) -> Option<B> {
    match of(b)? {
        (LOG, e) => Some(stripped_log(e)),
        (WOOD, e) => Some(stripped_wood(e)),
        _ => None,
    }
}

pub fn planks(essence: Essence) -> B {
    id(PLANKS, essence)
}

pub fn leaves(essence: Essence) -> B {
    id(LEAVES, essence)
}

pub fn sapling(essence: Essence) -> B {
    id(SAPLING, essence)
}

/// Le demi-plancher, les marches, le kakine (la cloture) et le kido (le portillon) d'une essence.
pub fn slab(essence: Essence) -> B {
    id(SLAB, essence)
}

pub fn stairs(essence: Essence) -> B {
    id(STAIRS, essence)
}

pub fn fence(essence: Essence) -> B {
    id(FENCE, essence)
}

pub fn gate(essence: Essence) -> B {
    id(GATE, essence)
}

/// La porte fusuma, la trappe age-buta, le plancher rossignol et le sceau d'une essence.
pub fn door(essence: Essence) -> B {
    id(DOOR, essence)
}

pub fn trapdoor(essence: Essence) -> B {
    id(TRAPDOOR, essence)
}

pub fn plate(essence: Essence) -> B {
    id(PLATE, essence)
}

pub fn button(essence: Essence) -> B {
    id(BUTTON, essence)
}

/// Le kanban d'une essence, debout et plaque a un mur ; son ema, pendu et a sa potence.
pub fn sign(essence: Essence) -> B {
    id(SIGN, essence)
}

pub fn wall_sign(essence: Essence) -> B {
    id(WALL_SIGN, essence)
}

pub fn ema(essence: Essence) -> B {
    id(EMA, essence)
}

pub fn wall_ema(essence: Essence) -> B {
    id(WALL_EMA, essence)
}

/// Le tana d'une essence.
pub fn shelf(essence: Essence) -> B {
    id(SHELF, essence)
}

/// L'essence d'un tana ; rien pour les autres blocs.
pub fn shelf_essence(b: B) -> Option<Essence> {
    of_form(b, SHELF)
}

/// Un tana de n'importe quelle essence.
pub fn is_shelf(b: B) -> bool {
    form(b) == Some(SHELF)
}

/// Un panneau, sous l'une de ses quatre formes : un bloc qui porte un ecrit.
pub fn is_sign(b: B) -> bool {
    matches!(form(b), Some(SIGN | WALL_SIGN | EMA | WALL_EMA))
}

/// Un ema, pendu ou a sa potence (l'etiquette `all_hanging_signs`).
pub fn is_ema(b: B) -> bool {
    matches!(form(b), Some(EMA | WALL_EMA))
}

/// L'objet d'un panneau : le kanban debout, l'ema pendu. Rien pour les autres blocs.
pub fn sign_item(b: B) -> Option<B> {
    match of(b)? {
        (SIGN | WALL_SIGN, e) => Some(sign(e)),
        (EMA | WALL_EMA, e) => Some(ema(e)),
        _ => None,
    }
}

/// La forme d'un bloc de bois (`LOG`, `PLANKS`, `SLAB`...) ; rien pour les autres blocs.
pub fn form(b: B) -> Option<u8> {
    of(b).map(|(form, _)| form)
}

/// L'essence d'un tronc, sous l'une de ses quatre formes (les etiquettes `*_logs`), de planches, d'un feuillage
/// ou d'une pousse.
pub fn log_of(b: B) -> Option<Essence> {
    of(b).filter(|(form, e)| LOG_FORMS.contains(form) && (*e < COUNT || *e >= PREMIERE)).map(|(_, e)| e)
}

/// Un bloc qui se pose selon la face visee, son axe dans la meta : un tronc, un bois, la botte de bambou.
pub fn is_pillar(b: B) -> bool {
    of(b).is_some_and(|(form, _)| LOG_FORMS.contains(&form))
}

/// La botte de bambou, ecorcee ou non (l'etiquette `bamboo_blocks`).
pub fn is_bamboo_block(b: B) -> bool {
    of(b).is_some_and(|(form, e)| e == TAKE && matches!(form, LOG | STRIPPED_LOG))
}

/// La mosaique de bambou, son demi-plancher et ses marches.
pub fn mosaic(form: u8) -> B {
    id(form, TAKE)
}

pub fn planks_of(b: B) -> Option<Essence> {
    of_form(b, PLANKS)
}

pub fn leaves_of(b: B) -> Option<Essence> {
    of_form(b, LEAVES)
}

pub fn sapling_of(b: B) -> Option<Essence> {
    of_form(b, SAPLING)
}

/// Un tronc de n'importe quelle essence, ecorce ou non, ou un bois (l'etiquette `logs` de Minecraft) : il donne
/// des planches et du charbon de bois, retient les feuillages et se pose selon la face visee.
pub fn is_log(b: B) -> bool {
    log_of(b).is_some()
}

pub fn is_planks(b: B) -> bool {
    planks_of(b).is_some()
}

/// Un feuillage d'arbre (l'etiquette `leaves`). La glycine celeste n'en est pas : voir `blocks::foliage`.
pub fn is_leaves(b: B) -> bool {
    leaves_of(b).is_some()
}

pub fn is_sapling(b: B) -> bool {
    sapling_of(b).is_some()
}

/// Un demi-plancher de n'importe quelle essence (l'etiquette `wooden_slabs`).
pub fn is_slab(b: B) -> bool {
    form(b) == Some(SLAB)
}

pub fn is_stairs(b: B) -> bool {
    form(b) == Some(STAIRS)
}

/// Un kakine de n'importe quelle essence. La palissade de bambou est une cloture elle aussi (`Shape::Fence`, et
/// l'etiquette `wooden_fences` de Minecraft les reunit), mais pas un kakine.
pub fn is_fence(b: B) -> bool {
    form(b) == Some(FENCE)
}

/// Un kido de n'importe quelle essence (l'etiquette `fence_gates`).
pub fn is_gate(b: B) -> bool {
    form(b) == Some(GATE)
}

/// Une porte de bois de n'importe quelle essence (l'etiquette `wooden_doors`), une trappe (`wooden_trapdoors`).
pub fn is_door(b: B) -> bool {
    form(b) == Some(DOOR)
}

pub fn is_trapdoor(b: B) -> bool {
    form(b) == Some(TRAPDOOR)
}

/// Un plancher rossignol de n'importe quelle essence (`wooden_pressure_plates`), un sceau de bois
/// (`wooden_buttons`).
pub fn is_plate(b: B) -> bool {
    form(b) == Some(PLATE)
}

pub fn is_button(b: B) -> bool {
    form(b) == Some(BUTTON)
}

/// Les trois feuillages du kaede, dans l'ordre : rouge, orange, dore.
pub fn kaede_leaves(color: u8) -> B {
    [blocks::MAPLE_LEAVES, KAEDE_ORANGE, KAEDE_GOLD][(color % 3) as usize]
}

/// La face d'un tronc qui montre ses cernes : ses deux bouts, selon son axe.
pub fn log_end(m: u8, face: usize) -> bool {
    match m & 3 {
        AXIS_X => face < 2,
        AXIS_Z => face >= 4,
        _ => face == 2 || face == 3,
    }
}

/// La face d'un tronc couche dont l'ecorce se dessine couchee : la ou ses fibres, peintes debout, doivent suivre
/// son axe. Les cotes d'un bloc portent leur tuile droite (le haut vers le ciel) ; le dessus et le dessous la
/// portent le haut vers le nord. Un tronc d'est en ouest a donc l'ecorce couchee partout ; un tronc du nord au
/// sud, sur ses seuls cotes.
pub fn log_lying(m: u8, face: usize) -> bool {
    match m & 3 {
        AXIS_X => face >= 2,
        AXIS_Z => face < 2,
        _ => false,
    }
}

/// Les tuiles d'une essence, seize a la suite dans l'atlas (voir `blocks::t::WOOD0`) : l'ecorce, les cernes,
/// le bois ecorce et ses cernes, les planches, le feuillage, la pousse, le bas et le haut de la porte, la trappe,
/// l'ecorce et le bois ecorce couches ; les deux dernieres sont les feuillages orange et dore du kaede.
pub const T_BARK: crate::blocks::Tile = 0;
pub const T_RINGS: crate::blocks::Tile = 1;
pub const T_STRIPPED: crate::blocks::Tile = 2;
pub const T_STRIPPED_RINGS: crate::blocks::Tile = 3;
pub const T_PLANKS: crate::blocks::Tile = 4;
pub const T_LEAVES: crate::blocks::Tile = 5;
pub const T_SAPLING: crate::blocks::Tile = 6;
pub const T_DOOR_LOW: crate::blocks::Tile = 7;
pub const T_DOOR_HIGH: crate::blocks::Tile = 8;
pub const T_TRAPDOOR: crate::blocks::Tile = 9;
pub const T_BARK_LYING: crate::blocks::Tile = 10;
pub const T_STRIPPED_LYING: crate::blocks::Tile = 11;
/// La porte telle qu'on la tient en main.
pub const T_DOOR_ICON: crate::blocks::Tile = 12;
/// La mosaique (au bambou seul).
pub const T_MOSAIC: crate::blocks::Tile = 13;
pub const T_ORANGE: crate::blocks::Tile = 14;
/// Les vignettes du panneau et du panneau suspendu d'une essence d'un autre pays, aux places de la mosaique du bambou
/// et du kaede orange.
pub const T_SIGN_ICON: crate::blocks::Tile = T_MOSAIC;
pub const T_GOLD: crate::blocks::Tile = 15;

/// La tuile `k` d'une essence. Celles d'avant gardent leur place dans l'atlas.
pub fn tile_of(essence: Essence, k: crate::blocks::Tile) -> crate::blocks::Tile {
    use blocks::t;
    match (essence, k) {
        (HINOKI, T_BARK) => t::LOG_SIDE,
        (HINOKI, T_RINGS) => t::LOG_TOP,
        (HINOKI, T_PLANKS) => t::PLANKS,
        (HINOKI, T_DOOR_LOW) => t::DOOR,
        (HINOKI, T_DOOR_HIGH) => t::DOOR_TOP,
        (HINOKI, T_TRAPDOOR) => t::TRAPDOOR,
        (HINOKI, T_DOOR_ICON) => t::DOOR_ICONS,
        (SAKURA, T_LEAVES) => t::LEAVES,
        (SAKURA, T_SAPLING) => t::SAPLING,
        (SUGI, T_LEAVES) => t::CEDAR_LEAVES,
        (KAEDE, T_LEAVES) => t::MAPLE_LEAVES,
        // Le bambou a ses tuiles a part : les places qui suivent les dix essences sont prises. Les tiges de Yomi
        // aussi, seize chacune.
        (TAKE, k) => t::TAKE0 + k,
        (KURENAI | ASAGI, k) => t::YOMI_WOOD + (essence - KURENAI) * 16 + k,
        _ if essence >= PREMIERE => crate::apport::T_BOIS + (essence - PREMIERE) * 16 + k,
        _ => t::WOOD0 + essence * 16 + k,
    }
}

/// La tuile d'une face d'un bloc de bois.
pub fn tile(b: B, m: u8, face: usize) -> Option<crate::blocks::Tile> {
    let (form, essence) = of(b)?;
    Some(match form {
        LOG if log_end(m, face) => tile_of(essence, T_RINGS),
        STRIPPED_LOG if log_end(m, face) => tile_of(essence, T_STRIPPED_RINGS),
        // Le bois porte son ecorce (ou son bois nu) jusque sur ses bouts.
        LOG | WOOD if log_lying(m, face) => tile_of(essence, T_BARK_LYING),
        LOG | WOOD => tile_of(essence, T_BARK),
        STRIPPED_LOG | STRIPPED_WOOD if log_lying(m, face) => tile_of(essence, T_STRIPPED_LYING),
        STRIPPED_LOG | STRIPPED_WOOD | SHELF => tile_of(essence, T_STRIPPED),
        DOOR if m & blocks::DOOR_UPPER != 0 => tile_of(essence, T_DOOR_HIGH),
        DOOR => tile_of(essence, T_DOOR_LOW),
        TRAPDOOR => tile_of(essence, T_TRAPDOOR),
        // Le plancher rossignol de hinoki garde ses lattes de toujours.
        PLATE if essence == HINOKI => blocks::t::PLATE,
        // La menuiserie montre les planches de son essence.
        PLANKS | SLAB | STAIRS | FENCE | GATE | PLATE | BUTTON | SIGN | WALL_SIGN | EMA | WALL_EMA => tile_of(essence, T_PLANKS),
        MOSAIC | MOSAIC_SLAB | MOSAIC_STAIRS => tile_of(essence, T_MOSAIC),
        LEAVES => match b {
            KAEDE_ORANGE => tile_of(KAEDE, T_ORANGE),
            KAEDE_GOLD => tile_of(KAEDE, T_GOLD),
            SATSUKI_LEAVES => blocks::t::FLORA1 + 5,
            SATSUKI_HANA_LEAVES => blocks::t::FLORA1 + 6,
            _ => tile_of(essence, T_LEAVES),
        },
        _ => tile_of(essence, T_SAPLING),
    })
}

/// L'axe d'un tronc pose contre la face `n` d'un bloc (la normale de la face visee) : il la prolonge.
pub fn axis_meta(n: [i32; 3]) -> u8 {
    if n[0] != 0 {
        AXIS_X
    } else if n[2] != 0 {
        AXIS_Z
    } else {
        0
    }
}

/// Le nom de chaque forme dans les pays qui n'ont pas la menuiserie du Japon, et son mot stable.
const NOMS_OCCIDENT: [&str; 20] = [
    "Tronc", "Tronc écorcé", "Bois", "Bois écorcé", "Planches", "Feuillage", "Pousse", "Demi-plancher", "Marches", "Clôture", "Portillon", "Porte", "Trappe", "Plaque de pression", "Bouton", "Panneau", "Panneau", "Panneau suspendu", "Panneau suspendu", "Étagère",
];
const MOTS_OCCIDENT: [&str; 20] = [
    "tronc", "tronc_ecorce", "bois", "bois_ecorce", "planches", "feuillage", "pousse", "demi_plancher", "marches", "cloture", "portillon", "porte", "trappe", "plaque", "bouton", "panneau", "panneau_mural", "panneau_suspendu", "panneau_potence", "etagere",
];

/// La fiche d'un bloc de bois d'un autre pays : les nombres des memes formes au Japon.
pub fn fiche(b: B) -> Option<crate::props::Props> {
    use crate::props::*;
    let (form, e) = of(b).filter(|(_, e)| *e >= PREMIERE)?;
    let n = neuve(e)?;
    let (hardness, resistance, tool, flame, piston) = match form {
        LOG | STRIPPED_LOG | WOOD | STRIPPED_WOOD => (2.0, 2.0, T_HACHE, (5, 5), P_NORMAL),
        PLANKS | SLAB | STAIRS | FENCE | GATE => (2.0, 3.0, T_HACHE, (5, 20), P_NORMAL),
        LEAVES => (0.2, 0.2, T_HOUE, (30, 60), P_DETRUIT),
        SAPLING => (0.0, 0.0, T_AUCUN, (0, 0), P_DETRUIT),
        DOOR => (3.0, 3.0, T_HACHE, (0, 0), P_DETRUIT),
        TRAPDOOR => (3.0, 3.0, T_HACHE, (0, 0), P_NORMAL),
        PLATE | BUTTON => (0.5, 0.5, T_HACHE, (0, 0), P_DETRUIT),
        SHELF => (2.0, 3.0, T_HACHE, (30, 20), P_BLOQUE),
        _ => (1.0, 1.0, T_HACHE, (0, 0), P_DETRUIT),
    };
    let flame = if n.ignifuge { (0, 0) } else { flame };
    Some(Props { key: crate::apport::mot(format!("{}:{}_{}", n.pays, MOTS_OCCIDENT[form as usize], n.mot)), hardness, resistance, light: 0, tool, tier: 0, needs_tool: false, flame, replaceable: false, piston })
}

/// Le nom d'un bloc de bois.
pub fn name(b: B) -> Option<String> {
    let (form, essence) = of(b)?;
    let wood = essence_name(essence);
    // « d'asagi », « de kurenai ».
    let de = if wood.starts_with(['a', 'e', 'i', 'o', 'u', 'é']) { "d'" } else { "de " };
    if essence >= PREMIERE {
        return Some(format!("{} {de}{wood}", NOMS_OCCIDENT[form as usize]));
    }
    Some(match form {
        LOG if essence == TAKE => "Botte de bambou".to_string(),
        LOG if is_yomi(essence) => format!("Tige {de}{wood}"),
        STRIPPED_LOG if is_yomi(essence) => format!("Tige écorcée {de}{wood}"),
        WOOD if is_yomi(essence) => format!("Hyphes {de}{wood}"),
        STRIPPED_WOOD if is_yomi(essence) => format!("Hyphes écorcées {de}{wood}"),
        STRIPPED_LOG if essence == TAKE => "Botte de bambou écorcée".to_string(),
        MOSAIC => "Mosaïque de bambou".to_string(),
        MOSAIC_SLAB => "Demi-plancher de mosaïque de bambou".to_string(),
        MOSAIC_STAIRS => "Marches de mosaïque de bambou".to_string(),
        LOG => format!("Tronc {de}{wood}"),
        STRIPPED_LOG => format!("Tronc écorcé {de}{wood}"),
        WOOD => format!("Bois {de}{wood}"),
        STRIPPED_WOOD => format!("Bois écorcé {de}{wood}"),
        PLANKS => format!("Planches {de}{wood}"),
        SLAB => format!("Demi-plancher {de}{wood}"),
        STAIRS => format!("Marches {de}{wood}"),
        FENCE => format!("Kakine {de}{wood}"),
        GATE => format!("Kido {de}{wood}"),
        DOOR => format!("Fusuma {de}{wood}"),
        TRAPDOOR => format!("Age-buta {de}{wood}"),
        PLATE => format!("Plancher rossignol {de}{wood}"),
        BUTTON => format!("Sceau {de}{wood}"),
        SIGN | WALL_SIGN => format!("Kanban {de}{wood}"),
        EMA | WALL_EMA => format!("Ema {de}{wood}"),
        SHELF => format!("Tana {de}{wood}"),
        LEAVES => match b {
            blocks::MAPLE_LEAVES => "Feuillage rouge de kaede".to_string(),
            KAEDE_ORANGE => "Feuillage orange de kaede".to_string(),
            KAEDE_GOLD => "Feuillage doré de kaede".to_string(),
            SATSUKI_LEAVES => "Feuillage de satsuki".to_string(),
            SATSUKI_HANA_LEAVES => "Feuillage de satsuki en fleurs".to_string(),
            _ => format!("Feuillage {de}{wood}"),
        },
        _ => format!("Pousse {de}{wood}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wood_has_its_blocks() {
        let mut seen = std::collections::HashSet::new();
        for e in 0..COUNT {
            for form in MADE {
                let b = id(form, e);
                assert_eq!(of(b), Some((form, e)), "{} forme {form}", NAMES[e as usize]);
                assert!(seen.insert(b), "numero en double : {b}");
                assert!(name(b).is_some_and(|n| n.contains(NAMES[e as usize])));
            }
        }
        // Les blocs d'avant gardent leur numero ; leur place dans la plage reste vide.
        assert_eq!((log(HINOKI), planks(HINOKI), leaves(SAKURA), sapling(SAKURA)), (blocks::LOG, blocks::PLANKS, blocks::LEAVES, blocks::SAPLING));
        assert_eq!((leaves(SUGI), leaves(KAEDE)), (blocks::CEDAR_LEAVES, blocks::MAPLE_LEAVES));
        assert_eq!(of(START + LOG as B * 16 + HINOKI as B), None);
        assert_eq!(of(START + LEAVES as B * 16 + SAKURA as B), None);
        // Le kaede a trois feuillages, tous de son essence.
        assert_eq!((0..3).map(kaede_leaves).map(leaves_of).collect::<Vec<_>>(), vec![Some(KAEDE); 3]);
        assert_eq!(name(KAEDE_GOLD).as_deref(), Some("Feuillage doré de kaede"));
        assert_eq!(name(log(SUGI)).as_deref(), Some("Tronc de sugi"));
        // 10 essences x 20 formes, moins les 12 blocs d'avant, plus les 4 feuillages de plus (kaede, satsuki), plus
        // les 18 formes du bambou.
        // Et les 18 formes de chacune des deux tiges de Yomi.
        // Les essences des autres pays ont les vingt formes d'un arbre.
        assert_eq!(range_ids().count(), 10 * 20 - 12 + 4 + 18 + 2 * 18 + NEUVES.len() * 20);
        assert_eq!((name(log(KURENAI)).as_deref(), name(wood(ASAGI)).as_deref(), name(stripped_wood(KURENAI)).as_deref()), (Some("Tige de kurenai"), Some("Hyphes d'asagi"), Some("Hyphes écorcées de kurenai")));
        assert!(is_stem(stripped_log(ASAGI)) && !is_log(log(ASAGI)) && of(leaves(KURENAI)).is_none() && of(sapling(ASAGI)).is_none());
        assert_eq!((leaves_of(SATSUKI_LEAVES), name(SATSUKI_HANA_LEAVES).as_deref()), (Some(HINOKI), Some("Feuillage de satsuki en fleurs")));
        // Le bambou : sa botte se pose selon la face mais n'est pas un tronc (ni planches par quatre, ni charbon,
        // ni feuillage retenu) ; ni bois, ni feuillage, ni pousse, ni kakine.
        let botte = log(TAKE);
        assert_eq!((name(botte).as_deref(), name(stripped_log(TAKE)).as_deref(), name(planks(TAKE)).as_deref()), (Some("Botte de bambou"), Some("Botte de bambou écorcée"), Some("Planches de bambou")));
        assert!(is_pillar(botte) && !is_log(botte) && is_bamboo_block(stripped_log(TAKE)) && is_planks(planks(TAKE)) && is_slab(slab(TAKE)) && is_shelf(shelf(TAKE)));
        assert_eq!((stripped(botte), of(wood(TAKE)), of(leaves(TAKE)), of(sapling(TAKE)), of(fence(TAKE))), (Some(stripped_log(TAKE)), None, None, None, None));
        assert_eq!((name(mosaic(MOSAIC)).as_deref(), name(sign(TAKE)).as_deref(), tile(mosaic(MOSAIC_SLAB), 0, 2)), (Some("Mosaïque de bambou"), Some("Kanban de bambou"), Some(blocks::t::TAKE0 + T_MOSAIC)));
        assert_eq!((blocks::shape(mosaic(MOSAIC_SLAB)), blocks::shape(mosaic(MOSAIC_STAIRS)), blocks::shape(mosaic(MOSAIC))), (blocks::Shape::Slab, blocks::Shape::Stairs, blocks::Shape::Cube));
        assert!(!made(MOSAIC, SUGI) && made(MOSAIC, TAKE) && made(LOG, KURENAI) && !made(LEAVES, ASAGI) && !made(LOG, EVERY));
        // Le tana : une forme de plus, en bois ecorce.
        assert_eq!((shelf(HINOKI), shelf(KAEDE)), (START + 19 * 16, START + 19 * 16 + 9));
        assert!(is_shelf(shelf(MATSU)) && !is_shelf(sign(MATSU)) && name(shelf(SAKURA)).as_deref() == Some("Tana de sakura"));
        assert_eq!(tile(shelf(SUGI), 0, 2), Some(tile_of(SUGI, T_STRIPPED)));
        // Les panneaux : quatre formes par essence, deux objets ; celles d'un mur rendent le kanban ou l'ema.
        assert_eq!((sign(HINOKI), wall_sign(SUGI), ema(KAEDE), wall_ema(YANAGI)), (START + 15 * 16, START + 16 * 16 + 1, START + 17 * 16 + 9, START + 18 * 16 + 8));
        assert!(is_sign(sign(MATSU)) && is_sign(wall_sign(MATSU)) && is_sign(ema(MATSU)) && is_sign(wall_ema(MATSU)) && !is_sign(planks(MATSU)));
        assert!(is_ema(ema(KUSU)) && is_ema(wall_ema(KUSU)) && !is_ema(sign(KUSU)) && !is_ema(wall_sign(KUSU)));
        assert_eq!((sign_item(wall_sign(KUSU)), sign_item(sign(KUSU)), sign_item(wall_ema(KUSU)), sign_item(planks(KUSU))), (Some(sign(KUSU)), Some(sign(KUSU)), Some(ema(KUSU)), None));
        assert_eq!((name(wall_sign(SAKURA)).as_deref(), name(ema(SAKURA)).as_deref()), (Some("Kanban de sakura"), Some("Ema de sakura")));
        assert_eq!(tile(wall_ema(SUGI), 0, 0), Some(tile_of(SUGI, T_PLANKS)));
        // Portes, trappes, planchers rossignols et sceaux : ceux de hinoki gardent leur numero d'avant.
        assert_eq!((door(HINOKI), trapdoor(HINOKI), plate(HINOKI), button(HINOKI)), (blocks::DOOR, blocks::TRAPDOOR, blocks::PLATE, blocks::WOOD_BUTTON));
        assert_eq!((of(blocks::DOOR), of(blocks::WOOD_BUTTON)), (Some((DOOR, HINOKI)), Some((BUTTON, HINOKI))));
        assert_eq!((door(SUGI), trapdoor(KAEDE), plate(SAKURA), button(YANAGI)), (START + 11 * 16 + 1, START + 12 * 16 + 9, START + 13 * 16 + 7, START + 14 * 16 + 8));
        assert!(is_door(door(MATSU)) && is_trapdoor(blocks::TRAPDOOR) && is_plate(plate(KUSU)) && is_button(blocks::WOOD_BUTTON));
        assert!(!is_door(blocks::IRON_DOOR) && !is_plate(blocks::STONE_PLATE) && !is_button(blocks::BUTTON));
        {
            use blocks::{shape, Shape, DOOR_UPPER};
            assert_eq!((shape(door(SUGI)), shape(trapdoor(SUGI)), shape(plate(SUGI)), shape(button(SUGI))), (Shape::Door, Shape::Trapdoor, Shape::Thin, Shape::Thin));
            // La porte a ses deux moities ; plancher et sceau montrent les planches de leur essence.
            assert_eq!((tile(door(SUGI), 0, 0), tile(door(SUGI), DOOR_UPPER, 0)), (Some(tile_of(SUGI, T_DOOR_LOW)), Some(tile_of(SUGI, T_DOOR_HIGH))));
            assert_eq!((tile(blocks::DOOR, DOOR_UPPER, 0), tile(blocks::TRAPDOOR, 0, 0), tile(blocks::PLATE, 0, 0)), (Some(blocks::t::DOOR_TOP), Some(blocks::t::TRAPDOOR), Some(blocks::t::PLATE)));
            assert_eq!((tile(plate(SUGI), 0, 0), tile(button(SUGI), 0, 0)), (Some(tile_of(SUGI, T_PLANKS)), Some(tile_of(SUGI, T_PLANKS))));
            assert!(blocks::opens_by_hand(door(KAEDE)) && blocks::opens_by_hand(trapdoor(KAEDE)) && blocks::is_signal(plate(KAEDE)) && blocks::is_signal(button(KAEDE)));
            assert!(blocks::is_button(button(KAEDE)) && blocks::is_button(blocks::BUTTON) && blocks::is_wood_plate(blocks::PLATE) && blocks::is_plate(blocks::HEAVY_PLATE));
        }
        assert_eq!((name(door(SUGI)).as_deref(), name(blocks::WOOD_BUTTON).as_deref()), (Some("Fusuma de sugi"), Some("Sceau de hinoki")));
        // La menuiserie : le demi-plancher et les marches de hinoki gardent leur numero d'avant.
        assert_eq!((slab(HINOKI), stairs(HINOKI)), (blocks::PLANK_SLAB, blocks::PLANK_STAIRS));
        assert_eq!((of(blocks::PLANK_SLAB), of(blocks::PLANK_STAIRS)), (Some((SLAB, HINOKI)), Some((STAIRS, HINOKI))));
        assert_eq!((slab(SUGI), fence(HINOKI), gate(KAEDE)), (START + 7 * 16 + 1, START + 9 * 16, START + 10 * 16 + 9));
        assert!((0..COUNT).all(|e| is_slab(slab(e)) && is_stairs(stairs(e)) && is_fence(fence(e)) && is_gate(gate(e))));
        assert!(!is_fence(blocks::PALISADE) && !is_slab(blocks::STONE_SLAB) && !is_gate(fence(SUGI)));
        assert_eq!((name(fence(KEYAKI)).as_deref(), name(gate(MATSU)).as_deref()), (Some("Kakine de keyaki"), Some("Kido de matsu")));
        assert_eq!((name(blocks::PLANK_SLAB).as_deref(), name(stairs(YANAGI)).as_deref()), (Some("Demi-plancher de hinoki"), Some("Marches de yanagi")));
        // Elle montre les planches de son essence sur toutes ses faces.
        assert!([slab(SUGI), stairs(SUGI), fence(SUGI), gate(SUGI)].iter().all(|b| (0..6).all(|f| tile(*b, 0, f) == Some(tile_of(SUGI, T_PLANKS)))));
        assert_eq!(tile(blocks::PLANK_STAIRS, 5, 2), Some(blocks::t::PLANKS));
        assert!(!is_leaves(blocks::WISTERIA) && is_leaves(KAEDE_ORANGE) && is_log(blocks::LOG) && !is_log(blocks::PLANKS));
        // Les quatre formes du tronc sont des troncs de leur essence ; la hache ecorce les deux qui ont leur ecorce.
        assert_eq!(log_forms(HINOKI)[0], blocks::LOG);
        assert!(log_forms(KUSU).iter().all(|b| log_of(*b) == Some(KUSU) && is_log(*b)));
        assert_eq!((stripped(log(KUSU)), stripped(wood(KUSU))), (Some(stripped_log(KUSU)), Some(stripped_wood(KUSU))));
        assert_eq!((stripped(stripped_log(KUSU)), stripped(planks(KUSU)), stripped(blocks::STONE)), (None, None, None));
        assert_eq!(name(stripped_wood(SAKURA)).as_deref(), Some("Bois écorcé de sakura"));
    }

    /// Un muret contre une cloture, une cloture contre une cloison : leurs formes se lisent sans tourner en rond (la
    /// pile du serveur debordait).
    #[test]
    fn toutes_les_clotures_se_cotoient() {
        use crate::blocks::{boxes_in, shape, Shape};
        let l: Vec<B> = crate::commands::all_items().into_iter().filter_map(crate::items::place_block).filter(|b| matches!(shape(*b), Shape::Fence | Shape::Wall | Shape::Pane)).collect();
        assert!(l.iter().any(|b| shape(*b) == Shape::Wall) && l.iter().any(|b| shape(*b) == Shape::Fence) && l.iter().any(|b| shape(*b) == Shape::Pane));
        for a in &l {
            for b in &l {
                // Un damier des deux : chacun ne voit que l'autre.
                for collide in [false, true] {
                    assert!(!boxes_in(*a, 0, collide, |x, z| (if (x + z) % 2 == 0 { *a } else { *b }, 0)).is_empty());
                }
            }
        }
    }

    /// D6c : les marches tournent en coin selon leurs voisines (StairBlock.getStairsShape), les kakine se relient
    /// entre eux, aux kido en travers et aux faces pleines (FenceBlock.connectsTo), le kido ferme arrete les corps
    /// comme une cloture et s'efface ouvert (FenceGateBlock).
    #[test]
    fn stairs_turn_fences_link_and_gates_open() {
        use blocks::*;
        let (st, fe, ga) = (stairs(SUGI), fence(SUGI), gate(SUGI));
        assert_eq!((shape(slab(SUGI)), shape(st), shape(fe), shape(ga)), (Shape::Slab, Shape::Stairs, Shape::Fence, Shape::Gate));
        assert_eq!((shape(sapling(SUGI)), shape(planks(SUGI)), shape(PLANK_SLAB), shape(PLANK_STAIRS)), (Shape::Cross, Shape::Cube, Shape::Slab, Shape::Stairs));
        assert_eq!((material(st), material(fe), material(ga), material(PLANK_SLAB)), (planks(SUGI), planks(SUGI), planks(SUGI), PLANKS));
        // Un petit monde autour du bloc : les voisins donnes, de l'air ailleurs.
        let around = |cells: &[((i32, i32), B, u8)]| {
            let cells = cells.to_vec();
            move |dx: i32, dz: i32| cells.iter().find(|(p, _, _)| *p == (dx, dz)).map_or((AIR, 0), |(_, b, m)| (*b, *m))
        };
        // Des marches dont le cote haut regarde le nord (-z, sens 3) ; la gauche est a l'ouest, la droite a l'est.
        let (east, west, south, north) = (0u8, 1u8, 2u8, 3u8);
        let form = |m: u8, cells: &[((i32, i32), B, u8)]| stair_form(m, &around(cells));
        assert_eq!(form(north, &[]), STAIR_STRAIGHT);
        // Derriere elle (du cote haut), une marche qui tourne : elle ne garde qu'un quart, du cote ou l'autre monte.
        assert_eq!(form(north, &[((0, -1), st, west)]), STAIR_OUTER_LEFT);
        assert_eq!(form(north, &[((0, -1), STONE_STAIRS, east)]), STAIR_OUTER_RIGHT, "les marches de toutes les matieres se repondent");
        // Devant elle (du cote bas), une marche qui tourne : elle gagne un quart de ce cote.
        assert_eq!(form(north, &[((0, 1), st, west)]), STAIR_INNER_LEFT);
        assert_eq!(form(north, &[((0, 1), st, east)]), STAIR_INNER_RIGHT);
        // Une voisine de meme sens ou de l'autre moitie ne fait pas de coin ; une marche pareille a cote, du cote
        // ou il faudrait tourner, garde la volee droite.
        assert_eq!(form(north, &[((0, -1), st, north)]), STAIR_STRAIGHT);
        assert_eq!(form(north, &[((0, -1), st, south)]), STAIR_STRAIGHT);
        assert_eq!(form(north, &[((0, -1), st, west | 4)]), STAIR_STRAIGHT);
        assert_eq!(form(north, &[((0, -1), st, west), ((1, 0), st, north)]), STAIR_STRAIGHT);
        assert_eq!(form(north, &[((0, 1), st, west), ((-1, 0), st, north)]), STAIR_STRAIGHT);
        assert_eq!(form(north | 4, &[((0, -1), st, west | 4)]), STAIR_OUTER_LEFT, "renversees, elles tournent de meme");
        // Les boites : le demi-bloc, puis la moitie ou les quarts du haut.
        let base = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];
        assert_eq!(stair_boxes(north, STAIR_STRAIGHT), vec![base, [0.0, 0.5, 0.0, 1.0, 1.0, 0.5]]);
        assert_eq!(stair_boxes(north, STAIR_OUTER_LEFT), vec![base, [0.0, 0.5, 0.0, 0.5, 1.0, 0.5]]);
        assert_eq!(stair_boxes(north, STAIR_OUTER_RIGHT), vec![base, [0.5, 0.5, 0.0, 1.0, 1.0, 0.5]]);
        assert_eq!(stair_boxes(north, STAIR_INNER_LEFT), vec![base, [0.0, 0.5, 0.0, 1.0, 1.0, 0.5], [0.0, 0.5, 0.5, 0.5, 1.0, 1.0]]);
        assert_eq!(stair_boxes(north, STAIR_INNER_RIGHT), vec![base, [0.0, 0.5, 0.0, 1.0, 1.0, 0.5], [0.5, 0.5, 0.5, 1.0, 1.0, 1.0]]);
        assert_eq!(stair_boxes(east, STAIR_STRAIGHT), vec![base, [0.5, 0.5, 0.0, 1.0, 1.0, 1.0]]);
        assert_eq!(stair_boxes(east | 4, STAIR_OUTER_LEFT), vec![[0.0, 0.5, 0.0, 1.0, 1.0, 1.0], [0.5, 0.0, 0.0, 1.0, 0.5, 0.5]], "a gauche de l'est : le nord");
        assert_eq!(boxes_in(st, north, true, around(&[((0, 1), st, east)])), stair_boxes(north, STAIR_INNER_RIGHT));
        assert_eq!(boxes(st, north, false, |_, _| AIR), stair_boxes(north, STAIR_STRAIGHT));

        // Le kakine se relie a ses pareils de toute essence, a la palissade, aux blocs pleins (meme de verre) ; pas
        // aux feuillages, aux kabocha, au saboten, ni a un demi-bloc.
        let links = |cells: &[((i32, i32), B, u8)]| arm_links(fe, &around(cells));
        assert_eq!(links(&[((1, 0), fence(KAEDE), 0), ((-1, 0), PALISADE, 0), ((0, 1), STONE, 0), ((0, -1), leaves(SUGI), 0)]), [true, true, true, false]);
        assert_eq!(links(&[((1, 0), GLASS, 0), ((-1, 0), KABOCHA, 0), ((0, 1), CACTUS, 0), ((0, -1), slab(SUGI), 0)]), [true, false, false, false]);
        assert_eq!(links(&[((1, 0), slab(SUGI), 2), ((-1, 0), WATER, 0), ((0, 1), TORCH, 0), ((0, -1), SHOJI, 0)]), [true, false, false, false]);
        assert!(arm_links(PALISADE, &around(&[((1, 0), fe, 0)]))[0], "la palissade de bambou se relie au kakine");
        // Un kido en travers relie les clotures de ses deux bouts ; dans l'autre sens, non.
        let gate_m = |dir: u8| dir << DOOR_FACING;
        assert_eq!(links(&[((1, 0), ga, gate_m(south)), ((-1, 0), ga, gate_m(north) | DOOR_OPEN), ((0, 1), ga, gate_m(south)), ((0, -1), ga, gate_m(east))]), [true, true, false, true]);
        // Le dos d'une marche est plein, pas son cote bas ni son profil ; un coin rentrant ferme le profil.
        assert_eq!(links(&[((1, 0), st, west), ((-1, 0), st, west), ((0, 1), st, east), ((0, -1), st, south)]), [true, false, false, true]);
        assert!(!links(&[((1, 0), st, south)])[0]);
        assert!(links(&[((1, 0), st, south), ((1, -1), st, west)])[0], "le coin rentrant montre une face pleine");
        assert!(links(&[((1, 0), st, west | 4)])[0] && links(&[((1, 0), TRAPDOOR, DOOR_OPEN | east << DOOR_FACING)])[0]);
        // Ce qui arrete les corps : un poteau et des bras de quatre seiziemes, hauts d'un bloc et demi.
        assert_eq!(boxes(fe, 0, true, |_, _| AIR), vec![[0.375, 0.0, 0.375, 0.625, 1.5, 0.625]]);
        assert_eq!(boxes(fe, 0, true, |dx, _| if dx == 1 { fe } else { AIR }), vec![[0.375, 0.0, 0.375, 0.625, 1.5, 0.625], [0.625, 0.0, 0.375, 1.0, 1.5, 0.625]]);
        assert_eq!(boxes(PALISADE, 0, true, |_, _| AIR), vec![[0.375, 0.0, 0.375, 0.625, 1.5, 0.625]]);
        // Son dessin : le poteau et, vers chaque voisin, deux traverses ; la palissade garde ses cannes pleines.
        assert_eq!(boxes(fe, 0, false, |_, _| AIR), vec![[0.375, 0.0, 0.375, 0.625, 1.0, 0.625]]);
        let drawn = boxes(fe, 0, false, |dx, dz| if (dx, dz) == (1, 0) || (dx, dz) == (0, -1) { fe } else { AIR });
        assert_eq!(drawn.len(), 5);
        assert_eq!((drawn[1], drawn[2]), ([0.625, 0.375, 0.4375, 1.0, 0.5625, 0.5625], [0.625, 0.75, 0.4375, 1.0, 0.9375, 0.5625]));
        assert_eq!((drawn[3], drawn[4]), ([0.4375, 0.375, 0.0, 0.5625, 0.5625, 0.375], [0.4375, 0.75, 0.0, 0.5625, 0.9375, 0.375]));
        assert_eq!(boxes(PALISADE, 0, false, |dx, _| if dx == 1 { fe } else { AIR }), vec![[0.375, 0.0, 0.375, 0.625, 1.0, 0.625], [0.625, 0.0, 0.375, 1.0, 1.0, 0.625]]);

        // Le kido : ferme, une barre en travers de son sens, haute d'un bloc et demi ; ouvert, rien.
        assert!(solid(ga, gate_m(south)) && !solid(ga, gate_m(south) | DOOR_OPEN) && opens_by_hand(ga) && is_signal(ga));
        assert_eq!(boxes(ga, gate_m(south), true, |_, _| AIR), vec![[0.0, 0.0, 0.375, 1.0, 1.5, 0.625]]);
        assert_eq!(boxes(ga, gate_m(north) | DOOR_POWERED, true, |_, _| AIR), vec![[0.0, 0.0, 0.375, 1.0, 1.5, 0.625]]);
        assert_eq!(boxes(ga, gate_m(east), true, |_, _| AIR), vec![[0.375, 0.0, 0.0, 0.625, 1.5, 1.0]]);
        assert!(boxes(ga, gate_m(east) | DOOR_OPEN, true, |_, _| AIR).is_empty());
        assert!(!sturdy_up(ga, gate_m(east)) && !full_block(ga, 0) && !sturdy_up(fe, 0) && opacity(ga) == 0 && opacity(fe) == 0 && opacity(st) == 15);
        // Son dessin : deux montants et, ferme, cinq pieces en travers ; ouvert, six pieces rabattues vers son sens.
        let closed = boxes(ga, gate_m(south), false, |_, _| AIR);
        assert_eq!((closed.len(), closed[0], closed[1]), (7, [0.0, 0.3125, 0.4375, 0.125, 1.0, 0.5625], [0.875, 0.3125, 0.4375, 1.0, 1.0, 0.5625]));
        assert!(closed.iter().all(|x| x[2] >= 0.4375 && x[5] <= 0.5625));
        let open = |dir: u8| boxes(ga, gate_m(dir) | DOOR_OPEN, false, |_, _| AIR);
        assert_eq!(open(south).len(), 8);
        let reach = |v: Vec<Box6>| v.iter().fold([1.0f32, 1.0, 0.0, 0.0], |a, x| [a[0].min(x[0]), a[1].min(x[2]), a[2].max(x[3]), a[3].max(x[5])]);
        assert_eq!(reach(open(south)), [0.0, 0.4375, 1.0, 0.9375], "ouvert vers le sud");
        assert_eq!(reach(open(north)), [0.0, 0.0625, 1.0, 0.5625], "ouvert vers le nord");
        assert_eq!(reach(open(east)), [0.4375, 0.0, 0.9375, 1.0], "ouvert vers l'est");
    }

    #[test]
    fn a_lying_log_shows_its_rings_at_both_ends() {
        // Debout : les cernes dessus et dessous. Couche selon x : a l'est et a l'ouest ; selon z : au sud et au nord.
        assert_eq!((0..6).filter(|f| log_end(0, *f)).collect::<Vec<_>>(), vec![2, 3]);
        assert_eq!((0..6).filter(|f| log_end(AXIS_X, *f)).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!((0..6).filter(|f| log_end(AXIS_Z, *f)).collect::<Vec<_>>(), vec![4, 5]);
        // L'ecorce se dessine couchee la ou ses fibres, peintes debout, doivent suivre l'axe.
        assert!((0..6).all(|f| !log_lying(0, f)));
        assert_eq!((0..6).filter(|f| log_lying(AXIS_X, *f)).collect::<Vec<_>>(), vec![2, 3, 4, 5]);
        assert_eq!((0..6).filter(|f| log_lying(AXIS_Z, *f)).collect::<Vec<_>>(), vec![0, 1]);
        // Le tronc de hinoki garde ses tuiles d'avant ; les autres prennent les leurs, seize par essence.
        assert_eq!((tile(blocks::LOG, 0, 2), tile(blocks::LOG, 0, 0)), (Some(blocks::t::LOG_TOP), Some(blocks::t::LOG_SIDE)));
        assert_eq!(tile(blocks::LOG, AXIS_X, 2), Some(blocks::t::WOOD0 + T_BARK_LYING));
        assert_eq!(tile(log(SUGI), AXIS_Z, 4), Some(blocks::t::WOOD0 + 16 + T_RINGS));
        assert_eq!((tile(KAEDE_GOLD, 0, 0), tile(blocks::STONE, 0, 0)), (Some(blocks::t::WOOD0 + 9 * 16 + T_GOLD), None));
        assert_eq!((axis_meta([1, 0, 0]), axis_meta([0, -1, 0]), axis_meta([0, 0, -1])), (AXIS_X, 0, AXIS_Z));
        // Le tronc ecorce montre ses cernes clairs a ses bouts ; le bois, son ecorce partout ; le bois ecorce, son
        // bois nu partout. Couches, leurs fibres suivent leur axe.
        let at = |k: crate::blocks::Tile| Some(blocks::t::WOOD0 + 16 + k);
        let faces = |b: B, m: u8| [tile(b, m, 2), tile(b, m, 0), tile(b, m, 4)];
        assert_eq!(faces(stripped_log(SUGI), 0), [at(T_STRIPPED_RINGS), at(T_STRIPPED), at(T_STRIPPED)]);
        assert_eq!(faces(stripped_log(SUGI), AXIS_X), [at(T_STRIPPED_LYING), at(T_STRIPPED_RINGS), at(T_STRIPPED_LYING)]);
        assert_eq!(faces(wood(SUGI), 0), [at(T_BARK), at(T_BARK), at(T_BARK)]);
        assert_eq!(faces(wood(SUGI), AXIS_Z), [at(T_BARK), at(T_BARK_LYING), at(T_BARK)]);
        assert_eq!(faces(stripped_wood(SUGI), AXIS_X), [at(T_STRIPPED_LYING), at(T_STRIPPED), at(T_STRIPPED_LYING)]);
    }
}
