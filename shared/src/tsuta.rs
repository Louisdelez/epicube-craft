//! Les lianes tsuta (le lierre du Japon), comme la vigne de Minecraft 26.3 (VineBlock, MultifaceBlock,
//! TrunkVineDecorator, LeaveVineDecorator, VinesFeature) :
//! - une case de liane couvre une a cinq de ses faces : les quatre cotes et le dessus, jamais le dessous ;
//! - une face tient contre une face pleine du voisin (un feuillage compte), ou, sur un cote, sous une liane qui
//!   couvre la meme face : les lianes pendent ainsi les unes sous les autres ;
//! - une face qui ne tient plus tombe ; sans face, la liane disparait, sans rien laisser ;
//! - posee, elle prend la premiere face qui tient dans l'ordre du regard (jamais le dessous), ou s'ajoute a la
//!   liane deja la ;
//! - au tick aleatoire, une fois sur quatre (regle `pousse_lianes`), elle s'etend d'une direction tiree
//!   au hasard : de cote (en tournant les coins), vers le haut, ou vers le bas, tant qu'il n'y en a pas cinq dans
//!   les 9 x 3 x 9 cases autour pour les deux premieres ;
//! - on y grimpe ; elle ne se recolte qu'aux ciseaux.
use crate::blocks::*;
use crate::signal::{add, neg, Get, P3, DIRS4, DIRS6};
use crate::util::Rng;

/// Meta : bits 0 a 3, les faces des cotes (vers `DIRS4[k]`) ; bit 4, le dessus.
pub const UP: u8 = 16;
/// Toutes les faces.
pub const ALL: u8 = 31;
const UPV: P3 = [0, 1, 0];

/// Le bit de la face tournee vers `d` (0 pour le dessous, qu'une liane ne couvre jamais).
pub fn bit(d: P3) -> u8 {
    if d == UPV {
        return UP;
    }
    DIRS4.iter().position(|x| *x == d).map_or(0, |k| 1 << k)
}

/// Ses faces couvertes.
pub fn count(m: u8) -> u32 {
    (m & ALL).count_ones()
}

/// Les faces des cotes seulement.
fn sides(m: u8) -> u8 {
    m & 15
}

/// Ce que l'on vise et ce qui se dessine : un seizieme d'epaisseur contre chaque face couverte.
pub fn boxes(m: u8) -> Vec<Box6> {
    const E: f32 = 1.0 / 16.0;
    let mut v = Vec::new();
    for (k, d) in DIRS4.iter().enumerate() {
        if m & (1 << k) != 0 {
            v.push(match d {
                [1, _, _] => [1.0 - E, 0.0, 0.0, 1.0, 1.0, 1.0],
                [-1, _, _] => [0.0, 0.0, 0.0, E, 1.0, 1.0],
                [_, _, 1] => [0.0, 0.0, 1.0 - E, 1.0, 1.0, 1.0],
                _ => [0.0, 0.0, 0.0, 1.0, 1.0, E],
            });
        }
    }
    if m & UP != 0 {
        v.push([0.0, 1.0 - E, 0.0, 1.0, 1.0, 1.0]);
    }
    // Le dessous : le lichen hotaru seulement (`hotaru::DOWN`).
    if m & 32 != 0 {
        v.push([0.0, 0.0, 0.0, 1.0, E, 1.0]);
    }
    v
}

