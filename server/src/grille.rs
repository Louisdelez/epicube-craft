//! n° 125 de l'audit Horizon : une grille de points (les joueurs d'une dimension), refaite a chaque tick, pour
//! trouver ce qui est pres d'une place sans parcourir tous les points.
use glam::DVec3 as Vec3;
use rustc_hash::FxHashMap as HashMap;

/// Au-dela, la grille ; en dessous, un parcours de tous les points est aussi rapide.
const FEW: usize = 8;

pub struct Grille {
    cell: f64,
    points: Vec<(usize, Vec3)>,
    map: HashMap<(i32, i32), Vec<usize>>,
}

impl Grille {
    /// Les points (numero, place), ranges par cases de `cell` blocs en x et z.
    pub fn new(cell: f64, points: impl IntoIterator<Item = (usize, Vec3)>) -> Grille {
        let points: Vec<(usize, Vec3)> = points.into_iter().collect();
        let mut map: HashMap<(i32, i32), Vec<usize>> = HashMap::default();
        if points.len() > FEW {
            for (i, p) in points.iter().enumerate() {
                map.entry(Self::key(cell, p.1)).or_default().push(i);
            }
        }
        Grille { cell, points, map }
    }

    fn key(cell: f64, p: Vec3) -> (i32, i32) {
        ((p.x / cell).floor() as i32, (p.z / cell).floor() as i32)
    }

    /// Les numeros des points dont la place est a moins de `r` en x et en z de `p`, dans l'ordre ou ils ont ete
    /// donnes.
    pub fn near(&self, p: Vec3, r: f64) -> Vec<usize> {
        let inside = |q: Vec3| (q.x - p.x).abs() < r && (q.z - p.z).abs() < r;
        if self.points.len() <= FEW {
            return self.points.iter().filter(|q| inside(q.1)).map(|q| q.0).collect();
        }
        let (a, b) = (Self::key(self.cell, p - Vec3::splat(r)), Self::key(self.cell, p + Vec3::splat(r)));
        let mut out: Vec<usize> = Vec::new();
        for x in a.0..=b.0 {
            for z in a.1..=b.1 {
                if let Some(v) = self.map.get(&(x, z)) {
                    out.extend(v.iter().copied().filter(|&i| inside(self.points[i].1)));
                }
            }
        }
        out.sort_unstable();
        out.into_iter().map(|i| self.points[i].0).collect()
    }

    /// La distance au point le plus proche : exacte jusqu'a `cap`, `cap + 1` au-dela ; rien s'il n'y a aucun point.
    pub fn nearest(&self, p: Vec3, cap: f64) -> Option<f64> {
        if self.points.is_empty() {
            return None;
        }
        if self.points.len() <= FEW {
            let d = self.points.iter().map(|q| q.1.distance(p)).fold(f64::INFINITY, f64::min);
            return Some(if d > cap { cap + 1.0 } else { d });
        }
        let c = Self::key(self.cell, p);
        let mut best = f64::INFINITY;
        let rings = (cap / self.cell).ceil() as i32 + 1;
        for k in 0..=rings {
            // Une case de l'anneau k est a plus de (k - 1) cases de `p` : au-dela du meilleur, rien de plus pres.
            if (k - 1) as f64 * self.cell > best.min(cap) {
                break;
            }
            for x in -k..=k {
                for z in -k..=k {
                    if x.abs() != k && z.abs() != k {
                        continue;
                    }
                    if let Some(v) = self.map.get(&(c.0 + x, c.1 + z)) {
                        for &i in v {
                            best = best.min(self.points[i].1.distance(p));
                        }
                    }
                }
            }
        }
        Some(if best > cap { cap + 1.0 } else { best })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_grille_trouve_comme_un_parcours() {
        let mut s = 12345u64;
        let mut rnd = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((s >> 33) as f64 / (1u64 << 31) as f64) * 2.0 - 1.0
        };
        for n in [0, 3, 40] {
            let pts: Vec<(usize, Vec3)> = (0..n).map(|i| (i * 10 + 1, Vec3::new(rnd() * 300.0, rnd() * 50.0 + 70.0, rnd() * 300.0))).collect();
            let g = Grille::new(16.0, pts.clone());
            for _ in 0..500 {
                let p = Vec3::new(rnd() * 400.0, 70.0, rnd() * 400.0);
                let exact = pts.iter().map(|q| q.1.distance(p)).fold(f64::INFINITY, f64::min);
                let want = if pts.is_empty() { None } else { Some(if exact > 128.0 { 129.0 } else { exact }) };
                assert_eq!(g.nearest(p, 128.0), want);
                let r = 1.0 + (rnd().abs() * 30.0);
                let near: Vec<usize> = pts.iter().filter(|q| (q.1.x - p.x).abs() < r && (q.1.z - p.z).abs() < r).map(|q| q.0).collect();
                assert_eq!(g.near(p, r), near);
            }
        }
    }
}
