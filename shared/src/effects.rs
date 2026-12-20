//! Effets de statut, comme ceux de Minecraft 26.3 (MobEffects, MobEffectInstance) : quarante effets, chacun
//! avec un niveau (0 = I) et une duree en ticks (-1 : sans fin). Un effet plus fort remplace le plus faible,
//! qui attend dessous s'il dure plus longtemps et reprend quand le fort s'arrete.
use serde::{Deserialize, Serialize};

pub type Kind = u8;

pub const SPEED: Kind = 0;
pub const SLOWNESS: Kind = 1;
pub const HASTE: Kind = 2;
pub const MINING_FATIGUE: Kind = 3;
pub const STRENGTH: Kind = 4;
pub const INSTANT_HEALTH: Kind = 5;
pub const INSTANT_DAMAGE: Kind = 6;
pub const JUMP_BOOST: Kind = 7;
pub const NAUSEA: Kind = 8;
pub const REGENERATION: Kind = 9;
pub const RESISTANCE: Kind = 10;
pub const FIRE_RESISTANCE: Kind = 11;
pub const WATER_BREATHING: Kind = 12;
pub const INVISIBILITY: Kind = 13;
pub const BLINDNESS: Kind = 14;
pub const NIGHT_VISION: Kind = 15;
pub const HUNGER: Kind = 16;
pub const WEAKNESS: Kind = 17;
pub const POISON: Kind = 18;
pub const WITHER: Kind = 19;
pub const HEALTH_BOOST: Kind = 20;
pub const ABSORPTION: Kind = 21;
pub const SATURATION: Kind = 22;
pub const GLOWING: Kind = 23;
pub const LEVITATION: Kind = 24;
pub const LUCK: Kind = 25;
pub const UNLUCK: Kind = 26;
pub const SLOW_FALLING: Kind = 27;
pub const CONDUIT_POWER: Kind = 28;
pub const DOLPHINS_GRACE: Kind = 29;
pub const BAD_OMEN: Kind = 30;
pub const HERO_OF_THE_VILLAGE: Kind = 31;
pub const DARKNESS: Kind = 32;
pub const TRIAL_OMEN: Kind = 33;
pub const RAID_OMEN: Kind = 34;
pub const WIND_CHARGED: Kind = 35;
pub const WEAVING: Kind = 36;
pub const OOZING: Kind = 37;
pub const INFESTED: Kind = 38;
pub const BREATH: Kind = 39;
pub const COUNT: Kind = 40;

/// Bienfaisant, nefaste ou ni l'un ni l'autre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Good,
    Bad,
    Neutral,
}

pub struct Def {
    /// Nom stable, pour les commandes et les scripts.
    pub key: &'static str,
    /// Nom affiche.
    pub name: &'static str,
    pub category: Category,
    /// Couleur de l'effet (icone, particules), en 0xRRGGBB : celle de Minecraft.
    pub color: u32,
    /// Effet instantane (soin, degats) : il agit une fois et s'arrete.
    pub instant: bool,
}

const fn def(key: &'static str, name: &'static str, category: Category, color: u32) -> Def {
    Def { key, name, category, color, instant: false }
}

use Category::{Bad, Good, Neutral};

