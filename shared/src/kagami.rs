//! Le kagami-mochi, le gateau de riz du Nouvel An, et le kagami-mochi a la bougie (CakeBlock, CandleCakeBlock et la
//! recette du gateau de Minecraft 26.3) :
//! - trois seaux de lait, deux de kuromitsu, un oeuf et trois de ble sur l'etabli ; les seaux vides restent dans la
//!   grille ; il ne s'empile pas ;
//! - il se pose sur un bloc massif, et tombe en miettes (sans rien laisser) quand ce bloc s'en va ; il se casse en un
//!   rien de temps et ne rend rien, entame ou non ;
//! - un clic droit, si l'on a faim (ou en creatif), en mange une part : deux de faim, quatre dixiemes de
//!   satiete ; il a sept parts, mangees du cote ouest, et disparait a la derniere ;
//! - une bougie rosoku (nue ou teinte) piquee sur un kagami-mochi entier en fait un kagami-mochi a la bougie ; le
//!   briquet, la boule de feu ou une fleche enflammee l'allument (trois de lumiere) ; la main vide sur la bougie
//!   allumee la mouche ; un autre clic droit en mange une part et la bougie tombe ; casse, il ne rend que sa
//!   bougie ;
//! - la balance onmyo lit deux fois les parts qui restent (14 entier), 14 a la bougie.
//!
//! Meta du kagami-mochi : les parts mangees, 0 a 6. Meta a la bougie : bit 2 (`CANDLE_LIT`), allumee ; bits 3 a 7, la
//! bougie (0 nue, 1 + couleur une teinte).
use crate::blocks::{t, Piece, B, CANDLE_LIT, ROSOKU};
use crate::items::Id;

/// Le kagami-mochi, apres la jarre haniwa ; a la bougie.
pub const KAGAMI: B = crate::haniwa::END;
pub const KAGAMI_ROSOKU: B = KAGAMI + 1;
/// Fin (exclue).
pub const END: B = KAGAMI + 2;

/// Ses sept parts.
pub const SLICES: u8 = 7;
/// Une part : deux de faim, quatre dixiemes de satiete (FoodData.eat(2, 0.1)).
pub const HUNGER: f64 = 2.0;
pub const SATURATION: f64 = 0.4;
/// La balance devant un kagami-mochi a la bougie (CakeBlock.FULL_CAKE_SIGNAL).
pub const FULL_SIGNAL: u8 = 14;
/// La lumiere de sa bougie allumee.
pub const LIGHT: u8 = 3;

pub fn is(b: B) -> bool {
    (KAGAMI..END).contains(&b)
}

/// Les parts deja mangees.
pub fn bites(m: u8) -> u8 {
    (m & 7).min(SLICES - 1)
}

/// La balance (CakeBlock.getOutputSignal) : deux par part qui reste.
pub fn comparator(b: B, m: u8) -> u8 {
    if b == KAGAMI_ROSOKU {
        FULL_SIGNAL
    } else {
        (SLICES - bites(m)) * 2
    }
}

/// La bougie qu'il porte : nue ou teinte.
pub fn candle(m: u8) -> B {
    match m >> 3 {
        0 => ROSOKU,
        k => crate::dyes::candle(k - 1),
    }
}

/// La meta du kagami-mochi portant cette bougie (eteinte), s'il en est une.
pub fn with_candle(c: Id) -> Option<u8> {
    let b = c as B;
    if b == ROSOKU {
        Some(0)
    } else {
        crate::dyes::candle_color(b).map(|k| (k + 1) << 3)
    }
}

pub fn lit(m: u8) -> bool {
    m & CANDLE_LIT != 0
}

/// La lumiere qu'il donne.
pub fn emit(b: B, m: u8) -> u8 {
    if b == KAGAMI_ROSOKU && lit(m) {
        LIGHT
    } else {
        0
    }
}

/// Ce qu'il laisse, casse : rien ; a la bougie, sa bougie.
pub fn drops(b: B, m: u8) -> Option<Id> {
    (b == KAGAMI_ROSOKU).then(|| candle(m) as Id)
}

/// Le mochi entame, en seiziemes (CakeBlock.SHAPE_BY_BITE) ; la bougie plantee au milieu (CandleCakeBlock).
pub fn cake_box(m: u8) -> [f32; 6] {
    [1.0 + 2.0 * bites(m) as f32, 0.0, 1.0, 15.0, 8.0, 15.0]
}
pub const CANDLE_BOX: [f32; 6] = [7.0, 8.0, 7.0, 9.0, 14.0, 9.0];

