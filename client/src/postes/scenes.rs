//! Les machines, dessinees piece par piece (`meca`) : chacune montre ce qui la fait aller, ce qu'elle tient et ce qu'elle rend. Une
//! unite vaut cinq centimetres ; le sol est a zero, le milieu a l'origine, et l'on est devant, du cote de +Z.
use super::meca::{acier, mat, uni, Mat, Meca};
use glam::{Mat4, Quat, Vec3};
use shared::apport::*;
use shared::postes::Machine;
use std::f32::consts::{PI, TAU};

/// Ce qu'une scene donne a voir et a prendre.
#[derive(Default)]
pub struct Scene {
    pub dur: Meca,
    pub clair: Meca,
    /// Sa manivelle : son moyeu, son axe, son rayon, ou est sa poignee.
    pub manivelle: Option<(Vec3, Vec3, f32, Vec3)>,
    /// Ou l'on pose, ou l'on reprend, ou l'on met le charbon.
    pub entree: Vec3,
    pub sortie: Vec3,
    pub foyer: Option<Vec3>,
    /// Le poids d'un levier : ses deux bouts de course.
    pub poids: Option<(Vec3, Vec3)>,
    /// Les pieds de ses flammes, d'ou sort sa vapeur et d'ou sort sa fumee.
    pub feu: Vec<Vec3>,
    pub vapeur: Vec<Vec3>,
    pub fumee: Vec<Vec3>,
    /// Ou pend ou cuit chaque chose que l'on voit.
    pub places: Vec<Vec3>,
    /// Le bec sous lequel vient chaque fiole.
    pub becs: Vec<Vec3>,
}
type P = [f32; 3];
const NOIR: fn() -> Mat = || uni(0.13, 0.14, 0.17);

impl Scene {
    /// Un foyer de macon : quatre murs, une bouche devant, une grille, et sa trappe d'air qui glisse.
    fn fourneau(&mut self, (l, h, p): (f32, f32, f32), m: Mat, e: &Machine) {
        let Some(f) = e.feu else { return };
        let (b, hb) = (l * 0.52, h * 0.66);
        let d = &mut self.dur;
        d.boite([-l, 0.0, -p], [l, h, -p + 1.6], m);
        d.boite([-l, 0.0, -p + 1.6], [-l + 1.8, h, p], m);
        d.boite([l - 1.8, 0.0, -p + 1.6], [l, h, p], m);
        d.boite([-l + 1.8, hb, p - 1.6], [l - 1.8, h, p], m);
        d.boite([-l + 1.8, 0.0, p - 1.6], [-b, hb, p], m);
        d.boite([b, 0.0, p - 1.6], [l - 1.8, hb, p], m);
        d.boite([-l + 1.8, 0.0, -p + 1.6], [l - 1.8, 0.5, p - 0.2], mat("granite").teinte(0.6, 0.6, 0.6));
        // Le linteau et les pieds-droits de la bouche.
        d.boite([-b - 0.7, hb, p], [b + 0.7, hb + 1.0, p + 0.5], acier());
        // La trappe : plus elle glisse, plus l'air entre.
        let x = -b + 2.0 * b * f.air;
        d.boite([x, 0.5, p - 0.1], [x + 2.0 * b, 2.0, p + 0.3], acier());
        for k in 0..7 {
            let x = -b + 2.0 * b * k as f32 / 6.0;
            d.tube([x, 2.3, -p + 1.8], [x, 2.3, p - 0.4], 0.22, acier().chaud(if f.allume { 480.0 } else { 20.0 }));
        }
        self.charbon(Vec3::new(0.0, 2.6, 0.0), (l - 2.6, p - 2.4), e);
        self.foyer = Some(Vec3::new(0.0, hb * 0.5, p));
    }
    /// Les braises d'un foyer : autant que son charbon, rouges de leur air.
    fn charbon(&mut self, o: Vec3, (l, p): (f32, f32), e: &Machine) {
        let Some(f) = e.feu else { return };
        let n = ((f.kg / f.plein.max(0.1)).clamp(0.0, 1.0) * 46.0).ceil() as i32;
        let t = if f.allume { 640.0 + 420.0 * f.air } else { 20.0 };
        let h = |k: i32, z: i32| crate::pixels::art::rnd(k * 5 + z, z * 11, 6113);
        for k in 0..n {
            let q = o + Vec3::new((h(k, 0) - 0.5) * 2.0 * l, (k as f32 / 46.0) * 1.7, (h(k, 1) - 0.5) * 2.0 * p);
            self.dur.boule(q, 0.55 + 0.4 * h(k, 2), uni(0.10, 0.10, 0.11).chaud(if f.allume { t * (0.8 + 0.35 * h(k, 3)) } else { 20.0 }));
            if f.allume && k % 3 == 0 {
                self.feu.push(q + Vec3::Y * 0.4);
            }
        }
    }
    fn seau(&mut self, o: Vec3, plein: f32, liquide: Mat) {
        let d = &mut self.dur;
        d.tour(o, Vec3::Y, &[(0.0, 0.05), (2.6, 0.05), (3.2, 5.0), (3.4, 5.0), (3.4, 5.3), (2.9, 5.3), (2.4, 0.3), (0.0, 0.3)], acier());
        if plein > 0.0 {
            let y = 0.5 + 4.2 * plein.min(1.0);
            d.tour(o, Vec3::Y, &[(2.45 + 0.1 * y, y), (0.0, y)], liquide);
        }
        self.sortie = o + Vec3::Y * 6.0;
    }
    fn tas(&mut self, o: Vec3, r: f32, plein: f32, m: Mat) {
        if plein > 0.0 {
            let k = plein.min(1.0).cbrt();
            self.dur.tour(o, Vec3::Y, &[(r * k, 0.0), (r * 0.72 * k, r * 0.22 * k), (r * 0.3 * k, r * 0.42 * k), (0.0, r * 0.5 * k)], m);
        }
        self.sortie = o + Vec3::Y * (r * 0.6 + 1.0);
    }
    /// Un tuyau de fumee, son clapet a mi-hauteur.
    fn tuyau(&mut self, a: Vec3, h: f32, e: &Machine) {
        let b = a + Vec3::Y * h;
        self.dur.tour(a, Vec3::Y, &[(1.3, 0.0), (1.3, h), (1.9, h), (1.9, h + 0.5), (0.0, h + 0.9)], acier());
        if e.feu.is_some_and(|f| f.allume) {
            self.fumee.push(b + Vec3::Y);
        }
    }
}

