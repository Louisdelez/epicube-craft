//! La mecanique d'un corps articule : un chassis, et ce qui tourne dessus par un palier (une roue, une direction qui porte sa roue,
//! une helice). Les masses, les inerties et les efforts se comptent autour d'un point du chassis, dans ses axes (vecteurs a six
//! composantes, Featherstone) : l'elan d'une helice qui vire, le poids d'une roue au bout de sa fourche en decoulent.
//!
//! Ce qui se touche (le sol, une butee, une courroie) est une liaison : elle donne juste l'impulsion qu'il faut, dans ses limites
//! (Coulomb), et toutes se resolvent ensemble (Gauss-Seidel projete).
use crate::geometrie::*;

pub type M3 = [[f64; 3]; 3];
/// Une rotation et une vitesse, ou un couple et une force : les trois premieres composantes, puis les trois autres.
pub type V6 = [f64; 6];

pub const UN: M3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[inline]
pub fn par(m: &M3, v: V3) -> V3 {
    [scalaire(m[0], v), scalaire(m[1], v), scalaire(m[2], v)]
}
/// Par la transposee : l'inverse d'une rotation.
#[inline]
pub fn retour(m: &M3, v: V3) -> V3 {
    [0, 1, 2].map(|k| m[0][k] * v[0] + m[1][k] * v[1] + m[2][k] * v[2])
}
#[inline]
pub fn produit(a: &M3, b: &M3) -> M3 {
    [0, 1, 2].map(|i| [0, 1, 2].map(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j]))
}
#[inline]
pub fn transposee(a: &M3) -> M3 {
    [0, 1, 2].map(|i| [a[0][i], a[1][i], a[2][i]])
}
/// La rotation d'un angle autour d'un axe unite.
#[inline]
pub fn rotation(u: V3, angle: f64) -> M3 {
    transposee(&[0, 1, 2].map(|k| pivote(axe(k), u, angle)))
}

/// Un quaternion (w, x, y, z) : l'orientation d'un corps dans le monde.
pub type Q = [f64; 4];

#[inline]
pub fn matrice(q: Q) -> M3 {
    let [w, x, y, z] = q;
    [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)],
        [2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)],
        [2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y)],
    ]
}
/// `b` d'abord, puis `a`.
#[inline]
pub fn compose(a: Q, b: Q) -> Q {
    let q = [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ];
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt();
    q.map(|x| x / n)
}
/// Le quaternion d'une rotation : son axe fois son angle.
pub fn tourne_de(v: V3) -> Q {
    let a = norme(v);
    let (s, c) = (0.5 * a).sin_cos();
    let k = if a > 1e-9 { s / a } else { 0.5 };
    [c, v[0] * k, v[1] * k, v[2] * k]
}
/// Le quaternion d'une matrice de rotation.
#[inline]
pub fn quaternion(m: &M3) -> Q {
    let t = m[0][0] + m[1][1] + m[2][2];
    let q = if t > 0.0 {
        [1.0 + t, m[2][1] - m[1][2], m[0][2] - m[2][0], m[1][0] - m[0][1]]
    } else if m[0][0] > m[1][1] && m[0][0] > m[2][2] {
        [m[2][1] - m[1][2], 1.0 + m[0][0] - m[1][1] - m[2][2], m[0][1] + m[1][0], m[0][2] + m[2][0]]
    } else if m[1][1] > m[2][2] {
        [m[0][2] - m[2][0], m[0][1] + m[1][0], 1.0 + m[1][1] - m[0][0] - m[2][2], m[1][2] + m[2][1]]
    } else {
        [m[1][0] - m[0][1], m[0][2] + m[2][0], m[1][2] + m[2][1], 1.0 + m[2][2] - m[0][0] - m[1][1]]
    };
    let n = q.iter().map(|x| x * x).sum::<f64>().sqrt();
    q.map(|x| x / n)
}

/// La masse d'un groupe rigide, son centre, son inertie autour de lui (dans la grille de la machine, a l'arret).
#[derive(Clone, Copy, Debug, Default)]
pub struct Inertie {
    pub masse: f64,
    pub centre: V3,
    pub i: M3,
}

