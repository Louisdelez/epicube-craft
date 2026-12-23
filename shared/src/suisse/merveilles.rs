//! Les cinq merveilles de la Suisse (lot A9), inspirees de vrais lieux sans les copier : le Grand Glacier et ses
//! crevasses (Aletsch), la Grande Chute qu'on approche en barque (les chutes du Rhin), la Dent, une pyramide seule
//! contre le ciel (le Cervin), le Cirque de pierre, un fer a cheval de falaises (le Creux du Van), et le Trou sans fond,
//! une grotte a plusieurs etages (le Holloch).
//!
//! Il y en a une de chaque par traversee et par bande de `LARGE` blocs d'ouest en est, chacune dans sa region : d'ou
//! qu'on parte, chacune est a moins d'une traversee. Elles se placent sur le relief brut ; la Chute, la Dent et le
//! Cirque le retouchent (`relief`, appele par `eaux::colonne`).
use super::contrees::{self, GRAND_GLACIER};
use super::grottes::{self, Grotte};
use super::regions::{Region, BANDES, DEPART, TRAVERSEE};
use super::relief::{self, lisse, mix, Colonne, Trait};
use crate::gen::Seed;
use crate::util::{hash, noise2, Rng};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// La largeur d'une bande de placement, d'ouest en est : un tiers d'une longueur de langue.
pub const LARGE: i32 = 2048;
/// Jusqu'ou une merveille s'etend autour de son pied.
const PORTEE: i32 = 300;
/// Une tuile de colonnes et les merveilles qui la touchent.
const TUILE: i32 = 64;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sorte {
    Glacier,
    Chute,
    Dent,
    Cirque,
    Trou,
}

pub const SORTES: [Sorte; 5] = [Sorte::Glacier, Sorte::Chute, Sorte::Dent, Sorte::Cirque, Sorte::Trou];

impl Sorte {
    pub fn mot(self) -> &'static str {
        ["coeur_du_grand_glacier", "grande_chute", "la_dent", "cirque_de_pierre", "trou_sans_fond"][self as usize]
    }

    pub fn nom(self) -> &'static str {
        ["Cœur du Grand Glacier", "Grande Chute", "La Dent", "Cirque de pierre", "Trou sans fond"][self as usize]
    }

    /// Sa region, et la part de la region ou on la cherche (0 a son bord nord).
    fn region(self) -> (Region, f64, f64) {
        match self {
            Sorte::Glacier => (Region::HautesAlpes, 0.1, 0.9),
            Sorte::Chute => (Region::Plateau, 0.3, 0.7),
            Sorte::Dent => (Region::AlpesDuSud, 0.25, 0.75),
            // Au sud du Jura, pour qu'elle soit a moins d'une traversee meme du bout du Tessin.
            Sorte::Cirque => (Region::Jura, 0.5, 0.9),
            Sorte::Trou => (Region::Prealpes, 0.2, 0.8),
        }
    }
}

#[derive(Debug)]
pub struct Merveille {
    pub sorte: Sorte,
    /// Son pied : la premiere case d'air au milieu (l'entree, pour le Trou).
    pub place: [i32; 3],
    /// Son sens.
    angle: f64,
    /// Son niveau de reference : le haut du plateau de la Chute, le sommet de la Dent, le fond du Cirque.
    niveau: i32,
    grain: u32,
    /// La grotte du Trou sans fond.
    pub grotte: Option<Rc<Grotte>>,
    pub boite: [i32; 4],
}

impl Merveille {
    /// Les coordonnees d'une colonne le long et en travers de la merveille.
    fn local(&self, x: i32, z: i32) -> (f64, f64) {
        let (dx, dz) = ((x - self.place[0]) as f64, (z - self.place[2]) as f64);
        let (co, si) = (self.angle.cos(), self.angle.sin());
        (dx * co + dz * si, -dx * si + dz * co)
    }

    fn contient(&self, x: i32, z: i32, marge: i32) -> bool {
        x >= self.boite[0] - marge && x <= self.boite[2] + marge && z >= self.boite[1] - marge && z <= self.boite[3] + marge
    }

    /// Le rayon du Coeur du Grand Glacier : la ou ses crevasses se serrent.
    pub fn glacier(&self, x: i32, z: i32) -> bool {
        self.sorte == Sorte::Glacier && (x - self.place[0]).pow(2) + (z - self.place[2]).pow(2) < 110 * 110
    }
}

// ---------------------------------------------------------------- les places

