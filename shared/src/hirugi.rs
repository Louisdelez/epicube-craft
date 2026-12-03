//! La mangrove de hirugi (la mangrove de Minecraft 26.3 : MudBlock, MangroveRootsBlock, MangrovePropaguleBlock,
//! MangroveRootPlacer, AttachedToLeavesDecorator, PotionItem.useOn) :
//! - la **boue** : on s'y enfonce de deux seiziemes ; une fiole d'eau versee sur la terre la change en boue ; avec
//!   une gerbe de riz, elle fait la boue tassee ;
//! - les **racines du hirugi** : ajourees, a la hache ; avec de la boue, elles font les racines boueuses ;
//! - les **racines** de l'arbre : le hirugi se dresse sur elles, de une a trois cases du sol (trois a sept pour le
//!   grand) ; de chaque cote du pied, une racine descend en biais jusqu'au sol, qu'elle perce tant qu'il est de boue
//!   (elle y devient racine boueuse) ; une fois sur deux, un tapis de mousse la coiffe a l'air libre ;
//! - la **pousse pendue** : sous un feuillage de hirugi, une pousse grandit de 0 a 4 ; mure, elle tombe en pousse ;
//!   la poudre d'os la fait grandir, et en fait naitre une sous un feuillage qui a de l'air dessous ; le monde en
//!   accroche sous ses mangroves.
use crate::blocks::*;
use crate::trees::Cell;
use crate::util::Rng;
use std::collections::HashMap;

/// L'age d'une pousse pendue mure : elle tombe alors en pousse.
pub const RIPE: u8 = 4;

/// Ce qu'une fiole d'eau change en boue (l'etiquette `convertable_to_mud`) : la terre, la terre aretsuchi et la terre
/// nebari.
pub fn to_mud(b: B) -> bool {
    matches!(b, DIRT | ARETSUCHI | NE_TSUCHI)
}

/// Le feuillage de hirugi, sous lequel pend la pousse.
pub fn leaves() -> B {
    crate::woods::leaves(crate::woods::HIRUGI)
}

/// La largeur et la longueur de ses racines (MangroveRootPlacement : 8, 15), et la chance qu'une racine penche.
const WIDTH: i32 = 8;
const LENGTH: usize = 15;
const SKEW: f32 = 0.2;

/// Les quatre cotes dans l'ordre de Minecraft : nord, est, sud, ouest.
const SIDES: [[i32; 2]; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];

