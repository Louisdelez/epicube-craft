//! Les grottes de l'Amerique (lot T9) : de grandes salles de calcaire sous une doline, des tubes de lave dans le basalte
//! des Cascades, des mines d'or dans la Sierra. Une grotte au plus par carre de 224 blocs ; on y entre toujours depuis la
//! surface, a pied. Tout se calcule par colonne : deux chunks voisins n'ont rien a se dire.
use super::contrees as c;
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::gen::{set_m, Pays, Seed};
use crate::ishi;
use crate::shonyu;
use crate::util::{hash, noise2, Rng};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Un carre de `PAS` blocs a une grotte au plus.
pub const PAS: i32 = 224;
/// Jusqu'ou une grotte s'etend autour de sa place.
const PORTEE: i32 = 150;
/// Le coffre au fond d'une mine (voir `gen::chest_loot`).
pub const COFFRE_MINE: u8 = 27;

const CALC: B = ishi::NEUVES + (ishi::CALCAIRE - ishi::SEVENTH) as B * 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sorte {
    Calcaire,
    Tube,
    Mine,
}

pub const SORTES: [Sorte; 3] = [Sorte::Calcaire, Sorte::Tube, Sorte::Mine];

impl Sorte {
    pub fn mot(self) -> &'static str {
        ["grotte", "tube_de_lave", "mine_d_or"][self as usize]
    }

    pub fn nom(self) -> &'static str {
        ["Grande grotte", "Tube de lave", "Mine d'or"][self as usize]
    }
}

/// Un vide sous terre. Pour chaque colonne, il donne une tranche d'air (bas et haut compris).
#[derive(Clone, Debug)]
enum Vide {
    /// Une salle en oeuf, au plancher presque plat, avec ses lacs.
    Salle { c: [f64; 3], r: [f64; 3], sol: i32, lacs: bool },
    /// Un boyau au plancher plat en travers, en pente douce le long, sous une voute.
    Galerie { a: [f64; 3], b: [f64; 3], r: f64, h: f64 },
    /// Un jour : un puits evase qui monte jusqu'au ciel.
    Puits { x: f64, z: f64, r: f64, bas: i32, haut: i32 },
    /// Une galerie de mine, droite : trois de large, trois de haut. `pas` : son sens ; `t` au plus un.
    Couloir { x: i32, y: i32, z: i32, pas: [i32; 2], long: i32, rail: bool },
}

impl Vide {
    /// La boite de ce vide, vue d'en haut.
    fn boite(&self) -> [i32; 4] {
        let f = |x: f64, z: f64, rx: f64, rz: f64| [(x - rx) as i32 - 3, (z - rz) as i32 - 3, (x + rx) as i32 + 3, (z + rz) as i32 + 3];
        match *self {
            Vide::Salle { c, r, .. } => f(c[0], c[2], r[0] * 1.15, r[2] * 1.15),
            Vide::Galerie { a, b, r, .. } => {
                let (p, q) = (f(a[0], a[2], r, r), f(b[0], b[2], r, r));
                [p[0].min(q[0]), p[1].min(q[1]), p[2].max(q[2]), p[3].max(q[3])]
            }
            Vide::Puits { x, z, r, .. } => f(x, z, r * 1.7, r * 1.7),
            Vide::Couloir { x, z, pas, long, .. } => {
                let (u, v) = (x + pas[0] * long, z + pas[1] * long);
                [x.min(u) - 3, z.min(v) - 3, x.max(u) + 3, z.max(v) + 3]
            }
        }
    }

