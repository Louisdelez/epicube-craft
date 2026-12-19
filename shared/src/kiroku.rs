//! Le kiroku, le carnet du pelerin (les statistiques de Minecraft 26.3, en nos propres mots) : ce que chaque joueur
//! a fait dans ce monde, garde a part de sa sauvegarde (`kiroku/<compte>.json`, comme `stats/<uuid>.json`) :
//! - les compteurs generaux (`custom`) : temps de jeu, distances par facon d'avancer (en centimetres), sauts, morts,
//!   coups donnes et recus (en dixiemes de point), coffres ouverts, ateliers servis, echanges, nuits...
//! - par bloc et par objet : mines, fabriques, utilises, uses jusqu'a casser, ramasses, jetes ;
//! - par creature : tuees, et qui nous a tues.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Comment se lit un compteur : un nombre, un temps (en ticks), une distance (en cm), des points (en dixiemes).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unit {
    Count,
    Time,
    Distance,
    Damage,
}

macro_rules! customs {
    ($($id:ident = $n:expr, $key:expr, $label:expr, $unit:ident;)*) => {
        $(pub const $id: u16 = $n;)*
        /// Les compteurs generaux : numero, cle (celle de Minecraft), libelle, unite ; dans l'ordre de l'ecran.
        pub const CUSTOM: &[(u16, &str, &str, Unit)] = &[$(($n, $key, $label, Unit::$unit)),*];
    };
}

customs! {
    PLAY_TIME = 0, "play_time", "Temps de jeu", Time;
    TOTAL_WORLD_TIME = 1, "total_world_time", "Temps passé dans le monde", Time;
    TIME_SINCE_DEATH = 2, "time_since_death", "Depuis la dernière mort", Time;
    TIME_SINCE_REST = 3, "time_since_rest", "Depuis le dernier repos", Time;
    SNEAK_TIME = 4, "sneak_time", "Temps accroupi", Time;
    WALK = 5, "walk_one_cm", "Distance à pied", Distance;
    SPRINT = 6, "sprint_one_cm", "Distance en courant", Distance;
    CROUCH = 7, "crouch_one_cm", "Distance accroupi", Distance;
    SWIM = 8, "swim_one_cm", "Distance à la nage", Distance;
    WALK_ON_WATER = 9, "walk_on_water_one_cm", "Distance dans l'eau", Distance;
    WALK_UNDER_WATER = 10, "walk_under_water_one_cm", "Distance sous l'eau", Distance;
    FALL = 11, "fall_one_cm", "Distance de chute", Distance;
    CLIMB = 12, "climb_one_cm", "Distance escaladée", Distance;
    FLY = 13, "fly_one_cm", "Distance en vol", Distance;
    AVIATE = 14, "aviate_one_cm", "Distance en hagoromo", Distance;
    BOAT = 15, "boat_one_cm", "Distance en barque", Distance;
    MINECART = 16, "minecart_one_cm", "Distance en wagonnet", Distance;
    HORSE = 17, "horse_one_cm", "Distance à cheval", Distance;
    PIG = 18, "pig_one_cm", "Distance à dos de sanglier", Distance;
    RIDE = 19, "strider_one_cm", "Distance sur d'autres montures", Distance;
    JUMP = 20, "jump", "Sauts", Count;
    DAMAGE_DEALT = 21, "damage_dealt", "Dégâts infligés", Damage;
    DAMAGE_TAKEN = 22, "damage_taken", "Dégâts subis", Damage;
    DAMAGE_BLOCKED = 23, "damage_blocked_by_shield", "Dégâts parés au bouclier", Damage;
    DEATHS = 24, "deaths", "Morts", Count;
    MOB_KILLS = 25, "mob_kills", "Créatures tuées", Count;
    PLAYER_KILLS = 26, "player_kills", "Joueurs tués", Count;
    DROP = 27, "drop", "Objets jetés", Count;
    LEAVE_GAME = 28, "leave_game", "Parties quittées", Count;
    OPEN_CHEST = 29, "open_chest", "Coffres ouverts", Count;
    OPEN_ENDERCHEST = 30, "open_enderchest", "Shinbitsu ouverts", Count;
    CRAFTING_TABLE = 31, "interact_with_crafting_table", "Établis utilisés", Count;
    FURNACE = 32, "interact_with_furnace", "Fours utilisés", Count;
    ANVIL = 33, "interact_with_anvil", "Enclumes utilisées", Count;
    BREWING = 34, "interact_with_brewingstand", "Alambics utilisés", Count;
    GRINDSTONE = 35, "interact_with_grindstone", "Meules utilisées", Count;
    LOOM = 36, "interact_with_loom", "Métiers utilisés", Count;
    STONECUTTER = 37, "interact_with_stonecutter", "Ishikiri-dai utilisés", Count;
    SMITHING = 38, "interact_with_smithing_table", "Kajiba utilisées", Count;
    BEACON = 39, "interact_with_beacon", "Tōrō utilisés", Count;
    CARTOGRAPHY = 40, "interact_with_cartography_table", "Ezudai utilisés", Count;
    ENCHANT_ITEM = 41, "enchant_item", "Objets enchantés", Count;
    TRADED = 42, "traded_with_villager", "Échanges avec les villageois", Count;
    TALKED = 43, "talked_to_villager", "Conversations avec les villageois", Count;
    SLEEP = 44, "sleep_in_bed", "Nuits dans un futon", Count;
    FISH_CAUGHT = 45, "fish_caught", "Poissons pêchés", Count;
    ANIMALS_BRED = 46, "animals_bred", "Animaux élevés", Count;
    PLAY_NOTEBLOCK = 47, "play_noteblock", "Taiko frappés", Count;
    PLAY_RECORD = 48, "play_record", "Rekōdo jouées", Count;
    BELL_RING = 49, "bell_ring", "Bonshō sonnés", Count;
}

