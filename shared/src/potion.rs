//! Les remedes de l'alambic yakuen, comme les potions de Minecraft 26.3 (Potions, PotionBrewing) : leurs
//! effets et durees, les recettes de l'alambic, la couleur des fioles, et ce que deviennent les effets
//! quand la fiole eclate (jusqu'a 4 blocs, selon la distance), quand elle laisse une brume (un quart de
//! la duree) ou quand une fleche en est enduite (un huitieme).
//!
//! Une fiole porte son remede dans le champ d'usure de la pile (les fioles ne s'usent pas).
use crate::effects::{self as fx, Effect, Kind};
use crate::items::{self, Id};

pub type Potion = u16;

pub const WATER: Potion = 0;
pub const MUNDANE: Potion = 1;
pub const THICK: Potion = 2;
pub const AWKWARD: Potion = 3;
pub const NIGHT_VISION: Potion = 4;
pub const LONG_NIGHT_VISION: Potion = 5;
pub const INVISIBILITY: Potion = 6;
pub const LONG_INVISIBILITY: Potion = 7;
pub const LEAPING: Potion = 8;
pub const LONG_LEAPING: Potion = 9;
pub const STRONG_LEAPING: Potion = 10;
pub const FIRE_RESISTANCE: Potion = 11;
pub const LONG_FIRE_RESISTANCE: Potion = 12;
pub const SWIFTNESS: Potion = 13;
pub const LONG_SWIFTNESS: Potion = 14;
pub const STRONG_SWIFTNESS: Potion = 15;
pub const SLOWNESS: Potion = 16;
pub const LONG_SLOWNESS: Potion = 17;
pub const STRONG_SLOWNESS: Potion = 18;
pub const TURTLE_MASTER: Potion = 19;
pub const LONG_TURTLE_MASTER: Potion = 20;
pub const STRONG_TURTLE_MASTER: Potion = 21;
pub const WATER_BREATHING: Potion = 22;
pub const LONG_WATER_BREATHING: Potion = 23;
pub const HEALING: Potion = 24;
pub const STRONG_HEALING: Potion = 25;
pub const HARMING: Potion = 26;
pub const STRONG_HARMING: Potion = 27;
pub const POISON: Potion = 28;
pub const LONG_POISON: Potion = 29;
pub const STRONG_POISON: Potion = 30;
pub const REGENERATION: Potion = 31;
pub const LONG_REGENERATION: Potion = 32;
pub const STRONG_REGENERATION: Potion = 33;
pub const STRENGTH: Potion = 34;
pub const LONG_STRENGTH: Potion = 35;
pub const STRONG_STRENGTH: Potion = 36;
pub const WEAKNESS: Potion = 37;
pub const LONG_WEAKNESS: Potion = 38;
pub const LUCK: Potion = 39;
pub const SLOW_FALLING: Potion = 40;
pub const LONG_SLOW_FALLING: Potion = 41;
pub const WIND_CHARGED: Potion = 42;
pub const WEAVING: Potion = 43;
pub const OOZING: Potion = 44;
pub const INFESTED: Potion = 45;
pub const COUNT: Potion = 46;

/// Un remede : son nom, et ses effets (genre, niveau, duree en ticks ; 1 pour un effet instantane).
pub struct Def {
    pub key: &'static str,
    pub name: &'static str,
    pub effects: &'static [(Kind, u8, i32)],
}

const fn p(key: &'static str, name: &'static str, effects: &'static [(Kind, u8, i32)]) -> Def {
    Def { key, name, effects }
}

