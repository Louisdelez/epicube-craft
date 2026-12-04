//! Le joyau des marees, le kanju du roi dragon (D15d : ConduitBlock et ConduitBlockEntity de Minecraft 26.3), et le
//! coeur des mers, l'umi-no-kokoro, dont il est fait :
//! - huit coquilles d'omugai autour d'un umi-no-kokoro font le kanju ; il luit (15) ;
//! - pose dans l'eau, il s'eveille si les vingt-six cases autour de lui sont de l'eau et si au moins seize pierres
//!   de Ryugu (la pierre, ses briques, sa pierre sombre, la lanterne) tiennent dans son cadre : trois anneaux de
//!   cinq sur cinq, dans les trois plans qui passent par lui ;
//! - toutes les deux secondes, eveille, il donne le pouvoir des marees (treize secondes) a qui est dans l'eau ou
//!   sous la pluie a `range` blocs (seize par sept pierres), jusqu'en haut du monde ;
//! - son cadre complet (quarante-deux pierres), il frappe de quatre un monstre dans l'eau ou sous la pluie a huit
//!   blocs.
use crate::blocks::B;

/// Le kanju, apres le kaimen.
pub const KANJU: B = crate::kaimen::END;
/// Fin (exclue).
pub const END: B = KANJU + 1;

/// Meta : pose dans l'eau ; eveille.
pub const WET: u8 = 1;
pub const ACTIVE: u8 = 2;

/// Il relit son cadre toutes les quarante ticks ; le pouvoir des marees dure 260 ticks.
pub const PERIOD: u64 = 40;
pub const POWER_TICKS: i32 = 260;
/// Le cadre qui l'eveille, et le cadre complet qui chasse ; la portee de la chasse et ses degats.
pub const MIN_FRAME: usize = 16;
pub const FULL_FRAME: usize = 42;
pub const HUNT_RANGE: f64 = 8.0;
pub const HUNT_DAMAGE: f64 = 4.0;

/// Les cases du cadre (ConduitBlockEntity.updateShape) : celles de -2 a 2 hors du cube central, dans l'un des trois
/// plans qui passent par lui, sur le bord de ce plan.
pub fn frame() -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for i in -2i32..=2 {
        for j in -2i32..=2 {
            for k in -2i32..=2 {
                let (a, b, c) = (i.abs(), j.abs(), k.abs());
                if (a > 1 || b > 1 || c > 1) && ((i == 0 && (b == 2 || c == 2)) || (j == 0 && (a == 2 || c == 2)) || (k == 0 && (a == 2 || b == 2))) {
                    out.push([i, j, k]);
                }
            }
        }
    }
    out
}

/// Une pierre qui compte dans le cadre.
pub fn frame_block(b: B) -> bool {
    use crate::ishi::{block, RYUGU, RYUGU_BRIQUES, RYUGU_SOMBRE};
    b == block(RYUGU) || b == block(RYUGU_BRIQUES) || b == block(RYUGU_SOMBRE) || b == crate::ryugu::TORO
}

/// Les pierres du cadre du kanju en `p`, s'il est dans l'eau (lui et les vingt-six cases autour) ; zero sinon.
/// `get` donne le bloc et la meta de chaque case.
pub fn frame_count(p: [i32; 3], get: impl Fn([i32; 3]) -> (B, u8)) -> usize {
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                let (b, m) = get([p[0] + i, p[1] + j, p[2] + k]);
                let wet = if (i, j, k) == (0, 0, 0) { b == KANJU && m & WET != 0 } else { b == crate::blocks::WATER };
                if !wet {
                    return 0;
                }
            }
        }
    }
    frame().into_iter().filter(|d| frame_block(get([p[0] + d[0], p[1] + d[1], p[2] + d[2]]).0)).count()
}

/// La portee de son pouvoir pour `n` pierres : seize blocs par sept pierres.
pub fn range(n: usize) -> f64 {
    (n / 7 * 16) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{AIR, WATER};

    /// D15d : le cadre a quarante-deux cases ; dans l'eau, le kanju compte ses pierres ; hors de l'eau, rien ; la
    /// portee ; la recette.
    #[test]
    fn the_kanju_counts_its_frame() {
        let f = frame();
        assert_eq!(f.len(), FULL_FRAME);
        assert!(f.iter().all(|d| d.iter().filter(|v| **v == 0).count() >= 1 && d.iter().any(|v| v.abs() == 2)));
        let stone = crate::ishi::block(crate::ishi::RYUGU);
        let sea = |n: usize| {
            let set: Vec<[i32; 3]> = frame().into_iter().take(n).collect();
            move |q: [i32; 3]| {
                if q == [0, 0, 0] {
                    (KANJU, WET)
                } else if set.contains(&q) {
                    (stone, 0)
                } else {
                    (WATER, 0)
                }
            }
        };
        assert_eq!(frame_count([0, 0, 0], sea(16)), 16);
        assert_eq!(frame_count([0, 0, 0], sea(42)), 42);
        // Une case d'air pres de lui : il dort.
        let dry = |q: [i32; 3]| if q == [1, 1, 1] { (AIR, 0) } else { sea(42)(q) };
        assert_eq!(frame_count([0, 0, 0], dry), 0);
        // Pose hors de l'eau, il dort aussi.
        let out = |q: [i32; 3]| if q == [0, 0, 0] { (KANJU, 0) } else { sea(42)(q) };
        assert_eq!(frame_count([0, 0, 0], out), 0);
        assert_eq!((range(16), range(41), range(42)), (32.0, 80.0, 96.0));
        use crate::items::{self as it, Id, Stack};
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (s, h) = (it::OMUGAI_KARA, it::UMI_KOKORO);
        assert_eq!(crate::craft::result(&grid([s, s, s, s, h, s, s, s, s])).map(|s| s.id), Some(KANJU as Id));
        assert_eq!(it::name(KANJU as Id), "Kanju");
        assert_eq!(it::name(h), "Umi-no-kokoro");
        assert_eq!(crate::blocks::emit(KANJU, 0), 15);
    }
}
