//! Le bonsho, la cloche du village (BellBlock et BellBlockEntity de Minecraft 26.3 ; D11c, puis D16f) :
//! - posee sur un sol, elle a deux montants et une traverse ; sous un plafond, elle y pend par une tige ; contre un
//!   mur, une potence la porte ; entre deux murs, une barre les relie (BellAttachType) ;
//! - sur un sol ou sous un plafond, elle regarde comme celui qui la pose ; contre un mur, elle regarde le mur ;
//!   entre deux murs si l'autre cote est plein aussi ; elle tombe si elle perd son appui ; entre deux murs, elle
//!   reste accrochee a celui qui demeure (et inversement, un mur qui vient en face la fait tenir aux deux) ;
//! - un clic droit la fait sonner, s'il touche son flanc sous ses trois derniers seiziemes : de face ou de dos
//!   sur un sol, de cote contre un ou deux murs, de tout cote sous un plafond (BellBlock.isProperHit) ; une fleche
//!   aussi ; ou le signal qui arrive ;
//! - elle se balance cinquante ticks dans le sens du coup ; un nouveau coup la relance ;
//! - les villageois a 32 blocs courent se cacher a leur futon ; ils s'y retrouvent l'apres-midi.
//!
//! Meta : bits 0 et 1, son sens (`DIRS4`) ; bit 2, le signal (deja sonne) ; bits 3 et 4, son accroche.
use crate::copper::facing;
use crate::signal::{neg, DIRS4};

/// Le bonsho, ou la cloche d'un autre pays : memes accroches, meme son de rassemblement.
#[inline]
pub fn est(b: crate::blocks::B) -> bool {
    matches!(b, crate::blocks::BONSHO | crate::apport::CLOCHE)
}

/// Les boites en seiziemes, pour une cloche tournee vers le nord-sud (`m & 3` = 2) : montants, traverse, cloche, levre.
pub const POSTS: [[f32; 6]; 2] = [[0.0, 0.0, 6.0, 2.0, 16.0, 10.0], [14.0, 0.0, 6.0, 16.0, 16.0, 10.0]];
pub const BEAM: [f32; 6] = [2.0, 13.0, 7.0, 14.0, 15.0, 9.0];
pub const BELL: [f32; 6] = [5.0, 6.0, 5.0, 11.0, 13.0, 11.0];
pub const LIP: [f32; 6] = [4.0, 4.0, 4.0, 12.0, 6.0, 12.0];
/// Ce qui arrete et ce qu'on vise, posee au sol : la largeur des montants, sur huit seiziemes d'epaisseur.
pub const HULL: [f32; 6] = [0.0, 0.0, 4.0, 16.0, 16.0, 12.0];

/// Les villageois qui l'entendent : a 32 blocs.
pub const HEARING: f64 = 32.0;

/// Ses accroches (bits 3 et 4 de la meta).
pub const FLOOR: u8 = 0;
pub const CEILING: u8 = 1;
pub const SINGLE_WALL: u8 = 2;
pub const DOUBLE_WALL: u8 = 3;

/// Le balancement : cinquante ticks.
pub const SWING_TICKS: f32 = 50.0;

/// Son accroche.
pub fn attach(m: u8) -> u8 {
    (m >> 3) & 3
}

/// Son sens.
pub fn face(m: u8) -> [i32; 3] {
    DIRS4[(m & 3) as usize]
}

/// La meta d'une cloche tournee vers `d`, accrochee ainsi.
pub fn meta(d: [i32; 3], attach: u8) -> u8 {
    DIRS4.iter().position(|q| *q == d).unwrap_or(2) as u8 | (attach & 3) << 3
}

/// Une boite en seiziemes, tournee selon la cloche.
pub fn turned(b: [f32; 6], m: u8) -> [f32; 6] {
    facing(b.map(|v| v / 16.0), m & 3)
}

/// La boite en seiziemes de ce qui la porte, sans les montants (pour une cloche tournee vers +z) : la tige du
/// plafond, la potence vers le mur (+z), la barre d'un mur a l'autre.
fn bar(attach: u8) -> [f32; 6] {
    match attach {
        CEILING => [7.0, 13.0, 7.0, 9.0, 16.0, 9.0],
        SINGLE_WALL => [7.0, 13.0, 3.0, 9.0, 15.0, 16.0],
        _ => [7.0, 13.0, 0.0, 9.0, 15.0, 16.0],
    }
}

