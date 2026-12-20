//! Modeles des creatures et du joueur : des boites texturees, eventuellement inclinees.
//! Le bestiaire s'inspire du folklore japonais : animaux des campagnes, yokai et demons.
//! Repere local : x a droite, y vers le haut, z vers l'avant, origine aux pieds, en blocs.
//! Chaque modele dispose d'une case de 256 x 256 pixels dans l'atlas, ou ses faces sont rangees.
use crate::atlas::{Img, AT};
use glam::Vec3;
use shared::mobs::*;
use shared::util::hash;

/// Ligne de pixels de l'atlas ou commencent les textures des modeles.
pub const MODEL_Y: usize = 512;
pub const CELL: usize = 256;
/// Indice du modele du joueur (les creatures utilisent leur genre).
pub const PLAYER: usize = 11;
/// Noms des fichiers de modeles, dans l'ordre des genres de creatures.
pub const NAMES: [&str; 117] = [
    "cerf_sika",
    "sanglier",
    "tanuki",
    "grue",
    "oni",
    "samourai_squelette",
    "tsuchigumo",
    "lanterne_hantee",
    "yurei",
    "wanyudo",
    "ryujin",
    "joueur",
    "chariot_daihachi",
    "villageois",
    "mitsubachi",
    "fune",
    "okami",
    "neko",
    "uma",
    "roba",
    "raba",
    "kamoshika",
    "rakuda",
    "hone_uma",
    "kusare_uma",
    "karakuri",
    "karakuri_terni",
    "karakuri_patine",
    "karakuri_rokusho",
    "ikada",
    "ika",
    "hotaru_ika",
    "saba",
    "sake",
    "fugu",
    "fugu_gonfle",
    "nettaigyo",
    "nettaigyo_grand",
    "usagi",
    "yagi",
    "umigame",
    "panda",
    "panda_assis",
    "panda_couche",
    "higuma",
    "higuma_dresse",
    "gama",
    "otamajakushi",
    "komori",
    "komori_suspendue",
    "koke_shika",
    "baku",
    "baku_fouille",
    "senzanko",
    "senzanko_roule",
    "kitsune",
    "kitsune_endormi",
    "kitsune_assis",
    "mejiro",
    "mejiro_vol",
    "yamaneko",
    "iruka",
    "osanshouo",
    "osanshouo_mort",
    "omugai",
    "kesaran",
    "suna_oni",
    "funayurei",
    "yuki_bushi",
    "doro_bushi",
    "kare_bushi",
    "jorogumo",
    "nuppeppo",
    "yamauba",
    "ishi_mushi",
    "makura_gaeshi",
    "tsukimono",
    "kodama",
    "kamaitachi",
    "kusare_omugai",
    "sango_omugai",
    "miira_rakuda",
    "shachihoko",
    "o_shachihoko",
    "io_mochi",
    "io_mochi_full",
    "nio",
    "yuki_daruma",
    "yuki_daruma_nu",
    "gyoshonin",
    "nobushi",
    "nobushi_taisho",
    "sanzoku",
    "onmyoji",
    "shikigami",
    "kiba",
    "ushi_oni",
    "gaki",
    "okubi",
    "okubi_fire",
    "yogan_nuppe",
    "gashadokuro",
    "wanyudo_lit",
    "yama_inoshishi",
    "tatarigami",
    "inoshishi_bito",
    "inoshishi_musha",
    "yogan_gani",
    "yogan_gani_cold",
    "tama_mushi",
    "reiseki",
    "sazae_oni",
    "orochi",
    "kuraoni",
    "yoroi_kake",
    "zabuton",
    "ittan_momen",
];

/// Le modele du radeau de bambou (l'ikada) : une barque du bambou n'est pas une fune (`model_index`).
pub const IKADA: usize = 29;

/// Le modele a dessiner pour une creature : celui de son etat (`mobs::model_of`), sauf la barque de bambou, qui est
/// un radeau.
pub fn model_index(kind: shared::mobs::Espece, state: i16) -> usize {
    if shared::mobs::is_boat(kind) && state == shared::woods::TAKE as i16 {
        IKADA
    } else {
        shared::mobs::model_of(kind, state) as usize
    }
}

/// Les dernieres pieces du modele de l'oni : sa massue cloutee, qu'il pose quand il tient un objet.
pub const ONI_CLUB_PARTS: usize = 4;

/// Le bloc que porte un chariot ou une barque derives, en boites (centre, demi-tailles) dans le repere du
/// vehicule : aux trois quarts d'un bloc dans la caisse du daihachi, le coffre au fond de la fune. L'entonnoir
/// a sa cuve en haut et son bec dessous.
pub fn cargo_boxes(kind: shared::mobs::Espece) -> &'static [([f32; 3], [f32; 3])] {
    match kind {
        shared::mobs::CHEST_BOAT => &[([0.0, 0.71, -0.52], [0.3, 0.3, 0.3])],
        shared::mobs::CHEST_CART => &[([0.0, 0.65, 0.0], [0.31, 0.31, 0.31])],
        shared::mobs::HOPPER_CART => &[([0.0, 0.86, 0.0], [0.36, 0.16, 0.36]), ([0.0, 0.52, 0.0], [0.2, 0.18, 0.2])],
        shared::mobs::TNT_CART | shared::mobs::FURNACE_CART | shared::mobs::GURUMA | shared::mobs::NOROI_GURUMA => &[([0.0, 0.7, 0.0], [0.36, 0.36, 0.36])],
        _ => &[],
    }
}

#[derive(Clone)]
pub struct Part {
    pub c: Vec3,
    pub h: Vec3,
    /// Inclinaison en degres autour de x, y, z, appliquee autour de `pivot`.
    pub rot: Vec3,
    pub pivot: Vec3,
    /// 0 = fixe ; +1 / -1 = membre qui se balance en marchant, autour de `pivot`.
    pub leg: i8,
    /// Rectangle (u0, v0, u1, v1) de chaque face dans l'atlas. Faces : +X, -X, +Y, -Y, +Z, -Z.
    pub uv: [[f32; 4]; 6],
    /// Ce que la piece est dans le corps : une piece entiere, le bas d'un membre qui plie, une expression du visage.
    pub role: Role,
}

/// Le role d'une piece. Les dessins simples (creatures, apercus) traitent un bas de membre comme une piece entiere,
/// qui balance avec le haut, et ne montrent pas les expressions.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Role {
    #[default]
    Whole,
    /// Avant-bras ou tibia : il suit le haut du membre (meme `pivot`, meme `leg`) et plie en plus autour de ce point,
    /// le coude ou le genou, pris sur la face exterieure du pli pour que le membre n'y baille pas.
    Lower(Vec3),
    /// Une expression du visage (`skin::EXPRS`), posee juste devant la face avant de la tete : elle ne se montre
    /// que quand le visage la prend.
    Face(u8),
}

impl Part {
    /// La piece se dessine dans un rendu qui ignore les expressions.
    pub fn plain(&self) -> bool {
        !matches!(self.role, Role::Face(_))
    }
}

#[derive(Clone, Default)]
pub struct Model {
    pub parts: Vec<Part>,
}

/// Boite decrite par le code, avant de recevoir sa texture.
pub struct Raw {
    pub c: Vec3,
    pub h: Vec3,
    pub color: [u8; 3],
    pub rot: Vec3,
    pub pivot: Vec3,
    pub leg: i8,
}

pub(crate) type Col = [u8; 3];
pub(crate) const WHITE: Col = [255, 255, 255];
pub(crate) const BLACK: Col = [28, 24, 36];

/// Boite droite.
pub(crate) fn b(v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: Col) {
    v.push(Raw { c: Vec3::from(c), h: Vec3::from(h), color, rot: Vec3::ZERO, pivot: Vec3::from(c), leg: 0 });
}

/// Boite inclinee de `rot` degres autour de son centre.
pub(crate) fn r(v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: Col, rot: [f32; 3]) {
    v.push(Raw { c: Vec3::from(c), h: Vec3::from(h), color, rot: Vec3::from(rot), pivot: Vec3::from(c), leg: 0 });
}

/// La meme boite de chaque cote (x et -x).
pub(crate) fn pair(v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: Col) {
    b(v, c, h, color);
    b(v, [-c[0], c[1], c[2]], h, color);
}

/// Deux boites inclinees, en miroir de part et d'autre.
pub(crate) fn pair_r(v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: Col, rot: [f32; 3]) {
    r(v, c, h, color, rot);
    r(v, [-c[0], c[1], c[2]], h, color, [rot[0], -rot[1], -rot[2]]);
}

/// Deux membres opposes qui se balancent autour de leur sommet ; `phase` inverse le pas.
pub(crate) fn legs(v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: Col, phase: i8) {
    for (x, leg) in [(c[0], phase), (-c[0], -phase)] {
        let top = Vec3::new(x, c[1] + h[1], c[2]);
        v.push(Raw { c: Vec3::new(x, c[1], c[2]), h: Vec3::from(h), color, rot: Vec3::ZERO, pivot: top, leg });
    }
}

/// Comme `legs`, pour une piece attachee plus bas (sabot, chaussure) : `hip` est la hauteur de la hanche.
pub(crate) fn feet(v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: Col, phase: i8, hip: f32) {
    for (x, leg) in [(c[0], phase), (-c[0], -phase)] {
        let pivot = Vec3::new(x, hip, c[2]);
        v.push(Raw { c: Vec3::new(x, c[1], c[2]), h: Vec3::from(h), color, rot: Vec3::ZERO, pivot, leg });
    }
}

/// Deux yeux de face : blanc, iris, pupille et reflet.
pub(crate) fn eyes(v: &mut Vec<Raw>, x: f32, y: f32, z: f32, size: f32, iris: Col) {
    pair(v, [x, y, z], [size, size * 1.1, 0.004], WHITE);
    pair(v, [x, y - size * 0.1, z + 0.004], [size * 0.68, size * 0.9, 0.004], iris);
    pair(v, [x, y - size * 0.2, z + 0.008], [size * 0.36, size * 0.56, 0.004], BLACK);
    for sx in [x + size * 0.3, -x + size * 0.3] {
        b(v, [sx, y + size * 0.42, z + 0.012], [size * 0.22, size * 0.22, 0.003], WHITE);
    }
}

fn deer(v: &mut Vec<Raw>) {
    // Cerf sika : robe fauve tachetee de blanc, bois clairs.
    let (coat, cream, antler) = ([204, 132, 74], [246, 226, 198], [240, 226, 194]);
    b(v, [0.0, 0.98, 0.0], [0.28, 0.26, 0.55], coat);
    b(v, [0.0, 0.75, 0.0], [0.24, 0.05, 0.5], cream);
    for (x, z) in [(0.12, 0.25), (-0.1, 0.05), (0.14, -0.2), (-0.13, -0.32), (0.0, 0.42)] {
        b(v, [x, 1.243, z], [0.045, 0.004, 0.045], WHITE);
    }
    r(v, [0.0, 1.32, 0.5], [0.13, 0.3, 0.13], coat, [28.0, 0.0, 0.0]);
    b(v, [0.0, 1.66, 0.74], [0.15, 0.14, 0.2], coat);
    b(v, [0.0, 1.6, 0.98], [0.09, 0.08, 0.07], cream);
    b(v, [0.0, 1.64, 1.052], [0.045, 0.035, 0.012], BLACK);
    pair(v, [0.153, 1.7, 0.8], [0.005, 0.045, 0.045], BLACK);
    pair(v, [0.158, 1.72, 0.82], [0.004, 0.015, 0.015], WHITE);
    pair_r(v, [0.2, 1.84, 0.62], [0.035, 0.09, 0.06], coat, [0.0, 0.0, -35.0]);
    pair_r(v, [0.1, 2.02, 0.64], [0.025, 0.22, 0.025], antler, [-12.0, 0.0, -18.0]);
    pair_r(v, [0.22, 2.12, 0.7], [0.02, 0.1, 0.02], antler, [35.0, 0.0, -45.0]);
    pair_r(v, [0.2, 2.26, 0.56], [0.02, 0.09, 0.02], antler, [-35.0, 0.0, -40.0]);
    b(v, [0.0, 1.1, -0.59], [0.07, 0.09, 0.05], WHITE);
    for (z, phase) in [(0.4, 1), (-0.4, -1)] {
        legs(v, [0.19, 0.4, z], [0.065, 0.34, 0.065], coat, phase);
        feet(v, [0.19, 0.04, z], [0.07, 0.04, 0.07], BLACK, phase, 0.74);
    }
}

fn boar(v: &mut Vec<Raw>) {
    // Sanglier : trapu, criniere sombre et defenses.
    let (fur, dark, snout) = ([122, 86, 62], [70, 48, 40], [198, 138, 126]);
    b(v, [0.0, 0.58, 0.0], [0.34, 0.3, 0.52], fur);
    b(v, [0.0, 0.92, -0.05], [0.09, 0.06, 0.46], dark);
    b(v, [0.0, 0.56, 0.64], [0.26, 0.24, 0.2], fur);
    b(v, [0.0, 0.48, 0.88], [0.13, 0.1, 0.07], snout);
    pair(v, [0.05, 0.49, 0.952], [0.025, 0.03, 0.004], dark);
    pair_r(v, [0.15, 0.52, 0.9], [0.025, 0.085, 0.025], WHITE, [-10.0, 0.0, -22.0]);
    pair_r(v, [0.2, 0.86, 0.56], [0.06, 0.08, 0.03], dark, [0.0, 0.0, -28.0]);
    eyes(v, 0.14, 0.68, 0.842, 0.045, [120, 70, 40]);
    r(v, [0.0, 0.7, -0.56], [0.03, 0.03, 0.08], dark, [-40.0, 0.0, 0.0]);
    for (z, phase) in [(0.34, 1), (-0.34, -1)] {
        legs(v, [0.22, 0.15, z], [0.08, 0.15, 0.08], dark, phase);
    }
}

/// Le corps des grands sangliers de Yomi (1,4 de large et de haut) : `hide` le cuir, `mane` la criniere, `tusk` les
/// defenses, `eye` les yeux ; renvoie rien, les details suivent dans `yama_inoshishi` et `tatarigami`.
fn great_boar(v: &mut Vec<Raw>, hide: Col, dark: Col, mane: Col, snout: Col, tusk: Col, eye: Col) {
    // Le tronc massif, le garrot bossu.
    b(v, [0.0, 0.86, -0.05], [0.56, 0.42, 0.78], hide);
    b(v, [0.0, 1.22, 0.3], [0.5, 0.18, 0.36], hide);
    // La criniere hirsute, de la nuque a la croupe.
    for (k, z) in [0.62f32, 0.36, 0.1, -0.16, -0.42].iter().enumerate() {
        let hgt = 0.16 - 0.02 * k as f32;
        r(v, [0.0, 1.4 + hgt * 0.5, *z], [0.1, hgt, 0.12], mane, [-18.0, 0.0, 0.0]);
    }
    // La tete basse et large, le groin, les defenses qui remontent.
    b(v, [0.0, 0.84, 0.96], [0.4, 0.34, 0.26], hide);
    b(v, [0.0, 0.66, 1.26], [0.22, 0.16, 0.08], snout);
    pair(v, [0.08, 0.66, 1.342], [0.04, 0.05, 0.004], dark);
    pair_r(v, [0.3, 0.74, 1.22], [0.05, 0.2, 0.05], tusk, [-20.0, 0.0, -30.0]);
    pair_r(v, [0.4, 0.94, 1.26], [0.04, 0.1, 0.04], tusk, [-40.0, 0.0, -55.0]);
    // Les oreilles, les yeux.
    pair_r(v, [0.38, 1.14, 0.84], [0.1, 0.14, 0.04], dark, [0.0, 0.0, -40.0]);
    pair(v, [0.24, 0.96, 1.222], [0.07, 0.04, 0.004], BLACK);
    pair(v, [0.24, 0.96, 1.226], [0.035, 0.025, 0.004], eye);
    // La queue, les pattes et leurs sabots.
    r(v, [0.0, 1.0, -0.86], [0.04, 0.04, 0.12], dark, [-40.0, 0.0, 0.0]);
    for (z, phase) in [(0.5, 1), (-0.5, -1)] {
        legs(v, [0.36, 0.22, z], [0.13, 0.22, 0.13], hide, phase);
        feet(v, [0.36, 0.04, z + 0.02], [0.14, 0.04, 0.15], dark, phase, 0.44);
    }
}

fn yama_inoshishi(v: &mut Vec<Raw>) {
    // Yama-inoshishi : le grand sanglier sacre des bois de higanbana, poil brun-rouge, criniere ecarlate, defenses
    // d'ivoire ; une shimenawa de paille a l'encolure, ses shide de papier blanc.
    let (hide, dark, mane, rope) = ([112, 58, 46], [62, 32, 30], [196, 44, 40], [200, 170, 104]);
    great_boar(v, hide, dark, mane, [196, 120, 110], [246, 238, 214], [255, 176, 60]);
    b(v, [0.0, 0.96, 0.66], [0.48, 0.05, 0.05], rope);
    for x in [-0.3f32, 0.0, 0.3] {
        b(v, [x, 0.82, 0.715], [0.035, 0.09, 0.004], WHITE);
    }
}

fn tatarigami(v: &mut Vec<Raw>) {
    // Tatari-gami : le meme sanglier, maudit hors de Yomi ; cuir gris de cendre pele par plaques, cotes a nu, taches
    // de miasme violet, une defense brisee, les yeux violets ; un ofuda dechire colle au front.
    let (hide, dark, mane, bone, miasma) = ([128, 122, 120], [58, 52, 60], [70, 56, 84], [226, 220, 204], [104, 52, 140]);
    great_boar(v, hide, dark, mane, [150, 120, 130], bone, [204, 110, 255]);
    for z in [-0.3f32, -0.12, 0.06] {
        pair(v, [0.562, 0.88, z], [0.004, 0.18, 0.035], bone);
    }
    pair(v, [0.565, 1.0, 0.36], [0.004, 0.12, 0.14], miasma);
    b(v, [0.2, 1.282, -0.3], [0.16, 0.004, 0.2], miasma);
    b(v, [-0.18, 0.95, -0.832], [0.14, 0.12, 0.004], miasma);
    b(v, [0.0, 1.02, 1.222], [0.07, 0.12, 0.004], [236, 226, 196]);
    b(v, [0.0, 1.0, 1.226], [0.015, 0.08, 0.003], [176, 40, 40]);
}

/// Le peuple sanglier de Yomi, debout comme un homme : la hure large au groin rose, les defenses, les oreilles
/// pendantes, la criniere sur la nuque. L'inoshishi-bito (`musha` faux) : poil brun-roux, un haori sans manches
/// ocre borde d'or, un hakama brun, des anneaux d'or au groin et aux oreilles, des waraji. L'inoshishi-musha : poil
/// brun sombre et balafre, un do laque noir borde d'or, une ceinture cloutee d'or, un hachimaki rouge, des defenses
/// gainees d'or.
fn inoshishi_bito(v: &mut Vec<Raw>, musha: bool) {
    let (fur, dark, snout, tusk, eye) = if musha { ([92, 62, 52], [52, 36, 34], [210, 150, 146], [246, 238, 214], [255, 96, 60]) } else { ([150, 92, 62], [86, 52, 40], [236, 160, 156], [246, 238, 214], [255, 200, 80]) };
    let gold = [246, 200, 60];
    let (coat, trim, cloth, straw) = if musha { ([30, 28, 34], gold, [64, 44, 40], [150, 120, 80]) } else { ([206, 136, 52], gold, [96, 64, 48], [196, 168, 104]) };
    // Les jambes velues, les waraji.
    legs(v, [0.13, 0.4, 0.0], [0.13, 0.34, 0.14], cloth, 1);
    legs(v, [0.13, 0.16, 0.0], [0.12, 0.12, 0.13], fur, 1);
    feet(v, [0.13, 0.04, 0.03], [0.12, 0.04, 0.16], straw, 1, 0.74);
    // Le torse, sa veste ou son do, la ceinture.
    b(v, [0.0, 1.1, 0.0], [0.28, 0.36, 0.17], fur);
    if musha {
        b(v, [0.0, 1.12, 0.0], [0.29, 0.3, 0.18], coat);
        for y in [0.92f32, 1.04, 1.16, 1.28] {
            b(v, [0.0, y, 0.182], [0.285, 0.01, 0.004], [70, 64, 76]);
        }
        b(v, [0.0, 1.42, 0.0], [0.295, 0.02, 0.185], trim);
        b(v, [0.0, 0.8, 0.0], [0.295, 0.05, 0.185], [86, 54, 36]);
        for x in [-0.2f32, -0.1, 0.0, 0.1, 0.2] {
            b(v, [x, 0.8, 0.188], [0.02, 0.02, 0.004], gold);
        }
    } else {
        pair(v, [0.2, 1.1, 0.0], [0.09, 0.34, 0.175], coat);
        pair(v, [0.115, 1.1, 0.177], [0.006, 0.34, 0.004], trim);
        b(v, [0.0, 0.8, 0.0], [0.285, 0.045, 0.175], [120, 52, 40]);
        b(v, [0.1, 0.74, 0.178], [0.03, 0.07, 0.006], [120, 52, 40]);
    }
    // Les bras velus et leurs bracelets d'or.
    legs(v, [0.4, 1.12, 0.0], [0.11, 0.32, 0.12], fur, -1);
    legs(v, [0.4, 0.88, 0.0], [0.115, 0.03, 0.125], gold, -1);
    feet(v, [0.4, 0.78, 0.0], [0.09, 0.06, 0.1], dark, -1, 1.44);
    if musha {
        pair(v, [0.512, 1.2, 0.02], [0.004, 0.012, 0.07], [150, 110, 100]);
    }
    // La hure : large, le groin rose en avant, les naseaux, les defenses qui remontent.
    b(v, [0.0, 1.7, 0.0], [0.25, 0.22, 0.22], fur);
    b(v, [0.0, 1.6, 0.27], [0.13, 0.09, 0.06], snout);
    pair(v, [0.05, 1.6, 0.332], [0.025, 0.03, 0.004], dark);
    pair_r(v, [0.15, 1.56, 0.24], [0.025, 0.08, 0.025], if musha { gold } else { tusk }, [-14.0, 0.0, -16.0]);
    pair(v, [0.16, 1.645, 0.26], [0.028, 0.03, 0.028], tusk);
    // Les yeux, le sourcil, les oreilles pendantes et leurs anneaux.
    pair(v, [0.12, 1.76, 0.221], [0.05, 0.035, 0.004], BLACK);
    pair(v, [0.12, 1.76, 0.225], [0.025, 0.02, 0.004], eye);
    pair_r(v, [0.12, 1.81, 0.224], [0.06, 0.014, 0.004], dark, [0.0, 0.0, if musha { -18.0 } else { 10.0 }]);
    pair_r(v, [0.29, 1.8, 0.0], [0.05, 0.12, 0.08], fur, [0.0, 0.0, -50.0]);
    pair_r(v, [0.3, 1.8, 0.0], [0.03, 0.08, 0.05], snout, [0.0, 0.0, -50.0]);
    pair(v, [0.36, 1.71, 0.0], [0.02, 0.03, 0.02], gold);
    // La criniere de la nuque.
    b(v, [0.0, 1.95, -0.06], [0.08, 0.05, 0.18], dark);
    r(v, [0.0, 1.66, -0.24], [0.08, 0.18, 0.04], dark, [12.0, 0.0, 0.0]);
    if musha {
        // Le hachimaki rouge et ses pans, la balafre.
        b(v, [0.0, 1.86, 0.0], [0.255, 0.03, 0.225], [196, 40, 40]);
        r(v, [0.05, 1.82, -0.25], [0.03, 0.08, 0.012], [196, 40, 40], [0.0, 0.0, 20.0]);
        r(v, [-0.05, 1.81, -0.25], [0.03, 0.08, 0.012], [196, 40, 40], [0.0, 0.0, -20.0]);
        r(v, [-0.1, 1.72, 0.226], [0.012, 0.08, 0.004], [170, 120, 110], [0.0, 0.0, 24.0]);
    } else {
        // L'anneau d'or au groin.
        b(v, [0.0, 1.535, 0.33], [0.035, 0.02, 0.012], gold);
    }
}

/// Le yōgan-gani, le crabe de lave de Yomi : une carapace large et basse, fendue de lave qui luit, haut perchee
/// sur six longues pattes ; deux pinces devant, deux yeux sur leurs pedoncules. Hors de la lave, il grelotte :
/// gris-violet, les fentes eteintes.
fn yogan_gani(v: &mut Vec<Raw>, cold: bool) {
    let (shell, dark, crack, glow, leg) = if cold {
        ([120, 106, 132], [76, 66, 88], [104, 92, 120], [150, 136, 170], [96, 84, 108])
    } else {
        ([196, 64, 40], [110, 30, 28], [255, 132, 36], [255, 214, 96], [150, 46, 34])
    };
    // Six longues pattes, trois de chaque cote, en deux pas alternes.
    for (z, phase) in [(0.22f32, 1i8), (0.0, -1), (-0.22, 1)] {
        legs(v, [0.36, 0.6, z], [0.05, 0.5, 0.05], leg, phase);
        feet(v, [0.38, 0.06, z], [0.06, 0.06, 0.06], dark, phase, 1.1);
    }
    pair_r(v, [0.33, 1.08, 0.0], [0.07, 0.07, 0.3], dark, [0.0, 0.0, 20.0]);
    // La carapace, son rebord, son dos bombe ; les fentes de lave qui la parcourent.
    b(v, [0.0, 1.26, 0.0], [0.42, 0.2, 0.36], shell);
    b(v, [0.0, 1.1, 0.0], [0.44, 0.04, 0.38], dark);
    b(v, [0.0, 1.46, -0.02], [0.32, 0.04, 0.28], shell);
    for (x, z, w, d, a) in [(-0.18f32, 0.1f32, 0.12f32, 0.012f32, 30.0f32), (0.16, -0.12, 0.14, 0.012, -24.0), (0.06, 0.18, 0.08, 0.01, 70.0), (-0.12, -0.2, 0.1, 0.01, -60.0)] {
        r(v, [x, 1.502, z], [w, 0.004, d], crack, [0.0, a, 0.0]);
    }
    for (x, y, z) in [(0.0f32, 1.26f32, 0.362f32), (0.2, 1.3, 0.362), (-0.22, 1.22, 0.362)] {
        b(v, [x, y, z], [0.012, 0.08, 0.004], crack);
    }
    pair(v, [0.422, 1.26, 0.1], [0.004, 0.012, 0.12], crack);
    // Les pinces, levees devant lui.
    pair_r(v, [0.3, 1.12, 0.44], [0.06, 0.06, 0.14], shell, [-20.0, 0.0, 0.0]);
    pair(v, [0.32, 1.2, 0.6], [0.09, 0.08, 0.08], shell);
    pair(v, [0.36, 1.27, 0.68], [0.035, 0.035, 0.08], dark);
    pair(v, [0.28, 1.14, 0.68], [0.03, 0.03, 0.07], dark);
    // Les yeux sur leurs pedoncules, la bouche.
    pair(v, [0.12, 1.56, 0.3], [0.025, 0.08, 0.025], leg);
    pair(v, [0.12, 1.66, 0.3], [0.05, 0.05, 0.05], [246, 238, 214]);
    pair(v, [0.12, 1.66, 0.352], [0.025, 0.03, 0.004], BLACK);
    b(v, [0.0, 1.16, 0.362], [0.12, 0.03, 0.006], dark);
    if !cold {
        // Les gouttes de lave sur son dos.
        for (x, z) in [(0.22f32, 0.16f32), (-0.24, -0.06), (0.06, -0.2)] {
            b(v, [x, 1.53, z], [0.03, 0.02, 0.03], glow);
        }
    }
}

fn tanuki(v: &mut Vec<Raw>) {
    // Tanuki : masque sombre, gros ventre clair, queue touffue et feuille sur la tete.
    let (fur, dark, cream) = ([160, 124, 92], [64, 50, 48], [240, 218, 184]);
    b(v, [0.0, 0.44, 0.0], [0.26, 0.24, 0.32], fur);
    b(v, [0.0, 0.38, 0.2], [0.2, 0.17, 0.14], cream);
    b(v, [0.0, 0.8, 0.28], [0.24, 0.2, 0.2], fur);
    pair(v, [0.11, 0.82, 0.482], [0.09, 0.075, 0.004], dark);
    eyes(v, 0.11, 0.82, 0.488, 0.045, [90, 60, 40]);
    b(v, [0.0, 0.71, 0.5], [0.08, 0.06, 0.04], cream);
    b(v, [0.0, 0.74, 0.545], [0.03, 0.025, 0.01], BLACK);
    pair(v, [0.17, 1.04, 0.26], [0.06, 0.06, 0.04], fur);
    pair(v, [0.17, 1.08, 0.262], [0.035, 0.03, 0.04], dark);
    r(v, [0.02, 1.02, 0.3], [0.09, 0.012, 0.06], [96, 196, 96], [0.0, 30.0, 12.0]);
    r(v, [0.0, 0.5, -0.5], [0.15, 0.15, 0.24], fur, [-32.0, 0.0, 0.0]);
    r(v, [0.0, 0.62, -0.66], [0.155, 0.155, 0.06], dark, [-32.0, 0.0, 0.0]);
    for (z, phase) in [(0.2, 1), (-0.2, -1)] {
        legs(v, [0.16, 0.11, z], [0.07, 0.11, 0.07], dark, phase);
    }
}

fn crane(v: &mut Vec<Raw>) {
    // Grue du Japon : plumage blanc, cou et queue noirs, calotte rouge.
    let (plume, grey, red) = ([250, 250, 255], [150, 154, 170], [226, 50, 60]);
    b(v, [0.0, 0.76, 0.0], [0.16, 0.14, 0.26], plume);
    r(v, [0.0, 0.84, -0.32], [0.12, 0.05, 0.14], BLACK, [-28.0, 0.0, 0.0]);
    pair(v, [0.17, 0.78, -0.02], [0.02, 0.1, 0.22], [232, 234, 244]);
    r(v, [0.0, 1.04, 0.24], [0.045, 0.22, 0.045], BLACK, [18.0, 0.0, 0.0]);
    b(v, [0.0, 1.3, 0.32], [0.07, 0.07, 0.09], plume);
    b(v, [0.0, 1.375, 0.31], [0.05, 0.012, 0.06], red);
    b(v, [0.0, 1.28, 0.48], [0.02, 0.02, 0.1], [236, 204, 96]);
    pair(v, [0.073, 1.31, 0.35], [0.004, 0.022, 0.022], BLACK);
    legs(v, [0.07, 0.32, 0.0], [0.02, 0.3, 0.02], grey, 1);
    feet(v, [0.07, 0.015, 0.04], [0.035, 0.015, 0.07], grey, 1, 0.62);
}

fn bee(v: &mut Vec<Raw>) {
    // Mitsubachi : un corps rond raye de jaune et de noir, deux ailes claires, des antennes, un dard.
    let (gold, brown, wing) = ([244, 196, 52], [86, 58, 36], [226, 240, 255]);
    b(v, [0.0, 0.3, 0.0], [0.22, 0.2, 0.3], gold);
    for z in [-0.14, 0.02] {
        b(v, [0.0, 0.3, z], [0.225, 0.205, 0.045], BLACK);
    }
    b(v, [0.0, 0.3, -0.31], [0.2, 0.18, 0.02], brown);
    b(v, [0.0, 0.27, -0.36], [0.02, 0.02, 0.05], [40, 34, 30]);
    eyes(v, 0.11, 0.33, 0.302, 0.055, [60, 40, 30]);
    pair_r(v, [0.07, 0.56, 0.3], [0.012, 0.09, 0.012], BLACK, [30.0, 0.0, 0.0]);
    pair_r(v, [0.16, 0.52, 0.0], [0.15, 0.008, 0.11], wing, [0.0, 0.0, 12.0]);
    legs(v, [0.1, 0.07, 0.05], [0.015, 0.07, 0.015], BLACK, 1);
}

fn oni(v: &mut Vec<Raw>) {
    // Oni : demon a la peau rouge, cornes, pagne en peau de tigre et massue cloutee.
    oni_body(v, [220, 62, 56], [246, 234, 204], [244, 190, 60], [255, 220, 70]);
}

fn suna_oni(v: &mut Vec<Raw>) {
    // Suna-oni : l'oni des dunes, la peau couleur de sable seche, les cornes brunies, un pagne de lin use et des
    // bandes de toile autour des bras et de la taille ; les yeux pales.
    let wrap = [232, 218, 184];
    let bands: &[([f32; 3], [f32; 3])] = &[([0.43, 1.36, 0.0], [0.115, 0.03, 0.125]), ([0.43, 1.18, 0.0], [0.115, 0.03, 0.125]), ([0.43, 1.0, 0.0], [0.115, 0.03, 0.125])];
    oni_body(v, [196, 152, 98], [132, 104, 76], [214, 196, 150], [250, 244, 210]);
    // Les bandes, avant la massue (qui reste en dernier).
    let club = v.split_off(v.len() - ONI_CLUB_PARTS);
    for (c, h) in bands {
        pair(v, *c, *h, wrap);
    }
    b(v, [0.0, 1.5, 0.0], [0.33, 0.035, 0.19], wrap);
    v.extend(club);
}

fn funayurei(v: &mut Vec<Raw>) {
    // Funayurei : le fantome d'un noye, la peau bleu-vert, le kimono blanc des morts noue d'une ceinture sombre et
    // pris d'algues, les longs cheveux mouilles, le bandeau triangulaire au front ; il tient sa louche hishaku.
    let (skin, kimono, obi, hair, weed, wood) = ([140, 186, 178], [226, 232, 234], [44, 62, 86], [22, 26, 34], [58, 112, 74], [128, 98, 70]);
    legs(v, [0.15, 0.36, 0.0], [0.13, 0.36, 0.14], kimono, 1);
    b(v, [0.0, 0.74, 0.0], [0.31, 0.1, 0.18], obi);
    b(v, [0.0, 1.22, 0.0], [0.32, 0.36, 0.18], kimono);
    // Le col croise, gauche sur droite.
    r(v, [0.04, 1.36, 0.182], [0.03, 0.22, 0.004], [196, 204, 208], [0.0, 0.0, -30.0]);
    r(v, [-0.04, 1.36, 0.184], [0.03, 0.22, 0.004], [196, 204, 208], [0.0, 0.0, 30.0]);
    // Les algues accrochees.
    b(v, [-0.2, 1.0, 0.184], [0.03, 0.14, 0.004], weed);
    b(v, [0.22, 1.3, 0.184], [0.025, 0.1, 0.004], weed);
    b(v, [0.1, 0.48, 0.145], [0.03, 0.12, 0.004], weed);
    b(v, [0.0, 1.82, 0.0], [0.26, 0.24, 0.24], skin);
    // Les cheveux : le dessus, les cotes, et une longue nappe dans le dos.
    b(v, [0.0, 2.05, -0.03], [0.28, 0.06, 0.27], hair);
    pair(v, [0.27, 1.8, -0.04], [0.03, 0.28, 0.2], hair);
    b(v, [0.0, 1.55, -0.25], [0.28, 0.5, 0.05], hair);
    pair(v, [0.17, 1.98, 0.245], [0.1, 0.06, 0.006], hair);
    // Le bandeau triangulaire.
    r(v, [0.0, 2.0, 0.25], [0.06, 0.06, 0.006], WHITE, [0.0, 0.0, 45.0]);
    eyes(v, 0.11, 1.84, 0.242, 0.058, [206, 244, 236]);
    b(v, [0.0, 1.68, 0.243], [0.07, 0.025, 0.005], [70, 96, 100]);
    pair(v, [0.43, 1.2, 0.0], [0.11, 0.36, 0.12], skin);
    pair(v, [0.43, 1.34, 0.0], [0.14, 0.24, 0.15], kimono);
    // La louche hishaku, tenue vers l'avant : le manche et son bol (les dernieres pieces, comme la massue de l'oni).
    r(v, [0.43, 0.98, 0.42], [0.03, 0.03, 0.42], wood, [-18.0, 0.0, 0.0]);
    let bowl = [0.43, 0.98 + 0.42 * 0.32 + 0.06, 0.84];
    r(v, bowl, [0.1, 0.02, 0.1], wood, [-18.0, 0.0, 0.0]);
    r(v, [bowl[0] - 0.09, bowl[1] + 0.06, bowl[2]], [0.015, 0.07, 0.1], wood, [-18.0, 0.0, 0.0]);
    r(v, [bowl[0] + 0.09, bowl[1] + 0.06, bowl[2]], [0.015, 0.07, 0.1], wood, [-18.0, 0.0, 0.0]);
}