impl Inertie {
    /// Ajoute une masse : son centre, et son inertie autour de lui.
    pub fn ajoute(&mut self, o: &Inertie) {
        let m = self.masse + o.masse;
        if m <= 0.0 {
            return;
        }
        let c = fois(plus(fois(self.centre, self.masse), fois(o.centre, o.masse)), 1.0 / m);
        let mut i = [[0.0; 3]; 3];
        for x in [&*self, o] {
            let d = moins(x.centre, c);
            let d2 = scalaire(d, d);
            for (a, l) in i.iter_mut().enumerate() {
                for (b, v) in l.iter_mut().enumerate() {
                    *v += x.i[a][b] + x.masse * (if a == b { d2 } else { 0.0 } - d[a] * d[b]);
                }
            }
        }
        *self = Inertie { masse: m, centre: c, i };
    }
    #[inline]
    pub fn point(masse: f64, centre: V3) -> Inertie {
        Inertie { masse, centre, i: [[0.0; 3]; 3] }
    }
    /// Une boite pleine, de ces cotes.
    pub fn boite(masse: f64, centre: V3, c: V3) -> Inertie {
        let k = masse / 12.0;
        let mut i = [[0.0; 3]; 3];
        for a in 0..3 {
            i[a][a] = k * (c[(a + 1) % 3].powi(2) + c[(a + 2) % 3].powi(2));
        }
        Inertie { masse, centre, i }
    }
}

/// Un groupe rigide. Le premier est le chassis ; les autres tournent autour de `axe`, qui passe par `centre`, sur leur porteur.
#[derive(Clone, Debug, Default)]
pub struct Membre {
    pub porteur: usize,
    pub axe: V3,
    pub centre: V3,
    pub inertie: Inertie,
}

/// La masse vue du point d'ou tout se compte : m, m c, et l'inertie autour de ce point.
#[derive(Clone, Copy, Debug, Default)]
struct Spatiale {
    m: f64,
    h: V3,
    i: M3,
}
impl Spatiale {
    fn fois(&self, v: &V6) -> V6 {
        let (w, u) = coupe(v);
        joint(plus(par(&self.i, w), vectoriel(self.h, u)), moins(fois(u, self.m), vectoriel(self.h, w)))
    }
    /// La vitesse que donne cet elan.
    fn resout(&self, f: &V6) -> V6 {
        let mut a = [[0.0; 7]; 6];
        for k in 0..6 {
            let mut e = [0.0; 6];
            e[k] = 1.0;
            let c = self.fois(&e);
            for i in 0..6 {
                a[i][k] = c[i];
            }
            a[k][6] = f[k];
        }
        for k in 0..6 {
            let d = a[k][k].max(1e-12);
            for i in 0..6 {
                if i != k {
                    let x = a[i][k] / d;
                    for j in k..7 {
                        a[i][j] -= x * a[k][j];
                    }
                }
            }
        }
        std::array::from_fn(|k| a[k][6] / a[k][k].max(1e-12))
    }
    fn plus(&mut self, o: &Spatiale) {
        self.m += o.m;
        self.h = plus(self.h, o.h);
        for a in 0..3 {
            for b in 0..3 {
                self.i[a][b] += o.i[a][b];
            }
        }
    }
}

#[inline]
pub fn coupe(v: &V6) -> (V3, V3) {
    ([v[0], v[1], v[2]], [v[3], v[4], v[5]])
}
#[inline]
pub fn joint(a: V3, b: V3) -> V6 {
    [a[0], a[1], a[2], b[0], b[1], b[2]]
}
fn mult(a: &V6, b: &V6) -> f64 {
    (0..6).map(|k| a[k] * b[k]).sum()
}
#[inline]
fn somme(a: &V6, b: &V6, k: f64) -> V6 {
    std::array::from_fn(|i| a[i] + k * b[i])
}
/// Une force `f` au point `p` : son effet autour de l'origine.
#[inline]
pub fn force_en(p: V3, f: V3) -> V6 {
    joint(vectoriel(p, f), f)
}
fn croise(v: &V6, s: &V6) -> V6 {
    let ((w, u), (sw, su)) = (coupe(v), coupe(s));
    joint(vectoriel(w, sw), plus(vectoriel(w, su), vectoriel(u, sw)))
}
fn croise_force(v: &V6, f: &V6) -> V6 {
    let ((w, u), (t, g)) = (coupe(v), coupe(f));
    joint(plus(vectoriel(w, t), vectoriel(u, g)), vectoriel(w, g))
}