/// Les quarante effets, dans l'ordre de leurs numeros.
pub const DEFS: [Def; COUNT as usize] = [
    def("vitesse", "Vitesse du vent", Good, 0x33EBFF),
    def("lenteur", "Lenteur", Bad, 0x8BAFE0),
    def("hate", "Hate", Good, 0xD9C043),
    def("fatigue", "Fatigue de mineur", Bad, 0x4A4217),
    def("force", "Force d'oni", Good, 0xFFC700),
    Def { key: "soin", name: "Soin", category: Good, color: 0xF82423, instant: true },
    Def { key: "degats", name: "Degats", category: Bad, color: 0xA9656A, instant: true },
    def("saut", "Saut du lievre", Good, 0xFDFF84),
    def("nausee", "Nausee", Bad, 0x551D4A),
    def("regeneration", "Regeneration", Good, 0xCD5CAB),
    def("resistance", "Resistance", Good, 0x9146F0),
    def("resistance_feu", "Resistance au feu", Good, 0xFF9900),
    def("respiration", "Souffle de kappa", Good, 0x98DAC0),
    def("invisibilite", "Invisibilite", Good, 0xF6F6F6),
    def("cecite", "Cecite", Bad, 0x1F1F23),
    def("vision_nocturne", "Vision nocturne", Good, 0xC2FF66),
    def("faim", "Faim", Bad, 0x587653),
    def("faiblesse", "Faiblesse", Bad, 0x484D48),
    def("poison", "Poison", Bad, 0x87A363),
    def("fletrissure", "Malediction tatari", Bad, 0x736156),
    def("vie_renforcee", "Vie renforcee", Good, 0xF87D23),
    def("absorption", "Absorption", Good, 0x2552A5),
    def("satiete", "Satiete", Good, 0xF82423),
    def("lueur", "Lueur", Neutral, 0x94A061),
    def("levitation", "Levitation", Bad, 0xCEFFFF),
    def("chance", "Chance", Good, 0x59C106),
    def("malchance", "Malchance", Bad, 0xC0A44D),
    def("chute_lente", "Chute de plume", Good, 0xF3CFB9),
    def("force_ryujin", "Force de Ryujin", Good, 0x1DC2D1),
    def("grace_iruka", "Grace de l'iruka", Good, 0x88A3BE),
    def("mauvais_presage", "Mauvais presage", Neutral, 0x0B6138),
    def("heros_village", "Heros du village", Good, 0x44FF44),
    def("tenebres", "Tenebres", Bad, 0x292721),
    def("presage_epreuve", "Presage d'epreuve", Neutral, 0x16A6A6),
    def("presage_raid", "Presage de raid", Neutral, 0xDE4058),
    def("charge_vent", "Charge de vent", Bad, 0xBDC9FF),
    def("tissage", "Tissage", Bad, 0x78695A),
    def("suintement", "Suintement", Bad, 0x99FFA3),
    def("infeste", "Infeste", Bad, 0x8C9B8C),
    def("souffle_nautile", "Souffle de l'ōmugai", Good, 0x00FFEE),
];

pub fn def_of(kind: Kind) -> Option<&'static Def> {
    DEFS.get(kind as usize)
}

/// Un effet qui fait du mal.
pub fn harmful(kind: Kind) -> bool {
    def_of(kind).is_some_and(|d| d.category == Category::Bad)
}

/// L'effet qui porte ce nom stable.
pub fn by_key(key: &str) -> Option<Kind> {
    let mc = key.strip_prefix("minecraft:").unwrap_or(key);
    DEFS.iter().position(|d| d.key == key).or_else(|| MC.iter().position(|k| *k == mc)).map(|i| i as Kind)
}

/// G28 : les noms de Minecraft des effets, dans l'ordre des numeros (ils se disent aussi a /effet).
pub const MC: [&str; COUNT as usize] = [
    "speed", "slowness", "haste", "mining_fatigue", "strength", "instant_health", "instant_damage", "jump_boost", "nausea",
    "regeneration", "resistance", "fire_resistance", "water_breathing", "invisibility", "blindness", "night_vision",
    "hunger", "weakness", "poison", "wither", "health_boost", "absorption", "saturation", "glowing", "levitation", "luck",
    "unluck", "slow_falling", "conduit_power", "dolphins_grace", "bad_omen", "hero_of_the_village", "darkness",
    "trial_omen", "raid_omen", "wind_charged", "weaving", "oozing", "infested", "breath_of_the_nautilus",
];

/// Un effet en cours.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effect {
    pub kind: Kind,
    /// Niveau : 0 pour I, 1 pour II...
    pub amp: u8,
    /// Ticks restants ; -1 : sans fin.
    pub ticks: i32,
    /// Effet plus faible mais plus long, qui reprendra quand celui-ci s'arretera.
    pub hidden: Option<Box<Effect>>,
}

impl Effect {
    pub fn new(kind: Kind, amp: u8, ticks: i32) -> Effect {
        Effect { kind, amp, ticks, hidden: None }
    }

    fn infinite(&self) -> bool {
        self.ticks < 0
    }

    fn shorter_than(&self, other: &Effect) -> bool {
        !self.infinite() && (self.ticks < other.ticks || other.infinite())
    }