/// Le corps d'un oni, a ses couleurs (peau, cornes, pagne, yeux) ; la massue en dernier (`ONI_CLUB_PARTS`).
fn oni_body(v: &mut Vec<Raw>, skin: Col, horn: Col, tiger: Col, eye: Col) {
    let wood = [112, 78, 56];
    legs(v, [0.15, 0.36, 0.0], [0.13, 0.36, 0.14], skin, 1);
    b(v, [0.0, 0.74, 0.0], [0.3, 0.14, 0.17], tiger);
    for x in [-0.18, 0.0, 0.18] {
        r(v, [x, 0.74, 0.172], [0.025, 0.12, 0.004], BLACK, [0.0, 0.0, 14.0]);
    }
    b(v, [0.0, 1.22, 0.0], [0.32, 0.36, 0.18], skin);
    b(v, [0.0, 1.82, 0.0], [0.26, 0.24, 0.24], skin);
    b(v, [0.0, 2.05, -0.03], [0.28, 0.06, 0.27], BLACK);
    b(v, [0.0, 1.84, -0.25], [0.28, 0.24, 0.05], BLACK);
    pair(v, [0.27, 1.9, -0.06], [0.03, 0.16, 0.2], BLACK);
    pair_r(v, [0.14, 2.2, 0.1], [0.045, 0.11, 0.045], horn, [10.0, 0.0, -14.0]);
    eyes(v, 0.11, 1.86, 0.242, 0.058, eye);
    pair_r(v, [0.11, 1.95, 0.246], [0.08, 0.02, 0.006], BLACK, [0.0, 0.0, 22.0]);
    b(v, [0.0, 1.68, 0.243], [0.13, 0.035, 0.005], [96, 20, 28]);
    pair(v, [0.085, 1.705, 0.249], [0.022, 0.04, 0.005], WHITE);
    pair(v, [0.43, 1.2, 0.0], [0.11, 0.36, 0.12], skin);
    // La massue, tenue vers l'avant.
    r(v, [0.43, 0.98, 0.42], [0.07, 0.07, 0.42], wood, [-18.0, 0.0, 0.0]);
    for z in [0.5, 0.68, 0.84] {
        r(v, [0.43, 0.98 + (z - 0.42) * 0.32 + 0.075, z], [0.025, 0.02, 0.025], [200, 204, 216], [-18.0, 0.0, 0.0]);
    }
}

fn samurai(v: &mut Vec<Raw>) {
    // Samourai squelette : armure laquee rouge, casque kabuto a cornes dorees, arc.
    samurai_body(v, [232, 230, 218], [180, 42, 52], [42, 48, 92], [252, 208, 72], [255, 60, 60]);
    samurai_bow(v, [140, 96, 60]);
}

/// Les champignons du doro-bushi : les dernieres pieces de son modele, qu'il perd quand on le tond.
pub const DORO_MUSHROOM_PARTS: usize = 6;

fn yuki_bushi(v: &mut Vec<Raw>) {
    // Yuki-bushi : le samourai des neiges, les os bleuis de givre, l'armure blanche et bleu glace, un manteau de
    // paille mino poudre de neige sur les epaules, des glacons au bord du casque, les yeux d'un bleu pale.
    let (frost, ice, deep, silver, straw, snow) = ([206, 222, 236], [224, 238, 248], [74, 104, 150], [196, 214, 232], [196, 178, 128], [246, 250, 255]);
    samurai_body(v, frost, ice, deep, silver, [120, 220, 255]);
    // Le mino : des brins de paille sur le dos et les epaules, la neige par-dessus.
    b(v, [0.0, 1.16, -0.15], [0.26, 0.3, 0.03], straw);
    pair(v, [0.25, 1.38, -0.02], [0.08, 0.05, 0.16], straw);
    b(v, [0.0, 1.44, -0.15], [0.26, 0.04, 0.035], snow);
    pair(v, [0.25, 1.44, -0.02], [0.08, 0.015, 0.16], snow);
    for x in [-0.18, -0.06, 0.06, 0.18] {
        b(v, [x, 0.86, -0.155], [0.02, 0.06, 0.02], straw);
    }
    // Les glacons au bord du casque.
    for x in [-0.18, -0.06, 0.06, 0.18] {
        b(v, [x, 1.78, 0.3], [0.015, 0.05, 0.015], [214, 240, 252]);
    }
    samurai_bow(v, [120, 110, 104]);
}

fn doro_bushi(v: &mut Vec<Raw>) {
    // Doro-bushi : le samourai des marais, les os verdis de vase, l'armure de mousse et de bois pourri, des algues
    // pendantes, les yeux verts ; des champignons poussent sur son casque (on les tond).
    let (moss_bone, moss, rot, copper, weed) = ([184, 196, 152], [74, 98, 58], [78, 62, 44], [166, 132, 76], [58, 112, 74]);
    samurai_body(v, moss_bone, moss, rot, copper, [150, 255, 120]);
    b(v, [-0.12, 1.0, 0.124], [0.025, 0.16, 0.004], weed);
    b(v, [0.15, 1.18, 0.124], [0.02, 0.1, 0.004], weed);
    pair(v, [0.32, 1.12, 0.06], [0.02, 0.12, 0.004], weed);
    b(v, [0.0, 1.62, -0.225], [0.12, 0.12, 0.006], weed);
    samurai_bow(v, [96, 82, 52]);
    // Les champignons (DORO_MUSHROOM_PARTS) : un beni-tengu-take rouge a pois et un shiitake brun.
    b(v, [-0.12, 2.0, 0.04], [0.02, 0.05, 0.02], [236, 228, 208]);
    b(v, [-0.12, 2.07, 0.04], [0.07, 0.03, 0.07], [214, 44, 40]);
    b(v, [-0.1, 2.1, 0.06], [0.015, 0.004, 0.015], WHITE);
    b(v, [0.14, 1.98, -0.08], [0.02, 0.04, 0.02], [228, 214, 186]);
    b(v, [0.14, 2.04, -0.08], [0.06, 0.025, 0.06], [140, 96, 60]);
    b(v, [0.09, 2.0, 0.2], [0.012, 0.03, 0.012], [214, 44, 40]);
}

fn kare_bushi(v: &mut Vec<Raw>) {
    // Kare-bushi : le samourai desseche des dunes, les os jaunis de soleil, l'armure ocre passee, un voile de toile
    // sur la nuque et le bas du visage, des bandes sur les bras ; les yeux d'ambre.
    let (dry, ochre, dusk, bronze, cloth) = ([228, 208, 162], [178, 128, 72], [118, 88, 58], [196, 150, 84], [222, 206, 170]);
    samurai_body(v, dry, ochre, dusk, bronze, [255, 176, 60]);
    b(v, [0.0, 1.6, -0.225], [0.22, 0.14, 0.01], cloth);
    b(v, [0.0, 1.54, 0.226], [0.2, 0.06, 0.005], cloth);
    pair(v, [0.32, 0.9, 0.0], [0.055, 0.025, 0.055], cloth);
    pair(v, [0.32, 1.06, 0.0], [0.055, 0.025, 0.055], cloth);
    samurai_bow(v, [150, 112, 70]);
}

/// G23 : les pieces de l'arc des samourais (cachees quand ils tiennent une autre arme).
pub const SAMURAI_BOW_PARTS: usize = 2;

/// L'arc des samourais, les dernieres pieces avant leurs ornements.
fn samurai_bow(v: &mut Vec<Raw>, wood: Col) {
    b(v, [0.34, 1.02, 0.2], [0.02, 0.42, 0.02], wood);
    b(v, [0.34, 1.02, 0.14], [0.005, 0.4, 0.005], WHITE);
}

/// Le corps d'un samourai squelette, a ses couleurs (os, armure, sous-vetement et casque, ornements, yeux).
fn samurai_body(v: &mut Vec<Raw>, bone: Col, armor: Col, navy: Col, gold: Col, eye: Col) {
    legs(v, [0.1, 0.36, 0.0], [0.06, 0.36, 0.06], bone, 1);
    b(v, [0.0, 0.8, 0.0], [0.24, 0.1, 0.13], armor);
    b(v, [0.0, 1.12, 0.0], [0.22, 0.26, 0.12], armor);
    for y in [1.0, 1.14, 1.28] {
        b(v, [0.0, y, 0.122], [0.2, 0.018, 0.004], gold);
    }
    pair(v, [0.32, 1.3, 0.0], [0.09, 0.1, 0.13], navy);
    pair(v, [0.32, 0.98, 0.0], [0.05, 0.24, 0.05], bone);
    b(v, [0.0, 1.66, 0.0], [0.22, 0.2, 0.22], bone);
    pair(v, [0.09, 1.69, 0.222], [0.058, 0.058, 0.005], BLACK);
    pair(v, [0.09, 1.69, 0.228], [0.022, 0.022, 0.004], eye);
    b(v, [0.0, 1.6, 0.222], [0.025, 0.03, 0.005], BLACK);
    b(v, [0.0, 1.52, 0.222], [0.11, 0.03, 0.005], [196, 194, 184]);
    for x in [-0.055, 0.0, 0.055] {
        b(v, [x, 1.52, 0.227], [0.005, 0.03, 0.003], BLACK);
    }
    b(v, [0.0, 1.9, 0.0], [0.25, 0.08, 0.25], navy);
    r(v, [0.0, 1.85, 0.28], [0.24, 0.015, 0.08], navy, [22.0, 0.0, 0.0]);
    r(v, [0.0, 1.72, -0.27], [0.26, 0.13, 0.03], navy, [-16.0, 0.0, 0.0]);
    pair_r(v, [0.28, 1.76, -0.02], [0.03, 0.1, 0.2], navy, [0.0, 0.0, -14.0]);
    pair_r(v, [0.13, 2.1, 0.2], [0.03, 0.15, 0.015], gold, [0.0, 0.0, -26.0]);
    b(v, [0.0, 1.99, 0.24], [0.04, 0.04, 0.015], gold);
}

fn tsuchigumo(v: &mut Vec<Raw>) {
    // Tsuchigumo : araignee yokai a l'abdomen raye et au visage de demon.
    let (dark, head, stripe) = ([64, 46, 60], [96, 68, 84], [244, 150, 50]);
    b(v, [0.0, 0.46, -0.3], [0.42, 0.3, 0.45], dark);
    for z in [-0.58, -0.36, -0.14] {
        b(v, [0.0, 0.763, z], [0.42, 0.004, 0.06], stripe);
    }
    b(v, [0.0, 0.4, 0.36], [0.28, 0.22, 0.22], head);
    eyes(v, 0.12, 0.47, 0.582, 0.06, [255, 60, 60]);
    pair(v, [0.22, 0.34, 0.582], [0.03, 0.03, 0.005], [255, 60, 60]);
    pair_r(v, [0.12, 0.57, 0.586], [0.08, 0.018, 0.006], BLACK, [0.0, 0.0, 20.0]);
    pair(v, [0.08, 0.23, 0.57], [0.03, 0.07, 0.03], WHITE);
    for (k, z) in [-0.32, -0.12, 0.08, 0.28].into_iter().enumerate() {
        let phase = if k % 2 == 0 { 1 } else { -1 };
        // Chaque patte : une cuisse qui monte, un tibia qui redescend.
        for (x, leg) in [(1.0, phase), (-1.0, -phase)] {
            let hip = Vec3::new(0.38 * x, 0.42, z);
            v.push(Raw { c: Vec3::new(0.62 * x, 0.52, z), h: Vec3::new(0.26, 0.04, 0.04), color: BLACK, rot: Vec3::new(0.0, 0.0, 24.0 * x), pivot: hip, leg });
            v.push(Raw { c: Vec3::new(0.9 * x, 0.3, z), h: Vec3::new(0.04, 0.3, 0.04), color: BLACK, rot: Vec3::new(0.0, 0.0, -12.0 * x), pivot: hip, leg });
        }
    }
}

fn yamauba(v: &mut Vec<Raw>) {
    // Yamauba : la vieille sorciere des montagnes, voutee, la peau grise et ridee, une criniere blanche hirsute qui
    // tombe jusqu'aux reins, le kimono sombre et dechire, une ceinture de corde, une gourde de remede a la taille, un
    // grand nez et des crocs.
    let (skin, hair, robe, rope, gourd, dark) = ([206, 196, 184], [236, 232, 226], [72, 50, 66], [168, 140, 92], [214, 170, 70], [40, 30, 36]);
    legs(v, [0.11, 0.36, 0.0], [0.09, 0.36, 0.1], robe, 1);
    b(v, [0.0, 0.76, 0.0], [0.27, 0.05, 0.15], rope);
    r(v, [0.0, 1.12, -0.03], [0.26, 0.32, 0.15], robe, [8.0, 0.0, 0.0]);
    // Les dechirures du bas.
    for x in [-0.18, 0.02, 0.2] {
        b(v, [x, 0.66, 0.152], [0.05, 0.05, 0.004], dark);
    }
    b(v, [0.24, 0.68, 0.17], [0.07, 0.09, 0.06], gourd);
    b(v, [0.24, 0.79, 0.17], [0.03, 0.03, 0.03], [140, 100, 50]);
    b(v, [0.0, 1.68, 0.05], [0.22, 0.22, 0.22], skin);
    // La criniere : le dessus, les cotes, et sa longue nappe dans le dos.
    b(v, [0.0, 1.92, 0.04], [0.26, 0.06, 0.26], hair);
    pair(v, [0.25, 1.68, 0.02], [0.05, 0.26, 0.22], hair);
    b(v, [0.0, 1.3, -0.24], [0.27, 0.6, 0.06], hair);
    pair(v, [0.12, 1.84, 0.27], [0.08, 0.05, 0.006], hair);
    eyes(v, 0.08, 1.72, 0.272, 0.05, [250, 196, 40]);
    pair_r(v, [0.08, 1.79, 0.274], [0.06, 0.012, 0.004], dark, [0.0, 0.0, 14.0]);
    b(v, [0.0, 1.64, 0.3], [0.035, 0.06, 0.04], [190, 172, 160]);
    b(v, [0.0, 1.55, 0.272], [0.08, 0.02, 0.004], dark);
    pair(v, [0.04, 1.53, 0.274], [0.012, 0.025, 0.004], WHITE);
    pair(v, [0.38, 1.1, 0.04], [0.09, 0.32, 0.1], robe);
    pair(v, [0.38, 0.74, 0.06], [0.07, 0.06, 0.07], skin);
}

fn nuppeppo(v: &mut Vec<Raw>) {
    // Nuppeppo : un amas de chair rose pale, plisse de bourrelets, deux yeux ensommeilles et une bouche molle, de
    // petits moignons de bras ; a sa taille 1 (0,52 de cote), le jeu l'agrandit selon sa taille.
    let (flesh, fold, pale, dark) = ([236, 196, 180], [214, 164, 150], [248, 222, 210], [96, 54, 52]);
    b(v, [0.0, 0.22, 0.0], [0.26, 0.22, 0.25], flesh);
    b(v, [0.0, 0.47, -0.02], [0.2, 0.05, 0.2], pale);
    b(v, [-0.06, 0.53, -0.04], [0.11, 0.03, 0.11], flesh);
    for (y, w) in [(0.12, 0.262), (0.3, 0.262)] {
        b(v, [0.0, y, 0.0], [w, 0.012, 0.252], fold);
    }
    pair(v, [0.1, 0.33, 0.251], [0.045, 0.012, 0.004], dark);
    pair(v, [0.1, 0.35, 0.252], [0.05, 0.006, 0.004], fold);
    b(v, [0.0, 0.22, 0.251], [0.06, 0.025, 0.004], dark);
    b(v, [0.0, 0.2, 0.253], [0.035, 0.01, 0.003], [200, 110, 110]);
    pair(v, [0.28, 0.2, 0.06], [0.04, 0.06, 0.05], flesh);
    pair(v, [0.14, 0.02, 0.1], [0.06, 0.02, 0.06], fold);
}

fn yogan_nuppe(v: &mut Vec<Raw>) {
    // Yogan-nuppeppo : un amas de lave figee, croute noire fendue de braise orange, un coeur de feu qui luit entre ses
    // bourrelets, deux yeux jaunes en amande et une bouche qui rougeoie ; a sa taille 1 (0,52 de cote), le jeu
    // l'agrandit selon sa taille.
    let (crust, crack, glow, core) = ([46, 30, 34], [214, 82, 26], [255, 170, 48], [255, 214, 96]);
    b(v, [0.0, 0.26, 0.0], [0.26, 0.26, 0.26], crust);
    // Le coeur de feu, visible entre les plaques de la croute.
    b(v, [0.0, 0.26, 0.0], [0.2, 0.2, 0.2], core);
    for (y, w) in [(0.1, 0.262), (0.24, 0.263), (0.38, 0.262)] {
        b(v, [0.0, y, 0.0], [w, 0.014, w], crack);
    }
    pair(v, [0.262, 0.32, 0.08], [0.003, 0.1, 0.02], crack);
    pair(v, [0.09, 0.12, 0.262], [0.02, 0.06, 0.003], crack);
    b(v, [-0.07, 0.522, 0.04], [0.12, 0.004, 0.02], crack);
    b(v, [0.08, 0.522, -0.08], [0.02, 0.004, 0.1], crack);
    // Les yeux en amande, la bouche qui rougeoie.
    pair_r(v, [0.1, 0.33, 0.262], [0.055, 0.022, 0.004], glow, [0.0, 0.0, 12.0]);
    pair(v, [0.1, 0.33, 0.266], [0.018, 0.016, 0.003], [60, 16, 8]);
    b(v, [0.0, 0.19, 0.262], [0.08, 0.03, 0.004], [120, 24, 16]);
    b(v, [0.0, 0.185, 0.265], [0.05, 0.014, 0.003], glow);
    // Les petites flammes de sa crete.
    for (x, z, h) in [(-0.12f32, 0.06f32, 0.05f32), (0.04, -0.1, 0.07), (0.15, 0.12, 0.04)] {
        b(v, [x, 0.52 + h, z], [0.03, h, 0.03], glow);
    }
}

fn gashadokuro(v: &mut Vec<Raw>) {
    // Gashadokuro : le grand squelette des charniers, haut de 2,4 blocs, aux os noircis de suie, un lambeau de kimono
    // de deuil sur les hanches, une corde shimenawa effilochee en bandouliere ; son crane aux orbites rouges, sa
    // machoire qui claque ; il tient son katana a deux pas de lui.
    let (bone, dark, rag, rope, eye) = ([62, 60, 64], [36, 34, 40], [92, 84, 98], [176, 150, 98], [255, 52, 40]);
    // Les jambes d'os et leurs genoux.
    legs(v, [0.12, 0.5, 0.0], [0.065, 0.5, 0.065], bone, 1);
    legs(v, [0.12, 0.55, 0.0], [0.085, 0.05, 0.085], dark, 1);
    // Le bassin, le lambeau de kimono.
    b(v, [0.0, 1.04, 0.0], [0.24, 0.08, 0.14], bone);
    b(v, [0.0, 0.92, 0.0], [0.26, 0.14, 0.16], rag);
    b(v, [0.08, 0.72, 0.162], [0.12, 0.08, 0.004], rag);
    // L'echine et les cotes.
    b(v, [0.0, 1.38, -0.06], [0.05, 0.28, 0.05], bone);
    for k in 0..4 {
        b(v, [0.0, 1.62 - 0.1 * k as f32, 0.02], [0.24 - 0.02 * k as f32, 0.025, 0.13], bone);
    }
    b(v, [0.0, 1.72, 0.0], [0.3, 0.05, 0.14], bone);
    // La shimenawa en bandouliere.
    r(v, [0.0, 1.42, 0.15], [0.03, 0.34, 0.02], rope, [0.0, 0.0, 38.0]);
    r(v, [0.0, 1.42, -0.15], [0.03, 0.34, 0.02], rope, [0.0, 0.0, -38.0]);
    for (x, y) in [(-0.1f32, 1.5f32), (0.1, 1.34)] {
        b(v, [x, y - 0.08, 0.17], [0.025, 0.07, 0.004], WHITE);
    }
    // Les bras d'os.
    legs(v, [0.36, 1.32, 0.0], [0.055, 0.38, 0.055], bone, -1);
    legs(v, [0.36, 1.3, 0.0], [0.07, 0.04, 0.07], dark, -1);
    // Le crane, les orbites rouges, la machoire.
    b(v, [0.0, 2.08, 0.0], [0.23, 0.2, 0.23], bone);
    b(v, [0.0, 1.86, 0.03], [0.17, 0.05, 0.18], bone);
    pair(v, [0.09, 2.1, 0.232], [0.065, 0.06, 0.005], BLACK);
    pair(v, [0.09, 2.1, 0.238], [0.026, 0.026, 0.004], eye);
    b(v, [0.0, 2.0, 0.232], [0.03, 0.035, 0.005], BLACK);
    for x in [-0.1f32, -0.05, 0.0, 0.05, 0.1] {
        b(v, [x, 1.9, 0.212], [0.016, 0.025, 0.004], [212, 206, 196]);
    }
    // Les fissures du crane.
    r(v, [0.08, 2.24, 0.232], [0.01, 0.06, 0.004], dark, [0.0, 0.0, 30.0]);
    b(v, [0.0, 2.282, -0.04], [0.12, 0.004, 0.012], dark);
}

fn jorogumo(v: &mut Vec<Raw>) {
    // Jorogumo : la petite araignee des galeries, au long abdomen jaune barre de bleu nuit, une tache rouge au bout,
    // la tete noire aux yeux rouges, de longues pattes fines baguees de jaune.
    let (gold, night, head, red) = ([236, 196, 52], [40, 52, 80], [36, 34, 40], [214, 52, 44]);
    b(v, [0.0, 0.3, -0.16], [0.15, 0.12, 0.24], gold);
    for z in [-0.3, -0.18, -0.06] {
        b(v, [0.0, 0.423, z], [0.152, 0.004, 0.03], night);
        pair(v, [0.152, 0.3, z], [0.003, 0.1, 0.03], night);
    }
    b(v, [0.0, 0.28, -0.402], [0.05, 0.04, 0.004], red);
    b(v, [0.0, 0.24, 0.15], [0.11, 0.08, 0.1], head);
    eyes(v, 0.045, 0.27, 0.252, 0.022, [255, 70, 60]);
    pair(v, [0.03, 0.17, 0.24], [0.014, 0.03, 0.014], [120, 40, 40]);
    for (k, z) in [-0.06, 0.04, 0.14, 0.24].into_iter().enumerate() {
        let phase = if k % 2 == 0 { 1 } else { -1 };
        for (x, leg) in [(1.0, phase), (-1.0, -phase)] {
            let hip = Vec3::new(0.1 * x, 0.26, z);
            v.push(Raw { c: Vec3::new(0.25 * x, 0.32, z), h: Vec3::new(0.15, 0.016, 0.016), color: head, rot: Vec3::new(0.0, 0.0, 26.0 * x), pivot: hip, leg });
            v.push(Raw { c: Vec3::new(0.4 * x, 0.36, z), h: Vec3::new(0.02, 0.006, 0.018), color: gold, rot: Vec3::new(0.0, 0.0, 26.0 * x), pivot: hip, leg });
            v.push(Raw { c: Vec3::new(0.44 * x, 0.17, z), h: Vec3::new(0.016, 0.17, 0.016), color: head, rot: Vec3::new(0.0, 0.0, -10.0 * x), pivot: hip, leg });
        }
    }
}

/// La tama-mushi, le scarabee-joyau : un petit dos bombe aux elytres vert d'eau et pourpre qui chatoient, deux
/// bandes d'or le long du dos, une tete sombre, deux antennes, six pattes noires.
fn tama_mushi(v: &mut Vec<Raw>) {
    let (green, purple, gold, dark) = ([40, 150, 110], [120, 60, 170], [236, 200, 90], [24, 20, 34]);
    b(v, [0.0, 0.1, -0.02], [0.13, 0.07, 0.2], green);
    pair(v, [0.07, 0.15, -0.04], [0.06, 0.03, 0.18], purple);
    pair(v, [0.035, 0.172, -0.04], [0.012, 0.012, 0.17], gold);
    b(v, [0.0, 0.18, -0.04], [0.008, 0.006, 0.17], dark);
    b(v, [0.0, 0.09, 0.2], [0.08, 0.055, 0.05], dark);
    eyes(v, 0.045, 0.11, 0.25, 0.012, purple);
    pair_r(v, [0.03, 0.14, 0.28], [0.006, 0.006, 0.06], dark, [-30.0, 0.0, 0.0]);
    for (k, z) in [0.1f32, -0.02, -0.14].into_iter().enumerate() {
        let phase = if k % 2 == 0 { 1 } else { -1 };
        for (x, leg) in [(1.0f32, phase), (-1.0, -phase)] {
            let hip = Vec3::new(0.11 * x, 0.06, z);
            v.push(Raw { c: Vec3::new(0.16 * x, 0.03, z), h: Vec3::new(0.04, 0.025, 0.01), color: dark, rot: Vec3::ZERO, pivot: hip, leg });
        }
    }
}

/// Les douze aretes d'un cube de centre `c` et de demi-cote `h`, epaisses de `t`, inclinees de `rot` autour de son
/// centre.
fn cube_frame(v: &mut Vec<Raw>, c: [f32; 3], h: f32, t: f32, color: Col, rot: [f32; 3]) {
    let c = Vec3::from(c);
    for axis in 0..3 {
        let (a1, a2) = ((axis + 1) % 3, (axis + 2) % 3);
        for (s1, s2) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let (mut off, mut half) = ([0.0f32; 3], [t; 3]);
            half[axis] = h + t;
            off[a1] = s1 * h;
            off[a2] = s2 * h;
            v.push(Raw { c: c + Vec3::from(off), h: Vec3::from(half), color, rot: Vec3::from(rot), pivot: c, leg: 0 });
        }
    }
}

/// Le cristal reiseki : sur son socle de roche-mere, deux cadres de verre penches l'un dans l'autre autour d'une
/// pierre d'ame violette, comme le cristal de l'End.
fn reiseki(v: &mut Vec<Raw>) {
    let (rock, top, glass, inner, core) = ([46, 42, 52], [92, 84, 104], [226, 214, 255], [196, 170, 250], [190, 90, 240]);
    b(v, [0.0, 0.12, 0.0], [0.4, 0.12, 0.4], rock);
    b(v, [0.0, 0.25, 0.0], [0.36, 0.02, 0.36], top);
    cube_frame(v, [0.0, 1.25, 0.0], 0.42, 0.03, glass, [35.0, 45.0, 0.0]);
    cube_frame(v, [0.0, 1.25, 0.0], 0.3, 0.025, inner, [0.0, 45.0, 35.0]);
    r(v, [0.0, 1.25, 0.0], [0.17, 0.17, 0.17], core, [45.0, 45.0, 0.0]);
}

/// La teinte naturelle de la coquille de la sazae-oni : un mauve de nacre, celui des iles de Takamagahara.
pub const SAZAE_NATURAL: Col = [152, 104, 172];

/// La tete de la sazae-oni, tapie dans sa coquille : un visage pale d'oni aux yeux rouges, deux petites cornes, une
/// collerette de chair nacree.
fn sazae_head(v: &mut Vec<Raw>) {
    let (skin, flesh, horn, mark) = ([236, 226, 196], [212, 172, 196], [250, 240, 214], [200, 56, 70]);
    b(v, [0.0, 0.3, 0.0], [0.3, 0.06, 0.3], flesh);
    b(v, [0.0, 0.5, 0.04], [0.17, 0.17, 0.17], skin);
    eyes(v, 0.07, 0.53, 0.214, 0.035, mark);
    b(v, [0.0, 0.42, 0.214], [0.06, 0.012, 0.004], mark);
    pair_r(v, [0.09, 0.71, 0.04], [0.025, 0.06, 0.025], horn, [0.0, 0.0, -18.0]);
}

/// Le nombre de pieces de la tete, en tete du modele : le client dessine la coquille lui-meme (`sazae_shell`).
pub fn sazae_head_parts() -> usize {
    let mut v = Vec::new();
    sazae_head(&mut v);
    v.len()
}

/// La coquille de la sazae-oni : (centre, demi-tailles, nuance, couvercle ?). Le socle d'un bloc de large ; le
/// couvercle qui l'enveloppe, cerne d'epines comme la sazae (la coquille turban) et coiffe de sa spirale.
pub fn sazae_shell() -> Vec<([f32; 3], [f32; 3], f32, bool)> {
    let mut v = vec![([0.0, 0.25, 0.0], [0.47, 0.25, 0.47], 0.82, false), ([0.0, 0.625, 0.0], [0.5, 0.375, 0.5], 1.0, true)];
    // Les epines, trois par face, au bas du couvercle.
    for k in [-0.3f32, 0.0, 0.3] {
        for (c, h) in [([0.53, 0.36, k], [0.05, 0.05, 0.05]), ([-0.53, 0.36, -k], [0.05, 0.05, 0.05]), ([k, 0.36, 0.53], [0.05, 0.05, 0.05]), ([-k, 0.36, -0.53], [0.05, 0.05, 0.05])] {
            v.push((c, h, 0.72, true));
        }
    }
    // Les bourrelets de la spirale, de plus en plus petits jusqu'a la pointe.
    v.push(([0.0, 1.03, 0.0], [0.3, 0.03, 0.3], 1.12, true));
    v.push(([0.04, 1.08, 0.04], [0.18, 0.03, 0.18], 0.9, true));
    v.push(([0.06, 1.13, 0.06], [0.08, 0.03, 0.08], 1.2, true));
    // Un liseré clair au bord du couvercle.
    v.push(([0.0, 0.27, 0.0], [0.505, 0.02, 0.505], 1.25, true));
    v
}

/// La sazae-oni : sa tete, puis sa coquille fermee, a sa teinte naturelle.
/// Orochi : un serpent-dragon d'ecailles noires et violettes, au ventre cramoisi, qui se dresse sur sa queue lovee ;
/// un joug d'ecailles porte ses trois tetes cornues aux yeux rouges, celle du milieu plus haute (les tetes du serveur :
/// au milieu a 3 blocs, de part et d'autre a 1,3 bloc et 2,2 de haut).
fn orochi(v: &mut Vec<Raw>) {
    let (scale, dark, belly, horn, eye) = ([52, 42, 68], [30, 24, 40], [150, 36, 52], [226, 214, 190], [255, 64, 40]);
    // La queue lovee, ses anneaux qui montent.
    for (k, (x, z)) in [(0.0f32, -0.35f32), (0.4, 0.1), (0.0, 0.45), (-0.4, 0.1)].into_iter().enumerate() {
        let y = 0.25 + k as f32 * 0.22;
        b(v, [x, y, z], [0.34 - k as f32 * 0.03, 0.14, 0.34 - k as f32 * 0.03], if k % 2 == 0 { scale } else { dark });
    }
    b(v, [0.0, 0.1, 0.0], [0.5, 0.1, 0.5], dark);
    // Le corps dresse, le ventre de plaques cramoisies, l'echine d'ecailles.
    b(v, [0.0, 1.45, 0.0], [0.32, 0.55, 0.28], scale);
    for y in [1.05f32, 1.3, 1.55, 1.8] {
        b(v, [0.0, y, 0.27], [0.24, 0.08, 0.04], belly);
    }
    for y in [1.1f32, 1.45, 1.8] {
        b(v, [0.0, y, -0.3], [0.06, 0.1, 0.06], horn);
    }
    // Le joug qui porte les tetes, et les trois cous.
    b(v, [0.0, 2.05, 0.0], [1.45, 0.16, 0.22], scale);
    b(v, [0.0, 2.05, 0.2], [1.3, 0.1, 0.04], belly);
    b(v, [0.0, 2.45, 0.0], [0.17, 0.32, 0.17], dark);
    // Les trois tetes : crane, museau, cornes, yeux, crocs.
    for (x, y, s) in [(0.0f32, 3.0f32, 1.0f32), (1.3, 2.25, 0.85), (-1.3, 2.25, 0.85)] {
        b(v, [x, y, 0.05], [0.3 * s, 0.24 * s, 0.32 * s], scale);
        b(v, [x, y - 0.06 * s, 0.5 * s], [0.2 * s, 0.13 * s, 0.2 * s], dark);
        b(v, [x, y - 0.18 * s, 0.48 * s], [0.18 * s, 0.03 * s, 0.18 * s], belly);
        for side in [-1.0f32, 1.0] {
            b(v, [x + side * 0.16 * s, y + 0.08 * s, 0.37 * s], [0.06 * s, 0.05 * s, 0.01], eye);
            r(v, [x + side * 0.2 * s, y + 0.3 * s, -0.2 * s], [0.04 * s, 0.04 * s, 0.22 * s], horn, [-35.0, 0.0, 0.0]);
            b(v, [x + side * 0.12 * s, y - 0.24 * s, 0.62 * s], [0.025 * s, 0.05 * s, 0.025 * s], WHITE);
        }
    }
}

fn kuraoni(v: &mut Vec<Raw>) {
    // Kuraoni : l'oni aveugle des abimes, haut de trois metres ; une peau d'encre bleu-noir, sans yeux ; sur son crane,
    // deux grandes cornes-oreilles qui luisent de cyan ; dans sa poitrine ouverte, des ames prisonnieres qui brillent ;
    // de longs bras lourds aux griffes d'os, des pieds larges.
    let (ink, deep, rib, glow, soul, bone) = ([26, 52, 60], [12, 28, 34], [44, 80, 88], [70, 236, 240], [190, 252, 255], [210, 200, 176]);
    legs(v, [0.22, 0.62, 0.0], [0.14, 0.6, 0.15], ink, 1);
    feet(v, [0.22, 0.05, 0.05], [0.17, 0.05, 0.2], deep, 1, 1.22);
    // Le torse massif, la poitrine ouverte ou luisent les ames, les cotes d'os sombre.
    b(v, [0.0, 1.78, 0.0], [0.46, 0.56, 0.3], ink);
    b(v, [0.0, 1.3, 0.0], [0.38, 0.1, 0.26], deep);
    b(v, [0.0, 1.86, 0.302], [0.26, 0.28, 0.004], deep);
    for (x, y) in [(-0.12f32, 1.95f32), (0.1, 1.78), (-0.04, 1.66), (0.14, 2.02)] {
        b(v, [x, y, 0.306], [0.045, 0.045, 0.004], soul);
    }
    for y in [1.68f32, 1.84, 2.0] {
        pair(v, [0.17, y, 0.31], [0.09, 0.018, 0.006], rib);
    }
    // Les longs bras qui pendent, les griffes d'os.
    legs(v, [0.58, 1.62, 0.0], [0.12, 0.64, 0.13], ink, -1);
    feet(v, [0.58, 0.95, 0.06], [0.1, 0.05, 0.1], bone, -1, 2.26);
    // La tete sans yeux : une bouche fendue, des crocs ; les cornes-oreilles qui luisent, deux petites cornes d'os.
    b(v, [0.0, 2.62, 0.0], [0.3, 0.28, 0.27], ink);
    b(v, [0.0, 2.48, 0.272], [0.2, 0.03, 0.004], BLACK);
    pair(v, [0.1, 2.44, 0.274], [0.02, 0.035, 0.004], bone);
    pair_r(v, [0.36, 2.78, 0.0], [0.26, 0.05, 0.03], glow, [0.0, 0.0, 28.0]);
    pair_r(v, [0.52, 2.9, 0.0], [0.08, 0.04, 0.035], deep, [0.0, 0.0, 28.0]);
    pair_r(v, [0.12, 2.94, 0.06], [0.03, 0.08, 0.03], bone, [0.0, 0.0, -15.0]);
}

