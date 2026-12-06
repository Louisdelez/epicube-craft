//! La sasayaki-goke, la mousse des murmures (le sculk de Minecraft 26.3) : elle entend les vibrations.
//! - Les vibrations (VibrationSystem) : chaque geste du monde en fait une, d'une frequence de 1 a 15 (les pas 1, un
//!   projectile qui tombe 2, un tir 3, un coup recu 7, manger 8, fermer 9, ouvrir 10, casser 12, poser 13, la foudre
//!   ou un saut d'esprit 14, une mort ou une explosion 15). La fourrure entre la vibration et l'oreille l'etouffe ;
//!   celle qu'on fait sur de la fourrure ou un mosen ne s'entend pas ; un joueur accroupi ne fait pas de bruit en
//!   marchant, en nageant, en retombant ni en tirant. Elle voyage un tick par bloc.
//! - La **sasayaki-goke** : un bloc de mousse noire piquetee de lueurs (0,2 de durete, a la houe).
//! - Le **mimi-goke** (capteur de sculk) : un demi-bloc a vrilles qui entend a 8 blocs. Il s'eveille 30 ticks
//!   (actif), donne au ki une force qui baisse avec la distance (15 tout pres, 1 au bord), charge fortement le bloc
//!   qui le porte, et la balance onmyo y lit la frequence entendue ; puis il se repose 10 ticks.
//! - Le **mimi-goke accorde** (capteur calibre) : entend a 16 blocs, s'eveille 10 ticks ; le ki qu'on lui donne par
//!   derriere ne laisse passer que la frequence de cette force.
//! - Le **sakebi-goke** (hurleur) : un demi-bloc a machoires ; il hurle quand un mimi-goke s'eveille a 8 blocs de
//!   lui a cause d'un joueur, ou quand un joueur marche dessus (voir le serveur). Ne de la profondeur, il appelle
//!   Kuraoni (bit `SUMMON`).
//! - La **haha-goke** (catalyseur) : la mousse mere, qui luit (6).
//! - Tous ne rendent qu'eux-memes au Toucher de soie ; sinon de l'experience (1 pour la mousse, 5 pour les autres).
//! - Meta des mimi-goke : bits 0-3 la force donnee, bits 4-5 la phase (0 au repos, 1 eveille, 2 en repos force),
//!   bits 6-7 le regard du mimi-goke accorde (indice dans `signal::DIRS4`). Meta du sakebi-goke : bit 1 `SUMMON`.
use crate::blocks::{self, B};

/// La sasayaki-goke, les deux mimi-goke, le sakebi-goke, la haha-goke.
pub const GOKE: B = crate::toro::END;
pub const MIMI: B = GOKE + 1;
pub const MIMI_CHOSEI: B = GOKE + 2;
pub const SAKEBI: B = GOKE + 3;
pub const HAHA: B = GOKE + 4;
/// Fin (exclue) de la famille.
pub const END: B = GOKE + 5;

/// Les frequences (VibrationSystem.getGameEventFrequency).
pub const STEP: u8 = 1;
pub const LAND: u8 = 2;
pub const SHOOT: u8 = 3;
pub const DISMOUNT: u8 = 5;
pub const SHEAR: u8 = 6;
pub const DAMAGE: u8 = 7;
pub const EAT: u8 = 8;
pub const CLOSE: u8 = 9;
pub const OPEN: u8 = 10;
pub const CHANGE: u8 = 11;
pub const DESTROY: u8 = 12;
pub const PLACE: u8 = 13;
pub const TELEPORT: u8 = 14;
pub const DIE: u8 = 15;
/// L'eveil d'un mimi-goke (SCULK_SENSOR_TENDRILS_CLICKING) : seul le sakebi-goke l'entend.
pub const CLICK: u8 = 0;

/// Les phases d'un mimi-goke.
pub const IDLE: u8 = 0;
pub const ACTIVE: u8 = 1;
pub const COOLDOWN: u8 = 2;
/// Le repos force qui suit l'eveil.
pub const COOLDOWN_TICKS: u64 = 10;
/// Le sakebi-goke ne de la profondeur : il appelle Kuraoni.
pub const SUMMON: u8 = 2;
/// La duree d'un hurlement.
pub const SHRIEK_TICKS: u64 = 90;
/// Jusqu'ou le sakebi-goke entend l'eveil des mimi-goke.
pub const SHRIEK_RADIUS: f64 = 8.0;

/// Un mimi-goke, simple ou accorde.
pub fn is_sensor(b: B) -> bool {
    matches!(b, MIMI | MIMI_CHOSEI)
}

/// Un bloc de la famille.
pub fn is(b: B) -> bool {
    (GOKE..END).contains(&b)
}

/// La force, la phase, le regard d'un mimi-goke.
pub fn power(m: u8) -> u8 {
    m & 15
}

pub fn phase(m: u8) -> u8 {
    ((m >> 4) & 3).min(COOLDOWN)
}

pub fn facing(m: u8) -> usize {
    (m >> 6) as usize & 3
}

/// Sa meta.
pub fn meta(power: u8, phase: u8, facing: usize) -> u8 {
    (power & 15) | ((phase & 3) << 4) | (((facing & 3) as u8) << 6)
}

/// Jusqu'ou il entend, combien de ticks il reste eveille.
pub fn radius(b: B) -> f64 {
    if b == MIMI_CHOSEI {
        16.0
    } else {
        8.0
    }
}