/// Ce qui arrete et ce qu'on vise.
pub fn hull(b: B, m: u8) -> Vec<[f32; 6]> {
    let s = |v: [f32; 6]| v.map(|k| k / 16.0);
    if b == KAGAMI_ROSOKU {
        vec![s(cake_box(0)), s(CANDLE_BOX)]
    } else {
        vec![s(cake_box(m))]
    }
}

/// Le coup porte vise-t-il la bougie (CandleCakeBlock.candleHit : au-dessus de la moitie du bloc) ?
pub fn candle_hit(hit_y: f64) -> bool {
    hit_y > 0.5
}

/// Les pieces : le mochi (son flanc, son dessus, sa coupe a l'ouest une fois entame, son dessous) ; la bougie, sa
/// meche ou sa flamme.
pub fn parts(b: B, m: u8) -> Vec<Piece> {
    let s = |v: [f32; 6]| v.map(|k| k / 16.0);
    let (side, top, inner, bottom) = (t::KAGAMI, t::KAGAMI + 1, t::KAGAMI + 2, t::KAGAMI + 3);
    let m_cake = if b == KAGAMI_ROSOKU { 0 } else { m };
    let west = if bites(m_cake) > 0 { inner } else { side };
    let mut v = vec![(s(cake_box(m_cake)), [side, west, top, bottom, side, side], false)];
    if b == KAGAMI_ROSOKU {
        let c = candle(m);
        let wax = [crate::blocks::tile(c, 0, 0); 6];
        v.push((s([7.0, 8.0, 7.0, 9.0, 14.0, 9.0]), wax, false));
        let wick = [if lit(m) { t::CANDLE_FLAME } else { t::CANDLE_WICK }; 6];
        let (side, h) = if lit(m) { (1.5, 4.0) } else { (0.5, 1.0) };
        v.push((s([8.0 - side, 14.0, 8.0 - side, 8.0 + side, 14.0 + h, 8.0 + side]), wick, true));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self as it, Stack};

    /// D16k : la recette, ses parts, la balance, la bougie, ce qu'il laisse.
    #[test]
    fn the_kagami_mochi_has_seven_slices() {
        let g = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (m, s, e, w) = (it::MILK_BUCKET, it::KUROMITSU, it::EGG, it::WHEAT_ITEM);
        let out = crate::craft::result(&g([m, m, m, s, e, s, w, w, w])).unwrap();
        assert_eq!((out.id, out.n), (KAGAMI as Id, 1));
        assert_eq!(crate::craft::remainder(m), Some(it::BUCKET));
        assert_eq!(it::max_stack(KAGAMI as Id), 1);
        assert_eq!(it::place_block(KAGAMI as Id), Some(KAGAMI));
        assert_eq!(it::place_block(KAGAMI_ROSOKU as Id), None);
        assert_eq!(it::name(KAGAMI as Id), "Kagami-mochi");
        // Les parts : 14 entier, 2 a la derniere ; la boite raccourcit a l'ouest.
        assert_eq!((comparator(KAGAMI, 0), comparator(KAGAMI, 6), comparator(KAGAMI_ROSOKU, 0)), (14, 2, 14));
        assert_eq!(cake_box(3)[0], 7.0);
        // La bougie : nue, teinte ; allumee, elle eclaire de trois.
        let blue = crate::dyes::candle(11);
        assert_eq!(candle(with_candle(blue as Id).unwrap()), blue);
        assert_eq!(candle(with_candle(ROSOKU as Id).unwrap()), ROSOKU);
        assert_eq!(with_candle(it::STICK), None);
        let lit_m = with_candle(blue as Id).unwrap() | CANDLE_LIT;
        assert_eq!((crate::blocks::emit(KAGAMI_ROSOKU, lit_m), crate::blocks::emit(KAGAMI_ROSOKU, lit_m & !CANDLE_LIT)), (3, 0));
        assert_eq!(drops(KAGAMI_ROSOKU, lit_m), Some(blue as Id));
        assert_eq!(drops(KAGAMI, 2), None);
        // Il veut un bloc massif dessous.
        assert!(it::needs_support(KAGAMI) && it::needs_support(KAGAMI_ROSOKU));
        assert!(it::support_ok_at(KAGAMI, crate::blocks::STONE, 0) && !it::support_ok_at(KAGAMI, crate::blocks::AIR, 0));
        assert_eq!(hull(KAGAMI_ROSOKU, lit_m).len(), 2);
    }
}