fn sazae_oni(v: &mut Vec<Raw>) {
    sazae_head(v);
    for (c, h, shade, _) in sazae_shell() {
        b(v, c, h, SAZAE_NATURAL.map(|x| (x as f32 * shade).min(255.0) as u8));
    }
}

fn ishi_mushi(v: &mut Vec<Raw>) {
    // Ishi-mushi : un ver de pierre gris en anneaux, du plus gros au milieu au plus fin a la queue, des plaques sombres
    // entre les anneaux, un reflet bleu pale sur le dos, deux petites antennes et de petits yeux noirs.
    let (stone, plate, light, dark) = ([142, 142, 152], [96, 96, 108], [200, 206, 222], [40, 40, 52]);
    let rings: [([f32; 3], [f32; 3]); 6] = [
        ([0.0, 0.09, 0.27], [0.08, 0.07, 0.06]),
        ([0.0, 0.12, 0.16], [0.12, 0.11, 0.055]),
        ([0.0, 0.13, 0.04], [0.14, 0.12, 0.065]),
        ([0.0, 0.11, -0.09], [0.12, 0.1, 0.065]),
        ([0.0, 0.08, -0.21], [0.09, 0.075, 0.055]),
        ([0.0, 0.05, -0.31], [0.06, 0.045, 0.045]),
    ];
    for (k, (c, h)) in rings.into_iter().enumerate() {
        b(v, c, h, stone);
        if (1..5).contains(&k) {
            b(v, [c[0], c[1] + h[1] - 0.005, c[2] - h[2]], [h[0] * 0.9, 0.012, 0.012], plate);
        }
    }
    b(v, [0.0, 0.253, 0.04], [0.06, 0.004, 0.035], light);
    b(v, [0.0, 0.233, 0.16], [0.04, 0.004, 0.025], light);
    pair(v, [0.05, 0.04, -0.37], [0.03, 0.01, 0.03], plate);
    eyes(v, 0.04, 0.11, 0.332, 0.014, dark);
    pair_r(v, [0.035, 0.17, 0.34], [0.008, 0.008, 0.06], dark, [-35.0, 0.0, 0.0]);
    for (k, z) in [0.16f32, 0.04, -0.09].into_iter().enumerate() {
        let phase = if k % 2 == 0 { 1 } else { -1 };
        for (x, leg) in [(1.0f32, phase), (-1.0, -phase)] {
            let hip = Vec3::new(0.1 * x, 0.06, z);
            v.push(Raw { c: Vec3::new(0.15 * x, 0.03, z), h: Vec3::new(0.035, 0.03, 0.012), color: plate, rot: Vec3::ZERO, pivot: hip, leg });
        }
    }
}

fn makura_gaeshi(v: &mut Vec<Raw>) {
    // Makura-gaeshi : un makura (l'oreiller en boite) bleu nuit ceint d'une bande de toile, qui vole sur deux ailes de
    // drap de futon dechirees ; une traine de drap derriere, et devant un visage espiegle aux yeux verts qui luisent.
    let (night, band, cloth, worn, glow) = ([58, 64, 124], [238, 228, 198], [156, 166, 206], [118, 126, 172], [128, 255, 150]);
    b(v, [0.0, 0.25, 0.04], [0.22, 0.12, 0.3], night);
    b(v, [0.0, 0.25, 0.04], [0.226, 0.126, 0.06], band);
    b(v, [0.0, 0.373, 0.04], [0.16, 0.004, 0.24], [84, 92, 158]);
    pair_r(v, [0.48, 0.3, 0.0], [0.27, 0.014, 0.22], cloth, [0.0, 0.0, 8.0]);
    pair_r(v, [0.84, 0.35, -0.04], [0.11, 0.012, 0.16], worn, [0.0, 0.0, 16.0]);
    pair(v, [0.93, 0.36, -0.19], [0.04, 0.01, 0.05], worn);
    pair(v, [0.7, 0.33, -0.21], [0.05, 0.01, 0.04], cloth);
    r(v, [0.0, 0.28, -0.4], [0.11, 0.012, 0.13], cloth, [10.0, 0.0, 0.0]);
    b(v, [0.0, 0.25, -0.56], [0.05, 0.01, 0.05], worn);
    eyes(v, 0.09, 0.3, 0.342, 0.034, glow);
    b(v, [0.0, 0.19, 0.342], [0.11, 0.018, 0.004], [36, 18, 40]);
    pair(v, [0.05, 0.2, 0.346], [0.015, 0.012, 0.003], WHITE);
}

fn tsukimono(v: &mut Vec<Raw>) {
    // Tsukimono : le villageois possede, la peau blafarde et verdatre, le kimono indigo dechire et tache, le chapeau de
    // paille creve ; une ofuda (le papier d'exorcisme) collee au front, les yeux rouges qui luisent.
    let (skin, indigo, rag, obi, straw, hair) = ([150, 188, 140], [40, 52, 88], [30, 38, 64], [120, 58, 52], [176, 152, 98], [30, 30, 34]);
    legs(v, [0.12, 0.4, 0.0], [0.12, 0.34, 0.13], indigo, 1);
    feet(v, [0.12, 0.05, 0.03], [0.12, 0.05, 0.16], skin, 1, 0.74);
    b(v, [0.0, 1.08, 0.0], [0.26, 0.34, 0.15], indigo);
    b(v, [0.0, 0.84, 0.0], [0.265, 0.06, 0.155], obi);
    // Les accrocs : des lambeaux qui pendent, une dechirure sur le ventre.
    b(v, [0.0, 1.0, 0.152], [0.08, 0.06, 0.005], skin);
    pair(v, [0.2, 0.7, 0.1], [0.04, 0.08, 0.02], rag);
    b(v, [-0.05, 0.68, -0.13], [0.06, 0.1, 0.02], rag);
    legs(v, [0.37, 1.12, 0.0], [0.1, 0.3, 0.11], indigo, -1);
    feet(v, [0.37, 0.78, 0.0], [0.08, 0.06, 0.09], skin, -1, 1.42);
    b(v, [0.0, 1.7, 0.0], [0.21, 0.22, 0.21], skin);
    eyes(v, 0.095, 1.73, 0.212, 0.045, [255, 70, 60]);
    b(v, [0.0, 1.59, 0.212], [0.09, 0.015, 0.004], [60, 30, 36]);
    b(v, [0.0, 1.8, -0.12], [0.22, 0.14, 0.1], hair);
    // L'ofuda : une bande de papier blanc pendue au front, ses traits rouges.
    b(v, [0.0, 1.74, 0.218], [0.05, 0.15, 0.004], [246, 240, 220]);
    for y in [1.82, 1.74, 1.66] {
        b(v, [0.0, y, 0.223], [0.03, 0.012, 0.002], [196, 40, 36]);
    }
    // Le chapeau creve : le disque entame d'un cote, la calotte de travers.
    b(v, [0.06, 1.95, 0.0], [0.36, 0.025, 0.42], straw);
    r(v, [0.02, 2.02, 0.0], [0.24, 0.05, 0.24], straw, [0.0, 0.0, 9.0]);
}

fn kodama(v: &mut Vec<Raw>) {
    // Kodama : l'esprit des yanagi, grand et maigre comme un jeune tronc ; l'ecorce pale veinee de gris, les membres
    // noueux, de longs bras qui pendent ; la tete ronde et lisse de l'esprit des bois, deux yeux vides et une bouche
    // ronde ou luisent des braises orangees ; quelques rameaux de haigoke lui poussent sur le crane et les epaules.
    let (bark, vein, knot, moss, glow) = ([214, 208, 196], [150, 144, 136], [118, 110, 104], [126, 136, 116], [255, 150, 50]);
    legs(v, [0.13, 0.62, 0.0], [0.07, 0.6, 0.08], bark, 1);
    feet(v, [0.13, 0.04, 0.05], [0.1, 0.04, 0.13], vein, 1, 1.22);
    pair(v, [0.13, 0.66, 0.081], [0.03, 0.04, 0.004], knot);
    b(v, [0.0, 1.62, 0.0], [0.2, 0.4, 0.13], bark);
    b(v, [0.0, 1.34, 0.0], [0.15, 0.12, 0.11], vein);
    // Les veines de l'ecorce, des noeuds sur le ventre.
    for (x, y, h) in [(-0.1, 1.7, 0.26), (0.06, 1.55, 0.3), (0.13, 1.82, 0.14)] {
        b(v, [x, y, 0.132], [0.012, h, 0.003], vein);
    }
    b(v, [-0.04, 1.45, 0.133], [0.04, 0.035, 0.004], knot);
    // Les longs bras qui pendent jusqu'aux genoux, des doigts de brindilles.
    legs(v, [0.27, 1.32, 0.0], [0.055, 0.66, 0.06], bark, -1);
    feet(v, [0.27, 0.6, 0.0], [0.03, 0.07, 0.07], vein, -1, 1.98);
    b(v, [0.0, 2.04, 0.0], [0.06, 0.04, 0.06], vein);
    // La tete ronde et lisse : deux yeux vides, la bouche ronde, des braises au fond.
    b(v, [0.0, 2.3, 0.0], [0.2, 0.22, 0.19], bark);
    b(v, [0.0, 2.3, 0.0], [0.22, 0.17, 0.17], bark);
    pair(v, [0.08, 2.35, 0.192], [0.045, 0.05, 0.004], BLACK);
    pair(v, [0.08, 2.345, 0.197], [0.022, 0.024, 0.004], glow);
    b(v, [0.0, 2.2, 0.192], [0.03, 0.035, 0.004], BLACK);
    b(v, [0.0, 2.2, 0.197], [0.014, 0.016, 0.003], glow);
    // Les rameaux de haigoke : sur le crane, sur une epaule.
    r(v, [0.07, 2.58, -0.02], [0.02, 0.1, 0.02], knot, [0.0, 0.0, -22.0]);
    r(v, [-0.09, 2.56, 0.02], [0.02, 0.08, 0.02], knot, [0.0, 0.0, 28.0]);
    b(v, [0.12, 2.68, -0.02], [0.06, 0.03, 0.05], moss);
    b(v, [-0.14, 2.64, 0.02], [0.05, 0.03, 0.05], moss);
    b(v, [0.18, 2.03, -0.02], [0.08, 0.03, 0.08], moss);
}

fn kamaitachi(v: &mut Vec<Raw>) {
    // Kamaitachi : la belette du vent, dressee sur le tourbillon qui la porte ; le pelage fauve au ventre blanc, de
    // longues faucilles d'acier au bout des pattes, la queue en panache ; des yeux d'ambre fendus.
    let (fur, belly, back, wind, gust, steel) = ([214, 170, 112], [246, 238, 222], [164, 118, 70], [206, 236, 246], [150, 204, 228], [214, 222, 232]);
    // Le tourbillon : des anneaux de plus en plus larges, tournes les uns sur les autres.
    for (i, (y, w)) in [(0.06, 0.07), (0.2, 0.11), (0.34, 0.15), (0.48, 0.19), (0.62, 0.23), (0.74, 0.25)].into_iter().enumerate() {
        r(v, [0.0, y, 0.0], [w, 0.06, w], if i % 2 == 0 { wind } else { gust }, [0.0, i as f32 * 27.0, 0.0]);
    }
    pair_r(v, [0.22, 0.5, 0.05], [0.12, 0.02, 0.03], WHITE, [0.0, 30.0, -20.0]);
    // Le corps dresse, le ventre blanc, le dos plus sombre.
    b(v, [0.0, 1.06, 0.0], [0.17, 0.26, 0.14], fur);
    b(v, [0.0, 1.02, 0.142], [0.11, 0.2, 0.004], belly);
    b(v, [0.0, 1.1, -0.142], [0.09, 0.22, 0.004], back);
    // Les pattes avant, et les faucilles qui en sortent.
    legs(v, [0.22, 1.05, 0.04], [0.055, 0.17, 0.06], fur, -1);
    pair_r(v, [0.3, 0.82, 0.16], [0.02, 0.06, 0.2], steel, [-30.0, 0.0, 0.0]);
    pair_r(v, [0.3, 0.88, 0.3], [0.02, 0.05, 0.08], steel, [40.0, 0.0, 0.0]);
    // La tete pointue : le museau, le nez noir, les oreilles rondes, les yeux d'ambre.
    b(v, [0.0, 1.46, 0.02], [0.15, 0.13, 0.14], fur);
    b(v, [0.0, 1.42, 0.19], [0.07, 0.06, 0.06], belly);
    b(v, [0.0, 1.45, 0.254], [0.025, 0.02, 0.004], BLACK);
    pair(v, [0.11, 1.61, -0.01], [0.04, 0.04, 0.025], back);
    eyes(v, 0.075, 1.5, 0.142, 0.03, [244, 176, 40]);
    // La queue en panache, relevee derriere lui, la pointe blanche.
    r(v, [0.0, 1.0, -0.26], [0.07, 0.07, 0.16], fur, [-35.0, 0.0, 0.0]);
    r(v, [0.0, 1.24, -0.38], [0.09, 0.09, 0.14], fur, [-65.0, 0.0, 0.0]);
    b(v, [0.0, 1.42, -0.42], [0.07, 0.08, 0.07], belly);
}

fn lantern(v: &mut Vec<Raw>) {
    // Lanterne hantee (chochin-obake) : papier dechire, un oeil unique et une longue langue.
    let (paper, rib, cap) = ([255, 238, 194], [160, 52, 44], [44, 38, 48]);
    b(v, [0.0, 0.78, 0.0], [0.3, 0.36, 0.3], paper);
    for y in [0.56, 0.72, 0.9, 1.04] {
        b(v, [0.0, y, 0.0], [0.306, 0.012, 0.306], rib);
    }
    b(v, [0.0, 1.18, 0.0], [0.2, 0.05, 0.2], cap);
    b(v, [0.0, 0.38, 0.0], [0.2, 0.05, 0.2], cap);
    b(v, [0.0, 1.3, 0.0], [0.03, 0.08, 0.03], cap);
    // L'oeil.
    b(v, [0.0, 0.94, 0.302], [0.13, 0.11, 0.005], WHITE);
    b(v, [0.0, 0.93, 0.308], [0.075, 0.085, 0.004], [255, 196, 60]);
    b(v, [0.0, 0.92, 0.313], [0.035, 0.065, 0.004], BLACK);
    b(v, [0.04, 0.98, 0.318], [0.025, 0.025, 0.003], WHITE);
    // La gueule et la langue.
    b(v, [0.0, 0.62, 0.302], [0.21, 0.07, 0.005], [70, 16, 24]);
    for x in [-0.14, -0.05, 0.05, 0.14] {
        b(v, [x, 0.665, 0.308], [0.03, 0.025, 0.004], WHITE);
    }
    r(v, [0.0, 0.5, 0.38], [0.07, 0.02, 0.15], [244, 84, 96], [28.0, 0.0, 0.0]);
}

fn yurei(v: &mut Vec<Raw>) {
    // Yurei : fantome en kimono blanc, longs cheveux noirs, sans jambes.
    let (robe, mist, pale, obi) = ([244, 246, 255], [204, 216, 250], [228, 234, 246], [150, 160, 214]);
    b(v, [0.0, 1.5, 0.0], [0.2, 0.4, 0.12], robe);
    b(v, [0.0, 1.22, 0.0], [0.206, 0.05, 0.126], obi);
    b(v, [0.0, 0.9, 0.0], [0.17, 0.22, 0.1], robe);
    b(v, [0.0, 0.56, -0.03], [0.12, 0.15, 0.08], mist);
    r(v, [0.0, 0.3, -0.1], [0.07, 0.13, 0.05], mist, [-28.0, 0.0, 0.0]);
    // Bras tendus, mains pendantes.
    pair_r(v, [0.27, 1.56, 0.16], [0.06, 0.07, 0.24], robe, [14.0, 0.0, 0.0]);
    pair(v, [0.27, 1.36, 0.4], [0.045, 0.09, 0.04], pale);
    b(v, [0.0, 2.14, 0.0], [0.2, 0.21, 0.2], pale);
    b(v, [0.0, 2.37, -0.01], [0.22, 0.035, 0.22], BLACK);
    b(v, [0.0, 1.82, -0.2], [0.22, 0.52, 0.05], BLACK);
    pair(v, [0.21, 1.94, 0.02], [0.03, 0.4, 0.16], BLACK);
    // Une meche cache un oeil ; l'autre fixe le joueur.
    b(v, [0.09, 2.2, 0.206], [0.12, 0.13, 0.01], BLACK);
    b(v, [-0.1, 2.15, 0.203], [0.055, 0.045, 0.004], WHITE);
    b(v, [-0.1, 2.14, 0.208], [0.025, 0.035, 0.004], [200, 40, 60]);
    b(v, [0.0, 2.0, 0.203], [0.04, 0.012, 0.004], [120, 70, 110]);
    // Bandeau triangulaire des defunts.
    b(v, [0.0, 2.33, 0.21], [0.07, 0.04, 0.012], WHITE);
}

fn wanyudo(v: &mut Vec<Raw>, lit: bool) {
    // Wanyudo : roue de char enflammee portant un visage furieux en son moyeu ; embrase (`lit`), ses flammes doublent
    // et flambent tout autour de la jante, son visage rougit.
    let (wood, face, fire, glow) = ([76, 54, 48], if lit { [242, 120, 92] } else { [226, 150, 118] }, [255, 140, 40], [255, 232, 110]);
    if lit {
        for k in 0..12 {
            let a = k as f32 * 30.0 + 15.0;
            let (s, c) = a.to_radians().sin_cos();
            r(v, [c * 0.86, 0.75 + s * 0.86, 0.0], [0.09, 0.17, 0.07], [255, 96, 24], [0.0, 0.0, a - 90.0]);
            r(v, [c * 1.0, 0.75 + s * 1.0, 0.0], [0.05, 0.09, 0.05], glow, [0.0, 0.0, a - 90.0]);
        }
    }
    let (cy, radius) = (0.75, 0.52);
    for k in 0..8 {
        let a = k as f32 * 45.0;
        let (s, c) = a.to_radians().sin_cos();
        r(v, [c * radius, cy + s * radius, 0.0], [0.07, 0.22, 0.09], wood, [0.0, 0.0, a]);
        // Une flamme entre deux jantes.
        let (s2, c2) = (a + 22.5).to_radians().sin_cos();
        r(v, [c2 * 0.68, cy + s2 * 0.68, 0.0], [0.08, 0.13, 0.06], fire, [0.0, 0.0, a + 22.5 - 90.0]);
        r(v, [c2 * 0.8, cy + s2 * 0.8, 0.0], [0.045, 0.07, 0.04], glow, [0.0, 0.0, a + 22.5 - 90.0]);
    }
    for k in 0..4 {
        r(v, [0.0, cy, 0.0], [0.03, 0.46, 0.03], wood, [0.0, 0.0, k as f32 * 45.0]);
    }
    b(v, [0.0, cy, 0.03], [0.22, 0.22, 0.1], face);
    eyes(v, 0.09, cy + 0.05, 0.132, 0.05, [255, 220, 70]);
    pair_r(v, [0.09, cy + 0.13, 0.137], [0.07, 0.018, 0.006], BLACK, [0.0, 0.0, 24.0]);
    b(v, [0.0, cy - 0.1, 0.132], [0.11, 0.045, 0.005], [80, 16, 24]);
    pair(v, [0.07, cy - 0.075, 0.138], [0.02, 0.03, 0.005], WHITE);
    b(v, [0.0, cy - 0.01, 0.14], [0.03, 0.035, 0.012], [200, 120, 96]);
}

fn ryujin(v: &mut Vec<Raw>) {
    // Ryujin : tete de dragon japonais, ecailles de jade, bois de cerf, criniere et moustaches.
    let (jade, deep, gold, antler, mane) = ([64, 176, 126], [40, 128, 96], [244, 204, 92], [250, 238, 204], [232, 72, 62]);
    b(v, [0.0, 1.0, 0.5], [0.8, 0.6, 1.0], jade);
    b(v, [0.0, 0.9, 1.9], [0.58, 0.4, 0.6], jade);
    b(v, [0.0, 0.42, 1.6], [0.54, 0.15, 0.85], gold);
    pair(v, [0.22, 1.2, 2.502], [0.07, 0.05, 0.005], BLACK);
    for (x, z) in [(0.42, 2.3), (0.42, 1.9), (0.2, 2.42)] {
        pair(v, [x, 0.6, z], [0.06, 0.13, 0.06], WHITE);
    }
    pair(v, [0.805, 1.25, 1.1], [0.012, 0.17, 0.24], [255, 226, 70]);
    pair(v, [0.82, 1.25, 1.1], [0.008, 0.15, 0.05], BLACK);
    pair_r(v, [0.62, 1.58, 1.1], [0.3, 0.08, 0.36], deep, [0.0, 0.0, -12.0]);
    pair_r(v, [0.5, 2.15, 0.1], [0.08, 0.6, 0.08], antler, [-24.0, 0.0, -18.0]);
    pair_r(v, [0.78, 2.5, -0.1], [0.06, 0.3, 0.06], antler, [-50.0, 0.0, -42.0]);
    pair_r(v, [0.46, 2.4, 0.42], [0.05, 0.24, 0.05], antler, [35.0, 0.0, -10.0]);
    b(v, [0.0, 1.76, -0.2], [0.26, 0.26, 0.9], mane);
    pair(v, [0.86, 1.0, -0.3], [0.1, 0.36, 0.5], mane);
    // Longues moustaches dorees.
    pair_r(v, [0.9, 0.82, 2.3], [0.04, 0.04, 0.8], gold, [-10.0, 38.0, 0.0]);
    b(v, [0.0, 0.3, 1.2], [0.2, 0.12, 0.3], mane);
}

fn player(v: &mut Vec<Raw>) {
    // Joueur : proportions normales, traits de manga (cheveux en meches, grands yeux a reflet).
    let (skin, hair, jacket, red) = ([255, 214, 180], [44, 48, 96], [255, 150, 60], [232, 72, 84]);
    legs(v, [0.12, 0.42, 0.0], [0.11, 0.34, 0.12], [50, 58, 104], 1);
    feet(v, [0.12, 0.06, 0.03], [0.12, 0.06, 0.16], red, 1, 0.76);
    b(v, [0.0, 1.1, 0.0], [0.25, 0.33, 0.14], jacket);
    b(v, [0.0, 1.12, 0.142], [0.07, 0.3, 0.005], WHITE);
    b(v, [0.0, 0.8, 0.0], [0.255, 0.04, 0.145], [60, 50, 76]);
    b(v, [0.0, 1.45, 0.0], [0.2, 0.05, 0.17], red);
    // Les bras se balancent a l'inverse des jambes.
    legs(v, [0.36, 1.14, 0.0], [0.09, 0.3, 0.1], jacket, -1);
    feet(v, [0.36, 0.78, 0.0], [0.08, 0.06, 0.09], skin, -1, 1.44);
    // Tete et visage.
    b(v, [0.0, 1.72, 0.0], [0.22, 0.23, 0.22], skin);
    eyes(v, 0.1, 1.72, 0.222, 0.062, [60, 140, 232]);
    pair(v, [0.1, 1.815, 0.224], [0.062, 0.012, 0.004], hair);
    b(v, [0.0, 1.585, 0.222], [0.035, 0.01, 0.004], [196, 92, 96]);
    // Cheveux : calotte, nuque, cotes, frange et meches dressees.
    b(v, [0.0, 1.97, -0.01], [0.25, 0.07, 0.25], hair);
    b(v, [0.0, 1.74, -0.2], [0.25, 0.21, 0.07], hair);
    pair(v, [0.235, 1.79, -0.02], [0.03, 0.17, 0.2], hair);
    b(v, [0.0, 1.9, 0.215], [0.23, 0.055, 0.04], hair);
    pair_r(v, [0.16, 1.84, 0.228], [0.06, 0.075, 0.02], hair, [0.0, 0.0, 12.0]);
    r(v, [0.1, 2.07, 0.02], [0.07, 0.06, 0.09], hair, [0.0, 0.0, -20.0]);
    r(v, [-0.12, 2.06, -0.08], [0.08, 0.06, 0.08], hair, [0.0, 0.0, 22.0]);
    r(v, [0.0, 2.05, -0.2], [0.1, 0.06, 0.07], hair, [-25.0, 0.0, 0.0]);
}

fn cart(v: &mut Vec<Raw>) {
    // Chariot daihachi : caisse de bois cerclee, deux grandes roues, timon a l'avant.
    let (wood, dark, iron) = ([176, 122, 86], [110, 72, 50], [70, 66, 78]);
    b(v, [0.0, 0.3, 0.0], [0.44, 0.04, 0.58], dark);
    pair(v, [0.42, 0.52, 0.0], [0.04, 0.2, 0.58], wood);
    b(v, [0.0, 0.52, 0.56], [0.44, 0.2, 0.04], wood);
    b(v, [0.0, 0.52, -0.56], [0.44, 0.2, 0.04], wood);
    pair(v, [0.42, 0.74, 0.0], [0.05, 0.03, 0.6], iron);
    pair(v, [0.5, 0.26, 0.0], [0.04, 0.26, 0.26], dark);
    pair(v, [0.52, 0.26, 0.0], [0.03, 0.07, 0.07], iron);
    pair(v, [0.2, 0.36, 0.8], [0.03, 0.03, 0.26], wood);
    b(v, [0.0, 0.36, 1.04], [0.24, 0.03, 0.03], wood);
}

/// Le bois clair dont la barque est peinte : son essence la teinte au dessin (`boat_tint`).
const BOAT_WOOD: [u8; 3] = [210, 200, 190];

/// La teinte qui donne a la barque le bois de son essence (son etat) : celle qui amene son bois clair a la couleur
/// des planches. Le hinoki garde la fune de toujours.
pub fn boat_tint(essence: shared::woods::Essence) -> [u8; 3] {
    if essence == shared::woods::HINOKI || (essence > shared::woods::TAKE && shared::woods::neuve(essence).is_none()) {
        return [214, 156, 107];
    }
    // Le radeau de bambou est peint de ses vraies couleurs.
    if essence == shared::woods::TAKE {
        return [255, 255, 255];
    }
    let rgb = crate::pixels::planks_rgb(essence)[1];
    let ch = |shift: u32, base: u8| ((((rgb >> shift) & 0xFF) * 255) / base as u32).min(255) as u8;
    [ch(16, BOAT_WOOD[0]), ch(8, BOAT_WOOD[1]), ch(0, BOAT_WOOD[2])]
}

fn boat(v: &mut Vec<Raw>) {
    // Fune : barque a fond plat, proue effilee et relevee, plancher au-dessus de la ligne de flottaison (l'eau ne
    // se voit pas dedans), plat-bord sombre filete de vermillon, deux rames le long des flancs. Elle est peinte
    // dans un bois clair, que son essence teinte : sous la teinte du hinoki, ces couleurs redonnent le cedre roux,
    // son fond sombre, son plancher pale et son filet rouge.
    let (wood, dark, pale, red) = (BOAT_WOOD, [114, 105, 105], [255, 255, 255], [226, 85, 105]);
    // La coque : le fond, les flancs, le tableau arriere.
    b(v, [0.0, 0.06, -0.05], [0.56, 0.05, 0.8], dark);
    pair(v, [0.6, 0.31, -0.05], [0.05, 0.25, 0.82], wood);
    b(v, [0.0, 0.31, -0.89], [0.65, 0.25, 0.05], wood);
    // La proue : deux bordages qui se rejoignent, un fond qui s'amincit, l'etrave dressee.
    pair_r(v, [0.33, 0.33, 0.985], [0.05, 0.27, 0.35], wood, [0.0, -52.0, 0.0]);
    b(v, [0.0, 0.06, 0.92], [0.4, 0.05, 0.16], dark);
    b(v, [0.0, 0.08, 1.1], [0.18, 0.05, 0.08], dark);
    r(v, [0.0, 0.5, 1.2], [0.07, 0.36, 0.07], dark, [-18.0, 0.0, 0.0]);
    // Le plancher, juste au-dessus de l'eau, jusque dans la proue.
    b(v, [0.0, 0.395, -0.05], [0.55, 0.015, 0.8], pale);
    b(v, [0.0, 0.395, 0.88], [0.34, 0.015, 0.14], pale);
    // Le plat-bord, son filet vermillon, un barrot a l'avant.
    pair(v, [0.6, 0.575, -0.05], [0.075, 0.025, 0.84], dark);
    b(v, [0.0, 0.575, -0.89], [0.68, 0.025, 0.07], dark);
    pair(v, [0.655, 0.49, -0.05], [0.006, 0.025, 0.8], red);
    b(v, [0.0, 0.54, 0.62], [0.56, 0.025, 0.05], dark);
    // Les rames, posees le long des flancs, pale vers l'arriere.
    pair(v, [0.73, 0.62, -0.2], [0.025, 0.025, 0.62], pale);
    pair(v, [0.74, 0.6, -0.86], [0.018, 0.08, 0.15], pale);
    pair(v, [0.69, 0.6, -0.05], [0.04, 0.04, 0.04], dark);
}

fn ikada(v: &mut Vec<Raw>) {
    // Ikada : un radeau de neuf tiges de bambou couchees, leurs noeuds sombres, liees de deux traverses de corde ; la
    // tige du milieu depasse a l'avant, deux rames le long des bords.
    let (cane, deep, node, rope, oar) = ([206, 184, 84], [176, 156, 66], [128, 110, 44], [124, 92, 54], [214, 196, 120]);
    for k in 0..9 {
        let x = -0.64 + k as f32 * 0.16;
        let long = if k == 4 { 0.98 } else { 0.88 };
        b(v, [x, 0.3, 0.0], [0.075, 0.075, long], if k % 2 == 0 { cane } else { deep });
        for z in [-0.42, 0.38] {
            b(v, [x, 0.3, z + k as f32 % 3.0 * 0.04], [0.08, 0.08, 0.015], node);
        }
    }
    for z in [-0.6, 0.6] {
        b(v, [0.0, 0.39, z], [0.72, 0.02, 0.05], rope);
    }
    b(v, [0.0, 0.39, 0.0], [0.08, 0.02, 0.62], rope);
    pair(v, [0.78, 0.44, -0.2], [0.025, 0.025, 0.62], oar);
    pair(v, [0.79, 0.42, -0.86], [0.018, 0.08, 0.15], oar);
    pair(v, [0.74, 0.42, -0.05], [0.04, 0.04, 0.04], rope);
}

fn okami(v: &mut Vec<Raw>) {
    // Okami : loup du Japon au museau long, oreilles dressees, criniere sur les epaules, queue en panache. Le
    // pelage est clair : sa robe (gris des cedres, roux shiba, blanc des neiges) le teinte au dessin.
    let (fur, pale, dark) = ([218, 216, 212], [246, 244, 238], [58, 52, 56]);
    b(v, [0.0, 0.53, -0.04], [0.15, 0.14, 0.34], fur);
    b(v, [0.0, 0.56, 0.2], [0.19, 0.17, 0.13], fur);
    b(v, [0.0, 0.42, 0.04], [0.12, 0.04, 0.26], pale);
    b(v, [0.0, 0.7, 0.42], [0.13, 0.12, 0.11], fur);
    pair(v, [0.13, 0.64, 0.44], [0.03, 0.06, 0.07], pale);
    b(v, [0.0, 0.645, 0.6], [0.065, 0.055, 0.08], pale);
    b(v, [0.0, 0.675, 0.684], [0.03, 0.022, 0.006], dark);
    b(v, [0.0, 0.6, 0.6], [0.05, 0.012, 0.07], dark);
    pair(v, [0.075, 0.87, 0.4], [0.04, 0.06, 0.022], fur);
    pair(v, [0.075, 0.86, 0.424], [0.022, 0.04, 0.004], dark);
    eyes(v, 0.065, 0.74, 0.534, 0.032, [214, 156, 52]);
    r(v, [0.0, 0.6, -0.5], [0.06, 0.06, 0.2], fur, [-38.0, 0.0, 0.0]);
    r(v, [0.0, 0.48, -0.64], [0.055, 0.055, 0.07], pale, [-38.0, 0.0, 0.0]);
    legs(v, [0.09, 0.2, 0.22], [0.05, 0.2, 0.05], fur, 1);
    legs(v, [0.09, 0.2, -0.26], [0.05, 0.2, 0.05], fur, -1);
}

fn neko(v: &mut Vec<Raw>) {
    // Neko : chat au pelage clair (sa robe le teinte au dessin), petite tete ronde aux oreilles pointues,
    // museau blanc, yeux verts, longue queue levee.
    let (fur, pale, dark, pink) = ([234, 230, 222], [250, 248, 244], [52, 46, 50], [232, 150, 160]);
    b(v, [0.0, 0.36, -0.02], [0.11, 0.1, 0.28], fur);
    b(v, [0.0, 0.28, 0.02], [0.09, 0.025, 0.2], pale);
    b(v, [0.0, 0.51, 0.32], [0.12, 0.1, 0.1], fur);
    b(v, [0.0, 0.465, 0.43], [0.06, 0.04, 0.03], pale);
    b(v, [0.0, 0.485, 0.462], [0.014, 0.011, 0.004], pink);
    pair(v, [0.08, 0.47, 0.452], [0.05, 0.004, 0.004], dark);
    pair_r(v, [0.07, 0.64, 0.32], [0.035, 0.04, 0.02], fur, [0.0, 0.0, -12.0]);
    pair_r(v, [0.07, 0.635, 0.342], [0.018, 0.026, 0.004], pink, [0.0, 0.0, -12.0]);
    eyes(v, 0.05, 0.53, 0.424, 0.028, [126, 196, 84]);
    r(v, [0.0, 0.52, -0.4], [0.03, 0.03, 0.2], fur, [-56.0, 0.0, 0.0]);
    legs(v, [0.065, 0.13, 0.19], [0.035, 0.13, 0.035], fur, 1);
    legs(v, [0.065, 0.13, -0.2], [0.035, 0.13, 0.035], fur, -1);
}