/// Le bois qui la porte (en blocs) : montants et traverse au sol, sinon sa tige, sa potence ou sa barre.
pub fn frame(m: u8) -> Vec<[f32; 6]> {
    match attach(m) {
        FLOOR => vec![turned(POSTS[0], m), turned(POSTS[1], m), turned(BEAM, m)],
        a => vec![turned(bar(a), m)],
    }
}

/// La cloche et sa levre (en blocs), immobiles.
pub fn bell() -> [[f32; 6]; 2] {
    [BELL.map(|v| v / 16.0), LIP.map(|v| v / 16.0)]
}

/// Le volume qui arrete et que l'on vise.
pub fn hull(m: u8) -> Vec<[f32; 6]> {
    match attach(m) {
        FLOOR => vec![turned(HULL, m)],
        a => {
            let mut v = bell().to_vec();
            v.push(turned(bar(a), m));
            v
        }
    }
}

/// Le cote d'ou elle tient : dessous, dessus, le mur qu'elle regarde ; entre deux murs, les deux.
pub fn supports(m: u8) -> Vec<[i32; 3]> {
    match attach(m) {
        FLOOR => vec![[0, -1, 0]],
        CEILING => vec![[0, 1, 0]],
        SINGLE_WALL => vec![face(m)],
        _ => vec![face(m), neg(face(m))],
    }
}

/// La pose (BellBlock.getStateForPlacement) contre la face `normal` (hors du bloc vise), par qui regarde vers
/// `look` (horizontalement) ; `sturdy(d)` : le voisin dans le sens `d` offre une face pleine. Rien si elle ne tient
/// pas.
pub fn placement(normal: [i32; 3], look: [i32; 3], sturdy: impl Fn([i32; 3]) -> bool) -> Option<u8> {
    let ok = |m: u8| supports(m).iter().all(|d| sturdy(*d));
    if normal[1] != 0 {
        let m = meta(look, if normal[1] < 0 { CEILING } else { FLOOR });
        return ok(m).then_some(m);
    }
    let d = neg(normal);
    let m = meta(d, if sturdy(d) && sturdy(normal) { DOUBLE_WALL } else { SINGLE_WALL });
    if ok(m) {
        return Some(m);
    }
    let m = meta(d, if sturdy([0, -1, 0]) { FLOOR } else { CEILING });
    ok(m).then_some(m)
}

/// Ce que devient une cloche dont un voisin change (BellBlock.updateShape) : la meme, une autre accroche, ou rien
/// (elle tombe).
pub fn update(m: u8, sturdy: impl Fn([i32; 3]) -> bool) -> Option<u8> {
    let keep = m & 4;
    match attach(m) {
        DOUBLE_WALL => match (sturdy(face(m)), sturdy(neg(face(m)))) {
            (true, true) => Some(m),
            (true, false) => Some(meta(face(m), SINGLE_WALL) | keep),
            (false, true) => Some(meta(neg(face(m)), SINGLE_WALL) | keep),
            _ => None,
        },
        SINGLE_WALL if sturdy(face(m)) && sturdy(neg(face(m))) => Some(meta(face(m), DOUBLE_WALL) | keep),
        _ => supports(m).iter().all(|d| sturdy(*d)).then_some(m),
    }
}

/// Le coup touche-t-il la cloche la ou elle sonne : la face `normal` (hors de la case), a la hauteur `y` (0 a 1)
/// dans la case (BellBlock.isProperHit).
pub fn proper_hit(m: u8, normal: [i32; 3], y: f64) -> bool {
    if normal[1] != 0 || y > 0.8124 {
        return false;
    }
    let along = (normal[0] != 0) == (face(m)[0] != 0);
    match attach(m) {
        FLOOR => along,
        CEILING => true,
        _ => !along,
    }
}

