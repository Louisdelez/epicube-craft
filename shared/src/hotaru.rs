//! Le lichen hotaru (le lichen lumineux de Minecraft 26.3 : GlowLichenBlock, MultifaceBlock, MultifaceSpreader,
//! MultifaceGrowthFeature) :
//! - une case de lichen couvre une a six de ses faces, chacune contre une face pleine du voisin ; une face qui ne
//!   tient plus tombe, et le lichen sans face disparait ;
//! - pose, il prend la premiere face qui tient dans l'ordre du regard, ou s'ajoute au lichen deja la ;
//! - il eclaire a 7 ; la poudre d'os l'etend d'une face : dans sa case, a cote sur le meme plan, ou autour du coin ;
//! - il ne se recolte qu'aux ciseaux, une piece par face ;
//! - il tapisse les grottes, loin sous la surface.
use crate::blocks::*;
use crate::signal::{add, neg, Get, P3, DIRS6};
use crate::util::Rng;

/// Meta : les bits de `tsuta` (les cotes, le dessus), et le dessous.
pub const DOWN: u8 = 32;
pub const ALL: u8 = 63;

/// Le bit de la face tournee vers `d`.
pub fn bit(d: P3) -> u8 {
    if d == [0, -1, 0] {
        DOWN
    } else {
        crate::tsuta::bit(d)
    }
}

/// Ses faces couvertes.
pub fn count(m: u8) -> u32 {
    (m & ALL).count_ones()
}

/// Une face tournee vers `d` tient-elle en `p` : la face du voisin qui la regarde est-elle pleine
/// (MultifaceBlock.canAttachTo) ?
pub fn attach(get: Get, p: P3, d: P3) -> bool {
    crate::tsuta::acceptable(get, add(p, d), d)
}

/// Ce qui reste d'un lichen quand ses voisins changent : les faces qui tiennent encore (0 : il disparait).
pub fn pruned(get: Get, p: P3, m: u8) -> u8 {
    DIRS6.iter().filter(|d| m & bit(**d) != 0 && attach(get, p, **d)).fold(0, |n, d| n | bit(*d))
}

/// Le lichen pose en `p` par qui regarde selon `look` (MultifaceBlock.getStateForPlacement) : la premiere face qui
/// tient, dans l'ordre ou le regard les trouve, ajoutee au lichen deja la. None : rien ne tient.
pub fn placement(get: Get, p: P3, look: [f64; 3]) -> Option<u8> {
    placement_of(get, p, look, HOTARU)
}

/// De meme pour tout bloc a faces (le lichen, l'amas d'urushi) : `kind` est le bloc pose.
pub fn placement_of(get: Get, p: P3, look: [f64; 3], kind: B) -> Option<u8> {
    let (b, m) = get(p);
    let base = if b == kind { m & ALL } else { 0 };
    let mut dirs = DIRS6;
    dirs.sort_by(|a, c| {
        let dot = |d: &P3| d[0] as f64 * look[0] + d[1] as f64 * look[1] + d[2] as f64 * look[2];
        dot(c).total_cmp(&dot(a))
    });
    dirs.into_iter().find(|d| base & bit(*d) == 0 && attach(get, p, *d)).map(|d| base | bit(d))
}

/// Peut-on ajouter la face `f` en `q` (MultifaceSpreader.DefaultSpreaderConfig.canSpreadInto) : de l'air ou un
/// lichen sans cette face, et de quoi la porter.
fn can_take(get: Get, q: P3, f: P3) -> bool {
    let (b, m) = get(q);
    (b == AIR || (b == HOTARU && m & bit(f) == 0)) && attach(get, q, f)
}

/// Ou va une face de plus depuis la face `face` vers `d` (getSpreadFromFaceTowardDirection) : dans la case meme
/// (SAME_POSITION), chez le voisin sur le meme plan (SAME_PLANE), ou autour du coin (WRAP_AROUND).
fn toward(get: Get, p: P3, face: P3, d: P3) -> Option<(P3, P3)> {
    if (0..3).any(|a| d[a] != 0 && face[a] != 0) {
        return None;
    }
    [(p, d), (add(p, d), face), (add(add(p, d), face), neg(d))].into_iter().find(|(q, f)| can_take(get, *q, *f))
}

/// Le lichen en `p` peut-il s'etendre (GlowLichenBlock.isValidBonemealTarget) ?
pub fn can_spread(get: Get, p: P3, m: u8) -> bool {
    DIRS6.iter().filter(|f| m & bit(**f) != 0).any(|f| DIRS6.iter().any(|d| toward(get, p, *f, *d).is_some()))
}

