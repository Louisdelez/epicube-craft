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
//! | rose de wither | kuro-higanbana (lycoris noir) | noir |
//! | fleur-torche | kagaribibana (cyclamen) | orange |
//! | fleur-oeil ouverte, fermee | gekka bijin eclos, ferme (la belle-de-nuit) | orange, gris |
//!
//! Puis les grandes fleurs (TallFlowerBlock, deux blocs de haut) : himawari (tournesol, jaune), hagi (lilas,
//! magenta), tsutsuji (rosier, rouge), shakuyaku (pivoine, rose), utsubokazura (sarracenie, cyan), deux teintures
//! chacune ; les petales de sakura et les nobana (PinkPetalsBlock, les fleurs sauvages), un a quatre par bloc, une
//! teinture rose ou jaune chacun ; et le kusudama (la fleur a spores), pendu sous un bloc.
//!
//! Elles naissent par touffes, selon le biome, comme les `placed_feature` de Minecraft (`flower_default`,
//! `flower_warm`, `flower_plains`, `flower_swamp`, `flower_flower_forest`, `flower_cherry`, `forest_flowers`,
//! `patch_sunflower`), et l'engrais sur l'herbe en fait pousser une sur huit, choisie de la meme facon.
use crate::blocks::{B, CACTUS_FLOWER, FLOWER};
use crate::dyes;
use crate::gen::Biome;

/// Premiere fleur, nombre de petites fleurs, et fin (exclue) de la plage gardee pour toutes.
pub const START: B = dyes::END;
pub const COUNT: u8 = 16;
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
/// Le lycoris noir (la rose de wither) : qui le touche se fane (`effects::WITHER`).
pub const KURO_HIGANBANA: B = START + 12;
pub const KAGARIBIBANA: B = START + 13;
/// Le gekka bijin, eclos la nuit, ferme le jour (EyeblossomBlock).
pub const GEKKA: B = START + 14;
pub const GEKKA_TOJI: B = START + 15;

/// Les grandes fleurs, de deux blocs : la moitie haute porte `UPPER` (comme une porte).
pub const HIMAWARI: B = START + 16;
pub const HAGI: B = START + 17;
pub const TSUTSUJI: B = START + 18;
pub const SHAKUYAKU: B = START + 19;
/// L'utsubokazura (la sarracenie), venue apres les petales.
pub const UTSUBOKAZURA: B = START + 21;
pub const TALL_COUNT: u8 = 5;
pub const UPPER: u8 = crate::blocks::DOOR_UPPER;
pub const TALL_NAMES: [&str; TALL_COUNT as usize] = ["Himawari", "Hagi", "Tsutsuji", "Shakuyaku", "Utsubokazura"];
pub const TALL_KEYS: [&str; TALL_COUNT as usize] = ["himawari", "hagi", "tsutsuji", "shakuyaku", "utsubokazura"];
const TALL_DYES: [u8; TALL_COUNT as usize] = [dyes::YELLOW, dyes::MAGENTA, dyes::RED, dyes::PINK, dyes::CYAN];
/// Les grandes fleurs, dans l'ordre de leur rang.
pub const TALL: [B; TALL_COUNT as usize] = [HIMAWARI, HIMAWARI + 1, HIMAWARI + 2, HIMAWARI + 3, UTSUBOKAZURA];

/// Les petales de sakura : leur nombre moins un (bits 0 et 1) et leur sens (bits 2 et 3).
pub const HANABIRA: B = START + 20;
/// Les nobana (les fleurs sauvages), comme les petales.
pub const NOBANA: B = START + 22;
/// Le kusudama (la fleur a spores) : il pend sous un appui en son milieu et laisse tomber ses spores.
pub const KUSUDAMA: B = START + 23;

pub const NAMES: [&str; COUNT as usize] =
    ["Tanpopo", "Tanpopo dorée", "Kakitsubata", "Azami", "Nazuna", "Tsubaki", "Oniyuri", "Shirayuri", "Nadeshiko", "Nojigiku", "Kikyō", "Suzuran", "Kuro-higanbana", "Kagaribibana", "Gekka bijin éclos", "Gekka bijin fermé"];
