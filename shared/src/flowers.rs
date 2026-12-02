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
//! Elles naissent par touffes, selon le biome, comme les `placed_feature` de Minecraft (`flower_default`,
//! `flower_warm`, `flower_plains`, `flower_swamp`, `flower_flower_forest`), et l'engrais sur l'herbe en fait pousser
//! une sur huit, choisie de la meme facon.
use crate::blocks::{B, CACTUS_FLOWER, FLOWER};
use crate::dyes;
use crate::gen::Biome;

/// Premiere fleur, nombre de fleurs, et fin (exclue) de la plage gardee pour elles.
pub const START: B = dyes::END;
pub const COUNT: u8 = 12;
pub const END: B = START + 16;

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

/// Ce que butine la mitsubachi et ce qui l'attire en main (`bee_food`, `flowers`) : les petites fleurs et la fleur de
/// saboten.
pub fn bee_food(b: B) -> bool {
    small(b) || b == CACTUS_FLOWER
}

/// La teinture qu'une fleur donne a l'etabli (une chacune).
pub fn dye(b: B) -> Option<u8> {
    match b {
        FLOWER => Some(dyes::RED),
        CACTUS_FLOWER => Some(dyes::PINK),
        _ => index(b).map(|i| DYES[i]),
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
}

/// Les touffes de chaque biome : la plaine de susuki comme la plaine, l'erabliere comme la foret de fleurs, le
/// marais, la bambouseraie comme la jungle de bambous ; cerisiers, cedres, neiges et Alpes comme la foret, la
/// taiga, les plaines enneigees et les collines (les petales de sakura viendront) ; ni les dunes ni les volcans.
pub fn patch(biome: Biome) -> Option<Patch> {
    Some(match biome {
        Biome::Plains => Patch::Plains,
        Biome::Maple => Patch::FlowerForest,
        Biome::Swamp => Patch::Swamp,
        Biome::Bamboo => Patch::Warm,
        Biome::Forest | Biome::Cedar | Biome::Snow | Biome::Mountain => Patch::Default,
        Biome::Desert | Biome::Volcano => return None,
    })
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
    }
}

/// Une touffe : le nombre de fleurs essayees, et l'ecart au centre (en largeur et en hauteur, en trapeze).
pub fn spread(patch: Patch) -> (u32, i32, i32) {
    match patch {
        Patch::Default | Patch::Warm => (64, 7, 3),
        Patch::Plains | Patch::Swamp => (64, 6, 2),
        Patch::FlowerForest => (96, 6, 2),
    }
}

/// La fleur qui pousse en (x, z) dans une touffe de ce genre ; `a` et `b` sont deux tirages au hasard.
pub fn pick(patch: Patch, seed: u32, x: i32, z: i32, a: u32, b: u32) -> B {
    match patch {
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
    }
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
        assert!(END <= crate::blocks::HIGH.end);
    }

    #[test]
    fn patches_pick_the_flowers_of_their_biome() {
        // Le defaut : deux lycoris pour un tanpopo.
        let reds = (0..300u32).filter(|a| pick(Patch::Default, 1, 0, 0, *a, 0) == FLOWER).count();
        assert_eq!(reds, 200);
        assert_eq!(pick(Patch::Swamp, 1, 5, 5, 7, 9), KAKITSUBATA);
        // La foret de fleurs : les onze, selon l'endroit.
        let seen: std::collections::HashSet<B> = (0..400).flat_map(|x| (0..40).map(move |z| pick(Patch::FlowerForest, 3, x * 7, z * 7, 0, 0))).collect();
        assert!(seen.len() >= 9, "{seen:?}");
        // La plaine : surtout des tanpopo ; des tulipes quelque part.
        let plain: Vec<B> = (0..3000).map(|i| pick(Patch::Plains, 3, i * 13, i * 5, i as u32 * 2654435761, i as u32 * 40503 << 8)).collect();
        assert!(plain.iter().filter(|b| **b == TANPOPO).count() > 1500);
        assert!((0..2000).any(|i| plains_noise(3, i * 37, i * 11) < -0.8));
        for k in [2, 3, 6, 7] {
            let v: Vec<i32> = (0..64).flat_map(|a| (0..64).map(move |b| trapezoid(k, a, b))).collect();
            assert_eq!((v.iter().min(), v.iter().max()), (Some(&-k), Some(&k)));
        }
    }
}
