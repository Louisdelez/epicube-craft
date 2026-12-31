//! Les seize couleurs de teinture (DyeColor de Minecraft), dans l'ordre de Minecraft : blanc, orange, magenta,
//! bleu clair, jaune, vert clair, rose, gris, gris clair, cyan, violet, bleu, brun, vert, rouge, noir. Chacune a
//! sa teinture vegetale ou minerale, au nom des teinturiers japonais (gofun, kaki, botan, sora, kuchinashi,
//! moegi, momo, nezumi, gin-nezu, asagi, murasaki, ai, cha, tokiwa, akane, sumi).
//!
//! Les blocs teints sont ranges par forme, seize couleurs par forme : numero = `START` + forme x 16 + couleur.
//! La fourrure blanche et le futon blanc gardent leur numero d'origine (`blocks::WOOL`, `blocks::BED`) : leur
//! place dans la plage reste vide.
use crate::blocks::{B, BED, GLASS, SHOJI, WOOL};
use crate::items::Id;

pub const COUNT: u8 = 16;

pub const WHITE: u8 = 0;
pub const ORANGE: u8 = 1;
pub const MAGENTA: u8 = 2;
pub const LIGHT_BLUE: u8 = 3;
pub const YELLOW: u8 = 4;
pub const LIME: u8 = 5;
pub const PINK: u8 = 6;
pub const GRAY: u8 = 7;
pub const LIGHT_GRAY: u8 = 8;
pub const CYAN: u8 = 9;
pub const PURPLE: u8 = 10;
pub const BLUE: u8 = 11;
pub const BROWN: u8 = 12;
pub const GREEN: u8 = 13;
pub const RED: u8 = 14;
pub const BLACK: u8 = 15;

/// Formes teintes ; les places qui restent sont gardees pour la suite.
pub const WOOL_FORM: u8 = 0;
/// Le mosen (le tapis de feutre des ceremonies : les tapis de Minecraft), une natte d'un seizieme de bloc.
pub const CARPET_FORM: u8 = 1;
/// La paroi shoji teinte (le verre teinte) : son papier prend la couleur.
pub const GLASS_FORM: u8 = 2;
/// La cloison shoji teinte (la vitre teintee).
pub const PANE_FORM: u8 = 3;
/// Le raku (la terre cuite teinte) : la terre cuite suyaki passee a la teinture.
pub const TERRACOTTA_FORM: u8 = 4;
/// Le carreau d'Arita (la terre cuite emaillee) : un motif tourne vers l'un des quatre cotes.
pub const GLAZED_FORM: u8 = 5;
/// La poudre de shikkui (la poudre de beton) : elle tombe, et durcit des que l'eau la touche.
pub const POWDER_FORM: u8 = 6;
/// Le shikkui (le beton) : l'enduit a la chaux durci, puis son demi-bloc et ses marches (ceux de la 26.3).
pub const CONCRETE_FORM: u8 = 7;
pub const CONCRETE_SLAB_FORM: u8 = 8;
pub const CONCRETE_STAIRS_FORM: u8 = 9;
/// Le futon (les lits de couleur) : deux cases de long, le pied et le chevet ; le blanc est `blocks::BED`.
pub const FUTON_FORM: u8 = 10;
/// La bougie rosoku teinte (les bougies de couleur) : une a quatre par case, allumees ou non.
pub const CANDLE_FORM: u8 = 11;
/// La banniere nobori debout sur sa hampe (les bannieres) : son sens, sur seize, dans la meta. Ses motifs sont a
/// part (voir `nobori`).
pub const BANNER_FORM: u8 = 12;
/// La banniere nobori pendue a un mur (les bannieres murales) : la face qu'elle regarde (indice dans
/// `signal::DIRS4`) dans la meta. Ce n'est pas un objet : cassee, elle rend la banniere debout.
pub const WALL_BANNER_FORM: u8 = 13;
/// G7 : le demi-bloc et les marches de fourrure (wool_slab, wool_stairs de la 26.3) : la fourrure taillee.
pub const WOOL_SLAB_FORM: u8 = 14;
pub const WOOL_STAIRS_FORM: u8 = 15;
/// Nombre de formes qui existent.
pub const MADE: u8 = 16;
pub const FORMS: u8 = 16;