/// La traversee qui contient cette colonne (sans les ondulations des bords).
fn traversee(z: i32) -> i32 {
    ((DEPART + z as f64) / TRAVERSEE as f64).floor() as i32
}

/// La colonne `z` a cette distance `u` du bord nord du Jura, dans la traversee `t` (repliee une fois sur deux).
fn z_de(t: i32, u: f64) -> i32 {
    let z0 = t * TRAVERSEE - DEPART as i32;
    if t.rem_euclid(2) == 0 { z0 + u as i32 } else { z0 + TRAVERSEE - u as i32 }
}

fn mer_libre(seed: Seed, c: &Colonne) -> bool {
    c.h > seed.sea() + 3 && c.eau <= c.h && !c.riviere && c.trait_ != Trait::Chemin
}

fn placer(seed: Seed, sorte: Sorte, kx: i32, kt: i32) -> Option<Merveille> {
    let grain = hash(kx, 0x5F00 + sorte as i32, kt, seed.n);
    let mut rng = Rng::new((grain as u64) << 8 | 1);
    let (region, p0, p1) = sorte.region();
    let debut: i32 = BANDES.iter().take_while(|b| b.0 != region).map(|b| b.1).sum();
    let large = BANDES.iter().find(|b| b.0 == region)?.1;
    let angle = (grain >> 8 & 1023) as f64 / 1023.0 * std::f64::consts::TAU;
    let mer = seed.sea();
    for _ in 0..1500 {
        let x = kx * LARGE + rng.range(260, LARGE - 260);
        let part = p0 + (p1 - p0) * rng.f() as f64;
        let z = z_de(kt, debut as f64 + part * large as f64);
        let c = relief::colonne(seed, x, z);
        if c.lieu.region != region || relief::chemin(seed, x, z, &c.lieu).0 < 170.0 {
            continue;
        }
        let tour = |r: f64, n: usize| (0..n).map(move |k| {
            let a = k as f64 * std::f64::consts::TAU / n as f64;
            ((x as f64 + a.cos() * r) as i32, (z as f64 + a.sin() * r) as i32)
        });
        match sorte {
            Sorte::Glacier => {
                if contrees::contree(seed, x, z, &c) != GRAND_GLACIER || c.trait_ != Trait::Glacier {
                    continue;
                }
                let autour = tour(45.0, 8).filter(|(a, b)| contrees::contree(seed, *a, *b, &relief::colonne(seed, *a, *b)) == GRAND_GLACIER).count();
                if autour < 6 {
                    continue;
                }
                return Some(Merveille { sorte, place: [x, c.h + 1, z], angle, niveau: c.h, grain, grotte: None, boite: [x - 130, z - 130, x + 130, z + 130] });
            }
            Sorte::Chute => {
                let cols: Vec<Colonne> = tour(100.0, 12).chain(tour(200.0, 12)).map(|(a, b)| relief::colonne(seed, a, b)).chain([c]).collect();
                if !cols.iter().all(|c| mer_libre(seed, c) && relief::chemin(seed, x, z, &c.lieu).0 > 60.0) {
                    continue;
                }
                let (bas, haut) = (cols.iter().map(|c| c.h).min()?, cols.iter().map(|c| c.h).max()?);
                let plateau = (cols.iter().map(|c| c.h as f64).sum::<f64>() / cols.len() as f64).round() as i32;
                if haut - bas > 40 || plateau - 2 - 23 - 12 < 16 {
                    continue;
                }
                return Some(Merveille { sorte, place: [x, plateau + 1, z], angle, niveau: plateau, grain, grotte: None, boite: [x - 290, z - 290, x + 290, z + 290] });
            }
            Sorte::Dent => {
                let haut = c.h - mer;
                if !(60..=150).contains(&haut) || !mer_libre(seed, &c) || !tour(60.0, 8).all(|(a, b)| mer_libre(seed, &relief::colonne(seed, a, b))) {
                    continue;
                }
                let sommet = (mer + 300).min(crate::chunk::H as i32 - 24);
                return Some(Merveille { sorte, place: [x, sommet + 1, z], angle, niveau: sommet, grain, grotte: None, boite: [x - 150, z - 150, x + 150, z + 150] });
            }
            Sorte::Cirque => {
                let cols: Vec<Colonne> = tour(80.0, 10).chain(tour(150.0, 10)).map(|(a, b)| relief::colonne(seed, a, b)).chain([c]).collect();
                if !cols.iter().all(|c| mer_libre(seed, c)) {
                    continue;
                }
                let (bas, haut) = (cols.iter().map(|c| c.h).min()?, cols.iter().map(|c| c.h).max()?);
                if haut - bas > 45 || bas - 6 < mer + 6 {
                    continue;
                }
                let fond = bas - 6;
                return Some(Merveille { sorte, place: [x, fond + 1, z], angle, niveau: fond, grain, grotte: None, boite: [x - 170, z - 170, x + 170, z + 170] });
            }
            Sorte::Trou => {
                if c.h - mer < 50 {
                    continue;
                }
                let Some(g) = grottes::etages(seed, x, z, grain) else { continue };
                if g.etages < 4 {
                    continue;
                }
                let (place, boite) = (g.entree, g.boite);
                return Some(Merveille { sorte, place, angle, niveau: g.fond[1], grain, grotte: Some(Rc::new(g)), boite });
            }
        }
    }
    None
}

