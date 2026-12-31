//! L'ashiba, l'echafaudage de bambou (D16b : ScaffoldingBlock et ScaffoldingBlockItem de Minecraft 26.3) :
//! - six tiges de bambou et une ficelle en font six ; il se casse d'un coup et brule ;
//! - il tient sur un dessus plein ou sur un autre ashiba ; sinon, a cote d'un ashiba, en porte-a-faux, une case
//!   plus loin de son appui (sa distance), six au plus ; trop loin (sept), il casse ; un ashiba qui en porte
//!   d'autres en porte-a-faux montre son plancher du bas ;
//! - pose sur un ashiba, il va au bout de la colonne (en haut), ou, vise par-dessus, au bout de la rangee dans le
//!   sens du regard (sept au plus) ; accroupi, il se pose contre la face visee ;
//! - on le traverse ; on tient debout sur son dessus (et sur son plancher du bas) en arrivant d'en haut, sauf
//!   accroupi, ce qui fait descendre ; dedans, on monte en sautant, et l'on descend doucement.
//!
//! Meta : bits 0 a 2, la distance ; bit 3, le plancher du bas.
use crate::blocks::{self, t, Piece, B, AIR};

/// L'ashiba, apres le hachi.
pub const ASHIBA: B = crate::hachi::END;
/// Fin (exclue).
pub const END: B = ASHIBA + 1;

/// La distance qui le fait casser.
pub const FAR: u8 = 7;
/// Meta : le plancher du bas.
pub const BOTTOM: u8 = 8;

pub fn distance_of(m: u8) -> u8 {
    m & 7
}

pub fn meta(distance: u8, bottom: bool) -> u8 {
    distance.min(FAR) | if bottom { BOTTOM } else { 0 }
}

/// Sa distance en `p` d'apres ses voisins (ScaffoldingBlock.getDistance) : celle de l'ashiba dessous, 0 sur un
/// dessus plein, sinon la plus courte des ashiba voisins de cote plus un ; sept au plus.
pub fn distance(get: impl Fn([i32; 3]) -> (B, u8), p: [i32; 3]) -> u8 {
    let below = get([p[0], p[1] - 1, p[2]]);
    let mut d = FAR;
    if below.0 == ASHIBA {
        d = distance_of(below.1);
    } else if blocks::sturdy_up(below.0, below.1) {
        return 0;
    }
    for q in crate::signal::DIRS4 {
        let n = get([p[0] + q[0], p[1], p[2] + q[2]]);
        if n.0 == ASHIBA {
            d = d.min(distance_of(n.1) + 1);
        }
    }
    d.min(FAR)
}

/// Sa meta en `p` : sa distance, et son plancher du bas s'il est en porte-a-faux sans ashiba dessous.
pub fn state(get: impl Fn([i32; 3]) -> (B, u8), p: [i32; 3]) -> u8 {
    let d = distance(&get, p);
    meta(d, d > 0 && get([p[0], p[1] - 1, p[2]]).0 != ASHIBA)
}

/// La hauteur ou l'on tient debout dans sa case : le dessus (1), ou le plancher du bas (2/16).
pub fn floors(m: u8) -> &'static [f64] {
    if m & BOTTOM != 0 {
        &[2.0 / 16.0, 1.0]
    } else {
        &[1.0]
    }
}

/// Ou va un ashiba pose sur l'ashiba `pos` (ScaffoldingBlockItem.updatePlacementContext) : vise par-dessus, dans
/// le sens horizontal `facing`, sinon vers le haut ; on passe les ashiba (sept au plus de cote) jusqu'a la premiere
/// case libre. `height` est le haut du monde.
pub fn extend(get: impl Fn([i32; 3]) -> (B, u8), pos: [i32; 3], top_face: bool, facing: [i32; 3], height: i32) -> Option<[i32; 3]> {
    let d = if top_face { facing } else { [0, 1, 0] };
    let mut q = pos;
    let mut side = 0;
    while side < FAR {
        q = [q[0] + d[0], q[1] + d[1], q[2] + d[2]];
        if q[1] >= height {
            return None;
        }
        let (b, _) = get(q);
        if b != ASHIBA {
            return crate::items::replaceable(b).then_some(q);
        }
        if d[1] == 0 {
            side += 1;
        }
    }
    None
}

