//! Les petites fleurs de Minecraft (FlowerBlock), aux noms des fleurs des champs du Japon. Le coquelicot est le
//! lycoris rouge (`blocks::FLOWER`), deja la ; les autres suivent, dans l'ordre du registre de Minecraft :
//!
//! | Minecraft | Epicube | teinture |
//! |---|---|---|
//! | pissenlit | tanpopo | jaune |
//! | pissenlit dore | tanpopo doree | jaune |
//! | orchidee bleue | kakitsubata (iris des marais) | bleu clair |
//! | allium | azami (chardon) | magenta |
//! | houstonie bleue | nazuna (bourse-a-pasteur) | gris clair |
//! | tulipes rouge, orange, blanche, rose | tsubaki (camelia), oniyuri (lis tigre), shirayuri (lis blanc), nadeshiko (oeillet) | rouge, orange, gris clair, rose |
//! | marguerite | nojigiku (chrysantheme sauvage) | gris clair |
//! | bleuet | kikyo (campanule) | bleu |
//! | muguet | suzuran | blanc |
//!
//! Puis les grandes fleurs (TallFlowerBlock, deux blocs de haut) : himawari (tournesol, jaune), hagi (lilas,
//! magenta), tsutsuji (rosier, rouge), shakuyaku (pivoine, rose), deux teintures chacune ; et les petales de sakura
//! (PinkPetalsBlock), un a quatre par bloc, une teinture rose chacun.
//!
//! Elles naissent par touffes, selon le biome, comme les `placed_feature` de Minecraft (`flower_default`,
//! `flower_warm`, `flower_plains`, `flower_swamp`, `flower_flower_forest`, `flower_cherry`, `forest_flowers`,
//! `patch_sunflower`), et l'engrais sur l'herbe en fait pousser une sur huit, choisie de la meme facon.
use crate::blocks::{B, CACTUS_FLOWER, FLOWER};
use crate::dyes;
use crate::gen::Biome;

/// Premiere fleur, nombre de petites fleurs, et fin (exclue) de la plage gardee pour toutes.
pub const START: B = dyes::END;
pub const COUNT: u8 = 12;
pub const END: B = START + 32;

pub const TANPOPO: B = START;
pub const KIN_TANPOPO: B = START + 1;
pub const KAKITSUBATA: B = START + 2;
pub const AZAMI: B = START + 3;
pub const NAZUNA: B = START + 4;
pub const TSUBAKI: B = START + 5;
pub const ONIYURI: B = START + 6;
pub const SHIRAYURI: B = START + 7;
pub const NADESHIKO: B = START + 8;
pub const NOJIGIKU: B = START + 9;
pub const KIKYO: B = START + 10;
pub const SUZURAN: B = START + 11;

/// Les grandes fleurs, de deux blocs : la moitie haute porte `UPPER` (comme une porte).
pub const HIMAWARI: B = START + 16;
pub const HAGI: B = START + 17;
pub const TSUTSUJI: B = START + 18;
pub const SHAKUYAKU: B = START + 19;
pub const TALL_COUNT: u8 = 4;
pub const UPPER: u8 = crate::blocks::DOOR_UPPER;
pub const TALL_NAMES: [&str; TALL_COUNT as usize] = ["Himawari", "Hagi", "Tsutsuji", "Shakuyaku"];
pub const TALL_KEYS: [&str; TALL_COUNT as usize] = ["himawari", "hagi", "tsutsuji", "shakuyaku"];
const TALL_DYES: [u8; TALL_COUNT as usize] = [dyes::YELLOW, dyes::MAGENTA, dyes::RED, dyes::PINK];

/// Les petales de sakura : leur nombre moins un (bits 0 et 1) et leur sens (bits 2 et 3).
pub const HANABIRA: B = START + 20;

pub const NAMES: [&str; COUNT as usize] =
    ["Tanpopo", "Tanpopo dorée", "Kakitsubata", "Azami", "Nazuna", "Tsubaki", "Oniyuri", "Shirayuri", "Nadeshiko", "Nojigiku", "Kikyō", "Suzuran"];
pub const KEYS: [&str; COUNT as usize] =
    ["tanpopo", "tanpopo_doree", "kakitsubata", "azami", "nazuna", "tsubaki", "oniyuri", "shirayuri", "nadeshiko", "nojigiku", "kikyo", "suzuran"];