/// Les six colonnes des objets : mines, fabriques, utilises, uses jusqu'a casser, ramasses, jetes.
pub const MINED: usize = 0;
pub const CRAFTED: usize = 1;
pub const USED: usize = 2;
pub const BROKEN: usize = 3;
pub const PICKED_UP: usize = 4;
pub const DROPPED: usize = 5;
pub const ITEM_COLUMNS: [&str; 6] = ["Minés", "Fabriqués", "Utilisés", "Usés", "Ramassés", "Jetés"];

/// Le carnet d'un joueur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub custom: BTreeMap<u16, u64>,
    /// Par objet (ou par bloc pour la colonne des mines, a son numero d'objet quand il en a un) : les six colonnes.
    #[serde(default)]
    pub items: BTreeMap<crate::items::Id, [u32; 6]>,
    /// Par creature : tuees, et combien de fois elle nous a tues.
    #[serde(default)]
    pub mobs: BTreeMap<crate::mobs::Espece, [u32; 2]>,
}

impl Stats {
    pub fn add(&mut self, k: u16, n: u64) {
        if n > 0 {
            *self.custom.entry(k).or_default() += n;
        }
    }

    pub fn set(&mut self, k: u16, n: u64) {
        self.custom.insert(k, n);
    }

    pub fn get(&self, k: u16) -> u64 {
        self.custom.get(&k).copied().unwrap_or(0)
    }

    pub fn item(&mut self, id: crate::items::Id, col: usize, n: u32) {
        if n > 0 && col < 6 {
            let e = self.items.entry(id).or_default();
            e[col] = e[col].saturating_add(n);
        }
    }

    pub fn mob(&mut self, kind: crate::mobs::Espece, killed_by: bool) {
        let e = self.mobs.entry(kind).or_default();
        e[killed_by as usize] += 1;
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Stats {
        serde_json::from_str(s).unwrap_or_default()
    }
}

/// Un compteur pret a lire : « 3 h 12 min », « 1,24 km », « 12,5 ♥ ».
pub fn format(unit: Unit, v: u64) -> String {
    match unit {
        Unit::Count => v.to_string(),
        Unit::Time => {
            let s = v / 20;
            let (d, h, m) = (s / 86_400, (s / 3600) % 24, (s / 60) % 60);
            if d > 0 {
                format!("{d} j {h} h")
            } else if h > 0 {
                format!("{h} h {m} min")
            } else if m > 0 {
                format!("{m} min {} s", s % 60)
            } else {
                format!("{s} s")
            }
        }
        Unit::Distance => {
            let m = v as f64 / 100.0;
            if m >= 1000.0 {
                format!("{:.2} km", m / 1000.0).replace('.', ",")
            } else {
                format!("{m:.1} m").replace('.', ",")
            }
        }
        Unit::Damage => format!("{:.1} ♥", v as f64 / 20.0).replace('.', ","),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F5 : le carnet compte, se garde et se lit.
    #[test]
    fn the_pilgrim_notebook() {
        let mut s = Stats::default();
        s.add(JUMP, 3);
        s.add(WALK, 125_000);
        s.item(12, MINED, 5);
        s.item(12, PICKED_UP, 5);
        s.mob(4, false);
        s.mob(4, true);
        let back = Stats::from_json(&s.to_json());
        assert_eq!(back, s);
        assert_eq!((back.get(JUMP), back.items[&12], back.mobs[&4]), (3, [5, 0, 0, 0, 5, 0], [1, 1]));
        assert_eq!(format(Unit::Distance, 125_000), "1,25 km");
        assert_eq!(format(Unit::Time, 20 * 3725), "1 h 2 min");
        assert_eq!(format(Unit::Damage, 46), "2,3 ♥");
        let mut keys: Vec<u16> = CUSTOM.iter().map(|c| c.0).collect();
        keys.dedup();
        assert_eq!(keys.len(), CUSTOM.len());
        assert!(CUSTOM.iter().enumerate().all(|(i, c)| c.0 as usize == i));
    }
}