/// Ou est chaque groupe, dans les axes du chassis, depuis l'origine.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub r: M3,
    pub t: V3,
}
impl Place {
    #[inline]
    pub fn point(&self, p: V3) -> V3 {
        plus(par(&self.r, p), self.t)
    }
}

/// Une liaison : ce qu'elle lit des vitesses, la vitesse qu'elle veut, et les impulsions qu'elle peut donner.
#[derive(Clone, Debug, Default)]
pub struct Ligne {
    pub j: Vec<f64>,
    pub(super) m: Vec<f64>,
    pub(super) d: f64,
    /// La vitesse visee, et combien elle cede (souplesse).
    pub vise: f64,
    pub mou: f64,
    pub min: f64,
    pub max: f64,
    /// Un frottement : la ligne qui presse, et son coefficient. `couple` : la ligne d'apres est l'autre sens du meme glissement.
    pub presse: Option<(usize, f64)>,
    pub couple: bool,
    pub lambda: f64,
    /// D'ou reprendre au pas suivant.
    pub cle: u64,
}

impl Ligne {
    /// Une fois preparee : la masse qu'elle sent.
    pub fn masse_vue(&self) -> f64 {
        self.d
    }
}

/// Le corps entier, et son mouvement.
#[derive(Clone, Debug, Default)]
pub struct Corps {
    pub membres: Vec<Membre>,
    /// Le point du chassis d'ou tout se compte (dans la grille), ou il est dans le monde, et comment le corps est tourne.
    pub origine: V3,
    pub ou: V3,
    pub q: Q,
    /// La rotation et la vitesse de ce point, dans les axes du chassis ; puis les angles et les vitesses des autres groupes.
    pub v: V6,
    pub angles: Vec<f64>,
    pub vitesses: Vec<f64>,
    /// Une masse d'eau que le corps entraine, le long de chacun de ses axes (kg).
    pub ajoutee: V3,
    places: Vec<Place>,
    s: Vec<V6>,
    inerties: Vec<Spatiale>,
    /// Le tout, d'un bloc.
    base: Spatiale,
    /// La matrice des masses, factorisee (Cholesky).
    l: Vec<f64>,
    n: usize,
}

impl Corps {
    pub fn neuf(membres: Vec<Membre>, origine: V3, ou: V3, q: Q) -> Corps {
        let n = membres.len() - 1;
        Corps { membres, origine, ou, q, angles: vec![0.0; n], vitesses: vec![0.0; n], ..Default::default() }
    }
    pub fn places(&self) -> &[Place] {
        &self.places
    }
    pub fn masse(&self) -> f64 {
        self.membres.iter().map(|m| m.inertie.masse).sum()
    }
    /// Le centre de gravite, dans les axes du chassis, depuis l'origine.
    pub fn gravite(&self) -> V3 {
        let (mut m, mut c) = (0.0, [0.0; 3]);
        for (x, p) in self.membres.iter().zip(&self.places) {
            m += x.inertie.masse;
            c = plus(c, fois(p.point(x.inertie.centre), x.inertie.masse));
        }
        fois(c, 1.0 / m.max(1e-9))
    }
    /// Un point des axes du chassis, dans le monde.
    pub fn monde(&self, p: V3) -> V3 {
        plus(self.ou, par(&matrice(self.q), p))
    }
    /// La vitesse d'un point du groupe `k`, dans les axes du chassis.
    #[inline]
    pub fn vitesse(&self, k: usize, p: V3) -> V3 {
        let (w, u) = coupe(&self.elan_de(k));
        plus(u, vectoriel(w, p))
    }
    /// La vitesse de rotation de ce groupe, dans les axes du chassis.
    pub fn tour_de(&self, k: usize) -> V3 {
        coupe(&self.elan_de(k)).0
    }
    fn elan_de(&self, mut k: usize) -> V6 {
        let mut v = self.v;
        while k != 0 {
            v = somme(&v, &self.s[k - 1], self.vitesses[k - 1]);
            k = self.membres[k].porteur;
        }
        v
    }