    /// Recoit un nouvel effet du meme genre, selon la regle de Minecraft : plus fort, il remplace (l'ancien
    /// attend dessous s'il dure plus longtemps) ; aussi fort et plus long, il prolonge ; plus faible et plus
    /// long, il attend dessous. Vrai si l'effet visible a change.
    pub fn update(&mut self, other: Effect) -> bool {
        if other.amp > self.amp {
            if other.shorter_than(self) {
                let mut kept = Effect::new(self.kind, self.amp, self.ticks);
                kept.hidden = self.hidden.take();
                self.hidden = Some(Box::new(kept));
            }
            self.amp = other.amp;
            self.ticks = other.ticks;
            true
        } else if self.shorter_than(&other) {
            if other.amp == self.amp {
                self.ticks = other.ticks;
                true
            } else {
                match self.hidden.as_mut() {
                    None => self.hidden = Some(Box::new(Effect::new(other.kind, other.amp, other.ticks))),
                    Some(h) => {
                        h.update(other);
                    }
                }
                false
            }
        } else {
            false
        }
    }

    /// Le tick en cours (ticks restants avant decompte) doit-il agir ? Regeneration toutes les 50 >> niveau
    /// ticks, poison toutes les 25 >> niveau, malediction toutes les 40 >> niveau ; faim et satiete a
    /// chaque tick ; le reste n'agit pas par tick.
    pub fn acts_now(&self) -> bool {
        let every = |base: u32| {
            let interval = base >> self.amp.min(31);
            interval == 0 || self.ticks.max(0) as u32 % interval == 0
        };
        match self.kind {
            REGENERATION => every(50),
            POISON => every(25),
            WITHER => every(40),
            HUNGER | SATURATION => true,
            _ => false,
        }
    }

    /// Decompte un tick. Renvoie (encore actif, l'effet visible a change).
    pub fn tick_down(&mut self) -> (bool, bool) {
        if let Some(h) = self.hidden.as_mut() {
            h.tick_down();
        }
        if self.infinite() {
            return (true, false);
        }
        if self.ticks > 0 {
            self.ticks -= 1;
        }
        if self.ticks == 0 {
            if let Some(h) = self.hidden.take().filter(|h| h.ticks != 0) {
                *self = *h;
                return (true, true);
            }
            return (false, true);
        }
        (true, false)
    }
}

/// Les effets portes par une creature ou un joueur.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Effects {
    pub list: Vec<Effect>,
}

impl Effects {
    /// Ajoute un effet (avec la regle de cumul). Vrai si l'effet visible a change.
    pub fn add(&mut self, e: Effect) -> bool {
        if e.kind >= COUNT || e.ticks == 0 {
            return false;
        }
        match self.list.iter_mut().find(|x| x.kind == e.kind) {
            Some(x) => x.update(e),
            None => {
                self.list.push(e);
                true
            }
        }
    }

    pub fn get(&self, kind: Kind) -> Option<&Effect> {
        self.list.iter().find(|e| e.kind == kind)
    }

    /// Niveau de l'effet porte (0 = I), s'il l'est.
    pub fn amp(&self, kind: Kind) -> Option<u8> {
        self.get(kind).map(|e| e.amp)
    }

    pub fn has(&self, kind: Kind) -> bool {
        self.get(kind).is_some()
    }

    pub fn remove(&mut self, kind: Kind) -> bool {
        let n = self.list.len();
        self.list.retain(|e| e.kind != kind);
        self.list.len() != n
    }

    pub fn clear(&mut self) -> bool {
        let any = !self.list.is_empty();
        self.list.clear();
        any
    }

    /// Ce que le client doit savoir : (genre, niveau, ticks restants).
    pub fn shown(&self) -> Vec<(Kind, u8, i32)> {
        self.list.iter().map(|e| (e.kind, e.amp, e.ticks)).collect()
    }

    /// Facteur de vitesse de marche : +20 % par niveau de vitesse, -15 % par niveau de lenteur.
    pub fn speed_factor(&self) -> f64 {
        let up = self.amp(SPEED).map_or(1.0, |a| 1.0 + 0.2 * (a as f64 + 1.0));
        let down = self.amp(SLOWNESS).map_or(1.0, |a| (1.0 - 0.15 * (a as f64 + 1.0)).max(0.0));
        up * down
    }

    /// Facteur de vitesse de minage : +20 % par niveau de hate, x0,3 par niveau de fatigue.
    pub fn dig_factor(&self) -> f64 {
        let haste = self.amp(HASTE).max(self.amp(CONDUIT_POWER)).map_or(1.0, |a| 1.0 + 0.2 * (a as f64 + 1.0));
        let fatigue = self.amp(MINING_FATIGUE).map_or(1.0, |a| 0.3f64.powi(a as i32 + 1));
        haste * fatigue
    }

    /// Elan de saut en plus, en blocs par tick (0,1 par niveau ; le saut de base vaut 0,42).
    pub fn jump_bonus(&self) -> f64 {
        self.amp(JUMP_BOOST).map_or(0.0, |a| 0.1 * (a as f64 + 1.0))
    }

