//! Les colonnes de bulles (D15e : BubbleColumnBlock de Minecraft 26.3) et la roche ardente (MagmaBlock) :
//! - une source d'eau sur du sable des ames bouillonne vers le haut, sur de la roche ardente vers le bas ; la
//!   colonne monte de source en source tant que l'eau dure, et s'eteint si on lui retire son pied ;
//! - dedans, on remonte vite (ou l'on est tire au fond) ; au sommet d'une colonne montante, on est lance hors de
//!   l'eau ; dans une colonne, le souffle ne s'use pas ;
//! - la roche ardente (quatre cremes de braise) luit un peu (3) et brule qui marche dessus sans precaution (un point
//!   a chaque fois) ; on la trouve a Yomi.
//!
//! Une colonne est une source d'eau de meta `UP` ou `DOWN`.
use crate::blocks::{B, SOUL_SAND, WATER};

/// La roche ardente, apres les umi-hotaru.
pub const ARDENT: B = crate::umihotaru::END;
/// Fin (exclue).
pub const END: B = ARDENT + 1;

/// Metas d'une source d'eau qui bouillonne : vers le haut, vers le bas.
pub const UP: u8 = 128;
pub const DOWN: u8 = 129;

/// Le sens d'une colonne (vrai vers le haut), ou rien.
pub fn column(b: B, m: u8) -> Option<bool> {
    match (b, m) {
        (WATER, UP) => Some(true),
        (WATER, DOWN) => Some(false),
        _ => None,
    }
}

/// La meta que devrait avoir l'eau de source posee sur `below` : une colonne si son pied est du sable des ames, de
/// la roche ardente ou une colonne ; une source calme sinon.
pub fn wanted(below: B, below_m: u8) -> u8 {
    match below {
        SOUL_SAND => UP,
        ARDENT => DOWN,
        _ => match column(below, below_m) {
            Some(true) => UP,
            Some(false) => DOWN,
            None => 0,
        },
    }
}

/// Peut-elle bouillonner : une source calme ou deja une colonne.
pub fn can_hold(b: B, m: u8) -> bool {
    b == WATER && (m == 0 || column(b, m).is_some())
}

/// La vitesse visee dans une colonne (en blocs par seconde) : l'equilibre de la poussee de Minecraft (0,06 par tick
/// vers le haut, 0,03 vers le bas) et du frein de l'eau (0,8) ; au sommet d'une colonne montante, sous l'air,
/// l'elan qui jette hors de l'eau (0,1 par tick, jusqu'a 1,8).
pub fn push(up: bool, top: bool) -> f32 {
    match (up, top) {
        (true, true) => 9.0,
        (true, false) => 4.8,
        (false, _) => -2.4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15e : le pied de la colonne, sa suite, les sources qui la portent ; la roche ardente.
    #[test]
    fn the_bubbles_rise_and_sink() {
        assert_eq!(wanted(SOUL_SAND, 0), UP);
        assert_eq!(wanted(ARDENT, 0), DOWN);
        assert_eq!(wanted(WATER, UP), UP);
        assert_eq!(wanted(WATER, DOWN), DOWN);
        assert_eq!(wanted(WATER, 0), 0);
        assert_eq!(wanted(crate::blocks::STONE, 0), 0);
        assert!(can_hold(WATER, 0) && can_hold(WATER, UP) && !can_hold(WATER, 3) && !can_hold(crate::blocks::AIR, 0));
        assert!(crate::blocks::fluid_source(WATER, UP) && crate::blocks::fluid_source(WATER, DOWN));
        assert!(push(true, true) > push(true, false) && push(false, false) < 0.0);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(ARDENT as Id), "Roche ardente");
        assert_eq!(crate::blocks::emit(ARDENT, 0), 3);
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let c = it::EMBER_CREAM;
        assert_eq!(crate::craft::result(&grid([c, c, 0, c, c, 0, 0, 0, 0])).map(|s| s.id), Some(ARDENT as Id));
    }
}