/// Premier numero des blocs teints, et fin (exclue) de leur plage.
pub const START: B = crate::blocks::KABOCHA_LANTERN + 1;
pub const END: B = START + FORMS as B * 16;

/// Premiere teinture (objet) : `DYE` + couleur.
pub const DYE: Id = crate::items::DYE_BASE;

/// Les couleurs des teintures (textureDiffuseColor de Minecraft).
pub const RGB: [u32; 16] = [
    0xF9FFFE, 0xF9801D, 0xC74EBD, 0x3AB3DA, 0xFED83D, 0x80C71F, 0xF38BAA, 0x474F52, 0x9D9D97, 0x169C9C, 0x8932B8, 0x3C44AA, 0x835432, 0x5E7C16,
    0xB02E26, 0x1D1D21,
];

/// La couleur moyenne de la laine de chaque teinte dans Minecraft : celle de la fourrure.
pub const WOOL_RGB: [u32; 16] = [
    0xE9ECEC, 0xF07613, 0xBD44B3, 0x3AAFD9, 0xF8C527, 0x70B919, 0xED8DAC, 0x3E4447, 0x8E8E86, 0x158991, 0x792AAC, 0x35399D, 0x724728, 0x546D1B,
    0xA12722, 0x141519,
];

/// La couleur moyenne de la terre cuite teinte, du beton et de la poudre de beton de chaque teinte dans
/// Minecraft : celles du raku, du shikkui et de sa poudre.
pub const TERRACOTTA_RGB: [u32; 16] = [
    0xD2B2A1, 0xA25426, 0x96586D, 0x716D8A, 0xBA8523, 0x687635, 0xA24E4F, 0x3A2A24, 0x876B62, 0x575B5B, 0x764656, 0x4A3C5B, 0x4D3324, 0x4C532A,
    0x8F3D2F, 0x251710,
];
pub const CONCRETE_RGB: [u32; 16] = [
    0xCFD5D6, 0xE06101, 0xA9309F, 0x2489C7, 0xF1AF15, 0x5EA918, 0xD6658F, 0x373A3E, 0x7D7D73, 0x157788, 0x64209C, 0x2D2F8F, 0x603C20, 0x495B24,
    0x8E2121, 0x080A0F,
];
pub const POWDER_RGB: [u32; 16] = [
    0xE2E3E4, 0xE38420, 0xC154B9, 0x4AB5D5, 0xE9C737, 0x7DBD2A, 0xE599B5, 0x4D5155, 0x9B9B94, 0x25949D, 0x8438B2, 0x4649A7, 0x7E5536, 0x61772D,
    0xA83633, 0x191B20,
];

/// Les noms des couleurs, au feminin et au masculin, et la cle (pour les commandes).
pub const FEM: [&str; 16] = ["blanche", "orange", "magenta", "bleu clair", "jaune", "vert clair", "rose", "grise", "gris clair", "cyan", "violette", "bleue", "brune", "verte", "rouge", "noire"];
pub const MASC: [&str; 16] = ["blanc", "orange", "magenta", "bleu clair", "jaune", "vert clair", "rose", "gris", "gris clair", "cyan", "violet", "bleu", "brun", "vert", "rouge", "noir"];
pub const KEYS: [&str; 16] = ["blanche", "orange", "magenta", "bleu_clair", "jaune", "vert_clair", "rose", "grise", "gris_clair", "cyan", "violette", "bleue", "brune", "verte", "rouge", "noire"];

