//! Le shakujo celeste, la baguette de lumiere du Zenith (la baguette de l'End de Minecraft 26.3, EndRodBlock) :
//! - une tige blanche sur un petit socle, qui luit (14) ; elle se casse d'un coup, a la main, et se rend elle-meme ;
//! - posee, elle pointe vers la face visee, le socle contre le bloc qui la porte ; posee au bout d'un autre shakujo
//!   tourne de meme, elle pointe a l'inverse, socle contre socle ; elle tient en l'air si son support disparait ;
//! - elle arrete les corps sur quatre seiziemes de large ;
//! - quatre se font d'un cristal de braise pose sur une peche grillee.
//!
//! Meta : bits 1 a 3 le cote du support (`signal::attach_of`), comme le hiraishin ; la tige pointe a l'oppose.
use crate::blocks::B;

/// Le shakujo celeste, apres les familles de pierre de la cinquieme plage.
pub const SHAKUJO: B = crate::ishi::END5;
/// Fin (exclue).
pub const END: B = SHAKUJO + 1;
/// La lumiere qu'il donne.
pub const LIGHT: u8 = 14;

/// La meta d'un shakujo pose contre la face de normale `normal` ; `behind` dit la meta du shakujo sur lequel on le
/// pose, s'il y en a un (EndRodBlock.getStateForPlacement).
pub fn meta(normal: [i32; 3], behind: Option<u8>) -> u8 {
    let support = crate::signal::neg(normal);
    let flipped = behind.is_some_and(|m| crate::signal::neg(crate::signal::attach_of(m)) == normal);
    let attach = if flipped { crate::signal::attach_index(normal) } else { crate::signal::attach_index(support) };
    attach << 1
}

/// La direction ou il pointe.
pub fn pointing(m: u8) -> [i32; 3] {
    crate::signal::neg(crate::signal::attach_of(m))
}

/// Ses boites, en seiziemes puis en blocs, debout puis tournees : le socle et la tige ; une seule colonne pour
/// les corps.
pub fn boxes(m: u8, collide: bool) -> Vec<crate::blocks::Box6> {
    let px = |b: [f32; 6]| b.map(|v| v / 16.0);
    let parts = if collide { vec![px([6.0, 0.0, 6.0, 10.0, 16.0, 10.0])] } else { vec![px([6.0, 0.0, 6.0, 10.0, 1.0, 10.0]), px([7.0, 1.0, 7.0, 9.0, 16.0, 9.0])] };
    parts.into_iter().map(|b| crate::copper::pointing(b, pointing(m))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D13l : il pointe vers la face visee ; sur un shakujo tourne de meme, a l'inverse ; ses boites suivent.
    #[test]
    fn the_shakujo_points_away_from_its_support() {
        let up = meta([0, 1, 0], None);
        assert_eq!(pointing(up), [0, 1, 0]);
        assert_eq!(pointing(meta([1, 0, 0], None)), [1, 0, 0]);
        // Pose sur le bout d'un shakujo qui pointe en haut : il pointe en bas, socle contre socle.
        assert_eq!(pointing(meta([0, 1, 0], Some(up))), [0, -1, 0]);
        // Contre le flanc d'un shakujo debout : il pointe vers la face visee.
        assert_eq!(pointing(meta([1, 0, 0], Some(up))), [1, 0, 0]);
        let b = boxes(meta([0, -1, 0], None), false);
        assert_eq!(b[0][4], 1.0, "son socle colle au plafond");
        assert_eq!(boxes(up, true), vec![[0.375, 0.0, 0.375, 0.625, 1.0, 0.625]]);
    }
}
