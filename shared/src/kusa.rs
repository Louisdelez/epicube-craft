//! Les herbes, comme celles de Minecraft 26.3 (TallGrassBlock, DoublePlantBlock, DryVegetationBlock, BushBlock,
//! ShortDryGrassBlock, TallDryGrassBlock, FireflyBushBlock) :
//!
//! | Minecraft | Epicube |
//! |---|---|
//! | herbes (short_grass) | herbes susuki (`TALLGRASS`), deja la |
//! | fougere (fern) | fougere warabi |
//! | hautes herbes, grande fougere (deux blocs) | hautes herbes kaya, grande fougere zenmai |
//! | buisson mort (dead_bush) | buisson mort kareki |
//! | buisson (bush) | buisson sasa |
//! | herbe seche, haute herbe seche | herbe seche kareshiba, haute herbe seche (kare-susuki) |
//! | buisson a lucioles (firefly_bush, lumiere 2) | buisson hotarubukuro |
//! | buisson rouge (red_shrub, l'erabliere) | dōdan rouge (`tsuika::DODAN`) |
//!
//! L'engrais fait grandir les herbes et la fougere (deux blocs), l'herbe seche (en haute herbe seche), et etend le
//! sasa, le hotarubukuro et la haute herbe seche a cote d'eux. Elles naissent par touffes selon le biome (les
//! `patch_*` de Minecraft) : voir `Veg`.
use crate::blocks::*;
use crate::gen::Biome;
use crate::signal::{add, P3, DIRS4};
use crate::util::Rng;

/// Les plantes de deux blocs : les grandes fleurs, les hautes herbes, la grande fougere et le fuki. La moitie haute porte
/// `DOOR_UPPER`, comme une porte.
pub fn double(b: B) -> bool {
    crate::flowers::tall(b) || matches!(b, KAYA | ZENMAI | FUKI) || crate::apport::haute(b)
}

/// Les herbes de ce module (pas les susuki).
pub fn any(b: B) -> bool {
    matches!(b, WARABI | KAYA | ZENMAI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HOTARUBUKURO | crate::tsuika::DODAN)
}

/// Le sol (l'etiquette `dirt` de Minecraft, et la terre labouree) : ce qui porte les herbes, la fougere et les
/// buissons.
pub fn soil(b: B) -> bool {
    matches!(b, GRASS | DIRT | SNOW | MOSS | CRIMSON_MOSS | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | FARMLAND)
}

/// Ce qui porte le buisson mort et les herbes seches (`dry_vegetation_may_place_on`) : le sol, le sable, la terre
/// cuite.
pub fn dry_soil(b: B) -> bool {
    soil(b) || b == SAND || b == AKASUNA || b == SUYAKI || crate::dyes::terracotta_color(b).is_some()
}

/// Ce que la plante `b` veut dessous (sa moitie basse, pour la moitie haute d'une plante de deux blocs).
pub fn holds(b: B, below: B) -> bool {
    match b {
        KAYA | ZENMAI => soil(below) || below == b,
        KAREKI | KARESHIBA | KARE_SUSUKI => dry_soil(below),
        _ => soil(below),
    }
}

/// Ce que donne l'engrais en grandissant : les herbes, la fougere (en deux blocs) et l'herbe seche.
pub fn grown(b: B) -> Option<B> {
    match b {
        TALLGRASS => Some(KAYA),
        WARABI => Some(ZENMAI),
        KARESHIBA => Some(KARE_SUSUKI),
        _ => None,
    }
}

/// Ce que l'engrais seme a cote (BonemealableBlock.findSpreadableNeighbourPos) : le sasa et le hotarubukuro
/// eux-memes, la haute herbe seche de l'herbe seche.
pub fn spreads(b: B) -> Option<B> {
    match b {
        SASA | HOTARUBUKURO | crate::tsuika::DODAN => Some(b),
        KARE_SUSUKI => Some(KARESHIBA),
        _ => None,
    }
}

