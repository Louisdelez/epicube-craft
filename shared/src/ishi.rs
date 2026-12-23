//! Les familles de pierre (la maconnerie de Minecraft 26.3 : les blocs de pierre et leurs demi-blocs, marches et
//! murets, WallBlock) : chaque famille a jusqu'a quatre formes, le bloc, le demi-bloc, les marches et le muret, a la
//! suite les unes des autres (quatre numeros par famille, ceux d'une forme absente restent libres). Les premieres
//! familles reprennent des blocs d'avant (la pierre de muraille, les tuiles kawara) et ne leur ajoutent que leur
//! muret.
//!
//! Noms japonais : le granite est le mikage-ishi (la pierre de Mikage), la diorite le senryoku-gan, l'andesite
//! l'anzan-gan, le tuf l'oya-ishi (la pierre d'Oya), la calcite le hokai-seki, le gres le sagan ; les briques de
//! pierre sont les pierres d'ishigaki (les murs des chateaux) ; l'ardoise tient la place de l'ardoise des profondeurs.
use crate::blocks::{t, B, BRICK, COBBLE, COBBLE_SLAB, COBBLE_STAIRS, KAWARA_SLAB, KAWARA_STAIRS};

/// Les formes d'une famille.
pub const BLOCK: u8 = 0;
pub const SLAB: u8 = 1;
pub const STAIRS: u8 = 2;
pub const WALL: u8 = 3;
pub const FORMS: u8 = 4;

/// Les formes presentes (bits `1 << forme`).
const B1: u8 = 1;
const B3: u8 = 1 | 2 | 4;
const B4: u8 = 15;
const BS: u8 = 1 | 2;

/// Une famille de pierre.
pub struct Fam {
    /// Nom stable du bloc (les autres formes en derivent : `demi_`, `marches_`, `muret_`).
    pub key: &'static str,
    /// Nom du bloc a l'ecran.
    pub name: &'static str,
    /// Les blocs d'avant qui tiennent deja une forme (0 : la forme est nouvelle).
    pub legacy: [B; 4],
    /// Les formes presentes.
    pub forms: u8,
    /// Durete et resistance du bloc ; celles du demi-bloc quand elles different (le gres, la pierre lisse).
    pub hard: f32,
    pub resist: f32,
    pub slab_hard: Option<(f32, f32)>,
    /// Ses tuiles : dessus, cotes, dessous.
    pub tiles: [crate::blocks::Tile; 3],
    /// Une famille de bois (bardeaux, clin) : elle se taille a la hache et brule.
    pub bois: bool,
}

/// Une famille d'un autre pays que le Japon : ses trois tuiles se dessinent a la demande.
const fn usa(k: crate::blocks::Tile, key: &'static str, name: &'static str, forms: u8, hard: f32, resist: f32) -> Fam {
    let t = crate::apport::T_PIERRES + k * 4;
    Fam { key, name, legacy: [0; 4], forms, hard, resist, slab_hard: None, tiles: [t, t + 1, t + 2], bois: false }
}

const fn usa_bois(k: crate::blocks::Tile, key: &'static str, name: &'static str, forms: u8) -> Fam {
    Fam { bois: true, ..usa(k, key, name, forms, 2.0, 3.0) }
}

const fn fam(key: &'static str, name: &'static str, forms: u8, hard: f32, resist: f32, top: crate::blocks::Tile, side: crate::blocks::Tile, bottom: crate::blocks::Tile) -> Fam {
    Fam { key, name, legacy: [0; 4], forms, hard, resist, slab_hard: None, bois: false, tiles: [t::ISHI0 + top, t::ISHI0 + side, t::ISHI0 + bottom] }
}

const fn one(key: &'static str, name: &'static str, forms: u8, hard: f32, resist: f32, k: crate::blocks::Tile) -> Fam {
    fam(key, name, forms, hard, resist, k, k, k)
}

const fn sandy(key: &'static str, name: &'static str, forms: u8, hard: f32, top: crate::blocks::Tile, side: crate::blocks::Tile, bottom: crate::blocks::Tile) -> Fam {
    Fam { key, name, legacy: [0; 4], forms, hard, resist: hard, slab_hard: Some((2.0, 6.0)), bois: false, tiles: [t::ISHI0 + top, t::ISHI0 + side, t::ISHI0 + bottom] }
}