    /// La tranche d'air de cette colonne, dans un vide grossi de `g` blocs ; et le haut du lac, s'il y en a un dessous.
    fn tranche(&self, seed: Seed, x: i32, z: i32, g: f64) -> Option<(i32, i32, Option<i32>)> {
        let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
        match *self {
            Vide::Salle { c, r, sol, lacs } => {
                let d = ((fx - c[0]) / (r[0] + g)).powi(2) + ((fz - c[2]) / (r[2] + g)).powi(2);
                let d = d + noise2(fx / 13.0, fz / 13.0, seed.wrapping_add(0x2E01)) as f64 * 0.22;
                if d >= 1.0 {
                    return None;
                }
                let demi = (r[1] + g) * (1.0 - d.max(0.0)).sqrt();
                let bosse = noise2(fx / 9.0, fz / 9.0, seed.wrapping_add(0x2E02)) as f64;
                let haut = (c[1] + demi + bosse * 2.5) as i32;
                let bas = ((c[1] - demi) as i32).max(sol + (bosse * 2.2).max(0.0) as i32 - g as i32);
                let lac = lacs && d < 0.6 && noise2(fx / 17.0, fz / 17.0, seed.wrapping_add(0x2E03)) > 0.3;
                (haut - bas >= 2).then_some(if lac { (sol - 3 - g as i32, haut, Some(sol - 1)) } else { (bas, haut, None) })
            }
            Vide::Galerie { a, b, r, h } => {
                let (ux, uz) = (b[0] - a[0], b[2] - a[2]);
                let l2 = ux * ux + uz * uz;
                let t = (((fx - a[0]) * ux + (fz - a[2]) * uz) / l2).clamp(0.0, 1.0);
                let d = ((fx - a[0] - ux * t).powi(2) + (fz - a[2] - uz * t).powi(2)).sqrt() / (r + g);
                if d >= 1.0 {
                    return None;
                }
                let y = a[1] + (b[1] - a[1]) * t;
                Some((y.floor() as i32 - g as i32, (y + 2.0 + (h - 2.0 + g) * (1.0 - d * d).sqrt()) as i32, None))
            }
            Vide::Puits { x: px, z: pz, r, bas, haut } => {
                let d = ((fx - px).powi(2) + (fz - pz).powi(2)).sqrt() + noise2(fx / 5.0, fz / 5.0, seed.wrapping_add(0x2E04)) as f64 * 0.8;
                // Evase : il s'ouvre de plus en plus en montant.
                (d < r * 1.6 + g).then(|| (bas + (((d - r - g).max(0.0) / (r * 0.6)) * (haut - bas) as f64) as i32, haut + 60, None))
            }
            Vide::Couloir { x: px, y, z: pz, pas, long, .. } => {
                let (dx, dz) = (x - px, z - pz);
                let (s, t) = (dx * pas[0] + dz * pas[1], dx * pas[1] + dz * pas[0]);
                let g = g as i32;
                (s >= -g && s < long + g && t.abs() <= 1 + g).then_some((y - g, y + 2 + g, None))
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
    /// Ce qui s'ouvre au ciel : rien n'y pousse au-dessus (x, z, rayon).
    pub jours: Vec<[i32; 3]>,
    vides: Vec<Vide>,
    pub boite: [i32; 4],
    grain: u32,
}

impl Grotte {
    fn neuve(sorte: Sorte, entree: [i32; 3], fond: [i32; 3], jours: Vec<[i32; 3]>, vides: Vec<Vide>, grain: u32) -> Grotte {
        let boite = vides.iter().map(Vide::boite).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]).unwrap();
        Grotte { sorte, entree, fond, jours, vides, boite, grain }
    }

    pub fn touche(&self, x0: i32, z0: i32, x1: i32, z1: i32) -> bool {
        self.boite[0] <= x1 && self.boite[2] >= x0 && self.boite[1] <= z1 && self.boite[3] >= z0
    }

    /// Cette colonne s'ouvre-t-elle au ciel, a `marge` blocs pres ?
    pub fn ouvre(&self, x: i32, z: i32, marge: i32) -> bool {
        self.jours.iter().any(|j| (x - j[0]).pow(2) + (z - j[1]).pow(2) <= (j[2] + marge).pow(2))
    }
}

/// Le plus bas et le plus haut du terrain sur un disque ; None s'il y a une riviere, un lac ou la mer.
fn terrain(seed: Seed, x: i32, z: i32, r: i32) -> Option<(i32, i32)> {
    let (mut bas, mut haut) = (i32::MAX, i32::MIN);
    for a in -2..=2 {
        for b in -2..=2 {
            let col = super::relief::colonne(seed, x + a * r / 2, z + b * r / 2);
            if col.riviere || col.h < seed.sea() + 5 {
                return None;
            }
            (bas, haut) = (bas.min(col.h), haut.max(col.h));
        }
    }
    Some((bas, haut))
}

fn sol(seed: Seed, x: f64, z: f64) -> i32 {
    super::relief::colonne(seed, x.floor() as i32, z.floor() as i32).h
}

/// La rampe qui monte de (`x`, `sol`, `z`) jusqu'au jour : elle sort dans la pente, sans marche trop haute.
fn rampe(seed: Seed, p: [f64; 3], depart: f64, r: f64, tirage: u32) -> Option<(Vide, [i32; 3])> {
    for k in 0..16u32 {
        let a = ((tirage + k * 7) % 16) as f64 / 16.0 * std::f64::consts::TAU;
        let (co, si) = (a.cos(), a.sin());
        let pied = [p[0] + co * depart, p[1], p[2] + si * depart];
        let mut l = 24.0;
        while l < 110.0 {
            let (x, z) = (pied[0] + co * l, pied[2] + si * l);
            let h = sol(seed, x, z) as f64 + 1.0;
            let pente = (h - pied[1]) / l;
            if pente < 0.82 {
                // Dehors, le terrain ne remonte pas devant la sortie.
                let dehors = sol(seed, x + co * (r + 2.0), z + si * (r + 2.0)) as f64 + 1.0;
                if pente > 0.2 && dehors <= h + 1.0 && dehors >= h - 5.0 && super::relief::colonne(seed, x as i32, z as i32).h > seed.sea() + 2 {
                    return Some((Vide::Galerie { a: pied, b: [x, h, z], r, h: 5.0 }, [x.floor() as i32, h as i32, z.floor() as i32]));
                }
                break;
            }
            l += 4.0;
        }
    }
    None
}

/// Une grande grotte de calcaire autour de (`x`, `z`) ; `taille` 1 pour une grotte, 2 pour la merveille.
pub fn calcaire(seed: Seed, x: i32, z: i32, taille: f64, tirage: u32) -> Option<Grotte> {
    let (bas, _) = terrain(seed, x, z, (30.0 * taille) as i32)?;
    let mut rng = Rng::new(tirage as u64 | 1);
    let mut f = |a: f64, b: f64| a + (b - a) * rng.f() as f64;
    let r = [f(26.0, 34.0) * taille, f(13.0, 17.0) * (0.45 + 0.55 * taille), f(22.0, 30.0) * taille];
    let haut = bas as f64 - 8.0;
    let cy = haut - r[1];
    let plancher = (cy - r[1] * 0.62) as i32;
    if plancher < 24 {
        return None;
    }
    let (fx, fz) = (x as f64 + 0.5, z as f64 + 0.5);
    let mut vides = vec![Vide::Salle { c: [fx, cy, fz], r, sol: plancher, lacs: true }];
    // Les salles voisines, et le boyau qui y mene.
    let n = 2 + (taille * 1.5) as i32;
    let tour = f(0.0, 6.28);
    for k in 0..n {
        let a = tour + k as f64 * std::f64::consts::TAU / n as f64 + f(-0.3, 0.3);
        let d = r[0].max(r[2]) + f(16.0, 24.0) * (0.5 + 0.5 * taille);
        let (sx, sz) = (fx + a.cos() * d, fz + a.sin() * d);
        let g = [f(11.0, 16.0) * (0.5 + 0.5 * taille), f(7.0, 9.0), f(11.0, 16.0) * (0.5 + 0.5 * taille)];
        let s = plancher + [0, -4, 3][k as usize % 3];
        vides.push(Vide::Salle { c: [sx, s as f64 + g[1] * 0.6, sz], r: g, sol: s, lacs: k == 1 });
        vides.push(Vide::Galerie { a: [fx + a.cos() * r[0].min(r[2]) * 0.6, plancher as f64, fz + a.sin() * r[0].min(r[2]) * 0.6], b: [sx, s as f64, sz], r: 3.6, h: 5.0 });
    }
    let (monte, entree) = rampe(seed, [fx, plancher as f64, fz], r[0].min(r[2]) * 0.62, 3.2, tirage >> 8)?;
    vides.push(monte);
    // La doline : le plafond s'est effondre, le jour tombe sur le plancher.
    let (dx, dz) = (fx + r[0] * 0.25, fz - r[2] * 0.2);
    let rayon = 4.5 * (0.6 + 0.4 * taille);
    vides.push(Vide::Puits { x: dx, z: dz, r: rayon, bas: (cy + r[1] * 0.5) as i32, haut: sol(seed, dx, dz) });
    let jours = vec![[entree[0], entree[2], 7], [dx as i32, dz as i32, (rayon * 1.6) as i32 + 1]];
    Some(Grotte::neuve(Sorte::Calcaire, entree, [x, plancher, z], jours, vides, tirage))
}

/// Un tube de lave : un long boyau rond sous la pente d'un volcan, crevé de jours.
fn tube(seed: Seed, x: i32, z: i32, tirage: u32) -> Option<Grotte> {
    // Trois departs, huit directions : la premiere ou la roche est entiere.
    (0..24).find_map(|k| {
        let d = [[0, 0], [40, 24], [-32, 40]][k as usize / 8];
        tube_vers(seed, x + d[0], z + d[1], tirage, ((tirage % 256) as f64 / 256.0 + k as f64 / 8.0) * std::f64::consts::TAU)
    })
}

fn tube_vers(seed: Seed, x: i32, z: i32, tirage: u32, cap: f64) -> Option<Grotte> {
    let pas = 14.0;
    let mut n: Vec<[f64; 3]> = Vec::new();
    for k in 0..9 {
        let a = cap + noise2(k as f64 * 0.35, 0.5, tirage) as f64 * 0.9;
        let (px, pz) = match n.last() {
            Some(p) => (p[0] + a.cos() * pas, p[2] + a.sin() * pas),
            None => (x as f64 + 0.5, z as f64 + 0.5),
        };
        let col = super::relief::colonne(seed, px as i32, pz as i32);
        if col.h < seed.sea() + 16 || col.riviere {
            break;
        }
        let voulu = col.h as f64 - 12.0;
        let y = n.last().map_or(voulu, |p| voulu.clamp(p[1] - 8.0, p[1] + 8.0)).floor();
        if col.h as f64 - y < 9.0 {
            break;
        }
        // Entre deux, un ravin ne doit pas couper le tube.
        if let Some(p) = n.last() {
            let (cote, sens) = ([-a.sin() * 5.0, a.cos() * 5.0], [px - p[0], pz - p[2]]);
            let plein = |t: f64, s: f64| super::relief::colonne(seed, (p[0] + sens[0] * t + cote[0] * s) as i32, (p[2] + sens[1] * t + cote[1] * s) as i32).h as f64 - p[1].max(y) >= 7.0;
            if ![0.25, 0.5, 0.75, 1.0].iter().all(|t| [-1.0, 0.0, 1.0].iter().all(|s| plein(*t, *s))) {
                break;
            }
        }
        n.push([px, y, pz]);
    }
    if n.len() < 5 {
        return None;
    }
    let mut vides: Vec<Vide> = n.windows(2).map(|w| Vide::Galerie { a: w[0], b: w[1], r: 4.6, h: 6.5 }).collect();
    // La rampe tourne le dos au tube : elle ne sort ni dans un de ses jours, ni au-dessus de lui.
    let dos = |e: [i32; 3]| (e[0] as f64 - n[0][0]) * (n[1][0] - n[0][0]) + (e[2] as f64 - n[0][2]) * (n[1][2] - n[0][2]) < 0.0;
    let (monte, entree) = (0..16).find_map(|k| rampe(seed, n[0], 2.0, 3.0, (tirage >> 8) + k).filter(|r| dos(r.1)))?;
    vides.push(monte);
    let mut jours = vec![[entree[0], entree[2], 7]];
    for k in [2, 5, 8] {
        let Some(p) = n.get(k) else { break };
        vides.push(Vide::Puits { x: p[0], z: p[2], r: 2.2, bas: p[1] as i32 + 3, haut: sol(seed, p[0], p[2]) });
        jours.push([p[0] as i32, p[2] as i32, 5]);
    }
    let f = *n.last().unwrap();
    Some(Grotte::neuve(Sorte::Tube, entree, [f[0] as i32, f[1] as i32, f[2] as i32], jours, vides, tirage))
}

/// Une mine d'or : une galerie qui entre droit dans la pente, ses bois, ses rails, et ses tailles de part et d'autre.
fn mine(seed: Seed, x: i32, z: i32, tirage: u32) -> Option<Grotte> {
    let h = |x: i32, z: i32| super::relief::colonne(seed, x, z).h;
    for k in 0..12 {
        let r = hash(k, 0x2E10, 1, tirage);
        let (ex, ez) = (x + (r % 97) as i32 - 48, z + (r / 97 % 97) as i32 - 48);
        let y = h(ex, ez) + 1;
        if y < seed.sea() + 4 {
            continue;
        }
        for pas in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let a = |s: i32| h(ex + pas[0] * s, ez + pas[1] * s) - y;
            if !(-4..=-1).contains(&a(-4)) || !(8..=58).step_by(5).all(|s| a(s) >= 5) || a(30) < 10 {
                continue;
            }
            let long = 54 + (r >> 16 & 15) as i32;
            let mut vides = vec![Vide::Couloir { x: ex, y, z: ez, pas, long, rail: true }];
            for (j, s) in [(0, 17), (1, 29), (0, 41)] {
                let t = if (j == 0) == (r >> 20 & 1 == 0) { 1 } else { -1 };
                let cote = [pas[1] * t, pas[0] * t];
                // La taille part de la paroi : elle ne recouvre pas les rails.
                let d = [ex + pas[0] * s + cote[0] * 2, ez + pas[1] * s + cote[1] * 2];
                vides.push(Vide::Couloir { x: d[0], y, z: d[1], pas: cote, long: 12 + (r >> (21 + j) & 7) as i32, rail: false });
            }
            let fond = [ex + pas[0] * (long - 3), y, ez + pas[1] * (long - 3)];
            return Some(Grotte::neuve(Sorte::Mine, [ex, y, ez], fond, vec![[ex, ez, 3]], vides, tirage));
        }
    }
    None
}

