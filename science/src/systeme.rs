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

/// a x = b, pour toute une matrice `b` de `n` lignes : elle devient x.
pub fn diviser(a: &mut [f64], b: &mut [f64], n: usize) -> bool {
    for k in 0..n {
        let m = a[k * n..(k + 1) * n].iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if m == 0.0 {
            return false;
        }
        a[k * n..(k + 1) * n].iter_mut().chain(&mut b[k * n..(k + 1) * n]).for_each(|x| *x /= m);
    }
    for k in 0..n {
        let p = (k..n).max_by(|i, j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs())).unwrap();
        if a[p * n + k].abs() < 1e-15 {
            return false;
        }
        if p != k {
            (0..n).for_each(|c| {
                a.swap(p * n + c, k * n + c);
                b.swap(p * n + c, k * n + c);
            });
        }
        let d = 1.0 / a[k * n + k];
        a[k * n..(k + 1) * n].iter_mut().chain(&mut b[k * n..(k + 1) * n]).for_each(|x| *x *= d);
        for i in (0..n).filter(|i| *i != k) {
            let f = a[i * n + k];
            if f == 0.0 {
                continue;
            }
            for c in k..n {
                a[i * n + c] -= f * a[k * n + c];
            }
            for c in 0..n {
                b[i * n + c] -= f * b[k * n + c];
            }
        }
    }
    b.iter().all(|x| x.is_finite())
}

/// Une matrice presque vide, comme celle d'un circuit : chaque noeud n'y touche que ses voisins. L'ordre ou les inconnues
/// s'eliminent (la moins liee d'abord) et la place de chaque terme se preparent une fois ; resoudre ne fait plus que des
/// additions. La matrice d'un circuit a inductances est quasi definie : elle se resout dans n'importe quel ordre, sans pivot.
#[derive(Clone, Default)]
pub struct Creux {
    n: usize,
    /// De chaque ligne : (colonne, place), dans l'ordre des colonnes.
    lignes: Vec<Vec<(u32, u32)>>,
    etapes: Vec<Etape>,
    termes: usize,
}

