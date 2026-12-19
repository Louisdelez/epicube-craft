//! Le saru-no-koshikake (le « tabouret du singe », un polypore ; le champignon en console de Minecraft 26.3 :
//! shelf_mushroom) :
//! - il se colle au flanc de toute face pleine, sans demander de lumiere, et tombe quand elle s'en va ; l'eau qui
//!   coule et le poussoir l'emportent ;
//! - petit ou grand ; il ne pousse pas de lui-meme, la poudre d'os fait grandir le petit ;
//! - il se rend lui-meme, deux fois une fois grand ;
//! - qui tombe dessus rebondit des trois quarts de sa vitesse et ne compte que la moitie de sa chute, comme sur un
//!   futon ;
//! - le monde en accroche aux troncs des kaede de l'erabliere (les peupliers de la foret tachetee), et aux kaede
//!   qu'on fait pousser. Avant la generation 4 : un arbre sur trois, sur les quatre buches du bas, une face libre
//!   sur six, un grand sur trois ; en generation 4 (G82), la regle de ShelfMushroomDecorator (`shelves_mc`), et
//!   les peupliers couches en portent aussi.
use crate::blocks::{Box6, B};
use crate::signal::{add, Get, P3, DIRS4};
use crate::util::Rng;

/// Meta : bits 0-1, le cote de son appui (l'indice de `signal::DIRS4` vers lui) ; bit 2, grand.
pub const BIG: u8 = 4;

pub fn meta(dir: u8, big: bool) -> u8 {
    (dir & 3) | if big { BIG } else { 0 }
}

pub fn dir(m: u8) -> u8 {
    m & 3
}

pub fn big(m: u8) -> bool {
    m & BIG != 0
}

/// Ce qu'il rend : lui-meme, deux fois une fois grand.
pub fn count(m: u8) -> i32 {
    if big(m) {
        2
    } else {
        1
    }
}

/// Le voisin vers `DIRS4[d]` le porte-t-il : sa face tournee vers lui est-elle pleine ?
pub fn holds(get: Get, p: P3, d: u8) -> bool {
    let v = DIRS4[(d & 3) as usize];
    crate::tsuta::acceptable(get, add(p, v), v)
}

/// Ses boites, en blocs, collees a l'appui : le petit, une console de dix seiziemes de large qui avance de six ; le
/// grand, une console de quatorze qui avance de dix, et un second chapeau plus petit au-dessus. On tient dessus.
pub fn boxes(m: u8) -> Vec<Box6> {
    let raw: &[[f32; 6]] = if big(m) { &[[1.0, 7.0, 6.0, 15.0, 10.0, 16.0], [4.0, 12.0, 10.0, 12.0, 14.0, 16.0]] } else { &[[3.0, 8.0, 10.0, 13.0, 10.0, 16.0]] };
    raw.iter().map(|b| crate::copper::facing(b.map(|v| v / 16.0), dir(m))).collect()
}

/// Les consoles d'un kaede (`kind`) aux buches `logs`, la plus basse au pied ; `air(q)` dit si la case est libre.
pub fn shelves(kind: crate::trees::Forme, logs: &[P3], rng: &mut Rng, air: &dyn Fn(P3) -> bool) -> Vec<(P3, u8)> {
    use crate::trees::{KAEDE, KAEDE_GOLD, KAEDE_ORANGE};
    if !matches!(kind, KAEDE | KAEDE_ORANGE | KAEDE_GOLD) || rng.f() >= 1.0 / 3.0 {
        return vec![];
    }
    let Some(low) = logs.iter().map(|l| l[1]).min() else { return vec![] };
    let mut out = Vec::new();
    for p in logs.iter().filter(|l| l[1] - low <= 3) {
        for (k, d) in DIRS4.iter().enumerate() {
            if rng.f() >= 1.0 / 6.0 {
                continue;
            }
            let q = add(*p, *d);
            if !logs.contains(&q) && air(q) && !out.iter().any(|(o, _)| *o == q) {
                // Il regarde le tronc : le cote oppose a `d`.
                out.push((q, meta((k ^ 1) as u8, rng.range(0, 3) == 0)));
            }
        }
    }
    out
}