/// La face du bloc `b` tournee vers `side` est-elle pleine (Block.isFaceFull de sa forme d'appui ou de ce qui
/// arrete les corps) ? Un bloc plein, feuillage et verre compris ; le dos d'une marche, le dessous d'un demi-bloc
/// du bas ; pas le cactus, rentre d'un seizieme.
pub fn full_face(b: B, m: u8, side: P3) -> bool {
    if !solid(b, m) {
        return false;
    }
    if shape(b) == Shape::Cube {
        return b != CACTUS;
    }
    let all = crate::blocks::boxes(b, m, true, |_, _| AIR);
    let axis = (0..3).find(|i| side[*i] != 0).unwrap_or(1);
    let far = side[axis] > 0;
    let (u, w) = match axis {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    (0..16).all(|k| {
        let (pu, pw) = ((k % 4) as f32 / 4.0 + 0.125, (k / 4) as f32 / 4.0 + 0.125);
        all.iter().any(|x| (if far { x[axis + 3] >= 1.0 } else { x[axis] <= 0.0 }) && x[u] <= pu && pu <= x[u + 3] && x[w] <= pw && pw <= x[w + 3])
    })
}

/// Le voisin en `q`, que la liane touche en allant vers `d`, la porte-t-il (VineBlock.isAcceptableNeighbour) ?
pub fn acceptable(get: Get, q: P3, d: P3) -> bool {
    let (b, m) = get(q);
    full_face(b, m, neg(d))
}

/// Une liane en `p` peut-elle couvrir sa face tournee vers `d` (VineBlock.canSupportAtFace) ? Contre une face
/// pleine, ou, sur un cote, sous une liane qui couvre deja ce cote.
pub fn supported(get: Get, p: P3, d: P3) -> bool {
    if d[1] < 0 {
        return false;
    }
    if acceptable(get, add(p, d), d) {
        return true;
    }
    if d[1] != 0 {
        return false;
    }
    let (ab, am) = get(add(p, UPV));
    ab == TSUTA && am & bit(d) != 0
}

/// Ce qui reste d'une liane quand ses voisins changent (VineBlock.getUpdatedState) : les faces qui tiennent encore
/// (0 : elle disparait).
pub fn pruned(get: Get, p: P3, m: u8) -> u8 {
    let mut n = m & ALL;
    if n & UP != 0 && !acceptable(get, add(p, UPV), UPV) {
        n &= !UP;
    }
    for (k, d) in DIRS4.iter().enumerate() {
        if n & (1 << k) != 0 && !supported(get, p, *d) {
            n &= !(1 << k);
        }
    }
    n
}

/// La liane posee en `p` par qui regarde selon `look` (VineBlock.getStateForPlacement) : la premiere face qui tient,
/// dans l'ordre ou le regard les trouve (jamais le dessous), ajoutee a la liane deja la s'il y en a une. None : rien
/// ne tient, ou la liane couvre deja tout ce qui le peut.
pub fn placement(get: Get, p: P3, look: [f64; 3]) -> Option<u8> {
    let (b, m) = get(p);
    let base = if b == TSUTA { m & ALL } else { 0 };
    let mut dirs = DIRS6;
    dirs.sort_by(|a, c| {
        let dot = |d: &P3| d[0] as f64 * look[0] + d[1] as f64 * look[1] + d[2] as f64 * look[2];
        dot(c).total_cmp(&dot(a))
    });
    dirs.into_iter().filter(|d| d[1] >= 0).find(|d| base & bit(*d) == 0 && supported(get, p, *d)).map(|d| base | bit(d))
}

/// Une liane posee la ou l'on vise une liane : elle s'y ajoute tant qu'il lui reste une face (VineBlock.canBeReplaced).
pub fn room(m: u8) -> bool {
    count(m) < 5
}

/// Moins de cinq lianes dans les 9 x 3 x 9 cases autour (VineBlock.canSpread).
pub fn can_spread(get: Get, p: P3) -> bool {
    let mut left = 5;
    for dy in -1..=1 {
        for dz in -4..=4 {
            for dx in -4..=4 {
                if get([p[0] + dx, p[1] + dy, p[2] + dz]).0 == TSUTA {
                    left -= 1;
                    if left <= 0 {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// La liane en `p` au tick aleatoire, une fois sa chance (une sur quatre) tiree (VineBlock.randomTick) : la case
/// a changer et sa nouvelle meta, s'il y en a une. `low` et `top` bornent le monde (exclus).
pub fn spread(get: Get, p: P3, m: u8, rng: &mut Rng, low: i32, top: i32) -> Option<(P3, u8)> {
    let d = DIRS6[rng.range(0, 6) as usize];
    let above = add(p, UPV);
    if d[1] == 0 && m & bit(d) == 0 {
        if !can_spread(get, p) {
            return None;
        }
        let t = add(p, d);
        if get(t).0 == AIR {
            // De cote dans le vide : contre ce qui borde la case voisine, ou en tournant le coin de son support.
            let cw = [-d[2], 0, d[0]];
            let ccw = [d[2], 0, -d[0]];
            let (has_cw, has_ccw) = (m & bit(cw) != 0, m & bit(ccw) != 0);
            let (cwp, ccwp) = (add(t, cw), add(t, ccw));
            if has_cw && acceptable(get, cwp, cw) {
                return Some((t, bit(cw)));
            }
            if has_ccw && acceptable(get, ccwp, ccw) {
                return Some((t, bit(ccw)));
            }
            let back = neg(d);
            if has_cw && get(cwp).0 == AIR && acceptable(get, add(p, cw), back) {
                return Some((cwp, bit(back)));
            }
            if has_ccw && get(ccwp).0 == AIR && acceptable(get, add(p, ccw), back) {
                return Some((ccwp, bit(back)));
            }
            if rng.f() < 0.05 && acceptable(get, add(t, UPV), UPV) {
                return Some((t, UP));
            }
            return None;
        }
        return acceptable(get, t, d).then_some((p, m | bit(d)));
    }
    if d == UPV && p[1] < top - 1 {
        if supported(get, p, d) {
            return Some((p, m | UP));
        }
        if get(above).0 == AIR {
            if !can_spread(get, p) {
                return None;
            }
            // Vers le haut : une part de ses cotes, ceux qui y trouvent un appui.
            let mut n = sides(m);
            for (k, s) in DIRS4.iter().enumerate() {
                if rng.range(0, 2) == 0 || !acceptable(get, add(above, *s), *s) {
                    n &= !(1 << k);
                }
            }
            return (n != 0).then_some((above, n));
        }
    }
    if p[1] > low {
        // Vers le bas : une part de ses cotes, dans le vide ou dans la liane du dessous.
        let below = add(p, [0, -1, 0]);
        let (bb, bm) = get(below);
        if bb == AIR || bb == TSUTA {
            let from = if bb == AIR { 0 } else { bm };
            let mut to = from;
            for k in 0..4 {
                if rng.range(0, 2) == 0 && m & (1 << k) != 0 {
                    to |= 1 << k;
                }
            }
            if to != from && sides(to) != 0 {
                return Some((below, to));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world(cells: &[(P3, B, u8)]) -> HashMap<P3, (B, u8)> {
        cells.iter().map(|c| (c.0, (c.1, c.2))).collect()
    }

    #[test]
    fn faces_and_their_boxes() {
        assert_eq!((bit([1, 0, 0]), bit([-1, 0, 0]), bit([0, 0, 1]), bit([0, 0, -1]), bit([0, 1, 0]), bit([0, -1, 0])), (1, 2, 4, 8, 16, 0));
        assert_eq!(boxes(1), vec![[0.9375, 0.0, 0.0, 1.0, 1.0, 1.0]]);
        assert_eq!(boxes(UP | 8), vec![[0.0, 0.0, 0.0, 1.0, 1.0, 0.0625], [0.0, 0.9375, 0.0, 1.0, 1.0, 1.0]]);
        assert_eq!((count(ALL), room(ALL), room(15)), (5, false, true));
        // Feuillage, verre et pierre portent ; pas le cactus, ni l'air, ni un demi-bloc par le cote.
        assert!(full_face(LEAVES, 0, [1, 0, 0]) && full_face(STONE, 0, [0, -1, 0]) && full_face(GLASS, 0, [0, 0, 1]));
        assert!(!full_face(CACTUS, 0, [1, 0, 0]) && !full_face(AIR, 0, [1, 0, 0]) && !full_face(STONE_SLAB, 0, [1, 0, 0]));
        // Le demi-bloc du bas porte par dessous, pas par dessus.
        assert!(full_face(STONE_SLAB, 0, [0, -1, 0]) && !full_face(STONE_SLAB, 0, [0, 1, 0]));
    }

    #[test]
    fn placed_against_what_the_eye_meets_and_hanging_below() {
        // Un mur de pierre a l'est (+x) de la case, un plafond au-dessus.
        let w = world(&[([1, 0, 0], STONE, 0), ([0, 1, 0], STONE, 0)]);
        let get = |q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
        // On regarde vers l'est : la face est ; vers le haut : le plafond ; vers le bas, rien en dessous : l'est.
        assert_eq!(placement(&get, [0, 0, 0], [1.0, 0.0, 0.1]), Some(1));
        assert_eq!(placement(&get, [0, 0, 0], [0.1, 0.9, 0.0]), Some(UP));
        assert_eq!(placement(&get, [0, 0, 0], [0.0, -1.0, 0.0]), Some(1));
        // Rien a quoi s'accrocher vers l'ouest seul : la premiere face qui tient dans l'ordre du regard.
        assert_eq!(placement(&get, [0, 0, 0], [-1.0, 0.0, 0.0]), Some(UP));
        // Sur une liane deja la, une face de plus ; plus rien quand tout ce qui tient est couvert.
        let w2 = world(&[([1, 0, 0], STONE, 0), ([0, 1, 0], STONE, 0), ([0, 0, 0], TSUTA, 1)]);
        let get2 = |q: P3| w2.get(&q).copied().unwrap_or((AIR, 0));
        assert_eq!(placement(&get2, [0, 0, 0], [1.0, 0.0, 0.0]), Some(1 | UP));
        let w3 = world(&[([1, 0, 0], STONE, 0), ([0, 1, 0], STONE, 0), ([0, 0, 0], TSUTA, 1 | UP)]);
        let get3 = |q: P3| w3.get(&q).copied().unwrap_or((AIR, 0));
        assert_eq!(placement(&get3, [0, 0, 0], [1.0, 0.0, 0.0]), None);
        // Sous une liane qui couvre l'est, la case du dessous tient a l'est meme sans mur.
        let hang = world(&[([1, 1, 0], STONE, 0), ([0, 1, 0], TSUTA, 1)]);
        let geth = |q: P3| hang.get(&q).copied().unwrap_or((AIR, 0));
        assert!(supported(&geth, [0, 0, 0], [1, 0, 0]) && !supported(&geth, [0, 0, 0], [-1, 0, 0]) && !supported(&geth, [0, 0, 0], [0, -1, 0]));
    }

    #[test]
    fn faces_fall_when_their_support_goes() {
        // Une colonne de lianes pendues a l'est d'un seul bloc : la premiere tient au bloc, les autres a elle.
        let mut w = world(&[([1, 3, 0], STONE, 0), ([0, 3, 0], TSUTA, 1 | 4), ([0, 2, 0], TSUTA, 1), ([0, 1, 0], TSUTA, 1)]);
        let get = |w: &HashMap<P3, (B, u8)>, q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
        // La face sud (+z) du haut ne tient a rien : elle tombe ; l'est reste.
        assert_eq!(pruned(&|q| get(&w, q), [0, 3, 0], 1 | 4), 1);
        assert_eq!(pruned(&|q| get(&w, q), [0, 1, 0], 1), 1);
        // Le bloc parti, la premiere n'a plus rien ; et, elle partie, la suivante non plus.
        w.remove(&[1, 3, 0]);
        assert_eq!(pruned(&|q| get(&w, q), [0, 3, 0], 1), 0);
        w.remove(&[0, 3, 0]);
        assert_eq!(pruned(&|q| get(&w, q), [0, 2, 0], 1), 0);
        // Le dessus ne tient qu'a une face pleine.
        let roof = world(&[([0, 1, 0], LEAVES, 0)]);
        assert_eq!(pruned(&|q| get(&roof, q), [0, 0, 0], UP), UP);
        assert_eq!(pruned(&|q| get(&HashMap::new(), q), [0, 0, 0], UP), 0);
    }

    #[test]
    fn spreading_goes_sideways_up_and_down() {
        // Un grand mur de pierre a l'est (x = 1), de y = 0 a 9 et de z = -5 a 5 ; une liane au milieu.
        let mut w: HashMap<P3, (B, u8)> = HashMap::new();
        for y in 0..10 {
            for z in -5..=5 {
                w.insert([1, y, z], (STONE, 0));
            }
        }
        w.insert([0, 5, 0], (TSUTA, 1));
        let mut rng = Rng::new(7);
        let mut grown = 0;
        for _ in 0..300 {
            let cells: Vec<(P3, u8)> = w.iter().filter(|c| c.1 .0 == TSUTA).map(|c| (*c.0, c.1 .1)).collect();
            let mut changes = Vec::new();
            {
                let get = |q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
                for (p, m) in cells {
                    changes.extend(spread(&get, p, m, &mut rng, -20, 320));
                }
            }
            for (q, n) in changes {
                let keep = w.get(&q).filter(|c| c.0 == TSUTA).map_or(0, |c| c.1);
                w.insert(q, (TSUTA, n | keep));
                grown += 1;
            }
        }
        let vines: Vec<P3> = w.iter().filter(|c| c.1 .0 == TSUTA).map(|c| *c.0).collect();
        // Elle s'etend le long du mur, de cote et vers le haut, jusqu'a cinq dans 9 x 3 x 9 ; elle pend aussi
        // vers le bas, sans limite.
        assert!(grown > 5 && vines.iter().any(|p| p[2] != 0) && vines.iter().any(|p| p[1] > 5) && vines.iter().any(|p| p[1] < 5), "{vines:?}");
        assert!(vines.iter().all(|p| p[0] == 0), "toujours contre le mur : {vines:?}");
        // Chacune tient : contre le mur, ou sous une liane qui couvre la meme face.
        let get = |q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
        for p in &vines {
            let m = get(*p).1;
            assert_eq!(pruned(&get, *p, m), m, "{p:?}");
        }
        // Au-dessus d'un etage plein (cinq lianes dans la boite), ni de cote ni vers le haut.
        let mut full = HashMap::new();
        for z in 0..5 {
            full.insert([0, 0, z], (TSUTA, 1u8));
            full.insert([1, 0, z], (STONE, 0));
        }
        let getf = |q: P3| full.get(&q).copied().unwrap_or((AIR, 0));
        assert!(!can_spread(&getf, [0, 0, 2]) && can_spread(&getf, [0, 0, 9]));
    }

    #[test]
    fn turning_a_corner() {
        // Une liane couvre le nord (-z) ; a l'est, rien, mais le bloc du nord se prolonge a l'est : elle passe a
        // cote, contre lui.
        let w = world(&[([0, 0, -1], STONE, 0), ([1, 0, -1], STONE, 0)]);
        let get = |q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
        // Tirer +x jusqu'a l'obtenir.
        let mut rng = Rng::new(1);
        let got = (0..200).find_map(|_| spread(&get, [0, 0, 0], 8, &mut rng, -64, 320).filter(|r| r.0 == [1, 0, 0]));
        assert_eq!(got, Some(([1, 0, 0], 8)));
        // Sans prolongement, elle tourne autour de l'arete : la case au nord-est, contre la face est du bloc.
        let w = world(&[([0, 0, -1], STONE, 0)]);
        let get = |q: P3| w.get(&q).copied().unwrap_or((AIR, 0));
        let got = (0..400).find_map(|_| spread(&get, [0, 0, 0], 8, &mut rng, -64, 320).filter(|r| r.0 == [1, 0, -1]));
        assert_eq!(got, Some(([1, 0, -1], 2)));
    }
}
