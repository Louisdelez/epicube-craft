//! Les grottes de la Suisse (lot A8) : les grandes salles du calcaire du Jura sous leur doline, les gouffres qui
//! tombent du pre dans une salle profonde, les galeries a cristaux dans le granit et le gneiss des Alpes, et la grotte a
//! plusieurs etages du Trou sans fond (`merveilles`). Une grotte au plus par carre de 256 blocs ; on y entre toujours
//! depuis la surface, a pied, par une rampe. Tout se calcule par colonne, sur le relief brut : deux chunks voisins
//! n'ont rien a se dire, et les merveilles peuvent s'en servir sans s'appeler elles-memes.
use super::contrees::{CALC, CALC_GRIS, GNEISS, GRANIT};
use super::regions::Region;
use crate::apport::{BLOC_CRISTAL, FENTE_CRISTAL, FENTE_FLUORITE, FENTE_FUME};
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::gen::{set_m, Seed};
use crate::shonyu;
use crate::util::{hash, noise2, Rng};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Un carre de `PAS` blocs a une grotte au plus.
pub const PAS: i32 = 256;
/// Jusqu'ou une grotte s'etend autour de sa place (le Trou sans fond, plus loin, est une merveille).
const PORTEE: i32 = 170;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte {
    Jura,
    Gouffre,
    Cristaux,
    Etages,
}

/// Les grottes qu'on cherche (le Trou sans fond se cherche avec les merveilles).
pub const SORTES: [Sorte; 3] = [Sorte::Jura, Sorte::Gouffre, Sorte::Cristaux];

impl Sorte {
    pub fn mot(self) -> &'static str {
        ["grotte_du_jura", "gouffre", "galerie_a_cristaux", "trou_sans_fond"][self as usize]
    }

    pub fn nom(self) -> &'static str {
        ["Grotte du Jura", "Gouffre", "Galerie à cristaux", "Trou sans fond"][self as usize]
    }
}

/// La hauteur du plus haut talus d'une rampe.
const TALUS: i32 = 9;

/// Un vide sous terre. Pour chaque colonne, il donne une tranche d'air (bas et haut compris).
#[derive(Clone, Debug)]
enum Vide {
    /// Une salle en oeuf, au plancher presque plat, avec ses lacs.
    Salle { c: [f64; 3], r: [f64; 3], sol: i32, lacs: bool },
    /// Un boyau au plancher plat en travers, en pente douce le long, sous une voute.
    Galerie { a: [f64; 3], b: [f64; 3], r: f64, h: f64 },
    /// Un puits evase qui monte jusqu'au ciel.
    Puits { x: f64, z: f64, r: f64, bas: i32, haut: i32 },
}

impl Vide {
    fn boite(&self) -> [i32; 4] {
        let f = |x: f64, z: f64, rx: f64, rz: f64| [(x - rx) as i32 - 3, (z - rz) as i32 - 3, (x + rx) as i32 + 3, (z + rz) as i32 + 3];
        match *self {
            Vide::Salle { c, r, .. } => f(c[0], c[2], r[0] * 1.15, r[2] * 1.15),
            Vide::Galerie { a, b, r, .. } => {
                let (p, q) = (f(a[0], a[2], r, r), f(b[0], b[2], r, r));
                [p[0].min(q[0]), p[1].min(q[1]), p[2].max(q[2]), p[3].max(q[3])]
            }
            Vide::Puits { x, z, r, .. } => f(x, z, r * 1.7, r * 1.7),
        }
    }

