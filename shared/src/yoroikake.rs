//! Le yoroi-kake, le porte-armure de bois laque (ArmorStand, ArmorStandItem et sa recette dans Minecraft 26.3) :
//! - six baguettes et un demi-bloc de pierre lisse sur l'etabli ; il s'empile par seize ;
//! - pose sur le dessus ou le flanc d'un bloc (pas dessous), au milieu de la case, la ou rien ne le gene sur deux
//!   blocs de haut ; il regarde qui le pose, arrondi au huitieme de tour ;
//! - c'est une creature immobile : 0,5 x 1,975, 20 PV ; il tombe, ne se pousse pas des epaules ;
//! - un clic droit avec une piece d'armure, un crane, une tete ou une kabocha sculptee la lui met (il rend celle
//!   qu'il portait, ou la garde si l'on en tient plusieurs) ; la main vide reprend la piece visee, selon la hauteur
//!   du clic ; il n'a pas de bras : rien d'autre ne se pose ;
//! - un coup le fait tressaillir ; un second dans le quart de seconde le brise : il redevient un objet et laisse
//!   tomber ce qu'il porte ; en creatif, un coup suffit et il ne laisse que son armure ; une fleche ou un yari le
//!   brisent d'un coup ; une explosion le brise sans rendre l'objet ; le feu le consume (4 PV par seconde) ;
//! - les creatures ne le frappent pas.
use crate::items::{self as it, Id, LATE_BASE};

/// L'objet, apres les tessons.
pub const YOROI_KAKE: Id = LATE_BASE + 124;

/// Ses PV ; sa taille (demi-largeur, hauteur).
pub const HP: f64 = 20.0;
pub const HALF: f64 = 0.25;
pub const HEIGHT: f64 = 1.975;

/// Deux coups a moins de cinq ticks le brisent (ArmorStand.hurtServer).
pub const DOUBLE_HIT: u64 = 5;
/// Le feu : 4 PV par seconde ; dans la lave ou le feu, 0,15 par tick de plus ; brule, il meurt sous 0,5 PV.
pub const BURN: f64 = 4.0;
pub const IN_FIRE: f64 = 0.15;
pub const DIES_BELOW: f64 = 0.5;

/// G23 : ses drapeaux (ArmorStand : ShowArms, Small, NoBasePlate, Invisible).
pub const ARMS: u8 = 1;
pub const SMALL: u8 = 2;
pub const NO_PLATE: u8 = 4;
pub const INVISIBLE: u8 = 8;

/// G23 : ses membres, dans l'ordre de `Pose` : tete, corps, bras gauche, bras droit, jambe gauche, jambe droite.
pub const POSE_KEYS: [&str; 6] = ["Head", "Body", "LeftArm", "RightArm", "LeftLeg", "RightLeg"];
/// Sa pose de depart (DEFAULT_*_POSE), en degres (x, y, z).
pub const DEFAULT_POSE: [[f32; 3]; 6] = [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [-10.0, 0.0, -10.0], [-15.0, 0.0, 10.0], [-1.0, 0.0, -1.0], [1.0, 0.0, 1.0]];

/// G23 : ses mains, apres les quatre cases d'armure (`it::HEAD` a `it::FEET`).
pub const MAIN: u8 = 4;
pub const OFF: u8 = 5;

/// Le bit d'une case dans `DisabledSlots` (EquipmentSlot.getFilterBit) : main 0, pieds 1, jambes 2, torse 3, tete 4,
/// main gauche 5 ; + 8 : on n'y reprend rien ; + 16 : on n'y pose rien.
pub fn filter_bit(slot: u8) -> u32 {
    match slot {
        MAIN => 0,
        OFF => 5,
        s if s == it::FEET => 1,
        s if s == it::LEGS => 2,
        s if s == it::BODY => 3,
        _ => 4,
    }
}

/// Sa taille (demi-largeur, hauteur) : petit, moitie moins (ArmorStand.BABY_DIMENSIONS).
pub fn size(flags: u8) -> (f64, f64) {
    if flags & SMALL != 0 { (HALF * 0.5, HEIGHT * 0.5) } else { (HALF, HEIGHT) }
}