/// Les familles, dans l'ordre des numeros. Valeurs de Minecraft (Blocks.java).
pub const FAMS: &[Fam] = &[
    // 0, 1 : la pierre de muraille et les tuiles kawara, deja la, gagnent leur muret.
    Fam { key: "pierre_de_muraille", name: "Pierre de muraille", legacy: [COBBLE, COBBLE_SLAB, COBBLE_STAIRS, 0], forms: B4, hard: 2.0, resist: 6.0, slab_hard: None, tiles: [0; 3], bois: false },
    Fam { key: "tuile_kawara", name: "Tuiles kawara", legacy: [BRICK, KAWARA_SLAB, KAWARA_STAIRS, 0], forms: B4, hard: 2.0, resist: 6.0, slab_hard: None, tiles: [0; 3], bois: false },
    // 2 a 7 : la muraille moussue, les pierres d'ishigaki et leurs variantes, la pierre lisse.
    one("muraille_moussue", "Pierre de muraille moussue", B4, 2.0, 6.0, 0),
    one("ishigaki", "Pierres d'ishigaki", B4, 1.5, 6.0, 1),
    one("ishigaki_moussu", "Pierres d'ishigaki moussues", B4, 1.5, 6.0, 2),
    one("ishigaki_fendu", "Pierres d'ishigaki fendues", B1, 1.5, 6.0, 3),
    one("ishigaki_sculpte", "Pierre d'ishigaki sculptée", B1, 1.5, 6.0, 4),
    fam("pierre_lisse", "Pierre lisse", BS, 2.0, 6.0, 5, 6, 5),
    // 8 a 13 : granite, diorite, andesite, et leurs polis.
    one("mikage_ishi", "Mikage-ishi", B4, 1.5, 6.0, 7),
    one("mikage_ishi_poli", "Mikage-ishi poli", B3, 1.5, 6.0, 8),
    one("senryoku_gan", "Senryoku-gan", B4, 1.5, 6.0, 9),
    one("senryoku_gan_poli", "Senryoku-gan poli", B3, 1.5, 6.0, 10),
    one("anzan_gan", "Anzan-gan", B4, 1.5, 6.0, 11),
    one("anzan_gan_poli", "Anzan-gan poli", B3, 1.5, 6.0, 12),
    // 14 a 18 : le tuf.
    one("oya_ishi", "Ōya-ishi", B4, 1.5, 6.0, 13),
    one("oya_ishi_poli", "Ōya-ishi poli", B4, 1.5, 6.0, 14),
    one("briques_oya_ishi", "Briques d'ōya-ishi", B4, 1.5, 6.0, 15),
    fam("oya_ishi_sculpte", "Ōya-ishi sculpté", B1, 1.5, 6.0, 16, 17, 16),
    fam("briques_oya_ishi_sculptees", "Briques d'ōya-ishi sculptées", B1, 1.5, 6.0, 18, 19, 18),
    // 19 : la calcite.
    one("hokai_seki", "Hōkai-seki", B1, 0.75, 0.75, 20),
    // 20 a 27 : le gres et le gres rouge (le demi-bloc est plus dur, comme dans Minecraft).
    sandy("sagan", "Sagan", B4, 0.8, 21, 22, 23),
    sandy("sagan_sculpte", "Sagan sculpté", B1, 0.8, 21, 24, 21),
    sandy("sagan_taille", "Sagan taillé", BS, 0.8, 21, 25, 21),
    Fam { key: "sagan_lisse", name: "Sagan lisse", legacy: [0; 4], forms: B3, hard: 2.0, resist: 6.0, slab_hard: None, bois: false, tiles: [t::ISHI0 + 21; 3] },
    sandy("akasagan", "Akasagan", B4, 0.8, 26, 27, 28),
    sandy("akasagan_sculpte", "Akasagan sculpté", B1, 0.8, 26, 29, 26),
    sandy("akasagan_taille", "Akasagan taillé", BS, 0.8, 26, 30, 26),
    Fam { key: "akasagan_lisse", name: "Akasagan lisse", legacy: [0; 4], forms: B3, hard: 2.0, resist: 6.0, slab_hard: None, bois: false, tiles: [t::ISHI0 + 26; 3] },
    // 28 a 30 : les briques de doro et d'urushi.
    one("briques_doro", "Briques de doro", B4, 1.5, 3.0, 32),
    one("briques_urushi", "Briques d'urushi", B4, 1.5, 6.0, 33),
    one("briques_urushi_sculptees", "Briques d'urushi sculptées", B1, 1.5, 6.0, 34),
    // 31 a 37 : l'ardoise taillee.
    one("ardoise_de_muraille", "Ardoise de muraille", B4, 3.5, 6.0, 35),
    one("ardoise_polie", "Ardoise polie", B4, 3.5, 6.0, 36),
    one("briques_ardoise", "Briques d'ardoise", B4, 3.5, 6.0, 37),
    one("briques_ardoise_fendues", "Briques d'ardoise fendues", B1, 3.5, 6.0, 38),
    one("carreaux_ardoise", "Carreaux d'ardoise", B4, 3.5, 6.0, 39),
    one("carreaux_ardoise_fendus", "Carreaux d'ardoise fendus", B1, 3.5, 6.0, 40),
    one("ardoise_sculptee", "Ardoise sculptée", B1, 3.5, 6.0, 41),
    // 38 a 45 (numerotes apres le sable rouge) : l'io-ishi (le soufre) et le shinsha (le cinabre) des grottes d'io.
    one("io_ishi", "Iō-ishi", B4, 1.5, 6.0, 42),
    one("io_ishi_poli", "Iō-ishi poli", B4, 1.5, 6.0, 43),
    one("briques_io_ishi", "Briques d'iō-ishi", B4, 1.5, 6.0, 44),
    one("io_ishi_sculpte", "Iō-ishi sculpté", B1, 1.5, 6.0, 45),
    one("shinsha", "Shinsha", B4, 1.5, 6.0, 46),
    one("shinsha_poli", "Shinsha poli", B4, 1.5, 6.0, 47),
    one("briques_shinsha", "Briques de shinsha", B4, 1.5, 6.0, 48),
    one("shinsha_sculpte", "Shinsha sculpté", B1, 1.5, 6.0, 49),
    // 46 a 49 (numerotes apres le bonsho) : les kuro-renga, les briques noires des forteresses de Yomi (les briques
    // du Nether), fendues, sculptees, et les beni-renga, leurs soeurs rouges (les briques rouges du Nether).
    one("kuro_renga", "Kuro-renga", B4, 2.0, 6.0, 50),
    one("kuro_renga_fendues", "Kuro-renga fendues", B1, 2.0, 6.0, 51),
    one("kuro_renga_sculptees", "Kuro-renga sculptées", B1, 2.0, 6.0, 52),
    one("beni_renga", "Beni-renga", B4, 2.0, 6.0, 53),
    // 50 a 55 (numerotes apres la palissade de kuro-renga) : le sumi-ishi (la pierre noire), poli, en briques
    // (fendues), sculpte, et le sumi-ishi dore des bastions.
    fam("sumi_ishi", "Sumi-ishi", B4, 1.5, 6.0, 54, 55, 54),
    one("sumi_ishi_poli", "Sumi-ishi poli", B4, 2.0, 6.0, 56),
    one("briques_sumi_ishi", "Briques de sumi-ishi", B4, 1.5, 6.0, 57),
    one("briques_sumi_ishi_fendues", "Briques de sumi-ishi fendues", B1, 1.5, 6.0, 58),
    one("sumi_ishi_sculpte", "Sumi-ishi sculpté", B1, 1.5, 6.0, 59),
    one("sumi_ishi_dore", "Sumi-ishi doré", B1, 1.5, 6.0, 60),
    // 56 a 58 (numerotes apres le shinbitsu) : les briques celestes (de pierre de l'End), le jade lilas (le purpur)
    // et son pilier, qui se couche comme un tronc.
    one("briques_celestes", "Briques célestes", B4, 3.0, 9.0, 99),
    one("jade_lilas", "Jade lilas", B3, 1.5, 6.0, 100),
    fam("pilier_jade_lilas", "Pilier de jade lilas", B1, 1.5, 6.0, 101, 102, 101),
    // 59 a 61 (numerotes apres les coraux sango) : la pierre de Ryugu, celle du palais englouti (la prismarine), ses
    // briques et sa pierre sombre.
    one("pierre_de_ryugu", "Pierre de Ryūgū", B4, 1.5, 6.0, 112),
    one("briques_de_ryugu", "Briques de Ryūgū", B3, 1.5, 6.0, 113),
    one("pierre_de_ryugu_sombre", "Pierre de Ryūgū sombre", B3, 1.5, 6.0, 114),
    // 62 a 68 (numerotes apres les blocs de Yomi) : le sekiei (le quartz du Nether), sculpte, en pilier (qui se
    // couche comme un tronc), en briques, lisse ; le basalte poli (couche lui aussi) et le basalte lisse.
    fam("sekiei", "Sekiei", B3, 0.8, 0.8, 439, 440, 441),
    fam("sekiei_sculpte", "Sekiei sculpté", B1, 0.8, 0.8, 442, 443, 442),
    fam("pilier_sekiei", "Pilier de sekiei", B1, 0.8, 0.8, 444, 445, 444),
    one("briques_sekiei", "Briques de sekiei", B1, 0.8, 0.8, 446),
    one("sekiei_lisse", "Sekiei lisse", B3, 2.0, 6.0, 441),
    fam("basalte_poli", "Basalte poli", B1, 1.25, 4.2, 447, 448, 447),
    one("basalte_lisse", "Basalte lisse", B1, 1.25, 4.2, 449),
    // 69 et la suite : les pierres, les murs et les toits des USA (lots T8 et O2).
    usa(0, "granite_gris", "Granite gris", B4, 1.5, 6.0),
    usa(1, "granite_gris_taille", "Granite gris taillé", B4, 1.5, 6.0),
    usa(2, "gres_rouge", "Grès rouge", B4, 0.8, 0.8),
    usa(3, "gres_rouge_taille", "Grès rouge taillé", B4, 0.8, 0.8),
    usa(4, "gres_creme", "Grès crème", B4, 0.8, 0.8),
    usa(5, "calcaire", "Calcaire", B4, 1.0, 4.0),
    usa(6, "calcaire_taille", "Calcaire taillé", B4, 1.0, 4.0),
    usa(7, "ardoise_bleue", "Ardoise bleue", B4, 1.5, 6.0),
    usa(8, "brique_rouge", "Brique rouge", B4, 2.0, 6.0),
    usa(9, "adobe", "Adobe", B4, 1.0, 1.5),
    usa(10, "stuc", "Stuc", B4, 1.0, 3.0),
    usa(11, "platre", "Plâtre", B3, 0.8, 0.8),
    usa(12, "toit_ardoise", "Toit d'ardoise", B3, 1.5, 6.0),
    usa(13, "tole_ondulee", "Tôle ondulée", B3, 2.0, 6.0),
    usa(14, "tuile_ronde", "Tuile ronde", B3, 1.5, 5.0),
    usa_bois(15, "bardeaux", "Bardeaux de bois", B3),
    usa_bois(16, "clin_blanc", "Clin blanc", B3),
    usa_bois(17, "clin_orange", "Clin orange", B3),
    usa_bois(18, "clin_magenta", "Clin magenta", B3),
    usa_bois(19, "clin_bleu_clair", "Clin bleu clair", B3),
    usa_bois(20, "clin_jaune", "Clin jaune", B3),
    usa_bois(21, "clin_vert_clair", "Clin vert clair", B3),
    usa_bois(22, "clin_rose", "Clin rose", B3),
    usa_bois(23, "clin_gris", "Clin gris", B3),
    usa_bois(24, "clin_gris_clair", "Clin gris clair", B3),
    usa_bois(25, "clin_cyan", "Clin cyan", B3),
    usa_bois(26, "clin_violet", "Clin violet", B3),
    usa_bois(27, "clin_bleu", "Clin bleu", B3),
    usa_bois(28, "clin_brun", "Clin brun", B3),
    usa_bois(29, "clin_vert", "Clin vert", B3),
    usa_bois(30, "clin_rouge", "Clin rouge", B3),
    usa_bois(31, "clin_noir", "Clin noir", B3),
    // La ville (O4).
    usa(32, "beton", "Béton", B3, 2.0, 8.0),
    usa(33, "brique_brune", "Brique brune", B3, 2.0, 6.0),
    usa(34, "granite_noir", "Granite noir poli", B3, 2.0, 8.0),
    usa(35, "carreaux_de_metro", "Carreaux de métro", B3, 1.5, 6.0),
    usa(36, "terre_cuite_vernissee", "Terre cuite vernissée", B3, 1.8, 6.0),
    // La pierre a batir, les murs et les toits de la Suisse (lots A5 et M2).
    usa(37, "calcaire_jaune", "Calcaire jaune", B4, 1.2, 5.0),
    usa(38, "calcaire_jaune_taille", "Calcaire jaune taillé", B4, 1.2, 5.0),
    usa(39, "molasse", "Molasse", B4, 0.8, 1.5),
    usa(40, "molasse_taillee", "Molasse taillée", B4, 0.8, 1.5),
    usa(41, "gneiss", "Gneiss", B4, 1.5, 6.0),
    usa(42, "dalles_de_gneiss", "Dalles de gneiss", B3, 1.5, 6.0),
    usa(43, "serpentine", "Serpentine", B4, 1.5, 6.0),
    usa(44, "marbre_blanc", "Marbre blanc", B4, 1.5, 6.0),
    usa(45, "marbre_blanc_poli", "Marbre blanc poli", B3, 1.5, 6.0),
    usa(46, "ardoise_noire", "Ardoise noire", B4, 1.5, 6.0),
    usa(47, "toit_ardoise_noire", "Toit d'ardoise noire", B3, 1.5, 6.0),
    usa(48, "tuile_plate", "Tuile plate", B3, 1.5, 5.0),
    usa(49, "toit_de_cuivre_vert", "Toit de cuivre vert", B3, 2.0, 6.0),
    usa(50, "pierre_seche", "Pierre sèche", B4, 1.5, 6.0),
    usa(51, "crepi_blanc", "Crépi blanc", B3, 1.0, 3.0),
    usa(52, "sgraffito", "Sgraffito", B3, 1.0, 3.0),
    usa_bois(53, "madrier_noirci", "Madrier noirci", B3),
    usa_bois(54, "colombage", "Colombage", B3),
    usa_bois(55, "tavillons", "Tavillons", B3),
    // Les profondeurs de la Terre (`planete::profondeur`) : tres dures, plus on descend.
    usa(56, "gabbro", "Gabbro", B4, 2.0, 8.0),
    usa(57, "peridotite", "Péridotite", B4, 5.0, 12.0),
    usa(58, "ringwoodite", "Ringwoodite", B4, 8.0, 20.0),
    usa(59, "bridgmanite", "Bridgmanite", B4, 12.0, 40.0),
    usa(60, "fer_du_noyau", "Fer du noyau", B4, 20.0, 80.0),
    usa(61, "centre_de_la_terre", "Centre de la Terre", 1, 50.0, 1200.0),
];