const DYES: [u8; COUNT as usize] = [
    dyes::YELLOW,
    dyes::YELLOW,
    dyes::LIGHT_BLUE,
    dyes::MAGENTA,
    dyes::LIGHT_GRAY,
    dyes::RED,
    dyes::ORANGE,
    dyes::LIGHT_GRAY,
    dyes::PINK,
    dyes::LIGHT_GRAY,
    dyes::BLUE,
    dyes::WHITE,
];

/// Le rang d'une fleur de la plage.
pub fn index(b: B) -> Option<usize> {
    (START..START + COUNT as B).contains(&b).then(|| (b - START) as usize)
}

/// Une petite fleur (l'etiquette `small_flowers`) : le lycoris et celles de la plage.
pub fn small(b: B) -> bool {
    b == FLOWER || index(b).is_some()
}

/// Le rang d'une grande fleur.
pub fn tall_index(b: B) -> Option<usize> {
    (HIMAWARI..HIMAWARI + TALL_COUNT as B).contains(&b).then(|| (b - HIMAWARI) as usize)
}

/// Une grande fleur, de deux blocs.
pub fn tall(b: B) -> bool {
    tall_index(b).is_some()
}

/// Les petales de sakura.
pub fn petals(b: B) -> bool {
    b == HANABIRA
}

/// Combien de petales un bloc de petales porte (1 a 4).
pub fn petal_count(m: u8) -> u8 {
    (m & 3) + 1
}

/// Une fleur de la plage, quelle qu'elle soit.
pub fn any(b: B) -> bool {
    index(b).is_some() || tall(b) || petals(b)
}

/// Ce que butine la mitsubachi et ce qui l'attire en main (`bee_attractive`, `flowers`) : les fleurs, petites et
/// grandes, les petales de sakura, la fleur de saboten, le feuillage du sakura et la pousse du hirugi.
pub fn bee_food(b: B) -> bool {
    small(b) || tall(b) || petals(b) || b == CACTUS_FLOWER || b == crate::blocks::LEAVES || b == crate::woods::sapling(crate::woods::HIRUGI)
}

/// La teinture qu'une fleur donne a l'etabli.
pub fn dye(b: B) -> Option<u8> {
    match b {
        FLOWER => Some(dyes::RED),
        CACTUS_FLOWER | HANABIRA => Some(dyes::PINK),
        _ => index(b).map(|i| DYES[i]).or_else(|| tall_index(b).map(|i| TALL_DYES[i])),
    }
}

/// Combien de teintures elle donne : deux pour une grande fleur, une sinon.
pub fn dye_count(b: B) -> u8 {
    if tall(b) {
        2
    } else {
        1
    }
}

/// Les touffes de fleurs d'un biome (les `placed_feature` de Minecraft) et ce que l'engrais y fait pousser.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Patch {
    /// `flower_default` : lycoris 2 fois sur 3, tanpopo 1 ; une touffe par chunk une fois sur 32.
    Default,
    /// `flower_warm` : la meme, une fois sur 16.
    Warm,
    /// `flower_plains` : tulipes la ou le bruit est bas, sinon tanpopo, ou un tiers du temps lycoris, nazuna,
    /// nojigiku ou kikyo ; 4 essais (15 la ou le bruit est bas), chacun une fois sur 32.
    Plains,
    /// `flower_swamp` : la kakitsubata, une fois sur 32.
    Swamp,
    /// `flower_flower_forest` : onze fleurs rangees par le bruit ; 3 essais, chacun une fois sur deux.
    FlowerForest,
    /// `flower_cherry` : des petales de sakura, 1 a 4, tournes au hasard ; 10 touffes par chunk (5 la ou le bruit
    /// est bas), sans tirage.
    Cherry,
    /// `forest_flowers` : une touffe de hagi, de tsutsuji ou de shakuyaku, une fois sur 35 (1 sur 7, puis 1 sur 5).
    ForestFlowers,
    /// `patch_sunflower` : les himawari de la plaine aux tournesols, une fois sur 3.
    Sunflower,
}

/// Toutes les sortes de touffes, dans l'ordre ou le monde les pose : les grandes fleurs d'abord.
pub const PATCHES: [Patch; 8] = [Patch::ForestFlowers, Patch::Sunflower, Patch::Default, Patch::Warm, Patch::Plains, Patch::Swamp, Patch::FlowerForest, Patch::Cherry];