pub const KEYS: [&str; COUNT as usize] =
    ["tanpopo", "tanpopo_doree", "kakitsubata", "azami", "nazuna", "tsubaki", "oniyuri", "shirayuri", "nadeshiko", "nojigiku", "kikyo", "suzuran", "kuro_higanbana", "kagaribibana", "gekka_bijin", "gekka_bijin_ferme"];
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
    dyes::BLACK,
    dyes::ORANGE,
    dyes::ORANGE,
    dyes::GRAY,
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
    TALL.iter().position(|t| *t == b)
}

/// Une grande fleur, de deux blocs.
pub fn tall(b: B) -> bool {
    tall_index(b).is_some()
}

/// Les petales de sakura et les nobana : un a quatre par bloc, tournes.
pub fn petals(b: B) -> bool {
    matches!(b, HANABIRA | NOBANA)
}

/// Combien de petales un bloc de petales porte (1 a 4).
pub fn petal_count(m: u8) -> u8 {
    (m & 3) + 1
}

/// Une fleur de la plage, quelle qu'elle soit.
pub fn any(b: B) -> bool {
    index(b).is_some() || tall(b) || petals(b) || b == KUSUDAMA
}

/// Ce que butine la mitsubachi et ce qui l'attire en main (`bee_attractive`, `flowers`) : les fleurs, petites et
/// grandes, les petales et les nobana, le kusudama, la fleur de saboten, le feuillage du sakura et la pousse du
/// hirugi ; pas le gekka bijin ferme. Sur la Terre, toutes celles qui ont du nectar ou du pollen a
/// prendre (la linaigrette et les herbes s'en remettent au vent).
pub fn bee_food(b: B) -> bool {
    use crate::apport as ap;
    (ap::COQUELICOT..=ap::ANEMONE).contains(&b)
        || (ap::VERGE_D_OR..=ap::IMMORTELLE).contains(&b)
        || matches!(b, ap::GENTIANE_BLEUE | ap::NARCISSE | ap::EDELWEISS | ap::TULIPE_SAUVAGE | ap::PROTEE | ap::ALOES | ap::OISEAU_DE_PARADIS | ap::HELICONIA | ap::BROMELIA | ap::ORCHIDEE | ap::GINGEMBRE)
        || matches!(b, ap::BANKSIA | ap::GREVILLEE | ap::PATTE_DE_KANGOUROU | ap::LOBELIE_GEANTE | ap::PUYA | ap::SAXIFRAGE | ap::DRYADE | ap::SILENE | ap::ROSE_DU_DESERT | ap::HIBISCUS | ap::ASPHODELE)
        || matches!(b, ap::LUPIN | ap::RUDBECKIE | ap::CASTILLEJA | ap::ECHINACEE | ap::PAVOT | ap::TRILLE | ap::RHODODENDRON | ap::ANCOLIE | ap::CANNEBERGE) || (small(b) && b != GEKKA_TOJI) || tall(b) || petals(b) || matches!(b, CACTUS_FLOWER | KUSUDAMA) || b == crate::blocks::LEAVES || b == crate::woods::sapling(crate::woods::HIRUGI)
}