    /// La tranche d'air de cette colonne, dans un vide grossi de `g` blocs ; et le haut du lac, s'il y en a un dessous.
    fn tranche(&self, seed: Seed, x: i32, z: i32, g: f64) -> Option<(i32, i32, Option<i32>)> {
        let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
        match *self {
            Vide::Salle { c, r, sol, lacs } => {
                let d = ((fx - c[0]) / (r[0] + g)).powi(2) + ((fz - c[2]) / (r[2] + g)).powi(2);
                let d = d + noise2(fx / 13.0, fz / 13.0, seed.wrapping_add(0x5E41)) as f64 * 0.22;
                if d >= 1.0 {
                    return None;
                }
                let demi = (r[1] + g) * (1.0 - d.max(0.0)).sqrt();
                let bosse = noise2(fx / 9.0, fz / 9.0, seed.wrapping_add(0x5E42)) as f64;
                let haut = (c[1] + demi + bosse * 2.5) as i32;
                let bas = ((c[1] - demi) as i32).max(sol + (bosse * 2.2).max(0.0) as i32 - g as i32);
                let lac = lacs && d < 0.6 && noise2(fx / 17.0, fz / 17.0, seed.wrapping_add(0x5E43)) > 0.3;
                (haut - bas >= 2).then_some(if lac { (sol - 3 - g as i32, haut, Some(sol - 1)) } else { (bas, haut, None) })
            }
            Vide::Galerie { a, b, r, h } => {
                let (ux, uz) = (b[0] - a[0], b[2] - a[2]);
                let l2 = (ux * ux + uz * uz).max(1e-6);
                let t = (((fx - a[0]) * ux + (fz - a[2]) * uz) / l2).clamp(0.0, 1.0);
                let d = ((fx - a[0] - ux * t).powi(2) + (fz - a[2] - uz * t).powi(2)).sqrt() / (r + g);
                if d >= 1.0 {
                    return None;
                }
                let y = a[1] + (b[1] - a[1]) * t;
                Some((y.floor() as i32 - g as i32, (y + 2.0 + (h - 2.0 + g) * (1.0 - d * d).sqrt()) as i32, None))
            }
            Vide::Puits { x: px, z: pz, r, bas, haut } => {
                let d = ((fx - px).powi(2) + (fz - pz).powi(2)).sqrt() + noise2(fx / 5.0, fz / 5.0, seed.wrapping_add(0x5E44)) as f64 * 0.8;
                (d < r * 1.6 + g).then(|| (bas + (((d - r - g).max(0.0) / (r * 0.6)) * (haut - bas) as f64) as i32, haut + 60, None))
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct Grotte {
    pub sorte: Sorte,
    /// Ou l'on entre : la premiere case d'air, a la surface.
    pub entree: [i32; 3],
    /// Le plancher du fond, ou l'on arrive a pied.
    pub fond: [i32; 3],
    /// Ce qui s'ouvre au ciel : rien n'y pousse (x, z, rayon).
    pub jours: Vec<[i32; 3]>,
    vides: Vec<Vide>,
    pub boite: [i32; 4],
    /// Combien d'etages de salles.
    pub etages: usize,
    grain: u32,
}

impl Grotte {
    fn neuve(sorte: Sorte, entree: [i32; 3], fond: [i32; 3], jours: Vec<[i32; 3]>, vides: Vec<Vide>, etages: usize, grain: u32) -> Grotte {
        let boite = vides.iter().map(Vide::boite).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap();
        Grotte { sorte, entree, fond, jours, vides, boite, etages, grain }
    }

    pub fn touche(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> bool {
        self.boite[0] <= x1 && self.boite[2] >= x0 && self.boite[1] <= z1 && self.boite[3] >= z0
    }

    /// Cette colonne s'ouvre-t-elle au ciel, a `marge` blocs pres ?
    pub fn ouvre(&self, x: i32, z: i32, marge: i32) -> bool {
        self.jours.iter().any(|j| (x - j[0]).pow(2) + (z - j[1]).pow(2) <= (j[2] + marge).pow(2))
    }
}

fn sol(seed: Seed, x: f64, z: f64) -> i32 {
    super::relief::colonne(seed, x.floor() as i32, z.floor() as i32).h
}

/// Le plus bas du terrain sur un disque ; None s'il y a de l'eau ou le chemin des cols.
fn terrain(seed: Seed, x: i32, z: i32, r: i32) -> Option<i32> {
    let mut bas = i32::MAX;
    for a in -2..=2 {
        for b in -2..=2 {
            let col = super::relief::colonne(seed, x + a * r / 2, z + b * r / 2);
            if col.riviere || col.h < seed.sea() + 5 || col.eau > col.h || col.trait_ == super::relief::Trait::Chemin {
                return None;
            }
            bas = bas.min(col.h);
        }
    }
    Some(bas)
}

/// La rampe qui monte de `p` jusqu'au jour : elle sort dans la pente, sans marche trop haute.
fn rampe(seed: Seed, p: [f64; 3], depart: f64, r: f64, tirage: u32) -> Option<(Vide, [i32; 3])> {
    for k in 0..16u32 {
        let a = ((tirage + k * 7) % 16) as f64 / 16.0 * std::f64::consts::TAU;
        let (co, si) = (a.cos(), a.sin());
        let pied = [p[0] + co * depart, p[1], p[2] + si * depart];
        let mut l = 24.0;
        while l < 130.0 {
            let (x, z) = (pied[0] + co * l, pied[2] + si * l);
            let h = sol(seed, x, z) as f64 + 1.0;
            let pente = (h - pied[1]) / l;
            if pente < 0.82 {
                let dehors = sol(seed, x + co * (r + 2.0), z + si * (r + 2.0)) as f64 + 1.0;
                let col = super::relief::colonne(seed, x as i32, z as i32);
                // Jusqu'a la sortie, la rampe reste sous terre : un vallon entre deux la couperait.
                let couverte = (1..((l - 8.0) / 4.0) as i32).all(|k| {
                    let t = k as f64 * 4.0;
                    sol(seed, pied[0] + co * t, pied[2] + si * t) as f64 >= pied[1] + pente * t + 4.0
                });
                if couverte && pente > 0.15 && dehors <= h + 1.0 && dehors >= h - 5.0 && col.h > seed.sea() + 2 && col.eau <= col.h && !col.riviere {
                    return Some((Vide::Galerie { a: pied, b: [x, h, z], r, h: 5.0 }, [x.floor() as i32, h as i32, z.floor() as i32]));
                }
                break;
            }
            l += 4.0;
        }
    }
    None
}

/// Une grande grotte de calcaire sous une doline, autour de (`x`, `z`).
fn jura(seed: Seed, x: i32, z: i32, tirage: u32) -> Option<Grotte> {
    let bas = terrain(seed, x, z, 30)?;
    let mut rng = Rng::new(tirage as u64 | 1);
    let mut f = |a: f64, b: f64| a + (b - a) * rng.f() as f64;
    let r = [f(22.0, 30.0), f(10.0, 14.0), f(18.0, 26.0)];
    let cy = bas as f64 - 8.0 - r[1];
    let plancher = (cy - r[1] * 0.62) as i32;
    if plancher < 24 {
        return None;
    }
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    let mut vides = vec![Vide::Salle { c: [fx, cy, fz], r, sol: plancher, lacs: true }];
    let tour = f(0.0, 6.28);
    for k in 0..3 {
        let a = tour + k as f64 * std::f64::consts::TAU / 3.0 + f(-0.3, 0.3);
        let d = r[0].max(r[2]) + f(12.0, 20.0);
        let (sx, sz) = (fx + a.cos() * d, fz + a.sin() * d);
        let g = [f(9.0, 13.0), f(6.0, 8.0), f(9.0, 13.0)];
        let s = plancher + [0, -4, 3][k as usize];
        vides.push(Vide::Salle { c: [sx, s as f64 + g[1] * 0.6, sz], r: g, sol: s, lacs: k == 1 });
        vides.push(Vide::Galerie { a: [fx + a.cos() * r[0].min(r[2]) * 0.6, plancher as f64, fz + a.sin() * r[0].min(r[2]) * 0.6], b: [sx, s as f64, sz], r: 3.4, h: 5.0 });
    }
    let (monte, entree) = rampe(seed, [fx, plancher as f64, fz], r[0].min(r[2]) * 0.62, 3.2, tirage >> 8)?;
    vides.push(monte);
    // La doline : le plafond s'est effondre, le jour tombe sur le plancher.
    let (dx, dz) = (fx + r[0] * 0.25, fz - r[2] * 0.2);
    vides.push(Vide::Puits { x: dx, z: dz, r: 4.0, bas: (cy + r[1] * 0.5) as i32, haut: sol(seed, dx, dz) });
    let jours = vec![[entree[0], entree[2], 7], [dx as i32, dz as i32, 8]];
    Some(Grotte::neuve(Sorte::Jura, entree, [x, plancher, z], jours, vides, 1, tirage))
}

/// Un gouffre : un puits qui tombe du pre dans une salle profonde ; une rampe en remonte, pour qui n'a pas de corde.
fn gouffre(seed: Seed, x: i32, z: i32, tirage: u32) -> Option<Grotte> {
    let bas = terrain(seed, x, z, 24)?;
    let mut rng = Rng::new(tirage as u64 | 3);
    let mut f = |a: f64, b: f64| a + (b - a) * rng.f() as f64;
    let r = [f(14.0, 19.0), f(9.0, 12.0), f(14.0, 19.0)];
    let profond = f(34.0, 48.0);
    let cy = bas as f64 - profond;
    let plancher = (cy - r[1] * 0.62) as i32;
    if plancher < 20 {
        return None;
    }
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    let mut vides = vec![Vide::Salle { c: [fx, cy, fz], r, sol: plancher, lacs: true }];
    let rayon = f(3.0, 4.5);
    vides.push(Vide::Puits { x: fx, z: fz, r: rayon, bas: (cy + r[1] * 0.4) as i32, haut: sol(seed, fx, fz) });
    let (monte, entree) = rampe(seed, [fx, plancher as f64, fz], r[0].min(r[2]) * 0.6, 3.0, tirage >> 8)?;
    vides.push(monte);
    let jours = vec![[entree[0], entree[2], 7], [x, z, (rayon * 1.6) as i32 + 2]];
    Some(Grotte::neuve(Sorte::Gouffre, entree, [x, plancher, z], jours, vides, 1, tirage))
}

/// Une galerie a cristaux : une salle sous la pente, ses parois tapissees de fentes, ses cristaux au sol.
fn cristaux(seed: Seed, x: i32, z: i32, tirage: u32) -> Option<Grotte> {
    let bas = terrain(seed, x, z, 16)?;
    let mut rng = Rng::new(tirage as u64 | 5);
    let mut f = |a: f64, b: f64| a + (b - a) * rng.f() as f64;
    let r = [f(8.0, 12.0), f(5.0, 7.0), f(10.0, 15.0)];
    let cy = bas as f64 - 10.0 - r[1];
    let plancher = (cy - r[1] * 0.6) as i32;
    if plancher < 20 {
        return None;
    }
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    let mut vides = vec![Vide::Salle { c: [fx, cy, fz], r, sol: plancher, lacs: false }];
    // Un boyau de plus, vers une seconde poche.
    let a = f(0.0, 6.28);
    let (sx, sz) = (fx + a.cos() * (r[0] + 12.0), fz + a.sin() * (r[2] + 12.0));
    vides.push(Vide::Salle { c: [sx, plancher as f64 + 3.5, sz], r: [6.0, 4.0, 6.0], sol: plancher + 1, lacs: false });
    vides.push(Vide::Galerie { a: [fx, plancher as f64, fz], b: [sx, plancher as f64 + 1.0, sz], r: 2.4, h: 4.0 });
    let (monte, entree) = rampe(seed, [fx, plancher as f64, fz], r[0].min(r[2]) * 0.6, 2.4, tirage >> 8)?;
    vides.push(monte);
    let jours = vec![[entree[0], entree[2], 6]];
    Some(Grotte::neuve(Sorte::Cristaux, entree, [x, plancher, z], jours, vides, 1, tirage))
}

/// Le Trou sans fond : des salles sur plusieurs etages, chacune plus bas que la precedente, reliees par des boyaux en
/// pente ; un puits tombe du jour dans la deuxieme. On y entre par une rampe, et l'on descend jusqu'au lac du fond.
pub fn etages(seed: Seed, x: i32, z: i32, tirage: u32) -> Option<Grotte> {
    let bas = terrain(seed, x, z, 40)?;
    let mut rng = Rng::new(tirage as u64 | 7);
    let mut f = |a: f64, b: f64| a + (b - a) * rng.f() as f64;
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    let r0 = [f(16.0, 20.0), f(8.0, 10.0), f(14.0, 18.0)];
    let cy0 = bas as f64 - 10.0 - r0[1];
    let mut plancher = (cy0 - r0[1] * 0.62) as i32;
    if plancher < 40 {
        return None;
    }
    let mut vides = vec![Vide::Salle { c: [fx, cy0, fz], r: r0, sol: plancher, lacs: false }];
    let (monte, entree) = rampe(seed, [fx, plancher as f64, fz], r0[0].min(r0[2]) * 0.6, 3.4, tirage >> 8)?;
    vides.push(monte);
    let mut jours = vec![[entree[0], entree[2], 7]];
    let (mut px, mut pz) = (fx, fz);
    let mut cap = f(0.0, 6.28);
    let mut n = 1;
    while plancher - 16 >= 22 && n < 5 {
        cap += f(0.9, 2.2);
        let (nx, nz) = (px + cap.cos() * f(34.0, 44.0), pz + cap.sin() * f(34.0, 44.0));
        let dernier = plancher - 32 < 22 || n == 4;
        let s = plancher - 16;
        let g = [f(13.0, 18.0), f(7.0, 10.0), f(13.0, 18.0)];
        vides.push(Vide::Salle { c: [nx, s as f64 + g[1] * 0.6, nz], r: g, sol: s, lacs: dernier });
        vides.push(Vide::Galerie { a: [px, plancher as f64, pz], b: [nx, s as f64, nz], r: 3.2, h: 5.0 });
        if n == 1 {
            // Le trou : un puits du jour jusqu'a la deuxieme salle.
            vides.push(Vide::Puits { x: nx, z: nz, r: 3.5, bas: s + (g[1] * 1.2) as i32, haut: sol(seed, nx, nz) });
            jours.push([nx as i32, nz as i32, 8]);
        }
        (px, pz, plancher) = (nx, nz, s);
        n += 1;
    }
    if n < 3 {
        return None;
    }
    Some(Grotte::neuve(Sorte::Etages, entree, [px as i32, plancher, pz as i32], jours, vides, n, tirage))
}

thread_local! {
    static VUES: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Grotte>>>> = RefCell::default();
}

/// La grotte de ce carre.
fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Grotte>> {
    if let Some(v) = VUES.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let r = hash(gx, 0x5E45, gz, seed.n);
    let (x, z) = (gx * PAS + 48 + (r % 160) as i32, gz * PAS + 48 + (r / 160 % 160) as i32);
    let region = super::regions::lieu(seed, x, z).region;
    let tirage = hash(gx, 0x5E46, gz, seed.n);
    let g = match region {
        Region::Jura if r >> 28 < 9 => jura(seed, x, z, tirage),
        Region::Jura | Region::Prealpes if r >> 28 < 13 => gouffre(seed, x, z, tirage),
        Region::HautesAlpes | Region::AlpesDuSud | Region::GrandesVallees if r >> 28 < 9 => cristaux(seed, x, z, tirage),
        _ => None,
    };
    // Ni sous un village, ni sous une merveille.
    let g = g.filter(|g| crate::villages::autour(seed, g.boite[0], g.boite[1], g.boite[2], g.boite[3]).is_empty() && super::merveilles::autour(seed, g.boite[0], g.boite[1], g.boite[2], g.boite[3]).is_empty()).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 512 {
            c.clear();
        }
        c.insert((seed, gx, gz), g.clone());
    });
    g
}

/// Les grottes qui touchent ce rectangle de colonnes, celle du Trou sans fond comprise.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Grotte>> {
    let mut out = Vec::new();
    for gz in (z0 - PORTEE).div_euclid(PAS)..=(z1 + PORTEE).div_euclid(PAS) {
        for gx in (x0 - PORTEE).div_euclid(PAS)..=(x1 + PORTEE).div_euclid(PAS) {
            out.extend(de_la_case(seed, gx, gz).filter(|g| g.touche(x0, z0, x1, z1)));
        }
    }
    out.extend(super::merveilles::autour(seed, x0, z0, x1, z1).iter().filter_map(|m| m.grotte.clone()).filter(|g| g.touche(x0, z0, x1, z1)));
    out
}

/// L'entree de la grotte de cette sorte la plus proche, a `r` blocs au plus.
pub fn chercher(seed: Seed, sorte: Sorte, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    let (gx, gz) = (x.div_euclid(PAS), z.div_euclid(PAS));
    let loin = |p: &[i32; 3]| ((p[0] - x) as i64).pow(2) + ((p[2] - z) as i64).pow(2);
    (0..=r / PAS).find_map(|k| {
        (-k..=k)
            .flat_map(|a| (-k..=k).map(move |b| (a, b)))
            .filter(|(a, b)| a.abs().max(b.abs()) == k)
            .filter_map(|(a, b)| de_la_case(seed, gx + a, gz + b))
            .filter(|g| g.sorte == sorte)
            .map(|g| g.entree)
            .min_by_key(loin)
    })
}

/// Une grotte s'ouvre-t-elle ici au ciel ?
pub fn ouvre(seed: Seed, x: i32, z: i32) -> bool {
    autour(seed, x, z, x, z).iter().any(|g| g.ouvre(x, z, 2))
}

/// Creuse et decore ce qui revient a ce chunk.
pub fn poser(ch: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], regions: &[[Region; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    let grottes = autour(seed, x0, z0, x0 + 15, z0 + 15);
    let colonnes = || (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x)));
    for g in &grottes {
        // D'abord la coque : ni eau ni lave ne coule dedans.
        for v in &g.vides {
            for (lz, lx) in colonnes() {
                let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
                let Some((bas, haut, _)) = v.tranche(seed, x, z, 1.0) else { continue };
                let roche = match g.sorte {
                    Sorte::Jura | Sorte::Gouffre if regions[lz][lx] == Region::Jura => CALC,
                    Sorte::Jura | Sorte::Gouffre | Sorte::Etages => CALC_GRIS,
                    Sorte::Cristaux if regions[lz][lx] == Region::AlpesDuSud => GRANIT,
                    Sorte::Cristaux => GNEISS,
                };
                for y in (bas - 1).max(1)..=(haut + 1).min(h - 1) {
                    let cur = ch.get(lx, y as usize, lz);
                    if cur != BEDROCK && (matches!(cur, WATER | LAVA) || y < bas + 1 && matches!(cur, AIR | WATER | LAVA)) {
                        ch.set(lx, y as usize, lz, roche);
                    }
                }
            }
        }
        // Puis le vide.
        for v in &g.vides {
            for (lz, lx) in colonnes() {
                let Some((bas, haut, lac)) = v.tranche(seed, x0 + lx as i32, z0 + lz as i32, 0.0) else { continue };
                // A la sortie d'une rampe, ce qui depasse du sol (une moraine) s'ouvre aussi.
                let dessus = if matches!(v, Vide::Galerie { .. }) { hs[lz][lx] + 4 } else { hs[lz][lx] };
                for y in bas.max(2)..=haut.min(dessus).min(H as i32 - 2) {
                    ch.set(lx, y as usize, lz, if lac.is_some_and(|l| y <= l) { WATER } else { AIR });
                }
            }
        }
        // Un talus sous les rampes : la ou l'une debouche dans une salle, son plancher descend jusqu'a celui de la salle.
        for v in g.vides.iter().filter(|v| matches!(v, Vide::Galerie { .. })) {
            for (lz, lx) in colonnes() {
                let Some((bas, _, _)) = v.tranche(seed, x0 + lx as i32, z0 + lz as i32, 0.0) else { continue };
                let Some(n) = (1..=TALUS).find(|n| bas - n > 1 && ch.get(lx, (bas - n) as usize, lz) != AIR) else { continue };
                if bas <= hs[lz][lx] {
                    for y in bas - n + 1..bas {
                        ch.set(lx, y as usize, lz, if g.sorte == Sorte::Cristaux { GNEISS } else { CALC_GRIS });
                    }
                }
            }
        }
        for v in &g.vides {
            match g.sorte {
                Sorte::Cristaux => tapisser(ch, seed, (x0, z0), hs, v, g.grain),
                _ => concretions(ch, seed, (x0, z0), v, g.grain),
            }
        }
    }
}

/// Les concretions : elles pendent du plafond, se dressent du sol, et la roche de shōnyū les entoure.
fn concretions(ch: &mut Chunk, seed: Seed, (x0, z0): (i32, i32), v: &Vide, grain: u32) {
    if !matches!(v, Vide::Salle { .. }) {
        return;
    }
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (x0 + lx as i32, z0 + lz as i32);
        let Some((bas, haut, lac)) = v.tranche(seed, x, z, 0.0) else { continue };
        let haut = haut.min(H as i32 - 2);
        let (r, tache) = (hash(x, 0x5E47, z, grain), noise2(x as f64 / 11.0, z as f64 / 11.0, grain));
        let roche = |ch: &Chunk, y: i32| y > 1 && opaque(ch.get(lx, y as usize, lz));
        for y in [haut + 1, bas - 1] {
            if tache > 0.1 && r >> 4 & 3 != 0 && roche(ch, y) && lac.is_none() {
                ch.set(lx, y as usize, lz, shonyu::SHONYU);
            }
        }
        let place = haut - lac.map_or(bas, |l| l + 1);
        if place < 5 || ch.get(lx, haut as usize, lz) != AIR {
            continue;
        }
        let dense = if tache > 0.1 { 5 } else { 17 };
        if r % dense == 0 && roche(ch, haut + 1) {
            let n = (1 + (r >> 8) % 7).min(place as u32 / 3) as usize;
            for (k, e) in shonyu::column(n).into_iter().enumerate() {
                set_m(ch, lx, (haut - k as i32) as usize, lz, STALACTITE, shonyu::meta(true, e));
            }
        }
        if (r >> 12) % dense == 0 && lac.is_none() && roche(ch, bas - 1) && ch.get(lx, bas as usize, lz) == AIR {
            let n = (1 + (r >> 16) % 5).min(place as u32 / 4).max(1) as usize;
            for (k, e) in shonyu::column(n).into_iter().enumerate() {
                set_m(ch, lx, bas as usize + k, lz, STALACTITE, shonyu::meta(false, e));
            }
        }
    }
}

