//! Les seize couleurs de teinture (DyeColor de Minecraft), dans l'ordre de Minecraft : blanc, orange, magenta,
//! bleu clair, jaune, vert clair, rose, gris, gris clair, cyan, violet, bleu, brun, vert, rouge, noir. Chacune a
//! sa teinture vegetale ou minerale, au nom des teinturiers japonais (gofun, kaki, botan, sora, kuchinashi,
//! moegi, momo, nezumi, gin-nezu, asagi, murasaki, ai, cha, tokiwa, akane, sumi).
//!
//! Les blocs teints sont ranges par forme, seize couleurs par forme : numero = `START` + forme x 16 + couleur.
//! La fourrure blanche garde son numero d'origine (`blocks::WOOL`), sa place dans la plage reste vide.
use crate::blocks::{B, WOOL};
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

/// Formes teintes. Seule la fourrure existe pour l'instant ; les autres places sont gardees pour la suite.
pub const WOOL_FORM: u8 = 0;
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
    if form == WOOL_FORM && color == WHITE {
        WOOL
    } else {
        START + form as B * 16 + (color & 15) as B
    }
}

/// La forme et la couleur d'un bloc teint.
pub fn of(b: B) -> Option<(u8, u8)> {
    if b == WOOL {
        return Some((WOOL_FORM, WHITE));
    }
    if !(START..END).contains(&b) {
        return None;
    }
    let k = b - START;
    let (form, color) = ((k / 16) as u8, (k % 16) as u8);
    // La place de la fourrure blanche reste vide.
    (form != WOOL_FORM || color != WHITE).then_some((form, color))
}

/// La fourrure de cette couleur.
pub fn wool(color: u8) -> B {
    id(WOOL_FORM, color)
}

/// La couleur d'une fourrure.
pub fn wool_color(b: B) -> Option<u8> {
    of(b).filter(|(f, _)| *f == WOOL_FORM).map(|(_, c)| c)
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