/// Les touffes de chaque biome : la plaine de susuki comme la plaine (et ses himawari la ou elle est plaine aux
/// tournesols), l'erabliere comme la foret de fleurs (ses grandes fleurs comprises), les cerisiers comme le bosquet
/// de cerisiers (les petales), le marais, la bambouseraie comme la jungle de bambous ; cedres, neiges et Alpes comme
/// la taiga, les plaines enneigees et les collines ; ni les dunes ni les volcans.
pub fn patches(biome: Biome) -> &'static [Patch] {
    match biome {
        Biome::Plains => &[Patch::Sunflower, Patch::Plains],
        Biome::Maple => &[Patch::ForestFlowers, Patch::FlowerForest],
        Biome::Forest => &[Patch::Cherry],
        Biome::Swamp => &[Patch::Swamp],
        Biome::Bamboo => &[Patch::Warm],
        Biome::Cedar | Biome::Snow | Biome::Mountain => &[Patch::Default],
        Biome::Desert | Biome::Volcano => &[],
    }
}

/// Ce que l'engrais fait pousser sur l'herbe de ce biome (les touffes de l'etiquette `can_spawn_from_bone_meal` :
/// pas les grandes fleurs).
pub fn bonemeal(biome: Biome) -> Option<Patch> {
    patches(biome).iter().copied().find(|p| !matches!(p, Patch::ForestFlowers | Patch::Sunflower))
}

/// La plaine aux tournesols : les parties de la plaine ou un bruit lent depasse 0,45.
fn sunflower_plains(seed: u32, x: i32, z: i32) -> bool {
    crate::util::noise2(x as f64 / 320.0, z as f64 / 320.0, seed.wrapping_add(4567)) > 0.45
}

/// Le bruit des fleurs de la plaine (seed 2345, a l'echelle 0,005) : sous -0,8, les tulipes.
fn plains_noise(seed: u32, x: i32, z: i32) -> f32 {
    crate::util::noise2(x as f64 * 0.005, z as f64 * 0.005, seed.wrapping_add(2345))
}

/// Combien d'essais de touffe un chunk de ce biome fait, et la chance de chacun (un sur `rarity`).
pub fn tries(patch: Patch, seed: u32, x: i32, z: i32) -> (u32, u32) {
    match patch {
        Patch::Default | Patch::Swamp => (1, 32),
        Patch::Warm => (1, 16),
        Patch::Plains => (if plains_noise(seed, x, z) < -0.8 { 15 } else { 4 }, 32),
        Patch::FlowerForest => (3, 2),
        Patch::Cherry => (if plains_noise(seed, x, z) < -0.8 { 5 } else { 10 }, 1),
        Patch::ForestFlowers => (1, 35),
        Patch::Sunflower => (sunflower_plains(seed, x + 8, z + 8) as u32, 3),
    }
}

/// Une touffe : le nombre de fleurs essayees, et l'ecart au centre (en largeur et en hauteur, en trapeze).
pub fn spread(patch: Patch) -> (u32, i32, i32) {
    match patch {
        Patch::Default | Patch::Warm => (64, 7, 3),
        Patch::Plains | Patch::Swamp => (64, 6, 2),
        Patch::FlowerForest | Patch::Cherry => (96, 6, 2),
        Patch::ForestFlowers | Patch::Sunflower => (96, 7, 3),
    }
}

/// La fleur qui pousse en (x, z) dans une touffe de ce genre, et son etat ; `whole` est tire une fois pour toute la
/// touffe, `a` et `b` pour chaque fleur.
pub fn pick(patch: Patch, seed: u32, x: i32, z: i32, whole: u32, a: u32, b: u32) -> (B, u8) {
    let flower = match patch {
        // Seize etats egalement probables : quatre nombres, quatre sens.
        Patch::Cherry => return (HANABIRA, (a % 16) as u8),
        Patch::ForestFlowers => [HAGI, TSUTSUJI, SHAKUYAKU][whole as usize % 3],
        Patch::Sunflower => HIMAWARI,
        Patch::Default | Patch::Warm => {
            if a % 3 < 2 {
                FLOWER
            } else {
                TANPOPO
            }
        }
        Patch::Swamp => KAKITSUBATA,
        Patch::Plains => {
            if plains_noise(seed, x, z) < -0.8 {
                [TSUBAKI, ONIYURI, SHIRAYURI, NADESHIKO][a as usize % 4]
            } else if (b >> 8) as f32 / 16_777_216.0 < 1.0 / 3.0 {
                [FLOWER, NAZUNA, NOJIGIKU, KIKYO][a as usize % 4]
            } else {
                TANPOPO
            }
        }
        Patch::FlowerForest => {
            // NoiseProvider : la valeur du bruit, ramenee de [-1, 1] a [0, 1[, choisit son rang dans la liste.
            const LIST: [B; 11] = [TANPOPO, FLOWER, AZAMI, NAZUNA, TSUBAKI, ONIYURI, SHIRAYURI, NADESHIKO, NOJIGIKU, KIKYO, SUZURAN];
            let n = crate::util::noise2(x as f64 / 48.0, z as f64 / 48.0, seed.wrapping_add(2345));
            let k = ((1.0 + n) / 2.0).clamp(0.0, 0.9999);
            LIST[(k * LIST.len() as f32) as usize]
        }
    };
    (flower, 0)
}

