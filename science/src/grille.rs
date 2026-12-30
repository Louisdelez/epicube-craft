//! Une grande grille de cases d'un seizieme de metre : ce qui y est plein, ce qui cache quoi, ce qui est dehors.
use crate::geometrie::*;
use crate::plan::{cube, N};

/// Des cases sur plusieurs blocs, pleines ou vides : un engin entier, un moteur.
#[derive(Default)]
pub struct Grille {
    pub min: [i32; 3],
    pub dim: [usize; 3],
    pub plein: Vec<u64>,
}
impl Grille {
    pub fn rang(&self, c: [i32; 3]) -> Option<usize> {
        let q: [i32; 3] = std::array::from_fn(|k| c[k] - self.min[k]);
        (0..3).all(|k| q[k] >= 0 && (q[k] as usize) < self.dim[k]).then(|| (q[1] as usize * self.dim[2] + q[2] as usize) * self.dim[0] + q[0] as usize)
    }
    pub fn plein(&self, c: [i32; 3]) -> bool {
        self.rang(c).is_some_and(|i| self.plein[i / 64] >> (i % 64) & 1 == 1)
    }
    /// Le long de chaque axe, la premiere et la derniere case pleine de chaque colonne.
    pub fn bouts(&self) -> [Vec<(i32, i32)>; 3] {
        let mut l = [0, 1, 2].map(|k| vec![(i32::MAX, i32::MIN); self.dim[(k + 1) % 3] * self.dim[(k + 2) % 3]]);
        for (m, mot) in self.plein.iter().enumerate() {
            let mut reste = *mot;
            while reste != 0 {
                let i = m * 64 + reste.trailing_zeros() as usize;
                reste &= reste - 1;
                let q = [i % self.dim[0], i / (self.dim[0] * self.dim[2]), i / self.dim[0] % self.dim[2]];
                for k in 0..3 {
                    let b = &mut l[k][q[(k + 1) % 3] * self.dim[(k + 2) % 3] + q[(k + 2) % 3]];
                    *b = (b.0.min(q[k] as i32 + self.min[k]), b.1.max(q[k] as i32 + self.min[k]));
                }
            }
        }
        l
    }
    /// De cette case, plus rien jusqu'au dehors le long de l'axe `k` ?
    pub fn dehors(&self, bouts: &[Vec<(i32, i32)>; 3], c: [i32; 3], k: usize, haut: bool) -> bool {
        if self.rang(c).is_none() {
            return true;
        }
        let q: [usize; 3] = std::array::from_fn(|i| (c[i] - self.min[i]) as usize);
        let b = bouts[k][q[(k + 1) % 3] * self.dim[(k + 2) % 3] + q[(k + 2) % 3]];
        if haut { c[k] > b.1 } else { c[k] < b.0 }
    }
    /// De quoi tenir ces blocs, et une case de vide tout autour.
    pub fn autour(blocs: &[P3]) -> Grille {
        let n = N as i32;
        let (mut bas, mut haut) = ([i32::MAX; 3], [i32::MIN; 3]);
        for p in blocs {
            for k in 0..3 {
                bas[k] = bas[k].min(p[k]);
                haut[k] = haut[k].max(p[k] + 1);
            }
        }
        if blocs.is_empty() {
            return Grille::default();
        }
        let dim: [usize; 3] = std::array::from_fn(|k| ((haut[k] - bas[k]) * n + 2) as usize);
        Grille { min: bas.map(|x| x * n - 1), dim, plein: vec![0; dim.iter().product::<usize>() / 64 + 1] }
    }
    pub fn remplir(&mut self, c: [i32; 3]) {
        if let Some(i) = self.rang(c) {
            self.plein[i / 64] |= 1 << (i % 64);
        }
    }
    /// Jusqu'ou l'on va de ce point dans cette direction (m) avant de heurter quelque chose ; l'infini : dehors.
    pub fn portee(&self, p: V3, d: V3, max: f64) -> f64 {
        let mut s = 0.0;
        while s < max {
            let q = plus(p, fois(d, s)).map(|x| (x / cube()).floor() as i32);
            if (0..3).any(|k| (q[k] < self.min[k] && d[k] <= 0.0) || (q[k] >= self.min[k] + self.dim[k] as i32 && d[k] >= 0.0)) {
                return f64::INFINITY;
            }
            if self.plein(q) {
                return s;
            }
            s += 0.8 * cube();
        }
        f64::INFINITY
    }
}
