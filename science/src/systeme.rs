//! Resoudre des equations lineaires : le coeur des circuits.

/// a x = b, en place : `b` devient x. Matrice pleine, avec pivot.
pub fn resoudre(a: &mut [f64], b: &mut [f64]) -> bool {
    let n = b.len();
    for k in 0..n {
        // Chaque ligne se ramene a son plus grand terme : des ohms et des siemens s'y melangent.
        let m = a[k * n..(k + 1) * n].iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if m == 0.0 {
            return false;
        }
        a[k * n..(k + 1) * n].iter_mut().for_each(|x| *x /= m);
        b[k] /= m;
    }
    for k in 0..n {
        let p = (k..n).max_by(|i, j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs())).unwrap();
        if a[p * n + k].abs() < 1e-15 {
            return false;
        }
        if p != k {
            for c in 0..n {
                a.swap(p * n + c, k * n + c);
            }
            b.swap(p, k);
        }
        for i in k + 1..n {
            let f = a[i * n + k] / a[k * n + k];
            if f == 0.0 {
                continue;
            }
            for c in k + 1..n {
                a[i * n + c] -= f * a[k * n + c];
            }
            b[i] -= f * b[k];
        }
    }
    for k in (0..n).rev() {
        let s: f64 = (k + 1..n).map(|c| a[k * n + c] * b[c]).sum();
        b[k] = (b[k] - s) / a[k * n + k];
    }
    b.iter().all(|x| x.is_finite())
}

/// Une matrice presque vide, comme celle d'un circuit : chaque noeud n'y touche que ses voisins. L'ordre ou les inconnues
/// s'eliminent (la moins liee d'abord) et la place de chaque terme se preparent une fois ; resoudre ne fait plus que des
/// additions. La matrice d'un circuit a inductances est quasi definie : elle se resout dans n'importe quel ordre, sans pivot.
#[derive(Default)]
pub struct Creux {
    n: usize,
    /// De chaque ligne : (colonne, place), dans l'ordre des colonnes.
    lignes: Vec<Vec<(u32, u32)>>,
    etapes: Vec<Etape>,
    termes: usize,
}

struct Etape {
    k: usize,
    diagonale: usize,
    /// Les voisins encore la : (inconnue, place de (k, elle), place de (elle, k)).
    voisins: Vec<(usize, usize, usize)>,
    /// La place de chaque (voisin, voisin).
    croise: Vec<u32>,
}