/// Un equide a l'echelle `k` : corps long sur quatre jambes fines a sabots, encolure dressee, tete au long
/// chanfrein, criniere et queue. Le pelage est clair quand la robe le teint au dessin (l'uma).
#[allow(clippy::too_many_arguments)]
fn equid(v: &mut Vec<Raw>, k: f32, coat: Col, mane: Col, muzzle: Col, hoof: Col, iris: Col, ear: f32) {
    let s = |p: [f32; 3]| [p[0] * k, p[1] * k, p[2] * k];
    let bx = |v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], col: Col| b(v, s(c), s(h), col);
    bx(v, [0.0, 1.0, -0.05], [0.31, 0.3, 0.68], coat);
    bx(v, [0.0, 0.72, -0.05], [0.26, 0.04, 0.56], muzzle);
    for (z, phase) in [(0.48, 1), (-0.52, -1)] {
        legs(v, s([0.2, 0.37, z]), s([0.09, 0.33, 0.09]), coat, phase);
        feet(v, s([0.2, 0.05, z]), s([0.1, 0.05, 0.1]), hoof, phase, 0.7 * k);
    }
    r(v, s([0.0, 1.47, 0.7]), s([0.13, 0.31, 0.17]), coat, [-29.0, 0.0, 0.0]);
    r(v, s([0.0, 1.6, 0.53]), s([0.05, 0.34, 0.05]), mane, [-29.0, 0.0, 0.0]);
    bx(v, [0.0, 1.74, 0.88], [0.13, 0.14, 0.16], coat);
    bx(v, [0.0, 1.66, 1.1], [0.105, 0.1, 0.1], muzzle);
    pair(v, s([0.05, 1.69, 1.202]), s([0.022, 0.02, 0.004]), BLACK);
    bx(v, [0.0, 1.6, 1.202], [0.05, 0.008, 0.004], BLACK);
    bx(v, [0.0, 1.9, 0.94], [0.06, 0.03, 0.08], mane);
    eyes(v, 0.075 * k, 1.8 * k, 1.042 * k, 0.034 * k, iris);
    pair_r(v, s([0.08, 1.88 + ear, 0.8]), s([0.03, ear + 0.03, 0.025]), coat, [0.0, 0.0, -8.0]);
    pair_r(v, s([0.08, 1.88 + ear, 0.826]), s([0.016, ear, 0.004]), muzzle, [0.0, 0.0, -8.0]);
    r(v, s([0.0, 1.03, -0.84]), s([0.06, 0.27, 0.06]), mane, [-20.0, 0.0, 0.0]);
}

/// L'uma : un cheval au pelage clair que sa robe teint, criniere sombre, yeux noisette.
fn uma(v: &mut Vec<Raw>) {
    equid(v, 1.0, [240, 236, 230], [118, 104, 96], [250, 246, 242], [72, 62, 60], [110, 70, 44], 0.05);
}

/// La roba : un ane gris-brun aux longues oreilles, museau et ventre clairs, plus petit.
fn roba(v: &mut Vec<Raw>) {
    equid(v, 0.87, [146, 134, 124], [74, 64, 60], [222, 214, 204], [60, 52, 50], [70, 50, 40], 0.17);
}

/// Le raba : un mulet brun sombre, aux oreilles d'ane, a peine plus grand que la roba.
fn raba(v: &mut Vec<Raw>) {
    equid(v, 0.93, [112, 78, 56], [52, 38, 32], [196, 166, 140], [52, 44, 42], [70, 46, 32], 0.13);
}

/// La kamoshika : une bete de bat laineuse au long cou dresse, petite tete aux oreilles en pointe et aux courtes
/// cornes noires de chamois des montagnes ; sa toison claire est teinte au dessin.
fn kamoshika(v: &mut Vec<Raw>) {
    let (wool, pale, dark, horn) = ([240, 236, 228], [252, 250, 246], [64, 54, 52], [44, 40, 46]);
    b(v, [0.0, 0.98, -0.1], [0.3, 0.26, 0.5], wool);
    b(v, [0.0, 0.73, -0.1], [0.24, 0.03, 0.4], pale);
    b(v, [0.0, 1.36, 0.3], [0.15, 0.38, 0.13], wool);
    b(v, [0.0, 1.2, 0.44], [0.12, 0.16, 0.03], pale);
    b(v, [0.0, 1.66, 0.4], [0.13, 0.13, 0.17], wool);
    b(v, [0.0, 1.6, 0.6], [0.085, 0.075, 0.07], pale);
    pair(v, [0.035, 1.62, 0.672], [0.016, 0.014, 0.004], dark);
    b(v, [0.0, 1.55, 0.672], [0.04, 0.006, 0.004], dark);
    eyes(v, 0.07, 1.7, 0.572, 0.03, [92, 62, 40]);
    pair_r(v, [0.1, 1.83, 0.36], [0.03, 0.06, 0.02], wool, [0.0, 0.0, -14.0]);
    pair_r(v, [0.1, 1.83, 0.382], [0.016, 0.04, 0.004], [232, 170, 170], [0.0, 0.0, -14.0]);
    pair_r(v, [0.05, 1.82, 0.3], [0.018, 0.06, 0.018], horn, [-28.0, 0.0, 0.0]);
    b(v, [0.0, 1.06, -0.63], [0.07, 0.09, 0.04], wool);
    for (z, phase) in [(0.28, 1), (-0.46, -1)] {
        legs(v, [0.17, 0.38, z], [0.08, 0.34, 0.08], wool, phase);
        feet(v, [0.17, 0.04, z], [0.085, 0.04, 0.09], dark, phase, 0.72);
    }
}

/// Le rakuda : un chameau couleur de sable, haut sur pattes, une bosse au milieu du dos, long cou tendu en avant,
/// tete aux lourdes paupieres.
fn rakuda(v: &mut Vec<Raw>) {
    camel(v, [218, 180, 124], [238, 214, 170], [76, 58, 46], [150, 116, 84], [60, 44, 34]);
}

/// Le miira-rakuda : un rakuda momifie, le poil gris de poussiere, serre de bandelettes de lin jaunies, une qui
/// pend sous le ventre, les cotes a nu sur un flanc, une lueur bleue au fond des yeux.
fn miira_rakuda(v: &mut Vec<Raw>) {
    let (linen, shade, bone, dark) = ([226, 212, 172], [186, 170, 130], [232, 226, 204], [58, 48, 40]);
    camel(v, [156, 138, 108], [196, 182, 148], [44, 36, 30], [104, 86, 66], [110, 214, 255]);
    // Les bandelettes : trois tours sur le tronc, un sur la bosse, deux sur le cou, une sur chaque patte.
    for z in [0.42, 0.05, -0.5] {
        b(v, [0.0, 1.55, z], [0.43, 0.34, 0.05], linen);
    }
    b(v, [0.0, 2.02, -0.08], [0.31, 0.12, 0.05], shade);
    r(v, [0.0, 1.8, 0.7], [0.16, 0.04, 0.16], linen, [-38.0, 0.0, 0.0]);
    r(v, [0.0, 1.95, 0.89], [0.16, 0.04, 0.16], shade, [-38.0, 0.0, 0.0]);
    b(v, [0.0, 2.14, 1.08], [0.17, 0.03, 0.23], linen);
    // Une bandelette defaite pend sous le ventre ; les cotes a nu sur le flanc droit.
    r(v, [0.2, 1.05, -0.2], [0.04, 0.2, 0.006], linen, [0.0, 0.0, 12.0]);
    for k in 0..3 {
        b(v, [-0.422, 1.55, 0.25 - k as f32 * 0.14], [0.004, 0.18, 0.025], bone);
    }
    b(v, [-0.421, 1.55, 0.11], [0.003, 0.2, 0.2], dark);
    for (z, x) in [(0.5, 0.25), (0.5, -0.25), (-0.64, 0.25), (-0.64, -0.25)] {
        b(v, [x, 0.9, z], [0.11, 0.04, 0.11], linen);
    }
}

/// Le shachihoko : la carpe a tete de tigre des toits de chateau, gardienne des palais engloutis. Un corps trapu
/// d'ecailles, la tete de tigre au mufle large, un seul grand oeil au milieu du front, des moustaches ; la queue
/// recourbee vers le ciel comme sur les toits, des nageoires d'or. `s` : l'echelle (l'aine est 2,35 fois plus grand) ;
/// `c` : ecailles, or, sombre, oeil.
/// Le visage d'un io-mochi : deux yeux ronds, des joues roses, une petite bouche, sur la face avant (z = `z`).
fn io_face(v: &mut Vec<Raw>, z: f32) {
    let (ink, cheek) = ([70, 52, 30], [246, 150, 120]);
    pair(v, [0.15, 0.56, z], [0.055, 0.07, 0.006], ink);
    pair(v, [0.13, 0.59, z + 0.004], [0.02, 0.022, 0.004], WHITE);
    pair(v, [0.27, 0.42, z], [0.06, 0.03, 0.004], cheek);
    b(v, [0.0, 0.42, z], [0.05, 0.018, 0.005], ink);
    pair(v, [0.04, 0.45, z + 0.001], [0.018, 0.018, 0.004], ink);
}

fn io_mochi(v: &mut Vec<Raw>) {
    // Io-mochi : un mochi de soufre, un cube jaune tendre aux coins arrondis, une calotte plus claire, un visage
    // de daifuku (0,98 de cote).
    let (sulfur, pale, shade) = ([238, 214, 86], [252, 236, 150], [214, 182, 60]);
    b(v, [0.0, 0.47, 0.0], [0.47, 0.45, 0.47], sulfur);
    b(v, [0.0, 0.94, 0.0], [0.42, 0.04, 0.42], pale);
    b(v, [0.0, 0.035, 0.0], [0.43, 0.035, 0.43], shade);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            b(v, [0.455 * x, 0.47, 0.455 * z], [0.03, 0.42, 0.03], pale);
        }
    }
    io_face(v, 0.471);
}

fn io_mochi_full(v: &mut Vec<Raw>) {
    // Io-mochi plein : la peau de mochi tendue en cage autour du bloc avale (dessine a part), ses aretes d'or, le
    // visage colle devant.
    let (rim, pale) = ([232, 198, 70], [252, 236, 150]);
    for x in [-1.0f32, 1.0] {
        for z in [-1.0f32, 1.0] {
            b(v, [0.46 * x, 0.49, 0.46 * z], [0.03, 0.49, 0.03], rim);
        }
        for y in [0.03f32, 0.95] {
            b(v, [0.46 * x, y, 0.0], [0.03, 0.03, 0.43], rim);
            b(v, [0.0, y, 0.46 * x], [0.43, 0.03, 0.03], rim);
        }
    }
    b(v, [0.0, 0.99, 0.0], [0.2, 0.012, 0.2], pale);
    b(v, [0.0, 0.5, 0.49], [0.3, 0.2, 0.004], pale);
    io_face(v, 0.496);
}

fn shachihoko(v: &mut Vec<Raw>, s: f32, c: [Col; 4]) {
    let [scale, gold, dark, eye] = c;
    let p = |x: f32, y: f32, z: f32| [x * s, y * s, z * s];
    // Le corps, le ventre plus clair, une crete d'or sur l'echine.
    b(v, p(0.0, 0.42, 0.0), p(0.34, 0.3, 0.36), scale);
    b(v, p(0.0, 0.16, 0.02), p(0.28, 0.05, 0.3), gold);
    b(v, p(0.0, 0.74, -0.02), p(0.06, 0.04, 0.3), gold);
    // Les ecailles : des rangs plus sombres sur les flancs.
    for (y, z) in [(0.55, 0.18), (0.55, -0.12), (0.32, 0.04), (0.32, -0.26)] {
        pair(v, [0.342 * s, y * s, z * s], [0.004 * s, 0.07 * s, 0.1 * s], dark);
    }
    // La tete de tigre : le mufle, les machoires, les crocs, l'oeil unique, les sourcils de flamme, les moustaches.
    b(v, p(0.0, 0.46, 0.42), p(0.3, 0.26, 0.08), gold);
    b(v, p(0.0, 0.3, 0.52), p(0.22, 0.08, 0.05), gold);
    pair(v, [0.1 * s, 0.2 * s, 0.57 * s], [0.025 * s, 0.05 * s, 0.01 * s], eye);
    b(v, p(0.0, 0.52, 0.505), p(0.12, 0.12, 0.006), eye);
    b(v, p(0.0, 0.52, 0.512), p(0.06, 0.07, 0.006), dark);
    b(v, p(0.0, 0.53, 0.518), p(0.025, 0.025, 0.004), [12, 12, 16]);
    pair_r(v, [0.16 * s, 0.68 * s, 0.48 * s], [0.08 * s, 0.025 * s, 0.03 * s], dark, [0.0, 0.0, 18.0]);
    pair_r(v, [0.34 * s, 0.34 * s, 0.5 * s], [0.12 * s, 0.01 * s, 0.01 * s], gold, [0.0, -20.0, -12.0]);
    // Les nageoires d'or sur les flancs.
    pair_r(v, [0.4 * s, 0.34 * s, 0.1 * s], [0.08 * s, 0.02 * s, 0.14 * s], gold, [0.0, 0.0, -30.0]);
    // La queue : vers l'arriere, puis dressee, l'eventail d'or au bout.
    b(v, p(0.0, 0.48, -0.46), p(0.22, 0.2, 0.1), scale);
    r(v, p(0.0, 0.66, -0.6), p(0.15, 0.16, 0.08), scale, [-35.0, 0.0, 0.0]);
    r(v, p(0.0, 0.9, -0.66), p(0.11, 0.14, 0.06), scale, [-70.0, 0.0, 0.0]);
    pair_r(v, [0.12 * s, 1.08 * s, -0.62 * s], [0.12 * s, 0.1 * s, 0.02 * s], gold, [0.0, 0.0, 30.0]);
}

/// Les epines sorties d'un shachihoko (son etat, `SPIKES`) : douze pointes d'or hors des flancs, du dos et du ventre,
/// en boites (centre, demi-tailles, couleur) dans le repere de son modele.
pub fn spike_boxes(kind: shared::mobs::Espece) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let s = if kind == O_SHACHIHOKO { 2.35 } else { 1.0 };
    let col = if kind == O_SHACHIHOKO { [236, 226, 198] } else { [246, 200, 84] };
    let mut out = Vec::new();
    for (x, y, z) in [(0.42, 0.5, 0.14), (-0.42, 0.5, 0.14), (0.42, 0.36, -0.2), (-0.42, 0.36, -0.2), (0.0, 0.8, 0.2), (0.0, 0.8, -0.16), (0.0, 0.06, 0.16), (0.0, 0.06, -0.18), (0.26, 0.76, 0.0), (-0.26, 0.76, 0.0), (0.26, 0.1, 0.0), (-0.26, 0.1, 0.0)] {
        let half = if x == 0.0 { [0.025, 0.08, 0.025] } else if y > 0.7 || y < 0.15 { [0.025, 0.07, 0.025] } else { [0.08, 0.025, 0.025] };
        out.push(([x * s, y * s, z * s], [half[0] * s, half[1] * s, half[2] * s], col));
    }
    out
}

/// Le corps d'un rakuda, a ses couleurs : poil, ventre, sombre (bouche, queue), coussinets, yeux.
fn camel(v: &mut Vec<Raw>, sand: [u8; 3], pale: [u8; 3], dark: [u8; 3], pad: [u8; 3], eye: [u8; 3]) {
    b(v, [0.0, 1.55, -0.1], [0.42, 0.33, 0.75], sand);
    b(v, [0.0, 1.23, -0.1], [0.36, 0.03, 0.62], pale);
    b(v, [0.0, 2.0, -0.15], [0.3, 0.13, 0.34], sand);
    b(v, [0.0, 2.17, -0.15], [0.2, 0.06, 0.22], sand);
    r(v, [0.0, 1.86, 0.78], [0.15, 0.15, 0.34], sand, [-38.0, 0.0, 0.0]);
    b(v, [0.0, 1.66, 0.66], [0.12, 0.1, 0.12], pale);
    b(v, [0.0, 2.12, 1.08], [0.16, 0.15, 0.22], sand);
    b(v, [0.0, 2.05, 1.34], [0.12, 0.1, 0.08], pale);
    pair(v, [0.05, 2.08, 1.422], [0.02, 0.014, 0.004], dark);
    b(v, [0.0, 1.98, 1.422], [0.06, 0.006, 0.004], dark);
    eyes(v, 0.1, 2.18, 1.302, 0.034, eye);
    pair(v, [0.1, 2.215, 1.306], [0.04, 0.012, 0.006], pad);
    pair_r(v, [0.13, 2.3, 0.96], [0.03, 0.05, 0.03], sand, [0.0, 0.0, -20.0]);
    r(v, [0.0, 1.5, -0.9], [0.04, 0.22, 0.04], dark, [-14.0, 0.0, 0.0]);
    for (z, phase) in [(0.5, 1), (-0.64, -1)] {
        legs(v, [0.25, 0.66, z], [0.1, 0.58, 0.1], sand, phase);
        b(v, [0.25, 0.66, z + 0.101], [0.07, 0.07, 0.004], pad);
        b(v, [-0.25, 0.66, z + 0.101], [0.07, 0.07, 0.004], pad);
        feet(v, [0.25, 0.04, z + 0.02], [0.12, 0.04, 0.13], pad, phase, 1.24);
    }
}

/// Le hone-uma : un uma d'os blanchis, l'echine et la cage des cotes a jour, le crane long ou brule, au fond des
/// orbites, une lueur bleue de feu follet ; une queue de vertebres.
fn hone_uma(v: &mut Vec<Raw>) {
    let (bone, shade, dark, glow) = ([238, 234, 218], [200, 194, 174], [40, 36, 48], [126, 226, 255]);
    // L'echine, le garrot, le bassin ; cinq paires de cotes et le sternum.
    b(v, [0.0, 1.27, -0.05], [0.07, 0.05, 0.66], bone);
    b(v, [0.0, 1.1, 0.4], [0.2, 0.16, 0.12], bone);
    b(v, [0.0, 1.08, -0.52], [0.24, 0.14, 0.15], bone);
    for k in 0..5 {
        let z = 0.24 - k as f32 * 0.15;
        pair(v, [0.25, 1.02, z], [0.025, 0.22, 0.035], bone);
        b(v, [0.0, 0.81, z], [0.25, 0.02, 0.035], shade);
    }
    b(v, [0.0, 0.79, -0.06], [0.04, 0.02, 0.36], shade);
    // L'encolure en vertebres, le crane, la machoire.
    r(v, [0.0, 1.47, 0.7], [0.07, 0.31, 0.08], bone, [-29.0, 0.0, 0.0]);
    for k in 0..4 {
        r(v, [0.0, 1.32 + k as f32 * 0.13, 0.6 + k as f32 * 0.075], [0.09, 0.025, 0.09], shade, [-29.0, 0.0, 0.0]);
    }
    b(v, [0.0, 1.74, 0.88], [0.12, 0.13, 0.15], bone);
    b(v, [0.0, 1.67, 1.1], [0.09, 0.08, 0.1], bone);
    b(v, [0.0, 1.57, 1.06], [0.075, 0.02, 0.11], shade);
    pair(v, [0.075, 1.78, 1.032], [0.04, 0.035, 0.004], dark);
    pair(v, [0.075, 1.78, 1.037], [0.018, 0.018, 0.004], glow);
    pair(v, [0.04, 1.69, 1.202], [0.016, 0.016, 0.004], dark);
    for x in [-0.045, -0.015, 0.015, 0.045] {
        b(v, [x, 1.6, 1.202], [0.01, 0.014, 0.004], WHITE);
    }
    pair_r(v, [0.08, 1.92, 0.8], [0.025, 0.06, 0.02], bone, [0.0, 0.0, -8.0]);
    r(v, [0.0, 1.13, -0.8], [0.03, 0.2, 0.03], bone, [-20.0, 0.0, 0.0]);
    for (z, phase) in [(0.4, 1), (-0.52, -1)] {
        legs(v, [0.18, 0.44, z], [0.045, 0.4, 0.045], bone, phase);
        feet(v, [0.18, 0.05, z], [0.08, 0.05, 0.08], shade, phase, 0.84);
    }
}

/// Le kusare-uma : un uma qui pourrit, le pelage gris-vert, la criniere en lambeaux, les cotes a nu sur un flanc,
/// des yeux rouges sans eclat.
fn kusare_uma(v: &mut Vec<Raw>) {
    let (rot, bone, dark) = ([104, 132, 96], [226, 220, 196], [52, 58, 48]);
    equid(v, 1.0, rot, dark, [148, 160, 126], [54, 50, 46], [196, 44, 44], 0.05);
    // Les cotes a nu, sur le flanc gauche, et une plaie sur la croupe.
    for k in 0..4 {
        b(v, [0.312, 1.02, 0.12 - k as f32 * 0.12], [0.004, 0.16, 0.025], bone);
    }
    b(v, [0.311, 1.02, -0.06], [0.004, 0.19, 0.22], [70, 30, 34]);
    b(v, [-0.15, 1.302, -0.45], [0.09, 0.004, 0.1], [92, 40, 42]);
    // Des meches qui pendent de la criniere.
    for k in 0..3 {
        r(v, [0.06, 1.5 + k as f32 * 0.12, 0.5 + k as f32 * 0.08], [0.012, 0.08, 0.012], dark, [-10.0, 0.0, 12.0]);
    }
}

/// Le kabuto que porte une creature (le casque de fer des cavaliers du piege), en boites (centre, demi-tailles,
/// couleur) dans le repere de son modele : la bombe, la visiere, le couvre-nuque.
pub fn helmet_boxes(kind: shared::mobs::Espece, id: shared::items::Id) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let col = match shared::items::armor(id).map(|a| a.1) {
        Some(0) => [150, 92, 52],
        Some(1) => [214, 128, 88],
        Some(3) => [246, 204, 72],
        Some(4) => [96, 220, 214],
        Some(5) => [92, 74, 104],
        Some(6) => [216, 120, 74],
        Some(7) => [62, 132, 70],
        _ => [206, 210, 214],
    };
    let (y, half) = match kind {
        ZOMBIE | SUNA_ONI | FUNAYUREI => (2.0, 0.28),
        SKELETON | YUKI_BUSHI | DORO_BUSHI | KARE_BUSHI => (1.98, 0.27),
        _ => (1.95, 0.25),
    };
    vec![
        ([0.0, y, 0.0], [half, 0.07, half], col),
        ([0.0, y - 0.1, half - 0.005], [half * 0.9, 0.025, 0.04], col),
        ([0.0, y - 0.16, -half + 0.02], [half * 1.05, 0.08, 0.04], col),
        ([0.0, y + 0.08, 0.06], [0.04, 0.03, 0.04], [252, 208, 72]),
    ]
}

/// La toison de la kamoshika, qui multiplie sa laine : creme, blanche, brune, grise.
pub const FLEECES: [[u8; 3]; 4] = [[246, 230, 196], [255, 255, 255], [176, 124, 84], [150, 146, 152]];

/// La robe de l'uma, qui multiplie son pelage : shiroge (blanc), tsukige (creme), kurige (alezan), kage (bai), aoge
/// (noir), ashige (gris), kurokage (bai brun).
pub const ROBES: [[u8; 3]; 7] = [[255, 255, 255], [238, 210, 160], [200, 124, 72], [150, 98, 62], [74, 68, 76], [158, 158, 166], [98, 66, 50]];

/// Les marques de l'uma (sa liste, ses balzanes, ses taches), en boites (centre, demi-tailles, blanc ou noir) dans
/// le repere du modele : aucune, liste et balzanes blanches, grandes taches blanches, mouchetures blanches,
/// mouchetures noires.
pub fn markings(marks: u8) -> Vec<([f32; 3], [f32; 3], bool)> {
    let mut v = Vec::new();
    match marks {
        1 => {
            v.push(([0.0, 1.78, 1.044], [0.03, 0.1, 0.004], true));
            v.push(([0.0, 1.66, 1.202], [0.03, 0.06, 0.004], true));
            for (x, z) in [(0.2, 0.48), (-0.2, 0.48), (0.2, -0.52), (-0.2, -0.52)] {
                v.push(([x, 0.17, z], [0.095, 0.08, 0.095], true));
            }
        }
        2 => {
            for (z, y, hz) in [(-0.3, 1.0, 0.24), (0.3, 1.08, 0.16)] {
                v.push(([0.0, y, z], [0.315, 0.2, hz], true));
            }
            v.push(([0.0, 1.302, -0.1], [0.2, 0.004, 0.36], true));
        }
        3 | 4 => {
            let white = marks == 3;
            for k in 0..14u32 {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let z = -0.62 + (hash(k as i32, 0, 0, 77) % 100) as f32 / 100.0 * 1.2;
                let y = 0.8 + (hash(k as i32, 1, 0, 77) % 100) as f32 / 100.0 * 0.42;
                v.push(([0.312 * side, y, z], [0.004, 0.03, 0.03], white));
            }
            for k in 0..6u32 {
                let x = -0.22 + (hash(k as i32, 2, 0, 77) % 100) as f32 / 100.0 * 0.44;
                let z = -0.6 + (hash(k as i32, 3, 0, 77) % 100) as f32 / 100.0 * 1.1;
                v.push(([x, 1.302, z], [0.03, 0.004, 0.03], white));
            }
        }
        _ => {}
    }
    v
}

/// Le harnachement d'une monture, en boites (centre, demi-tailles, couleur) dans le repere du modele : la selle
/// (sur le sanglier, sur l'equide), le bajo (couvre-chanfrein, flancs et poitrail, a la couleur de sa matiere), la
/// malle de la roba et du raba (deux coffres sur les flancs).
/// Le furoshiki de l'ittan-momen : une grande etoffe de sa couleur posee sur le dessus, nouee aux quatre coins, deux
/// poignees de cuir et, quand on le mene, ses lunettes de vol (cerclage de cuir, verres clairs) baissees sur ses yeux.
pub fn furoshiki_boxes(dye: [u8; 3], goggles: bool) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let shade = dye.map(|v| (v as u16 * 4 / 5) as u8);
    let (leather, strap, glass) = ([120, 72, 42], [92, 54, 32], [196, 226, 238]);
    let mut v = vec![([0.0, 4.06, 0.0], [1.94, 0.05, 1.94], dye), ([0.0, 4.12, 0.0], [1.2, 0.03, 1.2], shade)];
    for (x, z) in [(1.92, 1.92), (-1.92, 1.92), (1.92, -1.92), (-1.92, -1.92)] {
        v.push(([x, 3.9, z], [0.16, 0.2, 0.16], shade));
        v.push(([x, 3.64, z], [0.07, 0.14, 0.07], dye));
    }
    // Les bandes qui descendent sur les flancs et les deux poignees.
    for x in [0.9, -0.9] {
        v.push(([x, 3.5, 1.95], [0.14, 0.55, 0.02], dye));
        v.push(([x, 3.5, -1.95], [0.14, 0.55, 0.02], dye));
        v.push(([x, 4.24, 0.0], [0.05, 0.08, 0.5], leather));
    }
    // Les lunettes : relevees sur le front au repos, baissees sur les yeux en vol.
    let y = if goggles { 2.6 } else { 3.42 };
    v.push(([0.0, y, 1.93], [1.92, 0.07, 0.02], strap));
    for x in [0.62, -0.62] {
        v.push(([x, y, 1.95], [0.36, 0.34, 0.03], leather));
        v.push(([x, y, 1.97], [0.27, 0.25, 0.02], glass));
    }
    v
}

pub fn gear_boxes(kind: shared::mobs::Espece, saddle: bool, armor: u8, chest: bool, dyed: Option<[u8; 3]>) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let mut v = Vec::new();
    let k = match kind {
        ROBA => 0.87,
        RABA => 0.93,
        _ => 1.0,
    };
    let s = |p: [f32; 3]| [p[0] * k, p[1] * k, p[2] * k];
    let (leather, red, metal) = ([120, 72, 42], [196, 52, 48], [214, 182, 96]);
    if saddle && kind == YOGAN_GANI {
        // La selle du yōgan-gani, sanglee sur sa carapace.
        v.push(([0.0, 1.53, -0.02], [0.26, 0.035, 0.22], leather));
        v.push(([0.0, 1.57, -0.02], [0.18, 0.02, 0.16], red));
        v.push(([0.0, 1.58, 0.17], [0.06, 0.05, 0.04], leather));
        for x in [0.43, -0.43] {
            v.push(([x, 1.3, -0.02], [0.012, 0.2, 0.05], leather));
        }
    } else if saddle && kind == PIG {
        v.push(([0.0, 0.9, -0.02], [0.3, 0.035, 0.26], leather));
        v.push(([0.0, 0.94, -0.02], [0.2, 0.02, 0.18], red));
        v.push(([0.0, 0.94, 0.2], [0.06, 0.05, 0.04], leather));
    } else if saddle && !camel_kind(kind) && !omugai_kind(kind) {
        v.push((s([0.0, 1.31, 0.02]), s([0.33, 0.03, 0.26]), leather));
        v.push((s([0.0, 1.35, 0.02]), s([0.24, 0.02, 0.2]), red));
        v.push((s([0.0, 1.38, 0.22]), s([0.12, 0.04, 0.03]), leather));
        v.push((s([0.0, 1.38, -0.18]), s([0.14, 0.04, 0.03]), leather));
        for x in [0.335, -0.335] {
            v.push((s([x, 0.92, 0.02]), s([0.01, 0.12, 0.05]), leather));
            v.push((s([x * 1.05, 0.74, 0.02]), s([0.03, 0.05, 0.04]), metal));
        }
        v.push((s([0.0, 1.72, 1.17]), s([0.11, 0.012, 0.012]), leather));
    }
    if saddle && camel_kind(kind) {
        // Un tapis rouge borde d'or sur la bosse, et deux assises de cuir, devant et derriere elle.
        v.push(([0.0, 2.21, -0.15], [0.32, 0.04, 0.4], red));
        v.push(([0.0, 1.95, -0.15], [0.44, 0.2, 0.38], red));
        v.push(([0.0, 1.76, -0.15], [0.445, 0.02, 0.385], metal));
        for z in [0.45, -0.72] {
            v.push(([0.0, 1.92, z], [0.3, 0.04, 0.18], leather));
            v.push(([0.0, 1.98, z + 0.16], [0.12, 0.05, 0.03], leather));
        }
        v.push(([0.0, 2.03, 1.36], [0.13, 0.012, 0.012], leather));
    }
    // L'omugai : une selle sur sa coquille, et son armure en plaques sur ses flancs, son dos et son capuchon.
    if saddle && omugai_kind(kind) {
        v.push(([0.0, 0.96, -0.08], [0.2, 0.03, 0.22], leather));
        v.push(([0.0, 0.99, -0.08], [0.14, 0.02, 0.16], red));
        v.push(([0.0, 1.01, 0.1], [0.1, 0.04, 0.03], leather));
        for x in [0.31, -0.31] {
            v.push(([x, 0.74, -0.08], [0.012, 0.2, 0.04], leather));
        }
    }
    if armor > 0 && omugai_kind(kind) {
        let col = match armor {
            2 => [206, 210, 214],
            3 => [246, 204, 72],
            4 => [96, 220, 214],
            6 => [216, 120, 74],
            _ => [92, 74, 104],
        };
        for x in [0.31, -0.31] {
            v.push(([x, 0.42, -0.1], [0.012, 0.24, 0.26], col));
        }
        v.push(([0.0, 0.94, -0.3], [0.24, 0.02, 0.12], col));
        v.push(([0.0, 0.69, 0.38], [0.27, 0.02, 0.14], col));
    }
    if armor > 0 && wears_bajo(kind) {
        let col = match armor {
            // Le bajo de cuir teint prend sa couleur.
            1 => dyed.unwrap_or([150, 92, 52]),
            2 => [206, 210, 214],
            3 => [246, 204, 72],
            4 => [96, 220, 214],
            6 => [216, 120, 74],
            _ => [92, 74, 104],
        };
        v.push(([0.0, 1.0, 0.4], [0.325, 0.27, 0.3], col));
        v.push(([0.0, 1.0, -0.5], [0.325, 0.27, 0.24], col));
        v.push(([0.0, 1.47, 0.7], [0.14, 0.2, 0.18], col));
        v.push(([0.0, 1.8, 0.95], [0.14, 0.09, 0.1], col));
        v.push(([0.0, 1.3, 0.75], [0.06, 0.04, 0.2], red));
    }
    if chest && matches!(kind, ROBA | RABA) {
        for x in [0.4, -0.4] {
            v.push((s([x, 1.0, -0.35]), s([0.09, 0.18, 0.2]), [150, 104, 52]));
            v.push((s([x * 1.25, 1.02, -0.35]), s([0.004, 0.04, 0.04]), [70, 70, 80]));
        }
    }
    if chest && kind == KAMOSHIKA {
        for x in [0.39, -0.39] {
            v.push(([x, 1.0, -0.3], [0.09, 0.16, 0.18], [150, 104, 52]));
            v.push(([x * 1.25, 1.02, -0.3], [0.004, 0.04, 0.04], [70, 70, 80]));
        }
    }
    v
}

/// G9 : la teinte du climat d'un animal de ferme (1 chaud, 2 froid) : le cerf roux ou gris de neige, le sanglier
/// fauve ou sombre a l'epais pelage, la grue doree ou bleutee.
pub fn climate_tint(kind: shared::mobs::Espece, climate: u8) -> [u8; 3] {
    let warm = climate == 1;
    match kind {
        COW => if warm { [236, 168, 124] } else { [206, 214, 230] },
        PIG => if warm { [244, 184, 140] } else { [156, 146, 158] },
        _ => if warm { [252, 216, 168] } else { [200, 216, 242] },
    }
}

/// La robe d'un compagnon : la teinte qui multiplie son pelage. L'okami : gris des cedres, roux shiba des
/// cerisiers et des erables, blanc des neiges ; le neko : tora (tigre brun), hachiware (noir et blanc), chatora
/// (roux), shamu (siamois), hai (bleu), mike (trois couleurs), perse, ragdoll, shiro (blanc), gris, kuro (noir).
pub fn pet_tint(kind: shared::mobs::Espece, variant: u8) -> [u8; 3] {
    match kind {
        // G9 : les neuf robes (voir `shared::mobs::okami_robe`) : pale, des bois, neigeuse, cendree, noire,
        // chataigne, rousse, tachetee, rayee.
        OKAMI => [[176, 176, 182], [240, 170, 112], [255, 255, 255], [138, 138, 150], [72, 66, 76], [150, 96, 64], [236, 132, 72], [226, 198, 146], [192, 150, 108]][(variant % 9) as usize],
        NEKO => [
            [204, 158, 112],
            [104, 104, 112],
            [244, 164, 88],
            [238, 222, 192],
            [154, 164, 180],
            [250, 228, 198],
            [248, 238, 222],
            [234, 234, 244],
            [255, 255, 255],
            [184, 184, 184],
            [62, 58, 66],
        ][(variant % 11) as usize],
        _ => [255, 255, 255],
    }
}

/// Les seize couleurs de teinture (celles des colliers), dans l'ordre de Minecraft : blanc, orange, magenta,
/// bleu clair, jaune, vert clair, rose, gris, gris clair, cyan, violet, bleu, brun, vert, rouge, noir.
pub const DYES: [[u8; 3]; 16] = [
    [249, 255, 254],
    [249, 128, 29],
    [199, 78, 189],
    [58, 179, 218],
    [254, 216, 61],
    [128, 199, 31],
    [243, 139, 170],
    [71, 79, 82],
    [157, 157, 151],
    [22, 156, 156],
    [137, 50, 184],
    [60, 68, 170],
    [131, 84, 50],
    [94, 124, 22],
    [176, 46, 38],
    [29, 29, 33],
];

/// La fourrure du tanuki (comme la toison du mouton de Minecraft, un manteau par-dessus le corps) : centre,
/// demi-tailles et nuance de chaque boite. Elle tombe a la tonte.
pub fn fleece_boxes() -> [([f32; 3], [f32; 3], f32); 6] {
    [
        ([0.0, 0.46, -0.01], [0.29, 0.26, 0.35], 1.0),
        ([0.0, 0.73, -0.12], [0.2, 0.03, 0.2], 1.08),
        ([0.13, 0.7, 0.14], [0.1, 0.03, 0.12], 0.94),
        ([-0.12, 0.7, -0.24], [0.1, 0.03, 0.1], 0.94),
        ([0.0, 0.99, 0.22], [0.2, 0.04, 0.12], 1.04),
        ([0.0, 0.3, -0.36], [0.24, 0.12, 0.02], 0.9),
    ]
}

