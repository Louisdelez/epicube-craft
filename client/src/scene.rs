//! La vue en trois dimensions de l'atelier : un terrain borne, son sol de papier millimetre, et des cubes que l'on voit tous de la meme
//! taille, quelle que soit celle qu'ils auront. Ici, un cube fait toujours une unite.
use crate::fenetres::{Gui, Rect};
use crate::gfx::{Vtx, NO_TINT};
use crate::mesh::{FACES, SHADE};
use crate::vues::{Demande, Lot};
use glam::{Mat4, Vec3, Vec4};
use shared::apport as ap;
use shared::blocks::Tile;
use shared::science::matieres::Nature;
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::*;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

type P3 = [i32; 3];

/// L'oeil : ou il est, ou il regarde. En orbite, il tourne autour d'un point.
#[derive(Clone, Copy, Debug)]
pub struct Oeil {
    pub ou: Vec3,
    pub lacet: f32,
    pub tangage: f32,
    pub cible: Vec3,
    pub loin: f32,
}

impl Oeil {
    /// De quoi voir tout ce terrain, d'un coin.
    pub fn devant(dims: [usize; 3]) -> Oeil {
        let d = Vec3::from(dims.map(|x| x as f32));
        let mut o = Oeil { ou: Vec3::ZERO, lacet: 0.65, tangage: -0.55, cible: Vec3::new(d.x / 2.0, d.y.min(d.x.max(d.z)) * 0.25, d.z / 2.0), loin: d.x.max(d.z).max(d.y) * 1.35 + 3.0 };
        o.tourner(0.0, 0.0);
        // On recule jusqu'a ce que ses huit coins tiennent dans une vue presque carree.
        let coins = |o: &Oeil| {
            let vp = o.vp(1.15, 1.0);
            (0..8).all(|k| {
                let p = vp * Vec3::new(if k & 1 == 0 { 0.0 } else { d.x }, if k & 2 == 0 { 0.0 } else { d.y }, if k & 4 == 0 { 0.0 } else { d.z }).extend(1.0);
                p.w > 0.0 && p.x.abs() < 0.93 * p.w && p.y.abs() < 0.93 * p.w
            })
        };
        for _ in 0..40 {
            if coins(&o) {
                break;
            }
            o.zoomer(1.05);
        }
        o
    }
    /// Les pieds au bord de ce qui est bati (ou du terrain vide), comme dans le monde : un cube y a la taille d'un bloc.
    pub fn a_pied(&mut self, dims: [usize; 3], bati: Option<([usize; 3], [usize; 3])>) {
        let d = Vec3::from(dims.map(|x| x as f32));
        let dedans = self.ou.cmpge(Vec3::splat(-6.0)).all() && self.ou.cmple(d + 6.0).all();
        if !dedans {
            let (a, b) = bati.map_or((d * 0.5, Vec3::new(d.x * 0.5, 0.0, d.z * 0.5)), |(a, b)| (Vec3::from(a.map(|x| x as f32)), Vec3::from(b.map(|x| x as f32 + 1.0))));
            let recul = (b - a).max_element().clamp(7.0, 40.0);
            self.ou = Vec3::new((a.x + b.x) / 2.0, (b.y * 0.6).max(4.0), (b.z + recul).min(d.z + 6.0).max(b.z + 3.0));
            (self.lacet, self.tangage) = (0.0, -0.3);
            self.loin = 12.0;
        }
        self.cible = self.ou + self.regard() * self.loin;
    }
    /// On cesse de voler : on tourne de nouveau autour de ce que l'on regardait.
    pub fn se_poser(&mut self, dims: [usize; 3]) {
        let milieu = Vec3::from(dims.map(|x| x as f32)) * Vec3::new(0.5, 0.2, 0.5);
        self.loin = (milieu - self.ou).dot(self.regard()).clamp(4.0, 600.0);
        self.cible = self.ou + self.regard() * self.loin;
    }
    pub fn regard(&self) -> Vec3 {
        let (s, c) = self.lacet.sin_cos();
        let (st, ct) = self.tangage.sin_cos();
        Vec3::new(-s * ct, st, -c * ct)
    }
    pub fn droite(&self) -> Vec3 {
        let (s, c) = self.lacet.sin_cos();
        Vec3::new(c, 0.0, -s)
    }
    /// Tourne autour de sa cible.
    pub fn tourner(&mut self, dx: f32, dy: f32) {
        self.lacet -= dx;
        self.tangage = (self.tangage - dy).clamp(-1.55, 1.55);
        self.ou = self.cible - self.regard() * self.loin;
    }
    pub fn zoomer(&mut self, k: f32) {
        self.loin = (self.loin * k).clamp(1.5, 600.0);
        self.ou = self.cible - self.regard() * self.loin;
    }
    /// Glisse dans le plan de l'ecran.
    pub fn glisser(&mut self, dx: f32, dy: f32) {
        let haut = self.droite().cross(self.regard());
        self.cible += (self.droite() * -dx + haut * dy) * self.loin;
        self.ou = self.cible - self.regard() * self.loin;
    }
    /// Sur place : on tourne la tete.
    pub fn viser(&mut self, dx: f32, dy: f32) {
        self.lacet -= dx;
        self.tangage = (self.tangage - dy).clamp(-1.55, 1.55);
        self.cible = self.ou + self.regard() * self.loin;
    }
    pub fn aller(&mut self, d: Vec3) {
        self.ou += d;
        self.cible += d;
    }
    pub fn vp(&self, l: f32, h: f32) -> Mat4 {
        Mat4::perspective_infinite_reverse_rh(CHAMP, l / h.max(1.0), 0.05) * Mat4::look_to_rh(self.ou, self.regard(), Vec3::Y)
    }
}
const CHAMP: f32 = 1.0;