/// Dessine cette machine. `a` : l'angle de sa manivelle ; `t` : l'heure, pour ce qui bouge tout seul.
pub fn dessiner(e: &Machine, a: f32, t: f32) -> Scene {
    let mut s = Scene::default();
    let v3 = |p: P| Vec3::from(p);
    let (n, sorti) = (e.dedans.map_or(0, |x| x.n), e.sorti.map_or(0, |x| x.n) as f32);
    let h = |k: i32, z: i32| crate::pixels::art::rnd(k * 7 + z, z * 17, 7331);
    let (chene, pin, fer, granite, brique, cuivre) = (mat("chene"), mat("pin"), acier(), mat("granite"), mat("brique"), mat("cuivre"));
    match e.bloc {
        PRESSE_POMMES => {
            let d = &mut s.dur;
            for (x, z) in [(-7.0, -6.0), (7.0, -6.0), (-7.0, 6.0), (7.0, 6.0)] {
                d.boite([x - 0.8, 0.0, z - 0.8], [x + 0.8, 4.0, z + 0.8], chene);
            }
            d.boite([-9.0, 4.0, -8.0], [9.0, 5.0, 8.0], chene);
            for (p, q) in [([-9.0, 5.0, -8.0], [9.0, 5.8, -7.2]), ([-9.0, 5.0, -7.2], [-8.2, 5.8, 8.0]), ([8.2, 5.0, -7.2], [9.0, 5.8, 8.0])] {
                d.boite(p, q, chene);
            }
            // La rigole, et le montant avec sa traverse.
            d.boite([-0.9, 4.4, 8.0], [0.9, 4.8, 11.0], chene);
            for x in [-7.6, 6.4] {
                d.boite([x, 5.0, -0.8], [x + 1.2, 22.0, 0.8], chene);
            }
            d.boite([-8.4, 20.0, -1.4], [8.4, 22.6, 1.4], chene);
            let bas = 14.0 - 5.0 * e.fait * (n > 0) as u8 as f32;
            // Le panier a claire-voie : la moitie de devant s'arrete plus bas, on y voit les fruits.
            for k in 0..22 {
                let q = k as f32 / 22.0 * TAU;
                let (x, z) = (q.cos() * 5.8, q.sin() * 5.8);
                d.tube([x, 5.0, z], [x, if z > 1.0 { 9.0 } else { 14.5 }, z], 0.42, chene);
            }
            d.tour([0.0, 6.2, 0.0], Vec3::Y, &[(6.0, 0.0), (6.45, 0.0), (6.45, 0.7), (6.0, 0.7)], fer);
            d.arc([0.0, 13.0, 0.0], Vec3::Y, &[(6.0, 0.0), (6.45, 0.0), (6.45, 0.7), (6.0, 0.7)], (0.47, 1.03), fer);
            for k in 0..(n as i32 * 4).min(44) {
                let (r, q) = (4.6 * h(k, 0).sqrt(), h(k, 1) * TAU);
                d.boule([r * q.cos(), 5.9 + (bas - 6.6) * (k as f32 / 44.0), r * q.sin()], 1.0, uni(0.72 + 0.2 * h(k, 2), 0.16 + 0.25 * h(k, 3), 0.12));
            }
            d.tour([0.0, bas, 0.0], Vec3::Y, &[(0.0, 0.0), (5.3, 0.0), (5.3, 1.2), (0.0, 1.2)], chene);
            // La vis descend avec le plateau.
            d.tube([0.0, bas + 1.2, 0.0], [0.0, bas + 14.0, 0.0], 0.95, fer);
            for k in 0..14 {
                let y = bas + 2.0 + k as f32 * 0.85;
                d.tour([0.0, y, 0.0], Vec3::Y, &[(0.9, 0.0), (1.25, 0.2), (0.9, 0.4)], fer.teinte(0.8, 0.8, 0.8));
            }
            let o = Vec3::new(0.0, bas + 14.0, 0.0);
            let p = d.manivelle(o, Vec3::Y, 7.5, a);
            s.manivelle = Some((o, Vec3::Y, 7.5, p));
            s.entree = v3([0.0, 15.5, 5.0]);
            let jus = uni(0.80, 0.55, 0.14);
            if e.bras.is_some_and(|b| b.tours > 3.0) && n > 0 {
                s.dur.tube([0.0, 4.7, 11.0], [0.0, 1.6, 11.6], 0.22, jus);
            }
            s.seau(v3([0.0, 0.0, 12.5]), sorti / 8.0, jus);
        }
        MOULIN_MAIS => {
            let d = &mut s.dur;
            d.boite([-8.0, 0.0, -8.0], [8.0, 7.5, 8.0], chene);
            d.boite([-8.8, 7.5, -8.8], [8.8, 8.6, 8.8], chene);
            d.tour([0.0, 8.6, 0.0], Vec3::Y, &[(7.6, 0.0), (7.6, 3.0), (0.0, 3.0)], granite);
            d.dans(Mat4::from_translation(v3([0.0, 11.9, 0.0])) * Mat4::from_rotation_y(-a), |d| {
                d.tour(Vec3::ZERO, Vec3::Y, &[(7.3, 0.0), (7.3, 2.8), (1.6, 3.1), (1.6, 0.4), (0.0, 0.4)], granite.teinte(0.9, 0.88, 0.84));
                for k in 0..8 {
                    d.dans(Mat4::from_rotation_y(k as f32 * PI / 4.0), |d| d.boite([1.9, 2.95, -0.18], [6.9, 3.12, 0.18], uni(0.30, 0.29, 0.28)));
                }
            });
            // Le mais attend dans l'oeillard.
            if n > 0 {
                d.tour([0.0, 14.4, 0.0], Vec3::Y, &[(1.5, 0.0), (0.8, 0.8), (0.0, 1.0)], uni(0.93, 0.74, 0.24));
            }
            let o = v3([0.0, 15.2, 0.0]);
            d.tube([6.0 * a.cos(), 14.8, 6.0 * a.sin()], [6.0 * a.cos(), 15.2, 6.0 * a.sin()], 0.5, fer);
            d.tube([6.0 * a.cos(), 15.0, 6.0 * a.sin()], [6.0 * a.cos(), 19.0, 6.0 * a.sin()], 0.62, chene);
            s.manivelle = Some((o, Vec3::Y, 6.0, v3([6.0 * a.cos(), 17.5, 6.0 * a.sin()])));
            s.entree = v3([0.0, 17.0, 0.0]);
            // La goulotte et la huche.
            let d = &mut s.dur;
            d.boite([-1.6, 7.0, 8.0], [1.6, 7.4, 10.4], chene);
            for (p, q) in [([-5.0, 0.0, 9.0], [5.0, 0.7, 16.0]), ([-5.0, 0.7, 9.0], [5.0, 3.6, 9.6]), ([-5.0, 0.7, 15.4], [5.0, 3.6, 16.0]), ([-5.0, 0.7, 9.6], [-4.4, 3.6, 15.4]), ([4.4, 0.7, 9.6], [5.0, 3.6, 15.4])] {
                d.boite(p, q, pin);
            }
            if e.bras.is_some_and(|b| b.tours > 3.0) && n > 0 {
                d.tube([0.0, 7.0, 10.6], [0.0, 1.4, 12.0], 0.3, uni(0.95, 0.90, 0.76));
            }
            s.tas(v3([0.0, 0.7, 12.4]), 4.4, sorti / 32.0, uni(0.95, 0.90, 0.76));
        }
        BROYEUR => {
            let d = &mut s.dur;
            for (x, z) in [(-6.5, -6.5), (6.5, -6.5), (-6.5, 6.5), (6.5, 6.5)] {
                d.boite([x - 0.8, 0.0, z - 0.8], [x + 0.8, 7.0, z + 0.8], chene);
            }
            d.boite([-8.0, 7.0, -8.0], [8.0, 8.4, 8.0], chene);
            d.tour([0.0, 8.4, 0.0], Vec3::Y, &[(7.8, 0.0), (7.8, 4.4), (7.0, 4.4), (6.8, 0.8), (0.0, 0.8)], granite);
            let pate = uni(0.24, 0.13, 0.08);
            if n > 0 {
                let y = 9.5 + 0.12 * n as f32;
                d.tour([0.0, 0.0, 0.0], Vec3::Y, &[(6.8, y), (0.0, y)], pate.teinte(1.0 + 0.5 * (1.0 - e.fait), 1.0 + 0.6 * (1.0 - e.fait), 1.0 + 0.6 * (1.0 - e.fait)));
            }
            // Deux meules debout roulent sur le fond.
            d.dans(Mat4::from_translation(v3([0.0, 0.0, 0.0])) * Mat4::from_rotation_y(-a * 0.5), |d| {
                d.tube([0.0, 9.0, 0.0], [0.0, 17.0, 0.0], 0.7, fer);
                d.tube([-6.2, 12.4, 0.0], [6.2, 12.4, 0.0], 0.45, fer);
                for x in [-5.2, 3.0] {
                    d.volant([x + 1.1, 12.4, 0.0], Vec3::X, (3.0, 2.2), a * 1.2, 0, granite.teinte(0.82, 0.78, 0.76));
                    d.tour([x, 12.4, 0.0], Vec3::X, &[(0.0, 0.0), (2.7, 0.0), (2.7, 2.2), (0.0, 2.2)], granite.teinte(0.75, 0.72, 0.70));
                }
            });
            d.boite([-1.0, 17.0, -1.2], [9.4, 18.4, 1.2], fer);
            d.boite([8.0, 8.4, -1.2], [9.4, 18.0, 1.2], fer);
            let o = v3([10.0, 14.5, 0.0]);
            d.volant(o + Vec3::X * 0.6, Vec3::X, (4.6, 0.9), a, 5, fer);
            let p = d.manivelle(o + Vec3::X * 0.9, Vec3::X, 4.3, a);
            s.manivelle = Some((o + Vec3::X, Vec3::X, 4.6, p));
            s.entree = v3([0.0, 15.0, 6.0]);
            s.tas(v3([0.0, 0.0, 12.0]), 3.6, sorti / 16.0, pate);
        }
        CONCHE => {
            let d = &mut s.dur;
            d.boite([-8.0, 0.0, -10.0], [8.0, 5.0, 10.0], chene);
            for (p, q) in [([-7.0, 5.0, -10.0], [7.0, 6.4, 10.0]), ([-7.0, 6.4, -10.0], [-5.6, 11.0, 10.0]), ([5.6, 6.4, -10.0], [7.0, 11.0, 10.0]), ([-5.6, 6.4, -10.0], [5.6, 11.0, -8.8]), ([-5.6, 6.4, 8.8], [5.6, 11.0, 10.0])] {
                d.boite(p, q, granite);
            }
            let z = a.sin() * 5.2;
            let choco = uni(0.27, 0.15, 0.09);
            if n > 0 {
                let onde = |z0: f32| 8.4 + 0.5 * (-((z0 - z) / 2.5).powi(2)).exp();
                for k in 0..24 {
                    let (z0, z1) = (-8.8 + 17.6 * k as f32 / 24.0, -8.8 + 17.6 * (k + 1) as f32 / 24.0);
                    d.plan(v3([-5.6, onde(z1), z1]), Vec3::X * 11.2, Vec3::new(0.0, onde(z0) - onde(z1), z0 - z1), choco);
                }
            }
            // Le rouleau va et vient, tire par sa bielle.
            d.tour([-5.0, 9.4, z], Vec3::X, &[(0.0, 0.0), (2.6, 0.0), (2.6, 10.0), (0.0, 10.0)], granite.teinte(0.75, 0.70, 0.68));
            d.tube([6.2, 9.4, z], [9.6, 9.4, z], 0.5, fer);
            let o = v3([10.4, 10.0, -14.0]);
            let bout = o + Vec3::new(0.0, a.cos() * 4.0, a.sin() * 4.0);
            d.tube([9.6, 9.4, z], bout, 0.5, fer);
            for q in [-2.4, 0.4] {
                d.boite([10.4 + q, 0.0, -15.0], [11.4 + q, 11.0, -13.0], chene);
            }
            d.volant(o + Vec3::X * 2.4, Vec3::X, (7.6, 1.1), a, 6, fer);
            let p = d.manivelle(o + Vec3::X * 3.0, Vec3::X, 6.4, a);
            s.manivelle = Some((o + Vec3::X * 3.0, Vec3::X, 7.6, p));
            s.entree = v3([0.0, 13.0, 0.0]);
            s.sortie = v3([-3.0, 4.0, 13.0]);
            if sorti > 0.0 {
                for k in 0..(sorti as i32).min(8) {
                    let (x, y) = ((k % 2) as f32 * 4.4 - 5.4, (k / 2) as f32 * 0.7);
                    s.dur.boite([x, y, 12.0], [x + 4.0, y + 0.55, 14.4], choco);
                }
            }
        }
        MACHINE_COUDRE => {
            let d = &mut s.dur;
            for x in [-9.0, 7.8] {
                for z in [-4.6, 3.4] {
                    d.boite([x, 0.0, z], [x + 1.2, 9.0, z + 1.2], fer);
                }
                d.boite([x, 1.0, -3.4], [x + 1.2, 2.0, 3.4], fer);
            }
            d.boite([-10.5, 9.0, -6.0], [10.5, 10.2, 6.0], pin);
            let noir = NOIR();
            d.boite([-8.0, 10.2, -2.6], [8.4, 11.2, 2.6], noir);
            d.tour([6.4, 11.2, 0.0], Vec3::Y, &[(2.0, 0.0), (1.5, 1.2), (1.4, 6.0), (1.6, 7.0)], noir);
            d.tour([-6.2, 17.6, 0.0], Vec3::X, &[(0.0, 0.0), (1.5, 0.2), (1.7, 1.2), (1.35, 3.0), (1.5, 12.0), (1.8, 13.4), (0.0, 13.6)], noir);
            d.tour([-3.2, 17.6, 0.0], Vec3::X, &[(1.42, 0.0), (1.46, 0.0), (1.52, 7.0), (1.42, 7.0)], uni(0.86, 0.68, 0.30));
            d.tour([-5.0, 13.4, 0.0], Vec3::Y, &[(0.0, 0.0), (1.1, 0.0), (1.1, 4.0), (0.0, 4.0)], noir);
            // L'aiguille : un tour, un point.
            let y = 11.7 + 0.9 * (a.cos() + 1.0);
            d.tube([-5.0, y, 0.0], [-5.0, y + 2.6, 0.0], 0.14, uni(0.88, 0.90, 0.94));
            d.tube([-4.1, 11.4, 0.0], [-4.1, 13.6, 0.0], 0.2, uni(0.80, 0.82, 0.86));
            d.boite([-4.9, 11.35, -0.7], [-3.6, 11.5, 0.7], uni(0.80, 0.82, 0.86));
            // La bobine et son fil.
            d.tour([1.0, 19.2, 0.0], Vec3::Y, &[(0.9, 0.0), (0.9, 0.2), (0.6, 0.3), (0.6, 1.7), (0.9, 1.8), (0.9, 2.0), (0.0, 2.0)], uni(0.86, 0.30, 0.24));
            d.tube([1.0, 20.4, 0.6], [-5.0, 19.0, 1.0], 0.05, uni(0.95, 0.92, 0.88));
            d.tube([-5.0, 19.0, 1.0], [-5.0, y + 0.6, 0.12], 0.05, uni(0.95, 0.92, 0.88));
            if n > 0 {
                let z = 6.0 - 8.0 * e.fait;
                d.boite([-8.6, 11.2, z - 7.0], [-1.6, 11.36, z + 3.0], mat("coton"));
                for k in 0..((e.fait * 16.0) as i32) {
                    d.boite([-5.08, 11.36, z - 6.4 + k as f32 * 0.5], [-4.92, 11.42, z - 6.1 + k as f32 * 0.5], uni(0.80, 0.24, 0.20));
                }
            }
            let o = v3([9.0, 17.6, 0.0]);
            d.volant(o, Vec3::X, (3.0, 0.8), a, 6, noir);
            let p = d.manivelle(o + Vec3::X * 0.3, Vec3::X, 2.6, a);
            s.manivelle = Some((o, Vec3::X, 3.6, p));
            s.entree = v3([-5.0, 13.5, 5.0]);
            s.sortie = v3([4.0, 12.6, 4.6]);
            for k in 0..(sorti as i32).min(9) {
                s.dur.boite([1.6, 10.2 + k as f32 * 0.32, 2.6], [6.6, 10.5 + k as f32 * 0.32, 5.8], mat("coton").teinte(0.95 - 0.05 * (k % 2) as f32, 0.93, 0.90));
            }
        }
        DERRICK => {
            let d = &mut s.dur;
            d.boite([-4.0, 0.0, -14.0], [4.0, 1.0, 10.0], chene);
            for (x, z) in [(-3.0, -3.0), (3.0, -3.0), (-3.0, 3.0), (3.0, 3.0)] {
                d.tube([x, 1.0, z], [x * 0.25, 15.0, 0.0], 0.55, fer);
            }
            // Le balancier : la bielle d'un cote, la tete de l'autre.
            let o = v3([0.0, 6.0, -11.0]);
            let bout = o + Vec3::new(0.0, a.sin() * 3.2, a.cos() * 3.2);
            let angle = (a.sin() * 3.2 / 11.0).asin();
            d.dans(Mat4::from_translation(v3([0.0, 15.5, 0.0])) * Mat4::from_rotation_x(angle), |d| {
                d.boite([-0.9, -0.8, -11.6], [0.9, 0.9, 9.0], fer);
                d.arc([-0.9, 0.0, 6.0], Vec3::X, &[(0.0, 0.0), (4.2, 0.0), (4.2, 1.8), (0.0, 1.8)], (0.5, 1.0), fer);
            });
            let queue = v3([0.0, 15.5 + angle.sin() * 11.0, -angle.cos() * 11.0]);
            for x in [-1.8, 1.8] {
                d.tube(Vec3::new(x, bout.y, bout.z), Vec3::new(x * 0.6, queue.y, queue.z), 0.35, fer);
                d.dans(Mat4::from_translation(Vec3::new(x * 1.3, o.y, o.z)) * Mat4::from_rotation_x(-a), |d| {
                    d.boite([-0.4, -1.0, -4.6], [0.4, 1.0, 4.0], fer);
                    d.arc([-0.6, 0.0, -2.4], Vec3::X, &[(0.0, 0.0), (3.4, 0.0), (3.4, 1.2), (0.0, 1.2)], (0.5, 1.0), granite);
                });
            }
            d.boite([-1.6, 1.0, -13.0], [1.6, 8.0, -9.0], NOIR());
            let tete = v3([0.0, 15.5 - angle.sin() * 9.6, 10.0]);
            d.tube([0.0, 3.0, 10.0], tete, 0.2, uni(0.85, 0.87, 0.90));
            d.tour([0.0, 0.0, 10.0], Vec3::Y, &[(2.2, 0.0), (2.2, 1.0), (1.1, 1.0), (1.1, 4.0), (1.6, 4.0), (1.6, 4.8), (0.4, 5.0)], fer);
            d.tube([0.0, 3.2, 10.0], [7.0, 3.2, 10.0], 0.5, fer);
            d.tube([7.0, 3.4, 10.0], [7.0, 6.4, 10.0], 0.5, fer);
            let p = d.manivelle(o + Vec3::X * 3.2, Vec3::X, 4.6, a);
            s.manivelle = Some((o + Vec3::X * 3.2, Vec3::X, 5.0, p));
            // Le baril se remplit.
            let d = &mut s.dur;
            d.tour([10.0, 0.0, 10.0], Vec3::Y, &[(0.0, 0.1), (3.6, 0.0), (3.6, 3.0), (3.8, 3.2), (3.6, 3.4), (3.6, 6.2), (3.8, 6.4), (3.6, 6.6), (3.6, 9.4), (3.3, 9.4), (3.3, 1.0)], uni(0.16, 0.34, 0.52));
            let y = 1.0 + 8.0 * ((sorti + e.fait) / 16.0).min(1.0);
            d.tour([10.0, 0.0, 10.0], Vec3::Y, &[(3.3, y), (0.0, y)], uni(0.05, 0.045, 0.05));
            s.sortie = v3([10.0, 12.0, 10.0]);
            s.entree = v3([0.0, 6.0, 10.0]);
        }
        PRESSE_FROMAGE => {
            let d = &mut s.dur;
            for (x, z) in [(-8.0, -5.0), (6.6, -5.0), (-8.0, 3.6), (6.6, 3.6)] {
                d.boite([x, 0.0, z], [x + 1.4, 7.0, z + 1.4], pin);
            }
            d.boite([-9.4, 7.0, -6.4], [9.4, 8.2, 6.4], pin);
            d.boite([-4.6, 8.2, -4.6], [4.6, 8.8, 4.6], pin);
            let serre = 1.0 - 0.32 * e.fait;
            if n > 0 || sorti > 0.0 {
                d.tour([0.0, 8.8, 0.0], Vec3::Y, &[(3.7, 0.0), (3.7, 4.0 * serre), (0.0, 4.0 * serre)], uni(0.96, 0.88, 0.62));
            }
            // Le moule de bois, coupe devant, et son couvercle.
            d.arc([0.0, 8.8, 0.0], Vec3::Y, &[(3.8, 0.0), (4.3, 0.0), (4.3, 4.4), (3.8, 4.4), (3.8, 0.0)], (0.46, 1.04), chene);
            let y = 8.8 + 4.0 * serre;
            d.tour([0.0, y, 0.0], Vec3::Y, &[(0.0, 0.0), (3.7, 0.0), (3.7, 0.9), (0.0, 0.9)], chene);
            d.boite([-0.9, y + 0.9, -0.9], [0.9, y + 3.4, 0.9], chene);
            // Le levier tourne sur le montant ; plus le poids est loin, plus il serre.
            d.boite([-9.0, 8.2, -1.6], [-7.4, 18.0, 1.6], pin);
            let (pivot, haut) = (v3([-8.2, 15.6, 0.0]), y + 3.4);
            let q = ((haut + 0.7 - pivot.y) / 8.2).atan();
            let w = e.poids.unwrap_or(0.5);
            d.dans(Mat4::from_translation(pivot) * Mat4::from_rotation_z(q), |d| {
                d.boite([-1.0, -0.7, -0.7], [27.0, 0.7, 0.7], chene);
                d.tube([0.0, 0.0, -1.9], [0.0, 0.0, 1.9], 0.4, fer);
                let x = 11.5 + 14.0 * w;
                d.tube([x, -0.7, 0.0], [x, -3.4, 0.0], 0.22, fer);
                d.tour([x, 0.0, -0.85], Vec3::Z, &[(1.0, 0.0), (1.2, 0.0), (1.2, 1.7), (1.0, 1.7)], fer);
                d.tour([x, -8.0, 0.0], Vec3::Y, &[(0.0, 0.0), (2.2, 0.0), (2.4, 0.6), (2.3, 4.0), (1.4, 4.7), (0.0, 4.8)], granite);
            });
            let au = |x: f32| pivot + Quat::from_rotation_z(q) * Vec3::new(x, -5.6, 0.0);
            s.poids = Some((au(11.5), au(25.5)));
            if n > 0 && e.fait > 0.0 {
                s.dur.tube([0.0, 8.2, 4.6], [0.0, 3.4, 8.0], 0.12, uni(0.93, 0.94, 0.80));
            }
            s.seau(v3([0.0, 0.0, 9.6]), e.fait * 0.7, uni(0.93, 0.94, 0.80));
            s.entree = v3([0.0, 15.0, 5.2]);
            s.sortie = v3([-4.0, 10.0, 6.8]);
        }
        SECHOIR => {
            let d = &mut s.dur;
            for x in [-10.0, 9.0] {
                for z in [-5.0, 4.0] {
                    d.tube([x + 0.5, 0.0, z + 0.5], [x + 0.5, 20.0, 0.0], 0.55, pin);
                }
            }
            for (k, y) in [18.6, 12.0].into_iter().enumerate() {
                let z = if k == 0 { 0.0 } else { 1.6 };
                d.tube([-11.0, y, z], [11.0, y, z], 0.4, pin);
                for q in 0..6 {
                    s.places.push(v3([-8.0 + 3.2 * q as f32, y - 2.6, z]));
                }
            }
            for p in s.places.iter().take(n as usize) {
                d.tube(*p + Vec3::Y * 2.4, *p + Vec3::Y * 1.2, 0.08, uni(0.85, 0.80, 0.68));
            }
            s.entree = v3([0.0, 21.0, 0.0]);
            s.sortie = v3([0.0, 3.0, 8.0]);
            d.boite([-4.0, 0.0, 5.0], [4.0, 0.8, 11.0], pin);
        }
        FRITEUSE => {
            s.fourneau((8.5, 9.0, 8.0), granite, e);
            let chaud = e.feu.map_or(20.0, |f| f.t);
            let d = &mut s.dur;
            d.tour([0.0, 9.0, 0.0], Vec3::Y, &[(6.6, 0.0), (7.2, 0.6), (7.4, 6.6), (8.2, 6.6), (8.2, 7.0), (6.9, 7.0), (6.7, 0.8), (0.0, 0.8)], fer);
            let fume = ((chaud - 150.0) / 100.0).clamp(0.0, 1.0);
            s.clair.tour([0.0, 0.0, 0.0], Vec3::Y, &[(6.8, 14.0), (0.0, 14.0)], uni(0.90 - 0.45 * fume, 0.66 - 0.42 * fume, 0.20 - 0.10 * fume).voile(0.72));
            for k in 0..(n as usize).min(8) {
                let q = k as f32 / (n as f32).min(8.0) * TAU + 0.5;
                let r = if n > 1 { 3.7 } else { 0.0 };
                s.places.push(Vec3::new(r * q.cos(), 14.3 + 0.2 * (t * 2.0 + q * 3.0).sin(), r * q.sin()));
            }
            // L'huile chante autour de ce qui y cuit.
            if chaud > 110.0 && n > 0 {
                for k in 0..26 {
                    let (r, q, vie) = (6.0 * h(k, 0).sqrt(), h(k, 1) * TAU, (h(k, 2) + 0.9 * t).fract());
                    s.clair.boule([r * q.cos(), 14.05, r * q.sin()], 0.12 + 0.34 * vie, uni(1.0, 0.94, 0.70).voile(0.75 * (1.0 - vie)));
                }
            }
            if chaud > 205.0 {
                s.fumee.push(v3([0.0, 15.0, 0.0]));
            } else if chaud > 100.0 && n > 0 {
                s.vapeur.push(v3([0.0, 15.0, 0.0]));
            }
            s.tuyau(v3([0.0, 9.0, -9.6]), 13.0, e);
            s.dur.boite([-1.6, 5.0, -10.8], [1.6, 9.0, -8.0], granite);
            s.entree = v3([0.0, 18.0, 2.0]);
            s.dur.tour([12.6, 0.0, 6.0], Vec3::Y, &[(0.0, 0.1), (3.0, 0.1), (3.9, 1.6), (3.5, 1.6), (2.8, 0.5), (0.0, 0.5)], fer);
            s.sortie = v3([12.6, 3.4, 6.0]);
        }
        EVAPORATEUR => {
            s.fourneau((11.0, 8.0, 7.5), brique, e);
            let d = &mut s.dur;
            for (p, q) in [([-11.5, 8.0, -8.0], [11.5, 8.5, 8.0]), ([-11.5, 8.5, -8.0], [11.5, 12.0, -7.5]), ([-11.5, 8.5, 7.5], [11.5, 11.0, 8.0]), ([-11.5, 8.5, -7.5], [-11.0, 12.0, 7.5]), ([11.0, 8.5, -7.5], [11.5, 12.0, 7.5])] {
                d.boite(p, q, uni(0.70, 0.73, 0.78));
            }
            for k in [-1.0, 1.0] {
                d.boite([k * 3.8 - 0.2, 8.5, -7.5], [k * 3.8 + 0.2, 10.8, if k > 0.0 { 5.0 } else { 7.5 }], uni(0.66, 0.69, 0.74));
            }
            if n > 0 {
                let y = 10.7 - 1.4 * e.fait;
                s.clair.plan(v3([-11.0, y, 7.5]), Vec3::X * 22.0, -Vec3::Z * 15.0, uni(0.92, 0.80 - 0.36 * e.fait, 0.56 - 0.46 * e.fait).voile(0.62 + 0.3 * e.fait));
                if e.feu.is_some_and(|f| f.t > 80.0) {
                    s.vapeur.extend([v3([-7.0, y, 0.0]), v3([0.0, y, -3.0]), v3([7.0, y, 2.0])]);
                }
            }
            s.tuyau(v3([-8.0, 8.0, -9.6]), 14.0, e);
            s.dur.boite([-9.6, 3.0, -10.8], [-6.4, 8.0, -7.4], brique);
            s.entree = v3([0.0, 14.0, 3.0]);
            s.seau(v3([14.6, 0.0, 4.0]), sorti / 16.0, uni(0.62, 0.28, 0.06));
        }
        FUMOIR => {
            let d = &mut s.dur;
            let noir = NOIR();
            for (x, z) in [(-9.0, -4.0), (8.0, -4.0), (-9.0, 4.0), (8.0, 4.0)] {
                d.boite([x - 0.5, 0.0, z - 0.5], [x + 0.5, 7.0, z + 0.5], fer);
            }
            // La cuve, ouverte devant : on voit la viande sur ses grilles.
            d.arc([-10.0, 12.0, 0.0], Vec3::X, &[(6.4, 0.0), (6.4, 19.0)], (0.66, 1.38), noir);
            d.arc([-9.8, 12.0, 0.0], Vec3::X, &[(6.1, 0.0), (6.1, 18.6)], (0.66, 1.38), uni(0.22, 0.17, 0.14));
            d.tour([-10.0, 12.0, 0.0], Vec3::X, &[(0.0, 0.0), (6.4, 0.0), (6.4, 0.3), (0.0, 0.3)], noir);
            d.tour([8.7, 12.0, 0.0], Vec3::X, &[(0.0, 0.0), (6.4, 0.0), (6.4, 0.3), (0.0, 0.3)], noir);
            for y in [10.0, 14.0] {
                for k in 0..13 {
                    let z = -4.8 + 0.75 * k as f32;
                    d.tube([-9.6, y, z], [8.6, y, z], 0.1, uni(0.70, 0.72, 0.76));
                }
                for k in 0..4 {
                    s.places.push(v3([-7.0 + 4.6 * k as f32, y + 1.4, 1.0]));
                }
            }
            // Le foyer a cote : seule sa fumee passe dans la cuve.
            let d = &mut s.dur;
            for (p, q) in [([9.4, 3.0, -4.0], [17.0, 3.8, 4.0]), ([9.4, 3.8, -4.0], [17.0, 11.0, -3.3]), ([9.4, 3.8, -3.3], [10.0, 11.0, 4.0]), ([16.4, 3.8, -3.3], [17.0, 11.0, 4.0]), ([9.4, 11.0, -4.0], [17.0, 11.7, 4.0]), ([10.0, 8.6, 3.4], [16.4, 11.0, 4.0])] {
                d.boite(p, q, noir);
            }
            for (x, z) in [(10.0, -3.0), (16.0, -3.0), (10.0, 3.0), (16.0, 3.0)] {
                d.boite([x - 0.4, 0.0, z - 0.4], [x + 0.4, 3.0, z + 0.4], fer);
            }
            if let Some(f) = e.feu {
                d.boite([10.0 + 6.0 * f.air, 3.9, 3.9], [16.0 + 6.0 * f.air, 5.2, 4.2], fer);
            }
            s.charbon(v3([13.2, 4.6, 0.0]), (2.4, 2.2), e);
            s.foyer = Some(v3([13.2, 6.0, 4.0]));
            s.tuyau(v3([-7.5, 17.0, 0.0]), 9.0, e);
            s.entree = v3([-0.8, 19.6, 3.0]);
            s.dur.boite([-6.0, 0.0, 8.0], [6.0, 0.8, 13.0], pin);
            s.sortie = v3([0.0, 3.0, 10.5]);
        }
        shared::blocks::YAKUEN => {
            // Le fourneau de brique, la cucurbite de cuivre, son chapiteau et son col de cygne ; le serpentin dans le tonneau d'eau
            // froide, et un robinet a trois becs.
            s.fourneau((6.4, 8.6, 5.8), brique, e);
            // (Le foyer est de travers : tout le reste de la scene se pose autour de lui.)
            let d = &mut s.dur;
            d.tube([-5.2, 8.6, -4.4], [-5.2, 24.0, -4.4], 0.9, fer);
            s.fumee.push(v3([-5.2, 24.4, -4.4]));
            d.tour([0.0, 8.2, 0.0], Vec3::Y, &[(0.0, 0.0), (4.6, 0.0), (5.3, 1.6), (5.4, 4.0), (4.4, 6.4), (2.6, 7.6), (2.3, 9.0), (2.9, 9.8), (3.4, 11.4), (2.8, 13.2), (1.2, 14.2), (0.0, 14.4)], cuivre);
            for y in [1.6, 7.6, 9.8] {
                let r = if y < 2.0 { 5.35 } else if y < 8.0 { 2.7 } else { 3.0 };
                d.tour([0.0, 8.2 + y, 0.0], Vec3::Y, &[(r, -0.3), (r + 0.25, 0.0), (r, 0.3)], cuivre.teinte(0.8, 0.8, 0.8));
            }
            // Le col : il monte un peu, puis redescend vers le tonneau.
            let col: Vec<Vec3> = (0..=14).map(|k| { let u = k as f32 / 14.0; v3([1.8 + 12.2 * u, 20.6 + 2.6 * (u * PI * 0.72).sin() - 4.2 * u * u, 0.0]) }).collect();
            for (k, w) in col.windows(2).enumerate() {
                d.tube(w[0], w[1], 1.25 - 0.05 * k as f32, cuivre);
            }
            let bout = col[14];
            // Le tonneau : on voit l'eau, et le serpentin qui y descend.
            d.tour([14.0, 5.2, 0.0], Vec3::Y, &[(0.0, 0.0), (4.6, 0.0), (5.4, 4.6), (4.9, 9.4), (4.4, 9.4), (4.6, 6.0)], chene);
            for (y, r) in [(1.2, 4.9), (7.4, 5.2)] {
                d.tour([14.0, 5.2 + y, 0.0], Vec3::Y, &[(r, 0.0), (r + 0.16, 0.0), (r + 0.16, 0.7), (r, 0.7)], fer);
            }
            d.tour([14.0, 0.0, 0.0], Vec3::Y, &[(4.8, 0.0), (4.6, 5.2), (0.0, 5.2)], granite);
            d.tour([14.0, 5.2, 0.0], Vec3::Y, &[(4.55, 8.2), (0.0, 8.2)], uni(0.24, 0.46, 0.62).luit(0.2));
            d.tube(bout, [14.0, 13.6, 0.0], 0.62, cuivre);
            for k in 0..10 {
                let q = |k: i32| { let u = k as f32 / 10.0 * TAU; v3([14.0 + 3.0 * u.cos(), 13.55 + 0.012 * k as f32, 3.0 * u.sin()]) };
                d.tube(q(k), q(k + 1), 0.36, cuivre);
            }
            // Le bec, sa rampe et ses trois fioles, sur une tablette.
            d.tube([14.0, 8.6, 4.8], [14.0, 8.2, 8.4], 0.55, cuivre);
            d.tube([9.6, 8.2, 8.4], [18.4, 8.2, 8.4], 0.5, cuivre);
            d.boite([8.0, 1.6, 6.2], [20.0, 2.4, 11.2], pin);
            for (px, pz) in [(8.8, 6.8), (19.2, 6.8), (8.8, 10.6), (19.2, 10.6)] {
                d.boite([px - 0.5, 0.0, pz - 0.5], [px + 0.5, 1.6, pz + 0.5], pin);
            }
            let passe = e.fera.is_some() && e.feu.is_some_and(|f| f.t >= f.bon.0 - 8.0);
            for k in 0..3usize {
                let c = v3([10.2 + 3.8 * k as f32, 2.4, 8.4]);
                d.tube(c + Vec3::Y * 5.8, c + Vec3::Y * 5.0, 0.36, cuivre);
                if let Some(st) = e.fioles[k] {
                    let v = shared::potion::of(&st).map_or(0x88aacc, shared::potion::color);
                    let teinte = |x: u32| ((v >> x) & 255) as f32 / 255.0;
                    let liquide = uni(teinte(16), teinte(8), teinte(0)).luit(0.35);
                    d.tour(c, Vec3::Y, &[(0.0, 0.05), (1.25, 0.05), (1.3, 0.5), (1.0, 1.9), (0.0, 1.9)], liquide);
                    s.clair.tour(c, Vec3::Y, &[(1.45, 0.0), (1.5, 0.6), (1.2, 2.1), (0.6, 2.9), (0.55, 4.2), (0.8, 4.3)], uni(0.80, 0.90, 0.95).voile(0.34).luit(0.3));
                    if passe {
                        let u = ((t * 1.3 + k as f32 * 0.37).fract()).powi(2);
                        d.boule(c + Vec3::Y * (4.9 - 2.9 * u), 0.17, liquide);
                    }
                }
                s.becs.push(c + Vec3::Y * 1.8);
            }
            // Le manometre d'un chapiteau : ce qui infuse se voit a son hublot.
            d.tour([0.0, 12.0, 5.0], Vec3::new(0.0, 0.25, 1.0).normalize(), &[(1.5, 0.0), (1.5, 0.5), (1.1, 0.5)], fer);
            let bout_ = if n > 0 { if passe { uni(0.62, 0.86, 0.46).luit(0.6) } else { uni(0.40, 0.52, 0.34).luit(0.2) } } else { uni(0.12, 0.12, 0.14) };
            d.tour([0.0, 12.0, 5.0], Vec3::new(0.0, 0.25, 1.0).normalize(), &[(1.1, 0.35), (0.0, 0.35)], bout_);
            if passe {
                s.vapeur.push(v3([14.0, 13.8, 0.0]));
            }
            s.entree = v3([0.0, 15.0, 5.4]);
            s.sortie = v3([14.0, 5.0, 11.0]);
        }
        CHAUDRON_CUIVRE => {
            // Une potence le tient au-dessus du feu : on l'ecarte quand il est assez chaud.
            let d = &mut s.dur;
            d.boite([-12.0, 0.0, -1.0], [-10.0, 25.0, 1.0], pin);
            d.boite([-12.0, 22.6, -0.9], [3.0, 24.4, 0.9], pin);
            d.tube([-10.6, 15.0, 0.0], [-3.0, 22.6, 0.0], 0.7, pin);
            d.tube([0.0, 22.6, 0.0], [0.0, 19.0, 0.0], 0.25, fer);
            for k in 0..12 {
                let q = |k: i32| { let t = k as f32 / 12.0 * PI; v3([7.4 * t.cos(), 13.6 + 5.6 * t.sin(), 0.0]) };
                d.tube(q(k), q(k + 1), 0.3, fer);
            }
            d.tour([0.0, 4.6, 0.0], Vec3::Y, &[(0.0, 0.0), (3.4, 0.3), (6.0, 1.8), (7.4, 4.4), (7.8, 8.0), (7.6, 9.4), (8.1, 9.6), (8.1, 9.9), (7.3, 9.8), (7.4, 8.0), (7.0, 4.6)], cuivre);
            let y = 12.2;
            d.tour([0.0, 0.0, 0.0], Vec3::Y, &[(7.3, y), (0.0, y)], if n > 0 { uni(0.97, 0.95 - 0.04 * e.fait, 0.88 - 0.16 * e.fait) } else { uni(0.30, 0.16, 0.10) });
            if n > 0 {
                // Le caille se fait en grains, et le brassoir tourne.
                for k in 0..((e.fait * 40.0) as i32) {
                    let (r, q) = (6.2 * h(k, 0).sqrt(), h(k, 1) * TAU + t * 0.25);
                    d.boule([r * q.cos(), y + 0.05, r * q.sin()], 0.32, uni(1.0, 0.98, 0.90));
                }
                let q = t * 0.9;
                d.tube([2.4 * q.cos(), y - 2.0, 2.4 * q.sin()], [4.0 * q.cos() + 0.8, y + 9.0, 4.0 * q.sin() + 1.4], 0.32, pin);
                if e.feu.is_some_and(|f| f.t > 45.0) {
                    s.vapeur.push(v3([0.0, y, 0.0]));
                }
            }
            for k in 0..14 {
                let q = k as f32 / 14.0 * TAU;
                let g = 0.42 + 0.12 * h(k, 9);
                s.dur.boule([8.6 * q.cos(), 0.6, 8.6 * q.sin()], 1.35, uni(g, g, g * 1.04));
            }
            s.charbon(v3([0.0, 0.6, 0.0]), (4.6, 4.6), e);
            s.foyer = Some(v3([0.0, 2.0, 6.5]));
            s.entree = v3([0.0, 17.0, 3.0]);
            s.sortie = v3([12.0, 4.0, 6.0]);
            s.dur.boite([9.0, 0.0, 3.6], [15.0, 1.8, 8.6], pin);
            if sorti > 0.0 {
                s.dur.tour([12.0, 1.8, 6.0], Vec3::Y, &[(2.4, 0.0), (2.4, 1.6), (0.0, 1.6)], uni(0.97, 0.91, 0.70));
            }
        }
        TORREFACTEUR => {
            s.fourneau((8.0, 8.0, 7.0), brique, e);
            let chaud = e.feu.map_or(20.0, |f| f.t);
            // Le tambour perce tourne dans la chaleur du feu.
            let tourne = if e.feu.is_some_and(|f| f.allume) { t * 1.6 } else { 0.0 };
            let d = &mut s.dur;
            for x in [-9.4, 8.2] {
                d.boite([x, 8.0, -1.4], [x + 1.2, 14.0, 1.4], fer);
            }
            d.tube([-10.0, 13.0, 0.0], [10.4, 13.0, 0.0], 0.45, fer);
            d.arc([-7.4, 13.0, 0.0], Vec3::X, &[(4.6, 0.0), (4.6, 14.8)], (0.70, 1.40), fer.chaud(chaud));
            for x in [-7.4, 7.2] {
                d.tour([x, 13.0, 0.0], Vec3::X, &[(0.0, 0.0), (4.6, 0.0), (4.6, 0.3), (0.0, 0.3)], fer);
            }
            d.dans(Mat4::from_translation(v3([0.0, 13.0, 0.0])) * Mat4::from_rotation_x(tourne), |d| {
                for k in 0..4 {
                    d.dans(Mat4::from_rotation_x(k as f32 * PI / 2.0), |d| d.boite([-7.0, -4.4, -0.12], [7.0, -2.6, 0.12], fer));
                }
            });
            let brun = |k: i32| uni(0.62 - 0.36 * e.fait, 0.42 - 0.28 * e.fait, 0.28 - 0.20 * e.fait).teinte(0.85 + 0.3 * h(k, 5), 0.9, 0.9);
            for k in 0..(n as i32 * 9).min(70) {
                let q = -PI * 0.5 + (h(k, 1) - 0.42) * 1.7 + (tourne * 2.0 + h(k, 3) * 9.0).sin() * 0.12;
                let r = 4.1 - 1.2 * h(k, 2);
                d.boule([-6.6 + 13.2 * h(k, 0), 13.0 + r * q.sin(), -r * q.cos()], 0.42, brun(k));
            }
            d.manivelle([10.4, 13.0, 0.0], Vec3::X, 3.2, tourne);
            s.tuyau(v3([-5.0, 8.0, -8.8]), 15.0, e);
            s.dur.boite([-6.6, 3.0, -10.0], [-3.4, 8.0, -6.8], brique);
            s.entree = v3([0.0, 19.4, 2.0]);
            s.dur.tour([13.0, 0.0, 6.0], Vec3::Y, &[(0.0, 0.1), (3.6, 0.1), (4.2, 1.8), (3.8, 1.8), (3.4, 0.5), (0.0, 0.5)], cuivre);
            for k in 0..(sorti as i32 * 4).min(40) {
                let (r, q) = (3.0 * h(k, 6).sqrt(), h(k, 7) * TAU);
                s.dur.boule([13.0 + r * q.cos(), 0.8 + 0.5 * h(k, 8), 6.0 + r * q.sin()], 0.42, uni(0.26, 0.14, 0.08));
            }
            s.sortie = v3([13.0, 3.6, 6.0]);
        }
        // Un poele de fonte : sa plaque chauffe, et la poele dessus.
        _ => {
            s.fourneau((8.0, 12.0, 7.0), NOIR(), e);
            let chaud = e.feu.map_or(20.0, |f| f.t);
            let d = &mut s.dur;
            d.boite([-9.0, 12.0, -8.0], [9.0, 13.0, 8.0], fer.teinte(0.55, 0.56, 0.6).chaud(chaud * 1.35));
            for k in 0..2 {
                d.tour([-4.0 + 8.0 * k as f32, 13.02, -1.0], Vec3::Y, &[(3.4, 0.0), (3.2, 0.05), (0.0, 0.05)], uni(0.10, 0.10, 0.12).chaud(chaud * 1.6));
            }
            d.tour([-3.6, 13.1, 0.6], Vec3::Y, &[(0.0, 0.0), (4.0, 0.0), (4.9, 1.3), (4.6, 1.3), (3.9, 0.3), (0.0, 0.3)], fer);
            d.tube([-3.6 + 4.4, 14.2, 2.4], [6.0, 15.4, 9.6], 0.4, chene);
            for k in 0..(n as usize).min(7) {
                let q = k as f32 / 6.0 * TAU;
                let r = if k == 6 || n == 1 { 0.0 } else { 2.5 };
                s.places.push(v3([-3.6 + r * q.cos(), 14.3, 0.6 + r * q.sin()]));
            }
            if chaud > 120.0 && n > 0 {
                s.vapeur.push(v3([-3.6, 14.6, 0.6]));
            }
            s.tuyau(v3([5.6, 13.0, -5.4]), 15.0, e);
            s.entree = v3([-3.6, 18.0, 2.0]);
            s.dur.boite([10.6, 0.0, 1.0], [17.4, 0.7, 7.0], pin);
            s.sortie = v3([14.0, 2.6, 4.0]);
        }
    }
    s
}