/// Le collier d'un compagnon apprivoise : centre et demi-tailles, dans le repere du modele.
/// L'armure d'okami sur son dos et ses flancs : des plaques d'ecailles ocre cerclees de brun, plus sombres a mesure
/// qu'elle se fend (`look` : 1 intacte a 4 tres fendue, voir `mobs::pet::armor`).
pub fn yoroi_boxes(look: u8) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let k = [1.0, 0.9, 0.8, 0.68][(look.clamp(1, 4) - 1) as usize];
    let c = |rgb: [f32; 3]| rgb.map(|x| (x * k) as u8);
    let (plate, band, crack) = (c([206.0, 160.0, 108.0]), c([140.0, 96.0, 62.0]), [70, 46, 34]);
    let mut v = vec![
        ([0.0, 0.69, -0.04], [0.17, 0.035, 0.33], plate),
        ([0.17, 0.55, -0.04], [0.02, 0.12, 0.3], plate),
        ([-0.17, 0.55, -0.04], [0.02, 0.12, 0.3], plate),
        ([0.0, 0.62, 0.2], [0.205, 0.12, 0.14], plate),
    ];
    for z in [-0.26, -0.06, 0.14] {
        v.push(([0.0, 0.728, z], [0.175, 0.012, 0.03], band));
    }
    let cracks: &[([f32; 3], [f32; 3])] = &[([0.06, 0.729, -0.18], [0.012, 0.004, 0.06]), ([-0.08, 0.729, 0.02], [0.04, 0.004, 0.01]), ([0.19, 0.5, -0.2], [0.004, 0.05, 0.012])];
    for &(at, h) in cracks.iter().take(look.saturating_sub(1) as usize) {
        v.push((at, h, crack));
    }
    v
}

pub fn collar_box(kind: shared::mobs::Espece) -> ([f32; 3], [f32; 3]) {
    match kind {
        NEKO => ([0.0, 0.43, 0.25], [0.125, 0.03, 0.04]),
        _ => ([0.0, 0.62, 0.32], [0.2, 0.035, 0.05]),
    }
}

fn villager(v: &mut Vec<Raw>) {
    // Villageois : kimono indigo, ceinture obi, sandales, large chapeau de paille (kasa).
    let (skin, indigo, obi, straw, hair) = ([255, 214, 180], [52, 70, 120], [200, 80, 60], [222, 196, 130], [40, 36, 48]);
    legs(v, [0.12, 0.4, 0.0], [0.12, 0.34, 0.13], indigo, 1);
    feet(v, [0.12, 0.05, 0.03], [0.12, 0.05, 0.16], straw, 1, 0.74);
    b(v, [0.0, 1.08, 0.0], [0.26, 0.34, 0.15], indigo);
    b(v, [0.0, 0.84, 0.0], [0.265, 0.06, 0.155], obi);
    b(v, [0.0, 1.18, 0.152], [0.05, 0.24, 0.005], WHITE);
    legs(v, [0.37, 1.12, 0.0], [0.1, 0.3, 0.11], indigo, -1);
    feet(v, [0.37, 0.78, 0.0], [0.08, 0.06, 0.09], skin, -1, 1.42);
    b(v, [0.0, 1.7, 0.0], [0.21, 0.22, 0.21], skin);
    eyes(v, 0.095, 1.71, 0.212, 0.05, [60, 44, 36]);
    b(v, [0.0, 1.6, 0.212], [0.03, 0.01, 0.004], [196, 92, 96]);
    b(v, [0.0, 1.8, -0.12], [0.22, 0.14, 0.1], hair);
    // Chapeau : un large disque, une calotte.
    b(v, [0.0, 1.95, 0.0], [0.42, 0.025, 0.42], straw);
    b(v, [0.0, 2.02, 0.0], [0.24, 0.05, 0.24], straw);
    b(v, [0.0, 2.1, 0.0], [0.1, 0.04, 0.1], straw);
}

/// Ce que porte un villageois de son metier (son etat : le metier, 4 bits ; le niveau, 3 bits) : le tablier, le
/// ruban du chapeau, un accessoire, et l'insigne de son niveau sur l'obi (pierre, fer, or, jade, diamant), en boites
/// (centre, demi-tailles, couleur) dans le repere de son modele.
pub fn folk_boxes(state: i16) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    use shared::trade as t;
    let (prof, level) = ((state & 15) as t::Metier, ((state >> 4) & 7) as u8);
    let mut out = Vec::new();
    let apron = |c: [u8; 3]| ([0.0, 1.02, 0.157], [0.2, 0.25, 0.006], c);
    let ribbon = |c: [u8; 3]| ([0.0, 2.02, 0.0], [0.245, 0.02, 0.245], c);
    match prof {
        t::ARMORER => {
            out.push(apron([70, 70, 76]));
            out.push(([0.0, 1.73, 0.214], [0.17, 0.035, 0.006], [30, 30, 34]));
        }
        t::BUTCHER => {
            out.push(apron([236, 232, 224]));
            out.push(([0.0, 1.1, 0.165], [0.2, 0.02, 0.004], [190, 50, 50]));
            out.push(ribbon([190, 50, 50]));
        }
        t::CARTOGRAPHER => {
            out.push(apron([150, 112, 70]));
            out.push(([0.095, 1.71, 0.218], [0.045, 0.045, 0.004], [230, 190, 70]));
        }
        t::CLERIC => {
            out.push(apron([120, 60, 150]));
            out.push(ribbon([236, 210, 120]));
        }
        t::FARMER => {
            out.push(apron([130, 96, 60]));
            out.push(ribbon([200, 60, 50]));
        }
        t::FISHERMAN => {
            out.push(apron([60, 120, 130]));
            out.push(ribbon([70, 140, 190]));
        }
        t::FLETCHER => {
            out.push(apron([80, 120, 60]));
            out.push(([0.2, 2.15, -0.1], [0.02, 0.12, 0.04], [220, 60, 50]));
        }
        t::LEATHERWORKER => {
            out.push(apron([150, 92, 50]));
            out.push(ribbon([110, 70, 40]));
        }
        t::LIBRARIAN => {
            out.push(apron([170, 50, 50]));
            for x in [-0.095, 0.095] {
                out.push(([x, 1.71, 0.218], [0.05, 0.05, 0.004], [40, 36, 40]));
            }
        }
        t::MASON => {
            out.push(apron([150, 150, 150]));
            for x in [-0.37, 0.37] {
                out.push(([x, 0.8, 0.0], [0.09, 0.07, 0.1], [110, 110, 112]));
            }
        }
        t::SHEPHERD => {
            out.push(([0.0, 1.12, 0.0], [0.275, 0.24, 0.165], [240, 236, 226]));
            out.push(ribbon([120, 160, 80]));
        }
        t::TOOLSMITH => {
            out.push(apron([40, 40, 44]));
            out.push(ribbon([60, 60, 64]));
        }
        t::WEAPONSMITH => {
            out.push(apron([40, 40, 44]));
            out.push(([-0.095, 1.71, 0.218], [0.055, 0.05, 0.004], [20, 20, 22]));
        }
        t::NITWIT => out.push(([0.0, 1.08, 0.0], [0.27, 0.345, 0.16], [80, 140, 70])),
        _ => {}
    }
    // G9 : la tenue de son pays (VillagerType) : foulard de sable au desert, couronne de feuilles en jungle, chale
    // ocre en savane, toque de fourrure et echarpe dans les neiges, chapeau de roseaux au marais, mante de fourrure en
    // taiga ; rien dans les plaines.
    match ((state >> 8) & 7) as u8 {
        t::VT_DESERT => {
            out.push(([0.0, 1.98, 0.0], [0.255, 0.06, 0.255], [236, 220, 180]));
            out.push(([0.0, 1.76, -0.225], [0.245, 0.2, 0.02], [226, 208, 166]));
        }
        t::VT_JUNGLE => {
            out.push(([0.0, 2.04, 0.0], [0.26, 0.03, 0.26], [70, 150, 60]));
            out.push(([0.15, 2.09, 0.2], [0.045, 0.04, 0.045], [220, 60, 80]));
        }
        t::VT_SAVANNA => {
            out.push(([0.0, 1.4, 0.0], [0.29, 0.06, 0.18], [204, 122, 52]));
            out.push(([0.0, 1.05, 0.168], [0.08, 0.3, 0.006], [150, 70, 40]));
        }
        t::VT_SNOW => {
            out.push(([0.0, 2.06, 0.0], [0.262, 0.08, 0.262], [242, 242, 248]));
            out.push(([0.0, 1.45, 0.0], [0.28, 0.05, 0.18], [180, 50, 60]));
        }
        t::VT_SWAMP => {
            out.push(([0.0, 2.0, 0.0], [0.34, 0.02, 0.34], [96, 114, 62]));
            out.push(([0.0, 2.06, 0.0], [0.2, 0.04, 0.2], [70, 96, 50]));
        }
        t::VT_TAIGA => {
            out.push(([0.0, 1.38, 0.0], [0.29, 0.08, 0.18], [120, 84, 56]));
            out.push(([0.0, 1.985, 0.0], [0.25, 0.03, 0.25], [150, 110, 70]));
        }
        _ => {}
    }
    if (t::ARMORER..=t::WEAPONSMITH).contains(&prof) {
        let badge = [[140, 140, 140], [220, 220, 224], [240, 200, 60], [60, 200, 110], [100, 230, 230]][(level.clamp(1, 5) - 1) as usize];
        out.push(([-0.16, 0.84, 0.16], [0.045, 0.045, 0.006], badge));
    }
    out
}

/// Le gyoshonin, marchand ambulant : un manteau sarcelle, un hakama brun, des waraji ; un sugegasa pointu ; dans le
/// dos un grand oi-bako de bois a tiroirs, coiffe d'un baluchon furoshiki rouge ; un baton de marche a la main.
fn gyoshonin(v: &mut Vec<Raw>) {
    let (skin, coat, hakama, straw, wood, dark) = ([248, 206, 170], [40, 120, 128], [104, 72, 52], [214, 186, 120], [150, 104, 62], [86, 58, 36]);
    legs(v, [0.12, 0.4, 0.0], [0.13, 0.34, 0.14], hakama, 1);
    feet(v, [0.12, 0.05, 0.03], [0.12, 0.05, 0.16], straw, 1, 0.74);
    b(v, [0.0, 1.08, 0.0], [0.27, 0.34, 0.16], coat);
    b(v, [0.0, 0.84, 0.0], [0.275, 0.06, 0.165], [226, 190, 96]);
    pair_r(v, [0.09, 1.2, 0.162], [0.035, 0.22, 0.005], [236, 236, 226], [0.0, 0.0, 14.0]);
    // Les bretelles de l'oi-bako.
    pair(v, [0.15, 1.18, 0.166], [0.03, 0.26, 0.004], dark);
    legs(v, [0.38, 1.12, 0.0], [0.1, 0.3, 0.11], coat, -1);
    feet(v, [0.38, 0.78, 0.0], [0.08, 0.06, 0.09], skin, -1, 1.42);
    // Le baton de marche, dans la main droite.
    v.push(Raw { c: Vec3::new(0.38, 0.75, 0.12), h: Vec3::new(0.022, 0.72, 0.022), color: wood, rot: Vec3::ZERO, pivot: Vec3::new(0.38, 1.42, 0.12), leg: -1 });
    // La tete, une petite barbiche, les yeux plisses de malice.
    b(v, [0.0, 1.7, 0.0], [0.21, 0.22, 0.21], skin);
    eyes(v, 0.095, 1.72, 0.212, 0.045, [70, 52, 40]);
    pair(v, [0.095, 1.78, 0.214], [0.05, 0.01, 0.004], [60, 50, 46]);
    b(v, [0.0, 1.61, 0.212], [0.035, 0.012, 0.004], [180, 92, 90]);
    b(v, [0.0, 1.52, 0.2], [0.04, 0.05, 0.02], [70, 62, 60]);
    // Le sugegasa pointu.
    b(v, [0.0, 1.95, 0.0], [0.46, 0.025, 0.46], straw);
    b(v, [0.0, 2.0, 0.0], [0.33, 0.03, 0.33], straw);
    b(v, [0.0, 2.06, 0.0], [0.2, 0.035, 0.2], straw);
    b(v, [0.0, 2.12, 0.0], [0.08, 0.035, 0.08], straw);
    b(v, [0.0, 1.925, 0.0], [0.462, 0.006, 0.462], [170, 140, 80]);
    // L'oi-bako : une caisse de bois, ses tiroirs, ses ferrures ; le baluchon dessus.
    b(v, [0.0, 1.2, -0.36], [0.24, 0.42, 0.18], wood);
    for y in [0.95, 1.2, 1.45] {
        b(v, [0.0, y, -0.545], [0.2, 0.1, 0.006], [176, 128, 80]);
        b(v, [0.0, y, -0.553], [0.03, 0.015, 0.004], [210, 180, 90]);
    }
    pair(v, [0.245, 1.2, -0.36], [0.006, 0.42, 0.03], dark);
    b(v, [0.0, 1.73, -0.36], [0.2, 0.11, 0.15], [196, 48, 52]);
    b(v, [0.0, 1.86, -0.36], [0.06, 0.03, 0.05], [196, 48, 52]);
    for (x, z) in [(0.1, -0.3), (-0.08, -0.42), (0.02, -0.25)] {
        b(v, [x, 1.75, z - 0.152], [0.025, 0.025, 0.004], [244, 230, 196]);
    }
}

/// Le nobushi, bandit des montagnes : un kimono indigo rapiece, une corde pour ceinture, un hakama gris aux mollets
/// bandes de blanc, des waraji ; la peau tannee, un sourcil epais et fache, une barbe de trois jours, un hachimaki
/// rouge noue derriere la tete ; son dokyu laque tenu a la main droite. Le chef (`captain`) porte dans le dos la hata
/// des nobushi sur sa hampe (un sashimono) : blanche, bordee de noir, un losange cyan, une tete de mort.
fn nobushi(v: &mut Vec<Raw>, captain: bool) {
    let (skin, kimono, hakama, wrap, straw, rope) = ([200, 148, 106], [50, 60, 98], [98, 98, 106], [222, 216, 200], [196, 168, 104], [204, 180, 122]);
    let (lacquer, red, wood, ink) = ([34, 30, 32], [196, 46, 42], [126, 84, 48], [44, 36, 34]);
    legs(v, [0.12, 0.4, 0.0], [0.13, 0.34, 0.14], hakama, 1);
    legs(v, [0.12, 0.2, 0.0], [0.136, 0.12, 0.146], wrap, 1);
    feet(v, [0.12, 0.05, 0.03], [0.12, 0.05, 0.16], straw, 1, 0.74);
    b(v, [0.0, 1.08, 0.0], [0.27, 0.34, 0.16], kimono);
    pair_r(v, [0.09, 1.2, 0.162], [0.035, 0.22, 0.005], [176, 170, 156], [0.0, 0.0, 14.0]);
    // Les pieces rapiecees, la corde nouee.
    b(v, [-0.14, 1.0, 0.162], [0.06, 0.05, 0.004], [104, 78, 56]);
    b(v, [0.16, 1.28, -0.162], [0.07, 0.06, 0.004], [104, 78, 56]);
    b(v, [0.0, 0.84, 0.0], [0.275, 0.04, 0.165], rope);
    b(v, [0.1, 0.78, 0.168], [0.025, 0.06, 0.01], rope);
    legs(v, [0.38, 1.12, 0.0], [0.1, 0.3, 0.11], kimono, -1);
    feet(v, [0.38, 0.78, 0.0], [0.08, 0.06, 0.09], skin, -1, 1.42);
    // Le dokyu, tenu a la main droite, pointe en avant : sa crosse, son arc laque, sa corde, le trait.
    let hold = |v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: [u8; 3]| v.push(Raw { c: Vec3::from(c), h: Vec3::from(h), color, rot: Vec3::ZERO, pivot: Vec3::new(0.38, 1.42, 0.0), leg: -1 });
    hold(v, [0.38, 0.74, 0.14], [0.035, 0.04, 0.26], wood);
    hold(v, [0.38, 0.74, 0.4], [0.26, 0.03, 0.035], lacquer);
    for x in [0.2, 0.56] {
        hold(v, [x, 0.74, 0.4], [0.03, 0.035, 0.04], red);
    }
    hold(v, [0.38, 0.745, 0.3], [0.22, 0.008, 0.008], wrap);
    hold(v, [0.38, 0.68, 0.06], [0.02, 0.05, 0.02], ink);
    // La tete, le sourcil fache, la barbe, le hachimaki.
    b(v, [0.0, 1.7, 0.0], [0.21, 0.22, 0.21], skin);
    eyes(v, 0.095, 1.71, 0.212, 0.042, [60, 44, 36]);
    r(v, [0.0, 1.78, 0.214], [0.16, 0.022, 0.006], ink, [0.0, 0.0, 0.0]);
    pair_r(v, [0.1, 1.775, 0.216], [0.06, 0.016, 0.004], ink, [0.0, 0.0, -14.0]);
    b(v, [0.0, 1.55, 0.2], [0.17, 0.06, 0.015], [118, 92, 76]);
    b(v, [0.0, 1.6, 0.214], [0.05, 0.012, 0.004], [120, 52, 46]);
    pair(v, [0.205, 1.6, 0.06], [0.01, 0.07, 0.12], [118, 92, 76]);
    b(v, [0.0, 1.93, 0.0], [0.215, 0.04, 0.215], ink);
    b(v, [0.0, 1.85, 0.0], [0.216, 0.03, 0.216], red);
    r(v, [0.06, 1.82, -0.24], [0.03, 0.08, 0.012], red, [0.0, 0.0, 20.0]);
    r(v, [-0.06, 1.81, -0.24], [0.03, 0.08, 0.012], red, [0.0, 0.0, -20.0]);
    if captain {
        // Le sashimono : une hampe de bambou dans le dos, et la hata qui y pend.
        b(v, [0.0, 1.62, -0.2], [0.018, 0.75, 0.018], [150, 168, 92]);
        b(v, [0.0, 2.34, -0.2], [0.12, 0.012, 0.012], [150, 168, 92]);
        b(v, [0.0, 2.02, -0.205], [0.12, 0.32, 0.006], [238, 236, 228]);
        b(v, [0.0, 2.02, -0.2], [0.125, 0.325, 0.003], ink);
        b(v, [0.0, 2.02, -0.213], [0.015, 0.3, 0.004], [120, 120, 124]);
        r(v, [0.0, 2.08, -0.215], [0.06, 0.06, 0.004], [52, 156, 160], [0.0, 0.0, 45.0]);
        b(v, [0.0, 1.9, -0.215], [0.11, 0.012, 0.004], ink);
        b(v, [0.0, 2.08, -0.219], [0.03, 0.028, 0.004], [244, 244, 236]);
        pair(v, [0.012, 2.085, -0.222], [0.008, 0.008, 0.003], ink);
    }
}

/// Le sanzoku, brigand des cols : une veste de peau sans manches au col de fourrure sur un kimono brun sombre, un
/// hakama vert-de-gris serre aux mollets, des waraji ; le teint gris, des sourcils noirs qui se rejoignent, un
/// bandeau noir noue sur le front ; sa masakari de fer tenue haute a la main droite.
fn sanzoku(v: &mut Vec<Raw>) {
    let (skin, kimono, vest, fur, hakama, straw) = ([168, 150, 132], [84, 58, 44], [112, 86, 60], [214, 202, 178], [76, 90, 78], [196, 168, 104]);
    let (ink, iron, edge, wood) = ([36, 32, 34], [150, 154, 162], [214, 218, 224], [118, 80, 46]);
    legs(v, [0.12, 0.4, 0.0], [0.13, 0.34, 0.14], hakama, 1);
    legs(v, [0.12, 0.2, 0.0], [0.136, 0.1, 0.146], ink, 1);
    feet(v, [0.12, 0.05, 0.03], [0.12, 0.05, 0.16], straw, 1, 0.74);
    b(v, [0.0, 1.08, 0.0], [0.27, 0.34, 0.16], kimono);
    // La veste de peau, son col de fourrure, la ceinture.
    pair(v, [0.17, 1.1, 0.0], [0.11, 0.32, 0.17], vest);
    b(v, [0.0, 1.1, -0.0], [0.28, 0.32, 0.165], vest);
    b(v, [0.0, 1.1, 0.162], [0.06, 0.3, 0.006], kimono);
    b(v, [0.0, 1.42, 0.0], [0.29, 0.05, 0.18], fur);
    pair(v, [0.1, 1.38, 0.17], [0.06, 0.05, 0.02], fur);
    b(v, [0.0, 0.84, 0.0], [0.275, 0.045, 0.168], ink);
    legs(v, [0.38, 1.12, 0.0], [0.1, 0.3, 0.11], kimono, -1);
    feet(v, [0.38, 0.78, 0.0], [0.08, 0.06, 0.09], skin, -1, 1.42);
    // La masakari : un manche de chene, une lame de fer large au fil clair.
    let hold = |v: &mut Vec<Raw>, c: [f32; 3], h: [f32; 3], color: [u8; 3]| v.push(Raw { c: Vec3::from(c), h: Vec3::from(h), color, rot: Vec3::ZERO, pivot: Vec3::new(0.38, 1.42, 0.0), leg: -1 });
    hold(v, [0.38, 0.86, 0.16], [0.03, 0.03, 0.34], wood);
    hold(v, [0.38, 0.94, 0.44], [0.025, 0.14, 0.1], iron);
    hold(v, [0.38, 0.94, 0.55], [0.027, 0.16, 0.02], edge);
    hold(v, [0.38, 0.86, -0.17], [0.035, 0.035, 0.03], ink);
    // La tete, le front bas, les sourcils qui se rejoignent, le bandeau.
    b(v, [0.0, 1.7, 0.0], [0.21, 0.22, 0.21], skin);
    eyes(v, 0.09, 1.7, 0.212, 0.038, [52, 40, 34]);
    r(v, [0.0, 1.765, 0.215], [0.17, 0.024, 0.006], ink, [0.0, 0.0, 0.0]);
    pair_r(v, [0.11, 1.76, 0.217], [0.06, 0.018, 0.004], ink, [0.0, 0.0, -18.0]);
    b(v, [0.0, 1.62, 0.216], [0.03, 0.06, 0.02], [150, 128, 112]);
    b(v, [0.0, 1.55, 0.214], [0.08, 0.012, 0.004], [96, 52, 48]);
    b(v, [0.0, 1.93, 0.0], [0.215, 0.04, 0.215], ink);
    b(v, [0.0, 1.82, 0.0], [0.217, 0.028, 0.217], ink);
    r(v, [0.05, 1.79, -0.24], [0.025, 0.07, 0.01], ink, [0.0, 0.0, 20.0]);
    r(v, [-0.05, 1.78, -0.24], [0.025, 0.07, 0.01], ink, [0.0, 0.0, -20.0]);
}

/// L'onmyoji renegat : un kariginu blanc aux larges manches, bordees de noir, sur un hakama violet ; le eboshi noir
/// dresse sur la tete ; le visage blafard, les yeux etires d'un rouge pale ; les bras croises dans ses manches, des
/// ofuda passes dans la ceinture.
fn onmyoji(v: &mut Vec<Raw>) {
    let (skin, robe, trim, hakama, hat) = ([226, 216, 206], [236, 234, 226], [40, 36, 44], [98, 60, 128], [30, 28, 32]);
    let (paper, seal) = ([246, 240, 214], [196, 40, 44]);
    legs(v, [0.12, 0.4, 0.0], [0.14, 0.34, 0.15], hakama, 1);
    feet(v, [0.12, 0.05, 0.03], [0.12, 0.05, 0.16], [236, 232, 222], 1, 0.74);
    // Le kariginu tombe jusqu'aux genoux, ses pans s'ouvrent devant.
    b(v, [0.0, 1.0, 0.0], [0.28, 0.42, 0.17], robe);
    pair(v, [0.2, 0.62, 0.0], [0.08, 0.06, 0.16], robe);
    b(v, [0.0, 1.38, 0.172], [0.12, 0.03, 0.004], trim);
    pair_r(v, [0.06, 1.2, 0.173], [0.012, 0.2, 0.004], trim, [0.0, 0.0, 12.0]);
    b(v, [0.0, 0.86, 0.0], [0.285, 0.035, 0.175], hakama);
    // Les ofuda glisses dans la ceinture.
    for (x, h) in [(-0.16, 0.0), (-0.11, 0.02)] {
        b(v, [x, 0.84 - h, 0.18], [0.022, 0.06, 0.004], paper);
        b(v, [x, 0.84 - h, 0.185], [0.012, 0.03, 0.003], seal);
    }
    // Les bras croises dans les grandes manches.
    b(v, [0.0, 1.12, 0.24], [0.33, 0.1, 0.09], robe);
    b(v, [0.0, 1.12, 0.33], [0.33, 0.1, 0.004], trim);
    b(v, [0.0, 1.12, 0.335], [0.09, 0.07, 0.004], skin);
    // La tete, les yeux etires, le eboshi.
    b(v, [0.0, 1.7, 0.0], [0.2, 0.22, 0.2], skin);
    pair_r(v, [0.085, 1.71, 0.202], [0.05, 0.016, 0.004], [176, 64, 72], [0.0, 0.0, -10.0]);
    pair_r(v, [0.085, 1.711, 0.206], [0.016, 0.014, 0.004], BLACK, [0.0, 0.0, 0.0]);
    pair_r(v, [0.085, 1.755, 0.203], [0.055, 0.01, 0.004], trim, [0.0, 0.0, -14.0]);
    b(v, [0.0, 1.6, 0.203], [0.04, 0.008, 0.004], [150, 108, 112]);
    b(v, [0.0, 1.91, 0.0], [0.205, 0.03, 0.205], hat);
    b(v, [0.0, 2.08, -0.03], [0.13, 0.15, 0.14], hat);
    r(v, [0.0, 2.24, -0.08], [0.11, 0.06, 0.1], hat, [-20.0, 0.0, 0.0]);
    b(v, [0.0, 1.88, 0.0], [0.206, 0.012, 0.206], [64, 58, 70]);
}

/// Le shikigami : une poupee de papier decoupee (un hitogata), blanche, plate, le sceau rouge sur la poitrine ; deux
/// bandes de papier en guise d'ailes, et un petit tanto a la main droite.
fn shikigami(v: &mut Vec<Raw>) {
    let (paper, shade, seal, ink, steel) = ([248, 246, 236], [214, 210, 196], [204, 38, 46], [36, 32, 40], [200, 206, 214]);
    // Le corps plat : la tete ronde, les epaules, la jupe en trapeze.
    b(v, [0.0, 0.66, 0.0], [0.11, 0.11, 0.025], paper);
    b(v, [0.0, 0.47, 0.0], [0.13, 0.09, 0.025], paper);
    b(v, [0.0, 0.3, 0.0], [0.15, 0.09, 0.025], paper);
    b(v, [0.0, 0.16, 0.0], [0.17, 0.06, 0.024], shade);
    legs(v, [0.08, 0.08, 0.0], [0.04, 0.06, 0.02], paper, 1);
    // Le sceau rouge, les yeux d'encre.
    b(v, [0.0, 0.42, 0.027], [0.045, 0.045, 0.003], seal);
    b(v, [0.0, 0.42, 0.031], [0.022, 0.022, 0.003], paper);
    pair(v, [0.04, 0.68, 0.027], [0.016, 0.022, 0.003], ink);
    // Les bras, le tanto a droite.
    pair_r(v, [0.17, 0.48, 0.0], [0.035, 0.1, 0.02], paper, [0.0, 0.0, 30.0]);
    b(v, [0.22, 0.4, 0.08], [0.012, 0.012, 0.1], steel);
    b(v, [0.22, 0.4, -0.02], [0.016, 0.016, 0.03], ink);
    // Les ailes de papier.
    pair_r(v, [0.14, 0.52, -0.06], [0.16, 0.05, 0.006], paper, [0.0, -30.0, 18.0]);
    pair_r(v, [0.12, 0.42, -0.06], [0.12, 0.035, 0.006], shade, [0.0, -30.0, 6.0]);
}

/// Les kiba : deux machoires d'os jaillies du sol, crocs serres, sur des gencives d'un violet sombre.
fn kiba(v: &mut Vec<Raw>) {
    let (bone, gum, dark) = ([232, 226, 204], [92, 58, 96], [52, 40, 58]);
    for side in [-1.0f32, 1.0] {
        let x = 0.1 * side;
        r(v, [x, 0.36, 0.0], [0.07, 0.36, 0.2], gum, [0.0, 0.0, -12.0 * side]);
        r(v, [x * 1.4, 0.04, 0.0], [0.09, 0.04, 0.22], dark, [0.0, 0.0, 0.0]);
        for k in 0..4 {
            let z = -0.15 + 0.1 * k as f32;
            r(v, [x * 0.35, 0.56 - 0.06 * (k % 2) as f32, z], [0.03, 0.09, 0.025], bone, [0.0, 0.0, -14.0 * side]);
        }
        r(v, [x * 0.8, 0.72, 0.0], [0.045, 0.06, 0.18], bone, [0.0, 0.0, -18.0 * side]);
    }
}

/// L'ushi-oni, le boeuf-demon : un corps massif au cuir gris-vert sombre, l'echine herissee de crins noirs, quatre
/// pattes epaisses aux sabots fendus ; la tete de taureau portee bas, deux grandes cornes recourbees couleur d'os, les
/// yeux rouges, les crocs qui depassent du mufle ; une sangle de cuir rouge sur le dos, ou montent les assaillants.
fn ushi_oni(v: &mut Vec<Raw>) {
    let (hide, belly, mane, hoof, horn) = ([78, 88, 80], [104, 112, 98], [34, 32, 36], [44, 38, 36], [226, 214, 182]);
    let (strap, gold, eye, fang) = ([150, 44, 40], [206, 168, 72], [232, 52, 40], [240, 232, 210]);
    // Le corps, haut aux epaules.
    b(v, [0.0, 1.38, -0.1], [0.78, 0.62, 1.05], hide);
    b(v, [0.0, 1.02, -0.1], [0.66, 0.2, 0.9], belly);
    b(v, [0.0, 1.62, 0.66], [0.82, 0.5, 0.42], hide);
    for k in 0..5 {
        let z = 0.78 - 0.36 * k as f32;
        b(v, [0.0, 2.08 - 0.05 * k as f32, z], [0.12, 0.12, 0.16], mane);
    }
    b(v, [0.0, 1.2, -1.2], [0.07, 0.07, 0.12], mane);
    // La sangle et son anneau.
    b(v, [0.0, 2.0, -0.05], [0.5, 0.03, 0.3], strap);
    pair(v, [0.79, 1.5, -0.05], [0.02, 0.5, 0.12], strap);
    pair(v, [0.8, 1.2, -0.05], [0.03, 0.08, 0.08], gold);
    // Les pattes, epaisses ; les sabots fendus.
    for (z, phase) in [(0.62, 1), (-0.82, -1)] {
        legs(v, [0.5, 0.42, z], [0.22, 0.42, 0.22], hide, phase);
        feet(v, [0.5, 0.06, z + 0.04], [0.24, 0.06, 0.26], hoof, phase, 0.84);
    }
    // La tete basse, le mufle, les cornes, les yeux, les crocs.
    b(v, [0.0, 1.32, 1.36], [0.42, 0.42, 0.42], hide);
    b(v, [0.0, 1.06, 1.76], [0.3, 0.22, 0.18], belly);
    pair(v, [0.12, 1.12, 1.945], [0.05, 0.04, 0.006], BLACK);
    b(v, [0.0, 1.06, 1.955], [0.04, 0.025, 0.012], gold);
    pair(v, [0.2, 0.86, 1.86], [0.035, 0.09, 0.03], fang);
    pair(v, [0.26, 1.42, 1.782], [0.06, 0.04, 0.006], eye);
    pair_r(v, [0.2, 1.5, 1.785], [0.1, 0.022, 0.006], BLACK, [0.0, 0.0, -18.0]);
    pair_r(v, [0.6, 1.66, 1.3], [0.24, 0.08, 0.08], horn, [0.0, 0.0, 22.0]);
    pair_r(v, [0.84, 1.92, 1.36], [0.07, 0.2, 0.07], horn, [0.0, 0.0, -18.0]);
    pair_r(v, [0.82, 2.14, 1.46], [0.05, 0.08, 0.1], horn, [30.0, 0.0, -30.0]);
    pair(v, [0.46, 1.6, 1.0], [0.06, 0.12, 0.1], mane);
}

/// Le gaki, l'affame de Yomi : la peau cendree tirant sur le vert, les cotes saillantes au-dessus d'un ventre
/// enorme et tendu, des bras et des jambes d'os ; un pagne blanc de mort en lambeaux, la corde de paille a la taille ;
/// la tete trop grosse aux joues creuses, les yeux jaunes qui luisent au fond des orbites, la bouche fendue aux dents
/// pointues, quelques meches noires hirsutes et deux bosses de corne au front. Son tachi d'or est dessine a part.
fn gaki(v: &mut Vec<Raw>) {
    let (skin, belly, rib, shade) = ([150, 162, 140], [176, 184, 158], [118, 128, 110], [96, 104, 92]);
    let (cloth, rope, hair, eye, mouth, tooth) = ([222, 214, 194], [176, 144, 88], [34, 30, 36], [250, 214, 72], [86, 22, 30], [244, 238, 220]);
    // Les jambes d'os, les genoux noueux, les pieds nus.
    legs(v, [0.1, 0.4, 0.0], [0.06, 0.36, 0.065], skin, 1);
    legs(v, [0.1, 0.42, 0.0], [0.075, 0.045, 0.08], rib, 1);
    feet(v, [0.1, 0.03, 0.04], [0.075, 0.03, 0.11], shade, 1, 0.76);
    // Le pagne en lambeaux et sa corde.
    b(v, [0.0, 0.8, 0.0], [0.21, 0.07, 0.15], cloth);
    b(v, [0.0, 0.66, 0.155], [0.09, 0.09, 0.004], cloth);
    b(v, [0.11, 0.69, 0.152], [0.03, 0.06, 0.004], cloth);
    b(v, [0.0, 0.66, -0.155], [0.12, 0.1, 0.004], cloth);
    b(v, [0.0, 0.86, 0.0], [0.215, 0.022, 0.155], rope);
    b(v, [0.06, 0.82, 0.158], [0.02, 0.05, 0.004], rope);
    // Le ventre tendu, le nombril ; le torse maigre aux cotes saillantes.
    b(v, [0.0, 1.02, 0.03], [0.23, 0.17, 0.19], belly);
    b(v, [0.0, 1.04, 0.222], [0.15, 0.12, 0.004], [186, 194, 168]);
    b(v, [0.0, 0.98, 0.227], [0.02, 0.02, 0.004], shade);
    b(v, [0.0, 1.3, 0.0], [0.18, 0.14, 0.11], skin);
    for k in 0..3 {
        pair(v, [0.09, 1.36 - 0.07 * k as f32, 0.112], [0.065, 0.012, 0.004], rib);
    }
    b(v, [0.0, 1.43, 0.0], [0.2, 0.03, 0.115], skin);
    // Les bras d'os qui pendent, les coudes, les mains crochues.
    legs(v, [0.25, 1.15, 0.02], [0.05, 0.28, 0.055], skin, -1);
    legs(v, [0.25, 1.12, 0.02], [0.062, 0.04, 0.065], rib, -1);
    feet(v, [0.25, 0.84, 0.05], [0.055, 0.05, 0.06], shade, -1, 1.43);
    // Le cou maigre, la grosse tete.
    b(v, [0.0, 1.49, 0.0], [0.06, 0.05, 0.06], skin);
    b(v, [0.0, 1.71, 0.01], [0.21, 0.19, 0.2], skin);
    // Les joues creuses, les orbites sombres, les yeux jaunes.
    pair(v, [0.15, 1.62, 0.212], [0.05, 0.05, 0.004], shade);
    pair(v, [0.085, 1.74, 0.211], [0.06, 0.045, 0.004], [52, 46, 50]);
    pair(v, [0.085, 1.74, 0.215], [0.032, 0.03, 0.004], eye);
    pair(v, [0.085, 1.74, 0.219], [0.012, 0.022, 0.004], BLACK);
    pair_r(v, [0.09, 1.8, 0.214], [0.06, 0.012, 0.004], hair, [0.0, 0.0, 16.0]);
    // La bouche fendue, les dents pointues.
    b(v, [0.0, 1.6, 0.212], [0.11, 0.028, 0.004], mouth);
    for x in [-0.08f32, -0.04, 0.0, 0.04, 0.08] {
        b(v, [x, 1.615, 0.216], [0.01, 0.013, 0.004], tooth);
    }
    pair(v, [0.11, 1.585, 0.216], [0.01, 0.013, 0.004], tooth);
    // Les meches hirsutes, les bosses de corne.
    b(v, [0.0, 1.9, -0.02], [0.17, 0.03, 0.16], hair);
    pair_r(v, [0.17, 1.86, -0.06], [0.05, 0.1, 0.12], hair, [0.0, 0.0, -24.0]);
    r(v, [0.0, 1.8, -0.2], [0.14, 0.14, 0.02], hair, [12.0, 0.0, 0.0]);
    r(v, [0.05, 1.96, 0.02], [0.02, 0.07, 0.02], hair, [0.0, 0.0, -26.0]);
    r(v, [-0.07, 1.95, -0.06], [0.02, 0.06, 0.02], hair, [14.0, 0.0, 20.0]);
    pair_r(v, [0.08, 1.9, 0.12], [0.03, 0.035, 0.03], [208, 196, 170], [0.0, 0.0, 14.0]);
}

