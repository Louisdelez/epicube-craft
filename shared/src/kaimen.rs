//! Le kaimen, l'eponge de mer (D15c : SpongeBlock et WetSpongeBlock de Minecraft 26.3) :
//! - pose contre de l'eau, ou quand l'eau vient le toucher, le kaimen boit l'eau autour de lui : de proche en proche
//!   par les six faces, a six pas au plus, soixante-quatre cases au plus ; il devient un kaimen gorge d'eau. Le
//!   kombu et l'amamo bus avec leur eau tombent (le kombu laisse sa piece) ; le corail sango reste, a sec ;
//! - le kaimen gorge d'eau seche au four (et remplit le seau pose a la place du combustible) ; pose a Yomi, il seche
//!   d'un coup, dans un sifflement ;
//! - l'o-shachihoko en laisse un, gorge d'eau.
use crate::blocks::{B, WATER};

/// Le kaimen, apres la lanterne de Ryugu ; le kaimen gorge d'eau.
pub const KAIMEN: B = crate::ryugu::END;
pub const NURE: B = KAIMEN + 1;
/// Fin (exclue).
pub const END: B = NURE + 1;

/// Profondeur et nombre de cases (le kaimen compris) du parcours (BlockPos.breadthFirstTraversal(pos, 6, 65)).
pub const DEPTH: u32 = 6;
pub const COUNT: usize = 65;

/// L'eau que boit un kaimen pose en `at`, dans l'ordre : de proche en proche par les six faces (dans l'ordre de
/// `signal::DIRS6`), six pas au plus, soixante-quatre cases au plus. `get` donne le bloc de chaque case.
pub fn absorb(at: [i32; 3], get: impl Fn([i32; 3]) -> B) -> Vec<[i32; 3]> {
    let mut seen = std::collections::HashSet::new();
    let mut queue = std::collections::VecDeque::new();
    let mut out = Vec::new();
    queue.push_back((at, 0u32));
    let mut count = 0;
    while let Some((p, depth)) = queue.pop_front() {
        if !seen.insert(p) {
            continue;
        }
        if p != at {
            if get(p) != WATER {
                continue;
            }
            out.push(p);
        }
        count += 1;
        if count >= COUNT {
            break;
        }
        if depth < DEPTH {
            for d in crate::signal::DIRS6 {
                queue.push_back((crate::signal::add(p, d), depth + 1));
            }
        }
    }
    out
}

/// Le kaimen touche-t-il de l'eau (par l'une de ses six faces) ?
pub fn touches_water(at: [i32; 3], get: impl Fn([i32; 3]) -> B) -> bool {
    crate::signal::DIRS6.iter().any(|d| get(crate::signal::add(at, *d)) == WATER)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::AIR;

    /// D15c : un kaimen au fond d'une grande mer en boit soixante-quatre cases, au plus a six pas ; dans un bassin,
    /// toute l'eau qui touche ; rien sans eau qui touche.
    #[test]
    fn the_kaimen_drinks_the_sea() {
        let sea = |q: [i32; 3]| if q == [0, 0, 0] { KAIMEN } else { WATER };
        let drunk = absorb([0, 0, 0], sea);
        assert_eq!(drunk.len(), COUNT - 1);
        assert!(drunk.iter().all(|q| q.iter().map(|v| v.abs()).sum::<i32>() <= DEPTH as i32));
        assert_eq!(&drunk[..6], &crate::signal::DIRS6[..]);
        // Un couloir d'eau de dix cases : les six premieres seulement.
        let lane = |q: [i32; 3]| if q[1] == 0 && q[2] == 0 && (1..=10).contains(&q[0]) { WATER } else { AIR };
        assert_eq!(absorb([0, 0, 0], lane).len(), 6);
        assert!(touches_water([0, 0, 0], lane));
        assert!(!touches_water([0, 5, 0], lane));
        // Les recettes et noms.
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(KAIMEN as Id), "Kaimen");
        assert_eq!(it::name(NURE as Id), "Kaimen gorgé d'eau");
        assert_eq!(crate::craft::smelt(NURE as Id), Some(KAIMEN as Id));
        let mut rng = crate::util::Rng::new(1);
        assert_eq!(it::drops_by(NURE, 0, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(NURE as Id, 1)]);
    }
}