/// Ou tombe un point de la scene dans ce cadre ; None s'il est derriere l'oeil.
pub fn a_l_ecran(vp: &Mat4, r: Rect, p: Vec3) -> Option<(f32, f32)> {
    let q = *vp * Vec4::new(p.x, p.y, p.z, 1.0);
    (q.w > 0.05).then(|| (r[0] + (q.x / q.w + 1.0) * 0.5 * r[2], r[1] + (1.0 - q.y / q.w) * 0.5 * r[3]))
}
/// Le rayon qui part de l'oeil sous ce point de l'ecran.
pub fn rayon(o: &Oeil, r: Rect, m: (f32, f32)) -> Vec3 {
    let t = (CHAMP * 0.5).tan();
    let (x, y) = (((m.0 - r[0]) / r[2] * 2.0 - 1.0) * t * r[2] / r[3], (1.0 - (m.1 - r[1]) / r[3] * 2.0) * t);
    (o.regard() + o.droite() * x + o.droite().cross(o.regard()) * y).normalize()
}

/// Ce que l'on vise : le cube, et la face par ou l'on y arrive ; `sol` : le terrain lui-meme (le cube est alors la case au-dessus).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vise {
    pub cube: P3,
    pub face: usize,
    pub sol: bool,
}
impl Vise {
    /// La case libre devant la face visee.
    pub fn devant(&self) -> P3 {
        if self.sol { self.cube } else { std::array::from_fn(|k| self.cube[k] + FACES[self.face].0[k]) }
    }
}

/// Ou ce rayon touche une dalle, une pente posee en `c` : la face vers ou elle regarde la.
fn toucher(c: P3, taille: (u8, u8), de: Vec3, d: Vec3) -> Option<usize> {
    let coin = Vec3::from(c.map(|x| x as f32));
    let mut mieux: Option<(f32, Vec3)> = None;
    for b in crate::peau::bouts(taille) {
        let (n, p) = ((b.p[1] - b.p[0]).cross(b.p[2] - b.p[0]), b.p.map(|p| p + coin));
        let t = (p[0] - de).dot(n) / d.dot(n);
        if d.dot(n) >= 0.0 || t < 0.0 || mieux.is_some_and(|m| m.0 <= t) {
            continue;
        }
        let q = de + d * t;
        // Du bon cote des quatre bords.
        if (0..4).all(|k| (p[(k + 1) % 4] - p[k]).cross(q - p[k]).dot(n) >= -1e-6) {
            mieux = Some((t, b.n.iter().fold(Vec3::ZERO, |a, x| a + *x)));
        }
    }
    mieux.map(|(_, n)| (0..6).max_by(|a, b| { let k = |f: usize| n.dot(Vec3::from(FACES[f].0.map(|v| v as f32))); k(*a).total_cmp(&k(*b)) }).unwrap_or(2))
}
/// Pose une forme en transparence.
pub fn forme(out: &mut Vec<Vtx>, coin: Vec3, taille: (u8, u8), c: [f32; 4]) {
    for b in crate::peau::bouts(taille) {
        let s = crate::pieces::ombre(b.n[0]);
        uni(out, b.p.map(|p| coin + 0.5 + (p - 0.5) * 0.9), [c[0] * s, c[1] * s, c[2] * s, c[3]]);
    }
}

