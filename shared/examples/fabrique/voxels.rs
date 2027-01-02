//! Des formes aux cubes : les boites d'un modele, les faces d'un bloc, un dessin en epaisseur.
use crate::entrees::{Boite, Col, Entrees};
use shared::blocks::{self as bl, Shape, Tile, B};

/// Une unite de couleur : tous les cubes qu'elle peint changent de matiere ensemble.
#[derive(Clone, Debug)]
pub struct Unite {
    pub col: Col,
    pub metal: bool,
    pub grain: bool,
}
#[derive(Clone)]
pub struct Vox {
    pub d: [usize; 3],
    /// 0 : l'air ; sinon le rang de l'unite, plus un.
    pub c: Vec<u16>,
    pub u: Vec<Unite>,
}
impl Vox {
    pub fn neuf(d: [usize; 3]) -> Vox {
        Vox { d, c: vec![0; d.iter().product()], u: Vec::new() }
    }
    pub fn i(&self, p: [usize; 3]) -> usize {
        p[0] + self.d[0] * (p[2] + self.d[2] * p[1])
    }
    pub fn p(&self, i: usize) -> [usize; 3] {
        [i % self.d[0], i / (self.d[0] * self.d[2]), i / self.d[0] % self.d[2]]
    }
    pub fn plein(&self, p: [i32; 3]) -> bool {
        (0..3).all(|k| p[k] >= 0 && (p[k] as usize) < self.d[k]) && self.c[self.i(p.map(|x| x as usize))] != 0
    }
    pub fn compte(&self) -> usize {
        self.c.iter().filter(|c| **c != 0).count()
    }
    /// De bout en bout, dans son plus long sens (cubes).
    pub fn etendue(&self) -> usize {
        let l: Vec<[usize; 3]> = (0..self.c.len()).filter(|i| self.c[*i] != 0).map(|i| self.p(i)).collect();
        (0..3).filter_map(|k| Some(l.iter().map(|p| p[k]).max()? - l.iter().map(|p| p[k]).min()? + 1)).max().unwrap_or(1)
    }
    pub fn surface(&self, i: usize) -> bool {
        let p = self.p(i).map(|x| x as i32);
        shared::science::geometrie::FACES.iter().any(|f| !self.plein([p[0] + f[0], p[1] + f[1], p[2] + f[2]]))
    }
    /// Le numero de cette couleur, a peu de chose pres.
    pub fn unite(&mut self, u: Unite) -> u16 {
        if let Some(k) = self.u.iter().position(|v| v.metal == u.metal && v.grain == u.grain && (0..3).all(|k| (v.col[k] - u.col[k]).abs() < 7.0)) {
            return k as u16 + 1;
        }
        self.u.push(u);
        self.u.len() as u16
    }
    /// Vide l'interieur, en gardant une peau d'un cube.
    pub fn creuser(&mut self) {
        let dedans: Vec<usize> = (0..self.c.len()).filter(|i| self.c[*i] != 0 && !self.surface(*i)).collect();
        dedans.into_iter().for_each(|i| self.c[i] = 0);
    }
}

fn tourne_inverse(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    // Le conjugue du quaternion.
    let (x, y, z, w) = (-q[0], -q[1], -q[2], q[3]);
    let t = [2.0 * (y * v[2] - z * v[1]), 2.0 * (z * v[0] - x * v[2]), 2.0 * (x * v[1] - y * v[0])];
    [v[0] + w * t[0] + y * t[2] - z * t[1], v[1] + w * t[1] + z * t[0] - x * t[2], v[2] + w * t[2] + x * t[1] - y * t[0]]
}
fn tourne(q: [f32; 4], v: [f32; 3]) -> [f32; 3] {
    tourne_inverse([-q[0], -q[1], -q[2], q[3]], v)
}