/// L'okubi, la tete geante qui flotte : un visage blafard aux joues roses, de longs cheveux noirs qui tombent en
/// meches sous lui et flottent comme des voiles ; au repos les yeux clos qui pleurent, la bouche pincee ; pret a
/// cracher (`fire`), les yeux grands ouverts et rouges, les sourcils furieux, la bouche beante aux dents pointues.
fn okubi(v: &mut Vec<Raw>, fire: bool) {
    let (skin, shade, hair, blush, tear) = ([238, 228, 216], [214, 200, 188], [24, 22, 30], [244, 178, 178], [168, 210, 244]);
    // La tete et sa chevelure.
    b(v, [0.0, 2.5, 0.0], [1.9, 1.9, 1.9], skin);
    b(v, [0.0, 4.38, -0.1], [2.0, 0.12, 2.0], hair);
    b(v, [0.0, 2.7, -1.96], [2.02, 1.8, 0.1], hair);
    pair(v, [1.96, 2.9, -0.4], [0.1, 1.6, 1.6], hair);
    for (x, len) in [(-1.4f32, 0.5f32), (-0.7, 0.75), (0.0, 0.4), (0.7, 0.7), (1.4, 0.45)] {
        b(v, [x, 4.3 - len * 0.5, 1.93], [0.36, len * 0.5 + 0.08, 0.05], hair);
    }
    // Le nez, les joues.
    b(v, [0.0, 2.45, 1.96], [0.14, 0.24, 0.08], shade);
    pair(v, [1.15, 2.05, 1.91], [0.3, 0.14, 0.01], blush);
    if fire {
        // Les yeux grands ouverts, rouges ; les sourcils furieux ; la bouche beante.
        pair(v, [0.72, 2.95, 1.91], [0.4, 0.32, 0.01], WHITE);
        pair(v, [0.72, 2.92, 1.925], [0.22, 0.24, 0.01], [214, 36, 30]);
        pair(v, [0.72, 2.92, 1.94], [0.1, 0.12, 0.01], BLACK);
        pair_r(v, [0.75, 3.42, 1.93], [0.48, 0.08, 0.02], hair, [0.0, 0.0, -18.0]);
        b(v, [0.0, 1.55, 1.91], [0.7, 0.42, 0.01], [58, 10, 22]);
        b(v, [0.0, 1.32, 1.925], [0.42, 0.12, 0.01], [196, 70, 80]);
        for x in [-0.55f32, -0.33, -0.11, 0.11, 0.33, 0.55] {
            b(v, [x, 1.9, 1.925], [0.07, 0.09, 0.01], WHITE);
        }
    } else {
        // Les yeux clos, les larmes, la bouche pincee.
        pair_r(v, [0.72, 2.9, 1.91], [0.4, 0.05, 0.01], hair, [0.0, 0.0, 8.0]);
        pair(v, [0.85, 2.4, 1.91], [0.06, 0.4, 0.01], tear);
        pair_r(v, [0.75, 3.3, 1.91], [0.45, 0.06, 0.01], hair, [0.0, 0.0, 10.0]);
        b(v, [0.0, 1.7, 1.91], [0.4, 0.05, 0.01], [160, 64, 74]);
    }
    // Les meches qui pendent sous lui, et ondulent.
    for z in [-1.3f32, 0.0, 1.3] {
        legs(v, [1.3, -0.3, z], [0.14, 0.9, 0.14], hair, if z == 0.0 { -1 } else { 1 });
        legs(v, [0.45, -0.1, z * 0.9], [0.12, 0.7, 0.12], hair, if z == 0.0 { 1 } else { -1 });
    }
}

/// Le yuki-daruma : deux boules de neige, une echarpe rouge, des bras de brindilles, deux boutons de charbon ; coiffe
/// d'une kabocha sculptee, ou nu (`bare`), sa tete de neige aux yeux de charbon et aux joues roses.
fn yuki_daruma(v: &mut Vec<Raw>, bare: bool) {
    let (snow, shade, scarf, twig) = ([244, 248, 255], [206, 220, 238], [214, 54, 60], [112, 78, 50]);
    b(v, [0.0, 0.42, 0.0], [0.4, 0.38, 0.4], snow);
    b(v, [0.0, 0.05, 0.0], [0.37, 0.05, 0.37], shade);
    for y in [0.58, 0.36] {
        b(v, [0.0, y, 0.402], [0.04, 0.04, 0.004], BLACK);
    }
    b(v, [0.0, 1.07, 0.0], [0.3, 0.27, 0.3], snow);
    b(v, [0.0, 0.83, 0.0], [0.28, 0.03, 0.28], shade);
    // L'echarpe rouge rayee de blanc, son pan qui pend.
    b(v, [0.0, 1.31, 0.0], [0.31, 0.06, 0.31], scarf);
    b(v, [0.0, 1.31, 0.0], [0.312, 0.012, 0.312], WHITE);
    r(v, [0.14, 1.16, 0.32], [0.06, 0.13, 0.014], scarf, [0.0, 0.0, -8.0]);
    r(v, [0.14, 1.1, 0.335], [0.061, 0.012, 0.004], WHITE, [0.0, 0.0, -8.0]);
    // Les bras de brindilles, levees, et leurs doigts.
    pair_r(v, [0.47, 1.17, 0.0], [0.22, 0.022, 0.022], twig, [0.0, 0.0, 25.0]);
    pair_r(v, [0.66, 1.32, 0.03], [0.07, 0.016, 0.016], twig, [0.0, 0.0, 70.0]);
    pair_r(v, [0.7, 1.26, -0.02], [0.06, 0.016, 0.016], twig, [0.0, 0.0, -10.0]);
    if bare {
        // Sa tete de neige : yeux et sourcils de charbon, joues roses, une petite bouche.
        b(v, [0.0, 1.6, 0.0], [0.22, 0.21, 0.22], snow);
        pair(v, [0.08, 1.64, 0.221], [0.032, 0.036, 0.004], BLACK);
        pair(v, [0.09, 1.65, 0.225], [0.01, 0.01, 0.003], WHITE);
        pair_r(v, [0.09, 1.72, 0.222], [0.045, 0.012, 0.004], BLACK, [0.0, 0.0, -10.0]);
        pair(v, [0.15, 1.56, 0.221], [0.035, 0.016, 0.003], [250, 168, 180]);
        b(v, [0.0, 1.53, 0.221], [0.03, 0.012, 0.004], [180, 70, 70]);
    } else {
        // La kabocha sculptee : cotes, tige, visage creuse.
        let (orange, rib, carved) = ([232, 138, 40], [196, 104, 24], [70, 34, 12]);
        b(v, [0.0, 1.62, 0.0], [0.25, 0.24, 0.25], orange);
        for x in [-0.13, 0.0, 0.13] {
            b(v, [x, 1.62, -0.251], [0.006, 0.23, 0.004], rib);
        }
        pair(v, [0.251, 1.62, 0.0], [0.004, 0.23, 0.006], rib);
        b(v, [0.0, 1.89, 0.0], [0.04, 0.04, 0.04], [92, 120, 52]);
        pair(v, [0.1, 1.69, 0.251], [0.055, 0.045, 0.004], carved);
        b(v, [0.0, 1.62, 0.251], [0.025, 0.03, 0.004], carved);
        b(v, [0.0, 1.52, 0.251], [0.14, 0.035, 0.004], carved);
        pair(v, [0.05, 1.54, 0.253], [0.02, 0.016, 0.003], orange);
    }
}

/// Les couleurs du Nio : fer, fer sombre, fer clair, mousse, ceinture rouge, regard.
const NIO_IRON: Col = [196, 190, 180];
const NIO_DARK: Col = [128, 122, 116];
const NIO_LIGHT: Col = [226, 222, 212];
const NIO_MOSS: Col = [92, 146, 62];
const NIO_SASH: Col = [200, 50, 42];

/// Le Nio, gardien de fer des temples : un colosse aux bras qui pendent jusqu'aux genoux, le torse bombe, une tete
/// petite au long nez, les sourcils fronces et les yeux d'ambre ; un chignon, une ceinture rouge nouee devant, une
/// echarpe en travers de la poitrine, et de la mousse qui pousse sur ses epaules et ses bras.
fn nio(v: &mut Vec<Raw>) {
    let glare: Col = [255, 186, 72];
    legs(v, [0.25, 0.43, 0.0], [0.16, 0.43, 0.16], NIO_IRON, 1);
    feet(v, [0.25, 0.05, 0.04], [0.18, 0.05, 0.2], NIO_DARK, 1, 0.86);
    feet(v, [0.25, 0.62, 0.0], [0.165, 0.035, 0.165], NIO_MOSS, 1, 0.86);
    // Le pagne et la ceinture rouge, nouee devant ; ses pans pendent.
    b(v, [0.0, 0.96, 0.0], [0.42, 0.13, 0.27], NIO_DARK);
    b(v, [0.0, 1.08, 0.0], [0.45, 0.06, 0.29], NIO_SASH);
    b(v, [0.0, 1.06, 0.3], [0.07, 0.07, 0.02], NIO_SASH);
    pair_r(v, [0.07, 0.88, 0.305], [0.04, 0.14, 0.01], NIO_SASH, [0.0, 0.0, 12.0]);
    // Le torse bombe, ses pectoraux et ses abdominaux.
    b(v, [0.0, 1.46, 0.0], [0.58, 0.36, 0.31], NIO_IRON);
    pair(v, [0.24, 1.58, 0.312], [0.19, 0.14, 0.004], NIO_LIGHT);
    for y in [1.33, 1.21] {
        b(v, [0.0, y, 0.312], [0.16, 0.004, 0.004], NIO_DARK);
    }
    b(v, [0.0, 1.27, 0.312], [0.004, 0.09, 0.004], NIO_DARK);
    // Rivets aux epaules, mousse dessus ; l'echarpe rouge en travers.
    pair(v, [0.46, 1.83, 0.0], [0.13, 0.025, 0.2], NIO_MOSS);
    for x in [-0.4, -0.1, 0.2, 0.45] {
        b(v, [x, 1.66, -0.312], [0.025, 0.025, 0.004], NIO_DARK);
    }
    r(v, [0.0, 1.5, 0.318], [0.62, 0.045, 0.006], NIO_SASH, [0.0, 0.0, 32.0]);
    r(v, [0.0, 1.5, -0.318], [0.62, 0.045, 0.006], NIO_SASH, [0.0, 0.0, -32.0]);
    // Les bras qui pendent jusqu'aux genoux, cercles de mousse ; les poings.
    legs(v, [0.71, 1.07, 0.0], [0.13, 0.7, 0.15], NIO_IRON, -1);
    feet(v, [0.71, 1.3, 0.0], [0.135, 0.035, 0.155], NIO_MOSS, -1, 1.77);
    feet(v, [0.71, 0.92, 0.0], [0.135, 0.02, 0.155], NIO_DARK, -1, 1.77);
    feet(v, [0.71, 0.29, 0.02], [0.155, 0.1, 0.17], NIO_DARK, -1, 1.77);
    // Le cou, la tete, le chignon.
    b(v, [0.0, 1.86, -0.02], [0.16, 0.06, 0.14], NIO_DARK);
    b(v, [0.0, 2.17, -0.04], [0.25, 0.26, 0.22], NIO_IRON);
    b(v, [0.0, 2.48, -0.08], [0.1, 0.07, 0.1], NIO_DARK);
    b(v, [0.0, 2.57, -0.08], [0.06, 0.04, 0.06], NIO_DARK);
    b(v, [0.0, 2.43, -0.08], [0.12, 0.02, 0.12], NIO_SASH);
    // Le visage : yeux d'ambre, sourcils fronces, long nez, bouche ouverte qui montre les dents.
    pair(v, [0.1, 2.24, 0.182], [0.055, 0.032, 0.004], glare);
    pair(v, [0.09, 2.235, 0.186], [0.02, 0.022, 0.004], BLACK);
    pair_r(v, [0.1, 2.31, 0.188], [0.08, 0.022, 0.008], BLACK, [0.0, 0.0, 16.0]);
    b(v, [0.0, 2.13, 0.24], [0.045, 0.1, 0.06], NIO_IRON);
    b(v, [0.0, 2.01, 0.182], [0.09, 0.032, 0.004], [110, 30, 30]);
    b(v, [0.0, 2.03, 0.186], [0.08, 0.008, 0.004], WHITE);
    pair(v, [0.2, 2.12, 0.182], [0.03, 0.06, 0.004], NIO_DARK);
}

/// Ce que montre l'etat d'un Nio : ses fissures, a 75, 50 et 25 % de sa vie ; le lycoris qu'il tend.
pub fn nio_boxes(state: i16) -> Vec<([f32; 3], [f32; 3], [u8; 3])> {
    let crack: [u8; 3] = [70, 64, 60];
    let mut out = Vec::new();
    let level = state & 3;
    let lines: [&[([f32; 3], [f32; 3])]; 3] = [
        &[([0.3, 1.38, 0.313], [0.004, 0.12, 0.004]), ([0.26, 1.28, 0.313], [0.06, 0.004, 0.004]), ([-0.12, 2.25, 0.183], [0.004, 0.06, 0.004])],
        &[([-0.36, 1.6, 0.313], [0.004, 0.14, 0.004]), ([-0.3, 1.48, 0.313], [0.07, 0.004, 0.004]), ([0.25, 0.5, 0.163], [0.004, 0.14, 0.004]), ([0.582, 1.4, 0.1], [0.004, 0.16, 0.004])],
        &[([0.08, 1.7, 0.313], [0.004, 0.1, 0.004]), ([0.0, 1.62, 0.313], [0.1, 0.004, 0.004]), ([-0.25, 0.45, 0.163], [0.004, 0.18, 0.004]), ([0.0, 2.3, -0.262], [0.12, 0.004, 0.004]), ([-0.582, 1.3, -0.1], [0.004, 0.2, 0.004])],
    ];
    for set in lines.iter().take(level as usize) {
        out.extend(set.iter().map(|(c, h)| (*c, *h, crack)));
    }
    if state & 4 != 0 {
        out.push(([0.71, 0.36, 0.2], [0.008, 0.08, 0.008], NIO_MOSS));
        out.push(([0.71, 0.46, 0.2], [0.05, 0.02, 0.05], NIO_SASH));
        out.push(([0.71, 0.49, 0.2], [0.02, 0.03, 0.02], [250, 210, 90]));
    }
    out
}

fn karakuri(v: &mut Vec<Raw>, age: usize) {
    // Karakuri : une poupee mecanique d'akagane, a la patine de son age ; une grosse tete, un nez de rivet, deux
    // grands yeux, et une petite lanterne au bout de son antenne.
    let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
    let [dark, mid, light, deep, _, glint] = crate::pixels::COPPER_AGES[age].map(rgb);
    let lamp = [255, 214, 120];
    legs(v, [0.09, 0.12, 0.0], [0.065, 0.12, 0.07], deep, 1);
    feet(v, [0.09, 0.025, 0.02], [0.075, 0.025, 0.09], dark, 1, 0.24);
    b(v, [0.0, 0.38, 0.0], [0.19, 0.14, 0.14], mid);
    b(v, [0.0, 0.38, 0.142], [0.11, 0.08, 0.004], light);
    b(v, [0.0, 0.25, 0.0], [0.195, 0.015, 0.145], dark);
    legs(v, [0.245, 0.33, 0.0], [0.055, 0.15, 0.06], mid, -1);
    feet(v, [0.245, 0.17, 0.0], [0.06, 0.03, 0.065], dark, -1, 0.48);
    b(v, [0.0, 0.66, 0.0], [0.25, 0.14, 0.2], light);
    b(v, [0.0, 0.53, 0.0], [0.255, 0.012, 0.205], dark);
    eyes(v, 0.1, 0.68, 0.202, 0.048, [70, 200, 190]);
    b(v, [0.0, 0.62, 0.215], [0.035, 0.05, 0.015], deep);
    pair(v, [0.255, 0.66, 0.0], [0.01, 0.05, 0.05], glint);
    b(v, [0.0, 0.85, 0.0], [0.018, 0.05, 0.018], deep);
    b(v, [0.0, 0.94, 0.0], [0.045, 0.04, 0.045], lamp);
    b(v, [0.0, 0.985, 0.0], [0.03, 0.006, 0.03], dark);
}

/// L'ika (le calmar) et la hotaru-ika (le calmar luisant) : un manteau dresse, deux nageoires en haut, de grands
/// yeux, huit bras qui battent dessous. L'ika est indigo, mouchete de rose ; la hotaru-ika turquoise, semee de
/// points qui luisent, un fanal au bout de chaque bras.
fn ika(v: &mut Vec<Raw>, glow: bool) {
    let (body, belly, fin, spot, arm) = if glow {
        ([52, 150, 170], [150, 226, 226], [40, 118, 140], [190, 255, 246], [64, 168, 184])
    } else {
        ([70, 78, 158], [168, 176, 226], [52, 58, 128], [236, 150, 186], [86, 94, 170])
    };
    b(v, [0.0, 0.56, 0.0], [0.17, 0.22, 0.17], body);
    b(v, [0.0, 0.56, 0.172], [0.1, 0.16, 0.003], belly);
    b(v, [0.0, 0.8, 0.0], [0.1, 0.03, 0.1], fin);
    pair_r(v, [0.2, 0.72, 0.0], [0.08, 0.06, 0.02], fin, [0.0, 0.0, 28.0]);
    for (x, y) in [(0.11, 0.66), (-0.12, 0.6), (0.05, 0.74), (-0.04, 0.5)] {
        b(v, [x, y, 0.175], [0.022, 0.022, 0.003], spot);
    }
    for (z, y) in [(0.08, 0.62), (-0.06, 0.7), (0.0, 0.48)] {
        pair(v, [0.172, y, z], [0.003, 0.02, 0.02], spot);
    }
    eyes(v, 0.085, 0.42, 0.172, 0.06, if glow { [40, 200, 170] } else { [60, 64, 120] });
    b(v, [0.0, 0.3, 0.0], [0.14, 0.05, 0.14], belly);
    for (x, z, phase) in [(0.11, 0.0, 1), (0.078, 0.078, -1), (0.078, -0.078, -1), (0.03, 0.11, 1)] {
        legs(v, [x, 0.13, z], [0.026, 0.12, 0.026], arm, phase);
        if glow {
            legs(v, [x, 0.02, z], [0.02, 0.02, 0.02], spot, phase);
        }
    }
}

/// Un poisson couche dans l'eau, tete vers l'avant : `half` ses demi-tailles (largeur, hauteur, longueur), son dos,
/// son ventre, ses nageoires. Les yeux sur les flancs.
fn fish_body(v: &mut Vec<Raw>, half: [f32; 3], back: Col, belly: Col, fin: Col) {
    let [w, h, l] = half;
    let y = h + 0.01;
    b(v, [0.0, y + h * 0.15, 0.0], [w, h * 0.85, l], back);
    b(v, [0.0, y - h * 0.55, l * 0.05], [w * 1.02, h * 0.4, l * 0.9], belly);
    b(v, [0.0, y, l + l * 0.12], [w * 0.8, h * 0.75, l * 0.14], back);
    b(v, [0.0, y, -l - l * 0.1], [w * 0.45, h * 0.5, l * 0.12], back);
    // La queue fourchue, la dorsale, les pectorales.
    r(v, [0.0, y + h * 0.45, -l - l * 0.35], [0.008, h * 0.5, l * 0.16], fin, [-30.0, 0.0, 0.0]);
    r(v, [0.0, y - h * 0.45, -l - l * 0.35], [0.008, h * 0.5, l * 0.16], fin, [30.0, 0.0, 0.0]);
    b(v, [0.0, y + h + h * 0.18, -l * 0.1], [0.008, h * 0.22, l * 0.4], fin);
    pair_r(v, [w + 0.01, y - h * 0.35, l * 0.45], [0.006, h * 0.25, l * 0.16], fin, [0.0, 25.0, 0.0]);
    // Les yeux, sur les flancs.
    let ey = y + h * 0.25;
    let ez = l * 0.82;
    pair(v, [w + 0.004, ey, ez], [0.003, h * 0.3, h * 0.3], WHITE);
    pair(v, [w + 0.008, ey - h * 0.05, ez + h * 0.04], [0.003, h * 0.18, h * 0.18], BLACK);
}

/// Le saba (la morue) : dos bleu-vert raye de vagues sombres, ventre d'argent.
fn saba(v: &mut Vec<Raw>) {
    let (back, belly, fin, wave) = ([62, 132, 150], [226, 234, 240], [44, 98, 116], [28, 58, 78]);
    fish_body(v, [0.07, 0.09, 0.2], back, belly, fin);
    for z in [-0.13, -0.05, 0.03, 0.11] {
        pair(v, [0.0725, 0.17, z], [0.003, 0.035, 0.014], wave);
        b(v, [0.0, 0.2, z + 0.02], [0.05, 0.003, 0.012], wave);
    }
}

/// Le sake (le saumon) : dos gris-bleu tachete, flancs roses, ventre clair ; sa taille vient de son etat.
fn sake(v: &mut Vec<Raw>) {
    let (back, belly, fin, spot, flank) = ([96, 110, 136], [244, 226, 214], [214, 106, 88], [40, 44, 60], [238, 132, 112]);
    fish_body(v, [0.09, 0.12, 0.3], back, belly, fin);
    pair(v, [0.0915, 0.11, 0.0], [0.003, 0.04, 0.24], flank);
    for (y, z) in [(0.2, -0.18), (0.22, -0.06), (0.19, 0.06), (0.23, 0.16), (0.18, 0.22)] {
        pair(v, [0.0918, y, z], [0.003, 0.014, 0.014], spot);
    }
}

/// Le fugu degonfle : un petit poisson rond, dos jaune tachete, ventre blanc, grands yeux.
fn fugu(v: &mut Vec<Raw>) {
    let (back, belly, fin, spot) = ([226, 180, 74], [248, 244, 228], [196, 140, 52], [100, 72, 34]);
    fish_body(v, [0.075, 0.08, 0.1], back, belly, fin);
    for (x, z) in [(0.03, 0.0), (-0.04, 0.05), (0.0, -0.06)] {
        b(v, [x, 0.17 + 0.012, z], [0.012, 0.003, 0.012], spot);
    }
}

/// Le fugu gonfle : une boule herissee de piquants, la bouche en o. Dessine a la taille degonflee : son etat le
/// grossit (1,4 a demi, 2 tout gonfle).
fn fugu_puffed(v: &mut Vec<Raw>) {
    let (back, belly, fin, spike, spot) = ([230, 186, 80], [250, 246, 232], [196, 140, 52], [252, 240, 200], [100, 72, 34]);
    b(v, [0.0, 0.17, 0.0], [0.16, 0.16, 0.16], back);
    b(v, [0.0, 0.08, 0.0], [0.162, 0.07, 0.15], belly);
    for (x, y, z) in [(0.06, 0.33, 0.0), (-0.07, 0.33, 0.05), (0.0, 0.33, -0.08), (0.163, 0.22, 0.06), (-0.163, 0.2, -0.05), (0.163, 0.12, -0.08), (-0.163, 0.1, 0.08), (0.08, 0.17, -0.163), (-0.06, 0.25, -0.163)] {
        b(v, [x, y, z], [0.012, 0.012, 0.012], spike);
    }
    for (x, z) in [(0.05, 0.02), (-0.05, -0.04), (0.0, 0.08), (0.09, -0.07)] {
        b(v, [x, 0.33, z], [0.014, 0.003, 0.014], spot);
    }
    eyes(v, 0.075, 0.22, 0.162, 0.045, [40, 40, 60]);
    b(v, [0.0, 0.13, 0.163], [0.025, 0.025, 0.004], [210, 120, 110]);
    pair_r(v, [0.17, 0.15, 0.04], [0.006, 0.04, 0.03], fin, [0.0, 30.0, 0.0]);
    b(v, [0.0, 0.17, -0.175], [0.008, 0.05, 0.03], fin);
}

/// Les demi-tailles du nettaigyo, selon sa forme : la petite, fuselee ; la grande, haute comme un disque.
fn tropical_half(shape: u8) -> [f32; 3] {
    if shape == 0 {
        [0.045, 0.085, 0.17]
    } else {
        [0.045, 0.16, 0.15]
    }
}

/// Le corps blanc du nettaigyo (sa couleur de fond le teint) : corps, tete, queue, dorsale.
fn tropical_base(v: &mut Vec<Raw>, shape: u8) {
    let [w, h, l] = tropical_half(shape);
    let y = h + 0.02;
    let c = [236, 236, 236];
    b(v, [0.0, y, 0.0], [w, h, l], c);
    b(v, [0.0, y - h * 0.1, l + 0.03], [w * 0.8, h * 0.6, 0.03], c);
    r(v, [0.0, y + h * 0.35, -l - 0.05], [0.006, h * 0.45, 0.06], c, [-28.0, 0.0, 0.0]);
    r(v, [0.0, y - h * 0.35, -l - 0.05], [0.006, h * 0.45, 0.06], c, [28.0, 0.0, 0.0]);
    b(v, [0.0, y + h + 0.03, -l * 0.1], [0.006, 0.03, l * 0.6], c);
}

/// Ses yeux, que rien ne teint.
fn tropical_eyes(v: &mut Vec<Raw>, shape: u8) {
    let [w, h, l] = tropical_half(shape);
    let (y, z) = (h + 0.02 + h * 0.3, l * 0.72);
    pair(v, [w + 0.004, y, z], [0.003, 0.026, 0.026], WHITE);
    pair(v, [w + 0.008, y - 0.004, z + 0.005], [0.003, 0.015, 0.015], BLACK);
}

/// Un motif du nettaigyo (sa couleur de motif le teint), peint sur ses flancs.
fn tropical_pattern(v: &mut Vec<Raw>, shape: u8, pattern: u8) {
    let [w, h, l] = tropical_half(shape);
    let y = h + 0.02;
    let c = [236, 236, 236];
    let fx = w + 0.003;
    let band = |v: &mut Vec<Raw>, z: f32, dz: f32| pair(v, [fx, y, z], [0.003, h * 0.92, dz], c);
    let stripe = |v: &mut Vec<Raw>, dy: f32, hh: f32| pair(v, [fx, y + dy, 0.0], [0.003, hh, l * 0.92], c);
    let spot = |v: &mut Vec<Raw>, dy: f32, z: f32, s: f32| pair(v, [fx, y + dy, z], [0.003, s, s], c);
    match (shape, pattern) {
        // Mon : une large bande derriere la tete, une autre avant la queue.
        (0, 0) => {
            band(v, l * 0.35, 0.035);
            band(v, -l * 0.45, 0.03);
        }
        // Nami : une raie le long du flanc.
        (0, 1) => stripe(v, 0.0, h * 0.22),
        // Kasuri : la tete masquee, et la dorsale.
        (0, 2) => {
            pair(v, [fx, y, l * 0.7], [0.003, h * 0.92, l * 0.3], c);
            b(v, [0.0, y + h + 0.032, -l * 0.1], [0.008, 0.032, l * 0.62], c);
        }
        // Shima : trois bandes etroites.
        (0, 3) => {
            for z in [l * 0.4, 0.0, -l * 0.4] {
                band(v, z, 0.018);
            }
        }
        // Hikari : le dos.
        (0, 4) => b(v, [0.0, y + h * 0.6, 0.0], [fx, h * 0.42, l * 0.98], c),
        // Mizutama : des points.
        (0, _) => {
            for (dy, z) in [(0.03, 0.08), (-0.03, 0.0), (0.04, -0.06), (-0.02, -0.12), (0.0, 0.13)] {
                spot(v, dy, z, 0.016);
            }
        }
        // Hire : les nageoires.
        (_, 0) => {
            r(v, [0.0, y + h * 0.35, -l - 0.05], [0.008, h * 0.46, 0.062], c, [-28.0, 0.0, 0.0]);
            r(v, [0.0, y - h * 0.35, -l - 0.05], [0.008, h * 0.46, 0.062], c, [28.0, 0.0, 0.0]);
            b(v, [0.0, y + h + 0.032, -l * 0.1], [0.008, 0.032, l * 0.62], c);
        }
        // Tatejima : trois bandes hautes.
        (_, 1) => {
            for z in [l * 0.45, 0.0, -l * 0.45] {
                band(v, z, 0.025);
            }
        }
        // Kirameki : des paillettes.
        (_, 2) => {
            for (dy, z) in [(0.1, 0.05), (-0.08, 0.08), (0.04, -0.06), (-0.11, -0.04), (0.0, 0.0), (0.09, -0.1), (-0.04, 0.11)] {
                spot(v, dy, z, 0.012);
            }
        }
        // Ichimatsu : deux carres en damier.
        (_, 3) => {
            pair(v, [fx, y + h * 0.45, l * 0.45], [0.003, h * 0.45, l * 0.45], c);
            pair(v, [fx, y - h * 0.45, -l * 0.45], [0.003, h * 0.45, l * 0.45], c);
        }
        // Yokojima : deux raies.
        (_, 4) => {
            stripe(v, h * 0.45, h * 0.12);
            stripe(v, -h * 0.35, h * 0.12);
        }
        // Tsuchi : l'avant du corps.
        _ => pair(v, [fx, y, l * 0.5], [0.003, h * 0.92, l * 0.5], c),
    }
}

/// Le modele d'une forme de nettaigyo : le corps, les yeux, puis ses six motifs a la suite.
fn tropical(v: &mut Vec<Raw>, shape: u8) {
    tropical_base(v, shape);
    tropical_eyes(v, shape);
    for p in 0..6 {
        tropical_pattern(v, shape, p);
    }
}

/// Ou se trouvent, parmi les pieces d'une forme de nettaigyo, son corps, ses yeux et chacun de ses motifs.
pub struct TropicalParts {
    pub body: std::ops::Range<usize>,
    pub eyes: std::ops::Range<usize>,
    pub patterns: [std::ops::Range<usize>; 6],
}

pub fn tropical_parts(shape: u8) -> TropicalParts {
    let count = |f: &dyn Fn(&mut Vec<Raw>)| {
        let mut v = Vec::new();
        f(&mut v);
        v.len()
    };
    let body = count(&|v| tropical_base(v, shape));
    let eyes = body + count(&|v| tropical_eyes(v, shape));
    let mut at = eyes;
    let patterns = std::array::from_fn(|p| {
        let n = count(&|v| tropical_pattern(v, shape, p as u8));
        at += n;
        at - n..at
    });
    TropicalParts { body: 0..body, eyes: body..eyes, patterns }
}

/// L'usagi, le lapin de la lune : son pelage (teint de sa robe au dessin), son visage (tel quel), les taches de
/// la robe buchi (dessinees pour elle seule).
fn usagi_fur(v: &mut Vec<Raw>) {
    let (fur, pale) = ([236, 232, 226], [252, 250, 246]);
    // Le corps rond, l'arriere-train plus fort, la tete ronde, les longues oreilles dressees.
    b(v, [0.0, 0.2, 0.0], [0.12, 0.11, 0.15], fur);
    b(v, [0.0, 0.19, -0.1], [0.14, 0.13, 0.11], fur);
    b(v, [0.0, 0.08, 0.0], [0.1, 0.02, 0.13], pale);
    b(v, [0.0, 0.34, 0.15], [0.1, 0.09, 0.085], fur);
    b(v, [0.0, 0.3, 0.232], [0.045, 0.032, 0.01], pale);
    pair_r(v, [0.045, 0.52, 0.12], [0.026, 0.11, 0.013], fur, [-10.0, 0.0, 9.0]);
    b(v, [0.0, 0.23, -0.27], [0.045, 0.045, 0.04], pale);
    legs(v, [0.05, 0.06, 0.1], [0.024, 0.06, 0.024], fur, 1);
    legs(v, [0.085, 0.035, -0.1], [0.034, 0.035, 0.075], fur, -1);
}

fn usagi_face(v: &mut Vec<Raw>) {
    let (pink, dark) = ([240, 156, 170], [60, 34, 38]);
    pair_r(v, [0.045, 0.52, 0.134], [0.013, 0.085, 0.003], pink, [-10.0, 0.0, 9.0]);
    eyes(v, 0.058, 0.365, 0.236, 0.022, [120, 52, 48]);
    b(v, [0.0, 0.323, 0.243], [0.012, 0.009, 0.004], pink);
    b(v, [0.0, 0.296, 0.243], [0.014, 0.003, 0.003], dark);
}

fn usagi_spots(v: &mut Vec<Raw>) {
    let spot = [44, 38, 42];
    b(v, [0.06, 0.37, 0.236], [0.04, 0.04, 0.003], spot);
    b(v, [0.04, 0.322, -0.06], [0.07, 0.004, 0.09], spot);
    b(v, [-0.142, 0.2, -0.1], [0.004, 0.06, 0.07], spot);
}

/// G23 : le kubikiri-usagi : des yeux rouges qui luisent par-dessus les siens, et du rouge au museau.
fn usagi_oni(v: &mut Vec<Raw>) {
    let (red, glow) = ([196, 24, 36], [255, 92, 92]);
    pair(v, [0.058, 0.365, 0.25], [0.024, 0.026, 0.003], red);
    pair(v, [0.058, 0.369, 0.254], [0.01, 0.012, 0.002], glow);
    b(v, [0.0, 0.3, 0.248], [0.04, 0.02, 0.003], red);
    b(v, [0.022, 0.282, 0.248], [0.008, 0.014, 0.003], red);
}

/// G23 : « Toast » : une robe sombre, le chanfrein, le poitrail et le bout des pattes blancs.
fn usagi_toast(v: &mut Vec<Raw>) {
    let white = [250, 248, 244];
    b(v, [0.0, 0.36, 0.239], [0.03, 0.06, 0.004], white);
    b(v, [0.0, 0.2, 0.152], [0.07, 0.07, 0.004], white);
    b(v, [0.0, 0.2, -0.282], [0.05, 0.05, 0.03], white);
    for x in [-0.05, 0.05] {
        b(v, [x, 0.012, 0.1], [0.026, 0.014, 0.026], white);
    }
}