/// Les noms des teintures.
pub const DYE_NAMES: [&str; 16] = [
    "Teinture blanche (gofun)",
    "Teinture orange (kaki)",
    "Teinture magenta (botan)",
    "Teinture bleu clair (sora)",
    "Teinture jaune (kuchinashi)",
    "Teinture vert clair (moegi)",
    "Teinture rose (momo)",
    "Teinture grise (nezumi)",
    "Teinture gris clair (gin-nezu)",
    "Teinture cyan (asagi)",
    "Teinture violette (murasaki)",
    "Teinture bleue (ai)",
    "Teinture brune (cha)",
    "Teinture verte (tokiwa)",
    "Teinture rouge (akane)",
    "Teinture noire (sumi)",
];

/// Les noms de la fourrure de chaque couleur.
pub const WOOL_NAMES: [&str; 16] = [
    "Fourrure blanche",
    "Fourrure orange",
    "Fourrure magenta",
    "Fourrure bleu clair",
    "Fourrure jaune",
    "Fourrure vert clair",
    "Fourrure rose",
    "Fourrure grise",
    "Fourrure gris clair",
    "Fourrure cyan",
    "Fourrure violette",
    "Fourrure bleue",
    "Fourrure brune",
    "Fourrure verte",
    "Fourrure rouge",
    "Fourrure noire",
];

/// Le bloc teint de cette forme et de cette couleur.
pub fn id(form: u8, color: u8) -> B {
    match (form, color) {
        (WOOL_FORM, WHITE) => WOOL,
        (FUTON_FORM, WHITE) => BED,
        _ => START + form as B * 16 + (color & 15) as B,
    }
}

/// La forme et la couleur d'un bloc teint.
pub fn of(b: B) -> Option<(u8, u8)> {
    if b == WOOL {
        return Some((WOOL_FORM, WHITE));
    }
    if b == BED {
        return Some((FUTON_FORM, WHITE));
    }
    if !(START..END).contains(&b) {
        return None;
    }
    let k = b - START;
    let (form, color) = ((k / 16) as u8, (k % 16) as u8);
    // Les places de la fourrure blanche et du futon blanc restent vides.
    (!matches!(form, WOOL_FORM | FUTON_FORM) || color != WHITE).then_some((form, color))
}

/// La fourrure de cette couleur.
pub fn wool(color: u8) -> B {
    id(WOOL_FORM, color)
}

/// G7 : le demi-bloc et les marches de fourrure de cette couleur.
pub fn wool_slab(color: u8) -> B {
    id(WOOL_SLAB_FORM, color)
}

pub fn wool_stairs(color: u8) -> B {
    id(WOOL_STAIRS_FORM, color)
}

/// La couleur d'un demi-bloc ou de marches de fourrure.
pub fn wool_cut(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| matches!(*f, WOOL_SLAB_FORM | WOOL_STAIRS_FORM)).map(|(_, c)| c)
}

/// La couleur d'une fourrure, pleine ou taillee.
pub fn wool_any(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| matches!(*f, WOOL_FORM | WOOL_SLAB_FORM | WOOL_STAIRS_FORM)).map(|(_, c)| c)
}

/// La couleur d'une fourrure.
pub fn wool_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == WOOL_FORM).map(|(_, c)| c)
}

/// Le mosen de cette couleur, et la couleur d'un mosen.
pub fn carpet(color: u8) -> B {
    id(CARPET_FORM, color)
}

pub fn carpet_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == CARPET_FORM).map(|(_, c)| c)
}

/// La paroi shoji teinte de cette couleur, et la couleur d'une paroi teinte.
pub fn glass(color: u8) -> B {
    id(GLASS_FORM, color)
}

pub fn glass_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == GLASS_FORM).map(|(_, c)| c)
}

/// La cloison shoji teinte de cette couleur, et la couleur d'une cloison teinte.
pub fn pane(color: u8) -> B {
    id(PANE_FORM, color)
}