/// Les familles par leur nom, pour les recettes et le monde.
pub const MURAILLE: usize = 0;
pub const KAWARA: usize = 1;
pub const MURAILLE_MOUSSUE: usize = 2;
pub const ISHIGAKI: usize = 3;
pub const ISHIGAKI_MOUSSU: usize = 4;
pub const ISHIGAKI_FENDU: usize = 5;
pub const ISHIGAKI_SCULPTE: usize = 6;
pub const LISSE: usize = 7;
pub const MIKAGE: usize = 8;
pub const MIKAGE_POLI: usize = 9;
pub const SENRYOKU: usize = 10;
pub const SENRYOKU_POLI: usize = 11;
pub const ANZAN: usize = 12;
pub const ANZAN_POLI: usize = 13;
pub const OYA: usize = 14;
pub const OYA_POLI: usize = 15;
pub const OYA_BRIQUES: usize = 16;
pub const OYA_SCULPTE: usize = 17;
pub const OYA_BRIQUES_SCULPTEES: usize = 18;
pub const HOKAI: usize = 19;
pub const SAGAN: usize = 20;
pub const SAGAN_SCULPTE: usize = 21;
pub const SAGAN_TAILLE: usize = 22;
pub const SAGAN_LISSE: usize = 23;
pub const AKASAGAN: usize = 24;
pub const AKASAGAN_SCULPTE: usize = 25;
pub const AKASAGAN_TAILLE: usize = 26;
pub const AKASAGAN_LISSE: usize = 27;
pub const DORO_BRIQUES: usize = 28;
pub const URUSHI_BRIQUES: usize = 29;
pub const URUSHI_SCULPTEES: usize = 30;
pub const ARDOISE_MURAILLE: usize = 31;
pub const ARDOISE_POLIE: usize = 32;
pub const ARDOISE_BRIQUES: usize = 33;
pub const ARDOISE_BRIQUES_FENDUES: usize = 34;
pub const ARDOISE_CARREAUX: usize = 35;
pub const ARDOISE_CARREAUX_FENDUS: usize = 36;
pub const ARDOISE_SCULPTEE: usize = 37;
pub const IO: usize = 38;
pub const IO_POLI: usize = 39;
pub const IO_BRIQUES: usize = 40;
pub const IO_SCULPTE: usize = 41;
pub const SHINSHA: usize = 42;
pub const SHINSHA_POLI: usize = 43;
pub const SHINSHA_BRIQUES: usize = 44;
pub const SHINSHA_SCULPTE: usize = 45;
pub const KURO: usize = 46;
pub const KURO_FENDU: usize = 47;
pub const KURO_SCULPTE: usize = 48;
pub const BENI: usize = 49;
pub const SUMI: usize = 50;
pub const SUMI_POLI: usize = 51;
pub const SUMI_BRIQUES: usize = 52;
pub const SUMI_FENDU: usize = 53;
pub const SUMI_SCULPTE: usize = 54;
pub const SUMI_DORE: usize = 55;
pub const CELESTE: usize = 56;
pub const JADE: usize = 57;
pub const JADE_PILIER: usize = 58;
pub const RYUGU: usize = 59;
pub const RYUGU_BRIQUES: usize = 60;
pub const RYUGU_SOMBRE: usize = 61;
pub const SEKIEI: usize = 62;
pub const SEKIEI_SCULPTE: usize = 63;
pub const SEKIEI_PILIER: usize = 64;
pub const SEKIEI_BRIQUES: usize = 65;
pub const SEKIEI_LISSE: usize = 66;
pub const BASALTE_POLI: usize = 67;
pub const BASALTE_LISSE: usize = 68;
/// Les familles des USA ; le clin peint a seize couleurs a la suite, dans l'ordre de `dyes`.
pub const GRANITE_GRIS: usize = 69;
pub const GRANITE_GRIS_TAILLE: usize = 70;
pub const GRES_ROUGE: usize = 71;
pub const GRES_ROUGE_TAILLE: usize = 72;
pub const GRES_CREME: usize = 73;
pub const CALCAIRE: usize = 74;
pub const CALCAIRE_TAILLE: usize = 75;
pub const ARDOISE_BLEUE: usize = 76;
pub const BRIQUE_ROUGE: usize = 77;
pub const ADOBE: usize = 78;
pub const STUC: usize = 79;
pub const PLATRE: usize = 80;
pub const TOIT_ARDOISE: usize = 81;
pub const TOLE_ONDULEE: usize = 82;
pub const TUILE_RONDE: usize = 83;
pub const BARDEAUX: usize = 84;
pub const CLIN: usize = 85;
pub const BETON: usize = CLIN + 16;
pub const BRIQUE_BRUNE: usize = CLIN + 17;
pub const GRANITE_NOIR: usize = CLIN + 18;
pub const CARREAUX_METRO: usize = CLIN + 19;
pub const TERRE_CUITE: usize = CLIN + 20;
/// Les familles de la Suisse.
pub const CALCAIRE_JAUNE: usize = CLIN + 21;
pub const CALCAIRE_JAUNE_TAILLE: usize = CLIN + 22;
pub const MOLASSE: usize = CLIN + 23;
pub const MOLASSE_TAILLEE: usize = CLIN + 24;
pub const GNEISS: usize = CLIN + 25;
pub const DALLES_GNEISS: usize = CLIN + 26;
pub const SERPENTINE: usize = CLIN + 27;
pub const MARBRE_BLANC: usize = CLIN + 28;
pub const MARBRE_POLI: usize = CLIN + 29;
pub const ARDOISE_NOIRE: usize = CLIN + 30;
pub const TOIT_ARDOISE_NOIRE: usize = CLIN + 31;
pub const TUILE_PLATE: usize = CLIN + 32;
pub const CUIVRE_VERT: usize = CLIN + 33;
pub const PIERRE_SECHE: usize = CLIN + 34;
pub const CREPI_BLANC: usize = CLIN + 35;
pub const SGRAFFITO: usize = CLIN + 36;
pub const MADRIER_NOIRCI: usize = CLIN + 37;
pub const COLOMBAGE: usize = CLIN + 38;
pub const TAVILLONS: usize = CLIN + 39;
/// Celles des profondeurs de la Terre.
pub const GABBRO: usize = CLIN + 40;
pub const PERIDOTITE: usize = CLIN + 41;
pub const RINGWOODITE: usize = CLIN + 42;
pub const BRIDGMANITE: usize = CLIN + 43;
pub const FER_DU_NOYAU: usize = CLIN + 44;
pub const CENTRE_DE_LA_TERRE: usize = CLIN + 45;

