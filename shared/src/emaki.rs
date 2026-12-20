//! L'emaki des exploits : les progres de Minecraft 26.3 (`data/minecraft/advancement/`), en nos propres mots et a nos
//! couleurs. Cinq rouleaux (histoire, aventure, Yomi, Zenith, elevage), chacun un arbre dont chaque exploit attend
//! son parent pour se montrer ; trois sortes : l'ouvrage (tache), le but (objectif), l'epreuve (defi, qui paie en
//! experience). Un exploit tombe d'un coup (un critere) ou se remplit (tous les criteres d'une liste : manger de
//! tout, visiter chaque contree...).
//!
//! Le serveur tient le rouleau de chaque joueur (`emaki/<compte>.json`, comme `advancements/<uuid>.json`), le lui
//! envoie, annonce dans le chat ce qui tombe (regle `messages_de_progres`) et en donne la recompense.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// La forme du cadre : carre (ouvrage), arrondi (but), a pointes (epreuve).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Frame {
    Task,
    Goal,
    Challenge,
}

/// Ce qu'attend un exploit. Les listes « une de » tombent au premier ; les listes « toutes » se cochent une a une.
#[derive(Clone, Copy, Debug)]
pub enum Crit {
    /// Avoir en main ou dans le sac un de ces objets (`inventory_changed`).
    Have(&'static [crate::items::Id]),
    /// Avoir eu chacun de ces objets.
    HaveAll(&'static [crate::items::Id]),
    /// Entrer dans cette dimension (`changed_dimension`).
    Enter(crate::terre::Terre),
    /// Tuer une de ces creatures ; vide : n'importe laquelle (`player_killed_entity`).
    Kill(&'static [crate::mobs::Espece]),
    /// Tuer chacune de ces creatures.
    KillAll(&'static [crate::mobs::Espece]),
    /// Manger ou boire un de ces objets ; vide : n'importe lequel (`consume_item`).
    Eat(&'static [crate::items::Id]),
    /// Manger chacun de ces objets.
    EatAll(&'static [crate::items::Id]),
    /// Faire naitre un petit de ces creatures ; vide : n'importe lesquelles (`bred_animals`).
    Breed(&'static [crate::mobs::Espece]),
    /// Faire naitre un petit de chacune.
    BreedAll(&'static [crate::mobs::Espece]),
    /// Apprivoiser une de ces creatures ; vide : n'importe laquelle (`tame_animal`).
    Tame(&'static [crate::mobs::Espece]),
    /// Porter tous ces effets a la fois (`effects_changed`).
    Effects(&'static [u8]),
    /// Porter un de ces effets.
    Effect(&'static [u8]),
    /// Passer par chacune des contrees : 0, celles de la surface et des grottes (`SURFACE_REGIONS`) ; 1, les cinq
    /// de Yomi (`location`).
    Biomes(u8),
    /// Chaque element d'un ensemble (voir `set`) : les maki-e rares, les robes des neko, des gama, des okami.
    Set(u8),
    /// Manger chaque nourriture (`foods`).
    Diet,
    /// Un evenement que le serveur signale (voir `ev`).
    Event(u16),
    /// Poser un de ces blocs (`placed_block`).
    Place(&'static [crate::items::Id]),
}

/// Les evenements que le serveur signale a l'emaki (`Server::emaki_event`).
pub mod ev {
    pub const SLEEP: u16 = 0;
    pub const TRADE: u16 = 1;
    pub const ENCHANT: u16 = 2;
    pub const BREW: u16 = 3;
    pub const SHOOT_ARROW: u16 = 4;
    pub const DEFLECT_ARROW: u16 = 5;
    pub const CURE_ZOMBIE: u16 = 6;
    pub const THROW_EYE: u16 = 7;
    pub const SUMMON_GOLEM: u16 = 8;
    pub const TOTEM: u16 = 9;
    pub const HERO: u16 = 10;
    pub const THROW_TRIDENT: u16 = 11;
    pub const BEACON: u16 = 12;
    pub const FULL_BEACON: u16 = 13;
    pub const KILL_DRAGON: u16 = 14;
    pub const GATEWAY: u16 = 15;
    pub const RESPAWN_DRAGON: u16 = 16;
    pub const FIND_FORTRESS: u16 = 17;
    pub const FIND_BASTION: u16 = 18;
    pub const FIND_END_CITY: u16 = 19;
    pub const FAST_TRAVEL: u16 = 20;
    pub const FALL_FROM_HEIGHT: u16 = 21;
    pub const SUMMON_WITHER: u16 = 22;
    pub const CHARGE_ANCHOR: u16 = 23;
    pub const RIDE_STRIDER: u16 = 24;
    pub const LODESTONE: u16 = 25;
    pub const VOLUNTARY_EXILE: u16 = 26;
    pub const FISH: u16 = 27;
    pub const PLANT_SEED: u16 = 28;
    pub const WAX_ON: u16 = 29;
    pub const WAX_OFF: u16 = 30;
    pub const HONEY: u16 = 31;
    pub const SILK_NEST: u16 = 32;
    pub const GLOW_SIGN: u16 = 33;
    pub const BUCKET_FISH: u16 = 34;
    pub const BUCKET_AXOLOTL: u16 = 35;
    pub const RETURN_TO_SENDER: u16 = 36;
    pub const SNIPER_DUEL: u16 = 37;
    pub const KILL_ANY: u16 = 38;
    pub const KILLED_BY: u16 = 39;
    pub const EAT_ANY: u16 = 40;
    pub const DRAGON_BREATH: u16 = 41;
    pub const PLAY_RECORD_MEADOW: u16 = 42;
    pub const TWO_BIRDS: u16 = 43;
    pub const ARBALISTIC: u16 = 44;
    pub const LIGHTNING_ROD: u16 = 45;
    pub const VERY_FRIGHTENING: u16 = 46;
    pub const BULLSEYE: u16 = 47;
    pub const SPYGLASS_PARROT: u16 = 48;
    pub const SPYGLASS_GHAST: u16 = 49;
    pub const SPYGLASS_DRAGON: u16 = 50;
    /// En Amerique (lot V17) : le Bigfoot dans la longue-vue.
    pub const LONGUE_VUE_BIGFOOT: u16 = 900;
    pub const FORM_OBSIDIAN: u16 = 51;
    pub const DISTRACT_PIGLIN: u16 = 52;
    pub const LOOT_BASTION: u16 = 53;
    pub const STRIDER_OVERWORLD: u16 = 54;
    pub const BOAT_GOAT: u16 = 55;
    pub const SALVAGE_SHERD: u16 = 56;
    pub const ARMOR_TRIM: u16 = 57;
    pub const AVOID_VIBRATION: u16 = 58;
    pub const KILL_NEAR_CATALYST: u16 = 59;
    pub const HONEY_SLIDE: u16 = 60;
    pub const POWDER_SNOW_BOOTS: u16 = 61;
    pub const TRADE_AT_HEIGHT: u16 = 62;
    pub const ALLAY_DELIVER: u16 = 63;
    pub const ALLAY_CAKE: u16 = 64;
    pub const TADPOLE_BUCKET: u16 = 65;
    pub const FEED_SNIFFLET: u16 = 66;
    pub const PLANT_SNIFFER_SEED: u16 = 67;
    pub const UNDER_LOCK: u16 = 68;
    pub const REVAULTING: u16 = 69;
    pub const BLOWBACK: u16 = 70;
    pub const WHO_NEEDS_ROCKETS: u16 = 71;
    pub const OVEROVERKILL: u16 = 72;
    pub const CRAFTER_CRAFTER: u16 = 73;
    pub const LIGHTEN_UP: u16 = 74;
    pub const BRUSH_ARMADILLO: u16 = 75;
    pub const REPAIR_WOLF_ARMOR: u16 = 76;
    pub const REMOVE_WOLF_ARMOR: u16 = 77;
    pub const KILL_AXOLOTL_TARGET: u16 = 78;
    pub const SHINY_GEAR: u16 = 79;
    pub const DRIED_GHAST: u16 = 80;
    pub const CHISELED_BOOKSHELF: u16 = 81;
    pub const DECORATED_POT_SHERDS: u16 = 82;
    pub const HEART_TRANSPLANT: u16 = 83;
    pub const OL_BETSY: u16 = 84;
    pub const WHO_PILLAGER: u16 = 85;
    pub const TRIALS: u16 = 86;
    pub const FOLLOW_EYE: u16 = 87;
    pub const UNEASY_ALLIANCE: u16 = 88;
    /// Un animal apprivoise, quand on ne sait plus lequel (une monture qui accepte son cavalier).
    pub const TAMED: u16 = 89;
    /// G10 : un hoshi-momen pose dans l'eau (place_dried_ghast_in_water).
    pub const DRIED_GHAST_WET: u16 = 90;
}

/// Les ensembles de `Crit::Set` : leur numero, et combien d'elements.
pub mod set {
    pub const TRIMS: u8 = 0;
    pub const NEKO: u8 = 1;
    pub const GAMA: u8 = 2;
    pub const OKAMI: u8 = 3;
    pub const SIZES: [usize; 4] = [8, crate::mobs::NEKO_VARIANTS as usize, 3, crate::mobs::OKAMI_VARIANTS as usize];
    /// Les huit maki-e rares (`trim_with_all_exclusive_armor_patterns`).
    pub const RARE_TRIMS: [usize; 8] = [crate::makie::SPIRE, crate::makie::SNOUT, crate::makie::RIB, crate::makie::WARD, crate::makie::SILENCE, crate::makie::VEX, crate::makie::TIDE, crate::makie::WAYFINDER];
}

/// Les contrees de la surface a visiter : tous les pays (sauf les terres volcaniques, a nous, et le vide celeste)
/// puis trois grottes.
pub fn surface_regions() -> usize {
    crate::pays::ALL.iter().filter(|p| !matches!(p, crate::pays::Pays::Volcano | crate::pays::Pays::Void)).count() + 3
}

/// Le rang d'une contree de la surface dans `Crit::Biomes(0)`.
pub fn surface_bit(p: crate::pays::Pays) -> Option<usize> {
    crate::pays::ALL.iter().filter(|p| !matches!(p, crate::pays::Pays::Volcano | crate::pays::Pays::Void)).position(|q| *q == p)
}

/// Le rang d'une grotte dans `Crit::Biomes(0)` (moussue, a concretions, Kurayami).
pub fn cavern_bit(c: crate::gen::Cavern) -> Option<usize> {
    use crate::gen::Cavern::*;
    let base = surface_regions() - 3;
    match c {
        Mossy => Some(base),
        Dripstone => Some(base + 1),
        Kurayami => Some(base + 2),
        _ => None,
    }
}

/// Le rang d'une contree de Yomi dans `Crit::Biomes(1)`.
pub fn yomi_bit(y: crate::gen::Yomi) -> usize {
    use crate::gen::Yomi::*;
    match y {
        Wastes => 0,
        Crimson => 1,
        Souls => 2,
        Basalt => 3,
        _ => 4,
    }
}

/// Toutes les nourritures (ce qui nourrit, `items::meal`), pour `balanced_diet`.
pub fn foods() -> &'static [crate::items::Id] {
    static F: std::sync::OnceLock<Vec<crate::items::Id>> = std::sync::OnceLock::new();
    F.get_or_init(|| (0..crate::mods::FIRST_ITEM).filter(|i| crate::items::meal(*i).is_some_and(|m| m.0 > 0.0)).collect())
}

/// Un exploit.
#[derive(Clone, Copy, Debug)]
pub struct Exploit {
    /// La cle (celle de Minecraft, sans le dossier) : `mine_stone`, `kill_dragon`...
    pub key: &'static str,
    /// Le rouleau : 0 histoire, 1 aventure, 2 Yomi, 3 Zenith, 4 elevage.
    pub tab: u8,
    /// L'exploit dont il descend (rien : la racine du rouleau).
    pub parent: Option<&'static str>,
    /// L'objet dessine dans le cadre.
    pub icon: crate::items::Id,
    pub title: &'static str,
    pub desc: &'static str,
    pub frame: Frame,
    /// L'experience donnee quand il tombe.
    pub xp: u32,
    /// Cache tant qu'il n'est pas obtenu (les epreuves secretes de Minecraft).
    pub hidden: bool,
    pub crit: Crit,
}

/// Les cinq rouleaux, dans l'ordre des onglets.
pub const TABS: [&str; 5] = ["Histoire", "Aventure", "Yomi", "Takamagahara", "Élevage"];

/// Le rouleau d'un joueur : pour chaque exploit commence, les criteres coches (un bit par entree de sa liste) et
/// s'il est tombe.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub done: BTreeMap<String, bool>,
    #[serde(default)]
    pub bits: BTreeMap<String, u64>,
}

impl Progress {
    pub fn has(&self, key: &str) -> bool {
        self.done.get(key).copied().unwrap_or(false)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Progress {
        serde_json::from_str(s).unwrap_or_default()
    }
}

/// Le nombre de criteres d'un exploit (1 pour ceux qui tombent d'un coup).
pub fn needed(c: &Crit) -> usize {
    match c {
        Crit::HaveAll(l) | Crit::EatAll(l) => l.len(),
        Crit::KillAll(l) | Crit::BreedAll(l) => l.len(),
        Crit::Effects(l) => l.len(),
        Crit::Biomes(0) => surface_regions(),
        Crit::Biomes(_) => 5,
        Crit::Set(k) => set::SIZES.get(*k as usize).copied().unwrap_or(1),
        Crit::Diet => foods().len(),
        _ => 1,
    }
}

/// Un exploit par sa cle.
pub fn find(key: &str) -> Option<&'static Exploit> {
    ALL.iter().find(|e| e.key == key)
}

pub use list::ALL;
pub mod list;

#[cfg(test)]
mod tests {
    use super::*;

    /// F5b : la liste tient debout — cles uniques, chaque parent existe dans le meme rouleau, une racine par rouleau,
    /// des listes de moins de 64 criteres, et le rouleau se garde.
    #[test]
    fn the_scroll_is_sound() {
        let mut keys: Vec<&str> = ALL.iter().map(|e| e.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), ALL.len(), "cles en double");
        assert!(ALL.len() >= 115, "{} exploits", ALL.len());
        for e in ALL {
            if let Some(p) = e.parent {
                let parent = find(p).unwrap_or_else(|| panic!("parent inconnu de {}", e.key));
                assert_eq!(parent.tab, e.tab, "{} change de rouleau", e.key);
            }
            let n = needed(&e.crit);
            assert!((1..=64).contains(&n), "{} attend {n} criteres", e.key);
        }
        for t in 0..5u8 {
            assert_eq!(ALL.iter().filter(|e| e.tab == t && e.parent.is_none()).count(), 1, "rouleau {t}");
        }
        assert!(foods().len() >= 30, "{} nourritures", foods().len());
        let mut p = Progress::default();
        p.done.insert("story/root".into(), true);
        p.bits.insert("husbandry/balanced_diet".into(), 0b101);
        assert_eq!(Progress::from_json(&p.to_json()), p);
    }
}