pub const DEFS: [Def; COUNT as usize] = [
    p("eau", "Eau du tokkuri", &[]),
    p("banale", "Eau trouble", &[]),
    p("epaisse", "Eau trouble épaisse", &[]),
    p("reishi", "Infusion de reishi", &[]),
    p("vision_nocturne", "Remède neko-me", &[(fx::NIGHT_VISION, 0, 3600)]),
    p("vision_nocturne_longue", "Remède neko-me (long)", &[(fx::NIGHT_VISION, 0, 9600)]),
    p("invisibilite", "Remède kakure-mino", &[(fx::INVISIBILITY, 0, 3600)]),
    p("invisibilite_longue", "Remède kakure-mino (long)", &[(fx::INVISIBILITY, 0, 9600)]),
    p("saut", "Remède du tanuki", &[(fx::JUMP_BOOST, 0, 3600)]),
    p("saut_long", "Remède du tanuki (long)", &[(fx::JUMP_BOOST, 0, 9600)]),
    p("saut_fort", "Remède du tanuki II", &[(fx::JUMP_BOOST, 1, 1800)]),
    p("resistance_au_feu", "Remède de braise", &[(fx::FIRE_RESISTANCE, 0, 3600)]),
    p("resistance_au_feu_longue", "Remède de braise (long)", &[(fx::FIRE_RESISTANCE, 0, 9600)]),
    p("rapidite", "Remède kuromitsu", &[(fx::SPEED, 0, 3600)]),
    p("rapidite_longue", "Remède kuromitsu (long)", &[(fx::SPEED, 0, 9600)]),
    p("rapidite_forte", "Remède kuromitsu II", &[(fx::SPEED, 1, 1800)]),
    p("lenteur", "Remède de lenteur", &[(fx::SLOWNESS, 0, 1800)]),
    p("lenteur_longue", "Remède de lenteur (long)", &[(fx::SLOWNESS, 0, 4800)]),
    p("lenteur_forte", "Remède de lenteur IV", &[(fx::SLOWNESS, 3, 400)]),
    p("kappa", "Remède du kappa", &[(fx::SLOWNESS, 3, 400), (fx::RESISTANCE, 2, 400)]),
    p("kappa_long", "Remède du kappa (long)", &[(fx::SLOWNESS, 3, 800), (fx::RESISTANCE, 2, 800)]),
    p("kappa_fort", "Remède du kappa II", &[(fx::SLOWNESS, 5, 400), (fx::RESISTANCE, 3, 400)]),
    p("respiration", "Remède du fugu", &[(fx::WATER_BREATHING, 0, 3600)]),
    p("respiration_longue", "Remède du fugu (long)", &[(fx::WATER_BREATHING, 0, 9600)]),
    p("soin", "Remède iyashi", &[(fx::INSTANT_HEALTH, 0, 1)]),
    p("soin_fort", "Remède iyashi II", &[(fx::INSTANT_HEALTH, 1, 1)]),
    p("degats", "Remède tatari", &[(fx::INSTANT_DAMAGE, 0, 1)]),
    p("degats_forts", "Remède tatari II", &[(fx::INSTANT_DAMAGE, 1, 1)]),
    p("poison", "Poison de tsuchigumo", &[(fx::POISON, 0, 900)]),
    p("poison_long", "Poison de tsuchigumo (long)", &[(fx::POISON, 0, 1800)]),
    p("poison_fort", "Poison de tsuchigumo II", &[(fx::POISON, 1, 432)]),
    p("regeneration", "Remède des larmes", &[(fx::REGENERATION, 0, 900)]),
    p("regeneration_longue", "Remède des larmes (long)", &[(fx::REGENERATION, 0, 1800)]),
    p("regeneration_forte", "Remède des larmes II", &[(fx::REGENERATION, 1, 450)]),
    p("force", "Remède oni-chikara", &[(fx::STRENGTH, 0, 3600)]),
    p("force_longue", "Remède oni-chikara (long)", &[(fx::STRENGTH, 0, 9600)]),
    p("force_forte", "Remède oni-chikara II", &[(fx::STRENGTH, 1, 1800)]),
    p("faiblesse", "Remède de faiblesse", &[(fx::WEAKNESS, 0, 1800)]),
    p("faiblesse_longue", "Remède de faiblesse (long)", &[(fx::WEAKNESS, 0, 4800)]),
    p("chance", "Remède maneki", &[(fx::LUCK, 0, 6000)]),
    p("chute_lente", "Remède du voile", &[(fx::SLOW_FALLING, 0, 1800)]),
    p("chute_lente_longue", "Remède du voile (long)", &[(fx::SLOW_FALLING, 0, 4800)]),
    p("charge_de_vent", "Souffle de Fujin", &[(fx::WIND_CHARGED, 0, 3600)]),
    p("tissage", "Fil de jorogumo", &[(fx::WEAVING, 0, 3600)]),
    p("suintement", "Remède nuppeppo", &[(fx::OOZING, 0, 3600)]),
    p("infestation", "Remède mushi-tsuki", &[(fx::INFESTED, 0, 3600)]),
];