    /// Place les groupes a leurs angles, et factorise la matrice des masses.
    pub fn placer(&mut self) {
        let k = self.membres.len();
        self.places.clear();
        self.places.push(Place { r: UN, t: fois(self.origine, -1.0) });
        self.s.clear();
        for i in 1..k {
            let m = &self.membres[i];
            let p = self.places[m.porteur];
            let tour = rotation(m.axe, self.angles[i - 1]);
            let (r, c) = (produit(&p.r, &tour), p.point(m.centre));
            self.places.push(Place { r, t: moins(c, par(&r, m.centre)) });
            let a = par(&p.r, m.axe);
            self.s.push(joint(a, vectoriel(c, a)));
        }
        self.inerties = self.membres.iter().zip(&self.places).map(|(m, p)| {
            let (x, c) = (&m.inertie, p.point(m.inertie.centre));
            let mut i = produit(&produit(&p.r, &x.i), &transposee(&p.r));
            let c2 = scalaire(c, c);
            for a in 0..3 {
                for b in 0..3 {
                    i[a][b] += x.masse * (if a == b { c2 } else { 0.0 } - c[a] * c[b]);
                }
            }
            Spatiale { m: x.masse, h: fois(c, x.masse), i }
        }).collect();
        // Ce que chaque groupe porte avec lui.
        let mut porte = self.inerties.clone();
        for i in (1..k).rev() {
            let x = porte[i];
            porte[self.membres[i].porteur].plus(&x);
        }
        self.base = porte[0];
        let n = 5 + k;
        let mut m = vec![0.0; n * n];
        for a in 0..6 {
            let mut e = [0.0; 6];
            e[a] = 1.0;
            let c = porte[0].fois(&e);
            for b in 0..6 {
                m[b * n + a] = c[b];
            }
        }
        for a in 0..3 {
            m[(3 + a) * n + 3 + a] += self.ajoutee[a];
        }
        for i in 1..k {
            let f = porte[i].fois(&self.s[i - 1]);
            for b in 0..6 {
                m[(5 + i) * n + b] = f[b];
            }
            let mut a = i;
            while a != 0 {
                m[(5 + i) * n + 5 + a] = mult(&f, &self.s[a - 1]);
                a = self.membres[a].porteur;
            }
        }
        // Cholesky, dans le triangle du bas (un porteur vient toujours avant ce qu'il porte).
        for i in 0..n {
            for j in 0..=i {
                let mut x = m[i * n + j];
                for z in 0..j {
                    x -= m[i * n + z] * m[j * n + z];
                }
                m[i * n + j] = if i == j { x.max(1e-9).sqrt() } else { x / m[j * n + j] };
            }
        }
        self.l = m;
        self.n = n;
    }

    /// Ce que ces impulsions changent aux vitesses.
    pub fn repond(&self, f: &mut [f64]) {
        let n = self.n;
        for i in 0..n {
            for j in 0..i {
                f[i] -= self.l[i * n + j] * f[j];
            }
            f[i] /= self.l[i * n + i];
        }
        for i in (0..n).rev() {
            for j in i + 1..n {
                f[i] -= self.l[j * n + i] * f[j];
            }
            f[i] /= self.l[i * n + i];
        }
    }

    /// L'elan qu'il faut pour changer seul la vitesse d'un groupe, tout le reste suivant (kg m2).
    pub fn inertie_vue(&self, k: usize) -> f64 {
        let mut f = vec![0.0; self.n];
        f[5 + k] = 1.0;
        self.repond(&mut f);
        1.0 / f[5 + k].max(1e-12)
    }