fn shuffled(rng: &mut Rng) -> [P3; 6] {
    let mut v = DIRS6;
    for i in (1..6).rev() {
        v.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    v
}

/// D'une face tiree au hasard vers une direction tiree au hasard (spreadFromRandomFaceTowardRandomDirection) : la
/// case qui gagne une face, et sa meta nouvelle.
pub fn spread(get: Get, p: P3, m: u8, rng: &mut Rng) -> Option<(P3, u8)> {
    for face in shuffled(rng) {
        if m & bit(face) == 0 {
            continue;
        }
        if let Some(out) = spread_from(get, p, face, rng) {
            return Some(out);
        }
    }
    None
}

/// De la face `face` vers une direction tiree au hasard (spreadFromFaceTowardRandomDirection).
pub fn spread_from(get: Get, p: P3, face: P3, rng: &mut Rng) -> Option<(P3, u8)> {
    shuffled(rng).into_iter().find_map(|d| toward(get, p, face, d)).map(|(q, f)| {
        let (b, n) = get(q);
        (q, if b == HOTARU { n & ALL } else { 0 } | bit(f))
    })
}

/// Le lichen des grottes (le `glow_lichen` de Minecraft, MultifaceGrowthFeature) depuis la case d'air `p` : contre la
/// premiere pierre qui l'entoure, ou, sinon, le long d'une direction jusqu'a 20 cases d'air ; une fois sur deux, il
/// s'etend aussitot d'une face. Rend les cases a poser.
pub fn growth(get: Get, p: P3, rng: &mut Rng, stone: &dyn Fn(B) -> bool) -> Vec<(P3, u8)> {
    if get(p).0 != AIR {
        return vec![];
    }
    let dirs = shuffled(rng);
    let try_at = |q: P3, rng: &mut Rng, except: Option<P3>| -> Option<Vec<(P3, u8)>> {
        let (b, m) = get(q);
        for d in dirs {
            if Some(d) == except || !stone(get(add(q, d)).0) {
                continue;
            }
            let base = if b == HOTARU { m & ALL } else { 0 };
            if base & bit(d) != 0 || !attach(get, q, d) {
                return None;
            }
            let mut out = vec![(q, base | bit(d))];
            if rng.f() < 0.5 {
                let here = |x: P3| if x == q { (HOTARU, base | bit(d)) } else { get(x) };
                out.extend(spread_from(&here, q, d, rng));
            }
            return Some(out);
        }
        None
    };
    if let Some(out) = try_at(p, rng, None) {
        return out;
    }
    for d in dirs {
        let mut q = p;
        for _ in 0..20 {
            q = add(q, d);
            if get(q).0 != AIR {
                break;
            }
            if let Some(out) = try_at(q, rng, Some(neg(d))) {
                return out;
            }
        }
    }
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un sol de pierre sous y = 0, un mur de pierre en x = 2.
    fn room(q: P3) -> (B, u8) {
        if q[1] < 0 || q[0] == 2 {
            (STONE, 0)
        } else {
            (AIR, 0)
        }
    }

    #[test]
    fn it_clings_to_any_full_face() {
        assert_eq!((bit([0, -1, 0]), bit([0, 1, 0]), bit([1, 0, 0])), (DOWN, crate::tsuta::UP, 1));
        // Au sol en regardant le sol ; contre le mur en le regardant ; rien en plein air.
        assert_eq!(placement(&room, [0, 0, 0], [0.0, -1.0, 0.1]), Some(DOWN));
        assert_eq!(placement(&room, [1, 0, 0], [1.0, -0.2, 0.0]), Some(1));
        assert_eq!(placement(&room, [1, 0, 0], [0.1, -1.0, 0.0]), Some(DOWN));
        assert_eq!(placement(&room, [0, 3, 0], [0.0, -1.0, 0.0]), None);
        // Ajoute au lichen deja la.
        let with = |q: P3| if q == [1, 0, 0] { (HOTARU, DOWN) } else { room(q) };
        assert_eq!(placement(&with, [1, 0, 0], [0.0, -1.0, 0.0]), Some(DOWN | 1));
        // Le mur s'en va : la face du mur tombe, celle du sol reste.
        let gone = |q: P3| if q[0] == 2 { (AIR, 0) } else { room(q) };
        assert_eq!(pruned(&gone, [1, 0, 0], DOWN | 1), DOWN);
        assert_eq!(pruned(&gone, [1, 3, 0], 1), 0);
    }

    #[test]
    fn bone_meal_spreads_it_one_face_at_a_time() {
        // Au sol contre le mur : il gagne le mur dans sa case, le sol d'a cote, ou rien d'autre.
        let here = |q: P3| if q == [1, 0, 0] { (HOTARU, DOWN) } else { room(q) };
        let mut seen = std::collections::BTreeSet::new();
        for s in 0..200 {
            seen.insert(spread(&here, [1, 0, 0], DOWN, &mut Rng::new(s)).unwrap());
        }
        assert_eq!(seen.into_iter().collect::<Vec<_>>(), vec![([0, 0, 0], DOWN), ([1, 0, -1], DOWN), ([1, 0, 0], DOWN | 1), ([1, 0, 1], DOWN)]);
        // Seul sur un pilier d'une case, il tourne le coin : le dessus du pilier porte un lichen, l'air autour aussi.
        let pillar = |q: P3| if q == [0, 0, 0] { (STONE, 0) } else if q == [0, 1, 0] { (HOTARU, DOWN) } else { (AIR, 0) };
        let (q, n) = spread(&pillar, [0, 1, 0], DOWN, &mut Rng::new(4)).unwrap();
        assert!(q[1] == 0 && n.count_ones() == 1 && q != [0, 0, 0], "{q:?} {n}");
        assert!(can_spread(&pillar, [0, 1, 0], DOWN));
        // Partout couvert : plus rien a gagner.
        let cell = |q: P3| if q == [0, 0, 0] { (HOTARU, ALL) } else { (STONE, 0) };
        assert!(!can_spread(&cell, [0, 0, 0], ALL));
    }

    #[test]
    fn caves_grow_it_on_their_stone() {
        let stone = |b: B| b == STONE;
        // Une case d'air au-dessus du sol : il s'y pose, contre le sol ou le mur.
        let out = growth(&room, [1, 0, 0], &mut Rng::new(3), &stone);
        assert!(!out.is_empty() && out[0].0 == [1, 0, 0] && (out[0].1 == DOWN || out[0].1 == 1), "{out:?}");
        // En l'air : il cherche le long d'une direction.
        let out = growth(&room, [-3, 6, 0], &mut Rng::new(3), &stone);
        assert!(out.iter().all(|(q, n)| *n != 0 && room(*q).0 == AIR), "{out:?}");
        assert!(growth(&|_| (STONE, 0), [0, 0, 0], &mut Rng::new(3), &stone).is_empty());
    }
}