/// G28 : les noms de Minecraft des remedes, dans l'ordre des numeros.
pub const MC: [&str; COUNT as usize] = [
    "water", "mundane", "thick", "awkward", "night_vision", "long_night_vision", "invisibility", "long_invisibility",
    "leaping", "long_leaping", "strong_leaping", "fire_resistance", "long_fire_resistance", "swiftness", "long_swiftness",
    "strong_swiftness", "slowness", "long_slowness", "strong_slowness", "turtle_master", "long_turtle_master",
    "strong_turtle_master", "water_breathing", "long_water_breathing", "healing", "strong_healing", "harming",
    "strong_harming", "poison", "long_poison", "strong_poison", "regeneration", "long_regeneration", "strong_regeneration",
    "strength", "long_strength", "strong_strength", "weakness", "long_weakness", "luck", "slow_falling",
    "long_slow_falling", "wind_charged", "weaving", "oozing", "infested",
];

/// Le remede qui porte ce nom, de Minecraft (`minecraft:` ou non) ou d'Epicube.
pub fn by_name(word: &str) -> Option<Potion> {
    let w = word.strip_prefix("minecraft:").unwrap_or(word);
    MC.iter().position(|k| *k == w).or_else(|| DEFS.iter().position(|d| d.key == w)).map(|i| i as Potion)
}

/// Le remede d'une fiole (de son champ d'usure), s'il en est un.
pub fn of(st: &items::Stack) -> Option<Potion> {
    matches!(st.id, items::POTION | items::SPLASH_POTION | items::LINGERING_POTION | items::TIPPED_ARROW).then_some(st.dur).filter(|p| *p < COUNT)
}

/// Une fiole de ce remede.
pub fn stack(item: Id, potion: Potion) -> items::Stack {
    items::Stack { dur: potion, ..items::Stack::new(item, 1) }
}

/// Les effets d'un remede.
pub fn effects(potion: Potion) -> Vec<Effect> {
    DEFS.get(potion as usize).map_or(Vec::new(), |d| d.effects.iter().map(|&(k, a, t)| Effect::new(k, a, t)).collect())
}

/// La couleur d'une fiole, comme PotionContents.getColor : la moyenne des couleurs de ses effets, chacune
/// comptant son niveau + 1 ; sans effet, le bleu de l'eau.
pub fn color(potion: Potion) -> u32 {
    let list = effects(potion);
    if list.is_empty() {
        return 0x385DC6;
    }
    let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
    for e in &list {
        let c = fx::DEFS[e.kind as usize].color;
        let w = e.amp as u32 + 1;
        r += ((c >> 16) & 255) * w;
        g += ((c >> 8) & 255) * w;
        b += (c & 255) * w;
        n += w;
    }
    ((r / n) << 16) | ((g / n) << 8) | (b / n)
}

/// Le nom d'une fiole, selon sa forme : a boire, eclatante, a brume, ou une fleche enduite.
pub fn name(item: Id, potion: Potion) -> String {
    let base = DEFS.get(potion as usize).map_or("Remède", |d| d.name);
    match item {
        items::SPLASH_POTION => format!("Fiole éclatante : {base}"),
        items::LINGERING_POTION => format!("Fiole de brume : {base}"),
        items::TIPPED_ARROW => format!("Ya enduite : {base}"),
        _ => base.to_string(),
    }
}

/// Les ingredients de l'alambic.
pub mod ing {
    use crate::blocks;
    use crate::items::{self, Id};
    /// Le reishi (la verrue du Nether) : la base de presque tout.
    pub const REISHI: Id = blocks::REISHI as Id;
    /// La poudre de reiseki (la redstone) : plus long.
    pub const EXTEND: Id = items::VOLT_DUST;
    /// La mousse lumineuse (la pierre lumineuse) : plus fort.
    pub const AMPLIFY: Id = blocks::GLOW_MOSS as Id;
    /// L'oeil de tsuchigumo fermente : inverse.
    pub const CORRUPT: Id = items::FERMENTED_EYE;
    /// Les spores de lanterne hantee (la poudre a canon) : la fiole eclate.
    pub const SPLASH: Id = items::SPORE;
    /// Le souffle de Ryujin : la fiole laisse une brume.
    pub const LINGER: Id = items::RYUJIN_BREATH;
    /// Le cristal de braise (la poudre de blaze) : la force, et le combustible de l'alambic.
    pub const FUEL: Id = items::EMBER_CRYSTAL;
}

