//! L'etalement de la sasayaki-goke (D15h : SculkCatalystBlock, SculkSpreader, SculkBlock et SculkVeinBlock de
//! Minecraft 26.3) :
//! - une creature qui meurt a huit blocs d'une haha-goke la fait eclore (la plus proche seulement) : son experience
//!   ne tombe pas, elle devient autant de charges qui partent de la ou elle est morte ;
//! - une charge pose des veines de sasayaki (la sasayaki-suji) sur les faces pleines de sa case ; une veine change
//!   en sasayaki-goke une pierre, une terre ou un sable qu'elle touche (une charge) ; sur la sasayaki-goke, la
//!   charge saute de case en case (dix-huit voisines, sans les coins), s'use peu a peu, et une fois sur dix fait
//!   pousser un mimi-goke, ou un sakebi-goke (une fois sur onze), loin de la haha-goke et s'il n'y en a pas deja
//!   trop autour ; les sakebi-goke qui en naissent n'appellent pas Kuraoni ;
//! - la sasayaki-suji (0,2, a la houe) ne se recolte qu'au Toucher de soie, une piece par face, sans experience.
//!
//! Meta de la sasayaki-suji : les faces de `hotaru`.
use crate::blocks::{self, B};

/// La sasayaki-suji, apres le suishō.
pub const SUJI: B = crate::suisho::END;
/// Fin (exclue).
pub const END: B = SUJI + 1;

/// La portee d'une haha-goke ; le cout d'une pousse ; le rayon sans pousse ; l'usure des charges (une chance sur
/// dix, puis une sur cinq de perdre davantage) ; au plus trente-deux charges en route, mille par charge.
pub const RANGE: f64 = 8.0;
pub const GROWTH_COST: i32 = 10;
pub const NO_GROWTH: f64 = 4.0;
pub const DECAY_RATE: i32 = 10;
pub const EXTRA_DECAY: i32 = 5;
pub const MAX_CURSORS: usize = 32;
pub const MAX_CHARGE: i32 = 1000;
/// Une pousse sur onze est un sakebi-goke.
pub const SHRIEKER_ODDS: i32 = 11;

/// Une charge en route : sa case, sa force, le delai avant qu'elle ne s'use hors de la mousse, le delai avant son
/// prochain pas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cursor {
    pub pos: [i32; 3],
    pub charge: i32,
    pub decay: u8,
    pub delay: u8,
}

impl Cursor {
    pub fn new(pos: [i32; 3], charge: i32) -> Cursor {
        Cursor { pos, charge, decay: 1, delay: 0 }
    }
}

/// Ce que la sasayaki-goke peut gagner (l'etiquette `sculk_replaceable`) : les pierres et les terres du monde.
pub fn replaceable(b: B) -> bool {
    use crate::blocks::*;
    use crate::ishi::{block as fam, AKASAGAN, ANZAN, HOKAI, KURO, MIKAGE, OYA, SAGAN, SENRYOKU};
    matches!(b, STONE | SLATE | ABYSS_ROCK | BASALT | GRAVEL | SAND | AKASUNA | DIRT | GRASS | MOSS | HAIGOKE | NE_TSUCHI | ARETSUCHI | KINSHI | DORO | NENDO | SOUL_SAND | SUYAKI)
        || [MIKAGE, SENRYOKU, ANZAN, OYA, HOKAI, SAGAN, AKASAGAN, KURO].iter().any(|f| fam(*f) == b)
        || b == crate::shonyu::SHONYU
        || crate::dyes::terracotta_color(b).is_some()
}

/// La perte d'une charge qui s'use loin de la haha-goke (SculkBlock.getDecayPenalty) : d'autant plus forte qu'elle
/// est loin, une au moins.
pub fn penalty(dist: f64, charge: i32) -> i32 {
    let f = (dist - NO_GROWTH).powi(2);
    let j = (24.0 - NO_GROWTH).powi(2);
    let g = (f / j).min(1.0);
    ((charge as f64 * g * 0.5) as i32).max(1)
}

/// Les dix-huit cases ou une charge peut sauter : les voisines par une face ou une arete, pas par un coin.
pub fn moves() -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in -1..=1i32 {
        for y in -1..=1i32 {
            for z in -1..=1i32 {
                let n = x.abs() + y.abs() + z.abs();
                if n == 1 || n == 2 {
                    out.push([x, y, z]);
                }
            }
        }
    }
    out
}

/// Une case ou la charge vit : la sasayaki-goke ou ses veines.
pub fn carries(b: B) -> bool {
    b == crate::sasayaki::GOKE || b == SUJI
}

/// Ce qu'une haha-goke fait d'une mort a `xp` points : les charges a lancer (mille au plus chacune).
pub fn charges(pos: [i32; 3], xp: u32) -> Vec<Cursor> {
    let mut out = Vec::new();
    let mut left = xp as i32;
    while left > 0 {
        let c = left.min(MAX_CHARGE);
        out.push(Cursor::new(pos, c));
        left -= c;
    }
    out
}

/// Peut-on poser une veine sur la face `d` de la case `p` : le voisin y est plein, et ce n'est pas de la mousse
/// (les veines ne courent pas sur les flancs de la sasayaki-goke).
pub fn vein_face(get: impl Fn([i32; 3]) -> (B, u8), p: [i32; 3], d: [i32; 3]) -> bool {
    let n = get(crate::signal::add(p, d));
    n.0 != crate::sasayaki::GOKE && blocks::opaque(n.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15h : les dix-huit pas, les charges d'une mort, l'usure, ce que la mousse gagne ; la veine ; la recette du
    /// mimi-goke accorde.
    #[test]
    fn the_goke_spreads_by_charges() {
        assert_eq!(moves().len(), 18);
        assert!(!moves().contains(&[1, 1, 1]));
        assert_eq!(charges([0, 0, 0], 2500).iter().map(|c| c.charge).collect::<Vec<_>>(), vec![1000, 1000, 500]);
        assert!(charges([0, 0, 0], 0).is_empty());
        assert_eq!(penalty(4.0, 100), 1);
        assert_eq!(penalty(24.0, 100), 50);
        assert!(replaceable(blocks::STONE) && replaceable(blocks::DIRT) && replaceable(crate::ishi::block(crate::ishi::HOKAI)));
        assert!(!replaceable(blocks::PLANKS) && !replaceable(blocks::COBBLE) && !replaceable(crate::sasayaki::GOKE));
        let get = |q: [i32; 3]| if q[1] < 0 { (blocks::STONE, 0) } else if q[0] > 0 { (crate::sasayaki::GOKE, 0) } else { (blocks::AIR, 0) };
        assert!(vein_face(get, [0, 0, 0], [0, -1, 0]));
        assert!(!vein_face(get, [0, 0, 0], [1, 0, 0]), "pas sur le flanc de la mousse");
        assert!(!vein_face(get, [0, 0, 0], [0, 1, 0]));
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(SUJI as Id), "Sasayaki-suji");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (s, m) = (it::SUISHO, crate::sasayaki::MIMI as Id);
        assert_eq!(crate::craft::result(&grid([0, s, 0, s, m, s, 0, 0, 0])).map(|s| s.id), Some(crate::sasayaki::MIMI_CHOSEI as Id));
        let mut rng = crate::util::Rng::new(1);
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        let m2 = crate::hotaru::DOWN | crate::hotaru::bit([1, 0, 0]);
        assert!(it::drops_by(SUJI, m2, &mut rng, crate::ench::Ench::NONE, None).is_empty());
        assert_eq!(it::drops_by(SUJI, m2, &mut rng, silk, None), vec![Stack::new(SUJI as Id, 2)]);
    }
}