pub fn active_ticks(b: B) -> u64 {
    if b == MIMI_CHOSEI {
        10
    } else {
        30
    }
}

/// La force qu'il donne pour une vibration venue de `distance` (getRedstoneStrengthForDistance) : 15 tout pres,
/// 1 au moins.
pub fn strength(distance: f64, radius: f64) -> u8 {
    (15 - (15.0 / radius * distance).floor() as i32).max(1) as u8
}

/// Le temps qu'une vibration met a venir : un tick par bloc.
pub fn travel(distance: f64) -> u64 {
    distance.floor().max(0.0) as u64
}

/// La fourrure arrete les vibrations (l'etiquette `occludes_vibration_signals`).
pub fn occludes(b: B) -> bool {
    b == blocks::WOOL || crate::dyes::wool_color(b).is_some()
}

/// Une vibration faite sur de la fourrure (pleine ou taillee, G7) ou un mosen ne s'entend pas (`dampens_vibrations`).
pub fn dampens(b: B) -> bool {
    occludes(b) || crate::dyes::carpet_color(b).is_some() || crate::dyes::wool_cut(b).is_some()
}

/// De la fourrure entre la case de `from` et celle de `to` (sans compter ces deux cases) ?
pub fn occluded(get: impl Fn([i32; 3]) -> B, from: [f64; 3], to: [f64; 3]) -> bool {
    let cell = |p: [f64; 3]| [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
    let (a, b) = (cell(from), cell(to));
    let center = |c: [i32; 3]| [c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5];
    let (p, q) = (center(a), center(b));
    let d = [(q[0] - p[0]), (q[1] - p[1]), (q[2] - p[2])];
    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let steps = (len * 8.0).ceil() as i32;
    let mut last = a;
    for k in 1..steps {
        let t = k as f64 / steps as f64;
        let c = cell([p[0] + d[0] * t, p[1] + d[1] * t, p[2] + d[2] * t]);
        if c == last || c == a || c == b {
            continue;
        }
        last = c;
        if occludes(get(c)) {
            return true;
        }
    }
    false
}

/// La frequence que laisse passer un mimi-goke accorde a qui l'on donne cette force (0 : toutes).
pub fn tuned(input: u8, freq: u8) -> bool {
    input == 0 || input == freq
}

/// Le demi-bloc du mimi-goke et du sakebi-goke, en blocs ; ses vrilles, ses machoires.
pub const SLAB: [f32; 6] = [0.0, 0.0, 0.0, 1.0, 0.5, 1.0];

/// L'avertissement de Kuraoni porte par chaque joueur (WardenSpawnTracker) : un niveau de 0 a 4, qui monte d'un
/// cran par hurlement (pas plus d'un toutes les 200 ticks) et redescend d'un cran apres 12 000 ticks de calme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Warning {
    pub level: u8,
    pub cooldown: u32,
    pub calm: u32,
}

/// Le plus haut niveau d'avertissement : Kuraoni vient.
pub const WARN_MAX: u8 = 4;

impl Warning {
    /// Un tick : le repos s'ecoule, le calme fait redescendre.
    pub fn tick(&mut self) {
        if self.calm >= 12_000 {
            self.level = self.level.saturating_sub(1);
            self.calm = 0;
        } else {
            self.calm += 1;
        }
        self.cooldown = self.cooldown.saturating_sub(1);
    }

    /// Un hurlement de plus.
    pub fn raise(&mut self) {
        self.level = (self.level + 1).min(WARN_MAX);
        self.calm = 0;
        self.cooldown = 200;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D13i : la meta, la force par la distance, le voyage, la fourrure qui etouffe, l'accord, l'avertissement.
    #[test]
    fn the_sasayaki_rules() {
        let m = meta(9, ACTIVE, 3);
        assert_eq!((power(m), phase(m), facing(m)), (9, ACTIVE, 3));
        assert_eq!((strength(0.0, 8.0), strength(1.0, 8.0), strength(7.9, 8.0), strength(4.0, 16.0)), (15, 14, 1, 12));
        assert_eq!((travel(7.9), radius(MIMI), radius(MIMI_CHOSEI), active_ticks(MIMI)), (7, 8.0, 16.0, 30));
        let wall = |c: [i32; 3]| if c == [3, 0, 0] { blocks::WOOL } else { blocks::AIR };
        assert!(occluded(wall, [0.5, 0.5, 0.5], [6.5, 0.5, 0.5]));
        assert!(!occluded(wall, [0.5, 0.5, 0.5], [0.5, 0.5, 6.5]));
        assert!(!occluded(wall, [3.5, 0.5, 0.5], [6.5, 0.5, 0.5]), "la vibration nee dans la fourrure n'est pas dite etouffee ici");
        assert!(dampens(crate::dyes::carpet(crate::dyes::RED)) && occludes(crate::dyes::wool(crate::dyes::BLUE)) && !occludes(blocks::STONE));
        assert!(tuned(0, 7) && tuned(7, 7) && !tuned(6, 7));
        let mut w = Warning::default();
        w.raise();
        assert_eq!((w.level, w.cooldown), (1, 200));
        for _ in 0..12_001 {
            w.tick();
        }
        assert_eq!((w.level, w.cooldown), (0, 0));
        for _ in 0..9 {
            w.raise();
        }
        assert_eq!(w.level, WARN_MAX);
        assert!(is(SAKEBI) && is_sensor(MIMI_CHOSEI) && !is_sensor(SAKEBI) && !is(END));
    }
}