/// Ce que donne `ingredient` verse sur `potion` (PotionBrewing.mix), s'il fait quelque chose.
pub fn mix(ingredient: Id, potion: Potion) -> Option<Potion> {
    use ing::*;
    let i = ingredient;
    let to = match (potion, i) {
        // L'eau : banale, epaisse, l'infusion de reishi, ou la faiblesse.
        (WATER, REISHI) => AWKWARD,
        (WATER, AMPLIFY) => THICK,
        (WATER, CORRUPT) => WEAKNESS,
        (WATER, _) if i == EXTEND || base_ingredient(i).is_some() => MUNDANE,
        (AWKWARD, _) => base_ingredient(i)?,
        // Plus long.
        (NIGHT_VISION, EXTEND) => LONG_NIGHT_VISION,
        (INVISIBILITY, EXTEND) => LONG_INVISIBILITY,
        (LEAPING, EXTEND) => LONG_LEAPING,
        (FIRE_RESISTANCE, EXTEND) => LONG_FIRE_RESISTANCE,
        (SWIFTNESS, EXTEND) => LONG_SWIFTNESS,
        (SLOWNESS, EXTEND) => LONG_SLOWNESS,
        (TURTLE_MASTER, EXTEND) => LONG_TURTLE_MASTER,
        (WATER_BREATHING, EXTEND) => LONG_WATER_BREATHING,
        (POISON, EXTEND) => LONG_POISON,
        (REGENERATION, EXTEND) => LONG_REGENERATION,
        (STRENGTH, EXTEND) => LONG_STRENGTH,
        (WEAKNESS, EXTEND) => LONG_WEAKNESS,
        (SLOW_FALLING, EXTEND) => LONG_SLOW_FALLING,
        // Plus fort.
        (LEAPING, AMPLIFY) => STRONG_LEAPING,
        (SWIFTNESS, AMPLIFY) => STRONG_SWIFTNESS,
        (SLOWNESS, AMPLIFY) => STRONG_SLOWNESS,
        (TURTLE_MASTER, AMPLIFY) => STRONG_TURTLE_MASTER,
        (HEALING, AMPLIFY) => STRONG_HEALING,
        (HARMING, AMPLIFY) => STRONG_HARMING,
        (POISON, AMPLIFY) => STRONG_POISON,
        (REGENERATION, AMPLIFY) => STRONG_REGENERATION,
        (STRENGTH, AMPLIFY) => STRONG_STRENGTH,
        // Inverse.
        (NIGHT_VISION, CORRUPT) => INVISIBILITY,
        (LONG_NIGHT_VISION, CORRUPT) => LONG_INVISIBILITY,
        (LEAPING | SWIFTNESS, CORRUPT) => SLOWNESS,
        (LONG_LEAPING | LONG_SWIFTNESS, CORRUPT) => LONG_SLOWNESS,
        (HEALING | POISON | LONG_POISON, CORRUPT) => HARMING,
        (STRONG_HEALING | STRONG_POISON, CORRUPT) => STRONG_HARMING,
        _ => return None,
    };
    Some(to)
}

/// Ce qu'un ingredient tire de l'infusion de reishi.
fn base_ingredient(i: Id) -> Option<Potion> {
    Some(match i {
        items::GOLDEN_DAIKON => NIGHT_VISION,
        items::EMBER_CREAM => FIRE_RESISTANCE,
        items::USAGI_FOOT => LEAPING,
        items::KAPPA_SHELL => TURTLE_MASTER,
        items::KUROMITSU => SWIFTNESS,
        items::FUGU => WATER_BREATHING,
        items::GOLDEN_KABOCHA => HEALING,
        items::SPIDER_EYE => POISON,
        items::YUREI_TEAR => REGENERATION,
        items::EMBER_CRYSTAL => STRENGTH,
        items::YUREI_VEIL => SLOW_FALLING,
        items::KAMA_E => WIND_CHARGED,
        x if x == crate::blocks::COBWEB as Id => WEAVING,
        x if x == crate::blocks::MOCHI_BLOCK as Id => OOZING,
        x if x == crate::blocks::STONE as Id => INFESTED,
        _ => return None,
    })
}

/// Ce que donne `ingredient` sur une fiole entiere (`item`) : le meme remede dans une autre fiole
/// (eclatante, a brume), ou un autre remede dans la meme.
pub fn brew(ingredient: Id, item: Id, potion: Potion) -> Option<(Id, Potion)> {
    match (item, ingredient) {
        (items::POTION, ing::SPLASH) => Some((items::SPLASH_POTION, potion)),
        (items::SPLASH_POTION, ing::LINGER) => Some((items::LINGERING_POTION, potion)),
        _ => mix(ingredient, potion).map(|p| (item, p)),
    }
}