/// Suit le rayon d'un cube a l'autre ; `taille` : la forme de chacun.
pub fn viser(dims: [usize; 3], taille: impl Fn(P3) -> (u8, u8), plein: impl Fn(P3) -> bool, de: Vec3, d: Vec3) -> Option<Vise> {
    let dim = Vec3::from(dims.map(|x| x as f32));
    // L'entree dans la boite du terrain.
    let (mut t0, mut t1, mut face) = (0.0f32, 1e6f32, None);
    for k in 0..3 {
        if d[k].abs() < 1e-9 {
            if de[k] < 0.0 || de[k] > dim[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((0.0 - de[k]) / d[k], (dim[k] - de[k]) / d[k]);
        let (a, b) = (a.min(b), a.max(b));
        if a > t0 {
            (t0, face) = (a, Some(2 * k + (d[k] > 0.0) as usize));
        }
        t1 = t1.min(b);
    }
    if t0 > t1 {
        return None;
    }
    let p = de + d * (t0 + 1e-4);
    let mut c: P3 = std::array::from_fn(|k| (p[k].floor() as i32).clamp(0, dims[k] as i32 - 1));
    let pas: P3 = std::array::from_fn(|k| if d[k] > 0.0 { 1 } else { -1 });
    let mut prochain: [f32; 3] = std::array::from_fn(|k| if d[k].abs() < 1e-9 { f32::INFINITY } else { ((c[k] + (pas[k] > 0) as i32) as f32 - de[k]) / d[k] });
    let saut: [f32; 3] = std::array::from_fn(|k| if d[k].abs() < 1e-9 { f32::INFINITY } else { 1.0 / d[k].abs() });
    let mut f = face.unwrap_or(2);
    for _ in 0..(dims.iter().sum::<usize>() + 3) {
        if plein(c) {
            let t = taille(c);
            let f = if t.0 == 0 { Some(f) } else { toucher(c, t, de, d) };
            if let Some(face) = f {
                return Some(Vise { cube: c, face, sol: false });
            }
        }
        let k = (0..3).min_by(|a, b| prochain[*a].total_cmp(&prochain[*b])).unwrap();
        let q = c[k] + pas[k];
        if q < 0 || q >= dims[k] as i32 {
            // Il sort : par le bas, c'est le sol.
            return (k == 1 && pas[1] < 0).then_some(Vise { cube: c, face: 2, sol: true });
        }
        c[k] = q;
        prochain[k] += saut[k];
        f = 2 * k + (pas[k] > 0) as usize;
    }
    None
}

const BLANC: [u8; 4] = [255; 4];

/// La tuile d'un corps sur cette face, et sa teinte.
pub fn tuile(c: &Corps, f: usize) -> (Tile, [u8; 3]) {
    let m = c.m();
    match c.forme {
        Forme::Bobine => {
            let (u, _) = axes(f);
            let debout = u.dot(Vec3::from(FACES[c.axe as usize % 6].0.map(|v| v as f32))).abs() > 0.5;
            (ap::T_SCIENCE + if debout { ap::S_SPIRES_DEBOUT } else { ap::S_SPIRES }, m.couleur)
        }
        Forme::Aimant if c.axe as usize == f => (ap::T_SCIENCE + ap::S_POLE, [226, 66, 52]),
        Forme::Aimant if c.axe as usize ^ 1 == f => (ap::T_SCIENCE + ap::S_POLE, [58, 104, 214]),
        Forme::Grave => (ap::T_SCIENCE + if m.transparente { ap::S_VITRE } else { ap::S_PUCE }, [255; 3]),
        Forme::Imprime => (ap::T_SCIENCE + ap::S_CARTE, [255; 3]),
        _ => crate::pieces::habit(c, f).unwrap_or((ap::T_SCIENCE + c.matiere as Tile, [255; 3])),
    }
}
fn axes(f: usize) -> (Vec3, Vec3) {
    let c = FACES[f].1.map(Vec3::from);
    (c[1] - c[0], c[0] - c[3])
}

fn sommet(p: Vec3, uv: [f32; 2], c: [u8; 4]) -> Vtx {
    Vtx { pos: p.to_array(), uv, color: c, light: BLANC, tint: NO_TINT }
}
/// Un rectangle dont chaque coin a sa couleur.
fn carre(out: &mut Vec<Vtx>, p: [Vec3; 4], uv: [[f32; 2]; 4], c: [[u8; 4]; 4]) {
    // La diagonale la plus claire : l'ombre des coins ne fait pas de pli.
    let l = |k: usize| c[k][0] as u32 + c[k][1] as u32 + c[k][2] as u32;
    let ordre = if l(0) + l(2) >= l(1) + l(3) { [0, 1, 2, 0, 2, 3] } else { [1, 2, 3, 1, 3, 0] };
    for k in ordre {
        out.push(sommet(p[k], uv[k], c[k]));
    }
}
fn uni(out: &mut Vec<Vtx>, p: [Vec3; 4], c: [f32; 4]) {
    let uv = crate::ui::Ui::white();
    let c = c.map(|x| (x * 255.0) as u8);
    for k in [0, 1, 2, 0, 2, 3] {
        out.push(sommet(p[k], uv, c));
    }
}
/// Une boite d'une seule couleur, ses faces ombrees.
pub fn boite(out: &mut Vec<Vtx>, a: Vec3, b: Vec3, c: [f32; 4]) {
    for f in 0..6 {
        let o = SHADE[f] as f32 / 255.0;
        uni(out, FACES[f].1.map(|q| a + Vec3::from(q) * (b - a)), [c[0] * o, c[1] * o, c[2] * o, c[3]]);
    }
}
/// Les douze aretes d'une boite, en baguettes.
pub fn aretes(out: &mut Vec<Vtx>, a: Vec3, b: Vec3, e: f32, c: [f32; 4]) {
    for k in 0..3 {
        for z in 0..4 {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let mut p = a;
            p[i] = if z & 1 == 0 { a[i] } else { b[i] };
            p[j] = if z & 2 == 0 { a[j] } else { b[j] };
            let mut q = p;
            q[k] = b[k];
            boite(out, p - Vec3::splat(e), q + Vec3::splat(e), c);
        }
    }
}

/// Un cube que l'on n'a pas encore pose se voit au travers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ebauche {
    /// C'est a lui : dans sa matiere, un peu en retrait de ses voisins, pour qu'on les compte.
    APoser,
    /// Il viendra plus tard : une ombre bleue, juste assez pour deviner l'objet fini.
    PlusTard,
}
const PLUS_TARD: [f32; 4] = [0.45, 0.72, 1.0, 0.10];

/// Combien de cubes couvre un dessin de matiere.
const GRAIN: usize = 16;

/// Les cubes d'un module (`m`, de seize de cote), en triangles ; en ebauche, tout se voit au travers.
pub fn mailler(o: &Ouvrage, m: [usize; 3], voir: &dyn Fn(usize) -> bool, ebauche: Option<Ebauche>) -> (Vec<Vtx>, Vec<Vtx>) {
    let (mut plein, mut clair) = (Vec::new(), Vec::new());
    let cube = |p: P3| o.dedans(p).filter(|i| voir(*i)).and_then(|i| o.corps_de(i)).filter(|c| c.m().nature != Nature::Vide || ebauche.is_some());
    let entier = |c: &Corps| !matches!(c.forme, Forme::Fil | Forme::Coulisse);
    let opaque = |p: P3| cube(p).is_some_and(|c| entier(c) && c.entier() && !c.m().transparente);
    // Ce qu'une voisine cache d'une face : tout, ou ce que montre sa taille.
    let cache = |c: &Corps, q: P3, f: usize| cube(q).map_or(0, |v| if entier(v) && !v.m().transparente || v.matiere == c.matiere && entier(v) { shared::science::taille::montre(v.taille, f ^ 1) } else { 0 });
    for y in 0..N {
        for z in 0..N {
            for x in 0..N {
                let p: P3 = [m[0] * N + x, m[1] * N + y, m[2] * N + z].map(|v| v as i32);
                let Some(c) = cube(p) else { continue };
                let base = Vec3::from(p.map(|v| v as f32));
                let verre = c.m().transparente && c.forme != Forme::Grave;
                if c.forme == Forme::Fil {
                    // Une tige, et un bras vers chaque voisin.
                    let r = 0.13;
                    let mi = base + 0.5;
                    let rgb = c.m().couleur.map(|v| v as f32 / 255.0);
                    let col = match ebauche {
                        None => [rgb[0], rgb[1], rgb[2], 1.0],
                        Some(Ebauche::APoser) => [rgb[0] * 0.85, rgb[1] * 0.95, rgb[2], 0.7],
                        Some(Ebauche::PlusTard) => PLUS_TARD,
                    };
                    let out = if ebauche.is_some() { &mut clair } else { &mut plein };
                    boite(out, mi - r, mi + r, col);
                    for f in 0..6 {
                        let n = Vec3::from(FACES[f].0.map(|v| v as f32));
                        if cube(std::array::from_fn(|k| p[k] + FACES[f].0[k])).is_some() {
                            let (a, b) = (mi + n * r, mi + n * 0.5);
                            let cote = (Vec3::ONE - n.abs()) * r;
                            boite(out, a.min(b) - cote, a.max(b) + cote, col);
                        }
                    }
                    continue;
                }
                if !c.entier() {
                    // Une dalle, une pente, un rondin : son vrai dessin.
                    let e = match ebauche { None => 1.0, Some(Ebauche::APoser) => 0.9, Some(Ebauche::PlusTard) => 0.97 };
                    for b in crate::peau::bouts(c.taille) {
                        if ebauche.is_none() && b.bord.is_some_and(|f| shared::science::taille::montre(c.taille, f) & !cache(c, std::array::from_fn(|k| p[k] + FACES[f].0[k]), f) == 0) {
                            continue;
                        }
                        let coins = b.p.map(|v| base + 0.5 + (v - 0.5) * e);
                        if ebauche == Some(Ebauche::PlusTard) {
                            let o_ = crate::pieces::ombre(b.n[0]);
                            uni(&mut clair, coins, [PLUS_TARD[0] * o_, PLUS_TARD[1] * o_, PLUS_TARD[2] * o_, PLUS_TARD[3]]);
                            continue;
                        }
                        let f = (0..6).max_by(|a, z| { let k = |f: usize| b.n[0].dot(Vec3::from(FACES[f].0.map(|v| v as f32))); k(*a).total_cmp(&k(*z)) }).unwrap_or(2);
                        let (t, teinte) = tuile(c, f);
                        let (u0, v0) = crate::atlas::tile_uv(t);
                        let dans = Vec3::from(p.map(|v| (v as usize % GRAIN) as f32));
                        let uv = b.p.map(|v| crate::pieces::sur_tuile(f, (dans + v) / GRAIN as f32)).map(|[u, v]| [u0 + u.clamp(0.006, 0.994) / 32.0, v0 + v.clamp(0.006, 0.994) / 32.0]);
                        let cols = b.n.map(|n| { let s = crate::pieces::ombre(n); let l = |z: usize| (teinte[z] as f32 * s) as u8; [l(0), l(1), l(2), if ebauche.is_some() { 150 } else if verre { 105 } else { 255 }] });
                        carre(if verre || ebauche.is_some() { &mut clair } else { &mut plein }, coins, uv, cols);
                    }
                    continue;
                }
                // Un ouvrage est d'un seul tenant : rien ne se dessine en retrait, que ce qui coulisse, et l'ebauche.
                let e = if c.forme == Forme::Coulisse { 0.03 } else { 0.0 } + match ebauche { None => 0.0, Some(Ebauche::APoser) => 0.07, Some(Ebauche::PlusTard) => 0.02 };
                for f in 0..6 {
                    let q: P3 = std::array::from_fn(|k| p[k] + FACES[f].0[k]);
                    if e == 0.0 && cache(c, q, f) == u64::MAX {
                        continue;
                    }
                    if ebauche == Some(Ebauche::PlusTard) && cube(q).is_some() {
                        continue;
                    }
                    let coins = FACES[f].1.map(|v| base + Vec3::splat(e) + Vec3::from(v) * (1.0 - 2.0 * e));
                    let o_ = SHADE[f] as f32 / 255.0;
                    if ebauche == Some(Ebauche::PlusTard) {
                        uni(&mut clair, coins, [PLUS_TARD[0] * o_, PLUS_TARD[1] * o_, PLUS_TARD[2] * o_, PLUS_TARD[3]]);
                        continue;
                    }
                    let (t, teinte) = tuile(c, f);
                    let (u0, v0) = crate::atlas::tile_uv(t);
                    // Le grain de la matiere court d'un cube a l'autre : aucun joint ne se voit.
                    let dans = Vec3::from(p.map(|v| (v as usize % GRAIN) as f32));
                    let uv = FACES[f].1.map(|v| crate::pieces::sur_tuile(f, (dans + Vec3::from(v)) / GRAIN as f32)).map(|[u, v]| [u0 + u.clamp(0.006, 0.994) / 32.0, v0 + v.clamp(0.006, 0.994) / 32.0]);
                    if ebauche.is_some() {
                        let l = |z: usize| (teinte[z] as f32 * o_ * [0.96, 0.98, 1.0][z]) as u8;
                        carre(&mut clair, coins, uv, [[l(0), l(1), l(2), 150]; 4]);
                        continue;
                    }
                    // L'ombre des coins : ce que les cubes voisins y cachent.
                    let n = FACES[f].0;
                    let cols: [[u8; 4]; 4] = std::array::from_fn(|k| {
                        let v = FACES[f].1[k];
                        let cote: P3 = std::array::from_fn(|a| if n[a] != 0 { 0 } else if v[a] > 0.5 { 1 } else { -1 });
                        let (i, j) = match f / 2 { 0 => (1, 2), 1 => (0, 2), _ => (0, 1) };
                        let vers = |a: bool, b: bool| {
                            let mut w = q;
                            w[i] += if a { cote[i] } else { 0 };
                            w[j] += if b { cote[j] } else { 0 };
                            opaque(w)
                        };
                        let (a, b, c_) = (vers(true, false), vers(false, true), vers(true, true));
                        let cache = if a && b { 3 } else { a as usize + b as usize + c_ as usize };
                        let s = o_ * [1.0, 0.86, 0.74, 0.62][cache];
                        let l = |z: usize| (teinte[z] as f32 * s) as u8;
                        [l(0), l(1), l(2), if verre { 105 } else { 255 }]
                    });
                    carre(if verre { &mut clair } else { &mut plein }, coins, uv, cols);
                    if c.forme == Forme::Perce && c.axe as usize / 2 == f / 2 {
                        // Le trou, au bout de son axe.
                        let nn = Vec3::from(n.map(|v| v as f32));
                        let mi = coins.iter().fold(Vec3::ZERO, |a, b| a + *b) / 4.0;
                        uni(&mut plein, coins.map(|q| mi + (q - mi) * 0.5 + nn * 0.004), [0.05, 0.05, 0.06, 1.0]);
                    }
                }
            }
        }
    }
    (plein, clair)
}

/// Le sol de papier millimetre : un carreau par cube, un trait plus fort tous les cinq, un autre tous les dix ; et la boite du terrain.
pub fn terrain(dims: [usize; 3], modules: bool) -> (Vec<Vtx>, Vec<Vtx>) {
    let (mut plein, mut clair) = (Vec::new(), Vec::new());
    let d = Vec3::from(dims.map(|x| x as f32));
    let sol = |out: &mut Vec<Vtx>, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, c| uni(out, [Vec3::new(x0, y, z1), Vec3::new(x1, y, z1), Vec3::new(x1, y, z0), Vec3::new(x0, y, z0)], c);
    let marge = (d.x.max(d.z) * 0.03).max(0.6);
    // Le bord du plateau, puis la feuille.
    boite(&mut plein, Vec3::new(-marge, -0.6, -marge), Vec3::new(d.x + marge, -0.06, d.z + marge), [0.24, 0.27, 0.33, 1.0]);
    sol(&mut plein, 0.0, 0.0, d.x, d.z, -0.03, [0.93, 0.945, 0.92, 1.0]);
    for (axe, n, l) in [(0, dims[0], d.z), (2, dims[2], d.x)] {
        for k in 0..=n {
            let (e, c, y) = if modules && k % N == 0 && k % 10 != 0 { (0.055, [0.92, 0.45, 0.18, 0.9], -0.010) } else if k % 10 == 0 { (0.055, [0.16, 0.36, 0.70, 0.95], -0.012) } else if k % 5 == 0 { (0.035, [0.27, 0.47, 0.78, 0.8], -0.016) } else { (0.02, [0.45, 0.62, 0.86, 0.6], -0.02) };
            let k = k as f32;
            if axe == 0 { sol(&mut clair, k - e, 0.0, k + e, l, y, c) } else { sol(&mut clair, 0.0, k - e, l, k + e, y, c) }
        }
    }
    // Les aretes du volume ou l'on peut batir, et des reperes tous les dix cubes sur les montants.
    let e = (d.x.max(d.y).max(d.z) * 0.0012).clamp(0.012, 0.09);
    aretes(&mut clair, Vec3::ZERO, d, e, [0.55, 0.66, 0.85, 0.55]);
    for y in (10..dims[1]).step_by(10) {
        let y = y as f32;
        for (x, z, dx, dz) in [(0.0, 0.0, 1.0, 1.0), (d.x, 0.0, -1.0, 1.0), (0.0, d.z, 1.0, -1.0), (d.x, d.z, -1.0, -1.0)] {
            let (a, b) = (Vec3::new(x, y, z), Vec3::new(x + dx * marge * 0.8, y, z + dz * marge * 0.8));
            boite(&mut clair, Vec3::new(a.x.min(b.x), y - e, z - e), Vec3::new(a.x.max(b.x), y + e, z + e), [0.55, 0.66, 0.85, 0.6]);
            boite(&mut clair, Vec3::new(x - e, y - e, a.z.min(b.z)), Vec3::new(x + e, y + e, a.z.max(b.z)), [0.55, 0.66, 0.85, 0.6]);
        }
    }
    (plein, clair)
}

static CLES: AtomicU64 = AtomicU64::new(1);
/// Un maillage neuf, avec sa cle a lui.
pub fn lot(v: (Vec<Vtx>, Vec<Vtx>)) -> Lot {
    Lot { cle: CLES.fetch_add(1, Relaxed), plein: Arc::new(v.0), clair: Arc::new(v.1) }
}

/// Les maillages d'un ouvrage, module par module : seuls ceux qui changent se refont.
#[derive(Default)]
pub struct Maillage {
    lots: HashMap<[usize; 3], Option<Lot>>,
    sale: std::collections::BTreeSet<[usize; 3]>,
}
impl Maillage {
    /// Tout est a refaire.
    pub fn tout(&mut self, o: &Ouvrage) {
        self.lots.clear();
        self.refaire(o);
    }
    /// Tout est a refaire, et l'ancien reste montre en attendant.
    pub fn refaire(&mut self, o: &Ouvrage) {
        self.sale.clear();
        let g = o.grille();
        for y in 0..g[1] {
            for z in 0..g[2] {
                for x in 0..g[0] {
                    self.sale.insert([y, z, x]);
                }
            }
        }
    }
    /// Ce cube a change : son module, et ceux qu'il touche.
    pub fn change(&mut self, o: &Ouvrage, p: [usize; 3]) {
        let g = o.grille();
        let bouts = |k: usize| {
            let m = p[k] / N;
            let mut l = vec![m];
            if p[k] % N == 0 && m > 0 {
                l.push(m - 1);
            }
            if p[k] % N == N - 1 && m + 1 < g[k] {
                l.push(m + 1);
            }
            l
        };
        for x in bouts(0) {
            for y in bouts(1) {
                for z in bouts(2) {
                    self.sale.insert([y, z, x]);
                }
            }
        }
    }
    /// Refait quelques modules, et rend tous les maillages.
    pub fn lots(&mut self, o: &Ouvrage, voir: &dyn Fn(usize) -> bool, ebauche: Option<Ebauche>) -> Vec<Lot> {
        let depart = std::time::Instant::now();
        while let Some([y, z, x]) = self.sale.pop_first() {
            let v = mailler(o, [x, y, z], voir, ebauche);
            self.lots.insert([x, y, z], (!v.0.is_empty() || !v.1.is_empty()).then(|| lot(v)));
            // Six millisecondes par image : le reste a la suivante.
            if depart.elapsed().as_secs_f32() > 0.006 {
                break;
            }
        }
        self.lots.values().flatten().cloned().collect()
    }
}

/// L'ouvrage fini, tel qu'on l'aura en main : d'un seul tenant, sans un cube apparent.
pub fn fini(o: &Ouvrage, voir: &dyn Fn(usize) -> bool) -> (Vec<Vtx>, Vec<Vtx>) {
    let cases: Vec<u8> = o.cases.iter().enumerate().map(|(i, c)| if voir(i) { *c } else { 0 }).collect();
    crate::pieces::en_scene(&crate::pieces::carres(&crate::pieces::Champ { dims: o.dims, cases: cases.into(), corps: &o.corps, morceaux: &[] }, 0))
}

/// Une petite vue d'un ouvrage : une vignette qui tourne.
#[derive(Clone)]
pub struct Vignette {
    lots: Vec<Lot>,
    milieu: Vec3,
    rayon: f32,
}
impl Vignette {
    pub fn de(o: &Ouvrage) -> Vignette {
        let (a, b) = o.bornes().unwrap_or(([0; 3], [1; 3]));
        let (a, b) = (Vec3::from(a.map(|x| x as f32)), Vec3::from(b.map(|x| x as f32 + 1.0)));
        Vignette { lots: vec![lot(fini(o, &|_| true))], milieu: (a + b) / 2.0, rayon: (b - a).length() / 2.0 }
    }
    pub fn montrer(&self, g: &mut Gui, r: Rect, angle: f32, fond: [f32; 3]) {
        let d = self.rayon.max(0.5) / (CHAMP * 0.5).sin() * 1.02 * (r[3] / r[2]).max(1.0);
        let mut o = Oeil { ou: Vec3::ZERO, lacet: angle, tangage: -0.45, cible: self.milieu, loin: d };
        o.tourner(0.0, 0.0);
        vue(g, r, Demande { rect: [0; 4], vp: o.vp(r[2], r[3]), fond, lots: self.lots.clone(), vif: Vec::new(), vif_clair: Vec::new(), dessus: Vec::new() });
    }
}

/// Dessine une vue dans ce cadre, sans deborder de la fenetre : ce qui depasse est coupe, sans que l'image bouge.
pub fn vue(g: &mut Gui, r: Rect, mut d: Demande) {
    let z = g.visible(r);
    if z[2] < 2.0 || z[3] < 2.0 {
        return;
    }
    if z != r {
        // La camera du morceau que l'on voit : on agrandit et on decale l'image entiere.
        let (sx, sy) = (r[2] / z[2], r[3] / z[3]);
        let cx = ((r[0] + r[2] / 2.0) - (z[0] + z[2] / 2.0)) / (z[2] / 2.0);
        let cy = -((r[1] + r[3] / 2.0) - (z[1] + z[3] / 2.0)) / (z[3] / 2.0);
        d.vp = Mat4::from_translation(Vec3::new(cx, cy, 0.0)) * Mat4::from_scale(Vec3::new(sx, sy, 1.0)) * d.vp;
    }
    g.ui.vue(z[0], z[1], z[2], z[3], d);
}
/// Une longueur (m), dans l'unite qui se lit le mieux.
pub fn longueur(m: f64) -> String {
    let (v, u) = if m == 0.0 { (0.0, "") } else if m < 0.9995e-6 { (m * 1e9, " nm") } else if m < 0.9995e-3 { (m * 1e6, " µm") } else if m < 0.9995e-2 { (m * 1e3, " mm") } else if m < 0.9995 { (m * 1e2, " cm") } else { (m, " m") };
    format!("{}{u}", crate::atelier::nombre(v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::science::matieres::rang as matiere;

    #[test]
    fn on_vise_le_sol_puis_un_cube() {
        let dims = [32, 16, 32];
        let o = Oeil::devant(dims);
        let r = [100.0, 50.0, 800.0, 600.0];
        let vp = o.vp(r[2], r[3]);
        // Le milieu du terrain tombe dans le cadre, et le rayon de ce point y retourne.
        for but in [Vec3::new(16.5, 0.0, 16.5), Vec3::new(3.5, 0.0, 28.5), Vec3::new(30.5, 0.0, 2.5)] {
            let m = a_l_ecran(&vp, r, but).unwrap();
            let v = viser(dims, |_| (0, 0), |_| false, o.ou, rayon(&o, r, m)).unwrap();
            assert!(v.sol, "{v:?}");
            assert_eq!([v.cube[0], v.cube[2]], [but.x as i32, but.z as i32], "{v:?} pour {but}");
        }
        let m = a_l_ecran(&vp, r, Vec3::new(16.5, 1.0, 16.5)).unwrap();
        let v = viser(dims, |_| (0, 0), |p| p == [16, 0, 16], o.ou, rayon(&o, r, m)).unwrap();
        assert_eq!((v.cube, v.face, v.sol), ([16, 0, 16], 2, false));
        assert_eq!(v.devant(), [16, 1, 16]);
        // Au-dessus d'une dalle basse, le rayon passe : il touche ce qui est derriere, ou la dalle par son dessus.
        let ras = viser(dims, |p| if p[2] == 16 { (1, 0) } else { (0, 0) }, |p| p[1] == 0 && (p[2] == 16 || p[2] == 14), Vec3::new(16.5, 0.8, 30.0), Vec3::NEG_Z).unwrap();
        assert_eq!((ras.cube, ras.face), ([16, 0, 14], 4));
        let haut = viser(dims, |_| (1, 0), |p| p == [16, 0, 16], Vec3::new(16.5, 5.0, 16.5), Vec3::NEG_Y).unwrap();
        assert_eq!((haut.cube, haut.face), ([16, 0, 16], 2));
    }

    #[test]
    fn un_module_se_maille() {
        let mut o = Ouvrage::neuf("x", 1_000_000, [20, 16, 16]);
        o.remplir(Corps::massif(matiere("fer").unwrap()), 0, |p| p[0] < 20 && p[1] < 2 && p[2] < 3);
        let (a, _) = mailler(&o, [0, 0, 0], &|_| true, None);
        let (b, _) = mailler(&o, [1, 0, 0], &|_| true, None);
        // Dessus et dessous, devant et derriere, les deux bouts.
        assert_eq!((a.len() + b.len()) / 6, 2 * 60 + 2 * 40 + 2 * 6);
        // A poser, chaque cube montre ses six faces ; plus tard, seul le tour de l'objet se devine.
        let (p, f) = mailler(&o, [0, 0, 0], &|_| true, Some(Ebauche::APoser));
        assert_eq!((p.len(), f.len() / 6), (0, 16 * 2 * 3 * 6));
        let (p, f) = mailler(&o, [0, 0, 0], &|_| true, Some(Ebauche::PlusTard));
        assert_eq!((p.len(), f.len()), (0, a.len()));
        assert_eq!(longueur(13e-9), "13 nm");
        assert_eq!(longueur(4.0), "4 m");
        assert_eq!(longueur(0.0625), "6.25 cm".replace('.', if crate::langue::get() == 0 { "," } else { "." }));
    }
}