    /// Les accelerations que donnent ces efforts (par groupe, autour de l'origine) et ces couples sur les paliers, au mouvement `v`.
    fn accelere(&self, v: &[f64], efforts: &[V6], couples: &[f64]) -> Vec<f64> {
        let k = self.membres.len();
        let base: V6 = std::array::from_fn(|i| v[i]);
        let (mut vit, mut acc) = (vec![base], vec![[0.0; 6]]);
        let mut f: Vec<V6> = Vec::with_capacity(k);
        for i in 0..k {
            if i > 0 {
                let p = self.membres[i].porteur;
                let sq = self.s[i - 1].map(|x| x * v[5 + i]);
                let x = somme(&vit[p], &sq, 1.0);
                acc.push(somme(&acc[p], &croise(&x, &sq), 1.0));
                vit.push(x);
            }
            let ia = self.inerties[i].fois(&acc[i]);
            let gyro = croise_force(&vit[i], &self.inerties[i].fois(&vit[i]));
            f.push(std::array::from_fn(|z| efforts[i][z] - ia[z] - gyro[z]));
        }
        let mut r = vec![0.0; self.n];
        for i in (1..k).rev() {
            r[5 + i] = mult(&self.s[i - 1], &f[i]) + couples[i - 1];
            let x = f[i];
            let p = self.membres[i].porteur;
            f[p] = somme(&f[p], &x, 1.0);
        }
        r[..6].copy_from_slice(&f[0]);
        self.repond(&mut r);
        r
    }

    pub fn mouvement(&self) -> Vec<f64> {
        self.v.iter().chain(&self.vitesses).copied().collect()
    }
    pub fn poser(&mut self, v: &[f64]) {
        self.v.copy_from_slice(&v[..6]);
        self.vitesses.copy_from_slice(&v[6..]);
    }

    /// Le mouvement au bout de `h` secondes, sans les liaisons (au point milieu : une toupie garde son elan).
    pub fn pousse(&self, efforts: &[V6], couples: &[f64], h: f64) -> Vec<f64> {
        let v = self.mouvement();
        let a = self.accelere(&v, efforts, couples);
        let m: Vec<f64> = v.iter().zip(&a).map(|(v, a)| v + 0.5 * h * a).collect();
        let a = self.accelere(&m, efforts, couples);
        v.iter().zip(&a).map(|(v, a)| v + h * a).collect()
    }

    /// Ce que lit une liaison au point `p` du groupe `k`, dans la direction `d` (axes du chassis).
    pub fn lit(&self, k: usize, p: V3, d: V3) -> Vec<f64> {
        self.lit6(k, &force_en(p, d))
    }
    /// De meme, pour sa rotation autour de `u`.
    pub fn lit_tour(&self, k: usize, u: V3) -> Vec<f64> {
        self.lit6(k, &joint(u, [0.0; 3]))
    }
    fn lit6(&self, mut k: usize, f: &V6) -> Vec<f64> {
        let mut j = vec![0.0; self.n];
        j[..6].copy_from_slice(f);
        while k != 0 {
            j[5 + k] = mult(&self.s[k - 1], f);
            k = self.membres[k].porteur;
        }
        j
    }
    /// La vitesse que lit cette liaison, au mouvement qu'il a.
    pub fn lit_vitesse(&self, j: &[f64]) -> f64 {
        self.v.iter().chain(&self.vitesses).zip(j).map(|(a, b)| a * b).sum()
    }
    pub fn vide(&self) -> Vec<f64> {
        vec![0.0; self.n]
    }

    /// Prepare une liaison ; elle ne sert a rien si rien ne lui repond.
    pub fn preparer(&self, l: &mut Ligne) {
        l.m = l.j.clone();
        self.repond(&mut l.m);
        let d: f64 = l.j.iter().zip(&l.m).map(|(a, b)| a * b).sum::<f64>() + l.mou;
        l.d = if d > 1e-12 { 1.0 / d } else { 0.0 };
    }