/// G23 : la case que vise la main vide (ArmorStand.getClickedSlot), `y` mesure depuis ses pieds a sa taille reelle :
/// les pieds, le torse, les jambes, la tete si la piece y est ; sinon la main droite, ou la gauche si seule elle tient
/// quelque chose. `has` : tete, torse, jambes, pieds, main droite, main gauche.
pub fn clicked(y: f64, small: bool, has: [bool; 6]) -> u8 {
    let y = if small { y * 2.0 } else { y };
    let s = |a: f64, b: f64| if small { a } else { b };
    if y >= 0.1 && y < 0.1 + s(0.8, 0.45) && has[it::FEET as usize] {
        it::FEET
    } else if y >= 0.9 + s(0.3, 0.0) && y < 0.9 + s(1.0, 0.7) && has[it::BODY as usize] {
        it::BODY
    } else if y >= 0.4 && y < 0.4 + s(1.0, 0.8) && has[it::LEGS as usize] {
        it::LEGS
    } else if y >= 1.6 && has[it::HEAD as usize] {
        it::HEAD
    } else if !has[MAIN as usize] && has[OFF as usize] {
        OFF
    } else {
        MAIN
    }
}

/// G23 : son allure, gardee avec lui (dans la sauvegarde, une ligne de nombres).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub flags: u8,
    pub disabled: u32,
    pub pose: [[f32; 3]; 6],
}

impl Default for Look {
    fn default() -> Self {
        Look { flags: 0, disabled: 0, pose: DEFAULT_POSE }
    }
}

impl Look {
    pub fn encode(&self) -> String {
        let mut v = vec![self.flags.to_string(), self.disabled.to_string()];
        v.extend(self.pose.iter().flatten().map(|a| format!("{a}")));
        v.join(" ")
    }

    pub fn decode(s: &str) -> Look {
        let w: Vec<&str> = s.split_whitespace().collect();
        let mut l = Look { flags: w.first().and_then(|x| x.parse().ok()).unwrap_or(0), disabled: w.get(1).and_then(|x| x.parse().ok()).unwrap_or(0), ..Look::default() };
        for (k, a) in l.pose.iter_mut().flatten().enumerate() {
            if let Some(x) = w.get(2 + k).and_then(|x| x.parse().ok()) {
                *a = x;
            }
        }
        l
    }

    /// La pose envoyee aux joueurs, en degres entiers.
    pub fn shown_pose(&self) -> [[i16; 3]; 6] {
        self.pose.map(|p| p.map(|a| a.rem_euclid(360.0).round() as i16))
    }
}

pub fn name(id: Id) -> Option<String> {
    (id == YOROI_KAKE).then(|| "Yoroi-kake".to_string())
}

/// La case ou se pose un objet tenu : les pieces d'armure, la tete pour les cranes, les tetes et la kabocha
/// sculptee ; rien d'autre (il n'a pas de bras).
pub fn slot_for(id: Id) -> Option<u8> {
    it::armor_slot_of(id)
}

/// La piece que vise la main vide, a la hauteur `y` au-dessus de ses pieds (ArmorStand.getClickedSlot) : les pieds de
/// 0,1 a 0,55, le torse de 0,9 a 1,6, les jambes de 0,4 a 1,2, la tete au-dessus de 1,6 ; seulement si elle y est.
pub fn clicked_slot(y: f64, has: [bool; 4]) -> Option<u8> {
    if (0.1..0.55).contains(&y) && has[it::FEET as usize] {
        Some(it::FEET)
    } else if (0.9..1.6).contains(&y) && has[it::BODY as usize] {
        Some(it::BODY)
    } else if (0.4..1.2).contains(&y) && has[it::LEGS as usize] {
        Some(it::LEGS)
    } else if y >= 1.6 && has[it::HEAD as usize] {
        Some(it::HEAD)
    } else {
        None
    }
}

/// Son regard, pose : vers qui le pose (qui regarde dans le sens `yaw`), arrondi au huitieme de tour.
pub fn placed_yaw(yaw: f64) -> f64 {
    let eighth = std::f64::consts::FRAC_PI_4;
    let back = yaw + std::f64::consts::PI;
    ((back / eighth).round() * eighth).rem_euclid(std::f64::consts::TAU)
}

/// La hauteur ou le regard `eye` + t `dir` touche sa boite (pieds en `feet`), s'il la touche.
pub fn hit_height(feet: [f64; 3], eye: [f64; 3], dir: [f64; 3]) -> Option<f64> {
    hit_height_sized(feet, eye, dir, (HALF, HEIGHT))
}