/// Les familles de la premiere plage de numeros ; les suivantes viennent apres le sable rouge.
pub const FIRST: usize = 38;
/// Le premier numero des familles, et le bout ; puis la seconde plage.
pub const START: B = crate::blocks::SARU + 1;
pub const END: B = START + FIRST as B * FORMS as B;
pub const START2: B = crate::blocks::AKASUNA + 1;
pub const END2: B = START2 + (SECOND - FIRST) as B * FORMS as B;
/// Les familles de la seconde plage s'arretent ici ; la troisieme vient apres le bonsho.
pub const SECOND: usize = 46;
pub const START3: B = crate::blocks::BONSHO + 1;
pub const END3: B = START3 + (THIRD - SECOND) as B * FORMS as B;
/// Les familles de la troisieme plage s'arretent ici ; la quatrieme vient apres la palissade de kuro-renga.
pub const THIRD: usize = 50;
pub const START4: B = crate::blocks::KURO_FENCE + 1;
pub const END4: B = START4 + (FOURTH - THIRD) as B * FORMS as B;
/// Les familles de la quatrieme plage s'arretent ici ; la cinquieme vient apres le shinbitsu.
pub const FOURTH: usize = 56;
pub const START5: B = crate::shinbitsu::END;
pub const END5: B = START5 + (FIFTH - FOURTH) as B * FORMS as B;
/// Les familles de la cinquieme plage s'arretent ici ; la sixieme vient apres les coraux sango.
pub const FIFTH: usize = 59;
pub const START6: B = crate::sango::END;
pub const END6: B = START6 + (SIXTH - FIFTH) as B * FORMS as B;
/// Les familles de la sixieme plage s'arretent ici ; la septieme vient apres les blocs de Yomi.
pub const SIXTH: usize = 62;
pub const START7: B = crate::yomi::END;
pub const END7: B = START7 + (SEVENTH - SIXTH) as B * FORMS as B;
/// Les familles des autres pays, a partir de celle-ci : autant qu'on veut.
pub const SEVENTH: usize = 69;
pub const NEUVES: B = crate::apport::PIERRES;
pub const NEUVES_END: B = NEUVES + (FAMS.len() - SEVENTH) as B * FORMS as B;

