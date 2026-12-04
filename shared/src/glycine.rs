//! La glycine celeste, la liane du Zenith (le chorus de Minecraft 26.3, ChorusPlantBlock et ChorusFlowerBlock) :
//! - la **tige** (`STEM`, l'ancien bloc de glycine) : un sarment mauve qui se relie a chaque tige ou bouton voisin, et
//!   par en dessous a la pierre celeste ; 0,4 de durete, a la hache ; elle donne une peche celeste une fois sur deux.
//!   Elle ne tient que posee sur une tige ou la pierre celeste, ou accrochee de cote a une tige qui, elle, est portee
//!   par en dessous (et alors sans rien a la fois dessus et dessous) ; sinon elle se brise au tick suivant, et la
//!   liane s'effondre de proche en proche.
//! - le **bouton** (`BUD`) : age 0 a 5 ; au hasard des ticks, tant qu'il n'est pas fane (age 5), il monte (sa case
//!   devient tige, le bouton passe au-dessus, au meme age) ou se ramifie (un a quatre essais de cote, a l'age suivant),
//!   sinon il fane. Il ne tient que sur une tige ou la pierre celeste, ou dans le vide accroche a une seule tige.
//!   Il se rend lui-meme ; une fleche qui le touche le casse.
//! - Au Zenith, loin de la pagode, la liane pousse d'un coup en arbre (generatePlant, ecart de 8) ; ses boutons
//!   naissent fanes.
//!
//! Meta de la tige : un bit par voisine reliee, dans l'ordre de `signal::DIRS6`. Meta du bouton : son age.
use crate::blocks::{Box6, B, AIR, WISTERIA, ZENITH_STONE};
use crate::signal::{DIRS4, DIRS6};
use std::collections::HashMap;

/// La tige : le bloc de l'ancienne glycine, qui garde son numero.
pub const STEM: B = WISTERIA;
/// Le bouton, apres le shakujo.
pub const BUD: B = crate::shakujo::END;
/// Fin (exclue).
pub const END: B = BUD + 1;
/// L'age d'un bouton fane.
pub const DEAD: u8 = 5;
/// L'ecart des arbres du Zenith.
pub const SPREAD: i32 = 8;

type P = [i32; 3];