pub fn pane_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == PANE_FORM).map(|(_, c)| c)
}

/// Le raku de cette couleur, et la couleur d'un raku.
pub fn terracotta(color: u8) -> B {
    id(TERRACOTTA_FORM, color)
}

pub fn terracotta_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == TERRACOTTA_FORM).map(|(_, c)| c)
}

/// Le carreau d'Arita de cette couleur, et la couleur d'un carreau.
pub fn glazed(color: u8) -> B {
    id(GLAZED_FORM, color)
}

pub fn glazed_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == GLAZED_FORM).map(|(_, c)| c)
}

/// La poudre de shikkui de cette couleur, et la couleur d'une poudre.
pub fn powder(color: u8) -> B {
    id(POWDER_FORM, color)
}

pub fn powder_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == POWDER_FORM).map(|(_, c)| c)
}

/// Le shikkui de cette couleur, son demi-bloc et ses marches.
pub fn concrete(color: u8) -> B {
    id(CONCRETE_FORM, color)
}

pub fn concrete_slab(color: u8) -> B {
    id(CONCRETE_SLAB_FORM, color)
}

pub fn concrete_stairs(color: u8) -> B {
    id(CONCRETE_STAIRS_FORM, color)
}

/// La couleur d'un shikkui plein.
pub fn concrete_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == CONCRETE_FORM).map(|(_, c)| c)
}

/// La couleur d'un shikkui, plein, en demi-bloc ou en marches.
pub fn concrete_any(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| matches!(*f, CONCRETE_FORM | CONCRETE_SLAB_FORM | CONCRETE_STAIRS_FORM)).map(|(_, c)| c)
}

/// Le futon de cette couleur (le blanc est `blocks::BED`), et la couleur d'un futon.
pub fn futon(color: u8) -> B {
    id(FUTON_FORM, color)
}

pub fn futon_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == FUTON_FORM).map(|(_, c)| c)
}

/// La bougie rosoku teinte de cette couleur, et la couleur d'une bougie teinte (la bougie de cire nue est
/// `blocks::ROSOKU`).
pub fn candle(color: u8) -> B {
    id(CANDLE_FORM, color)
}

pub fn candle_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == CANDLE_FORM).map(|(_, c)| c)
}

/// La banniere nobori de cette couleur, debout ou pendue a un mur, et la couleur d'une banniere.
pub fn banner(color: u8) -> B {
    id(BANNER_FORM, color)
}

pub fn wall_banner(color: u8) -> B {
    id(WALL_BANNER_FORM, color)
}

/// La couleur d'une banniere debout (celle qui est aussi l'objet).
pub fn banner_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == BANNER_FORM).map(|(_, c)| c)
}

pub fn wall_banner_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == WALL_BANNER_FORM).map(|(_, c)| c)
}

/// La couleur d'une banniere, debout ou pendue.
pub fn banner_any(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| matches!(*f, BANNER_FORM | WALL_BANNER_FORM)).map(|(_, c)| c)
}

/// Une paroi shoji, nue ou teinte (le verre et les verres teintes de Minecraft).
pub fn is_glass(b: B) -> bool {
    b == GLASS || glass_color(b).is_some()
}

/// Une cloison shoji, nue ou teinte (les vitres de Minecraft).
pub fn is_pane(b: B) -> bool {
    if crate::apport::vitrail_de(b) {
        return true;
    }
    b == SHOJI || pane_color(b).is_some()
}