fn dist(a: [i32; 3], b: [i32; 3]) -> i32 {
    (a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()
}

/// Ou une racine peut aller depuis `p`, en s'eloignant vers `d` (MangroveRootPlacer.potentialRootPositions) : loin
/// du pied, elle plonge (et penche parfois en plongeant) ; pres de lui, elle avance ou descend.
fn next(rng: &mut Rng, p: [i32; 3], d: [i32; 2], origin: [i32; 3]) -> Vec<[i32; 3]> {
    let below = [p[0], p[1] - 1, p[2]];
    let ahead = [p[0] + d[0], p[1], p[2] + d[1]];
    let far = dist(p, origin);
    if far > WIDTH - 3 && far <= WIDTH {
        if rng.f() < SKEW {
            vec![below, [ahead[0], ahead[1] - 1, ahead[2]]]
        } else {
            vec![below]
        }
    } else if far > WIDTH || rng.f() < SKEW {
        vec![below]
    } else if rng.range(0, 2) == 0 {
        vec![ahead]
    } else {
        vec![below]
    }
}

/// Une racine suivie couche par couche (simulateRoots) : faux si elle n'arrive a rien en quinze couches, ou se
/// ramifie au-dela de quinze blocs.
fn follow(rng: &mut Rng, can: &dyn Fn([i32; 3]) -> bool, p: [i32; 3], d: [i32; 2], origin: [i32; 3], out: &mut Vec<[i32; 3]>, layer: usize) -> bool {
    if layer == LENGTH || out.len() > LENGTH {
        return false;
    }
    for q in next(rng, p, d, origin) {
        if can(q) {
            out.push(q);
            if !follow(rng, can, q, d, origin, out, layer + 1) {
                return false;
            }
        }
    }
    true
}

/// Les racines d'un hirugi dont le pied est en (0, 0, 0) et le tronc part de `lift` cases plus haut
/// (MangroveRootPlacer.placeRoots) : une racine sous le tronc, et de chaque cote une racine qui descend. Une racine
/// traverse l'air, l'eau, ce qui pousse, la boue et les racines ; dans la boue elle devient racine boueuse ; ailleurs,
/// un tapis de mousse la coiffe une fois sur deux s'il y a de l'air dessus. None : le sol ne laisse pas monter le
/// pied jusqu'au tronc, ou une racine ne trouve pas d'appui.
pub fn roots(rng: &mut Rng, lift: i32, at: &dyn Fn([i32; 3]) -> Cell) -> Option<Vec<([i32; 3], B)>> {
    let can = |p: [i32; 3]| !matches!(at(p), Cell::Log | Cell::Hard);
    if (0..lift).any(|y| !can([0, y, 0])) {
        return None;
    }
    let origin = [0, lift, 0];
    let mut list = vec![[0, lift - 1, 0]];
    for d in SIDES {
        let start = [d[0], lift, d[1]];
        let mut found = Vec::new();
        if !follow(rng, &can, start, d, origin, &mut found, 0) {
            return None;
        }
        list.extend(found);
        list.push(start);
    }
    // Les racines se posent dans l'ordre ; une racine prend la place d'un tapis pose avant elle.
    let mut placed: HashMap<[i32; 3], B> = HashMap::new();
    let mut order = Vec::new();
    let mut put = |placed: &mut HashMap<[i32; 3], B>, p: [i32; 3], b: B| {
        if placed.insert(p, b).is_none() {
            order.push(p);
        }
    };
    for p in list {
        let cell = match placed.get(&p) {
            Some(&DORO_NE) => Cell::Mud,
            Some(_) => Cell::Roots,
            None => at(p),
        };
        if cell == Cell::Mud {
            put(&mut placed, p, DORO_NE);
            continue;
        }
        put(&mut placed, p, HIRUGI_NE);
        let up = [p[0], p[1] + 1, p[2]];
        let roll = rng.f();
        if roll < 0.5 && !placed.contains_key(&up) && at(up) == Cell::Air {
            put(&mut placed, up, MOSS_CARPET);
        }
    }
    Some(order.into_iter().map(|p| (p, placed[&p])).collect())
}

/// Les pousses pendues d'une mangrove (AttachedToLeavesDecorator 0.14, 1, 0, 2, vers le bas) : sous ses feuillages
/// pris dans le desordre, une fois sur sept, une pousse d'un age de 0 a 4, s'il y a deux cases d'air dessous et
/// aucune autre pousse a cote. `air(q)` dit si la case est libre.
pub fn hanging(leaves: &[[i32; 3]], rng: &mut Rng, air: &dyn Fn([i32; 3]) -> bool) -> Vec<([i32; 3], u8)> {
    let mut order = leaves.to_vec();
    for i in (1..order.len()).rev() {
        order.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    let mut near = std::collections::HashSet::new();
    let mut out = Vec::new();
    for l in order {
        let _ = rng.range(0, 1);
        let q = [l[0], l[1] - 1, l[2]];
        if !near.contains(&q) && rng.f() < 0.14 && air(q) && air([l[0], l[1] - 2, l[2]]) {
            for dx in -1..=1 {
                for dz in -1..=1 {
                    near.insert([q[0] + dx, q[1], q[2] + dz]);
                }
            }
            out.push((q, rng.range(0, RIPE as i32 + 1) as u8));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trois cases d'eau sur trois cases de boue, la pierre dessous.
    fn swamp(p: [i32; 3]) -> Cell {
        match p[1] {
            ..-3 => Cell::Hard,
            -3..0 => Cell::Mud,
            0..3 => Cell::Water,
            _ => Cell::Air,
        }
    }

    #[test]
    fn roots_reach_down_into_the_mud() {
        let mut grown = 0;
        for seed in 0..200 {
            let lift = 1 + (seed % 7) as i32;
            let Some(r) = roots(&mut Rng::new(seed), lift, &swamp) else { continue };
            grown += 1;
            // Une racine sous le tronc, une de chaque cote a sa hauteur.
            assert!(r.iter().any(|x| x.0 == [0, lift - 1, 0] && x.1 != MOSS_CARPET));
            for d in SIDES {
                assert!(r.iter().any(|x| x.0 == [d[0], lift, d[1]] && x.1 == HIRUGI_NE), "graine {seed}");
            }
            // Boueuses dans la boue, jamais dans la pierre ; les tapis a l'air libre, sur une racine.
            for (p, b) in &r {
                assert!(p[1] >= -3, "{p:?}");
                assert_eq!(*b == DORO_NE, swamp(*p) == Cell::Mud, "{p:?} {b}");
                if *b == MOSS_CARPET {
                    assert!(p[1] >= 3 && r.iter().any(|x| x.0 == [p[0], p[1] - 1, p[2]] && x.1 == HIRUGI_NE));
                }
                // Les racines s'eloignent en croix, pas plus loin que huit cases.
                assert!((p[0] == 0 || p[2] == 0) && p[0].abs().max(p[2].abs()) <= WIDTH, "{p:?}");
            }
            assert!(r.iter().any(|x| x.1 == DORO_NE), "graine {seed} : aucune racine dans la boue");
        }
        // Le grand hirugi, haut sur ses racines, n'a pas toujours de quoi les faire descendre.
        assert!(grown > 100, "{grown}");
        // Rien ne pousse si la pierre est au pied, ni sans sol.
        assert!(roots(&mut Rng::new(1), 3, &|p| if p[1] < 2 { Cell::Hard } else { Cell::Air }).is_none());
        assert!(roots(&mut Rng::new(1), 3, &|_| Cell::Air).is_none());
    }

    #[test]
    fn propagules_hang_one_in_seven_and_keep_apart() {
        let leaves: Vec<[i32; 3]> = (-6..=6).flat_map(|x| (-6..=6).map(move |z| [x, 10, z])).collect();
        let mut n = 0;
        for seed in 0..40 {
            let out = hanging(&leaves, &mut Rng::new(seed), &|q| q[1] < 10);
            for (i, (q, age)) in out.iter().enumerate() {
                assert!(q[1] == 9 && *age <= RIPE);
                assert!(out[..i].iter().all(|(o, _)| (o[0] - q[0]).abs() > 1 || (o[2] - q[2]).abs() > 1));
            }
            n += out.len();
        }
        // 169 feuilles, une sur sept, moins celles que leurs voisines ecartent.
        assert!(n > 40 * 12 && n < 40 * 24, "{n}");
        assert!(hanging(&leaves, &mut Rng::new(3), &|q| q[1] == 9).is_empty());
        assert!(to_mud(DIRT) && to_mud(NE_TSUCHI) && !to_mud(GRASS));
    }
}