fn add(p: P, d: P) -> P {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

fn below(p: P, n: i32) -> P {
    [p[0], p[1] - n, p[2]]
}

/// Une piece de la liane.
pub fn is(b: B) -> bool {
    b == STEM || b == BUD
}

/// Ce qui porte la tige par en dessous (l'etiquette `supports_chorus_plant`).
pub fn soil(b: B) -> bool {
    b == ZENITH_STONE
}

/// La meta d'une tige : ses voisines reliees (ChorusPlantBlock.getStateWithConnections).
pub fn connections(get: impl Fn(P) -> B, p: P) -> u8 {
    let mut m = 0;
    for (k, d) in DIRS6.iter().enumerate() {
        let n = get(add(p, *d));
        if is(n) || (*d == [0, -1, 0] && soil(n)) {
            m |= 1 << k;
        }
    }
    m
}

/// La tige tient-elle (ChorusPlantBlock.canSurvive) ?
pub fn stem_survives(get: impl Fn(P) -> B, p: P) -> bool {
    let under = get(below(p, 1));
    let capped = get(add(p, [0, 1, 0])) != AIR && under != AIR;
    for d in DIRS4 {
        let q = add(p, d);
        if get(q) == STEM {
            if capped {
                return false;
            }
            let qb = get(below(q, 1));
            if qb == STEM || soil(qb) {
                return true;
            }
        }
    }
    under == STEM || soil(under)
}

/// Le bouton tient-il (ChorusFlowerBlock.canSurvive) ?
pub fn bud_survives(get: impl Fn(P) -> B, p: P) -> bool {
    let under = get(below(p, 1));
    if under == STEM || soil(under) {
        return true;
    }
    if under != AIR {
        return false;
    }
    let mut plant = false;
    for d in DIRS4 {
        let n = get(add(p, d));
        if n == STEM {
            if plant {
                return false;
            }
            plant = true;
        } else if n != AIR {
            return false;
        }
    }
    plant
}

/// Les quatre voisines de cote sont vides (sauf celle de la direction `except`).
fn sides_empty(get: &impl Fn(P) -> B, p: P, except: Option<P>) -> bool {
    DIRS4.iter().all(|d| Some(*d) == except || get(add(p, *d)) == AIR)
}

fn neg(d: P) -> P {
    [-d[0], -d[1], -d[2]]
}

/// Un tick au hasard d'un bouton d'age `age` en `p` (ChorusFlowerBlock.randomTick) : ce qu'il faut poser (case, bloc,
/// meta ; la meta d'une tige est a recalculer). `top` : la premiere hauteur hors du monde ; `rng(n)` tire de 0 a
/// n - 1. Vide s'il ne se passe rien.
pub fn grow(get: impl Fn(P) -> B, p: P, age: u8, top: i32, rng: &mut impl FnMut(u32) -> u32) -> Vec<(P, B, u8)> {
    let up = add(p, [0, 1, 0]);
    if age >= DEAD || up[1] >= top || get(up) != AIR {
        return Vec::new();
    }
    let under = get(below(p, 1));
    let (mut rise, mut on_soil) = (false, false);
    if soil(under) {
        rise = true;
    } else if under == STEM {
        let mut j = 1;
        for _ in 0..4 {
            let b = get(below(p, j + 1));
            if b != STEM {
                on_soil = soil(b);
                break;
            }
            j += 1;
        }
        if j < 2 || j <= rng(if on_soil { 5 } else { 4 }) as i32 {
            rise = true;
        }
    } else if under == AIR {
        rise = true;
    }
    if rise && sides_empty(&get, up, None) && get(add(p, [0, 2, 0])) == AIR {
        return vec![(p, STEM, 0), (up, BUD, age)];
    }
    if age < DEAD - 1 {
        let mut out: Vec<(P, B, u8)> = Vec::new();
        let tries = rng(4) + on_soil as u32;
        for _ in 0..tries {
            let d = DIRS4[rng(4) as usize];
            let q = add(p, d);
            let seen = |x: P| out.iter().rev().find(|o| o.0 == x).map_or_else(|| get(x), |o| o.1);
            if seen(q) == AIR && seen(below(q, 1)) == AIR && sides_empty(&seen, q, Some(neg(d))) {
                out.push((q, BUD, age + 1));
            }
        }
        if !out.is_empty() {
            out.push((p, STEM, 0));
            return out;
        }
    }
    vec![(p, BUD, DEAD)]
}

/// Un arbre de glycine pousse d'un coup depuis `root` (ChorusFlowerBlock.generatePlant) : ce qu'il faut poser, metas
/// comprises (les boutons fanes). `top` : la premiere hauteur hors du monde.
pub fn tree(get: impl Fn(P) -> B, root: P, spread: i32, top: i32, rng: &mut impl FnMut(u32) -> u32) -> Vec<(P, B, u8)> {
    struct G<'a, F: Fn(P) -> B> {
        get: &'a F,
        put: HashMap<P, B>,
        order: Vec<P>,
        root: P,
        spread: i32,
        top: i32,
    }
    impl<F: Fn(P) -> B> G<'_, F> {
        fn look(&self, p: P) -> B {
            if p[1] >= self.top || p[1] < 1 {
                return crate::blocks::STONE;
            }
            self.put.get(&p).copied().unwrap_or_else(|| (self.get)(p))
        }
        fn set(&mut self, p: P, b: B) {
            if self.put.insert(p, b).is_none() {
                self.order.push(p);
            }
        }
        fn grow(&mut self, at: P, depth: u32, rng: &mut impl FnMut(u32) -> u32) {
            let mut i = rng(4) as i32 + 1;
            if depth == 0 {
                i += 1;
            }
            for j in 0..i {
                let q = add(at, [0, j + 1, 0]);
                if !sides_empty(&|x| self.look(x), q, None) || self.look(q) != AIR && self.put.get(&q).is_none() {
                    return;
                }
                self.set(q, STEM);
                self.set(below(q, 1), STEM);
            }
            let mut branched = false;
            if depth < 4 {
                let mut k = rng(4);
                if depth == 0 {
                    k += 1;
                }
                for _ in 0..k {
                    let d = DIRS4[rng(4) as usize];
                    let q = add(add(at, [0, i, 0]), d);
                    if (q[0] - self.root[0]).abs() < self.spread
                        && (q[2] - self.root[2]).abs() < self.spread
                        && self.look(q) == AIR
                        && self.look(below(q, 1)) == AIR
                        && sides_empty(&|x| self.look(x), q, Some(neg(d)))
                    {
                        branched = true;
                        self.set(q, STEM);
                        self.set(add(q, neg(d)), STEM);
                        self.grow(q, depth + 1, rng);
                    }
                }
            }
            if !branched {
                self.put.insert(add(at, [0, i, 0]), BUD);
                if !self.order.contains(&add(at, [0, i, 0])) {
                    self.order.push(add(at, [0, i, 0]));
                }
            }
        }
    }
    let mut g = G { get: &get, put: HashMap::new(), order: Vec::new(), root, spread, top };
    g.set(root, STEM);
    g.grow(root, 0, rng);
    let look = |p: P| g.look(p);
    g.order.iter().map(|p| {
        let b = g.put[p];
        (*p, b, if b == BUD { DEAD } else { connections(look, *p) })
    }).collect()
}