/// La teinture qu'une fleur donne a l'etabli.
pub fn dye(b: B) -> Option<u8> {
    match b {
        FLOWER => Some(dyes::RED),
        CACTUS_FLOWER | HANABIRA => Some(dyes::PINK),
        NOBANA => Some(dyes::YELLOW),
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
    /// `wildflowers_birch_forest` : des nobana, 1 a 4, tournes au hasard ; 3 essais, chacun une fois sur deux.
    Wildflowers,
    /// `pale_garden_flowers` : des gekka bijin fermes, une fois sur 8, en grande touffe.
    PaleGarden,
    /// `flower_pale_garden` : un gekka bijin ferme seul, une fois sur 32.
    PaleGardenOne,
}

/// Toutes les sortes de touffes, dans l'ordre ou le monde les pose : les grandes fleurs d'abord.
pub const PATCHES: [Patch; 11] = [
    Patch::ForestFlowers,
    Patch::Sunflower,
    Patch::Wildflowers,
    Patch::Default,
    Patch::Warm,
    Patch::Plains,
    Patch::Swamp,
    Patch::FlowerForest,
    Patch::Cherry,
    Patch::PaleGarden,
    Patch::PaleGardenOne,
];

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

/// Les touffes d'un endroit : celles de son biome, sauf dans deux bois de la foret. Le bois de shirakaba
/// (birch_forest) ajoute ses nobana ; le jardin pale de yanagi (pale_garden) n'a que ses gekka bijin.
pub fn patches_at(biome: Biome, wood: Option<&'static crate::gen::Wood>) -> &'static [Patch] {
    use crate::gen::{OLD_SHIRAKABA_GROVE, SHIRAKABA_GROVE, YANAGI_GARDEN};
    let is = |w: &'static crate::gen::Wood| wood.is_some_and(|x| std::ptr::eq(x, w));
    if is(&YANAGI_GARDEN) {
        &[Patch::PaleGarden, Patch::PaleGardenOne]
    } else if is(&SHIRAKABA_GROVE) || is(&OLD_SHIRAKABA_GROVE) {
        &[Patch::Cherry, Patch::Wildflowers]
    } else {
        patches(biome)
    }
}

/// Les touffes d'un pays de la generation 2 (les fleurs de chaque biome de Minecraft) : la plaine, la plaine de
/// himawari, l'alpage (fleurs sauvages), les forets (grandes fleurs, et le jardin de Hitachi ses onze fleurs), les
/// shirakaba et leurs nobana, le jardin pale, le sakura, le marais, les pays chauds, et le froid ; rien ailleurs.
pub fn patches_of(p: crate::pays::Pays) -> &'static [Patch] {
    use crate::pays::Pays::*;
    match p {
        Plains => &[Patch::Plains],
        SunflowerPlains => &[Patch::Sunflower, Patch::Plains],
        Meadow => &[Patch::Wildflowers, Patch::Plains],
        Forest | DarkForest => &[Patch::ForestFlowers, Patch::Default],
        FlowerForest | DappledForest => &[Patch::ForestFlowers, Patch::FlowerForest],
        BirchForest | OldGrowthBirchForest => &[Patch::ForestFlowers, Patch::Wildflowers, Patch::Default],
        PaleGarden => &[Patch::PaleGarden, Patch::PaleGardenOne],
        CherryGrove => &[Patch::Cherry],
        Swamp => &[Patch::Swamp],
        Jungle | SparseJungle | BambooJungle | Savanna | SavannaPlateau | WindsweptSavanna => &[Patch::Warm],
        Taiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | SnowyTaiga | Grove | SnowyPlains | WindsweptHills | WindsweptForest | WindsweptGravellyHills | River => &[Patch::Default],
        _ => &[],
    }
}

/// Les touffes d'une colonne : celles de son pays en generation 2, de son biome et de son bois en generation 1.
pub fn patches_here(seed: crate::gen::Seed, x: i32, z: i32, biome: Biome) -> &'static [Patch] {
    if seed.deep() {
        patches_of(crate::gen::pays_at(seed, x, z))
    } else {
        patches_at(biome, crate::gen::wood(seed, x, z, biome))
    }
}

/// Ce que l'engrais fait pousser sur l'herbe de cette colonne.
pub fn bonemeal_here(seed: crate::gen::Seed, x: i32, z: i32) -> Option<Patch> {
    if seed.deep() {
        patches_of(crate::gen::pays_at(seed, x, z)).iter().copied().find(|p| !matches!(p, Patch::ForestFlowers | Patch::Sunflower))
    } else {
        bonemeal(crate::gen::column(seed, x, z).1)
    }
}

/// Ce que l'engrais fait pousser sur l'herbe de ce biome (les touffes de l'etiquette `can_spawn_from_bone_meal` :
/// pas les grandes fleurs).
pub fn bonemeal(biome: Biome) -> Option<Patch> {
    patches(biome).iter().copied().find(|p| !matches!(p, Patch::ForestFlowers | Patch::Sunflower))
}