/// Le numero de la premiere forme (le bloc) d'une famille.
fn base(fam: usize) -> B {
    if fam < FIRST {
        START + fam as B * FORMS as B
    } else if fam < SECOND {
        START2 + (fam - FIRST) as B * FORMS as B
    } else if fam < THIRD {
        START3 + (fam - SECOND) as B * FORMS as B
    } else if fam < FOURTH {
        START4 + (fam - THIRD) as B * FORMS as B
    } else if fam < FIFTH {
        START5 + (fam - FOURTH) as B * FORMS as B
    } else if fam < SIXTH {
        START6 + (fam - FIFTH) as B * FORMS as B
    } else if fam < SEVENTH {
        START7 + (fam - SIXTH) as B * FORMS as B
    } else {
        NEUVES + (fam - SEVENTH) as B * FORMS as B
    }
}

/// Le bloc d'une forme d'une famille (celui d'avant s'il y en a un) ; None si la famille n'a pas cette forme.
pub fn id(fam: usize, form: u8) -> Option<B> {
    let f = FAMS.get(fam)?;
    if f.forms & (1 << form) == 0 {
        return None;
    }
    Some(match f.legacy[form as usize] {
        0 => base(fam) + form as B,
        b => b,
    })
}

/// Le bloc plein d'une famille.
pub fn block(fam: usize) -> B {
    id(fam, BLOCK).unwrap_or(0)
}