impl Creux {
    /// Cette matrice fois ce vecteur.
    pub fn fois(&self, a: &[f64], x: &[f64]) -> Vec<f64> {
        self.lignes.iter().map(|l| l.iter().map(|(c, p)| a[*p as usize] * x[*c as usize]).sum()).collect()
    }
    /// `liens` : les paires d'inconnues qu'une equation melange.
    pub fn nouveau(n: usize, liens: impl IntoIterator<Item = (usize, usize)>) -> Creux {
        use std::collections::BTreeSet;
        let mut voisins = vec![BTreeSet::new(); n];
        for (a, b) in liens {
            if a != b {
                voisins[a].insert(b);
                voisins[b].insert(a);
            }
        }
        let mut lignes: Vec<BTreeSet<usize>> = voisins.iter().enumerate().map(|(k, v)| v.iter().copied().chain([k]).collect()).collect();
        let mut file: BTreeSet<(usize, usize)> = (0..n).map(|k| (voisins[k].len(), k)).collect();
        let mut ordre = Vec::with_capacity(n);
        while let Some((_, k)) = file.pop_first() {
            let l: Vec<usize> = std::mem::take(&mut voisins[k]).into_iter().collect();
            for &a in &l {
                file.remove(&(voisins[a].len(), a));
                voisins[a].remove(&k);
                voisins[a].extend(l.iter().copied().filter(|b| *b != a));
                lignes[a].extend(l.iter().copied());
                file.insert((voisins[a].len(), a));
            }
            ordre.push((k, l));
        }
        let mut termes = 0;
        let lignes: Vec<Vec<(u32, u32)>> = lignes.into_iter().map(|l| l.into_iter().map(|c| {
            termes += 1;
            (c as u32, termes as u32 - 1)
        }).collect()).collect();
        let mut m = Creux { n, lignes, etapes: Vec::new(), termes };
        m.etapes = ordre.into_iter().map(|(k, l)| Etape {
            k,
            diagonale: m.place(k, k),
            voisins: l.iter().map(|a| (*a, m.place(k, *a), m.place(*a, k))).collect(),
            croise: l.iter().flat_map(|a| l.iter().map(|b| m.place(*a, *b) as u32).collect::<Vec<_>>()).collect(),
        }).collect();
        m
    }
    /// Le nombre de termes : la taille des valeurs a remplir.
    pub fn termes(&self) -> usize {
        self.termes
    }
    pub fn place(&self, ligne: usize, colonne: usize) -> usize {
        let l = &self.lignes[ligne];
        l[l.binary_search_by_key(&(colonne as u32), |x| x.0).expect("un terme hors du motif")].1 as usize
    }
    /// a x = b, en place : `b` devient x.
    pub fn resoudre(&self, a: &mut [f64], b: &mut [f64]) -> bool {
        for e in &self.etapes {
            let p = a[e.diagonale];
            if p.abs() < 1e-30 || !p.is_finite() {
                return false;
            }
            let d = e.voisins.len();
            for (i, (l, _, bas)) in e.voisins.iter().enumerate() {
                let f = a[*bas] / p;
                if f == 0.0 {
                    continue;
                }
                b[*l] -= f * b[e.k];
                for (j, (_, haut, _)) in e.voisins.iter().enumerate() {
                    a[e.croise[i * d + j] as usize] -= f * a[*haut];
                }
            }
        }
        for e in self.etapes.iter().rev() {
            let s: f64 = e.voisins.iter().map(|(c, haut, _)| a[*haut] * b[*c]).sum();
            b[e.k] = (b[e.k] - s) / a[e.diagonale];
        }
        b.iter().all(|x| x.is_finite())
    }
    /// La meme matrice, pleine.
    pub fn pleine(&self, a: &[f64]) -> Vec<f64> {
        let mut p = vec![0.0; self.n * self.n];
        for (l, t) in self.lignes.iter().enumerate() {
            for (c, k) in t {
                p[l * self.n + *c as usize] = a[*k as usize];
            }
        }
        p
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_inconnues() {
        let mut a = vec![0.0, 2.0, 1.0, 1e6, 0.0, 3e6, 1.0, 1.0, 1.0];
        let mut b = vec![7.0, 10e6, 6.0];
        assert!(resoudre(&mut a, &mut b));
        for (x, v) in b.iter().zip([1.0, 2.0, 3.0]) {
            assert!((x - v).abs() < 1e-9);
        }
        assert!(!resoudre(&mut [1.0, 1.0, 1.0, 1.0], &mut [1.0, 2.0]));
    }

    /// La creuse et la pleine disent la meme chose, sur un reseau au hasard avec des inductances (des termes negatifs).
    #[test]
    fn la_creuse_et_la_pleine() {
        let n = 60;
        let mut g = 7u64;
        let mut hasard = || {
            g = g.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (g >> 33) as f64 / (1u64 << 31) as f64
        };
        let liens: Vec<(usize, usize, f64)> = (0..140).map(|_| ((hasard() * 50.0) as usize, (hasard() * 50.0) as usize, 10f64.powf(hasard() * 8.0 - 4.0))).filter(|l| l.0 != l.1).collect();
        let bob: Vec<(usize, usize, usize)> = (50..60).map(|k| (k, (hasard() * 25.0) as usize, 25 + (hasard() * 25.0) as usize)).collect();
        let m = Creux::nouveau(n, liens.iter().map(|l| (l.0, l.1)).chain(bob.iter().flat_map(|b| [(b.0, b.1), (b.0, b.2)])));
        let mut a = vec![0.0; m.termes()];
        for (x, y, v) in &liens {
            a[m.place(*x, *x)] += v;
            a[m.place(*y, *y)] += v;
            a[m.place(*x, *y)] -= v;
            a[m.place(*y, *x)] -= v;
        }
        for (k, x, y) in &bob {
            for (c, s) in [(x, 1.0), (y, -1.0)] {
                a[m.place(*c, *k)] += s;
                a[m.place(*k, *c)] += s;
            }
            a[m.place(*k, *k)] = -0.01 - 100.0 * *k as f64;
        }
        for k in 0..50 {
            a[m.place(k, k)] += 1e-3;
        }
        let b: Vec<f64> = (0..n).map(|k| k as f64 - 20.0).collect();
        let (mut p, mut x, mut y) = (m.pleine(&a), b.clone(), b);
        assert!(resoudre(&mut p, &mut x) && m.resoudre(&mut a, &mut y));
        let grand = x.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        assert!(x.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-6 * grand));
    }
}