type Vus<K, V> = RefCell<HashMap<K, V>>;

thread_local! {
    static VUES: Vus<(Seed, Sorte, i32, i32), Option<Rc<Merveille>>> = RefCell::default();
    static TUILES: Vus<(Seed, i32, i32), Rc<Vec<Rc<Merveille>>>> = RefCell::default();
}

fn de_la_case(seed: Seed, sorte: Sorte, kx: i32, kt: i32) -> Option<Rc<Merveille>> {
    let cle = (seed, sorte, kx, kt);
    if let Some(v) = VUES.with(|c| c.borrow().get(&cle).cloned()) {
        return v;
    }
    let m = placer(seed, sorte, kx, kt).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 512 {
            c.clear();
        }
        c.insert(cle, m.clone());
    });
    m
}

/// Les merveilles dont la boite touche ce rectangle.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Merveille>> {
    let mut v = Vec::new();
    for kt in traversee(z0 - PORTEE - 200)..=traversee(z1 + PORTEE + 200) {
        for kx in (x0 - PORTEE).div_euclid(LARGE)..=(x1 + PORTEE).div_euclid(LARGE) {
            for s in SORTES {
                v.extend(de_la_case(seed, s, kx, kt).filter(|m| m.boite[0] <= x1 && m.boite[2] >= x0 && m.boite[1] <= z1 && m.boite[3] >= z0));
            }
        }
    }
    v
}

fn tuile(seed: Seed, x: i32, z: i32) -> Rc<Vec<Rc<Merveille>>> {
    let (tx, tz) = (x.div_euclid(TUILE), z.div_euclid(TUILE));
    if let Some(t) = TUILES.with(|c| c.borrow().get(&(seed, tx, tz)).cloned()) {
        return t;
    }
    let v = Rc::new(autour(seed, tx * TUILE, tz * TUILE, tx * TUILE + TUILE - 1, tz * TUILE + TUILE - 1));
    TUILES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert((seed, tx, tz), v.clone());
    });
    v
}

/// Une merveille (le glacier mis a part) tient-elle ce sol, a `marge` blocs pres ? Les torrents l'evitent.
pub fn dedans(seed: Seed, x: i32, z: i32, marge: i32) -> bool {
    autour(seed, x - marge, z - marge, x + marge, z + marge).iter().any(|m| m.sorte != Sorte::Glacier)
}

/// Le pied de la merveille de cette sorte la plus proche.
pub fn chercher(seed: Seed, sorte: Sorte, x: i32, z: i32) -> Option<[i32; 3]> {
    let (kx, kt) = (x.div_euclid(LARGE), traversee(z));
    (kx - 2..=kx + 2)
        .flat_map(|a| (kt - 1..=kt + 1).map(move |b| (a, b)))
        .filter_map(|(a, b)| de_la_case(seed, sorte, a, b))
        .map(|m| m.place)
        .min_by_key(|p| ((p[0] - x) as i64).pow(2) + ((p[2] - z) as i64).pow(2))
}

// ---------------------------------------------------------------- le relief

/// Retouche le relief d'une colonne pres d'une merveille.
pub fn relief(seed: Seed, x: i32, z: i32, c: &mut Colonne) {
    for m in tuile(seed, x, z).iter().filter(|m| m.contient(x, z, 0)) {
        match m.sorte {
            Sorte::Chute => chute(m, x, z, c),
            Sorte::Dent => dent(m, x, z, c),
            Sorte::Cirque => cirque(m, x, z, c),
            Sorte::Glacier | Sorte::Trou => {}
        }
    }
    let _ = seed;
}

/// La hauteur de la Grande Chute : vingt-trois blocs, comme les vingt-trois metres du Rhin a Schaffhouse.
pub const HAUT_CHUTE: i32 = 23;
/// La demi-largeur du fleuve a la levre.
const LEVRE: f64 = 40.0;