/// Les boites de la tige (PipeBlock, un coeur de dix seiziemes et un bras vers chaque voisine reliee) ou du bouton
/// (un coeur de douze seiziemes et ses six petales), en blocs.
pub fn boxes(bud: bool, m: u8) -> Vec<Box6> {
    let px = |b: [f32; 6]| b.map(|v| v / 16.0);
    if bud {
        return vec![
            px([2.0, 2.0, 2.0, 14.0, 14.0, 14.0]),
            px([2.0, 14.0, 2.0, 14.0, 16.0, 14.0]),
            px([2.0, 0.0, 2.0, 14.0, 2.0, 14.0]),
            px([0.0, 2.0, 2.0, 2.0, 14.0, 14.0]),
            px([14.0, 2.0, 2.0, 16.0, 14.0, 14.0]),
            px([2.0, 2.0, 0.0, 14.0, 14.0, 2.0]),
            px([2.0, 2.0, 14.0, 14.0, 14.0, 16.0]),
        ];
    }
    let (a, b) = (3.0, 13.0);
    let mut v = vec![px([a, a, a, b, b, b])];
    let arms: [[f32; 6]; 6] = [[b, a, a, 16.0, b, b], [0.0, a, a, a, b, b], [a, b, a, b, 16.0, b], [a, 0.0, a, b, a, b], [a, a, b, b, b, 16.0], [a, a, 0.0, b, b, a]];
    for (k, arm) in arms.iter().enumerate() {
        if m & (1 << k) != 0 {
            v.push(px(*arm));
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(cells: &[(P, B)]) -> impl Fn(P) -> B + '_ {
        move |p: P| cells.iter().find(|c| c.0 == p).map_or(AIR, |c| c.1)
    }

    /// D13p : ce qui tient, les liens, la pousse (monter, se ramifier, faner), l'arbre, les boites.
    #[test]
    fn the_glycine_grows_like_a_vine() {
        let o = [0, 10, 0];
        let ground = (below(o, 1), ZENITH_STONE);
        // Sur la pierre celeste : tige et bouton tiennent ; en l'air, non.
        assert!(stem_survives(world(&[ground]), o) && bud_survives(world(&[ground]), o));
        assert!(!stem_survives(world(&[]), o) && !bud_survives(world(&[]), o));
        // Accrochee de cote a une tige portee : oui ; si elle a aussi quelque chose dessus et dessous : non.
        let side = [(o, STEM), (below(o, 1), ZENITH_STONE), ([1, 10, 0], STEM)];
        assert!(stem_survives(world(&side), [1, 10, 0]));
        let capped = [(o, STEM), (below(o, 1), ZENITH_STONE), ([1, 10, 0], STEM), ([1, 11, 0], STEM), ([1, 9, 0], ZENITH_STONE)];
        assert!(!stem_survives(world(&capped), [1, 10, 0]));
        // Un bouton dans le vide : accroche a une seule tige.
        assert!(bud_survives(world(&side[..2]), [1, 10, 0]));
        assert!(!bud_survives(world(&[(o, STEM), ([2, 10, 0], STEM)]), [1, 10, 0]));
        // Les liens : la pierre dessous, la tige de cote.
        let m = connections(world(&side), o);
        assert_eq!(m, 1 << 3 | 1 << 0);
        // Un bouton sur la pierre monte : sa case devient tige.
        let mut r = |_n: u32| 0u32;
        assert_eq!(grow(world(&[ground, (o, BUD)]), o, 2, 384, &mut r), vec![(o, STEM, 0), ([0, 11, 0], BUD, 2)]);
        // Sous un plafond a deux cases, il se ramifie a l'age suivant (ou fane s'il ne peut pas).
        let roof = [ground, (o, BUD), ([0, 12, 0], ZENITH_STONE)];
        let mut k = 0;
        let mut r = |n: u32| {
            k += 1;
            if k == 1 {
                3
            } else {
                k % n.max(1)
            }
        };
        let out = grow(world(&roof), o, 1, 384, &mut r);
        assert!(out.iter().any(|x| x.1 == BUD && x.2 == 2) && out.last() == Some(&(o, STEM, 0)), "{out:?}");
        assert_eq!(grow(world(&roof), o, 4, 384, &mut |_| 3), vec![(o, BUD, DEAD)]);
        assert!(grow(world(&[ground]), o, DEAD, 384, &mut |_| 0).is_empty());
        // L'arbre : une tige sur la racine, tout relie, des boutons fanes, rien a plus de 7 de cote.
        let mut s = 12345u64;
        let mut rng = |n: u32| {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 33) as u32) % n
        };
        let t = tree(world(&[ground]), o, SPREAD, 384, &mut rng);
        assert_eq!(t[0].0, o);
        assert!(t.iter().any(|x| x.1 == BUD && x.2 == DEAD));
        assert!(t.iter().all(|x| (x.0[0] - o[0]).abs() < SPREAD && (x.0[2] - o[2]).abs() < SPREAD));
        let mut all: Vec<(P, B)> = t.iter().map(|x| (x.0, x.1)).collect();
        all.push(ground);
        let get = world(&all);
        assert!(t.iter().all(|x| if x.1 == STEM { stem_survives(&get, x.0) } else { bud_survives(&get, x.0) }), "tout l'arbre tient");
        assert_eq!(boxes(false, 0).len(), 1);
        assert_eq!(boxes(false, 0b111111).len(), 7);
        assert_eq!(boxes(true, 0).len(), 7);
    }
}