#[derive(Clone)]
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
        Creux::sans(n, liens, &vec![false; n])
    }
    /// La meme, ou les inconnues de `restent` ne s'eliminent pas : `eliminer` laisse entre elles un systeme plus petit, qui dit
    /// la meme chose.
    pub fn sans(n: usize, liens: impl IntoIterator<Item = (usize, usize)>, restent: &[bool]) -> Creux {
        use std::collections::BTreeSet;
        let mut voisins = vec![BTreeSet::new(); n];
        for (a, b) in liens {
            if a != b {
                voisins[a].insert(b);
                voisins[b].insert(a);
            }
        }
        let mut lignes: Vec<BTreeSet<usize>> = voisins.iter().enumerate().map(|(k, v)| v.iter().copied().chain([k]).collect()).collect();
        let mut file: BTreeSet<(usize, usize)> = (0..n).filter(|k| !restent[*k]).map(|k| (voisins[k].len(), k)).collect();
        let mut ordre = Vec::with_capacity(n);
        while let Some((_, k)) = file.pop_first() {
            let l: Vec<usize> = std::mem::take(&mut voisins[k]).into_iter().collect();
            for &a in &l {
                file.remove(&(voisins[a].len(), a));
                voisins[a].remove(&k);
                voisins[a].extend(l.iter().copied().filter(|b| *b != a));
                lignes[a].extend(l.iter().copied());
                if !restent[a] {
                    file.insert((voisins[a].len(), a));
                }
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
    /// Les termes d'une ligne : (colonne, place).
    pub fn ligne(&self, k: usize) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.lignes[k].iter().map(|x| (x.0 as usize, x.1 as usize))
    }
    /// a x = b, en place : `b` devient x.
    pub fn resoudre(&self, a: &mut [f64], b: &mut [f64]) -> bool {
        self.eliminer(a, b) && {
            self.remonter(a, b);
            b.iter().all(|x| x.is_finite())
        }
    }
    pub fn eliminer(&self, a: &mut [f64], b: &mut [f64]) -> bool {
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
        true
    }
    /// Un autre second membre, par la meme elimination (`a` : apres `eliminer`).
    pub fn reduire(&self, a: &[f64], b: &mut [f64]) {
        for e in &self.etapes {
            let f = b[e.k] / a[e.diagonale];
            if f != 0.0 {
                e.voisins.iter().for_each(|(l, _, bas)| b[*l] -= f * a[*bas]);
            }
        }
    }
    /// Ce que valent les inconnues eliminees, une fois les autres connues.
    pub fn remonter(&self, a: &[f64], b: &mut [f64]) {
        for e in self.etapes.iter().rev() {
            let s: f64 = e.voisins.iter().map(|(c, haut, _)| a[*haut] * b[*c]).sum();
            b[e.k] = (b[e.k] - s) / a[e.diagonale];
        }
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

/// Les valeurs propres d'une matrice pleine (parts reelle et imaginaire) : equilibree, mise en forme de Hessenberg, puis la methode
/// QR a double decalage de Francis. Rien si elle ne converge pas.
pub fn valeurs_propres(a: &mut [f64], n: usize) -> Option<Vec<(f64, f64)>> {
    let m = |i: usize, j: usize| i * n + j;
    // Des lignes et des colonnes de meme taille : les volts et les amperes se comparent.
    for _ in 0..30 {
        let mut fini = true;
        for i in 0..n {
            let (mut c, mut r) = (0.0, 0.0);
            for j in (0..n).filter(|j| *j != i) {
                c += a[m(j, i)].abs();
                r += a[m(i, j)].abs();
            }
            if c == 0.0 || r == 0.0 {
                continue;
            }
            let f = 2f64.powi((0.5 * (r / c).log2()).round() as i32);
            if (c * f + r / f) < 0.95 * (c + r) {
                fini = false;
                for j in 0..n {
                    a[m(i, j)] /= f;
                }
                for j in 0..n {
                    a[m(j, i)] *= f;
                }
            }
        }
        if fini {
            break;
        }
    }
    for k in 1..n.saturating_sub(1) {
        let p = (k..n).max_by(|x, y| a[m(*x, k - 1)].abs().total_cmp(&a[m(*y, k - 1)].abs())).unwrap();
        let x = a[m(p, k - 1)];
        if x == 0.0 {
            continue;
        }
        if p != k {
            (k - 1..n).for_each(|j| a.swap(m(p, j), m(k, j)));
            (0..n).for_each(|j| a.swap(m(j, p), m(j, k)));
        }
        for i in k + 1..n {
            let y = a[m(i, k - 1)] / x;
            if y != 0.0 {
                a[m(i, k - 1)] = 0.0;
                (k..n).for_each(|j| a[m(i, j)] -= y * a[m(k, j)]);
                (0..n).for_each(|j| a[m(j, k)] += y * a[m(j, i)]);
            }
        }
    }
    let norme: f64 = (0..n).flat_map(|i| (i.saturating_sub(1)..n).map(move |j| (i, j))).map(|(i, j)| a[m(i, j)].abs()).sum();
    let mut l = vec![(0.0, 0.0); n];
    let (mut fin, mut t) = (n as isize - 1, 0.0);
    while fin >= 0 {
        let nn = fin as usize;
        let mut tours = 0;
        loop {
            // Un terme sous la diagonale, assez petit pour couper la matrice en deux.
            let mut bas = nn;
            while bas > 0 {
                let mut s = a[m(bas - 1, bas - 1)].abs() + a[m(bas, bas)].abs();
                if s == 0.0 {
                    s = norme;
                }
                if a[m(bas, bas - 1)].abs() <= 1e-16 * s {
                    a[m(bas, bas - 1)] = 0.0;
                    break;
                }
                bas -= 1;
            }
            let mut x = a[m(nn, nn)];
            if bas == nn {
                l[nn] = (x + t, 0.0);
                fin -= 1;
                break;
            }
            let mut y = a[m(nn - 1, nn - 1)];
            let mut w = a[m(nn, nn - 1)] * a[m(nn - 1, nn)];
            if bas == nn - 1 {
                let p = 0.5 * (y - x);
                let q = p * p + w;
                let z = q.abs().sqrt();
                x += t;
                if q >= 0.0 {
                    let z = p + z.copysign(p);
                    l[nn - 1] = (x + z, 0.0);
                    l[nn] = (if z != 0.0 { x - w / z } else { x }, 0.0);
                } else {
                    l[nn - 1] = (x + p, z);
                    l[nn] = (x + p, -z);
                }
                fin -= 2;
                break;
            }
            tours += 1;
            if tours > 60 {
                return None;
            }
            if tours % 10 == 0 {
                t += x;
                (0..=nn).for_each(|i| a[m(i, i)] -= x);
                let s = a[m(nn, nn - 1)].abs() + a[m(nn - 1, nn - 2)].abs();
                (x, y) = (0.75 * s, 0.75 * s);
                w = -0.4375 * s * s;
            }
            let (mut p, mut q, mut r);
            let mut k0 = nn - 2;
            loop {
                let z = a[m(k0, k0)];
                let (rr, ss) = (x - z, y - z);
                p = (rr * ss - w) / a[m(k0 + 1, k0)] + a[m(k0, k0 + 1)];
                q = a[m(k0 + 1, k0 + 1)] - z - rr - ss;
                r = a[m(k0 + 2, k0 + 1)];
                let s = p.abs() + q.abs() + r.abs();
                (p, q, r) = (p / s, q / s, r / s);
                if k0 == bas {
                    break;
                }
                let u = a[m(k0, k0 - 1)].abs() * (q.abs() + r.abs());
                let v = p.abs() * (a[m(k0 - 1, k0 - 1)].abs() + z.abs() + a[m(k0 + 1, k0 + 1)].abs());
                if u <= 1e-16 * v {
                    break;
                }
                k0 -= 1;
            }
            for i in k0 + 2..=nn {
                a[m(i, i - 2)] = 0.0;
                if i > k0 + 2 {
                    a[m(i, i - 3)] = 0.0;
                }
            }
            for k in k0..nn {
                if k != k0 {
                    p = a[m(k, k - 1)];
                    q = a[m(k + 1, k - 1)];
                    r = if k + 1 != nn { a[m(k + 2, k - 1)] } else { 0.0 };
                    x = p.abs() + q.abs() + r.abs();
                    if x != 0.0 {
                        (p, q, r) = (p / x, q / x, r / x);
                    }
                }
                let s = (p * p + q * q + r * r).sqrt().copysign(p);
                if s == 0.0 {
                    continue;
                }
                if k == k0 {
                    if bas != k0 {
                        a[m(k, k - 1)] = -a[m(k, k - 1)];
                    }
                } else {
                    a[m(k, k - 1)] = -s * x;
                }
                p += s;
                x = p / s;
                y = q / s;
                let z = r / s;
                q /= p;
                r /= p;
                for j in k..=nn {
                    let mut e = a[m(k, j)] + q * a[m(k + 1, j)];
                    if k + 1 != nn {
                        e += r * a[m(k + 2, j)];
                        a[m(k + 2, j)] -= e * z;
                    }
                    a[m(k + 1, j)] -= e * y;
                    a[m(k, j)] -= e * x;
                }
                for i in bas..=nn.min(k + 3) {
                    let mut e = x * a[m(i, k)] + y * a[m(i, k + 1)];
                    if k + 1 != nn {
                        e += z * a[m(i, k + 2)];
                        a[m(i, k + 2)] -= e * r;
                    }
                    a[m(i, k + 1)] -= e * q;
                    a[m(i, k)] -= e;
                }
            }
        }
    }
    l.iter().all(|x| x.0.is_finite() && x.1.is_finite()).then_some(l)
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
    /// Des valeurs connues : la matrice compagne d'un polynome, et une rotation.
    #[test]
    fn des_valeurs_propres() {
        // (x - 1)(x - 2)(x + 3)(x2 + x + 1) = x5 + x4 - 6 x3 + 0 x2 - x + 6... : ses racines se retrouvent.
        let racines = [(1.0, 0.0), (2.0, 0.0), (-3.0, 0.0), (-0.5, 0.75f64.sqrt()), (-0.5, -(0.75f64.sqrt()))];
        let mut c = vec![(1.0f64, 0.0f64)];
        for r in racines {
            let mut d = vec![(0.0, 0.0); c.len() + 1];
            for (k, x) in c.iter().enumerate() {
                d[k].0 += x.0;
                d[k].1 += x.1;
                d[k + 1].0 -= x.0 * r.0 - x.1 * r.1;
                d[k + 1].1 -= x.0 * r.1 + x.1 * r.0;
            }
            c = d;
        }
        let n = 5;
        let mut a = vec![0.0; n * n];
        for k in 0..n {
            a[k] = -c[k + 1].0;
            if k + 1 < n {
                a[(k + 1) * n + k] = 1.0;
            }
        }
        let l = valeurs_propres(&mut a, n).unwrap();
        for r in racines {
            assert!(l.iter().any(|x| (x.0 - r.0).abs() < 1e-9 && (x.1 - r.1).abs() < 1e-9), "{r:?} manque dans {l:?}");
        }
    }
}
