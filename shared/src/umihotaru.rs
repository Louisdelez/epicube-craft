//! Les umi-hotaru, les lucioles de mer (D15e : SeaPickleBlock de Minecraft 26.3) : une a quatre petites colonies
//! vertes sur un dessus plein ; dans l'eau, elles luisent (6, 9, 12 ou 15 selon leur nombre), a sec, non. Une de
//! plus se pose sur les autres (quatre au plus). La poudre d'os sur des umi-hotaru dans l'eau, au-dessus d'un bloc de
//! corail, les porte a quatre et en seme autour sur les blocs de corail voisins. Cassees, elles rendent leur nombre.
//!
//! Dans l'eau, elles sont une source d'eau qui les porte (meta `W` + nombre - 1, comme le corail) ; hors de l'eau,
//! leur bloc (meta : nombre - 1).
use crate::blocks::{B, WATER};
use crate::util::Rng;

/// Le bloc des umi-hotaru, apres le kanju.
pub const UMIHOTARU: B = crate::kanju::END;
/// Fin (exclue).
pub const END: B = UMIHOTARU + 1;

/// La meta d'une source d'eau qui porte des umi-hotaru : `W` + nombre - 1.
pub const W: u8 = 124;

/// Le nombre d'umi-hotaru d'une case (bloc ou eau qui en porte), et si elles sont dans l'eau.
pub fn of(b: B, m: u8) -> Option<(u8, bool)> {
    if b == WATER && (W..W + 4).contains(&m) {
        Some((m - W + 1, true))
    } else if b == UMIHOTARU {
        Some((m.min(3) + 1, false))
    } else {
        None
    }
}

/// La case de `n` umi-hotaru, dans l'eau ou non.
pub fn place(n: u8, wet: bool) -> (B, u8) {
    let k = n.clamp(1, 4) - 1;
    if wet {
        (WATER, W + k)
    } else {
        (UMIHOTARU, k)
    }
}

/// Leur lumiere : 3 de plus par colonie dans l'eau, rien a sec (SeaPickleBlock.LIGHT).
pub fn light(n: u8, wet: bool) -> u8 {
    if wet {
        3 + 3 * n
    } else {
        0
    }
}

/// La poudre d'os (SeaPickleBlock.performBonemeal) sur les umi-hotaru dans l'eau en `p` : cinq rangees de 1, 3, 5,
/// 3 et 1 colonnes (un losange de cinq de large), sur les deux cases sous et a hauteur de `p` ; chaque source d'eau
/// sur un bloc de corail en prend (une a quatre) une fois sur six. `get` donne chaque case. Les cases semees.
pub fn bonemeal(p: [i32; 3], rng: &mut Rng, get: impl Fn([i32; 3]) -> (B, u8)) -> Vec<([i32; 3], u8)> {
    let mut out = Vec::new();
    let (mut width, mut back, mut row) = (1i32, 0i32, 0);
    let x0 = p[0] - 2;
    for k in 0..5 {
        for l in 0..width {
            let top = 2 + p[1] - 1;
            for y in top - 2..top {
                let q = [x0 + k, y, p[2] - back + l];
                if q != p && rng.range(0, 6) == 0 && get(q) == (WATER, 0) && crate::sango::of(get([q[0], q[1] - 1, q[2]]).0, 0).is_some_and(|c| c.form == crate::sango::Form::Block) {
                    out.push((q, rng.range(0, 4) as u8 + 1));
                }
            }
        }
        if row < 2 {
            width += 2;
            back += 1;
        } else {
            width -= 2;
            back -= 1;
        }
        row += 1;
    }
    out
}

/// Peut-on leur donner de la poudre d'os : dans l'eau, sur un bloc de corail.
pub fn fertile(wet: bool, below: B) -> bool {
    wet && crate::sango::of(below, 0).is_some_and(|c| c.form == crate::sango::Form::Block)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15e : nombre et eau se relisent ; la lumiere ; la poudre d'os ne seme que sur le corail, dans l'eau.
    #[test]
    fn the_umihotaru_glow_in_the_sea() {
        for n in 1..=4 {
            for wet in [false, true] {
                let (b, m) = place(n, wet);
                assert_eq!(of(b, m), Some((n, wet)));
            }
        }
        assert_eq!((light(1, true), light(4, true), light(4, false)), (6, 15, 0));
        assert_eq!(of(WATER, 0), None);
        assert_eq!(crate::blocks::emit(WATER, W + 3), 15);
        assert_eq!(crate::blocks::emit(UMIHOTARU, 3), 0);
        let coral = crate::sango::block(crate::sango::Form::Block, 0, false);
        let reef = |q: [i32; 3]| if q[1] < 0 { (coral, 0) } else { (WATER, 0) };
        let mut rng = Rng::new(4);
        let mut sown = 0;
        for _ in 0..20 {
            let s = bonemeal([0, 0, 0], &mut rng, reef);
            assert!(s.iter().all(|(q, n)| q[1] == 0 && (1..=4).contains(n) && (q[0].abs() + q[2].abs()) <= 2));
            sown += s.len();
        }
        assert!(sown > 10);
        let sand = |q: [i32; 3]| if q[1] < 0 { (crate::blocks::SAND, 0) } else { (WATER, 0) };
        assert!(bonemeal([0, 0, 0], &mut rng, sand).is_empty());
        assert!(fertile(true, coral) && !fertile(false, coral) && !fertile(true, crate::blocks::SAND));
        // Le nom ; ce qu'elles rendent.
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(UMIHOTARU as Id), "Umi-hotaru");
        assert_eq!(it::drops_by(WATER, W + 2, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(UMIHOTARU as Id, 3)]);
    }
}