/// La plaine aux tournesols : les parties de la plaine ou un bruit lent depasse 0,45.
fn sunflower_plains(seed: crate::gen::Seed, x: i32, z: i32) -> bool {
    crate::util::noise2(x as f64 / 320.0, z as f64 / 320.0, seed.wrapping_add(4567)) > 0.45
}

/// Le bruit des fleurs de la plaine (seed 2345, a l'echelle 0,005) : sous -0,8, les tulipes.
fn plains_noise(seed: crate::gen::Seed, x: i32, z: i32) -> f32 {
    crate::util::noise2(x as f64 * 0.005, z as f64 * 0.005, seed.wrapping_add(2345))
}

/// Combien d'essais de touffe un chunk de ce biome fait, et la chance de chacun (un sur `rarity`).
pub fn tries(patch: Patch, seed: crate::gen::Seed, x: i32, z: i32) -> (u32, u32) {
    match patch {
        Patch::Default | Patch::Swamp => (1, 32),
        Patch::Warm => (1, 16),
        Patch::Plains => (if plains_noise(seed, x, z) < -0.8 { 15 } else { 4 }, 32),
        Patch::FlowerForest => (3, 2),
        Patch::Cherry => (if plains_noise(seed, x, z) < -0.8 { 5 } else { 10 }, 1),
        Patch::ForestFlowers => (1, 35),
        Patch::Sunflower => ((seed.deep() || sunflower_plains(seed, x + 8, z + 8)) as u32, 3),
        Patch::Wildflowers => (3, 2),
        Patch::PaleGarden => (1, 8),
        Patch::PaleGardenOne => (1, 32),
    }
}

/// Une touffe : le nombre de fleurs essayees, et l'ecart au centre (en largeur et en hauteur, en trapeze).
pub fn spread(patch: Patch) -> (u32, i32, i32) {
    match patch {
        Patch::Default | Patch::Warm => (64, 7, 3),
        Patch::Plains | Patch::Swamp => (64, 6, 2),
        Patch::FlowerForest | Patch::Cherry => (96, 6, 2),
        Patch::ForestFlowers | Patch::Sunflower | Patch::PaleGarden => (96, 7, 3),
        Patch::Wildflowers => (64, 6, 2),
        Patch::PaleGardenOne => (1, 0, 0),
    }
}

