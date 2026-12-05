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
    let lo = [feet[0] - HALF, feet[1], feet[2] - HALF];
    let hi = [feet[0] + HALF, feet[1] + HEIGHT, feet[2] + HALF];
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
}