/// Un ingredient que l'alambic accepte.
pub fn is_ingredient(id: Id) -> bool {
    id == ing::SPLASH || id == ing::LINGER || (0..COUNT).any(|p| mix(id, p).is_some())
}

/// Une fiole que l'alambic accepte.
pub fn is_bottle(id: Id) -> bool {
    matches!(id, items::POTION | items::SPLASH_POTION | items::LINGERING_POTION | items::TOKKURI)
}

/// Les effets d'une fiole eclatante a `intensity` (1 au centre, 0 a 4 blocs), comme ThrownPotion : un
/// effet instantane agit a proportion, un autre dure d'autant (rien en dessous d'une seconde).
pub fn splashed(potion: Potion, intensity: f64) -> Vec<(Effect, f64)> {
    effects(potion)
        .into_iter()
        .filter_map(|e| {
            if fx::DEFS[e.kind as usize].instant {
                Some((e, intensity))
            } else {
                let t = (intensity * e.ticks as f64 + 0.5) as i32;
                (t > 20).then_some((Effect { ticks: t, ..e }, 1.0))
            }
        })
        .collect()
}

/// Les effets d'une brume ou d'une fleche enduite : la duree divisee par `div` (4 ou 8).
pub fn divided(potion: Potion, div: i32) -> Vec<Effect> {
    effects(potion).into_iter().map(|e| if fx::DEFS[e.kind as usize].instant { e } else { Effect { ticks: (e.ticks / div).max(1), ..e } }).collect()
}

/// Un alambic : 20 secondes par infusion, un cristal de braise pour 20 infusions.
pub const BREW_TICKS: u32 = 400;
pub const FUEL_USES: u8 = 20;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brewing_follows_minecraft() {
        assert_eq!(mix(ing::REISHI, WATER), Some(AWKWARD));
        assert_eq!(mix(items::KUROMITSU, AWKWARD), Some(SWIFTNESS));
        assert_eq!(mix(ing::EXTEND, SWIFTNESS), Some(LONG_SWIFTNESS));
        assert_eq!(mix(ing::AMPLIFY, SWIFTNESS), Some(STRONG_SWIFTNESS));
        assert_eq!(mix(ing::CORRUPT, LONG_SWIFTNESS), Some(LONG_SLOWNESS));
        assert_eq!(mix(ing::CORRUPT, STRONG_POISON), Some(STRONG_HARMING));
        assert_eq!(mix(ing::CORRUPT, WATER), Some(WEAKNESS));
        assert_eq!(mix(items::KUROMITSU, WATER), Some(MUNDANE));
        assert_eq!(mix(items::KUROMITSU, MUNDANE), None, "une impasse");
        assert_eq!(brew(ing::SPLASH, items::POTION, HEALING), Some((items::SPLASH_POTION, HEALING)));
        assert_eq!(brew(ing::LINGER, items::SPLASH_POTION, HEALING), Some((items::LINGERING_POTION, HEALING)));
        assert_eq!(brew(ing::LINGER, items::POTION, HEALING), None);
        assert!(is_ingredient(items::FUGU) && is_ingredient(ing::SPLASH) && !is_ingredient(items::COAL));
        // Vingt familles d'effets, toutes atteignables a partir de l'eau.
        let mut seen = std::collections::HashSet::new();
        let mut todo = vec![WATER];
        let all: Vec<Id> = (1..1100).collect();
        while let Some(p) = todo.pop() {
            if seen.insert(p) {
                todo.extend(all.iter().filter_map(|i| mix(*i, p)));
            }
        }
        assert_eq!(seen.len(), COUNT as usize - 1, "toutes sauf la chance (creatif)");
    }

    #[test]
    fn durations_colors_and_splashes() {
        assert_eq!(effects(LONG_SWIFTNESS)[0].ticks, 9600);
        assert_eq!(effects(STRONG_TURTLE_MASTER).len(), 2);
        assert_eq!(color(WATER), 0x385DC6);
        assert_ne!(color(POISON), color(HEALING));
        // Eclatee a mi-distance : la moitie de la duree ; trop loin pour durer une seconde, rien.
        assert_eq!(splashed(SWIFTNESS, 0.5)[0].0.ticks, 1800);
        assert!(splashed(SWIFTNESS, 0.004).is_empty());
        assert_eq!(splashed(HEALING, 0.5)[0].1, 0.5);
        assert_eq!(divided(SWIFTNESS, 8)[0].ticks, 450);
        assert_eq!(name(items::TIPPED_ARROW, POISON), "Ya enduite : Poison de tsuchigumo");
    }
}
