//! Les pieces d'une machine, lisses : des caisses, des cuves tournees, des tubes, des roues. Une scene se dessine en unites de cinq
//! centimetres, le sol a zero ; chaque matiere garde son dessin, et la lumiere vient d'en haut a gauche.
use crate::gfx::{Vtx, NO_TINT};
use glam::{Mat4, Vec3};
use shared::blocks::Tile;
use shared::science::matieres;

/// Ce dont une piece est faite : son dessin, s'il y en a un, et sa couleur.
#[derive(Clone, Copy)]
pub struct Mat {
    tuile: Option<Tile>,
    c: [f32; 4],
    /// Il eclaire de lui-meme.
    luit: f32,
}
/// Une matiere du jeu, avec son dessin.
pub fn mat(mot: &str) -> Mat {
    let k = matieres::rang(mot).unwrap_or(2);
    Mat { tuile: Some(shared::apport::T_SCIENCE + k as Tile), c: [1.0; 4], luit: 0.0 }
}
/// Le dessin d'une face de bloc.
pub fn tuile(t: Tile) -> Mat {
    Mat { tuile: Some(t), c: [1.0; 4], luit: 0.0 }
}
/// Du fer de forgeron : gris, un peu bleu.
pub fn acier() -> Mat {
    mat("fer").teinte(0.62, 0.64, 0.69)
}
/// Une couleur unie.
pub fn uni(r: f32, g: f32, b: f32) -> Mat {
    Mat { tuile: None, c: [r, g, b, 1.0], luit: 0.0 }
}
impl Mat {
    pub fn teinte(self, r: f32, g: f32, b: f32) -> Mat {
        Mat { c: [self.c[0] * r, self.c[1] * g, self.c[2] * b, self.c[3]], ..self }
    }
    pub fn luit(self, k: f32) -> Mat {
        Mat { luit: k, ..self }
    }
    pub fn voile(self, a: f32) -> Mat {
        Mat { c: [self.c[0], self.c[1], self.c[2], a], ..self }
    }
    /// Sa couleur, chauffee a tant de degres.
    pub fn chaud(self, t: f32) -> Mat {
        match crate::pieces::lueur((t + 273.15).clamp(1.0, 6e4) as u16) {
            Some((c, k)) if k > 0.0 => {
                let k = k.sqrt();
                let m = |z: usize| self.c[z] + (c[z] as f32 / 255.0 - self.c[z]) * k;
                Mat { tuile: if k > 0.6 { None } else { self.tuile }, c: [m(0), m(1), m(2), self.c[3]], luit: self.luit.max(k) }
            }
            _ => self,
        }
    }
}
/// Une tuile tous les tant d'unites.
const MAILLE: f32 = 8.0;