fn usagi(v: &mut Vec<Raw>) {
    usagi_fur(v);
    usagi_spots(v);
    usagi_face(v);
    usagi_oni(v);
    usagi_toast(v);
}

/// Les pieces du modele de l'usagi : le pelage (teint), les taches (de la robe buchi), le visage, les yeux du
/// kubikiri-usagi, les marques de « Toast ».
pub fn usagi_parts() -> [std::ops::Range<usize>; 5] {
    let count = |f: fn(&mut Vec<Raw>)| {
        let mut v = Vec::new();
        f(&mut v);
        v.len()
    };
    let (fur, spots, face, oni) = (count(usagi_fur), count(usagi_spots), count(usagi_face), count(usagi_oni));
    let a = fur + spots + face;
    [0..fur, fur..fur + spots, fur + spots..a, a..a + oni, a + oni..a + oni + count(usagi_toast)]
}

/// La teinte de chaque robe d'usagi (`mobs::USAGI_ROBES`) : chairo, shiro, kuro, buchi (blanc, ses taches a part),
/// kin, goma.
pub const USAGI_TINTS: [[u8; 3]; 6] = [[164, 116, 80], [255, 255, 255], [74, 66, 68], [255, 255, 255], [240, 204, 132], [178, 160, 142]];

/// Le yagi, la chevre du Japon : robe blanche, frange sous le ventre, barbiche, oreilles a l'horizontale, yeux
/// d'ambre ; ses deux cornes recourbees en arriere sont des pieces a part (il les perd contre la pierre).
fn yagi_body(v: &mut Vec<Raw>) {
    let (coat, pale, dark) = ([246, 244, 238], [236, 226, 206], [58, 50, 52]);
    b(v, [0.0, 0.8, -0.05], [0.24, 0.22, 0.42], coat);
    b(v, [0.0, 0.56, -0.05], [0.22, 0.04, 0.38], pale);
    r(v, [0.0, 1.03, 0.32], [0.1, 0.18, 0.1], coat, [20.0, 0.0, 0.0]);
    b(v, [0.0, 1.18, 0.43], [0.1, 0.1, 0.15], coat);
    b(v, [0.0, 1.11, 0.59], [0.07, 0.06, 0.03], [238, 214, 206]);
    pair(v, [0.03, 1.14, 0.622], [0.014, 0.01, 0.004], dark);
    b(v, [0.0, 0.99, 0.52], [0.035, 0.08, 0.03], pale);
    pair_r(v, [0.14, 1.21, 0.38], [0.07, 0.024, 0.032], coat, [0.0, 0.0, -10.0]);
    eyes(v, 0.075, 1.23, 0.582, 0.026, [206, 160, 64]);
    r(v, [0.0, 0.97, -0.5], [0.04, 0.07, 0.03], coat, [30.0, 0.0, 0.0]);
    for (z, phase) in [(0.26, 1), (-0.36, -1)] {
        legs(v, [0.14, 0.33, z], [0.06, 0.27, 0.06], coat, phase);
        feet(v, [0.14, 0.04, z], [0.065, 0.04, 0.07], dark, phase, 0.6);
    }
}

fn yagi_horn(v: &mut Vec<Raw>, side: f32) {
    let horn = [168, 156, 138];
    r(v, [0.06 * side, 1.36, 0.38], [0.026, 0.1, 0.026], horn, [-25.0, 0.0, 0.0]);
    r(v, [0.065 * side, 1.45, 0.27], [0.022, 0.024, 0.075], [150, 138, 122], [-10.0, 0.0, 0.0]);
}

fn yagi(v: &mut Vec<Raw>) {
    yagi_body(v);
    yagi_horn(v, 1.0);
    yagi_horn(v, -1.0);
}

/// Les pieces du modele du yagi : le corps, la corne gauche, la corne droite.
pub fn yagi_parts() -> [std::ops::Range<usize>; 3] {
    let mut v = Vec::new();
    yagi_body(&mut v);
    let body = v.len();
    yagi_horn(&mut v, 1.0);
    let left = v.len();
    yagi_horn(&mut v, -1.0);
    [0..body, body..left, left..v.len()]
}

/// L'umigame, la tortue d'Urashima : une carapace basse vert sombre a ecailles plus claires, le plastron creme,
/// une tete ronde vert tendre aux grands yeux, quatre nageoires ; quand elle porte ses oeufs, son ventre s'arrondit
/// (une piece a part).
fn umigame_body(v: &mut Vec<Raw>) {
    let (shell, scute, rim, skin, cream, dark) = ([46, 96, 58], [86, 138, 74], [120, 92, 52], [132, 186, 112], [232, 220, 164], [32, 40, 36]);
    b(v, [0.0, 0.25, 0.0], [0.46, 0.12, 0.54], shell);
    b(v, [0.0, 0.38, 0.0], [0.34, 0.035, 0.42], scute);
    for z in [-0.26, 0.0, 0.26] {
        b(v, [0.0, 0.42, z], [0.1, 0.012, 0.1], shell);
        pair(v, [0.22, 0.4, z], [0.08, 0.012, 0.09], shell);
    }
    b(v, [0.0, 0.14, 0.0], [0.48, 0.02, 0.56], rim);
    b(v, [0.0, 0.11, 0.0], [0.4, 0.025, 0.48], cream);
    b(v, [0.0, 0.2, 0.66], [0.11, 0.09, 0.14], skin);
    b(v, [0.0, 0.16, 0.8], [0.07, 0.04, 0.02], [112, 160, 96]);
    eyes(v, 0.075, 0.24, 0.74, 0.03, dark);
    pair_r(v, [0.52, 0.12, 0.3], [0.24, 0.022, 0.09], skin, [0.0, -25.0, 0.0]);
    pair_r(v, [0.36, 0.1, -0.56], [0.1, 0.022, 0.13], skin, [0.0, 25.0, 0.0]);
    b(v, [0.0, 0.14, -0.6], [0.03, 0.025, 0.07], skin);
}

fn umigame_egg(v: &mut Vec<Raw>) {
    b(v, [0.0, 0.06, 0.0], [0.34, 0.04, 0.4], [240, 230, 190]);
}

fn umigame(v: &mut Vec<Raw>) {
    umigame_body(v);
    umigame_egg(v);
}

/// Les pieces du modele de l'umigame : le corps, le ventre qui porte les oeufs.
pub fn umigame_parts() -> [std::ops::Range<usize>; 2] {
    let mut v = Vec::new();
    umigame_body(&mut v);
    let body = v.len();
    umigame_egg(&mut v);
    [0..body, body..v.len()]
}

/// Le panda, en trois poses (debout, assis, couche sur le dos) : son pelage blanc, ses parties sombres (oreilles,
/// tour des yeux, epaules, pattes), peintes claires et teintees au dessin selon son caractere (noires, ou brunes
/// pour le chairo), puis ses yeux et son nez.
const PANDA_PALE: Col = [250, 250, 250];
const PANDA_DARK: Col = [236, 236, 236];

fn panda_pale(v: &mut Vec<Raw>, pose: u8) {
    let w = PANDA_PALE;
    match pose {
        0 => {
            b(v, [0.0, 0.72, -0.08], [0.4, 0.34, 0.58], w);
            b(v, [0.0, 0.86, 0.76], [0.3, 0.26, 0.24], w);
            b(v, [0.0, 0.74, 1.02], [0.13, 0.09, 0.04], w);
            b(v, [0.0, 0.92, -0.68], [0.07, 0.06, 0.04], w);
        }
        1 => {
            b(v, [0.0, 0.62, -0.12], [0.4, 0.38, 0.34], w);
            b(v, [0.0, 1.42, 0.04], [0.3, 0.26, 0.24], w);
            b(v, [0.0, 1.3, 0.3], [0.13, 0.09, 0.04], w);
        }
        _ => {
            b(v, [0.0, 0.36, -0.08], [0.4, 0.32, 0.58], w);
            b(v, [0.0, 0.36, 0.76], [0.3, 0.24, 0.26], w);
            b(v, [0.0, 0.62, 0.9], [0.13, 0.04, 0.09], w);
        }
    }
}

fn panda_dark(v: &mut Vec<Raw>, pose: u8) {
    let d = PANDA_DARK;
    match pose {
        0 => {
            b(v, [0.0, 0.73, 0.32], [0.41, 0.35, 0.16], d);
            pair(v, [0.24, 1.15, 0.7], [0.08, 0.07, 0.05], d);
            pair(v, [0.12, 0.9, 1.0], [0.075, 0.085, 0.004], d);
            b(v, [0.0, 0.79, 1.065], [0.045, 0.028, 0.01], d);
            for (z, phase) in [(0.36, 1), (-0.44, -1)] {
                legs(v, [0.25, 0.2, z], [0.13, 0.2, 0.13], d, phase);
            }
        }
        1 => {
            b(v, [0.0, 1.04, -0.08], [0.41, 0.15, 0.31], d);
            pair(v, [0.24, 1.71, 0.0], [0.08, 0.07, 0.05], d);
            pair(v, [0.12, 1.46, 0.284], [0.075, 0.085, 0.004], d);
            b(v, [0.0, 1.35, 0.345], [0.045, 0.028, 0.01], d);
            pair_r(v, [0.36, 0.86, 0.2], [0.1, 0.26, 0.1], d, [-40.0, 0.0, 0.0]);
            pair(v, [0.25, 0.14, 0.34], [0.13, 0.13, 0.22], d);
        }
        _ => {
            b(v, [0.0, 0.37, 0.32], [0.41, 0.33, 0.16], d);
            pair(v, [0.24, 0.36, 1.06], [0.08, 0.05, 0.07], d);
            pair(v, [0.12, 0.604, 0.82], [0.075, 0.004, 0.085], d);
            b(v, [0.0, 0.67, 0.92], [0.045, 0.01, 0.028], d);
            for z in [0.36, -0.44] {
                pair(v, [0.25, 0.84, z], [0.12, 0.17, 0.12], d);
            }
        }
    }
}

fn panda_face(v: &mut Vec<Raw>, pose: u8) {
    match pose {
        0 => eyes(v, 0.12, 0.9, 1.006, 0.032, [40, 34, 32]),
        1 => eyes(v, 0.12, 1.46, 0.29, 0.032, [40, 34, 32]),
        _ => {
            pair(v, [0.12, 0.61, 0.82], [0.03, 0.004, 0.034], WHITE);
            pair(v, [0.12, 0.614, 0.82], [0.018, 0.004, 0.022], BLACK);
        }
    }
}

fn panda(v: &mut Vec<Raw>, pose: u8) {
    panda_pale(v, pose);
    panda_dark(v, pose);
    panda_face(v, pose);
}

/// Les pieces du modele du panda dans une pose : le pelage blanc, les parties sombres, le visage.
pub fn panda_parts(pose: u8) -> [std::ops::Range<usize>; 3] {
    let mut v = Vec::new();
    panda_pale(&mut v, pose);
    let pale = v.len();
    panda_dark(&mut v, pose);
    let dark = v.len();
    panda_face(&mut v, pose);
    [0..pale, pale..dark, dark..v.len()]
}

/// Les teintes du panda selon le caractere qui se montre (`shared::panda`) : ses parties sombres, son blanc. Le
/// chairo est brun et creme, les autres noir et blanc.
pub fn panda_tints(gene: u8) -> ([u8; 3], [u8; 3]) {
    if gene == shared::panda::BROWN {
        ([142, 96, 62], [238, 220, 194])
    } else {
        ([50, 46, 54], [255, 255, 255])
    }
}

/// Le higuma, l'ours brun d'Hokkaido : un gros corps brun, le garrot bossu, une tete ronde aux petites oreilles,
/// le museau clair, de larges pattes plus sombres. Dresse, il se tient sur ses pattes arriere, les bras leves.
fn higuma(v: &mut Vec<Raw>, standing: bool) {
    let (fur, dark, muzzle, inner) = ([128, 86, 58], [76, 50, 36], [204, 168, 126], [92, 60, 44]);
    let iris = [44, 30, 22];
    if !standing {
        b(v, [0.0, 0.86, -0.05], [0.42, 0.36, 0.72], fur);
        b(v, [0.0, 1.12, 0.38], [0.38, 0.14, 0.26], fur);
        b(v, [0.0, 1.0, 0.88], [0.26, 0.22, 0.22], fur);
        b(v, [0.0, 0.92, 1.14], [0.13, 0.1, 0.07], muzzle);
        b(v, [0.0, 0.97, 1.215], [0.05, 0.035, 0.01], BLACK);
        pair(v, [0.2, 1.24, 0.82], [0.07, 0.07, 0.04], fur);
        pair(v, [0.2, 1.24, 0.862], [0.04, 0.04, 0.004], inner);
        eyes(v, 0.12, 1.06, 1.102, 0.035, iris);
        b(v, [0.0, 1.0, -0.8], [0.06, 0.06, 0.04], fur);
        for (z, phase) in [(0.45, 1), (-0.5, -1)] {
            legs(v, [0.26, 0.27, z], [0.13, 0.27, 0.13], fur, phase);
            feet(v, [0.26, 0.03, z + 0.02], [0.14, 0.03, 0.15], dark, phase, 0.54);
        }
    } else {
        b(v, [0.0, 1.3, -0.1], [0.42, 0.62, 0.36], fur);
        b(v, [0.0, 1.62, 0.12], [0.3, 0.26, 0.16], fur);
        b(v, [0.0, 2.16, 0.02], [0.26, 0.22, 0.22], fur);
        b(v, [0.0, 2.08, 0.3], [0.13, 0.1, 0.07], muzzle);
        b(v, [0.0, 2.13, 0.375], [0.05, 0.035, 0.01], BLACK);
        pair(v, [0.2, 2.4, -0.04], [0.07, 0.07, 0.04], fur);
        pair(v, [0.2, 2.4, 0.002], [0.04, 0.04, 0.004], inner);
        eyes(v, 0.12, 2.22, 0.262, 0.035, iris);
        pair_r(v, [0.42, 1.78, 0.3], [0.12, 0.3, 0.12], fur, [-60.0, 0.0, 0.0]);
        pair(v, [0.42, 1.98, 0.56], [0.13, 0.09, 0.1], dark);
        pair(v, [0.24, 0.35, -0.1], [0.14, 0.35, 0.15], fur);
        pair(v, [0.24, 0.03, 0.0], [0.15, 0.03, 0.18], dark);
    }
}

/// Le gama, la grenouille : un corps trapu et sa peau (peinte claire, teinte au dessin selon sa robe), les yeux
/// ronds sur le dessus de la tete, le ventre creme, les joues roses ; ses grandes pattes arriere repliees.
const GAMA_SKIN: Col = [236, 236, 236];

fn gama_skin(v: &mut Vec<Raw>) {
    let s = GAMA_SKIN;
    b(v, [0.0, 0.16, 0.0], [0.2, 0.12, 0.24], s);
    b(v, [0.0, 0.24, 0.2], [0.21, 0.09, 0.12], s);
    pair(v, [0.12, 0.36, 0.2], [0.065, 0.06, 0.06], s);
    pair_r(v, [0.2, 0.08, -0.12], [0.06, 0.07, 0.14], s, [0.0, 15.0, 0.0]);
    legs(v, [0.14, 0.05, 0.18], [0.04, 0.05, 0.04], s, 1);
}

fn gama_face(v: &mut Vec<Raw>) {
    b(v, [0.0, 0.035, 0.02], [0.17, 0.008, 0.2], [244, 232, 196]);
    b(v, [0.0, 0.2, 0.322], [0.15, 0.006, 0.004], [60, 40, 36]);
    pair(v, [0.16, 0.25, 0.322], [0.03, 0.015, 0.003], [240, 150, 160]);
    eyes(v, 0.12, 0.37, 0.262, 0.042, BLACK);
}

fn gama(v: &mut Vec<Raw>) {
    gama_skin(v);
    gama_face(v);
}

/// Les pieces du modele du gama : sa peau, son visage et son ventre.
pub fn gama_parts() -> [std::ops::Range<usize>; 2] {
    let mut v = Vec::new();
    gama_skin(&mut v);
    let skin = v.len();
    gama_face(&mut v);
    [0..skin, skin..v.len()]
}

/// La teinte de chaque robe du gama (`mobs::gama`) : temperee (brun-orange), chaude (creme), froide (verte).
pub const GAMA_TINTS: [[u8; 3]; 3] = [[214, 134, 74], [240, 228, 200], [112, 172, 98]];

/// L'otamajakushi, le tetard : une tete ronde brun sombre, deux petits yeux, une queue fine.
fn otama(v: &mut Vec<Raw>) {
    b(v, [0.0, 0.1, 0.06], [0.1, 0.08, 0.1], [62, 50, 42]);
    r(v, [0.0, 0.1, -0.14], [0.015, 0.06, 0.12], [94, 78, 62], [0.0, 0.0, 0.0]);
    pair(v, [0.06, 0.13, 0.162], [0.02, 0.02, 0.004], WHITE);
    pair(v, [0.06, 0.128, 0.166], [0.011, 0.011, 0.003], BLACK);
}

/// La komori, la chauve-souris : un petit corps de fourrure brun prune, de grandes oreilles roses dedans, de grands
/// yeux ambre, deux crocs ; en vol, ses ailes de membrane deployees ; suspendue, la tete en bas, ailes repliees.
fn komori(v: &mut Vec<Raw>, hanging: bool) {
    let (fur, wing, inner, iris) = ([74, 58, 70], [104, 76, 98], [226, 156, 176], [232, 176, 64]);
    if !hanging {
        b(v, [0.0, 0.5, 0.0], [0.09, 0.11, 0.08], fur);
        b(v, [0.0, 0.66, 0.02], [0.09, 0.08, 0.08], fur);
        pair_r(v, [0.06, 0.79, 0.02], [0.03, 0.06, 0.015], fur, [0.0, 0.0, -15.0]);
        pair(v, [0.06, 0.78, 0.036], [0.016, 0.035, 0.002], inner);
        eyes(v, 0.04, 0.67, 0.102, 0.024, iris);
        pair(v, [0.025, 0.6, 0.102], [0.006, 0.012, 0.002], WHITE);
        pair_r(v, [0.25, 0.55, -0.02], [0.17, 0.01, 0.1], wing, [0.0, 0.0, 10.0]);
        pair_r(v, [0.43, 0.6, -0.05], [0.05, 0.01, 0.07], wing, [0.0, 0.0, 20.0]);
        pair(v, [0.04, 0.38, -0.03], [0.02, 0.03, 0.02], fur);
    } else {
        pair(v, [0.04, 0.88, 0.0], [0.02, 0.02, 0.02], fur);
        b(v, [0.0, 0.74, 0.0], [0.09, 0.11, 0.08], fur);
        b(v, [0.0, 0.56, 0.0], [0.09, 0.08, 0.08], fur);
        pair_r(v, [0.06, 0.43, 0.0], [0.03, 0.05, 0.015], fur, [0.0, 0.0, 15.0]);
        pair(v, [0.06, 0.44, 0.016], [0.016, 0.03, 0.002], inner);
        eyes(v, 0.04, 0.55, 0.082, 0.024, iris);
        pair(v, [0.025, 0.62, 0.082], [0.006, 0.012, 0.002], WHITE);
        pair(v, [0.1, 0.72, 0.0], [0.02, 0.14, 0.09], wing);
    }
}

/// Le koke-shika : le cerf sika, un manteau de mousse sur le dos ; puis ses chapeaux de champignons (peints clairs,
/// teints au dessin : rouges ou bruns), puis leurs pieds et leurs mouchetures.
const KOKE_SPOTS: [(f32, f32, f32); 4] = [(0.13, 1.27, 0.22), (-0.12, 1.27, -0.06), (0.06, 1.27, -0.36), (-0.1, 1.86, 0.66)];

fn koke_body(v: &mut Vec<Raw>) {
    deer(v);
    b(v, [0.0, 1.245, -0.02], [0.27, 0.012, 0.48], [104, 150, 72]);
    for (x, z) in [(0.18, 0.3), (-0.2, -0.24), (0.1, -0.44)] {
        b(v, [x, 1.26, z], [0.06, 0.01, 0.07], [84, 128, 58]);
    }
}

fn koke_caps(v: &mut Vec<Raw>) {
    for (x, y, z) in KOKE_SPOTS {
        b(v, [x, y + 0.1, z], [0.09, 0.035, 0.09], [236, 236, 236]);
    }
}

fn koke_stems(v: &mut Vec<Raw>) {
    for (x, y, z) in KOKE_SPOTS {
        b(v, [x, y + 0.035, z], [0.03, 0.035, 0.03], [240, 232, 214]);
        b(v, [x + 0.04, y + 0.137, z + 0.02], [0.018, 0.003, 0.018], WHITE);
        b(v, [x - 0.03, y + 0.137, z - 0.04], [0.014, 0.003, 0.014], WHITE);
    }
}

fn koke_shika(v: &mut Vec<Raw>) {
    koke_body(v);
    koke_caps(v);
    koke_stems(v);
}

/// Les pieces du modele du koke-shika : le cerf moussu, les chapeaux, leurs pieds et mouchetures.
pub fn koke_parts() -> [std::ops::Range<usize>; 3] {
    let mut v = Vec::new();
    koke_body(&mut v);
    let body = v.len();
    koke_caps(&mut v);
    let caps = v.len();
    koke_stems(&mut v);
    [0..body, body..caps, caps..v.len()]
}

/// La teinte des chapeaux du koke-shika (`mobs::koke`) : beni-tengu-take rouge, shiitake brun.
pub const KOKE_TINTS: [[u8; 3]; 2] = [[214, 52, 44], [150, 98, 62]];

/// Le baku, la grande bete ancienne qui renifle la terre : un grand corps de fourrure rouge brique, un manteau de
/// mousse verte sur le dos, piquee de touffes de jade ; six pattes sombres ; une grosse tete au long museau souple
/// (la trompe du baku), de petits yeux doux, des oreilles tombantes. En fouille, la tete et le museau plongent
/// jusqu'a terre.
fn baku(v: &mut Vec<Raw>, digging: bool) {
    let (fur, dark, moss, jade, snout, cream) = ([168, 70, 52], [92, 44, 38], [92, 148, 74], [86, 186, 160], [196, 104, 80], [236, 206, 170]);
    let iris = [52, 36, 30];
    b(v, [0.0, 1.02, -0.05], [0.78, 0.42, 0.98], fur);
    b(v, [0.0, 1.46, -0.1], [0.72, 0.04, 0.86], moss);
    for (x, z) in [(0.36, 0.42), (-0.3, -0.18), (0.18, -0.62), (-0.44, 0.5)] {
        b(v, [x, 1.53, z], [0.11, 0.04, 0.11], jade);
    }
    b(v, [0.0, 0.62, 0.02], [0.66, 0.03, 0.82], cream);
    for (z, phase) in [(0.66, 1), (0.0, -1), (-0.66, 1)] {
        legs(v, [0.56, 0.3, z], [0.16, 0.3, 0.16], dark, phase);
    }
    if !digging {
        b(v, [0.0, 1.12, 1.18], [0.44, 0.36, 0.26], fur);
        b(v, [0.0, 1.44, 1.14], [0.3, 0.05, 0.2], moss);
        r(v, [0.0, 0.84, 1.5], [0.16, 0.3, 0.12], snout, [18.0, 0.0, 0.0]);
        b(v, [0.0, 0.56, 1.6], [0.13, 0.06, 0.1], snout);
        pair(v, [0.06, 0.53, 1.705], [0.03, 0.025, 0.004], dark);
        pair_r(v, [0.48, 1.24, 1.08], [0.05, 0.18, 0.1], dark, [0.0, 0.0, 30.0]);
        eyes(v, 0.24, 1.24, 1.442, 0.05, iris);
        pair(v, [0.36, 1.02, 1.442], [0.05, 0.025, 0.004], [232, 150, 150]);
    } else {
        r(v, [0.0, 0.62, 1.2], [0.44, 0.36, 0.26], fur, [40.0, 0.0, 0.0]);
        r(v, [0.0, 0.86, 1.06], [0.3, 0.05, 0.2], moss, [40.0, 0.0, 0.0]);
        r(v, [0.0, 0.2, 1.58], [0.16, 0.22, 0.12], snout, [10.0, 0.0, 0.0]);
        b(v, [0.0, 0.05, 1.64], [0.15, 0.05, 0.13], cream);
        pair_r(v, [0.48, 0.72, 1.06], [0.05, 0.18, 0.1], dark, [40.0, 0.0, 30.0]);
        pair(v, [0.24, 0.6, 1.48], [0.05, 0.006, 0.004], BLACK);
    }
    b(v, [0.0, 1.06, -1.06], [0.1, 0.14, 0.06], dark);
}

/// Le senzankō : un dos cuirasse de plaques ocre en bandes, cerclees de brun ; une petite tete pointue au museau
/// rose, de grandes oreilles, de courtes pattes, une queue cuirassee. Roule, une boule de plaques, la queue
/// enroulee.
fn senzanko(v: &mut Vec<Raw>, rolled: bool) {
    let (plate, band, skin, snout) = ([196, 150, 102], [140, 96, 62], [222, 182, 160], [236, 150, 150]);
    if !rolled {
        b(v, [0.0, 0.34, -0.02], [0.24, 0.18, 0.34], plate);
        for z in [-0.24, -0.08, 0.08, 0.24] {
            b(v, [0.0, 0.53, z], [0.25, 0.02, 0.035], band);
        }
        b(v, [0.0, 0.2, 0.0], [0.2, 0.04, 0.3], skin);
        b(v, [0.0, 0.3, 0.4], [0.1, 0.09, 0.1], skin);
        b(v, [0.0, 0.26, 0.54], [0.05, 0.05, 0.06], skin);
        b(v, [0.0, 0.27, 0.601], [0.03, 0.025, 0.004], snout);
        pair_r(v, [0.08, 0.45, 0.36], [0.04, 0.08, 0.015], skin, [0.0, 0.0, -20.0]);
        pair(v, [0.08, 0.45, 0.376], [0.02, 0.05, 0.003], snout);
        eyes(v, 0.05, 0.33, 0.502, 0.022, BLACK);
        r(v, [0.0, 0.26, -0.48], [0.06, 0.06, 0.16], plate, [-20.0, 0.0, 0.0]);
        for (z, phase) in [(0.2, 1), (-0.2, -1)] {
            legs(v, [0.14, 0.08, z], [0.05, 0.08, 0.05], skin, phase);
        }
    } else {
        b(v, [0.0, 0.3, 0.0], [0.27, 0.27, 0.27], plate);
        for y in [0.16, 0.3, 0.44] {
            b(v, [0.0, y, 0.0], [0.28, 0.025, 0.28], band);
        }
        b(v, [0.0, 0.3, 0.275], [0.08, 0.12, 0.004], band);
        b(v, [0.0, 0.07, 0.24], [0.06, 0.04, 0.05], plate);
    }
}

/// Le kitsune, le renard des forets et des neiges, a la facon des renards d'Inari : un pelage clair (sa robe le
/// teinte au dessin : roux, ou blanc des neiges), une grande queue en panache au bout blanc, la gorge et les joues
/// blanches, de grandes oreilles pointues aux revers sombres, deux marques vermillon au front. Endormi, il se
/// roule en boule, la queue sur le flanc, les yeux clos ; assis, il se dresse sur ses pattes avant.
const KITSUNE_FUR: Col = [242, 238, 232];

fn kitsune_fur(v: &mut Vec<Raw>, pose: u8) {
    let fur = KITSUNE_FUR;
    match pose {
        0 => {
            b(v, [0.0, 0.4, -0.04], [0.15, 0.12, 0.3], fur);
            b(v, [0.0, 0.5, 0.34], [0.14, 0.12, 0.12], fur);
            b(v, [0.0, 0.45, 0.5], [0.06, 0.05, 0.07], fur);
            pair_r(v, [0.08, 0.68, 0.33], [0.045, 0.07, 0.02], fur, [0.0, 0.0, -10.0]);
            r(v, [0.0, 0.42, -0.48], [0.09, 0.09, 0.2], fur, [-25.0, 0.0, 0.0]);
            legs(v, [0.08, 0.14, 0.2], [0.04, 0.14, 0.04], fur, 1);
            legs(v, [0.08, 0.14, -0.24], [0.04, 0.14, 0.04], fur, -1);
        }
        1 => {
            b(v, [0.0, 0.14, -0.02], [0.17, 0.13, 0.27], fur);
            b(v, [0.0, 0.12, 0.3], [0.12, 0.1, 0.1], fur);
            b(v, [0.0, 0.09, 0.44], [0.055, 0.045, 0.05], fur);
            pair_r(v, [0.07, 0.25, 0.26], [0.04, 0.05, 0.02], fur, [-30.0, 0.0, -14.0]);
            r(v, [0.17, 0.1, 0.06], [0.09, 0.09, 0.24], fur, [0.0, -22.0, 0.0]);
        }
        _ => {
            r(v, [0.0, 0.34, 0.0], [0.14, 0.12, 0.22], fur, [-45.0, 0.0, 0.0]);
            b(v, [0.0, 0.66, 0.2], [0.14, 0.12, 0.12], fur);
            b(v, [0.0, 0.61, 0.36], [0.06, 0.05, 0.07], fur);
            pair_r(v, [0.08, 0.84, 0.19], [0.045, 0.07, 0.02], fur, [0.0, 0.0, -10.0]);
            pair(v, [0.07, 0.16, 0.16], [0.04, 0.16, 0.04], fur);
            pair(v, [0.1, 0.1, -0.12], [0.05, 0.1, 0.12], fur);
            r(v, [0.14, 0.08, 0.02], [0.08, 0.08, 0.22], fur, [0.0, 14.0, 0.0]);
        }
    }
}

fn kitsune_marks(v: &mut Vec<Raw>, pose: u8) {
    let (pale, dark, iris, shu) = ([250, 248, 244], [56, 40, 40], [48, 34, 30], [214, 44, 40]);
    match pose {
        0 => {
            b(v, [0.0, 0.29, 0.06], [0.1, 0.02, 0.22], pale);
            b(v, [0.0, 0.42, 0.32], [0.1, 0.06, 0.1], pale);
            b(v, [0.0, 0.41, 0.505], [0.055, 0.02, 0.065], pale);
            b(v, [0.0, 0.47, 0.572], [0.022, 0.016, 0.004], dark);
            pair_r(v, [0.08, 0.68, 0.312], [0.03, 0.05, 0.004], dark, [0.0, 0.0, -10.0]);
            r(v, [0.0, 0.35, -0.62], [0.095, 0.095, 0.06], pale, [-25.0, 0.0, 0.0]);
            eyes(v, 0.06, 0.53, 0.462, 0.026, iris);
            pair(v, [0.035, 0.6, 0.462], [0.012, 0.022, 0.004], shu);
        }
        1 => {
            b(v, [0.0, 0.07, 0.31], [0.1, 0.05, 0.08], pale);
            b(v, [0.0, 0.11, 0.492], [0.018, 0.014, 0.004], dark);
            pair(v, [0.05, 0.15, 0.402], [0.03, 0.006, 0.004], dark);
            pair(v, [0.03, 0.19, 0.402], [0.01, 0.018, 0.004], shu);
            r(v, [0.25, 0.1, 0.27], [0.095, 0.095, 0.06], pale, [0.0, -22.0, 0.0]);
        }
        _ => {
            r(v, [0.0, 0.44, 0.13], [0.09, 0.1, 0.04], pale, [-20.0, 0.0, 0.0]);
            b(v, [0.0, 0.58, 0.18], [0.1, 0.06, 0.1], pale);
            b(v, [0.0, 0.57, 0.365], [0.055, 0.02, 0.065], pale);
            b(v, [0.0, 0.63, 0.432], [0.022, 0.016, 0.004], dark);
            pair_r(v, [0.08, 0.84, 0.172], [0.03, 0.05, 0.004], dark, [0.0, 0.0, -10.0]);
            r(v, [0.18, 0.08, 0.24], [0.085, 0.085, 0.05], pale, [0.0, 14.0, 0.0]);
            eyes(v, 0.06, 0.69, 0.322, 0.026, iris);
            pair(v, [0.035, 0.76, 0.322], [0.012, 0.022, 0.004], shu);
        }
    }
}

/// Les pieces du modele du kitsune (`pose` : 0 debout, 1 endormi, 2 assis) : le pelage, puis ses marques.
pub fn kitsune_parts(pose: u8) -> [std::ops::Range<usize>; 2] {
    let mut v = Vec::new();
    kitsune_fur(&mut v, pose);
    let fur = v.len();
    kitsune_marks(&mut v, pose);
    [0..fur, fur..v.len()]
}

/// La teinte du pelage du kitsune (`mobs::kitsune`) : roux, blanc des neiges.
pub const KITSUNE_TINTS: [[u8; 3]; 2] = [[230, 122, 54], [236, 238, 244]];

/// Le mejiro : un petit oiseau rond au plumage clair (sa robe le teinte au dessin), le cercle blanc autour de
/// l'oeil qui lui donne son nom, un bec court et sombre, de longues plumes de queue, des pattes grises. En vol, ses
/// ailes s'ouvrent et ses pattes se replient.
const MEJIRO_FEATHER: Col = [244, 242, 236];

fn mejiro_feathers(v: &mut Vec<Raw>, flying: bool) {
    let f = MEJIRO_FEATHER;
    let y = if flying { 0.1 } else { 0.0 };
    r(v, [0.0, 0.26 + y, -0.01], [0.09, 0.12, 0.1], f, [if flying { 60.0 } else { 20.0 }, 0.0, 0.0]);
    b(v, [0.0, 0.43 + y, if flying { 0.12 } else { 0.05 }], [0.08, 0.075, 0.075], f);
    b(v, [0.0, 0.52 + y, if flying { 0.1 } else { 0.03 }], [0.03, 0.03, 0.04], f);
    r(v, [0.0, 0.13 + y, if flying { -0.17 } else { -0.13 }], [0.04, 0.015, 0.11], f, [if flying { 10.0 } else { -50.0 }, 0.0, 0.0]);
    if flying {
        pair_r(v, [0.2, 0.3 + y, 0.0], [0.13, 0.015, 0.075], f, [0.0, 0.0, -12.0]);
    } else {
        pair_r(v, [0.1, 0.27, -0.02], [0.015, 0.1, 0.075], f, [20.0, 0.0, 0.0]);
    }
}

fn mejiro_marks(v: &mut Vec<Raw>, flying: bool) {
    let (ring, beak, feet, iris, chest) = ([255, 255, 255], [70, 62, 60], [128, 128, 132], [36, 28, 26], [250, 246, 222]);
    let y = if flying { 0.1 } else { 0.0 };
    let z = if flying { 0.12 } else { 0.05 };
    r(v, [0.0, 0.22 + y, z - 0.025 + if flying { 0.03 } else { 0.0 }], [0.07, 0.08, 0.035], chest, [if flying { 60.0 } else { 20.0 }, 0.0, 0.0]);
    pair(v, [0.081, 0.45 + y, z + 0.015], [0.004, 0.028, 0.028], ring);
    pair(v, [0.083, 0.45 + y, z + 0.015], [0.004, 0.013, 0.013], iris);
    b(v, [0.0, 0.43 + y, z + 0.1], [0.025, 0.02, 0.03], beak);
    if flying {
        pair(v, [0.04, 0.12, -0.06], [0.015, 0.02, 0.04], feet);
    } else {
        pair(v, [0.04, 0.06, 0.0], [0.012, 0.06, 0.012], feet);
        pair(v, [0.04, 0.01, 0.03], [0.02, 0.01, 0.035], feet);
    }
}