/// L'angle du balancement (en radians) `t` ticks apres le coup (BellRenderer).
pub fn swing(t: f32) -> f32 {
    if !(0.0..SWING_TICKS).contains(&t) {
        return 0.0;
    }
    (t / std::f32::consts::PI).sin() / (4.0 + t / 3.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_turns_with_the_bell() {
        // Vers l'est, les montants passent du cote nord et sud.
        let a = turned(POSTS[0], 2);
        let b = turned(POSTS[0], 1);
        assert!(a[0] < 0.2 && a[2] > 0.3);
        assert!(b[2] < 0.2 || b[5] > 0.8);
        assert_eq!(hull(0)[0][1], 0.0);
    }

    /// D16f : les quatre accroches a la pose ; le mur qui s'en va ou qui vient ; ou le coup la fait sonner ; le
    /// balancement.
    #[test]
    fn the_bell_hangs_four_ways() {
        let all = |_: [i32; 3]| true;
        let none = |_: [i32; 3]| false;
        // Sur un sol, sous un plafond : le sens du regard.
        assert_eq!(placement([0, 1, 0], [1, 0, 0], all), Some(meta([1, 0, 0], FLOOR)));
        assert_eq!(placement([0, -1, 0], [0, 0, -1], all), Some(meta([0, 0, -1], CEILING)));
        assert_eq!(placement([0, 1, 0], [1, 0, 0], none), None);
        // Contre un mur a l'est (on vise sa face ouest, normal -x) : elle regarde le mur ; entre deux murs si
        // l'ouest est plein aussi.
        let east = |d: [i32; 3]| d == [1, 0, 0];
        assert_eq!(placement([-1, 0, 0], [1, 0, 0], east), Some(meta([1, 0, 0], SINGLE_WALL)));
        let both = |d: [i32; 3]| d[1] == 0 && d[2] == 0;
        assert_eq!(placement([-1, 0, 0], [1, 0, 0], both), Some(meta([1, 0, 0], DOUBLE_WALL)));
        assert_eq!(supports(meta([1, 0, 0], DOUBLE_WALL)).len(), 2);
        // Entre deux murs, le mur est part : accrochee a l'ouest ; il revient : aux deux ; plus rien : elle tombe.
        let m = meta([1, 0, 0], DOUBLE_WALL) | 4;
        let west = |d: [i32; 3]| d == [-1, 0, 0];
        assert_eq!(update(m, west), Some(meta([-1, 0, 0], SINGLE_WALL) | 4));
        assert_eq!(update(meta([-1, 0, 0], SINGLE_WALL), both), Some(meta([-1, 0, 0], DOUBLE_WALL)));
        assert_eq!(update(meta([1, 0, 0], SINGLE_WALL), none), None);
        assert_eq!(update(meta([1, 0, 0], FLOOR), |d| d == [0, -1, 0]), Some(meta([1, 0, 0], FLOOR)));
        // Le coup : au sol, de face ou de dos, pas de cote, pas dessus, pas trop haut.
        let floor = meta([0, 0, 1], FLOOR);
        assert!(proper_hit(floor, [0, 0, -1], 0.5) && proper_hit(floor, [0, 0, 1], 0.5));
        assert!(!proper_hit(floor, [1, 0, 0], 0.5) && !proper_hit(floor, [0, 1, 0], 0.5) && !proper_hit(floor, [0, 0, 1], 0.9));
        let wall = meta([0, 0, 1], SINGLE_WALL);
        assert!(proper_hit(wall, [1, 0, 0], 0.4) && !proper_hit(wall, [0, 0, -1], 0.4));
        assert!(proper_hit(meta([0, 0, 1], CEILING), [-1, 0, 0], 0.3));
        // Le balancement s'eteint en cinquante ticks.
        assert_eq!(swing(0.0), 0.0);
        assert!(swing(5.0) > 0.0 && swing(5.0) < 0.3);
        assert_eq!(swing(50.0), 0.0);
        // Ce qui la porte : montants et traverse au sol, une seule piece sinon.
        assert_eq!(frame(floor).len(), 3);
        assert_eq!(frame(meta([0, 0, 1], CEILING)).len(), 1);
        let bar = frame(meta([0, 0, 1], SINGLE_WALL))[0];
        assert!(bar[5] == 1.0 && bar[2] > 0.1, "la potence va jusqu'au mur");
    }
}