    /// Hauteur de chute sans degats en plus (un bloc par niveau de saut).
    pub fn safe_fall_bonus(&self) -> f64 {
        self.amp(JUMP_BOOST).map_or(0.0, |a| a as f64 + 1.0)
    }

    /// Degats au corps a corps en plus (force : +3 par niveau ; faiblesse : -4 par niveau).
    pub fn melee_bonus(&self) -> f64 {
        self.amp(STRENGTH).map_or(0.0, |a| 3.0 * (a as f64 + 1.0)) - self.amp(WEAKNESS).map_or(0.0, |a| 4.0 * (a as f64 + 1.0))
    }

    /// La cadence d'attaque `speed` (coups par seconde) sous Celerite (+10 % par niveau) et Fatigue de minage
    /// (−10 % par niveau) : leurs modificateurs de l'attribut attack_speed (ADD_MULTIPLIED_BASE).
    pub fn attack_speed(&self, speed: f64) -> f64 {
        let lvl = |k| self.amp(k).map_or(0.0, |a| a as f64 + 1.0);
        (speed * (1.0 + 0.1 * lvl(HASTE) - 0.1 * lvl(MINING_FATIGUE))).max(0.0)
    }

    /// Part des degats retenue par la resistance (20 % par niveau, tout au niveau V).
    pub fn resistance_keep(&self) -> f64 {
        self.amp(RESISTANCE).map_or(1.0, |a| ((25 - 5 * (a as i32 + 1)).max(0) as f64) / 25.0)
    }

    /// Le souffle ne s'use pas sous l'eau.
    /// Vie maximale : 20, plus 4 par niveau de vie renforcee.
    pub fn max_hp(&self) -> f64 {
        20.0 + self.amp(HEALTH_BOOST).map_or(0.0, |a| 4.0 * (a as f64 + 1.0))
    }

    pub fn breathes_water(&self) -> bool {
        self.has(WATER_BREATHING) || self.has(CONDUIT_POWER) || self.has(BREATH)
    }
}

/// Nombre romain d'un niveau (0 -> I).
pub fn roman(amp: u8) -> String {
    const R: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    R.get(amp as usize).map_or_else(|| (amp as u32 + 1).to_string(), |s| s.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stronger_replaces_and_weaker_waits_below() {
        let mut fx = Effects::default();
        assert!(fx.add(Effect::new(SPEED, 0, 600)));
        // Plus fort mais plus court : il prend la place, l'ancien attend.
        assert!(fx.add(Effect::new(SPEED, 1, 100)));
        assert_eq!(fx.amp(SPEED), Some(1));
        for _ in 0..100 {
            let e = fx.list.iter_mut().find(|e| e.kind == SPEED).unwrap();
            e.tick_down();
        }
        // Le fort s'arrete : le faible reprend, avec ce qu'il lui restait.
        let e = fx.get(SPEED).unwrap();
        assert_eq!((e.amp, e.ticks), (0, 500));
        // Meme niveau, plus long : il prolonge ; plus court : rien.
        assert!(fx.add(Effect::new(SPEED, 0, 900)));
        assert!(!fx.add(Effect::new(SPEED, 0, 10)));
        assert_eq!(fx.get(SPEED).unwrap().ticks, 900);
    }

    #[test]
    fn rhythms_and_factors_follow_minecraft() {
        // Poison I : toutes les 25 ticks ; II : toutes les 12 ; regeneration II : toutes les 25.
        let hits = |e: Effect| (1..=100).filter(|t| Effect { ticks: *t, ..e.clone() }.acts_now()).count();
        assert_eq!(hits(Effect::new(POISON, 0, 0)), 4);
        assert_eq!(hits(Effect::new(POISON, 1, 0)), 8);
        assert_eq!(hits(Effect::new(REGENERATION, 1, 0)), 4);
        let mut fx = Effects::default();
        fx.add(Effect::new(SPEED, 1, 100));
        fx.add(Effect::new(MINING_FATIGUE, 0, 100));
        fx.add(Effect::new(RESISTANCE, 4, 100));
        assert!((fx.speed_factor() - 1.4).abs() < 1e-9);
        assert!((fx.dig_factor() - 0.3).abs() < 1e-9);
        assert_eq!(fx.resistance_keep(), 0.0);
        assert_eq!(roman(3), "IV");
        assert_eq!(by_key("poison"), Some(POISON));
    }
}