/// La case voisine (des quatre cotes, dans un ordre tire au hasard) ou la plante `b` pousse : de l'air, et le bon
/// sol dessous. `get` donne le bloc d'une case.
pub fn neighbour(get: &dyn Fn(P3) -> B, p: P3, b: B, rng: &mut Rng) -> Option<P3> {
    let mut dirs = DIRS4;
    for i in (1..4).rev() {
        dirs.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    dirs.into_iter().map(|d| add(p, d)).find(|q| get(*q) == AIR && holds(b, get(add(*q, [0, -1, 0]))))
}

/// Les touffes de Minecraft (`patch_grass_*`, `patch_tall_grass*`, `patch_large_fern`, `patch_bush`,
/// `patch_dead_bush*`, `patch_dry_grass_*`, `patch_firefly_bush*`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Veg {
    GrassPlain,
    GrassForest,
    GrassNormal,
    GrassJungle,
    GrassSavanna,
    GrassTaiga,
    GrassTaiga2,
    GrassBadlands,
    TallGrass,
    TallGrass2,
    LargeFern,
    Bush,
    DeadBush,
    DeadBush2,
    DryGrassDesert,
    FireflyNearWater,
    FireflyNearWaterSwamp,
    FireflySwamp,
    /// Le dōdan rouge de l'erabliere (`patch_red_shrub`).
    RedShrub,
}

pub const VEGS: [Veg; 19] = [
    Veg::GrassPlain,
    Veg::GrassForest,
    Veg::GrassNormal,
    Veg::GrassJungle,
    Veg::GrassSavanna,
    Veg::GrassTaiga,
    Veg::GrassTaiga2,
    Veg::GrassBadlands,
    Veg::TallGrass,
    Veg::TallGrass2,
    Veg::LargeFern,
    Veg::Bush,
    Veg::DeadBush,
    Veg::DeadBush2,
    Veg::DryGrassDesert,
    Veg::FireflyNearWater,
    Veg::FireflyNearWaterSwamp,
    Veg::FireflySwamp,
    Veg::RedShrub,
];

/// Les touffes d'un endroit, selon son biome et son bois : la plaine (et sa savane de matsu), les bois de la foret
/// (le bois sombre sans sasa), la foret de sugi (la taiga ; ses vieilles forets ont aussi leurs buissons morts), la
/// bambouseraie (la jungle), les dunes (le desert), le marais ; l'erabliere comme la foret, les neiges comme la taiga,
/// les montagnes comme les collines (leurs herbes).
/// Les touffes d'un pays de la generation 2.
pub fn vegs_of(p: crate::pays::Pays) -> &'static [Veg] {
    use crate::pays::Pays::*;
    match p {
        Plains | SunflowerPlains => &[Veg::TallGrass2, Veg::Bush, Veg::GrassPlain, Veg::FireflyNearWater],
        Meadow => &[Veg::TallGrass, Veg::GrassForest],
        Savanna | SavannaPlateau | WindsweptSavanna => &[Veg::TallGrass, Veg::GrassSavanna, Veg::FireflyNearWater],
        DarkForest | PaleGarden => &[Veg::GrassForest, Veg::FireflyNearWater],
        DappledForest => &[Veg::Bush, Veg::GrassForest, Veg::FireflyNearWater, Veg::RedShrub],
        Forest | FlowerForest | BirchForest | OldGrowthBirchForest | CherryGrove => &[Veg::Bush, Veg::GrassForest, Veg::FireflyNearWater],
        OldGrowthPineTaiga | OldGrowthSpruceTaiga => &[Veg::LargeFern, Veg::GrassTaiga, Veg::DeadBush, Veg::FireflyNearWater],
        Taiga | SnowyTaiga | Grove | WindsweptForest => &[Veg::LargeFern, Veg::GrassTaiga2, Veg::FireflyNearWater],
        SnowyPlains | IceSpikes => &[Veg::GrassBadlands],
        Jungle | SparseJungle | BambooJungle => &[Veg::GrassJungle, Veg::FireflyNearWater],
        Desert => &[Veg::GrassBadlands, Veg::DryGrassDesert, Veg::DeadBush2],
        Badlands | ErodedBadlands | WoodedBadlands => &[Veg::GrassBadlands, Veg::DeadBush2],
        Swamp | MangroveSwamp => &[Veg::GrassNormal, Veg::DeadBush, Veg::FireflySwamp, Veg::FireflyNearWaterSwamp],
        River => &[Veg::GrassNormal, Veg::FireflyNearWater],
        WindsweptHills | WindsweptGravellyHills | StonyShore => &[Veg::GrassNormal],
        _ => &[],
    }
}