/// La fleur qui pousse en (x, z) dans une touffe de ce genre, et son etat ; `whole` est tire une fois pour toute la
/// touffe, `a` et `b` pour chaque fleur.
pub fn pick(patch: Patch, seed: crate::gen::Seed, x: i32, z: i32, whole: u32, a: u32, b: u32) -> (B, u8) {
    let flower = match patch {
        // Seize etats egalement probables : quatre nombres, quatre sens.
        Patch::Cherry => return (HANABIRA, (a % 16) as u8),
        Patch::Wildflowers => return (NOBANA, (a % 16) as u8),
        Patch::PaleGarden | Patch::PaleGardenOne => GEKKA_TOJI,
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
            assert!(small(b) && (bee_food(b) || b == GEKKA_TOJI) && dye(b).is_some(), "{b}");
        }
        assert_eq!((dye(TANPOPO), dye(KIKYO), dye(SUZURAN), dye(KAKITSUBATA)), (Some(dyes::YELLOW), Some(dyes::BLUE), Some(dyes::WHITE), Some(dyes::LIGHT_BLUE)));
        assert!(!small(CACTUS_FLOWER) && bee_food(CACTUS_FLOWER));
        for b in TALL {
            assert!(tall(b) && !small(b) && bee_food(b) && dye(b).is_some() && dye_count(b) == 2);
        }
        assert_eq!((dye(HANABIRA), dye_count(HANABIRA), petal_count(3 | 8)), (Some(dyes::PINK), 1, 4));
        assert!(END <= crate::blocks::HIGH.end);
        assert_eq!((dye(KURO_HIGANBANA), dye(GEKKA), dye(GEKKA_TOJI), dye(UTSUBOKAZURA), dye_count(UTSUBOKAZURA), dye(NOBANA), dye(KUSUDAMA)), (Some(dyes::BLACK), Some(dyes::ORANGE), Some(dyes::GRAY), Some(dyes::CYAN), 2, Some(dyes::YELLOW), None));
        assert!(small(GEKKA_TOJI) && !bee_food(GEKKA_TOJI) && bee_food(GEKKA) && bee_food(KUSUDAMA) && petals(NOBANA) && tall_index(UTSUBOKAZURA) == Some(4));
    }

    #[test]
    fn patches_pick_the_flowers_of_their_biome() {
        // Le defaut : deux lycoris pour un tanpopo.
        let reds = (0..300u32).filter(|a| pick(Patch::Default, crate::gen::Seed::v1(1), 0, 0, 0, *a, 0).0 == FLOWER).count();
        assert_eq!(reds, 200);
        assert_eq!(pick(Patch::Swamp, crate::gen::Seed::v1(1), 5, 5, 0, 7, 9), (KAKITSUBATA, 0));
        // Les petales : seize etats ; les grandes fleurs : une sorte par touffe.
        let states: std::collections::HashSet<u8> = (0..64).map(|a| pick(Patch::Cherry, crate::gen::Seed::v1(1), 0, 0, 0, a, 0).1).collect();
        assert_eq!(states.len(), 16);
        assert!((0..30).all(|a| pick(Patch::ForestFlowers, crate::gen::Seed::v1(1), 0, 0, 4, a, a).0 == pick(Patch::ForestFlowers, crate::gen::Seed::v1(1), 9, 9, 4, 0, 0).0));
        assert_eq!(bonemeal(Biome::Maple), Some(Patch::FlowerForest));
        assert_eq!(bonemeal(Biome::Plains), Some(Patch::Plains));
        assert_eq!(bonemeal(Biome::Forest), Some(Patch::Cherry));
        assert_eq!(bonemeal(Biome::Desert), None);
        // Le bois de shirakaba a ses nobana, le jardin pale ses gekka bijin fermes, seuls.
        assert_eq!(patches_at(Biome::Forest, Some(&crate::gen::SHIRAKABA_GROVE)), &[Patch::Cherry, Patch::Wildflowers]);
        assert_eq!(patches_at(Biome::Forest, Some(&crate::gen::YANAGI_GARDEN)), &[Patch::PaleGarden, Patch::PaleGardenOne]);
        assert_eq!(patches_at(Biome::Plains, None), patches(Biome::Plains));
        assert_eq!((pick(Patch::Wildflowers, crate::gen::Seed::v1(1), 0, 0, 0, 7, 0), pick(Patch::PaleGarden, crate::gen::Seed::v1(1), 0, 0, 0, 7, 0)), ((NOBANA, 7), (GEKKA_TOJI, 0)));
        // La foret de fleurs : les onze, selon l'endroit.
        let seen: std::collections::HashSet<B> = (0..400).flat_map(|x| (0..40).map(move |z| pick(Patch::FlowerForest, crate::gen::Seed::v1(3), x * 7, z * 7, 0, 0, 0).0)).collect();
        assert!(seen.len() >= 9, "{seen:?}");
        // La plaine : surtout des tanpopo ; des tulipes quelque part.
        let plain: Vec<B> = (0..3000).map(|i| pick(Patch::Plains, crate::gen::Seed::v1(3), i * 13, i * 5, 0, (i as u32).wrapping_mul(2654435761), (i as u32).wrapping_mul(40503) << 8).0).collect();
        assert!(plain.iter().filter(|b| **b == TANPOPO).count() > 1500);
        assert!((0..2000).any(|i| plains_noise(crate::gen::Seed::v1(3), i * 37, i * 11) < -0.8));
        for k in [2, 3, 6, 7] {
            let v: Vec<i32> = (0..64).flat_map(|a| (0..64).map(move |b| trapezoid(k, a, b))).collect();
            assert_eq!((v.iter().min(), v.iter().max()), (Some(&-k), Some(&k)));
        }
    }
}