/// Ses pieces : son plancher du haut, ses quatre poteaux de bambou, ses croisillons sur les quatre cotes, et son
/// plancher du bas en porte-a-faux.
pub fn parts(m: u8) -> Vec<Piece> {
    let s = |v: [f32; 6]| v.map(|k| k / 16.0);
    let deck = [t::ASHIBA + 1, t::ASHIBA + 1, t::ASHIBA, t::ASHIBA, t::ASHIBA + 1, t::ASHIBA + 1];
    let pole = [t::TAKE0 + 15; 6];
    let mut v: Vec<Piece> = vec![(s([0.0, 14.0, 0.0, 16.0, 16.0, 16.0]), deck, false)];
    for (x, z) in [(0.0, 0.0), (14.0, 0.0), (0.0, 14.0), (14.0, 14.0)] {
        v.push((s([x, 0.0, z, x + 2.0, 14.0, z + 2.0]), pole, false));
    }
    let e = 0.02;
    for bx in [[e, 0.0, 0.0, e, 14.0, 16.0], [16.0 - e, 0.0, 0.0, 16.0 - e, 14.0, 16.0], [0.0, 0.0, e, 16.0, 14.0, e], [0.0, 0.0, 16.0 - e, 16.0, 14.0, 16.0 - e]] {
        v.push((s(bx), [t::ASHIBA + 2; 6], true));
    }
    if m & BOTTOM != 0 {
        v.push((s([0.0, 0.0, 0.0, 16.0, 2.0, 16.0]), deck, false));
    }
    v
}

/// Ce qui le remplace quand il ne tient plus : rien.
pub fn gone() -> (B, u8) {
    (AIR, 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world(cells: &[([i32; 3], (B, u8))]) -> impl Fn([i32; 3]) -> (B, u8) + '_ {
        let map: HashMap<[i32; 3], (B, u8)> = cells.iter().copied().collect();
        move |q| map.get(&q).copied().unwrap_or((AIR, 0))
    }

    /// D16b : la distance et le plancher du bas ; le bout de la colonne et de la rangee ; la recette.
    #[test]
    fn the_ashiba_reaches_out_six() {
        let ground = |q: [i32; 3]| if q[1] < 0 { (blocks::STONE, 0) } else { (AIR, 0) };
        assert_eq!(distance(ground, [0, 0, 0]), 0);
        assert_eq!(distance(ground, [0, 3, 0]), FAR);
        // Une rangee en porte-a-faux : 0, 1, 2 ; le plancher du bas des la premiere.
        let cells = [([0, 1, 0], (ASHIBA, 0)), ([1, 1, 0], (ASHIBA, meta(1, true))), ([0, 0, 0], (ASHIBA, 0)), ([0, -1, 0], (blocks::STONE, 0))];
        let get = world(&cells);
        assert_eq!(distance(&get, [0, 1, 0]), 0, "sur un ashiba a 0");
        assert_eq!(state(&get, [2, 1, 0]), meta(2, true));
        assert_eq!(state(&get, [1, 2, 0]), meta(1, false), "sur un ashiba : pas de plancher du bas");
        // Pose sur un ashiba : en haut de la colonne ; vise par-dessus, au bout de la rangee.
        let col = [([0, 0, 0], (ASHIBA, 0)), ([0, 1, 0], (ASHIBA, 0)), ([0, 2, 0], (ASHIBA, 0))];
        assert_eq!(extend(world(&col), [0, 0, 0], false, [1, 0, 0], 256), Some([0, 3, 0]));
        assert_eq!(extend(world(&col), [0, 2, 0], true, [1, 0, 0], 256), Some([1, 2, 0]));
        assert_eq!(extend(world(&col), [0, 0, 0], false, [1, 0, 0], 3), None);
        let row: Vec<([i32; 3], (B, u8))> = (0..8).map(|x| ([x, 0, 0], (ASHIBA, 0))).collect();
        assert_eq!(extend(world(&row), [0, 0, 0], true, [1, 0, 0], 256), None, "sept au plus de cote");
        assert_eq!(floors(meta(2, true)), &[2.0 / 16.0, 1.0]);
        assert_eq!(parts(meta(2, true)).len(), 10);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(ASHIBA as Id), "Ashiba");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (b, s) = (blocks::BAMBOO as Id, it::STRING);
        assert_eq!(crate::craft::result(&grid([b, s, b, b, 0, b, b, 0, b])).map(|s| (s.id, s.n)), Some((ASHIBA as Id, 6)));
        // Trois kilos de bambou : quelques minutes de four.
        assert!((2.0..12.0).contains(&(crate::craft::fuel(ASHIBA as Id) / crate::temps::MINUTE)));
        assert!(!blocks::solid(ASHIBA, 0));
    }
}