thread_local! {
    static VUES: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Grotte>>>> = RefCell::default();
}

/// La grotte de ce carre.
fn de_la_case(seed: Seed, gx: i32, gz: i32) -> Option<Rc<Grotte>> {
    if let Some(v) = VUES.with(|c| c.borrow().get(&(seed, gx, gz)).cloned()) {
        return v;
    }
    let r = hash(gx, 0x2E00, gz, seed.n);
    let (x, z) = (gx * PAS + 40 + (r % 144) as i32, gz * PAS + 40 + (r / 144 % 144) as i32);
    let p = super::colonne(seed, x, z).1;
    let g = match p {
        c::BLANCHES | c::FUMANTES | c::CORNOUILLERS | c::CHENES | c::TEXAS if r >> 28 < 8 => calcaire(seed, x, z, 1.0, hash(gx, 0x2E05, gz, seed.n)),
        c::CASCADES if r >> 28 < 10 => tube(seed, x, z, hash(gx, 0x2E06, gz, seed.n)),
        c::SEQUOIAS | c::GRANITE | c::COLLINES_DOREES => mine(seed, x, z, hash(gx, 0x2E07, gz, seed.n)),
        _ => None,
    };
    // Ni sous un village, ni sous une merveille.
    let g = g.filter(|g| !super::voies::pres(seed, g.boite) && super::villages::autour(seed, g.boite[0], g.boite[1], g.boite[2], g.boite[3]).is_empty() && super::merveilles::autour(seed, g.boite[0], g.boite[1], g.boite[2], g.boite[3]).is_empty()).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 512 {
            c.clear();
        }
        c.insert((seed, gx, gz), g.clone());
    });
    g
}