pub struct Meca {
    pub v: Vec<Vtx>,
    /// La ou se posent les pieces qui suivent.
    pub m: Mat4,
}
impl Default for Meca {
    fn default() -> Self {
        Meca { v: Vec::new(), m: Mat4::IDENTITY }
    }
}
impl Meca {
    /// Dessine ce qui suit dans un autre repere.
    pub fn dans(&mut self, m: Mat4, f: impl FnOnce(&mut Meca)) {
        let avant = self.m;
        self.m = avant * m;
        f(self);
        self.m = avant;
    }
    /// Un quadrilatere : ses coins, vers ou chacun regarde, sa place dans le dessin (en unites).
    pub fn quad(&mut self, p: [Vec3; 4], n: [Vec3; 4], uv: [[f32; 2]; 4], mat: Mat) {
        let blanc = crate::ui::Ui::white();
        let uv = match mat.tuile.map(crate::atlas::tile_uv) {
            Some((u, v)) => uv.map(|q| [u + q[0].clamp(0.01, 0.99) / 32.0, v + q[1].clamp(0.01, 0.99) / 32.0]),
            None => [blanc; 4],
        };
        self.pan(p, n, uv, mat);
    }
    /// De meme, avec le dessin pris n'importe ou dans l'atlas : une etoffe, une carte, la peau d'une bete.
    pub fn pan(&mut self, p: [Vec3; 4], n: [Vec3; 4], uv: [[f32; 2]; 4], mat: Mat) {
        let v: [Vtx; 4] = std::array::from_fn(|k| {
            let n = self.m.transform_vector3(n[k]).normalize_or(Vec3::Y);
            let jour = 0.44 + 0.50 * n.dot(Vec3::new(-0.42, 0.80, 0.43)).max(0.0) + 0.16 * n.dot(Vec3::new(0.75, 0.10, 0.62)).max(0.0);
            let s = (jour + (1.0 - jour) * mat.luit).min(1.0);
            Vtx { pos: self.m.transform_point3(p[k]).to_array(), uv: uv[k], color: std::array::from_fn(|z| ((mat.c[z] * if z < 3 { s } else { 1.0 }).clamp(0.0, 1.0) * 255.0) as u8), light: [255; 4], tint: NO_TINT }
        });
        for k in [0, 1, 2, 0, 2, 3] {
            self.v.push(v[k]);
        }
    }
    /// Un rectangle plat, son dessin repete : un coin, ses deux cotes.
    pub fn plan(&mut self, o: Vec3, u: Vec3, v: Vec3, mat: Mat) {
        let n = u.cross(v).normalize_or(Vec3::Y);
        let (lu, lv) = (u.length(), v.length());
        if mat.tuile.is_none() {
            return self.quad([o, o + u, o + u + v, o + v], [n; 4], [[0.0; 2]; 4], mat);
        }
        let (nu, nv) = ((lu / MAILLE).ceil().max(1.0) as usize, (lv / MAILLE).ceil().max(1.0) as usize);
        for i in 0..nu {
            for j in 0..nv {
                let (a, b) = (i as f32 * MAILLE, (i as f32 * MAILLE + MAILLE).min(lu));
                let (c, d) = (j as f32 * MAILLE, (j as f32 * MAILLE + MAILLE).min(lv));
                let p = |x: f32, y: f32| o + u * (x / lu) + v * (y / lv);
                let (fu, fv) = ((b - a) / MAILLE, (d - c) / MAILLE);
                self.quad([p(a, c), p(b, c), p(b, d), p(a, d)], [n; 4], [[0.0, fv], [fu, fv], [fu, 0.0], [0.0, 0.0]], mat);
            }
        }
    }
    /// Une caisse, d'un coin a l'autre, ses aretes a peine cassees.
    pub fn boite(&mut self, a: impl Into<Vec3>, b: impl Into<Vec3>, mat: Mat) {
        let (a, b): (Vec3, Vec3) = (a.into(), b.into());
        let d = b - a;
        let (x, y, z) = (Vec3::X * d.x, Vec3::Y * d.y, Vec3::Z * d.z);
        self.plan(a + z, x, y, mat);
        self.plan(a + x, -x, y, mat);
        self.plan(a + x + z, -z, y, mat);
        self.plan(a, z, y, mat);
        self.plan(a + y + z, x, -z, mat);
        self.plan(a, x, z, mat);
    }
    /// Un rectangle de l'atlas (u, v du haut a gauche, puis du bas a droite) tendu entre un coin du bas et ses deux cotes, vu des deux faces.
    pub fn toile(&mut self, o: Vec3, u: Vec3, v: Vec3, [u0, v0, u1, v1]: [f32; 4], mat: Mat) {
        let n = u.cross(v).normalize_or(Vec3::Y);
        let uv = [[u0, v1], [u1, v1], [u1, v0], [u0, v0]];
        self.pan([o, o + u, o + u + v, o + v], [n; 4], uv, mat);
        let (d, w) = (-n * 0.02, [uv[1], uv[0], uv[3], uv[2]]);
        self.pan([o + u + d, o + d, o + v + d, o + u + v + d], [-n; 4], w, mat);
    }
    /// Un pave de modele, tourne autour de son centre : ses six faces dans l'atlas, ou sa couleur.
    pub fn pave(&mut self, c: Vec3, q: glam::Quat, h: Vec3, uv: Option<&[[f32; 4]; 6]>, mat: Mat) {
        let blanc = crate::ui::Ui::white();
        for (f, (n, coins)) in crate::mesh::FACES.iter().enumerate() {
            let n = q * Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32);
            let p = coins.map(|k| c + q * ((Vec3::from(k) * 2.0 - Vec3::ONE) * h));
            let uv = std::array::from_fn(|k| {
                let [a, b] = crate::mesh::UVS[k];
                uv.map_or(blanc, |r| [r[f][0] + a * (r[f][2] - r[f][0]), r[f][1] + b * (r[f][3] - r[f][1])])
            });
            self.pan(p, [n; 4], uv, mat);
        }
    }
    /// Une bete ou une personne, telle qu'on la voit dans le monde (un bloc fait vingt unites) : `pas`, ou en est sa marche.
    pub fn corps(&mut self, m: &crate::models::Model, pas: f32) {
        use glam::{EulerRot, Quat};
        for p in m.parts.iter().filter(|p| p.plain()) {
            let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
            if p.leg != 0 {
                q = Quat::from_rotation_x(pas.sin() * 0.6 * p.leg as f32) * q;
            }
            self.pave(p.pivot + q * (p.c - p.pivot), q, p.h, Some(&p.uv), uni(1.0, 1.0, 1.0));
        }
    }
    /// Une piece tournee autour d'un axe : ses rayons et ses hauteurs, du bas vers le haut.
    pub fn tour(&mut self, o: impl Into<Vec3>, axe: Vec3, profil: &[(f32, f32)], mat: Mat) {
        self.arc(o, axe, profil, (0.0, 1.0), mat);
    }
    /// La meme, sur une part de tour seulement.
    pub fn arc(&mut self, o: impl Into<Vec3>, axe: Vec3, profil: &[(f32, f32)], (de, a): (f32, f32), mat: Mat) {
        let o: Vec3 = o.into();
        let h = axe.normalize_or(Vec3::Y);
        let u = if h.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(h).normalize() };
        let w = u.cross(h);
        let large = profil.iter().map(|p| p.0).fold(0.0, f32::max);
        let n = (((large * 6.0).clamp(10.0, 40.0)) * (a - de)).ceil().max(2.0) as usize;
        let tours = (large * std::f32::consts::TAU / MAILLE).round().max(1.0);
        let mut long = 0.0;
        for q in profil.windows(2) {
            let ((r0, y0), (r1, y1)) = (q[0], q[1]);
            let pente = (r1 - r0).hypot(y1 - y0);
            if pente < 1e-5 {
                continue;
            }
            let (nr, nh) = ((y1 - y0) / pente, -(r1 - r0) / pente);
            for k in 0..n {
                let t = |k: usize| (de + (a - de) * k as f32 / n as f32) * std::f32::consts::TAU;
                let c = |k: usize| u * t(k).cos() + w * t(k).sin();
                let (c0, c1) = (c(k), c(k + 1));
                let p = |c: Vec3, r: f32, y: f32| o + c * r + h * y;
                let nn = |c: Vec3| c * nr + h * nh;
                let x = |k: usize| (de + (a - de) * k as f32 / n as f32) * tours;
                let (x0, x1) = (x(k).fract(), x(k).fract() + (x(k + 1) - x(k)));
                let (v0, v1) = ((long / MAILLE).fract(), (long / MAILLE).fract() + (pente / MAILLE).min(1.0));
                self.quad([p(c0, r0, y0), p(c1, r0, y0), p(c1, r1, y1), p(c0, r1, y1)], [nn(c0), nn(c1), nn(c1), nn(c0)], [[x0, 1.0 - v0], [x1, 1.0 - v0], [x1, 1.0 - v1], [x0, 1.0 - v1]], mat);
            }
            long += pente;
        }
    }
    /// Un cylindre plein, d'un point a l'autre.
    pub fn tube(&mut self, a: impl Into<Vec3>, b: impl Into<Vec3>, r: f32, mat: Mat) {
        let (a, b): (Vec3, Vec3) = (a.into(), b.into());
        let l = (b - a).length();
        self.tour(a, b - a, &[(0.0, 0.0), (r, 0.0), (r, l), (0.0, l)], mat);
    }
    /// Une boule.
    pub fn boule(&mut self, o: impl Into<Vec3>, r: f32, mat: Mat) {
        let p: Vec<(f32, f32)> = (0..=8).map(|k| { let t = k as f32 / 8.0 * std::f32::consts::PI; (t.sin() * r, -t.cos() * r) }).collect();
        self.tour(o, Vec3::Y, &p, mat);
    }
    /// Un volant : sa jante, son moyeu, ses rayons, tourne de `angle`.
    pub fn volant(&mut self, o: impl Into<Vec3>, axe: Vec3, (r, e): (f32, f32), angle: f32, rayons: usize, mat: Mat) {
        let o: Vec3 = o.into();
        let h = axe.normalize_or(Vec3::X);
        self.tour(o - h * e / 2.0, h, &[(r - e, 0.0), (r, 0.0), (r, e), (r - e, e), (r - e, 0.0)], mat);
        self.tour(o - h * e * 0.8, h, &[(0.0, 0.0), (e * 1.2, 0.0), (e * 1.2, e * 1.6), (0.0, e * 1.6)], mat);
        let u = if h.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(h).normalize() };
        let w = u.cross(h);
        for k in 0..rayons {
            let t = angle + k as f32 / rayons as f32 * std::f32::consts::TAU;
            let d = u * t.cos() + w * t.sin();
            self.tube(o + d * e * 0.6, o + d * (r - e * 0.5), e * 0.28, mat);
        }
    }
    /// Une manivelle : son bras et sa poignee, tournes de `angle`. Rend ou est sa poignee.
    pub fn manivelle(&mut self, o: impl Into<Vec3>, axe: Vec3, r: f32, angle: f32) -> Vec3 {
        let o: Vec3 = o.into();
        let h = axe.normalize_or(Vec3::X);
        let u = if h.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(h).normalize() };
        let d = u * angle.cos() + u.cross(h) * angle.sin();
        let (fer, bois) = (acier(), mat("chene"));
        self.tube(o - h * 0.5, o + h * 0.9, 0.75, fer);
        self.tube(o + h * 0.3, o + h * 0.3 + d * r, 0.42, fer);
        let p = o + d * r;
        self.tube(p, p + h * 0.8, 0.3, fer);
        self.tour(p + h * 0.8, h, &[(0.0, 0.0), (0.6, 0.1), (0.75, 1.2), (0.6, 2.6), (0.0, 2.8)], bois);
        p + h * 2.0
    }
}