/// Un modele d'objet, sur `n` cubes dans sa plus grande longueur. `plats` : ce que l'on ne garde pas (un reflet, une ligne peinte).
pub fn du_kit(l: &[Boite], n: usize) -> Vox {
    let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
    for x in l {
        for k in 0..8 {
            let v = tourne(x.q, std::array::from_fn(|i| if k >> i & 1 == 1 { x.s[i] / 2.0 } else { -x.s[i] / 2.0 }));
            (0..3).for_each(|i| (a[i], b[i]) = (a[i].min(x.c[i] + v[i]), b[i].max(x.c[i] + v[i])));
        }
    }
    let long = (0..3).map(|k| b[k] - a[k]).fold(0.1, f32::max);
    let pas = long / n as f32;
    let d: [usize; 3] = std::array::from_fn(|k| (((b[k] - a[k]) / pas - 0.15).ceil().max(1.0) as usize).min(n + 1));
    // Centre le modele sur sa grille.
    let o: [f32; 3] = std::array::from_fn(|k| (a[k] + b[k]) / 2.0 - d[k] as f32 * pas / 2.0);
    let mut v = Vox::neuf(d);
    for x in l {
        let u = v.unite(Unite { col: x.col, metal: x.motif == "Metal" || x.motif == "Speck", grain: x.motif == "Grain" });
        let demi: [f32; 3] = std::array::from_fn(|k| (x.s[k] / 2.0).max(pas * 0.5) + 1e-3);
        for i in 0..v.c.len() {
            let p = v.p(i);
            let q = std::array::from_fn(|k| o[k] + (p[k] as f32 + 0.5) * pas - x.c[k]);
            let r = tourne_inverse(x.q, q);
            if (0..3).all(|k| r[k].abs() <= demi[k]) {
                v.c[i] = u;
            }
        }
    }
    v
}

/// Un dessin de seize pixels, en epaisseur : debout (de face), ou couche.
pub fn du_dessin(e: &Entrees, t: Tile, couche: bool) -> Vox {
    let d = &e.tuiles[&t];
    let mut v = Vox::neuf(if couche { [16, 1, 16] } else { [16, 16, 1] });
    for (k, c) in d.iter().enumerate() {
        if let Some(c) = c {
            let u = v.unite(Unite { col: *c, metal: false, grain: false });
            let i = v.i(if couche { [k % 16, 0, k / 16] } else { [k % 16, 15 - k / 16, 0] });
            v.c[i] = u;
        }
    }
    v
}

type Boites = Vec<([f32; 6], [Tile; 6])>;
/// Ce que montre un bloc : ses boites et leurs tuiles ; une porte et un lit ont deux moities.
fn boites(b: B) -> (Boites, [f32; 3]) {
    let six = |m: u8| -> [Tile; 6] { std::array::from_fn(|f| bl::tile(b, m, f)) };
    match bl::shape(b) {
        Shape::Door => {
            let p = |y: f32, m: u8| ([0.0, y, 0.0, 1.0, y + 1.0, 3.0 / 16.0], six(m));
            (vec![p(0.0, 0), p(1.0, bl::DOOR_UPPER)], [1.0, 2.0, 1.0])
        }
        Shape::Bed => {
            let mut l = Vec::new();
            for (m, z) in [(0u8, 0.0f32), (bl::BED_HEAD, 1.0)] {
                for (bx, t, _) in bl::parts(b, m) {
                    l.push((bx, t, z));
                }
            }
            // Le sens du chevet : la moitie dont les boites sont la plus haute a l'est ou au sud ; on les met bout a bout le long de z.
            (l.into_iter().map(|(x, t, z)| ([x[0], x[1], x[2] + z, x[3], x[4], x[5] + z], t)).collect(), [1.0, 1.0, 2.0])
        }
        Shape::Candle | Shape::Shelf | Shape::Bamboo | Shape::Bush | Shape::Leaf | Shape::Pod | Shape::MossyMat => {
            let l: Boites = bl::parts(b, 0).into_iter().map(|(x, t, _)| (x, t)).collect();
            let (mut a, mut z) = ([0.0f32; 3], [1.0f32; 3]);
            for (x, _) in &l {
                (0..3).for_each(|k| (a[k], z[k]) = (a[k].min(x[k]), z[k].max(x[k + 3])));
            }
            let l = l.into_iter().map(|(x, t)| (std::array::from_fn(|k| x[k] - a[k % 3]), t)).collect();
            (l, std::array::from_fn(|k| z[k] - a[k]))
        }
        Shape::Banner => {
            // Une hampe de deux metres, sa traverse, son etoffe.
            let t = six(0);
            (vec![([0.44, 0.0, 0.44, 0.56, 2.0, 0.56], t), ([0.0, 1.85, 0.44, 1.0, 1.95, 0.56], t), ([0.06, 0.2, 0.56, 0.94, 1.85, 0.62], t)], [1.0, 2.0, 1.0])
        }
        Shape::Fence | Shape::Wall | Shape::Pane => (bl::boxes(b, 0, false, |dx, dz| if dz == 0 && dx != 0 { b } else { bl::AIR }).into_iter().map(|x| (x, six(0))).collect(), [1.0; 3]),
        Shape::Cube => (vec![([0.0, 0.0, 0.0, 1.0, 1.0, 1.0], six(0))], [1.0; 3]),
        _ => (bl::boxes(b, 0, false, |_, _| bl::AIR).into_iter().map(|x| (x, six(0))).collect(), [1.0; 3]),
    }
}