/// G82 : les consoles d'un peuplier de la generation 4 (ShelfMushroomDecorator de Minecraft, 0,4 par arbre) : deux
/// directions voisines tirees au hasard ; sur chaque buche de la premiere a la quatrieme au-dessus du pied, chacune
/// a une chance sur quatre, et la premiere qui prend suffit ; jamais sur une autre console ; petit ou grand a
/// parts egales.
pub fn shelves_mc(kind: crate::trees::Forme, logs: &[P3], rng: &mut Rng, air: &dyn Fn(P3) -> bool) -> Vec<(P3, u8)> {
    use crate::trees::{KAEDE, KAEDE_GOLD, KAEDE_ORANGE};
    if !matches!(kind, KAEDE | KAEDE_ORANGE | KAEDE_GOLD) || rng.f() >= 0.4 {
        return vec![];
    }
    let Some(low) = logs.iter().map(|l| l[1]).min() else { return vec![] };
    // Le nord, l'est, le sud, l'ouest (le sens des aiguilles d'une montre), en indices de `DIRS4`.
    const CLOCKWISE: [usize; 4] = [3, 0, 2, 1];
    let first = rng.range(0, 4) as usize;
    let dirs = [CLOCKWISE[first], CLOCKWISE[(first + 1) % 4]];
    let mut sorted: Vec<P3> = logs.to_vec();
    sorted.sort_by_key(|l| l[1]);
    let mut out: Vec<(P3, u8)> = Vec::new();
    for p in sorted.iter().filter(|l| (1..=4).contains(&(l[1] - low))) {
        for &k in &dirs {
            if rng.f() > 0.25 {
                continue;
            }
            let q = add(*p, DIRS4[k]);
            let below = [q[0], q[1] - 1, q[2]];
            if !logs.contains(&q) && air(q) && !out.iter().any(|(o, _)| *o == q || *o == below) {
                out.push((q, meta((k ^ 1) as u8, rng.range(0, 2) == 1)));
                break;
            }
        }
    }
    out
}

/// Ce que le serveur pose quand il se pose contre `target`, vu par la face `normal` : rien si ce n'est pas un flanc
/// plein.
pub fn placement(target: (B, u8), normal: P3) -> Option<u8> {
    if normal[1] != 0 || !crate::tsuta::full_face(target.0, target.1, normal) {
        return None;
    }
    Some(meta(crate::signal::index4([-normal[0] as f64, 0.0, -normal[2] as f64]), false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{AIR, STONE};

    #[test]
    fn shelves_cling_to_full_sides_and_grow_big() {
        let m = meta(2, true);
        assert_eq!((dir(m), big(m), count(m), count(meta(2, false))), (2, true, 2, 1));
        // Tourne vers +z : colle a z = 1, on tient dessus a 10/16.
        let b = boxes(meta(2, false));
        assert_eq!(b, vec![[3.0, 8.0, 10.0, 13.0, 10.0, 16.0].map(|v| v / 16.0)]);
        assert!(boxes(meta(0, true)).iter().all(|x| x[3] >= 0.99) && boxes(meta(0, true)).len() == 2);
        // Un mur de pierre en x = 1 : il tient contre lui, pas en l'air.
        let wall = |q: P3| if q[0] == 1 { (STONE, 0) } else { (AIR, 0) };
        assert!(holds(&wall, [0, 0, 0], 0) && !holds(&wall, [0, 0, 0], 1));
        // Pose contre le flanc du mur (vu par -x), tourne vers lui ; jamais sur le dessus.
        assert_eq!(placement((STONE, 0), [-1, 0, 0]), Some(meta(0, false)));
        assert_eq!(placement((STONE, 0), [0, 1, 0]), None);
        assert_eq!(placement((AIR, 0), [-1, 0, 0]), None);
    }

    #[test]
    fn kaede_trunks_bear_them_low() {
        use crate::trees::{KAEDE, SUGI};
        let logs: Vec<P3> = (0..8).map(|y| [0, y, 0]).collect();
        let (mut trees, mut n, mut bigs) = (0, 0, 0);
        for s in 0..600 {
            let out = shelves(KAEDE, &logs, &mut Rng::new(s), &|_| true);
            trees += !out.is_empty() as i32;
            for (q, m) in &out {
                n += 1;
                bigs += big(*m) as i32;
                // Sur les quatre buches du bas, a cote du tronc, tourne vers lui.
                assert!(q[1] <= 3 && q[0].abs() + q[2].abs() == 1);
                assert_eq!(add(*q, DIRS4[dir(*m) as usize]), [0, q[1], 0]);
            }
        }
        // Un arbre sur trois en porte (moins ceux ou le hasard n'en pose aucun) ; un sur trois est grand.
        assert!(trees > 150 && trees < 230, "{trees}");
        assert!(bigs * 3 > n * 2 / 3 && bigs * 3 < n * 4 / 3, "{bigs} {n}");
        assert!((0..50).all(|s| shelves(SUGI, &logs, &mut Rng::new(s), &|_| true).is_empty()));
        assert!((0..50).all(|s| shelves(KAEDE, &logs, &mut Rng::new(s), &|_| false).is_empty()));
    }
}