/// La Grande Chute : en amont, un fleuve large sur un plateau, qui se resserre jusqu'a son etang ; a la levre, deux
/// rochers dans l'eau ; en aval, un grand bassin profond, ou l'on met la barque a l'eau, sous des rives basses.
fn chute(m: &Merveille, x: i32, z: i32, c: &mut Colonne) {
    let (a, b) = m.local(x, z);
    let n = |k: f64, g: u32| noise2(a / k, b / k, m.grain.wrapping_add(g)) as f64;
    let (a, b) = (a + n(13.0, 1) * 3.0, b + n(15.0, 2) * 4.0);
    let (p, haut) = (m.niveau, m.niveau - 2);
    let bas = haut - HAUT_CHUTE;
    let ba = b.abs();
    let mut poser = |h: f64, eau: Option<i32>, poids: f64| {
        if let Some(e) = eau {
            c.h = h.round() as i32;
            (c.eau, c.riviere, c.trait_) = (e, true, Trait::Aucun);
        } else if poids > 0.0 {
            c.h = mix(c.h as f64, h, poids).round() as i32;
        }
    };
    // Les deux rochers de la levre.
    for r in [-14.0, 13.0] {
        if ((a - 1.0).powi(2) + (b - r).powi(2)).sqrt() < 3.0 + n(3.0, 3) {
            return poser((haut + 4) as f64 + n(4.0, 4) * 2.0, None, 1.0);
        }
    }
    if a >= 0.0 {
        let large = LEVRE - 26.0 * lisse(0.0, 170.0, a);
        let etang = ((a - 185.0).powi(2) + b * b).sqrt() < 24.0;
        if (ba < large && a < 185.0) || etang {
            return poser((haut - 3) as f64 - 2.0 * (1.0 - (ba / large).min(1.0)), Some(haut), 1.0);
        }
        let poids = (1.0 - lisse(large + 30.0, large + 80.0, ba)) * (1.0 - lisse(215.0, 270.0, a));
        return poser((p + 1) as f64 + n(9.0, 5), None, poids);
    }
    // Le rideau d'eau, de la levre au bassin.
    if a > -3.0 && ba < LEVRE {
        return poser((bas - 9) as f64, Some(haut), 1.0);
    }
    let e = ((a + 80.0) / 80.0).powi(2) + (b / 56.0).powi(2);
    if e < 1.0 {
        return poser((bas - 1) as f64 - 9.0 * (1.0 - e), Some(bas), 1.0);
    }
    poser((bas + 3) as f64 + n(8.0, 6), None, 1.0 - lisse(1.25, 2.3, e));
}

/// La Dent : une pyramide a quatre faces, haute et seule, dont la pointe penche un peu.
fn dent(m: &Merveille, x: i32, z: i32, c: &mut Colonne) {
    let (a, b) = m.local(x, z);
    let n = |k: f64, g: u32| noise2(a / k, b / k, m.grain.wrapping_add(g)) as f64;
    let (a, b) = (a + 4.0 - n(40.0, 1) * 4.0, b);
    let r = a.abs().max(b.abs()) * 0.8 + (a.abs() + b.abs()) * 0.5 * 0.2 + n(9.0, 2) * 2.5 + n(4.0, 3);
    let h = m.niveau as f64 - 2.6 * r + 0.004 * r * r;
    if h > c.h as f64 {
        c.h = h.round() as i32;
        (c.trait_, c.riviere, c.eau) = (Trait::Aucun, false, c.eau.min(c.h));
    }
}

