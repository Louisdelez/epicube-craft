//! Le foin (lot B3 de son plan) : on fauche un pre, on le laisse secher un jour sans pluie, on le rentre.
//!
//! La faux couche l'herbe d'un carre de trois sur trois en andains (`ANDAIN`). Un andain seche a chaque tick au
//! hasard ou il ne pleut ni ne neige sur lui, d'un cran sur seize (`SECHAGE`) : un jour de jeu a peu pres ; la pluie
//! le remet a zero, et mouille aussi le foin deja sec, qui redevient andain. Sec (`FOIN_SEC`), il se ramasse en foin,
//! le foin se serre en bottes. Une bete de ferme qui a du foin a l'etable (une botte a six blocs d'elle) donne du lait
//! meme sous la neige ; sans foin, sous la neige, elle n'a rien a brouter et ne donne rien.
//!
//! La meta d'un andain : son sens (bits 0 et 1, comme un meuble), et son sechage (bits 2 a 5).
use crate::apport::*;
use crate::blocks::{self, B};
use crate::items::{Id, Stack};
use crate::usa::meubles::Mat;

/// Les crans de sechage d'un andain.
pub const SECHAGE: u8 = 16;
/// Jusqu'ou une bete trouve le foin de son etable.
pub const ETABLE: i32 = 6;
/// Ce que rend un andain de foin sec qu'on rentre.
pub const RENTRE: u8 = 3;
/// Un jour de jeu, en ticks : ce que tient le foin donne a la main.
pub const JOUR: u64 = 24_000;

/// Le sechage d'un andain.
pub fn sechage(m: u8) -> u8 {
    m >> 2 & 15
}

/// La meta d'un andain a ce cran de sechage, dans ce sens.
pub fn meta(sens: u8, sechage: u8) -> u8 {
    sens & 3 | (sechage.min(15) << 2)
}

/// Ce qu'une faux couche : l'herbe haute et les fleurs basses d'un pre.
pub fn fauchable(b: B) -> bool {
    matches!(b, blocks::TALLGRASS | blocks::KAYA) || crate::flowers::small(b)
}

/// Ce qui nourrit une bete a l'etable.
pub fn nourrit(b: B) -> bool {
    b == BOTTE_FOIN
}

/// Les petites boites du bisse et des andains (voir `usa::meubles`).
pub fn boites(b: B) -> Option<Vec<([f32; 6], Mat)>> {
    let meleze = Mat::Bois(crate::woods::MELEZE);
    Some(match b {
        // Le canal : un fond et deux joues de meleze, l'eau entre elles.
        BISSE => vec![([0.0, 0.0, 0.0, 16.0, 2.0, 16.0], meleze), ([0.0, 2.0, 0.0, 3.0, 8.0, 16.0], meleze), ([13.0, 2.0, 0.0, 16.0, 8.0, 16.0], meleze), ([3.0, 2.0, 0.0, 13.0, 5.0, 16.0], Mat::Soi(0))],
        // Une couche d'herbe, et le boudin de l'andain au milieu, dans le sens de la fauche.
        ANDAIN | FOIN_SEC => vec![([0.0, 0.0, 0.0, 16.0, 2.0, 16.0], Mat::Soi(0)), ([4.0, 2.0, 0.0, 12.0, 4.0, 16.0], Mat::Soi(0))],
        _ => return None,
    })
}

/// Ce que rendent les andains : l'herbe encore verte, rien ; le foin sec, du foin.
pub fn rend(b: B) -> Option<Vec<Stack>> {
    match b {
        ANDAIN => Some(vec![]),
        FOIN_SEC => Some(vec![Stack::new(FOIN, RENTRE)]),
        _ => None,
    }
}

/// Un andain au tick au hasard : ce qu'il devient, a la pluie (`mouille`) ou au sec.
pub fn seche(b: B, m: u8, mouille: bool) -> Option<(B, u8)> {
    let sens = m & 3;
    match b {
        ANDAIN if mouille => (sechage(m) != 0).then_some((ANDAIN, meta(sens, 0))),
        ANDAIN if sechage(m) + 1 >= SECHAGE => Some((FOIN_SEC, meta(sens, 0))),
        ANDAIN => Some((ANDAIN, meta(sens, sechage(m) + 1))),
        FOIN_SEC if mouille => Some((ANDAIN, meta(sens, 0))),
        _ => None,
    }
}

pub fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::craft::{add, add_any};
    use crate::items::{IRON_INGOT, STICK};
    add(v, &["FFF", "FFF", "FFF"], &[('F', FOIN)], BOTTE_FOIN as Id, 1);
    add_any(v, &[BOTTE_FOIN as Id], FOIN, 9);
    add(v, &["III", "  S", " S "], &[('I', IRON_INGOT), ('S', STICK)], FAUX, 1);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seize crans au sec font du foin ; la pluie remet l'andain a zero et mouille le foin sec ; le foin se rentre.
    #[test]
    fn faucher_secher_rentrer() {
        let mut x = (ANDAIN, meta(2, 0));
        for _ in 0..SECHAGE - 1 {
            x = seche(x.0, x.1, false).unwrap();
            assert_eq!(x.0, ANDAIN);
        }
        assert_eq!(seche(x.0, x.1, true), Some((ANDAIN, meta(2, 0))), "la pluie defait le sechage");
        x = seche(x.0, x.1, false).unwrap();
        assert_eq!(x, (FOIN_SEC, meta(2, 0)));
        assert_eq!(x.1 & 3, 2, "il garde son sens");
        assert_eq!(seche(FOIN_SEC, x.1, false), None, "au sec, le foin attend qu'on le rentre");
        assert_eq!(seche(FOIN_SEC, x.1, true), Some((ANDAIN, meta(2, 0))));
        let mut rng = crate::util::Rng::new(1);
        assert_eq!(crate::usa::mines::rend(FOIN_SEC, x.1, &mut rng, 0), vec![Stack::new(FOIN, RENTRE)]);
        assert!(crate::usa::mines::rend(ANDAIN, 0, &mut rng, 0).is_empty());
        assert!(fauchable(blocks::TALLGRASS) && !fauchable(blocks::STONE) && nourrit(BOTTE_FOIN));
    }
}
