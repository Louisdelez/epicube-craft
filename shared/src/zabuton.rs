//! Le zabuton, le coussin (G7 : Cushion, CushionItem et leurs recettes dans Minecraft 26.3) :
//! - trois demi-blocs de fourrure d'une couleur en ligne en font un, de cette couleur ; une teinture et un zabuton
//!   d'une autre couleur le reteignent ; il s'empile par seize et brule comme un demi-bloc de fourrure ;
//! - il se pose sur le dessus d'un bloc seulement, au milieu de la case, a la hauteur du clic ; pas sur un autre
//!   zabuton, ni la ou un bloc qui etouffe le recouvre ; il regarde comme qui le pose, au quart de tour ;
//! - c'est une chose posee, d'un bloc de large et d'un quart de haut : il ne tombe pas, ne se pousse pas ; un clic
//!   droit y assoit (pas en se baissant, pas s'il porte deja quelqu'un) ;
//! - un coup, le feu ou la foudre le defont : il redevient un objet (pas en creatif) ; s'il n'a plus rien dessous, il
//!   tombe en objet de meme.
use crate::items::{self, Id};

/// Les seize zabuton, dans l'ordre des couleurs (`dyes`).
pub const ZABUTON: Id = items::ZABUTON;
/// Fin (exclue).
pub const END: Id = ZABUTON + 16;
/// Sa taille : demi-largeur, hauteur (EntityTypes.CUSHION : 1 x 0,25).
pub const HALF: f64 = 0.5;
pub const HEIGHT: f64 = 0.25;
/// Il se verifie tous les cent ticks (BlockAttachedEntity.checkInterval) : un appui dessous.
pub const CHECK: u64 = 100;

/// Un zabuton.
pub fn is(id: Id) -> bool {
    (ZABUTON..END).contains(&id)
}

/// Sa couleur.
pub fn color(id: Id) -> Option<u8> {
    is(id).then(|| (id - ZABUTON) as u8)
}

/// Le zabuton de cette couleur.
pub fn of_color(c: u8) -> Id {
    ZABUTON + (c as Id & 15)
}

/// Son nom.
pub fn name(id: Id) -> Option<String> {
    color(id).map(|c| format!("Zabuton {}", crate::dyes::MASC[c as usize]))
}

/// Son regard, pose : celui de qui le pose, arrondi au quart de tour (Direction.fromYRot).
pub fn placed_yaw(yaw: f64) -> f64 {
    let q = std::f64::consts::FRAC_PI_2;
    ((yaw / q).round() * q).rem_euclid(std::f64::consts::TAU)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sixteen_cushions() {
        assert_eq!((color(ZABUTON), color(END - 1), color(END)), (Some(0), Some(15), None));
        assert_eq!(of_color(crate::dyes::RED), ZABUTON + crate::dyes::RED as Id);
        assert!(name(ZABUTON).is_some_and(|n| n.starts_with("Zabuton")));
        assert_eq!(items::max_stack(ZABUTON), 16);
        assert!((placed_yaw(0.3) - 0.0).abs() < 1e-9 && (placed_yaw(1.4) - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    }
}