/// Les touffes d'une colonne : de son pays en generation 2, de son biome et de son bois en generation 1.
pub fn vegs_here(seed: crate::gen::Seed, x: i32, z: i32, biome: Biome) -> &'static [Veg] {
    if seed.deep() {
        vegs_of(crate::gen::pays_at(seed, x, z))
    } else {
        vegs(biome, crate::gen::wood(seed, x, z, biome))
    }
}

pub fn vegs(biome: Biome, wood: Option<&'static crate::gen::Wood>) -> &'static [Veg] {
    use crate::gen::{KEYAKI_WOOD, MATSU_SAVANNA, OLD_SLIM_FOREST, OLD_SUGI_FOREST, SNOW_FIELD};
    let is = |w: &'static crate::gen::Wood| wood.is_some_and(|x| std::ptr::eq(x, w));
    match biome {
        Biome::Plains if is(&MATSU_SAVANNA) => &[Veg::TallGrass, Veg::GrassSavanna, Veg::FireflyNearWater],
        Biome::Plains => &[Veg::TallGrass2, Veg::Bush, Veg::GrassPlain, Veg::FireflyNearWater],
        Biome::Forest if is(&KEYAKI_WOOD) => &[Veg::GrassForest, Veg::FireflyNearWater],
        Biome::Maple => &[Veg::Bush, Veg::GrassForest, Veg::FireflyNearWater, Veg::RedShrub],
        Biome::Forest => &[Veg::Bush, Veg::GrassForest, Veg::FireflyNearWater],
        Biome::Cedar if is(&OLD_SUGI_FOREST) || is(&OLD_SLIM_FOREST) => &[Veg::LargeFern, Veg::GrassTaiga, Veg::DeadBush, Veg::FireflyNearWater],
        Biome::Snow if is(&SNOW_FIELD) => &[Veg::GrassBadlands],
        Biome::Cedar | Biome::Snow => &[Veg::LargeFern, Veg::GrassTaiga2, Veg::FireflyNearWater],
        Biome::Bamboo => &[Veg::GrassJungle, Veg::FireflyNearWater],
        Biome::Desert => &[Veg::GrassBadlands, Veg::DryGrassDesert, Veg::DeadBush2],
        Biome::Swamp => &[Veg::GrassNormal, Veg::DeadBush, Veg::FireflySwamp, Veg::FireflyNearWaterSwamp],
        Biome::Mountain => &[Veg::GrassNormal],
        Biome::Volcano => &[],
    }
}

/// Les touffes d'un chunk : combien d'essais, et la chance de chacun (un sur `rarity`). La plaine compte selon le
/// bruit des fleurs (NoiseThresholdCountPlacement).
pub fn tries(veg: Veg, seed: crate::gen::Seed, x: i32, z: i32) -> (u32, u32) {
    let noise = crate::util::noise2(x as f64 * 0.005, z as f64 * 0.005, seed.wrapping_add(2345));
    match veg {
        Veg::GrassPlain => (if noise < -0.8 { 5 } else { 10 }, 1),
        Veg::GrassForest => (2, 1),
        Veg::GrassNormal => (5, 1),
        Veg::GrassJungle => (25, 1),
        Veg::GrassSavanna => (20, 1),
        Veg::GrassTaiga => (7, 1),
        Veg::GrassTaiga2 | Veg::GrassBadlands | Veg::DeadBush => (1, 1),
        Veg::TallGrass | Veg::LargeFern => (1, 5),
        Veg::TallGrass2 => (if noise < -0.8 { 0 } else { 7 }, 32),
        Veg::Bush => (1, 4),
        Veg::DeadBush2 | Veg::FireflyNearWater => (2, 1),
        Veg::DryGrassDesert => (1, 3),
        Veg::FireflyNearWaterSwamp => (3, 1),
        Veg::FireflySwamp => (1, 8),
        Veg::RedShrub => (1, 1),
    }
}

/// Une touffe : les plantes essayees, et leur ecart au centre (en largeur et en hauteur, en trapeze).
pub fn spread(veg: Veg) -> (u32, i32, i32) {
    match veg {
        Veg::TallGrass | Veg::TallGrass2 | Veg::LargeFern => (96, 7, 3),
        Veg::Bush => (24, 5, 3),
        Veg::RedShrub => (8, 7, 3),
        Veg::DeadBush | Veg::DeadBush2 => (4, 7, 3),
        Veg::DryGrassDesert => (64, 7, 3),
        Veg::FireflyNearWater | Veg::FireflyNearWaterSwamp | Veg::FireflySwamp => (20, 4, 3),
        _ => (32, 7, 3),
    }
}

/// La plante d'un essai (`a` tire pour lui) : la taiga a quatre fougeres pour une herbe, la jungle trois herbes pour
/// une fougere, le desert autant d'herbes seches basses que hautes.
pub fn pick(veg: Veg, a: u32) -> B {
    match veg {
        Veg::GrassTaiga | Veg::GrassTaiga2 => {
            if a % 5 == 0 {
                TALLGRASS
            } else {
                WARABI
            }
        }
        Veg::GrassJungle => {
            if a % 4 == 0 {
                WARABI
            } else {
                TALLGRASS
            }
        }
        Veg::TallGrass | Veg::TallGrass2 => KAYA,
        Veg::LargeFern => ZENMAI,
        Veg::Bush => SASA,
        Veg::RedShrub => crate::tsuika::DODAN,
        Veg::DeadBush | Veg::DeadBush2 => KAREKI,
        Veg::DryGrassDesert => {
            if a % 2 == 0 {
                KARESHIBA
            } else {
                KARE_SUSUKI
            }
        }
        Veg::FireflyNearWater | Veg::FireflyNearWaterSwamp | Veg::FireflySwamp => HOTARUBUKURO,
        _ => TALLGRASS,
    }
}

/// Le buisson a lucioles des rives : l'eau doit toucher le sol qui le porte, d'un des quatre cotes.
pub fn near_water(veg: Veg) -> bool {
    matches!(veg, Veg::FireflyNearWater | Veg::FireflyNearWaterSwamp)
}

/// L'assombrissement du ciel, de 0 (plein jour) a 11 (nuit) (Level.getSkyDarken) : `time` de 0 a 1 (0 : le lever,
/// 0,25 : midi), la pluie et l'orage de 0 a 1 en retirent chacun jusqu'a 5/16 du jour.
pub fn sky_darken(time: f32, rain: f32, thunder: f32) -> u8 {
    let day = ((time * std::f32::consts::TAU).sin() * 2.0 + 0.5).clamp(0.0, 1.0);
    let light = day * (1.0 - rain * 5.0 / 16.0) * (1.0 - rain * thunder * 5.0 / 16.0);
    ((1.0 - light) * 11.0).round() as u8
}

/// Les lucioles d'un hotarubukuro sortent-elles (FireflyBushBlock.animateTick) : quand la lumiere la plus forte de
/// sa case, celle du ciel moins son assombrissement ou celle des blocs, ne depasse pas 13 ; sept fois sur dix par
/// tick, alors.
pub fn fireflies_out(sky: u8, block: u8, darken: u8) -> bool {
    sky.saturating_sub(darken).max(block) <= 13
}

/// Ou nait une luciole autour du hotarubukuro en `p`, d'apres trois tirages de 0 a 1 : dans un pave de 10 x 5 x 10
/// cases, a partir de sa case et au-dessus.
pub fn firefly_spot(p: P3, r: [f32; 3]) -> [f32; 3] {
    [p[0] as f32 + r[0] * 10.0 - 5.0, p[1] as f32 + r[1] * 5.0, p[2] as f32 + r[2] * 10.0 - 5.0]
}

/// Une luciole vit de 200 a 300 ticks (de 10 a 15 secondes) ; a chaque tick, une fois sur vingt, elle repart dans
/// une direction tiree au hasard, jusqu'a un vingtieme de bloc par tick sur chaque axe, freinee de 4 % par tick ;
/// elle meurt dans un bloc qui n'est pas de l'air.
pub const FIREFLY_LIFE: (f32, f32) = (10.0, 15.0);

/// Son eclat a la fraction `t` de sa vie (getFadeAmount) : elle s'allume sur le premier tiers de sa vie (0,3) et
/// s'eteint sur la derniere moitie (0,5).
pub fn firefly_glow(t: f32) -> f32 {
    if t < 0.3 {
        t / 0.3
    } else if t > 0.5 {
        ((1.0 - t) / 0.5).max(0.0)
    } else {
        1.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_holds_them_and_what_bone_meal_does() {
        assert!(holds(WARABI, GRASS) && holds(WARABI, FARMLAND) && !holds(WARABI, SAND));
        assert!(holds(KAREKI, SAND) && holds(KARESHIBA, SUYAKI) && holds(KAREKI, DIRT) && !holds(KAREKI, STONE));
        assert!(holds(KAYA, KAYA) && !holds(KAYA, STONE));
        assert_eq!((grown(TALLGRASS), grown(WARABI), grown(KARESHIBA), grown(KAYA)), (Some(KAYA), Some(ZENMAI), Some(KARE_SUSUKI), None));
        assert_eq!((spreads(SASA), spreads(KARE_SUSUKI), spreads(KAREKI)), (Some(SASA), Some(KARESHIBA), None));
        assert_eq!(spreads(crate::tsuika::DODAN), Some(crate::tsuika::DODAN));
        assert!(holds(crate::tsuika::DODAN, GRASS) && !holds(crate::tsuika::DODAN, STONE));
        assert!(vegs_of(crate::pays::Pays::DappledForest).contains(&Veg::RedShrub) && !vegs_of(crate::pays::Pays::Forest).contains(&Veg::RedShrub));
        assert!(double(KAYA) && double(crate::flowers::HIMAWARI) && !double(WARABI));
        // Un seul voisin libre sur de la terre : on le trouve, quel que soit le tirage.
        let get = |q: P3| if q[1] < 0 { if q == [0, -1, 1] { DIRT } else { STONE } } else { AIR };
        for s in 0..20 {
            assert_eq!(neighbour(&get, [0, 0, 0], SASA, &mut Rng::new(s)), Some([0, 0, 1]));
        }
        assert_eq!(neighbour(&|q: P3| if q[1] < 0 { STONE } else { AIR }, [0, 0, 0], SASA, &mut Rng::new(1)), None);
    }

    #[test]
    fn each_biome_has_its_patches() {
        assert_eq!(vegs(Biome::Desert, None), &[Veg::GrassBadlands, Veg::DryGrassDesert, Veg::DeadBush2]);
        assert!(vegs(Biome::Cedar, None).contains(&Veg::LargeFern));
        let mut fern = 0;
        for a in 0..1000 {
            fern += (pick(Veg::GrassTaiga, a) == WARABI) as u32;
        }
        assert_eq!(fern, 800);
        assert_eq!((spread(Veg::Bush), tries(Veg::TallGrass, crate::gen::Seed::v1(1), 0, 0)), ((24, 5, 3), (1, 5)));
    }

    #[test]
    fn fireflies_come_out_in_the_dark() {
        // Midi au soleil : non ; minuit ou sous un couvert : oui ; une lanterne tout pres les chasse.
        let (noon, midnight) = (sky_darken(0.25, 0.0, 0.0), sky_darken(0.75, 0.0, 0.0));
        assert_eq!((noon, midnight), (0, 11));
        assert!(!fireflies_out(15, 0, noon) && fireflies_out(15, 0, midnight) && fireflies_out(12, 0, noon));
        assert!(!fireflies_out(15, 14, midnight));
        // La pluie assombrit le jour.
        assert!(sky_darken(0.25, 1.0, 0.0) > 2 && sky_darken(0.25, 1.0, 1.0) > sky_darken(0.25, 1.0, 0.0));
        assert_eq!(firefly_spot([10, 64, 10], [0.0, 1.0, 1.0]), [5.0, 69.0, 15.0]);
        assert_eq!((firefly_glow(0.0), firefly_glow(0.15), firefly_glow(0.4), firefly_glow(0.75), firefly_glow(1.0)), (0.0, 0.5, 1.0, 0.5, 0.0));
    }
}