/// Le nom d'un bloc teint (la fourrure a les siens, voir `WOOL_NAMES`).
pub fn name(b: B) -> Option<String> {
    let (form, c) = of(b)?;
    Some(match form {
        WOOL_FORM => WOOL_NAMES[c as usize].to_string(),
        CARPET_FORM => format!("Mōsen {}", MASC[c as usize]),
        GLASS_FORM => format!("Paroi shoji {}", FEM[c as usize]),
        PANE_FORM => format!("Cloison shoji {}", FEM[c as usize]),
        TERRACOTTA_FORM => format!("Raku {}", MASC[c as usize]),
        GLAZED_FORM => format!("Carreau d'Arita {}", MASC[c as usize]),
        POWDER_FORM => format!("Poudre de shikkui {}", FEM[c as usize]),
        CONCRETE_FORM => format!("Shikkui {}", MASC[c as usize]),
        CONCRETE_SLAB_FORM => format!("Demi-bloc de shikkui {}", MASC[c as usize]),
        CONCRETE_STAIRS_FORM => format!("Marches de shikkui {}", MASC[c as usize]),
        WOOL_SLAB_FORM => format!("Demi-bloc de fourrure {}", FEM[c as usize]),
        WOOL_STAIRS_FORM => format!("Marches de fourrure {}", FEM[c as usize]),
        FUTON_FORM => format!("Futon {}", MASC[c as usize]),
        CANDLE_FORM => format!("Bougie rōsoku {}", FEM[c as usize]),
        BANNER_FORM | WALL_BANNER_FORM => format!("Nobori {}", MASC[c as usize]),
        _ => return None,
    })
}

/// La teinture de cette couleur.
pub fn dye(color: u8) -> Id {
    DYE + (color & 15) as Id
}

/// La couleur d'une teinture.
pub fn dye_color(id: Id) -> Option<u8> {
    (DYE..DYE + 16).contains(&id).then(|| (id - DYE) as u8)
}

/// Les melanges de deux teintures qui en donnent une autre (DyeColor.getMixedColor : la recette d'artisanat a deux
/// teintures, s'il y en a une). L'ordre ne compte pas.
pub fn mix(a: u8, b: u8) -> Option<u8> {
    let pair = |x: u8, y: u8| (a == x && b == y) || (a == y && b == x);
    Some(if pair(RED, YELLOW) {
        ORANGE
    } else if pair(BLUE, WHITE) {
        LIGHT_BLUE
    } else if pair(GREEN, WHITE) {
        LIME
    } else if pair(RED, WHITE) {
        PINK
    } else if pair(BLACK, WHITE) {
        GRAY
    } else if pair(GRAY, WHITE) {
        LIGHT_GRAY
    } else if pair(BLUE, GREEN) {
        CYAN
    } else if pair(BLUE, RED) {
        PURPLE
    } else if pair(PURPLE, PINK) {
        MAGENTA
    } else {
        return None;
    })
}