// ---- Ce qui bouge dans l'air ----

fn part(k: usize, z: i32) -> f32 {
    crate::pixels::art::rnd(k as i32 * 7 + z, z * 13, 9001)
}
/// Des langues de feu sur ces pieds : `force` va de zero a un et demi.
pub fn flammes(out: &mut Vec<Vtx>, pieds: &[Vec3], t: f32, vers: Vec3, force: f32, chaude: f32) {
    let cote = Vec3::Y.cross(vers).normalize_or(Vec3::X);
    for (k, pied) in pieds.iter().enumerate() {
        let h = |z: i32| part(k, z);
        let vie = (t * (1.3 + h(3)) + h(4) * 9.0).fract();
        let danse = (t * (5.0 + 4.0 * h(3)) + 20.0 * h(4)).sin();
        let (large, monte) = (0.5 + 0.5 * h(6), (2.0 + 3.6 * h(7)) * force * (0.55 + 0.45 * danse) * (1.0 - 0.4 * vie));
        let pointe = *pied + Vec3::Y * monte.max(0.4) + cote * danse * 0.5;
        let (a, z) = ([1.0, 0.82, 0.38 + 0.4 * chaude, 0.72], [1.0, 0.36 + 0.3 * chaude, 0.08, 0.0]);
        let coeur = [1.0, 0.95, 0.75, 0.85];
        super::four::quad(out, [*pied - cote * large, *pied + cote * large, pointe, pointe], [a, a, z, z]);
        let m = pied.lerp(pointe, 0.55);
        super::four::quad(out, [*pied - cote * large * 0.45, *pied + cote * large * 0.45, m, m], [coeur, coeur, a, a]);
    }
}
/// Des bouffees rondes qui montent de la et s'effacent : de la vapeur (blanche) ou de la fumee (grise).
pub fn bouffees(out: &mut Vec<Vtx>, de: &[Vec3], t: f32, vers: Vec3, (haut, large): (f32, f32), c: [f32; 4]) {
    let cote = Vec3::Y.cross(vers).normalize_or(Vec3::X);
    let dessus = vers.cross(cote).normalize_or(Vec3::Y);
    for (s, pied) in de.iter().enumerate() {
        for k in 0..12 {
            let h = |z: i32| part(k + 40 * s, z);
            let vie = (t * (0.16 + 0.08 * h(1)) + k as f32 / 12.0 + h(2) * 0.05).fract();
            let p = *pied + Vec3::new((h(3) - 0.5) * large + (t * 0.7 + 9.0 * h(4)).sin() * 0.8 * vie, haut * vie, (h(5) - 0.5) * large);
            let r = (0.5 + 2.2 * vie) * (0.7 + 0.5 * h(6));
            let a = c[3] * (6.0 * vie).min(1.0) * (1.0 - vie).powf(1.3);
            let (m, b) = ([c[0], c[1], c[2], a], [c[0], c[1], c[2], 0.0]);
            const N: usize = 9;
            for q in 0..N {
                let bord = |q: usize| { let x = q as f32 / N as f32 * std::f32::consts::TAU; p + (cote * x.cos() + dessus * x.sin()) * r };
                super::four::quad(out, [p, p, bord(q), bord(q + 1)], [m, m, b, b]);
            }
        }
    }
}
/// Le sol ou elle est posee : clair sous elle, il se perd dans le noir ; et son ombre.
pub fn sol(out: &mut Vec<Vtx>, clair: &mut Vec<Vtx>, rayon: f32, ombre: (f32, f32)) {
    const N: usize = 48;
    let p = |k: usize, r: (f32, f32), y: f32| { let a = k as f32 / N as f32 * std::f32::consts::TAU; Vec3::new(a.cos() * r.0, y, a.sin() * r.1) };
    let (c, e) = ([0.215, 0.25, 0.315, 1.0], [0.055, 0.075, 0.115, 1.0]);
    for k in 0..N {
        super::four::quad(out, [Vec3::Y * -0.05, Vec3::Y * -0.05, p(k, (rayon, rayon), -0.05), p(k + 1, (rayon, rayon), -0.05)], [c, c, e, e]);
        let (n, z) = ([0.02, 0.03, 0.05, 0.55], [0.02, 0.03, 0.05, 0.0]);
        super::four::quad(clair, [Vec3::Y * 0.02, Vec3::Y * 0.02, p(k, ombre, 0.02), p(k + 1, ombre, 0.02)], [n, n, z, z]);
    }
}
/// Le noir bleu derriere une scene.
pub const FOND: [f32; 3] = [0.055, 0.075, 0.115];
