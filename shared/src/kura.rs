//! Le rangement (les coffres de Minecraft 26.3 : ChestBlock, ChestType, DoubleBlockCombiner, BarrelBlock) :
//! - le **tansu** regarde qui le pose ; deux tansu cote a cote, tournes du meme cote, font un **tansu double** de
//!   cinquante-quatre cases (le tansu a clochette avec le tansu a clochette, le tansu d'akagane avec son pareil) :
//!   pose a cote d'un tansu seul tourne comme lui, a sa gauche ou a sa droite, le nouveau s'y joint ; accroupi, il
//!   reste seul, sauf si l'on vise le flanc d'un tansu seul : il s'y joint alors en prenant son sens ;
//! - les deux moities gardent chacune leurs vingt-sept cases ; ouvert, le tansu double montre d'abord celles de la
//!   moitie de gauche (vue de face : c'est sa droite a lui, RIGHT), puis celles de la moitie de droite ;
//! - le **taru** (le tonneau) : vingt-sept cases, tourne vers les six cotes, il s'ouvre meme sous un bloc et montre
//!   son couvercle ouvert tant que quelqu'un y regarde.
use crate::blocks::B;
use crate::signal::{add, P3, DIRS4};

/// Les moities sont nommees comme le tansu les voit, tourne vers le joueur : LEFT est a droite de qui le regarde.
/// Le sens et la moitie d'un tansu, dans les bits 4 a 7 de sa meta (les bits 0 a 3 du tansu a clochette comptent
/// ceux qui le regardent) : bits 4-5, l'indice de `DIRS4` vers lequel il regarde ; bits 6-7, sa moitie.
pub const SINGLE: u8 = 0;
pub const LEFT: u8 = 1;
pub const RIGHT: u8 = 2;

pub fn facing(m: u8) -> usize {
    ((m >> 4) & 3) as usize
}

pub fn half(m: u8) -> u8 {
    (m >> 6) & 3
}

pub fn meta(facing: usize, half: u8) -> u8 {
    ((facing as u8) & 3) << 4 | (half & 3) << 6
}

/// La meta `m` avec ce sens et cette moitie, ses bits 0 a 3 gardes.
pub fn with(m: u8, facing: usize, half: u8) -> u8 {
    (m & 15) | meta(facing, half)
}

/// Un quart de tour, vu d'en haut, dans le sens des aiguilles d'une montre (nord, est, sud, ouest) ; et l'inverse.
pub fn cw(d: usize) -> usize {
    [2, 3, 1, 0][d & 3]
}

pub fn ccw(d: usize) -> usize {
    [3, 2, 0, 1][d & 3]
}

pub fn opposite(d: usize) -> usize {
    d ^ 1
}

/// Ou est l'autre moitie (ChestBlock.getConnectedDirection) : a droite du regard pour la moitie de gauche, a gauche
/// pour celle de droite.
pub fn connected(m: u8) -> Option<usize> {
    match half(m) {
        LEFT => Some(cw(facing(m))),
        RIGHT => Some(ccw(facing(m))),
        _ => None,
    }
}

pub type Get<'a> = &'a dyn Fn(P3) -> (B, u8);

/// La meta d'un tansu `b` pose en `at` (ChestBlock.getStateForPlacement) : `facing`, le sens vers le joueur ;
/// `normal`, la face visee du bloc contre lequel on le pose ; `sneaking`, accroupi.
pub fn placement(b: B, at: P3, facing: usize, normal: P3, sneaking: bool, get: Get) -> u8 {
    // Le sens d'un tansu seul de la meme sorte vers `d`, s'il y en a un.
    let partner = |d: usize| {
        let (nb, nm) = get(add(at, DIRS4[d]));
        (nb == b && half(nm) == SINGLE).then_some(facing_of(nm))
    };
    let (mut f, mut h) = (facing, SINGLE);
    if normal[1] == 0 && sneaking && normal != [0, 0, 0] {
        let toward = DIRS4.iter().position(|v| *v == [-normal[0], 0, -normal[2]]).unwrap_or(0);
        if let Some(d) = partner(toward) {
            if d >> 1 != toward >> 1 {
                f = d;
                h = if ccw(d) == toward { RIGHT } else { LEFT };
            }
        }
    }
    if h == SINGLE && !sneaking {
        if partner(cw(f)) == Some(f) {
            h = LEFT;
        } else if partner(ccw(f)) == Some(f) {
            h = RIGHT;
        }
    }
    meta(f, h)
}

fn facing_of(m: u8) -> usize {
    facing(m)
}