/// La couleur que donne une chose que l'on broie : une teinture, une fleur, une encre, une racine qui tache.
pub fn couleur_de(id: Id) -> Option<u8> {
    use crate::apport as ap;
    use crate::items as it;
    if let Some(c) = dye_color(id) {
        return Some(c);
    }
    if crate::blocks::is_block_item(id) && id != crate::flowers::KIN_TANPOPO as Id {
        if let Some(c) = crate::flowers::dye(id as B) {
            return Some(c);
        }
    }
    Some(match id {
        it::BONE | it::FERTILIZER => WHITE,
        it::GUNJO => BLUE,
        // Le noir de charbon, celui de l'encre de Chine.
        it::INK_SAC | it::COAL | it::CHARCOAL => BLACK,
        it::KAKAO_MAME | ap::NOIX_PECAN => BROWN,
        it::KABU_ITEM | ap::FIGUE_BARBARIE | ap::BETTERAVE => RED,
        ap::GRAINES_TOURNESOL | ap::SAFRAN => YELLOW,
        ap::POIREAU => GREEN,
        _ => return None,
    })
}
/// Combien de teintures on tire d'une de ces choses, au plus : tout n'y est pas pigment.
pub fn combien(id: Id) -> f64 {
    match id {
        crate::items::BONE => 3.0,
        // Du charbon broye est tout entier du noir.
        crate::items::COAL | crate::items::CHARCOAL => f64::INFINITY,
        x if crate::blocks::is_block_item(x) => crate::flowers::dye_count(x as B) as f64,
        _ => 1.0,
    }
}
/// Toutes les facons de meler d'autres teintures pour avoir celle-la : la part de chacune.
pub fn parts(c: u8) -> Vec<[f64; COUNT as usize]> {
    let facons = |x: u8| {
        let mut seule = [0.0; COUNT as usize];
        seule[x as usize] = 1.0;
        std::iter::once(seule).chain(parts(x)).collect::<Vec<_>>()
    };
    let mut l = Vec::new();
    for (a, b) in (0..COUNT).flat_map(|a| (a + 1..COUNT).map(move |b| (a, b))).filter(|(a, b)| mix(*a, *b) == Some(c)) {
        let q = facons(b);
        l.extend(facons(a).iter().flat_map(|p| q.iter().map(|q| std::array::from_fn(|k| (p[k] + q[k]) / 2.0))));
    }
    l
}
/// La teinture que font ces pigments meles, a peu pres dans ces proportions.
pub fn melange(part: &[f64; COUNT as usize]) -> Option<u8> {
    let tout: f64 = part.iter().sum();
    let ecart = |p: &[f64; COUNT as usize]| p.iter().zip(part).map(|(a, b)| (a - b / tout.max(1e-9)).abs()).sum::<f64>();
    (0..COUNT).filter_map(|c| Some((c, parts(c).iter().map(ecart).fold(f64::NAN, f64::min))).filter(|x| x.1 < 0.25)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
}

/// La couleur d'un tanuki qui nait, selon le climat (SheepColorSpawnRules) : dans les pays tempérés, 82 sur 100
/// blancs (dont un sur 500 rose), 5 noirs, 5 gris, 5 gris clair, 3 bruns ; dans les pays chauds, les bruns et
/// les blancs echangent leurs places (3 noirs) ; dans les pays froids, les noirs et les blancs (3 bruns).
pub fn tanuki_color(climate: Climate, roll: u32, pink: u32) -> u8 {
    let common = |c: u8| if pink % 500 == 0 { PINK } else { c };
    let table: [(u8, u32); 4] = match climate {
        Climate::Temperate => [(BLACK, 5), (GRAY, 5), (LIGHT_GRAY, 5), (BROWN, 3)],
        Climate::Warm => [(GRAY, 5), (LIGHT_GRAY, 5), (WHITE, 5), (BLACK, 3)],
        Climate::Cold => [(LIGHT_GRAY, 5), (GRAY, 5), (WHITE, 5), (BROWN, 3)],
    };
    let mut r = roll % 100;
    for (c, w) in table {
        if r < w {
            return c;
        }
        r -= w;
    }
    common(match climate {
        Climate::Temperate => WHITE,
        Climate::Warm => BROWN,
        Climate::Cold => BLACK,
    })
}

/// Le climat des animaux de ferme (les etiquettes `spawns_warm_variant_farm_animals` et `..._cold_...`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Climate {
    Temperate,
    Warm,
    Cold,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dyed_ids_round_trip() {
        for form in 0..FORMS {
            for c in 0..COUNT {
                assert_eq!(of(id(form, c)), Some((form, c)));
            }
        }
        assert_eq!(wool(WHITE), WOOL);
        // Les autres formes ont leur blanc : un mosen blanc, une paroi blanche (qui n'est pas la paroi nue).
        assert_eq!((carpet_color(carpet(WHITE)), glass_color(glass(WHITE)), pane_color(pane(RED))), (Some(WHITE), Some(WHITE), Some(RED)));
        assert!(is_glass(GLASS) && is_glass(glass(BLUE)) && !is_glass(pane(BLUE)) && is_pane(SHOJI) && is_pane(pane(BLUE)) && glass(WHITE) != GLASS);
        assert_eq!((name(carpet(RED)).as_deref(), name(glass(BLUE)).as_deref(), name(pane(BLACK)).as_deref()), (Some("Mōsen rouge"), Some("Paroi shoji bleue"), Some("Cloison shoji noire")));
        assert_eq!((terracotta_color(terracotta(RED)), glazed_color(glazed(BLUE)), powder_color(powder(WHITE)), concrete_color(concrete(BLACK))), (Some(RED), Some(BLUE), Some(WHITE), Some(BLACK)));
        assert_eq!((concrete_any(concrete_slab(LIME)), concrete_any(concrete_stairs(PINK)), concrete_color(concrete_slab(LIME)), concrete_any(powder(LIME))), (Some(LIME), Some(PINK), None, None));
        assert_eq!(
            [terracotta(GRAY), glazed(CYAN), powder(BLUE), concrete(BLUE), concrete_slab(WHITE), concrete_stairs(BLACK)].map(|b| name(b).unwrap_or_default()),
            ["Raku gris", "Carreau d'Arita cyan", "Poudre de shikkui bleue", "Shikkui bleu", "Demi-bloc de shikkui blanc", "Marches de shikkui noir"]
        );
        // Le futon blanc est le futon d'origine ; sa place reste vide. Les bougies ont leurs seize couleurs.
        assert_eq!((futon(WHITE), futon_color(BED), futon_color(futon(RED)), of(START + FUTON_FORM as B * 16)), (BED, Some(WHITE), Some(RED), None));
        assert_eq!((candle_color(candle(WHITE)), candle_color(candle(BLACK)), candle_color(futon(BLACK))), (Some(WHITE), Some(BLACK), None));
        assert_eq!([futon(WHITE), futon(LIGHT_BLUE), candle(PURPLE)].map(|b| name(b).unwrap_or_default()), ["Futon blanc", "Futon bleu clair", "Bougie rōsoku violette"]);
        // Les bannieres nobori, debout et pendues : la pendue rend la debout.
        assert_eq!((banner_color(banner(RED)), wall_banner_color(wall_banner(RED)), banner_color(wall_banner(RED)), banner_any(wall_banner(RED))), (Some(RED), Some(RED), None, Some(RED)));
        assert_eq!([banner(WHITE), wall_banner(BLACK)].map(|b| name(b).unwrap_or_default()), ["Nobori blanc", "Nobori noir"]);
        assert_eq!(wall_banner(WHITE) - banner(WHITE), 16);
        assert_eq!(of(START), None, "la place de la fourrure blanche reste vide");
        assert!(END <= crate::blocks::HIGH.end);
        for c in 0..COUNT {
            assert_eq!(dye_color(dye(c)), Some(c));
        }
        assert_eq!((mix(WHITE, RED), mix(RED, WHITE), mix(PINK, PURPLE), mix(RED, RED), mix(BLUE, YELLOW)), (Some(PINK), Some(PINK), Some(MAGENTA), None, None));
    }

    /// Sur 100 tirages, les parts de Minecraft (le rose, un sur 500 des communs).
    #[test]
    fn tanuki_colors_follow_the_climate() {
        let count = |climate: Climate, color: u8| (0..100).filter(|r| tanuki_color(climate, *r, 1) == color).count();
        assert_eq!([WHITE, BLACK, GRAY, LIGHT_GRAY, BROWN].map(|c| count(Climate::Temperate, c)), [82, 5, 5, 5, 3]);
        assert_eq!([BROWN, BLACK, WHITE].map(|c| count(Climate::Warm, c)), [82, 3, 5]);
        assert_eq!([BLACK, BROWN, WHITE].map(|c| count(Climate::Cold, c)), [82, 3, 5]);
        assert_eq!(tanuki_color(Climate::Temperate, 99, 500), PINK);
        assert_eq!(tanuki_color(Climate::Temperate, 0, 500), BLACK, "le rose ne remplace que la couleur commune");
    }
}