/// Un ecart en trapeze (TrapezoidInt sans plateau) : la somme de deux tirages de 0 a `k`, moins `k`.
pub fn trapezoid(k: i32, a: u32, b: u32) -> i32 {
    (a % (k as u32 + 1)) as i32 + (b % (k as u32 + 1)) as i32 - k
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_flower_gives_its_dye() {
        let mut ids: Vec<B> = (START..START + COUNT as B).collect();
        ids.push(FLOWER);
        for b in ids {
            assert!(small(b) && bee_food(b) && dye(b).is_some(), "{b}");
        }
        assert_eq!((dye(TANPOPO), dye(KIKYO), dye(SUZURAN), dye(KAKITSUBATA)), (Some(dyes::YELLOW), Some(dyes::BLUE), Some(dyes::WHITE), Some(dyes::LIGHT_BLUE)));
        assert!(!small(CACTUS_FLOWER) && bee_food(CACTUS_FLOWER));
        for b in HIMAWARI..HIMAWARI + TALL_COUNT as B {
            assert!(tall(b) && !small(b) && bee_food(b) && dye(b).is_some() && dye_count(b) == 2);
        }
        assert_eq!((dye(HANABIRA), dye_count(HANABIRA), petal_count(3 | 8)), (Some(dyes::PINK), 1, 4));
        assert!(END <= crate::blocks::HIGH.end);
    }

    #[test]
    fn patches_pick_the_flowers_of_their_biome() {
        // Le defaut : deux lycoris pour un tanpopo.
        let reds = (0..300u32).filter(|a| pick(Patch::Default, 1, 0, 0, 0, *a, 0).0 == FLOWER).count();
        assert_eq!(reds, 200);
        assert_eq!(pick(Patch::Swamp, 1, 5, 5, 0, 7, 9), (KAKITSUBATA, 0));
        // Les petales : seize etats ; les grandes fleurs : une sorte par touffe.
        let states: std::collections::HashSet<u8> = (0..64).map(|a| pick(Patch::Cherry, 1, 0, 0, 0, a, 0).1).collect();
        assert_eq!(states.len(), 16);
        assert!((0..30).all(|a| pick(Patch::ForestFlowers, 1, 0, 0, 4, a, a).0 == pick(Patch::ForestFlowers, 1, 9, 9, 4, 0, 0).0));
        assert_eq!(bonemeal(Biome::Maple), Some(Patch::FlowerForest));
        assert_eq!(bonemeal(Biome::Plains), Some(Patch::Plains));
        assert_eq!(bonemeal(Biome::Forest), Some(Patch::Cherry));
        assert_eq!(bonemeal(Biome::Desert), None);
        // La foret de fleurs : les onze, selon l'endroit.
        let seen: std::collections::HashSet<B> = (0..400).flat_map(|x| (0..40).map(move |z| pick(Patch::FlowerForest, 3, x * 7, z * 7, 0, 0, 0).0)).collect();
        assert!(seen.len() >= 9, "{seen:?}");
        // La plaine : surtout des tanpopo ; des tulipes quelque part.
        let plain: Vec<B> = (0..3000).map(|i| pick(Patch::Plains, 3, i * 13, i * 5, 0, i as u32 * 2654435761, i as u32 * 40503 << 8).0).collect();
        assert!(plain.iter().filter(|b| **b == TANPOPO).count() > 1500);
        assert!((0..2000).any(|i| plains_noise(3, i * 37, i * 11) < -0.8));
        for k in [2, 3, 6, 7] {
            let v: Vec<i32> = (0..64).flat_map(|a| (0..64).map(move |b| trapezoid(k, a, b))).collect();
            assert_eq!((v.iter().min(), v.iter().max()), (Some(&-k), Some(&k)));
        }
    }
}