/// La moitie d'un tansu `b` en `at` quand ses voisins changent (ChestBlock.updateShape) : il garde l'autre moitie
/// tant qu'elle est la (ou qu'un tansu seul tourne comme lui l'attend) ; il se joint a un tansu qui le designe ;
/// sinon il redevient seul.
pub fn update(b: B, m: u8, at: P3, get: Get) -> u8 {
    let f = facing(m);
    if let Some(d) = connected(m) {
        let (nb, nm) = get(add(at, DIRS4[d]));
        if nb == b && facing(nm) == f && (connected(nm) == Some(opposite(d)) || half(nm) == SINGLE) {
            return m;
        }
    }
    for d in 0..4 {
        let (nb, nm) = get(add(at, DIRS4[d]));
        if nb == b && facing(nm) == f && connected(nm) == Some(opposite(d)) {
            let other = if half(nm) == LEFT { RIGHT } else { LEFT };
            return with(m, f, other);
        }
    }
    with(m, f, SINGLE)
}

/// Les cases d'un tansu en `at`, dans l'ordre ou il les montre : sa moitie RIGHT (a gauche, vue de face) puis sa
/// moitie LEFT s'il est double (l'autre moitie le designant), lui seul sinon.
pub fn parts(b: B, m: u8, at: P3, get: Get) -> Vec<P3> {
    if let Some(d) = connected(m) {
        let q = add(at, DIRS4[d]);
        let (nb, nm) = get(q);
        if nb == b && connected(nm) == Some(opposite(d)) {
            return if half(m) == RIGHT { vec![at, q] } else { vec![q, at] };
        }
    }
    vec![at]
}

/// Le taru : bits 0-2, la face (0 a 5, celles de `blocks::tile`) vers laquelle il regarde ; bit 3, ouvert.
pub const OPEN: u8 = 8;

pub fn barrel_face(m: u8) -> usize {
    ((m & 7) as usize).min(5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{AIR, CHEST, TRAPPED_CHEST};
    use std::collections::HashMap;

    #[test]
    fn chests_join_side_by_side_facing_alike() {
        // Quart de tour : nord (-z, 3) -> est (+x, 0) -> sud (+z, 2) -> ouest (-x, 1).
        assert_eq!((cw(3), cw(0), cw(2), cw(1)), (0, 2, 1, 3));
        assert!((0..4).all(|d| ccw(cw(d)) == d));
        let mut w: HashMap<P3, (B, u8)> = HashMap::new();
        // Un tansu tourne vers le sud (+z) en (0, 0, 0) ; un second pose a l'ouest (a gauche de qui le regarde
        // depuis le sud) s'y joint : c'est la moitie RIGHT, la droite du tansu.
        w.insert([0, 0, 0], (CHEST, meta(2, SINGLE)));
        let get = |w: &HashMap<P3, (B, u8)>, q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
        let at = add([0, 0, 0], DIRS4[cw(2)]);
        let m = placement(CHEST, at, 2, [0, 1, 0], false, &|q| get(&w, q));
        assert_eq!((facing(m), half(m)), (2, RIGHT));
        w.insert(at, (CHEST, m));
        // Le premier suit (updateShape) et devient la moitie LEFT ; l'ordre des cases : RIGHT puis LEFT.
        let first = update(CHEST, meta(2, SINGLE), [0, 0, 0], &|q| get(&w, q));
        assert_eq!(half(first), LEFT);
        w.insert([0, 0, 0], (CHEST, first));
        assert_eq!(update(CHEST, m, at, &|q| get(&w, q)), m);
        assert_eq!(parts(CHEST, first, [0, 0, 0], &|q| get(&w, q)), vec![at, [0, 0, 0]]);
        assert_eq!(parts(CHEST, m, at, &|q| get(&w, q)), vec![at, [0, 0, 0]]);
        // Un troisieme a cote ne s'y joint pas ; un tansu a clochette non plus ; accroupi, il reste seul.
        let third = add(at, DIRS4[cw(2)]);
        assert_eq!(half(placement(CHEST, third, 2, [0, 1, 0], false, &|q| get(&w, q))), SINGLE);
        assert_eq!(half(placement(TRAPPED_CHEST, [1, 0, 0], 2, [0, 1, 0], false, &|q| get(&w, q))), SINGLE);
        // L'autre moitie partie, il redevient seul.
        w.remove(&at);
        assert_eq!(half(update(CHEST, first, [0, 0, 0], &|q| get(&w, q))), SINGLE);
        // Accroupi, en visant le flanc d'un tansu seul (tourne au sud), on s'y joint en prenant son sens.
        let mut w2: HashMap<P3, (B, u8)> = HashMap::new();
        w2.insert([0, 0, 0], (CHEST, meta(2, SINGLE)));
        let m2 = placement(CHEST, [1, 0, 0], 3, [1, 0, 0], true, &|q| get(&w2, q));
        assert_eq!(facing(m2), 2);
        assert_ne!(half(m2), SINGLE);
        assert_eq!(half(placement(CHEST, [1, 0, 0], 3, [0, 1, 0], true, &|q| get(&w2, q))), SINGLE);
        // Les bits du tansu a clochette (ceux qui le regardent) restent.
        assert_eq!(with(5, 1, LEFT) & 15, 5);
    }
}