    /// Resout toutes les liaisons ensemble, sur ces vitesses.
    pub fn resoudre(v: &mut [f64], lignes: &mut [Ligne], tours: usize) {
        fn bouge(v: &mut [f64], m: &[f64], k: f64) {
            if k != 0.0 {
                v.iter_mut().zip(m).for_each(|(v, m)| *v += k * m);
            }
        }
        for l in lignes.iter() {
            bouge(v, &l.m, l.lambda);
        }
        for _ in 0..tours {
            let mut reste = 0.0f64;
            let mut i = 0;
            while i < lignes.len() {
                let presse = lignes[i].presse.map(|(n, mu)| mu * lignes[n].lambda.abs());
                let pas = |l: &Ligne, v: &[f64]| {
                    let u: f64 = l.j.iter().zip(v).map(|(a, b)| a * b).sum();
                    l.lambda + l.d * (l.vise - u - l.mou * l.lambda)
                };
                if lignes[i].couple {
                    // Les deux sens d'un glissement : leur somme reste dans le cercle.
                    let avant = [lignes[i].lambda, lignes[i + 1].lambda];
                    let mut x = [pas(&lignes[i], v), pas(&lignes[i + 1], v)];
                    let (n, max) = (x[0].hypot(x[1]), presse.unwrap_or(f64::INFINITY));
                    if n > max {
                        x = x.map(|a| a * max / n);
                    }
                    for z in 0..2 {
                        lignes[i + z].lambda = x[z];
                        bouge(v, &lignes[i + z].m, x[z] - avant[z]);
                        reste = reste.max((x[z] - avant[z]).abs());
                    }
                    i += 2;
                    continue;
                }
                let l = &lignes[i];
                let (min, max) = presse.map_or((l.min, l.max), |p| (-p, p));
                let neuf = pas(l, v).clamp(min, max);
                let d = neuf - l.lambda;
                bouge(v, &lignes[i].m, d);
                lignes[i].lambda = neuf;
                reste = reste.max(d.abs());
                i += 1;
            }
            if reste < 1e-7 {
                break;
            }
        }
    }

    /// Avance les places de `h` secondes, au mouvement qu'il a.
    pub fn avancer(&mut self, h: f64) {
        let (w, u) = coupe(&self.v);
        let mi = compose(self.q, tourne_de(fois(w, 0.5 * h)));
        self.ou = plus(self.ou, fois(par(&matrice(mi), u), h));
        self.q = compose(self.q, tourne_de(fois(w, h)));
        for (a, v) in self.angles.iter_mut().zip(&self.vitesses) {
            *a += v * h;
        }
    }

    /// Un pas entier : ces efforts (sur chaque groupe, autour de l'origine) et ces couples de palier pendant `h` secondes, puis les
    /// liaisons. Son elan, dans le monde, ne change que de ce que le dehors lui a donne : ce que la rotation des axes laisse
    /// d'ecart, on le lui rend. `libre` : rien ne le touche, il suit la moyenne de ses deux vitesses.
    pub fn pas(&mut self, efforts: &[V6], couples: &[f64], lignes: &mut [Ligne], libre: bool, tours: usize, h: f64) {
        let mut v = self.pousse(efforts, couples, h);
        lignes.iter_mut().for_each(|l| self.preparer(l));
        Corps::resoudre(&mut v, lignes, tours);
        let r = matrice(self.q);
        let r0 = r;
        let milieu = |b: &Spatiale| fois(b.h, 1.0 / b.m);
        let c0 = milieu(&self.base);
        // Le tour qu'il a sur lui-meme se compte autour de son centre de masse : sa vitesse, si grande qu'elle soit, n'y entre pas.
        let autour = |(l, p): (V3, V3), c: V3| (moins(l, vectoriel(c, p)), p);
        let (l0, p0) = autour(coupe(&self.elan()), c0);
        let mut recu = [0.0; 6];
        efforts.iter().for_each(|f| recu = somme(&recu, f, h));
        for l in lignes.iter() {
            for (a, j) in recu.iter_mut().zip(&l.j) {
                *a += l.lambda * j;
            }
        }
        let (t, f) = autour(coupe(&recu), c0);
        let (l1, p1, avant) = (par(&r, plus(l0, t)), par(&r, plus(p0, f)), plus(self.ou, par(&r, c0)));
        // Libre, il suit la moyenne de ses deux vitesses (le calcul y gagne un ordre) ; ce qui touche suit la derniere, qui tient
        // compte de ses appuis.
        if libre {
            let mi: Vec<f64> = self.mouvement().iter().zip(&v).map(|(a, b)| 0.5 * (a + b)).collect();
            self.poser(&mi);
            self.avancer(h);
            self.poser(&v);
        } else {
            self.poser(&v);
            self.avancer(h);
        }
        self.placer();
        if self.ajoutee == [0.0; 3] {
            let r = matrice(self.q);
            let c = milieu(&self.base);
            if libre {
                // Et ce centre file tout droit, comme le veut son elan.
                let v = fois(plus(par(&r0, p0), p1), 0.5 / self.base.m);
                self.ou = moins(plus(avant, fois(v, h)), par(&r, c));
            }
            let l2 = plus(l1, vectoriel(par(&r, c), p1));
            let voulu = joint(retour(&r, l2), retour(&r, p1));
            let d = somme(&voulu, &self.elan(), -1.0);
            // La base seule rend l'ecart ; ce qui tourne dessus garde sa vitesse.
            let d = self.base.resout(&d);
            self.v = somme(&self.v, &d, 1.0);
        }
    }
    /// Sa quantite de mouvement autour de l'origine, dans les axes du chassis.
    fn elan(&self) -> V6 {
        let mut s = [0.0; 6];
        for (k, i) in self.inerties.iter().enumerate() {
            s = somme(&s, &i.fois(&self.elan_de(k)), 1.0);
        }
        s
    }