/// Les grottes qui touchent ce rectangle de colonnes.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Grotte>> {
    let mut out = Vec::new();
    for gz in (z0 - PORTEE).div_euclid(PAS)..=(z1 + PORTEE).div_euclid(PAS) {
        for gx in (x0 - PORTEE).div_euclid(PAS)..=(x1 + PORTEE).div_euclid(PAS) {
            out.extend(de_la_case(seed, gx, gz).filter(|g| g.touche(x0, z0, x1, z1)));
        }
    }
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

/// Creuse et decore ce qui revient a ce chunk.
pub fn poser(ch: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], grottes: &[Rc<Grotte>]) {
    let (x0, z0) = (cx * 16, cz * 16);
    for g in grottes {
        let colonnes = || (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x)));
        // D'abord la coque : ni eau ni lave ne coule dedans ; un tube est double de basalte.
        for v in &g.vides {
            for (lz, lx) in colonnes() {
                let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
                let coque = if g.sorte == Sorte::Tube { 2 } else { 1 };
                let Some((bas, haut, _)) = v.tranche(seed, x, z, coque as f64) else { continue };
                let roche = match g.sorte {
                    Sorte::Calcaire => CALC,
                    Sorte::Tube => BASALT,
                    Sorte::Mine => c::roche_a(pays[lz][lx], bas, 10).unwrap_or(STONE),
                };
                for y in (bas - 1).max(1)..=(haut + 1).min(h - 1) {
                    let cur = ch.get(lx, y as usize, lz);
                    let vide = matches!(cur, AIR | WATER | LAVA);
                    if cur != BEDROCK && (matches!(cur, WATER | LAVA) || y < bas + coque && vide || g.sorte == Sorte::Tube && opaque(cur) && h - y > 3) {
                        ch.set(lx, y as usize, lz, roche);
                    }
                }
            }
        }
        // Puis le vide.
        for v in &g.vides {
            for (lz, lx) in colonnes() {
                let Some((bas, haut, lac)) = v.tranche(seed, x0 + lx as i32, z0 + lz as i32, 0.0) else { continue };
                for y in bas.max(2)..=haut.min(hs[lz][lx]).min(H as i32 - 2) {
                    ch.set(lx, y as usize, lz, if lac.is_some_and(|l| y <= l) { WATER } else { AIR });
                }
            }
        }
        for v in &g.vides {
            match g.sorte {
                Sorte::Calcaire => concretions(ch, seed, (x0, z0), v, g.grain),
                Sorte::Tube => mousses(ch, seed, (x0, z0), v),
                Sorte::Mine => boiser(ch, (x0, z0), hs, v, g.grain),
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
        let (r, tache) = (hash(x, 0x2E20, z, grain), noise2(x as f64 / 11.0, z as f64 / 11.0, grain));
        let roche = |ch: &Chunk, y: i32| opaque(ch.get(lx, y as usize, lz));
        // Les draperies : des bandes de shonyu au plafond et au sol.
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

/// Sous les jours d'un tube, la mousse et les fougeres ont pris.
fn mousses(ch: &mut Chunk, seed: Seed, (x0, z0): (i32, i32), v: &Vide) {
    let Vide::Puits { x: px, z: pz, bas, .. } = *v else { return };
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (x0 + lx as i32, z0 + lz as i32);
        let d = (x as f64 + 0.5 - px).powi(2) + (z as f64 + 0.5 - pz).powi(2);
        if d > 13.0 {
            continue;
        }
        // Le plancher sous le puits.
        let Some(y) = (2..bas).rev().find(|y| opaque(ch.get(lx, *y as usize, lz))) else { continue };
        ch.set(lx, y as usize, lz, MOSS);
        let r = hash(x, 0x2E30, z, seed.n);
        if ch.get(lx, y as usize + 1, lz) == AIR && r % 3 == 0 {
            ch.set(lx, y as usize + 1, lz, if r % 2 == 0 { WARABI } else { TALLGRASS });
        }
    }
}

/// Les bois d'une galerie de mine, ses rails, ses lanternes, et l'or dans ses parois.
fn boiser(ch: &mut Chunk, (x0, z0): (i32, i32), hs: &[[i32; 16]; 16], v: &Vide, grain: u32) {
    let Vide::Couloir { x: px, y, z: pz, pas, long, rail } = *v else { return };
    let (buche, planche) = (crate::woods::log(crate::woods::PONDEROSA), crate::woods::planks(crate::woods::PONDEROSA));
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (x0 + lx as i32, z0 + lz as i32);
        let (s, t) = ((x - px) * pas[0] + (z - pz) * pas[1], (x - px) * pas[1] + (z - pz) * pas[0]);
        if !(0..=long).contains(&s) || t.abs() > 2 {
            continue;
        }
        let r = hash(x, 0x2E40, z, grain);
        if t.abs() == 2 || s == long {
            // Les filons que les mineurs n'ont pas finis.
            for k in 0..3 {
                let q = hash(x, 0x2E41 + k, z, grain);
                let cur = ch.get(lx, (y + k) as usize, lz);
                if q % if s == long { 3 } else { 13 } == 0 && opaque(cur) && y + k < hs[lz][lx] - 2 && cur != planche && cur != buche {
                    ch.set(lx, (y + k) as usize, lz, GOLD_ORE);
                }
            }
            continue;
        }
        let cadre = s % 6 == if rail { 1 } else { 3 };
        let dehors = hs[lz][lx] < y + 2;
        if cadre && (!dehors || s < 6) {
            if t != 0 {
                ch.set(lx, y as usize, lz, buche);
                ch.set(lx, y as usize + 1, lz, buche);
            }
            ch.set(lx, y as usize + 2, lz, planche);
        } else if s % 12 == 4 && t == 1 && opaque(ch.get(lx, y as usize + 3, lz)) {
            set_m(ch, lx, y as usize + 2, lz, LANTERN, 1);
        }
        if rail {
            ch.set(lx, y as usize - 1, lz, if t == 0 { GRAVEL } else if r % 5 == 0 { planche } else { ch.get(lx, y as usize - 1, lz) });
            if t == 0 && s < long - 4 {
                set_m(ch, lx, y as usize, lz, RAIL, if pas[0] != 0 { 0 } else { 1 });
            } else if t == 1 && s == long - 2 {
                set_m(ch, lx, y as usize, lz, CHEST, COFFRE_MINE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, USA};
    use std::collections::{HashSet, VecDeque};

    /// Peut-on aller de `a` a `b` ? Un pas monte d'un bloc, descend de trois, un lac se nage ; on ne casse rien.
    pub(crate) fn a_pied(seed: Seed, a: [i32; 3], b: [i32; 3]) -> bool {
        let chunks: RefCell<HashMap<(i32, i32), Chunk>> = RefCell::default();
        let get = |p: [i32; 3]| {
            if !(0..crate::chunk::H as i32).contains(&p[1]) {
                return BEDROCK;
            }
            let k = (p[0].div_euclid(16), p[2].div_euclid(16));
            chunks.borrow_mut().entry(k).or_insert_with(|| crate::gen::generate(USA, seed, k.0, k.1)).get(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize)
        };
        let libre = |p: [i32; 3]| !solid(get(p), 0);
        let debout = |p: [i32; 3]| libre(p) && libre([p[0], p[1] + 1, p[2]]) && (get(p) == WATER || solid(get([p[0], p[1] - 1, p[2]]), 0));
        let Some(depart) = (-3..=3).map(|d| [a[0], a[1] + d, a[2]]).find(|p| debout(*p)) else { return false };
        let (mut vus, mut file) = (HashSet::from([depart]), VecDeque::from([depart]));
        while let Some(p) = file.pop_front() {
            if (p[0] - b[0]).abs() <= 4 && (p[2] - b[2]).abs() <= 4 && (p[1] - b[1]).abs() <= 4 {
                return true;
            }
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for dy in [1, 0, -1, -2, -3] {
                    let q = [p[0] + d[0], p[1] + dy, p[2] + d[1]];
                    let passe = if dy == 1 { libre([p[0], p[1] + 2, p[2]]) } else { (dy..=1).all(|k| libre([q[0], p[1] + k, q[2]])) };
                    if (q[0] - b[0]).abs() < 160 && (q[2] - b[2]).abs() < 160 && passe && debout(q) {
                        if vus.insert(q) {
                            file.push_back(q);
                        }
                        break;
                    }
                }
            }
        }
        false
    }

    /// T9 : de chaque sorte, plusieurs grottes ; on descend a pied de la surface jusqu'au fond, et rien n'y coule.
    #[test]
    fn on_y_entre_depuis_la_surface() {
        let seed = graine(Seed::current(7), USA);
        for sorte in SORTES {
            let mut l: Vec<Rc<Grotte>> = Vec::new();
            for gx in -56..2 {
                for gz in -9..10 {
                    l.extend(de_la_case(seed, gx, gz).filter(|g| g.sorte == sorte));
                }
            }
            assert!(l.len() >= 6, "{} {}", l.len(), sorte.nom());
            let choisies: Vec<Grotte> = l.iter().step_by((l.len() / 6).max(1)).take(6).map(|g| (**g).clone()).collect();
            let bonnes = crate::util::en_parallele(&choisies, |g| a_pied(seed, g.entree, g.fond));
            let rates: Vec<_> = choisies.iter().zip(&bonnes).filter(|(_, b)| !**b).map(|(g, _)| (g.entree, g.fond)).collect();
            assert!(rates.is_empty(), "{} : {} sur {} ne s'atteignent pas : {rates:?}", sorte.nom(), rates.len(), choisies.len());
        }
    }
}