/// De meme, pour une boite de cette taille (le petit).
pub fn hit_height_sized(feet: [f64; 3], eye: [f64; 3], dir: [f64; 3], (half, height): (f64, f64)) -> Option<f64> {
    let lo = [feet[0] - half, feet[1], feet[2] - half];
    let hi = [feet[0] + half, feet[1] + height, feet[2] + half];
    let (mut t0, mut t1) = (0.0f64, 8.0f64);
    for k in 0..3 {
        if dir[k].abs() < 1e-9 {
            if eye[k] < lo[k] || eye[k] > hi[k] {
                return None;
            }
        } else {
            let (a, b) = ((lo[k] - eye[k]) / dir[k], (hi[k] - eye[k]) / dir[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
    }
    (t0 <= t1).then(|| eye[1] + dir[1] * t0 - feet[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;

    /// D16l : la recette, la pile, la piece visee selon la hauteur, le regard arrondi, la hauteur du clic.
    #[test]
    fn the_yoroi_kake_wears_what_it_is_given() {
        let s = it::STICK;
        let slab = crate::ishi::id(crate::ishi::LISSE, crate::ishi::SLAB).unwrap() as Id;
        let g = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let out = crate::craft::result(&g([s, s, s, 0, s, 0, s, slab, s])).unwrap();
        assert_eq!((out.id, out.n), (YOROI_KAKE, 1));
        assert_eq!(it::max_stack(YOROI_KAKE), 16);
        assert_eq!(it::name(YOROI_KAKE), "Yoroi-kake");
        // Les pieces qu'il prend.
        assert_eq!(slot_for(it::armor_id(it::HEAD, 2)), Some(it::HEAD));
        assert_eq!(slot_for(it::armor_id(it::FEET, 4)), Some(it::FEET));
        assert_eq!(slot_for(crate::blocks::CARVED_KABOCHA as Id), Some(it::HEAD));
        assert_eq!(slot_for(it::HAGOROMO), Some(it::BODY));
        assert_eq!(slot_for(it::STICK), None);
        // La hauteur du clic : les pieds, les jambes, le torse, la tete ; la piece doit y etre.
        let all = [true; 4];
        assert_eq!(clicked_slot(0.3, all), Some(it::FEET));
        assert_eq!(clicked_slot(0.7, all), Some(it::LEGS));
        assert_eq!(clicked_slot(1.0, all), Some(it::BODY));
        assert_eq!(clicked_slot(1.8, all), Some(it::HEAD));
        assert_eq!(clicked_slot(1.0, [true, false, true, true]), Some(it::LEGS));
        assert_eq!(clicked_slot(0.05, all), None);
        // Il regarde qui le pose, au huitieme de tour.
        let y = placed_yaw(0.1);
        assert!((y - std::f64::consts::PI).abs() < 1e-9);
        assert!((placed_yaw(1.0) - (std::f64::consts::PI + std::f64::consts::FRAC_PI_4)).abs() < 1e-9);
        // Le regard droit devant, a hauteur d'yeux, touche sa tete ; a cote, rien.
        let h = hit_height([0.5, 0.0, 3.5], [0.5, 1.62, 0.5], [0.0, 0.0, 1.0]).unwrap();
        assert!((h - 1.62).abs() < 1e-9);
        assert!(hit_height([0.5, 0.0, 3.5], [3.5, 1.62, 0.5], [0.0, 0.0, 1.0]).is_none());
    }

    /// G23 : la case visee, mains comprises, et le petit ; l'allure gardee telle quelle.
    #[test]
    fn the_yoroi_kake_has_hands_poses_and_a_small_size() {
        let all = [true; 6];
        assert_eq!(clicked(0.3, false, all), it::FEET);
        assert_eq!(clicked(1.0, false, all), it::BODY);
        assert_eq!(clicked(0.05, false, all), MAIN);
        assert_eq!(clicked(0.05, false, [false, false, false, false, false, true]), OFF);
        // Le petit : ses hauteurs se mesurent a sa taille d'adulte.
        assert_eq!(clicked(0.2, true, all), it::FEET);
        assert_eq!(clicked(0.7, true, all), it::BODY);
        assert_eq!(size(SMALL), (HALF * 0.5, HEIGHT * 0.5));
        assert_eq!((filter_bit(MAIN), filter_bit(it::FEET), filter_bit(it::HEAD), filter_bit(OFF)), (0, 1, 4, 5));
        let l = Look { flags: ARMS | SMALL, disabled: 4_144_959, pose: [[1.5, -20.0, 0.0], [0.0; 3], [-90.0, 0.0, 0.0], [0.0; 3], [0.0; 3], [12.0, 0.0, -3.0]] };
        assert_eq!(Look::decode(&l.encode()), l);
        assert_eq!(Look::decode(""), Look::default());
        assert_eq!(Look::default().shown_pose()[3], [345, 0, 10]);
    }
}