    /// L'energie de son mouvement (J), sa quantite de mouvement et son moment autour de l'origine du monde.
    pub fn bilan(&self) -> (f64, V3, V3) {
        let r = matrice(self.q);
        let (mut e, mut p, mut l) = (0.0, [0.0; 3], [0.0; 3]);
        for (k, i) in self.inerties.iter().enumerate() {
            let v = self.elan_de(k);
            let f = i.fois(&v);
            e += 0.5 * mult(&v, &f);
            let (a, b) = coupe(&f);
            (l, p) = (plus(l, a), plus(p, b));
        }
        let p = par(&r, p);
        (e, p, plus(par(&r, l), vectoriel(self.ou, p)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seul(i: V3) -> Corps {
        let mut m = Inertie::point(2.0, [0.0; 3]);
        for k in 0..3 {
            m.i[k][k] = i[k];
        }
        Corps::neuf(vec![Membre { inertie: m, ..Default::default() }], [0.0; 3], [0.0; 3], [1.0, 0.0, 0.0, 0.0])
    }

    #[test]
    fn les_quaternions_et_les_matrices_se_repondent() {
        for k in 0..40 {
            let v = [(k as f64).sin() * 2.9, (k as f64 * 1.7).cos() * 1.3, k as f64 * 0.05];
            let q = tourne_de(v);
            let m = matrice(q);
            let u = unite(v);
            for a in 0..3 {
                let (x, y) = (par(&m, axe(a)), pivote(axe(a), u, norme(v)));
                assert!(norme(moins(x, y)) < 1e-12);
                assert!(norme(moins(retour(&m, x), axe(a))) < 1e-12);
            }
            let p = quaternion(&m);
            assert!((p.iter().zip(&q).map(|(a, b)| a * b).sum::<f64>().abs() - 1.0).abs() < 1e-12);
        }
    }

    /// Une raquette lancee autour de son axe moyen se retourne d'elle-meme (Djanibekov) : son elan et son energie n'en changent pas.
    #[test]
    fn une_raquette_se_retourne() {
        let mut c = seul([1.0, 2.0, 3.0]);
        c.v = joint([0.01, 5.0, 0.0], [1.0, 0.0, 0.0]);
        c.placer();
        let avant = c.bilan();
        let (mut envers, h) = (0.0f64, 2e-3);
        for _ in 0..10_000 {

            c.pas(&[[0.0; 6]], &[], &mut [], true, 0, h);
            envers = envers.min(c.v[1]);
        }
        let apres = c.bilan();
        assert!(envers < -4.9, "elle s'est retournee : {envers}");
        assert!((apres.0 / avant.0 - 1.0).abs() < 1e-3, "{avant:?} {apres:?}");
        assert!(norme(moins(apres.1, avant.1)) / norme(avant.1) < 1e-9, "{avant:?} {apres:?}");
        assert!(norme(moins(apres.2, avant.2)) / norme(avant.2) < 1e-9, "{avant:?} {apres:?}");
    }

    /// Une toupie penchee tourne autour de la verticale : m g l / (I w).
    #[test]
    fn une_toupie_precesse() {
        // Un disque d'un kilo au bout d'un bras de dix centimetres, tenu par une rotule a l'origine.
        let (m, r, l, w) = (1.0, 0.1, 0.1, 300.0);
        let mut i = Inertie::point(m, [l, 0.0, 0.0]);
        let (axe_, travers) = (0.5 * m * r * r, 0.25 * m * r * r);
        (i.i[0][0], i.i[1][1], i.i[2][2]) = (axe_, travers, travers);
        let mut c = Corps::neuf(vec![Membre { inertie: i, ..Default::default() }], [0.0; 3], [0.0; 3], [1.0, 0.0, 0.0, 0.0]);
        let precession = m * 9.81 * l / (axe_ * w);
        c.v[0] = w;
        c.v[1..3].copy_from_slice(&[precession, 0.0]);
        let (h, mut t) = (2e-4, 0.0);
        c.placer();
        while t < 1.0 {
            let bas = retour(&matrice(c.q), [0.0, -9.81 * m, 0.0]);
            // La rotule : le point d'appui ne bouge pas.
            let mut rot: Vec<Ligne> = (0..3).map(|k| Ligne { j: c.lit(0, [0.0; 3], axe(k)), min: -1e9, max: 1e9, ..Default::default() }).collect();
            c.pas(&[force_en([l, 0.0, 0.0], bas)], &[], &mut rot, false, 60, h);
            t += h;
        }
        let bras = par(&matrice(c.q), [1.0, 0.0, 0.0]);
        let angle = (-bras[2]).atan2(bras[0]);
        assert!((angle / precession - 1.0).abs() < 0.03, "{angle} pour {precession} ; {bras:?}");
        assert!(bras[1].abs() < 0.05);
    }

    /// Un volant qu'on lance sur son palier fait tourner le chassis a l'envers : le moment du tout reste nul.
    #[test]
    fn un_volant_se_lance_contre_son_chassis() {
        let chassis = Membre { inertie: Inertie::boite(50.0, [0.0; 3], [1.0, 0.5, 2.0]), ..Default::default() };
        let volant = Membre { porteur: 0, axe: [0.0, 1.0, 0.0], centre: [0.3, 0.5, 0.0], inertie: Inertie::boite(5.0, [0.3, 0.5, 0.0], [0.4, 0.1, 0.4]) };
        // Et un petit rotor porte par le volant, d'un autre axe.
        let petit = Membre { porteur: 1, axe: [1.0, 0.0, 0.0], centre: [0.4, 0.6, 0.0], inertie: Inertie::boite(1.0, [0.45, 0.6, 0.0], [0.1, 0.3, 0.3]) };
        let mut c = Corps::neuf(vec![chassis, volant, petit], [0.1, 0.0, 0.0], [5.0, 3.0, 1.0], tourne_de([0.3, 0.2, 0.1]));
        c.placer();
        let h = 1e-3;
        let mut travail = 0.0;
        for n in 0..2000 {
            let couples = if n < 1000 { [4.0, 1.0] } else { [0.0, 0.0] };
            let avant = c.vitesses.clone();
            c.pas(&[[0.0; 6]; 3], &couples, &mut [], true, 0, h);
            travail += (0..2).map(|k| couples[k] * 0.5 * (avant[k] + c.vitesses[k]) * h).sum::<f64>();
        }
        let (e, p, l) = c.bilan();
        assert!(c.vitesses[0] > 20.0 && c.v[1] < -0.15, "{:?} {:?}", c.vitesses, c.v);
        assert!(norme(p) < 1e-9 && norme(l) < 1e-9, "{p:?} {l:?}");
        assert!((e / travail - 1.0).abs() < 0.01, "{e} J pour {travail}");
    }
}