/// La couleur d'une face en ce point (0 a 1 dans le bloc).
fn point(e: &Entrees, t: Tile, f: usize, p: [f32; 3], large: usize) -> Option<Col> {
    let d = e.tuiles.get(&t)?;
    let fr = |x: f32| (x - x.floor()).clamp(0.0, 0.999);
    let (u, v) = match f {
        0 => (1.0 - fr(p[2]), 1.0 - fr(p[1])),
        1 => (fr(p[2]), 1.0 - fr(p[1])),
        2 | 3 => (fr(p[0]), fr(p[2])),
        4 => (fr(p[0]), 1.0 - fr(p[1])),
        _ => (1.0 - fr(p[0]), 1.0 - fr(p[1])),
    };
    // La moyenne des pixels que couvre un cube.
    let (x0, y0) = ((u * 16.0) as usize / large * large, (v * 16.0) as usize / large * large);
    let (mut s, mut n) = ([0.0; 3], 0.0);
    for y in y0..(y0 + large).min(16) {
        for x in x0..(x0 + large).min(16) {
            if let Some(c) = d[y * 16 + x] {
                n += 1.0;
                (0..3).for_each(|k| s[k] += c[k]);
            }
        }
    }
    (n > 0.0).then(|| s.map(|x: f32| x / n))
}

/// Un bloc du jeu, en cubes de `large` seiziemes. Les faces portent les couleurs de leur texture.
pub fn du_bloc(e: &Entrees, b: B, large: usize) -> Vox {
    let (l, taille) = boites(b);
    let cote = large as f32 / 16.0;
    let d: [usize; 3] = taille.map(|x| ((x / cote).round() as usize).max(1));
    let mut v = Vox::neuf(d);
    for (bx, t) in &l {
        // Une boite trop mince prend l'epaisseur d'un cube, du cote ou elle est.
        let mut a = [0i32; 3];
        let mut z = [0i32; 3];
        for k in 0..3 {
            let (x0, x1) = (bx[k] / cote, bx[k + 3] / cote);
            a[k] = (x0 + 0.5).floor() as i32;
            z[k] = (x1 + 0.5).floor() as i32;
            if z[k] <= a[k] {
                a[k] = ((x0 + x1) / 2.0).floor() as i32;
                z[k] = a[k] + 1;
            }
            a[k] = a[k].clamp(0, d[k] as i32 - 1);
            z[k] = z[k].clamp(a[k] + 1, d[k] as i32);
        }
        for y in a[1]..z[1] {
            for zz in a[2]..z[2] {
                for x in a[0]..z[0] {
                    let p = [x, y, zz];
                    // La face que l'on voit d'abord : le devant, le dessus, les cotes, le dos, le dessous.
                    let f = [(4, p[2] == z[2] - 1), (2, p[1] == z[1] - 1), (0, p[0] == z[0] - 1), (1, p[0] == a[0]), (5, p[2] == a[2]), (3, p[1] == a[1])].into_iter().find(|f| f.1).map(|f| f.0);
                    let c = [0, 1, 2].map(|k| (p[k] as f32 + 0.5) * cote);
                    let col = match f {
                        Some(f) => point(e, t[f], f, c, large).or_else(|| (0..6).find_map(|g| point(e, t[g], f, c, large))),
                        None => None,
                    };
                    let col = col.unwrap_or_else(|| e.tuiles.get(&t[4]).map_or([128.0; 3], crate::entrees::moyenne));
                    let u = v.unite(Unite { col, metal: false, grain: false });
                    let i = v.i(p.map(|x| x as usize));
                    v.c[i] = u;
                }
            }
        }
    }
    v
}
/// Le plus gros cube qui garde la forme de ce bloc (seiziemes).
pub fn large_pour(b: B) -> usize {
    let (l, _) = boites(b);
    let volume = |l: &Boites| l.iter().map(|(x, _)| ((x[3] - x[0]) * (x[4] - x[1]) * (x[5] - x[2])).max(0.0)).sum::<f32>();
    let vrai = volume(&l).max(1e-4);
    for large in [4usize, 2, 1] {
        let c = large as f32 / 16.0;
        let juste = l.iter().all(|(x, _)| (0..6).all(|k| ((x[k] / c) - (x[k] / c).round()).abs() < 0.13));
        let mince = l.iter().any(|(x, _)| (0..3).any(|k| x[k + 3] - x[k] < 0.55 * c));
        let n = vrai / c.powi(3);
        if (juste && !mince || large == 1) && (n >= 10.0 || large == 1) {
            return large;
        }
    }
    1
}