/// Le Cirque de pierre : un fond plat sous un fer a cheval de falaises de calcaire, ouvert d'un cote sur une vallee.
fn cirque(m: &Merveille, x: i32, z: i32, c: &mut Colonne) {
    let (a, b) = m.local(x, z);
    let n = |k: f64, g: u32| noise2(a / k, b / k, m.grain.wrapping_add(g)) as f64;
    let rc = 56.0;
    let (fond, haut) = (m.niveau as f64, (m.niveau + 42) as f64);
    let d = (a * a + b * b).sqrt() + n(11.0, 1) * 4.0 + n(4.0, 2) * 1.2;
    let (h, poids) = if a > -12.0 {
        if d < rc {
            (fond + lisse(rc - 16.0, rc, d) * 9.0 + n(6.0, 3), 1.0)
        } else {
            (haut - (d - rc) * 0.08 + n(10.0, 4) * 2.0, 1.0 - lisse(rc + 45.0, rc + 95.0, d))
        }
    } else {
        let bb = b.abs() + n(11.0, 1) * 4.0;
        let h = if bb < rc { fond + lisse(rc - 16.0, rc, bb) * 9.0 } else { haut - (bb - rc) * 0.08 };
        (h, (1.0 - lisse(rc + 45.0, rc + 95.0, bb)) * (1.0 - lisse(-70.0, -170.0, a)))
    };
    if poids > 0.0 {
        c.h = mix(c.h as f64, h, poids).round() as i32;
        if poids > 0.5 {
            (c.trait_, c.riviere, c.eau) = (Trait::Aucun, false, c.eau.min(c.h));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};

    /// A9 : d'ou qu'on parte, chacune des cinq merveilles est a moins d'une traversee, pour plusieurs graines.
    #[test]
    fn chacune_se_trouve_en_moins_d_une_traversee() {
        let mut lignes = Vec::new();
        let graines = [7u32, 2026, 99_173];
        let res = crate::util::en_parallele(&graines, |&g| {
            let seed = graine(Seed::current(g), SUISSE);
            let mut out = Vec::new();
            for s in SORTES {
                let mut pire = 0i64;
                for k in 0..24 {
                    let (x, z) = (-6000 + (k % 6) * 2300, -7000 + (k / 6) * 3900);
                    let p = chercher(seed, s, x, z).unwrap_or_else(|| panic!("graine {g} : pas de {} pres de ({x}, {z})", s.nom()));
                    let d = (((p[0] - x) as i64).pow(2) + ((p[2] - z) as i64).pow(2)).isqrt();
                    assert!(d < TRAVERSEE as i64, "graine {g} : {} a {d} blocs de ({x}, {z})", s.nom());
                    pire = pire.max(d);
                }
                out.push(format!("graine {g} : {} au plus a {pire} blocs", s.nom()));
            }
            out
        });
        for r in res {
            lignes.extend(r);
        }
        println!("{}", lignes.join("\n"));
    }

    /// Chacune est la ou on l'attend : la Dent domine, la Chute tombe de vingt-trois blocs dans un bassin ou l'on
    /// met la barque, le Cirque a ses falaises, le Glacier est un glacier, le Trou a ses etages.
    #[test]
    fn chacune_a_sa_forme() {
        let seed = graine(Seed::current(7), SUISSE);
        let mer = seed.sea();
        let col = |x: i32, z: i32| super::super::eaux::colonne(seed, x, z);
        let p = chercher(seed, Sorte::Dent, 0, 0).unwrap();
        let sommet = col(p[0], p[2]).h;
        let pied = col(p[0] + 140, p[2]).h.max(col(p[0] - 140, p[2]).h);
        assert!(sommet - pied > 100 && sommet > crate::chunk::H as i32 - 50 && sommet - mer > 200, "la Dent : {sommet} sur un pied a {pied}, la mer a {mer}");
        let m = (-1..=1).flat_map(|k| autour(seed, -3000 + k * 4000, -9000, 3000 + k * 4000, 9000)).find(|m| m.sorte == Sorte::Chute).unwrap();
        let (haut, bas) = (col(m.place[0] + (m.angle.cos() * 30.0) as i32, m.place[2] + (m.angle.sin() * 30.0) as i32), col(m.place[0] - (m.angle.cos() * 60.0) as i32, m.place[2] - (m.angle.sin() * 60.0) as i32));
        assert_eq!(haut.eau - bas.eau, HAUT_CHUTE);
        assert!(bas.eau - bas.h >= 6, "le bassin n'a que {} de fond", bas.eau - bas.h);
        let p = chercher(seed, Sorte::Cirque, 0, 0).unwrap();
        let fond = col(p[0], p[2]).h;
        let falaise = (0..36).map(|k| {
            let a = k as f64 / 36.0 * std::f64::consts::TAU;
            col(p[0] + (a.cos() * 70.0) as i32, p[2] + (a.sin() * 70.0) as i32).h - fond
        });
        assert!(falaise.filter(|d| *d > 25).count() >= 10, "le Cirque n'a pas ses falaises");
        let p = chercher(seed, Sorte::Glacier, 0, 0).unwrap();
        assert_eq!(crate::suisse::colonne(seed, p[0], p[2]).1, GRAND_GLACIER);
        let m = autour(seed, -6000, -9000, 6000, 9000).into_iter().find(|m| m.sorte == Sorte::Trou).unwrap();
        assert!(m.grotte.as_ref().unwrap().etages >= 4);
    }
}