/// La famille et la forme d'un nouveau numero (pas des blocs d'avant).
pub fn of(b: B) -> Option<(usize, u8)> {
    let (fam, form) = if (START..END).contains(&b) {
        (((b - START) / FORMS as B) as usize, ((b - START) % FORMS as B) as u8)
    } else if (START2..END2).contains(&b) {
        (FIRST + ((b - START2) / FORMS as B) as usize, ((b - START2) % FORMS as B) as u8)
    } else if (START3..END3).contains(&b) {
        (SECOND + ((b - START3) / FORMS as B) as usize, ((b - START3) % FORMS as B) as u8)
    } else if (START4..END4).contains(&b) {
        (THIRD + ((b - START4) / FORMS as B) as usize, ((b - START4) % FORMS as B) as u8)
    } else if (START5..END5).contains(&b) {
        (FOURTH + ((b - START5) / FORMS as B) as usize, ((b - START5) % FORMS as B) as u8)
    } else if (START6..END6).contains(&b) {
        (FIFTH + ((b - START6) / FORMS as B) as usize, ((b - START6) % FORMS as B) as u8)
    } else if (START7..END7).contains(&b) {
        (SIXTH + ((b - START7) / FORMS as B) as usize, ((b - START7) % FORMS as B) as u8)
    } else if (NEUVES..NEUVES_END).contains(&b) {
        (SEVENTH + ((b - NEUVES) / FORMS as B) as usize, ((b - NEUVES) % FORMS as B) as u8)
    } else {
        return None;
    };
    (FAMS[fam].forms & (1 << form) != 0 && FAMS[fam].legacy[form as usize] == 0).then_some((fam, form))
}

/// Les roches que le monde dispose en amas dans la pierre (l'etiquette `base_stone_overworld`, moins la pierre et
/// l'ardoise) : le mikage-ishi, le senryoku-gan, l'anzan-gan et l'oya-ishi.
pub fn natural(b: B) -> bool {
    [MIKAGE, SENRYOKU, ANZAN, OYA].iter().any(|f| block(*f) == b)
}

/// Les piliers, qui se posent selon la face visee et montrent leurs bouts selon leur axe, comme un tronc : le pilier
/// de jade lilas, le pilier de sekiei, le basalte poli.
pub fn is_pillar(b: B) -> bool {
    [JADE_PILIER, SEKIEI_PILIER, BASALTE_POLI].iter().any(|f| block(*f) == b)
}

pub fn is_wall(b: B) -> bool {
    of(b).is_some_and(|(_, f)| f == WALL)
}

/// La forme d'un nouveau numero.
pub fn form(b: B) -> Option<u8> {
    of(b).map(|x| x.1)
}

/// La tuile d'une face (0 a 5, la face 2 dessus, 3 dessous) d'une famille a tuiles propres.
pub fn tile(fam: usize, face: usize) -> crate::blocks::Tile {
    let f = &FAMS[fam];
    match face {
        2 => f.tiles[0],
        3 => f.tiles[2],
        _ => f.tiles[1],
    }
}

/// « de X », ou « d'X » devant une voyelle ; le nom en minuscule.
fn of_name(name: &str) -> String {
    let mut low: String = name.chars().next().map(|c| c.to_lowercase().collect::<String>()).unwrap_or_default();
    low.push_str(&name.chars().skip(1).collect::<String>());
    let vowel = low.chars().next().is_some_and(|c| "aeiouyéèō".contains(c));
    if vowel {
        format!("d'{low}")
    } else {
        format!("de {low}")
    }
}

/// Le nom a l'ecran d'un nouveau numero.
pub fn name(b: B) -> Option<String> {
    let (fam, form) = of(b)?;
    let n = FAMS[fam].name;
    Some(match form {
        BLOCK => n.to_string(),
        SLAB => format!("Demi-bloc {}", of_name(n)),
        STAIRS => format!("Marches {}", of_name(n)),
        _ => format!("Muret {}", of_name(n)),
    })
}

/// Le nom stable d'une forme.
pub fn key(fam: usize, form: u8) -> String {
    let k = FAMS[fam].key;
    match form {
        BLOCK => k.to_string(),
        SLAB => format!("demi_{k}"),
        STAIRS => format!("marches_{k}"),
        _ => format!("muret_{k}"),
    }
}

/// Le pays d'une famille d'un autre pays que le Japon.
pub fn pays_de(fam: usize) -> &'static str {
    if fam >= GABBRO { "terre" } else if fam >= CALCAIRE_JAUNE { "suisse" } else { "usa" }
}

/// La fiche d'un bloc d'une famille d'un autre pays.
pub fn fiche(b: B) -> Option<crate::props::Props> {
    use crate::props::*;
    let (fam, form) = of(b).filter(|(f, _)| *f >= SEVENTH)?;
    let (hardness, resistance) = hardness(fam, form);
    let bois = FAMS[fam].bois;
    Some(Props {
        key: crate::apport::mot(format!("{}:{}", pays_de(fam), self::key(fam, form))),
        hardness,
        resistance,
        light: 0,
        tool: if bois { T_HACHE } else { T_PIOCHE },
        tier: !bois as u8,
        needs_tool: !bois,
        flame: if bois { (5, 20) } else { (0, 0) },
        replaceable: false,
        piston: P_NORMAL,
    })
}

/// Durete et resistance d'une forme.
pub fn hardness(fam: usize, form: u8) -> (f32, f32) {
    let f = &FAMS[fam];
    match (form, f.slab_hard) {
        (SLAB, Some(h)) => h,
        _ => (f.hard, f.resist),
    }
}