/// Les pieces du modele du mejiro : le plumage, puis le cercle de l'oeil, le bec, la gorge et les pattes.
pub fn mejiro_parts(flying: bool) -> [std::ops::Range<usize>; 2] {
    let mut v = Vec::new();
    mejiro_feathers(&mut v, flying);
    let f = v.len();
    mejiro_marks(&mut v, flying);
    [0..f, f..v.len()]
}

/// La teinte du plumage du mejiro (`mobs::mejiro`) : rouge, bleu, vert, bleu clair, gris.
pub const MEJIRO_TINTS: [[u8; 3]; 5] = [[220, 64, 52], [72, 112, 222], [146, 186, 66], [96, 200, 222], [168, 168, 172]];

fn mejiro(v: &mut Vec<Raw>, flying: bool) {
    mejiro_feathers(v, flying);
    mejiro_marks(v, flying);
}

/// Le yamaneko, le chat sauvage d'Iriomote : un pelage fauve seme de taches sombres en bandes, de petites oreilles
/// rondes marquees de blanc au revers, deux raies sombres sur le front, le museau clair, des yeux d'ambre ; une queue
/// epaisse, annelee de sombre.
fn yamaneko(v: &mut Vec<Raw>) {
    let (fur, pale, spot, dark, iris) = ([176, 138, 82], [232, 218, 186], [86, 62, 42], [50, 40, 36], [214, 168, 52]);
    b(v, [0.0, 0.36, -0.02], [0.12, 0.1, 0.29], fur);
    b(v, [0.0, 0.28, 0.02], [0.095, 0.025, 0.21], pale);
    for (x, z) in [(0.121, 0.16), (0.121, -0.02), (0.121, -0.2), (-0.121, 0.08), (-0.121, -0.12)] {
        b(v, [x, 0.38, z], [0.003, 0.035, 0.045], spot);
    }
    for z in [0.1, -0.08, -0.24] {
        b(v, [0.0, 0.461, z], [0.06, 0.003, 0.03], spot);
    }
    b(v, [0.0, 0.5, 0.33], [0.12, 0.1, 0.1], fur);
    b(v, [0.0, 0.46, 0.44], [0.06, 0.04, 0.03], pale);
    b(v, [0.0, 0.48, 0.472], [0.014, 0.011, 0.004], dark);
    pair(v, [0.025, 0.58, 0.432], [0.008, 0.03, 0.002], spot);
    pair(v, [0.08, 0.62, 0.32], [0.035, 0.035, 0.02], fur);
    pair(v, [0.08, 0.62, 0.298], [0.02, 0.02, 0.003], pale);
    eyes(v, 0.05, 0.52, 0.434, 0.028, iris);
    r(v, [0.0, 0.42, -0.44], [0.04, 0.04, 0.16], fur, [-20.0, 0.0, 0.0]);
    for k in 0..3 {
        r(v, [0.0, 0.405 - 0.035 * k as f32, -0.36 - 0.1 * k as f32], [0.043, 0.043, 0.014], dark, [-20.0, 0.0, 0.0]);
    }
    legs(v, [0.07, 0.13, 0.19], [0.04, 0.13, 0.04], fur, 1);
    legs(v, [0.07, 0.13, -0.2], [0.04, 0.13, 0.04], fur, -1);
}

/// L'iruka, le dauphin : un long corps gris bleute au ventre clair, un rostre court et rond, un melon bombe, une
/// nageoire dorsale en faucille, deux pectorales, une queue fine et ses deux lobes a plat.
fn iruka(v: &mut Vec<Raw>) {
    let (skin, belly, dark, eye) = ([104, 128, 150], [214, 222, 228], [70, 88, 108], [30, 34, 44]);
    b(v, [0.0, 0.3, 0.0], [0.2, 0.17, 0.36], skin);
    b(v, [0.0, 0.17, 0.02], [0.16, 0.04, 0.3], belly);
    b(v, [0.0, 0.475, -0.04], [0.12, 0.012, 0.26], dark);
    b(v, [0.0, 0.31, 0.43], [0.16, 0.13, 0.08], skin);
    b(v, [0.0, 0.4, 0.42], [0.11, 0.04, 0.06], dark);
    b(v, [0.0, 0.24, 0.56], [0.06, 0.04, 0.07], skin);
    b(v, [0.0, 0.205, 0.55], [0.055, 0.012, 0.06], belly);
    pair(v, [0.161, 0.33, 0.46], [0.002, 0.025, 0.025], eye);
    pair(v, [0.162, 0.34, 0.465], [0.002, 0.008, 0.008], belly);
    r(v, [0.0, 0.54, -0.06], [0.025, 0.1, 0.08], dark, [-30.0, 0.0, 0.0]);
    r(v, [0.22, 0.18, 0.18], [0.1, 0.02, 0.06], dark, [0.0, 30.0, -25.0]);
    r(v, [-0.22, 0.18, 0.18], [0.1, 0.02, 0.06], dark, [0.0, -30.0, 25.0]);
    r(v, [0.0, 0.31, -0.48], [0.1, 0.1, 0.14], skin, [8.0, 0.0, 0.0]);
    b(v, [0.0, 0.32, -0.66], [0.04, 0.045, 0.06], skin);
    b(v, [0.0, 0.32, -0.75], [0.24, 0.02, 0.06], dark);
}

/// La peau de l'osanshouo, blanche pour prendre la teinte de sa robe ; ses branchies, un ton plus sombre.
const OSANSHOUO_SKIN: Col = [246, 244, 242];
const OSANSHOUO_GILL: Col = [196, 176, 180];

/// La teinte de la robe de l'osanshouo (`mobs::osanshouo`) : rose, brune, doree, cyan, bleue.
pub const OSANSHOUO_TINTS: [[u8; 3]; 5] = [[248, 176, 206], [150, 106, 74], [240, 192, 62], [196, 236, 242], [84, 104, 222]];

/// L'osanshouo, la salamandre : un corps plat et long, une tete large, trois branchies en plumet de chaque cote, de
/// courtes pattes, une longue queue en nageoire. Il fait le mort couche sur le dos.
fn osanshouo_skin(v: &mut Vec<Raw>) {
    let (s, g) = (OSANSHOUO_SKIN, OSANSHOUO_GILL);
    b(v, [0.0, 0.14, 0.0], [0.13, 0.08, 0.24], s);
    b(v, [0.0, 0.225, -0.02], [0.012, 0.025, 0.2], g);
    b(v, [0.0, 0.16, 0.33], [0.17, 0.1, 0.1], s);
    for (y, a) in [(0.26, 35.0), (0.19, 0.0), (0.11, -35.0)] {
        r(v, [0.2, y, 0.3], [0.07, 0.016, 0.016], g, [0.0, 0.0, a]);
        r(v, [-0.2, y, 0.3], [0.07, 0.016, 0.016], g, [0.0, 0.0, -a]);
    }
    b(v, [0.0, 0.15, -0.36], [0.05, 0.05, 0.14], s);
    b(v, [0.0, 0.15, -0.5], [0.012, 0.1, 0.18], g);
    legs(v, [0.15, 0.04, 0.15], [0.035, 0.04, 0.035], s, 1);
    legs(v, [0.15, 0.04, -0.17], [0.035, 0.04, 0.035], s, -1);
}

fn osanshouo_marks(v: &mut Vec<Raw>) {
    pair(v, [0.171, 0.19, 0.38], [0.003, 0.025, 0.025], BLACK);
    b(v, [0.0, 0.1, 0.431], [0.08, 0.006, 0.003], [96, 60, 72]);
}

/// Couche sur le dos : chaque piece retournee sous le plan du milieu, sans pattes qui marchent.
fn belly_up(v: &mut [Raw]) {
    for p in v.iter_mut() {
        p.c.y = 0.32 - p.c.y;
        p.pivot.y = 0.32 - p.pivot.y;
        p.rot.x = -p.rot.x;
        p.rot.z = -p.rot.z;
        p.pivot = p.c;
        p.leg = 0;
    }
}

/// Les pieces du modele de l'osanshouo : la peau et les branchies, puis les yeux et la bouche.
pub fn osanshouo_parts(dead: bool) -> [std::ops::Range<usize>; 2] {
    let mut v = Vec::new();
    osanshouo(&mut v, dead);
    let mut skin = Vec::new();
    osanshouo_skin(&mut skin);
    [0..skin.len(), skin.len()..v.len()]
}

fn osanshouo(v: &mut Vec<Raw>, dead: bool) {
    let from = v.len();
    osanshouo_skin(v);
    osanshouo_marks(v);
    if dead {
        belly_up(&mut v[from..]);
    }
}

/// L'omugai, le nautile : une grande coquille enroulee, blanche rayee de brun roux, son ombilic sombre ; devant,
/// son corps sous un capuchon brun, deux yeux ronds, et une couronne de tentacules.
fn omugai(v: &mut Vec<Raw>) {
    nautilus(v, [[240, 232, 214], [170, 84, 52], [92, 60, 48], [214, 168, 138], [132, 82, 58], [226, 186, 156]]);
}

/// Le kusare-omugai, le nautile mort-vivant : la coquille ternie et verdie, fendue et trouee, la chair blafarde, des
/// yeux qui luisent ; des algues qui pendent. Le sango-omugai, des mers chaudes, porte des touffes de corail.
fn kusare_omugai(v: &mut Vec<Raw>, coral: bool) {
    nautilus(v, [[176, 186, 164], [78, 100, 74], [52, 60, 50], [150, 174, 140], [92, 108, 82], [168, 190, 150]]);
    // Les trous et les fentes de la coquille.
    for (y, z) in [(0.66, -0.3), (0.36, 0.04), (0.78, 0.1)] {
        pair(v, [0.302, y, z], [0.004, 0.05, 0.06], [40, 46, 40]);
    }
    r(v, [0.0, 0.942, -0.22], [0.012, 0.004, 0.12], [40, 46, 40], [0.0, 25.0, 0.0]);
    // Les yeux qui luisent.
    pair(v, [0.243, 0.455, 0.405], [0.003, 0.03, 0.03], [120, 240, 200]);
    // Des algues qui pendent sous la coquille.
    for (x, z, l) in [(0.18, -0.3, 0.12), (-0.12, -0.2, 0.09), (0.02, -0.42, 0.14)] {
        b(v, [x, 0.1 - l * 0.5 + 0.06, z], [0.015, l, 0.015], [60, 120, 70]);
    }
    if coral {
        // Les touffes de corail : corne rose, cerveau orange, eventail violet.
        for (c, h, col) in [([0.12, 0.98, -0.2], [0.05, 0.06, 0.05], [236, 108, 150]), ([-0.1, 0.98, 0.0], [0.06, 0.04, 0.06], [246, 150, 70]), ([0.31, 0.7, -0.26], [0.03, 0.07, 0.06], [170, 96, 200]), ([-0.31, 0.3, -0.1], [0.03, 0.05, 0.05], [236, 108, 150])] {
            b(v, c, h, col);
        }
        r(v, [0.12, 1.06, -0.2], [0.015, 0.05, 0.015], [236, 108, 150], [0.0, 0.0, 25.0]);
        r(v, [0.16, 1.05, -0.17], [0.015, 0.04, 0.015], [236, 108, 150], [0.0, 0.0, -30.0]);
    }
}

/// Le corps d'un nautile, de ces couleurs : coquille, rayures, ombilic, chair, capuchon, tentacules.
fn nautilus(v: &mut Vec<Raw>, [shell, stripe, navel, skin, hood, tent]: [Col; 6]) {
    b(v, [0.0, 0.52, -0.08], [0.3, 0.42, 0.38], shell);
    for (y, z, a) in [(0.8, 0.12, 30.0), (0.86, -0.12, 0.0), (0.72, -0.34, -40.0), (0.4, -0.44, -80.0), (0.18, -0.26, 60.0)] {
        r(v, [0.301, y, z], [0.004, 0.16, 0.05], stripe, [a, 0.0, 0.0]);
        r(v, [-0.301, y, z], [0.004, 0.16, 0.05], stripe, [a, 0.0, 0.0]);
    }
    for z in [0.1, -0.1, -0.3] {
        b(v, [0.0, 0.941, z], [0.2, 0.003, 0.05], stripe);
    }
    pair(v, [0.302, 0.5, -0.1], [0.003, 0.09, 0.09], navel);
    b(v, [0.0, 0.42, 0.36], [0.24, 0.22, 0.1], skin);
    b(v, [0.0, 0.6, 0.38], [0.26, 0.08, 0.13], hood);
    pair(v, [0.241, 0.45, 0.4], [0.003, 0.045, 0.045], BLACK);
    pair(v, [0.242, 0.465, 0.415], [0.002, 0.014, 0.014], WHITE);
    for (x, y) in [(-0.16, 0.36), (-0.05, 0.34), (0.06, 0.34), (0.17, 0.36), (-0.11, 0.24), (0.0, 0.22), (0.11, 0.24)] {
        r(v, [x, y, 0.56], [0.025, 0.025, 0.12], tent, [20.0, 0.0, 0.0]);
    }
}

/// Le kesaran-pasaran : une boule de duvet blanc ebouriffee, deux yeux noirs et des joues roses ; deux petites pattes
/// devant, pour tenir ce qu'on lui confie.
fn kesaran(v: &mut Vec<Raw>) {
    let (fluff, shade, cheek, mouth) = ([250, 250, 246], [222, 230, 240], [246, 172, 182], [176, 96, 106]);
    b(v, [0.0, 0.34, 0.0], [0.16, 0.16, 0.16], fluff);
    // Les touffes qui depassent de partout.
    r(v, [0.0, 0.52, 0.0], [0.06, 0.04, 0.06], fluff, [0.0, 45.0, 0.0]);
    r(v, [0.04, 0.56, -0.02], [0.012, 0.05, 0.012], fluff, [-20.0, 0.0, -25.0]);
    pair_r(v, [0.17, 0.4, 0.0], [0.03, 0.06, 0.07], fluff, [0.0, 0.0, 20.0]);
    pair_r(v, [0.16, 0.24, -0.05], [0.03, 0.05, 0.05], shade, [0.0, 0.0, -25.0]);
    r(v, [0.0, 0.36, -0.17], [0.08, 0.08, 0.03], fluff, [15.0, 0.0, 0.0]);
    r(v, [0.0, 0.17, 0.0], [0.1, 0.03, 0.1], shade, [0.0, 45.0, 0.0]);
    pair_r(v, [0.07, 0.14, 0.05], [0.015, 0.05, 0.015], shade, [20.0, 0.0, 15.0]);
    // Son visage.
    pair(v, [0.06, 0.37, 0.161], [0.022, 0.032, 0.003], BLACK);
    pair(v, [0.066, 0.385, 0.163], [0.008, 0.008, 0.002], WHITE);
    pair(v, [0.105, 0.31, 0.161], [0.026, 0.012, 0.002], cheek);
    b(v, [0.0, 0.3, 0.161], [0.012, 0.007, 0.002], mouth);
    // Ses pattes, tendues devant.
    pair(v, [0.09, 0.22, 0.16], [0.03, 0.03, 0.05], shade);
}

/// Le yoroi-kake : un socle de laque noire filete de vermillon, deux pieds et deux montants de bois, la traverse des
/// hanches, la barre des epaules laquee de vermillon, le col et son pommeau noir (les pieces d'armure se posent
/// dessus comme sur un joueur).
fn yoroi_kake(v: &mut Vec<Raw>) {
    let (lacquer, vermilion, wood, dark) = ([40, 34, 40], [192, 57, 43], [150, 100, 58], [112, 72, 40]);
    b(v, [0.0, 0.03, 0.0], [0.375, 0.03, 0.375], lacquer);
    b(v, [0.0, 0.062, 0.0], [0.33, 0.004, 0.33], vermilion);
    b(v, [0.0, 0.065, 0.0], [0.3, 0.004, 0.3], lacquer);
    pair(v, [0.12, 0.41, 0.0], [0.055, 0.345, 0.055], wood);
    b(v, [0.0, 0.79, 0.0], [0.25, 0.055, 0.06], dark);
    pair(v, [0.09, 1.08, 0.0], [0.05, 0.29, 0.05], wood);
    b(v, [0.0, 1.42, 0.0], [0.375, 0.08, 0.085], vermilion);
    pair(v, [0.375, 1.42, 0.0], [0.012, 0.085, 0.09], lacquer);
    b(v, [0.0, 1.66, 0.0], [0.055, 0.17, 0.055], wood);
    b(v, [0.0, 1.88, 0.0], [0.075, 0.07, 0.075], lacquer);
}

/// Le zabuton : un coussin carre et rebondi, d'etoffe claire (sa couleur le teinte tout entier), pique au milieu
/// d'un bouton de fil, quatre glands aux coins.
fn zabuton(v: &mut Vec<Raw>) {
    let (cloth, seam, tuft) = ([246, 244, 238], [222, 218, 208], [200, 194, 182]);
    b(v, [0.0, 0.09, 0.0], [0.46, 0.09, 0.46], cloth);
    b(v, [0.0, 0.19, 0.0], [0.42, 0.03, 0.42], cloth);
    b(v, [0.0, 0.09, 0.0], [0.47, 0.012, 0.47], seam);
    b(v, [0.0, 0.225, 0.0], [0.05, 0.012, 0.05], tuft);
    for (x, z) in [(0.45, 0.45), (-0.45, 0.45), (0.45, -0.45), (-0.45, -0.45)] {
        b(v, [x, 0.08, z], [0.035, 0.05, 0.035], tuft);
    }
}

/// L'ittan-momen : un grand ballot d'etoffe de coton blanc, rebondi et doux, ceint d'un obi rose noue derriere,
/// un visage d'anime sur le devant (grands yeux brillants, joues roses, petite bouche), des coins qui rebiquent en
/// touffes, et neuf bandes d'etoffe qui flottent dessous et ondulent quand il avance.
fn ittan_momen(v: &mut Vec<Raw>) {
    let (cloth, shade, fold, obi, knot, cheek, mouth) =
        ([250, 248, 240], [228, 226, 218], [238, 234, 222], [236, 150, 168], [214, 116, 140], [248, 168, 184], [170, 84, 100]);
    // Le ballot, un peu plus large que haut, et le pli du dessus.
    b(v, [0.0, 2.1, 0.0], [1.9, 1.85, 1.9], cloth);
    b(v, [0.0, 3.98, 0.0], [1.7, 0.06, 1.7], fold);
    b(v, [0.0, 0.22, 0.0], [1.75, 0.04, 1.75], shade);
    // Les coins qui rebiquent.
    for (x, z) in [(1.8, 1.8), (-1.8, 1.8), (1.8, -1.8), (-1.8, -1.8)] {
        r(v, [x, 3.92, z], [0.22, 0.14, 0.22], fold, [0.0, 45.0, 0.0]);
    }
    // L'obi, tout autour, et son noeud derriere.
    b(v, [0.0, 1.3, 0.0], [1.93, 0.22, 1.93], obi);
    b(v, [0.0, 1.3, -2.0], [0.3, 0.26, 0.08], knot);
    pair_r(v, [0.42, 1.32, -2.02], [0.26, 0.18, 0.05], obi, [0.0, 0.0, 18.0]);
    pair_r(v, [0.22, 0.9, -2.0], [0.09, 0.3, 0.03], knot, [0.0, 0.0, 12.0]);
    // Le visage, sur le devant.
    pair(v, [0.62, 2.55, 1.905], [0.26, 0.4, 0.01], BLACK);
    pair(v, [0.7, 2.7, 1.912], [0.1, 0.12, 0.01], WHITE);
    pair(v, [0.54, 2.38, 1.912], [0.05, 0.05, 0.01], WHITE);
    pair(v, [1.12, 2.0, 1.905], [0.24, 0.1, 0.01], cheek);
    b(v, [0.0, 2.02, 1.905], [0.12, 0.05, 0.01], mouth);
    pair(v, [0.62, 3.08, 1.905], [0.2, 0.03, 0.01], shade);
    // Les neuf bandes d'etoffe qui flottent dessous.
    let strip = [0.17, 0.55, 0.06];
    legs(v, [1.2, -0.3, 1.2], strip, cloth, 1);
    legs(v, [1.2, -0.42, -1.2], strip, fold, -1);
    legs(v, [0.0001, -0.5, 1.25], strip, cloth, -1);
    legs(v, [1.25, -0.36, 0.0], strip, fold, 1);
    b(v, [0.0, -0.3, 0.0], [0.17, 0.5, 0.06], cloth);
}

fn kitsune(v: &mut Vec<Raw>, pose: u8) {
    kitsune_fur(v, pose);
    kitsune_marks(v, pose);
}

pub fn raw(index: usize) -> Vec<Raw> {
    let mut v = Vec::new();
    match index as u32 {
        COW => deer(&mut v),
        PIG => boar(&mut v),
        SHEEP => tanuki(&mut v),
        CHICKEN => crane(&mut v),
        BEE => bee(&mut v),
        ZOMBIE => oni(&mut v),
        SKELETON => samurai(&mut v),
        SPIDER => tsuchigumo(&mut v),
        BOMBYX => lantern(&mut v),
        SHADE => yurei(&mut v),
        BRAISIER => wanyudo(&mut v, false),
        WANYUDO_LIT => wanyudo(&mut v, true),
        GASHADOKURO => gashadokuro(&mut v),
        YAMA_INOSHISHI => yama_inoshishi(&mut v),
        TATARIGAMI => tatarigami(&mut v),
        INOSHISHI_BITO => inoshishi_bito(&mut v, false),
        INOSHISHI_MUSHA => inoshishi_bito(&mut v, true),
        YOGAN_GANI => yogan_gani(&mut v, false),
        YOGAN_GANI_COLD => yogan_gani(&mut v, true),
        WYRM => ryujin(&mut v),
        CART => cart(&mut v),
        VILLAGER => villager(&mut v),
        BOAT => boat(&mut v),
        29 => ikada(&mut v),
        OKAMI => okami(&mut v),
        NEKO => neko(&mut v),
        UMA => uma(&mut v),
        ROBA => roba(&mut v),
        RABA => raba(&mut v),
        KAMOSHIKA => kamoshika(&mut v),
        RAKUDA => rakuda(&mut v),
        MIIRA_RAKUDA => miira_rakuda(&mut v),
        IO_MOCHI => io_mochi(&mut v),
        IO_MOCHI_FULL => io_mochi_full(&mut v),
        NIO => nio(&mut v),
        YUKI_DARUMA => yuki_daruma(&mut v, false),
        YUKI_DARUMA_BARE => yuki_daruma(&mut v, true),
        GYOSHONIN => gyoshonin(&mut v),
        NOBUSHI => nobushi(&mut v, false),
        NOBUSHI_TAISHO => nobushi(&mut v, true),
        SANZOKU => sanzoku(&mut v),
        ONMYOJI => onmyoji(&mut v),
        SHIKIGAMI => shikigami(&mut v),
        KIBA => kiba(&mut v),
        USHI_ONI => ushi_oni(&mut v),
        GAKI => gaki(&mut v),
        OKUBI => okubi(&mut v, false),
        OKUBI_FIRE => okubi(&mut v, true),
        YOGAN_NUPPE => yogan_nuppe(&mut v),
        SHACHIHOKO => shachihoko(&mut v, 1.0, [[72, 156, 140], [232, 186, 62], [36, 92, 86], [250, 236, 196]]),
        O_SHACHIHOKO => shachihoko(&mut v, 2.35, [[214, 206, 176], [196, 162, 88], [132, 124, 104], [255, 248, 226]]),
        HONE_UMA => hone_uma(&mut v),
        KUSARE_UMA => kusare_uma(&mut v),
        k if (KARAKURI..KARAKURI + 4).contains(&k) => karakuri(&mut v, (k - KARAKURI) as usize),
        IKA => ika(&mut v, false),
        HOTARU_IKA => ika(&mut v, true),
        SABA => saba(&mut v),
        SAKE => sake(&mut v),
        FUGU => fugu(&mut v),
        FUGU_PUFFED => fugu_puffed(&mut v),
        NETTAIGYO => tropical(&mut v, 0),
        NETTAIGYO_LARGE => tropical(&mut v, 1),
        USAGI => usagi(&mut v),
        YAGI => yagi(&mut v),
        UMIGAME => umigame(&mut v),
        PANDA => panda(&mut v, 0),
        PANDA_SITTING => panda(&mut v, 1),
        PANDA_LYING => panda(&mut v, 2),
        HIGUMA => higuma(&mut v, false),
        HIGUMA_STANDING => higuma(&mut v, true),
        GAMA => gama(&mut v),
        OTAMA => otama(&mut v),
        KOMORI => komori(&mut v, false),
        KOMORI_HANGING => komori(&mut v, true),
        KOKE_SHIKA => koke_shika(&mut v),
        BAKU => baku(&mut v, false),
        BAKU_DIGGING => baku(&mut v, true),
        SENZANKO => senzanko(&mut v, false),
        SENZANKO_ROLLED => senzanko(&mut v, true),
        KITSUNE => kitsune(&mut v, 0),
        KITSUNE_SLEEPING => kitsune(&mut v, 1),
        KITSUNE_SITTING => kitsune(&mut v, 2),
        MEJIRO => mejiro(&mut v, false),
        MEJIRO_FLYING => mejiro(&mut v, true),
        YAMANEKO => yamaneko(&mut v),
        IRUKA => iruka(&mut v),
        OSANSHOUO => osanshouo(&mut v, false),
        OSANSHOUO_DEAD => osanshouo(&mut v, true),
        OMUGAI => omugai(&mut v),
        KESARAN => kesaran(&mut v),
        SUNA_ONI => suna_oni(&mut v),
        FUNAYUREI => funayurei(&mut v),
        YUKI_BUSHI => yuki_bushi(&mut v),
        DORO_BUSHI => doro_bushi(&mut v),
        KARE_BUSHI => kare_bushi(&mut v),
        JOROGUMO => jorogumo(&mut v),
        NUPPEPPO => nuppeppo(&mut v),
        YAMAUBA => yamauba(&mut v),
        ISHI_MUSHI => ishi_mushi(&mut v),
        TAMA_MUSHI => tama_mushi(&mut v),
        REISEKI => reiseki(&mut v),
        SAZAE_ONI => sazae_oni(&mut v),
        OROCHI => orochi(&mut v),
        KURAONI => kuraoni(&mut v),
        YOROI_KAKE => yoroi_kake(&mut v),
        ZABUTON => zabuton(&mut v),
        MAKURA => makura_gaeshi(&mut v),
        TSUKIMONO => tsukimono(&mut v),
        KODAMA_MOB => kodama(&mut v),
        KAMAITACHI => kamaitachi(&mut v),
        KUSARE_OMUGAI => kusare_omugai(&mut v, false),
        SANGO_OMUGAI => kusare_omugai(&mut v, true),
        ITTAN_MOMEN => ittan_momen(&mut v),
        _ => player(&mut v),
    }
    v
}

/// Rangee des cases de modeles sur la troisieme page de l'atlas, sous ses huit rangees de tuiles.
pub const PAGE3_MODEL_Y: usize = 2 * AT + 8 * crate::atlas::TILE;
/// Rangee des cases de modeles sur la cinquieme page : sous les quatre rangees de cases d'objets (six rangees de
/// tuiles), soit a la rangee de tuiles 22 ; deux rangees de cases, jusqu'a la rangee 30.
pub const PAGE5_MODEL_Y: usize = crate::items3d::PAGE5_Y + 6 * crate::atlas::TILE;

/// Coin haut-gauche de la case d'atlas d'un modele. Le yurei et le villageois, dont les textures recouvraient
/// des tuiles de la premiere page, et les modeles venus ensuite ont leur case sur la troisieme.
pub fn cell_origin(index: usize) -> (usize, usize) {
    let page3 = |k: usize| ((k % 8) * CELL, PAGE3_MODEL_Y + (k / 8) * CELL);
    match index {
        // Plus de case libre de quatre sur quatre : l'ittan-momen prend trois rangees de tuiles libres de la
        // troisieme page (`cell_height`).
        116 => (0, 2 * AT + 25 * crate::atlas::TILE),
        8 => page3(0),
        13 => page3(1),
        // La rangee sous les six premieres est prise par des icones : le raba et les suivants vont deux rangees
        // plus bas.
        // La troisieme page est pleine : le modele 52 et les suivants vont sur la cinquieme, sous les cases
        // d'objets (`items3d::PAGE5_Y`), deux rangees de huit.
        // La cinquieme page est pleine a son tour : le modele 68 et les suivants vont sur la sixieme, huit par rangee.
        i if i >= 68 => ((i - 68) % 8 * CELL, 5 * AT + (i - 68) / 8 * CELL),
        i if i >= 52 => ((i - 52) % 8 * CELL, PAGE5_MODEL_Y + (i - 52) / 8 * CELL),
        i if i >= 20 => page3(i - 4),
        i if i >= 14 => page3(i - 12),
        i => ((i % 8) * CELL, MODEL_Y + (i / 8) * CELL),
    }
}

/// La hauteur de la case d'un modele : toute la case, sauf l'ittan-momen, qui n'a que trois rangees.
pub fn cell_height(index: usize) -> usize {
    match index {
        116 => 3 * crate::atlas::TILE,
        _ => CELL,
    }
}

/// Marge de lecture d'une face large de `size` pixels.
pub fn margin(size: f32) -> f32 {
    (size * 0.25).min(0.5)
}

/// Largeur et hauteur d'une face, en blocs.
fn face_size(h: Vec3, f: usize) -> (f32, f32) {
    match f {
        0 | 1 => (2.0 * h.z, 2.0 * h.y),
        2 | 3 => (2.0 * h.x, 2.0 * h.z),
        _ => (2.0 * h.x, 2.0 * h.y),
    }
}

/// Range les faces d'un modele dans sa case, en rangees ; None si elles n'y tiennent pas a cette densite.
fn pack(parts: &[Raw], density: f32, tall: usize) -> Option<Vec<[[usize; 4]; 6]>> {
    let (mut x, mut y, mut row) = (0usize, 0usize, 0usize);
    let mut out = Vec::new();
    for p in parts {
        let mut rects = [[0usize; 4]; 6];
        for (f, rect) in rects.iter_mut().enumerate() {
            let (fw, fh) = face_size(p.h, f);
            let (w, h) = (((fw * density).ceil() as usize).max(1), ((fh * density).ceil() as usize).max(1));
            if w > CELL || h > CELL {
                return None;
            }
            if x + w > CELL {
                x = 0;
                y += row;
                row = 0;
            }
            if y + h > tall {
                return None;
            }
            *rect = [x, y, w, h];
            x += w;
            row = row.max(h);
        }
        out.push(rects);
    }
    Some(out)
}

/// Peint la texture d'un modele dans l'atlas et renvoie ses boites avec leurs coordonnees de texture.
pub fn bake(img: &mut Img, index: usize, parts: &[Raw]) -> Model {
    bake_at(img, cell_origin(index), cell_height(index), index, parts)
}

/// La meme, dans la case qu'on lui donne (son coin, sa hauteur) ; `index` seme ses meches.
pub fn bake_at(img: &mut Img, (ox, oy): (usize, usize), tall: usize, index: usize, parts: &[Raw]) -> Model {
    // Meme finesse que les blocs (32 pixels par bloc) si le modele tient dans sa case, sinon moins.
    let rects = [32.0, 24.0, 16.0, 12.0, 8.0, 6.0, 4.0, 3.0, 2.0, 1.0]
        .into_iter()
        .find_map(|d| pack(parts, d, tall))
        .unwrap_or_else(|| vec![[[0, 0, 1, 1]; 6]; parts.len()]);
    // Seul le haut de la case, celui que le modele peint, est efface : les tuiles du bas restent.
    let bottom = rects.iter().flatten().map(|r| r[1] + r[3]).max().unwrap_or(0).min(tall);
    for y in 0..bottom {
        for x in 0..CELL {
            img.set_px(ox + x, oy + y, [0, 0, 0, 0]);
        }
    }
    let mut model = Model::default();
    for (k, (p, faces)) in parts.iter().zip(rects).enumerate() {
        let mut uv = [[0f32; 4]; 6];
        for (f, [x, y, w, h]) in faces.into_iter().enumerate() {
            for py in 0..h {
                for px in 0..w {
                    // Pixel art en quatre tons francs : reflet, teinte, ombre, ombre profonde.
                    let seed = index.wrapping_mul(1000).wrapping_add(k * 6 + f) as u32;
                    let big = w >= 8 && h >= 8;
                    let edge = (h as f32 * 0.62) as usize;
                    let mut tone = 1i32;
                    if h > 5 && f != 2 {
                        if py > edge + 1 {
                            tone = 2;
                        } else if py == edge + 1 {
                            // Passage a l'ombre en damier, comme un trame de manga.
                            tone = if (px + py) % 2 == 0 { 2 } else { 1 };
                        } else if py == edge && px % 4 == 0 {
                            tone = 2;
                        }
                    }
                    if big && f != 3 && tone == 1 && py < (h / 8).max(1) {
                        tone = 0;
                    }
                    // Meches : petits traits verticaux de trois pixels, clairs ou sombres.
                    if big {
                        match hash(px as i32, (py / 3) as i32, 0, seed) % 23 {
                            0 => tone -= 1,
                            1 => tone += 1,
                            _ => {}
                        }
                    }
                    // Lisere sombre autour de chaque face.
                    if w >= 6 && h >= 6 && (px == 0 || py == 0 || px == w - 1 || py == h - 1) {
                        tone += 1;
                    }
                    let gain = [116, 100, 82, 64][tone.clamp(0, 3) as usize];
                    let c = |v: u8| (v as i32 * gain / 100).clamp(0, 255) as u8;
                    img.set_px(ox + x + px, oy + y + py, [c(p.color[0]), c(p.color[1]), c(p.color[2]), 255]);
                }
            }
            // Marge d'un demi-pixel pour ne pas lire la face voisine ; moins sur les faces tres fines.
            let (ex, ey) = (margin(w as f32), margin(h as f32));
            let s = AT as f32;
            uv[f] = [
                ((ox + x) as f32 + ex) / s,
                ((oy + y) as f32 + ey) / s,
                ((ox + x + w) as f32 - ex) / s,
                ((oy + y + h) as f32 - ey) / s,
            ];
        }
        model.parts.push(Part { c: p.c, h: p.h, rot: p.rot, pivot: p.pivot, leg: p.leg, uv, role: Role::Whole });
    }
    model
}

/// Construit tous les modeles integres et peint leurs textures dans l'atlas.
pub fn build(img: &mut Img) -> Vec<Model> {
    (0..NAMES.len()).map(|i| bake(img, i, &raw(i))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les textures des modeles de creatures ne tombent sur aucun pixel deja dessine (tuiles, icones, modeles
    /// d'objets) : chaque modele ne remplit que le haut de sa case, dont le bas peut servir a autre chose.
    #[test]
    fn model_textures_overlap_nothing() {
        let mut base = crate::atlas::build();
        let shapes = crate::items3d::build(&mut base);
        crate::items3d::icons(&mut base, &shapes);
        let mut only = Img(vec![0u8; base.0.len()]);
        build(&mut only);
        let mut clash = Vec::new();
        for i in 0..NAMES.len() {
            let (ox, oy) = cell_origin(i);
            let mut tiles = std::collections::BTreeSet::new();
            for y in oy..oy + cell_height(i) {
                for x in ox..ox + CELL {
                    let k = (y * AT + x) * 4 + 3;
                    if only.0[k] > 0 && base.0[k] > 0 {
                        tiles.insert((y / crate::atlas::TILE) * 32 + x / crate::atlas::TILE);
                    }
                }
            }
            if !tiles.is_empty() {
                clash.push(format!("{} sur les tuiles {:?}", NAMES[i], tiles));
            }
        }
        assert!(clash.is_empty(), "des modeles recouvrent des dessins : {}", clash.join(" ; "));
    }
}