/// Les parois d'une galerie a cristaux : des fentes de cristal de roche (de quartz fume et de fluorite plus haut), et
/// des blocs de cristal qui luisent au sol.
fn tapisser(ch: &mut Chunk, seed: Seed, (x0, z0): (i32, i32), hs: &[[i32; 16]; 16], v: &Vide, grain: u32) {
    if matches!(v, Vide::Puits { .. }) {
        return;
    }
    let mer = seed.sea();
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (x0 + lx as i32, z0 + lz as i32);
        let Some((bas, haut, _)) = v.tranche(seed, x, z, 1.0) else { continue };
        let (b0, h0) = v.tranche(seed, x, z, 0.0).map_or((i32::MAX, i32::MIN), |t| (t.0, t.1));
        let haut_pays = hs[lz][lx] - mer;
        for y in bas.max(2)..=haut.min(hs[lz][lx] - 2) {
            let cur = ch.get(lx, y as usize, lz);
            let dedans = (b0..=h0).contains(&y);
            let q = hash(x, y, z, grain);
            if !dedans && opaque(cur) && cur != BEDROCK && q % 3 != 0 {
                let fente = match q / 3 % 12 {
                    0 if haut_pays > 120 => FENTE_FLUORITE,
                    1 | 2 if haut_pays > 80 => FENTE_FUME,
                    _ => FENTE_CRISTAL,
                };
                ch.set(lx, y as usize, lz, fente);
            }
        }
        if matches!(v, Vide::Salle { .. }) && b0 != i32::MAX && hash(x, 0x5E48, z, grain) % 9 == 0 && ch.get(lx, b0 as usize, lz) == AIR && opaque(ch.get(lx, b0 as usize - 1, lz)) {
            ch.set(lx, b0 as usize, lz, BLOC_CRISTAL);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};
    use std::collections::{HashSet, VecDeque};

    /// Peut-on aller de `a` a `b` ? Un pas monte d'un bloc, descend de trois, l'eau se nage ; on ne casse rien. Un pont
    /// de neige ne porte personne : on le contourne.
    pub(crate) fn a_pied(seed: Seed, a: [i32; 3], b: [i32; 3], portee: i32) -> bool {
        let chunks: RefCell<HashMap<(i32, i32), Chunk>> = RefCell::default();
        let get = |p: [i32; 3]| {
            if !(0..H as i32).contains(&p[1]) {
                return BEDROCK;
            }
            let k = (p[0].div_euclid(16), p[2].div_euclid(16));
            chunks.borrow_mut().entry(k).or_insert_with(|| crate::gen::generate(SUISSE, seed, k.0, k.1)).get(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize)
        };
        let dur = |p: [i32; 3]| {
            let b = get(p);
            b != crate::apport::PONT_NEIGE && solid(b, 0)
        };
        let libre = |p: [i32; 3]| !dur(p);
        let debout = |p: [i32; 3]| libre(p) && libre([p[0], p[1] + 1, p[2]]) && (get(p) == WATER || dur([p[0], p[1] - 1, p[2]]));
        let Some(depart) = (-3..=3).map(|d| [a[0], a[1] + d, a[2]]).find(|p| debout(*p)) else { return false };
        let centre = [(a[0] + b[0]) / 2, (a[2] + b[2]) / 2];
        let (mut vus, mut file) = (HashSet::from([depart]), VecDeque::from([depart]));
        while let Some(p) = file.pop_front() {
            if (p[0] - b[0]).abs() <= 4 && (p[2] - b[2]).abs() <= 4 && (p[1] - b[1]).abs() <= 4 {
                return true;
            }
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for dy in [1, 0, -1, -2, -3] {
                    let q = [p[0] + d[0], p[1] + dy, p[2] + d[1]];
                    let passe = if dy == 1 { libre([p[0], p[1] + 2, p[2]]) } else { (dy..=1).all(|k| libre([q[0], p[1] + k, q[2]])) };
                    if (q[0] - centre[0]).abs() < portee && (q[2] - centre[1]).abs() < portee && passe && debout(q) {
                        if vus.insert(q) {
                            file.push_back(q);
                        }
                        break;
                    }
                }
            }
        }
        // Pour comprendre un echec : le plus pres du but, et ce qui barre le pas suivant.
        if let Some(p) = vus.iter().min_by_key(|p| (p[0] - b[0]).abs() + (p[2] - b[2]).abs() + (p[1] - b[1]).abs()) {
            let nom = |b: B| crate::props::props(b).map_or(format!("{b}"), |p| p.key.to_string());
            let mut out = format!("arrete en {p:?} ({} visites) :", vus.len());
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let col: Vec<String> = (-3..=3).map(|k| nom(get([p[0] + d[0], p[1] + k, p[2] + d[1]]))).collect();
                out += &format!("\n  {d:?} de y-3 a y+3 : {}", col.join(", "));
            }
            eprintln!("{out}");
        }
        false
    }

    /// A8 : de chaque sorte, plusieurs grottes ; on descend a pied de la surface jusqu'au fond, et rien n'y coule.
    #[test]
    fn on_y_entre_depuis_la_surface() {
        let seed = graine(Seed::current(7), SUISSE);
        let mut lignes = Vec::new();
        for sorte in SORTES {
            let mut l: Vec<Rc<Grotte>> = Vec::new();
            // Deux traversees, du nord au sud, sur une langue de large.
            for gz in -12..20 {
                for gx in -10..10 {
                    l.extend(de_la_case(seed, gx, gz).filter(|g| g.sorte == sorte));
                }
            }
            assert!(l.len() >= 5, "{} {}", l.len(), sorte.nom());
            let profond = l.iter().map(|g| g.entree[1] - g.fond[1]).max().unwrap();
            lignes.push(format!("{} : {} grottes, jusqu'a {profond} blocs sous l'entree", sorte.nom(), l.len()));
            let choisies: Vec<Grotte> = l.iter().step_by((l.len() / 5).max(1)).take(5).map(|g| (**g).clone()).collect();
            let bonnes = crate::util::en_parallele(&choisies, |g| a_pied(seed, g.entree, g.fond, 170));
            let rates: Vec<_> = choisies.iter().zip(&bonnes).filter(|(_, b)| !**b).map(|(g, _)| (g.entree, g.fond)).collect();
            assert!(rates.is_empty(), "{} : {} sur {} ne s'atteignent pas : {rates:?}", sorte.nom(), rates.len(), choisies.len());
        }
        println!("{}", lignes.join("\n"));
    }

    /// Les galeries a cristaux en portent : des fentes aux parois, des blocs au sol.
    #[test]
    fn les_galeries_portent_des_cristaux() {
        let seed = graine(Seed::current(7), SUISSE);
        let g = (-12..20).flat_map(|gz| (-10..10).map(move |gx| (gx, gz))).find_map(|(gx, gz)| de_la_case(seed, gx, gz).filter(|g| g.sorte == Sorte::Cristaux)).expect("une galerie");
        let (cx, cz) = (g.fond[0].div_euclid(16), g.fond[2].div_euclid(16));
        let mut fentes = 0;
        for (a, b) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
            let c = crate::gen::generate(SUISSE, seed, cx + a, cz + b);
            fentes += c.b.iter().filter(|b| matches!(**b, FENTE_CRISTAL | FENTE_FUME | FENTE_FLUORITE | BLOC_CRISTAL)).count();
        }
        assert!(fentes > 60, "{fentes}");
    }
}