/// Ce que le four fait d'un bloc de pierre : l'ishigaki, les briques et les carreaux d'ardoise se fendent ; la pierre
/// et les gres se lissent ; l'ardoise de muraille redevient de l'ardoise.
pub fn smelt(b: B) -> Option<B> {
    let pairs = [(ISHIGAKI, ISHIGAKI_FENDU), (SAGAN, SAGAN_LISSE), (AKASAGAN, AKASAGAN_LISSE), (ARDOISE_BRIQUES, ARDOISE_BRIQUES_FENDUES), (ARDOISE_CARREAUX, ARDOISE_CARREAUX_FENDUS), (KURO, KURO_FENDU), (SUMI_BRIQUES, SUMI_FENDU), (SEKIEI, SEKIEI_LISSE)];
    // Le basalte se lisse au four.
    if b == crate::blocks::BASALT {
        return Some(block(BASALTE_LISSE));
    }
    if b == crate::blocks::STONE {
        return Some(block(LISSE));
    }
    if b == block(ARDOISE_MURAILLE) {
        return Some(crate::blocks::SLATE);
    }
    pairs.iter().find(|(from, _)| block(*from) == b).map(|(_, to)| block(*to))
}

/// Meta d'un muret (WallBlock.updateShape) : ses cotes relies montent jusqu'en haut quand le bloc du dessus a le
/// dessous plein (`TALL`) ; son poteau se montre meme quand il file droit quand le bloc du dessus le demande
/// (`RAISED`) : un autre muret, une torche, un panneau, une banniere, une dalle de pression, un fil, ou ce qui pose
/// sur le milieu sans etre plein dessous (le poteau d'une barriere, une lanterne...).
pub const TALL: u8 = 1;
pub const RAISED: u8 = 2;

pub fn wall_meta(above: B, am: u8) -> u8 {
    use crate::blocks::*;
    if above == AIR {
        return 0;
    }
    let tall = crate::tsuta::full_face(above, am, [0, -1, 0]);
    let forced = is_wall(above) || matches!(above, TORCH | SIGTORCH | COPPER_TORCH | crate::tamashii::TORCH | TRIPWIRE | PLATE) || is_plate(above) || is_banner(above) || crate::woods::is_sign(above);
    let centered = boxes(above, am, true, |_, _| AIR).iter().any(|x| x[1] <= 0.0 && x[0] <= 0.4375 && x[3] >= 0.5625 && x[2] <= 0.4375 && x[5] >= 0.5625);
    (tall as u8) | ((forced || (centered && !tall)) as u8) << 1
}

/// Les boites d'un muret (WallBlock) : un poteau de huit seiziemes et, vers chaque voisin relie, un mur de six
/// seiziemes haut de quatorze ; le poteau tombe quand le muret file droit (deux voisins face a face, sans autre).
/// Pour qui s'y heurte, tout monte a un bloc et demi.
/// Le poteau tombe aussi sous un bloc plein (ses cotes montent alors jusqu'a lui), mais pas sous ce qui le force
/// (`RAISED`).
pub fn wall_boxes(links: [bool; 4], m: u8, collide: bool) -> Vec<crate::blocks::Box6> {
    let (post_h, arm_h) = if collide { (1.5, 1.5) } else if m & TALL != 0 { (1.0, 1.0) } else { (1.0, 0.875) };
    let straight = (links == [true, true, false, false]) || (links == [false, false, true, true]);
    let mut v = Vec::new();
    if !straight || m & RAISED != 0 {
        v.push([0.25, 0.0, 0.25, 0.75, post_h, 0.75]);
    }
    for (k, on) in links.into_iter().enumerate() {
        if on {
            v.push(crate::copper::facing([0.3125, 0.0, 0.5, 0.6875, arm_h, 1.0], k as u8));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_number_their_forms() {
        // Les blocs d'avant gardent leur numero ; le muret de muraille est nouveau.
        assert_eq!((id(MURAILLE, BLOCK), id(MURAILLE, SLAB)), (Some(COBBLE), Some(COBBLE_SLAB)));
        let w = id(MURAILLE, WALL).unwrap();
        assert_eq!(of(w), Some((MURAILLE, WALL)));
        assert_eq!(of(COBBLE), None);
        // Une forme absente n'a pas de numero, et son numero ne repond pas.
        assert_eq!(id(ISHIGAKI_FENDU, SLAB), None);
        assert_eq!(of(START + ISHIGAKI_FENDU as B * 4 + 1), None);
        assert!(FAMS.iter().enumerate().all(|(k, _)| id(k, BLOCK).is_some()));
        // Les noms.
        assert_eq!(name(w).as_deref(), Some("Muret de pierre de muraille"));
        assert_eq!(name(id(OYA, STAIRS).unwrap()).as_deref(), Some("Marches d'ōya-ishi"));
        assert_eq!(name(id(MIKAGE, SLAB).unwrap()).as_deref(), Some("Demi-bloc de mikage-ishi"));
        assert_eq!(key(SAGAN, SLAB), "demi_sagan");
        assert_eq!(hardness(SAGAN, SLAB), (2.0, 6.0));
        assert_eq!(hardness(SAGAN, WALL), (0.8, 0.8));
        assert_eq!((END, END2, END3, END4), (START + 4 * FIRST as B, START2 + 4 * (SECOND - FIRST) as B, START3 + 4 * (THIRD - SECOND) as B, START4 + 4 * (FOURTH - THIRD) as B));
        assert_eq!(END5, START5 + 12);
        assert_eq!((of(block(BENI)), of(id(KURO, WALL).unwrap())), (Some((BENI, BLOCK)), Some((KURO, WALL))));
        assert_eq!(block(KURO), crate::blocks::BONSHO + 1);
        assert_eq!((block(SUMI), END3), (crate::blocks::KURO_FENCE + 1, crate::blocks::KURO_FENCE));
        assert_eq!(of(block(SUMI_DORE)), Some((SUMI_DORE, BLOCK)));
        assert_eq!(of(block(SHINSHA)), Some((SHINSHA, BLOCK)));
        assert_eq!(block(IO), crate::blocks::AKASUNA + 1);
    }

    #[test]
    fn masonry_is_crafted_and_fired_like_minecraft() {
        use crate::craft::match_grid;
        use crate::items::{Id, Stack};
        let out = |cells: [B; 9]| {
            let grid: Vec<_> = cells.iter().map(|&b| if b == 0 { None } else { Some(Stack::new(b as Id, 1)) }).collect();
            match_grid(&grid).map(|r| (r.out, r.n))
        };
        let (c, st) = (COBBLE, crate::blocks::STONE);
        // Six murets de six blocs ; quatre pierres font quatre ishigaki ; quatre sables, un sagan.
        assert_eq!(out([c, c, c, c, c, c, 0, 0, 0]), Some((id(MURAILLE, WALL).unwrap() as Id, 6)));
        let g = block(MIKAGE);
        assert_eq!(out([g, g, g, g, g, g, 0, 0, 0]), Some((id(MIKAGE, WALL).unwrap() as Id, 6)));
        assert_eq!(out([g, g, g, 0, 0, 0, 0, 0, 0]), Some((id(MIKAGE, SLAB).unwrap() as Id, 6)));
        assert_eq!(out([g, 0, 0, g, g, 0, g, g, g]), Some((id(MIKAGE, STAIRS).unwrap() as Id, 4)));
        assert_eq!(out([st, st, 0, st, st, 0, 0, 0, 0]), Some((block(ISHIGAKI) as Id, 4)));
        assert_eq!(out([g, g, 0, g, g, 0, 0, 0, 0]), Some((block(MIKAGE_POLI) as Id, 4)));
        let sa = crate::blocks::SAND;
        assert_eq!(out([sa, sa, 0, sa, sa, 0, 0, 0, 0]), Some((block(SAGAN) as Id, 1)));
        // Deux demi-blocs d'ishigaki, l'un sur l'autre : l'ishigaki sculpte ; la mousse sur la muraille.
        let h = id(ISHIGAKI, SLAB).unwrap();
        assert_eq!(out([h, 0, 0, h, 0, 0, 0, 0, 0]), Some((block(ISHIGAKI_SCULPTE) as Id, 1)));
        assert_eq!(out([c, crate::blocks::MOSS, 0, 0, 0, 0, 0, 0, 0]), Some((block(MURAILLE_MOUSSUE) as Id, 1)));
        assert_eq!(out([block(SENRYOKU), c, 0, 0, 0, 0, 0, 0, 0]), Some((block(ANZAN) as Id, 2)));
        // Le four : fendre, lisser, rendre l'ardoise.
        assert_eq!(smelt(block(ISHIGAKI)), Some(block(ISHIGAKI_FENDU)));
        assert_eq!(smelt(st), Some(block(LISSE)));
        assert_eq!(smelt(block(ARDOISE_MURAILLE)), Some(crate::blocks::SLATE));
        assert_eq!(crate::craft::smelt(crate::blocks::AKASUNA as Id), Some(crate::blocks::GLASS as Id));
        // L'io-ishi et le shinsha : polis par quatre, en briques par quatre polis, sculptes de deux demi-blocs.
        let (io, sh) = (block(IO), block(SHINSHA));
        assert_eq!(out([io, io, 0, io, io, 0, 0, 0, 0]), Some((block(IO_POLI) as Id, 4)));
        let p = block(SHINSHA_POLI);
        assert_eq!(out([p, p, 0, p, p, 0, 0, 0, 0]), Some((block(SHINSHA_BRIQUES) as Id, 4)));
        let h = id(SHINSHA, SLAB).unwrap();
        assert_eq!(out([h, 0, 0, h, 0, 0, 0, 0, 0]), Some((block(SHINSHA_SCULPTE) as Id, 1)));
        assert_eq!(out([sh, sh, sh, sh, sh, sh, 0, 0, 0]), Some((id(SHINSHA, WALL).unwrap() as Id, 6)));
        // Les tuiles kawara : la boule d'argile cuit en tuile, quatre tuiles font le bloc ; l'ardoise rend sa muraille
        // (elle-meme au Toucher de soie) et ne cuit plus.
        use crate::items::{KAWARA_HEN, NENDO_BALL};
        assert_eq!((crate::craft::smelt(NENDO_BALL), crate::craft::smelt_xp(NENDO_BALL)), (Some(KAWARA_HEN), 0.3));
        let k = KAWARA_HEN;
        assert_eq!(out([k as B, k as B, 0, k as B, k as B, 0, 0, 0, 0]), Some((crate::blocks::BRICK as Id, 1)));
        assert_eq!(crate::craft::smelt(crate::blocks::SLATE as Id), None);
        let mut rng = crate::util::Rng::new(1);
        assert_eq!(crate::items::drops(crate::blocks::SLATE, 0, &mut rng), vec![crate::items::Stack::new(block(ARDOISE_MURAILLE) as Id, 1)]);
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert_eq!(crate::items::drops_with(crate::blocks::SLATE, 0, &mut rng, silk), vec![crate::items::Stack::new(crate::blocks::SLATE as Id, 1)]);
        // Chaque forme a sa fiche : a la pioche, qui la demande.
        for k in 0..FAMS.len() {
            for f in 0..FORMS {
                if let Some(b) = id(k, f) {
                    let p = crate::props::props(b).unwrap_or_else(|| panic!("{} sans fiche", key(k, f)));
                    assert!(if FAMS[k].bois { p.tool == crate::props::T_HACHE } else { p.tool == crate::props::T_PIOCHE && p.needs_tool }, "{}", key(k, f));
                }
            }
        }
    }

    #[test]
    fn walls_rise_on_their_posts() {
        // Seul : le poteau. Droit : deux bras, pas de poteau. En coin : le poteau et deux bras.
        assert_eq!(wall_boxes([false; 4], 0, false), vec![[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]]);
        let line = wall_boxes([false, false, true, true], 0, false);
        assert!(line.len() == 2 && line.iter().all(|b| b[4] == 0.875 && b[0] == 0.3125));
        assert_eq!(wall_boxes([true, false, true, false], 0, true).len(), 3);
        assert!(wall_boxes([true, false, true, false], 0, true).iter().all(|b| b[4] == 1.5));
    }
}
