//! Les quatorze arbres des USA (lot T5) : la forme de chacun, pour le monde qui se genere comme pour les pousses.
use crate::apport::MOUSSE_ESPAGNOLE;
use crate::trees::{self, ailleurs, Cell, Forme, Tree};
use crate::util::Rng;
use crate::woods::{self as w, Essence, AXIS_X, AXIS_Z};
use std::collections::HashMap;

/// L'arbre que donne une pousse ; `quatre` : quatre pousses en carre. Les deux sequoias deviennent geants a quatre.
pub fn pousse(e: Essence, quatre: bool, rng: &mut Rng) -> Option<Forme> {
    w::neuve(e)?;
    Some(ailleurs(
        e,
        match e {
            w::SEQUOIA | w::SEQUOIA_COTIER => quatre as Forme,
            w::CHENE_BLANC | w::DOUGLAS | w::PONDEROSA => (rng.range(0, 4) == 0) as Forme,
            _ => 0,
        },
    ))
}

pub fn par_quatre(e: Essence) -> bool {
    matches!(e, w::SEQUOIA | w::SEQUOIA_COTIER)
}

fn parts(kind: Forme) -> (Essence, Forme) {
    (trees::essence(kind), (kind - trees::AILLEURS) % trees::VARIANTES)
}

pub fn large(kind: Forme) -> bool {
    par_quatre(parts(kind).0) && parts(kind).1 == 1
}

pub fn portee(kind: Forme) -> i32 {
    match parts(kind) {
        (w::CHENE_BLANC, 1) => 8,
        (w::CHENE_BLANC | w::PACANIER | w::MESQUITE | w::CYPRES, _) => 6,
        (w::SEQUOIA, 1) => 7,
        _ => 5,
    }
}

/// La hauteur et le rayon du houppier, a peu pres, pour le dessin du lointain.
pub fn taille(kind: Forme) -> (i32, i32) {
    let grand = parts(kind).1 == 1;
    match parts(kind).0 {
        w::SEQUOIA => if grand { (40, 6) } else { (18, 4) },
        w::SEQUOIA_COTIER => if grand { (36, 5) } else { (20, 3) },
        w::DOUGLAS => if grand { (24, 4) } else { (16, 3) },
        w::PONDEROSA | w::PIN_LONG => (15, 3),
        w::CYPRES => (14, 4),
        w::CHENE_BLANC => if grand { (12, 6) } else { (8, 4) },
        w::PACANIER | w::HICKORY | w::ERABLE => (10, 4),
        w::BOULEAU_PAPIER | w::TREMBLE => (10, 2),
        _ => (6, 3),
    }
}

/// Le rayon du houppier au sol : deux arbres ne s'y melent pas.
pub fn houppier(kind: Forme) -> i32 {
    match parts(kind) {
        (w::CHENE_BLANC, 1) => 6,
        (w::SEQUOIA | w::SEQUOIA_COTIER, 1) => 5,
        (w::BOULEAU_PAPIER | w::TREMBLE | w::PIN_LONG | w::CORNOUILLER, _) | (w::PONDEROSA | w::DOUGLAS, 1) => 2,
        _ => 3,
    }
}

struct Chantier<'a> {
    at: &'a dyn Fn([i32; 3]) -> Cell,
    /// Vrai : une buche ; faux : du feuillage.
    cases: HashMap<[i32; 3], bool>,
    arbre: Tree,
}

impl Chantier<'_> {
    fn buche(&mut self, p: [i32; 3], axe: u8) -> bool {
        if matches!((self.at)(p), Cell::Hard | Cell::Mud | Cell::Roots) {
            return false;
        }
        match self.cases.insert(p, true) {
            Some(true) => return true,
            Some(false) => self.arbre.leaves.retain(|q| *q != p),
            None => {}
        }
        self.arbre.logs.push((p, axe));
        true
    }

    fn feuille(&mut self, p: [i32; 3]) {
        if self.cases.contains_key(&p) || !matches!((self.at)(p), Cell::Air | Cell::Leaves | Cell::Soft) {
            return;
        }
        self.cases.insert(p, false);
        self.arbre.leaves.push(p);
    }

    /// Une boule de feuillage, plus ou moins aplatie ; le bord s'effrite.
    fn boule(&mut self, rng: &mut Rng, c: [i32; 3], r: f32, ry: f32) {
        let (n, ny) = (r.ceil() as i32, ry.ceil() as i32);
        for y in -ny..=ny {
            for x in -n..=n {
                for z in -n..=n {
                    let d = (x * x + z * z) as f32 / (r * r) + (y * y) as f32 / (ry * ry);
                    if d < 0.8 || d < 1.12 && rng.f() < 0.6 {
                        self.feuille([c[0] + x, c[1] + y, c[2] + z]);
                    }
                }
            }
        }
    }

    /// Un disque de feuillage, coins arrondis.
    fn disque(&mut self, rng: &mut Rng, c: [i32; 3], r: i32, large: i32) {
        for x in -r..=r + large {
            for z in -r..=r + large {
                let (ax, az) = ((-x).max(x - large).max(0), (-z).max(z - large).max(0));
                let d = ax * ax + az * az;
                if d <= r * r && !(d > r * r - r && rng.f() < 0.35) {
                    self.feuille([c[0] + x, c[1], c[2] + z]);
                }
            }
        }
    }

    /// Une branche, de case en case, qui porte sa boule.
    fn branche(&mut self, rng: &mut Rng, de: [i32; 3], vers: [i32; 3], boule: (f32, f32)) {
        let d = [vers[0] - de[0], vers[1] - de[1], vers[2] - de[2]];
        let n = d.iter().map(|v| v.abs()).max().unwrap_or(0).max(1);
        let axe = if d[1].abs() >= d[0].abs().max(d[2].abs()) { 0 } else if d[0].abs() >= d[2].abs() { AXIS_X } else { AXIS_Z };
        let mut fin = de;
        for k in 1..=n {
            let p = [0, 1, 2].map(|i| de[i] + (d[i] as f32 * k as f32 / n as f32).round() as i32);
            if !self.buche(p, axe) {
                break;
            }
            fin = p;
        }
        self.boule(rng, fin, boule.0, boule.1);
    }
}

/// Construit l'arbre `kind` (une forme d'`ailleurs`), le pied en (0, 0, 0) a la hauteur `y0` du monde.
pub fn construire(kind: Forme, rng: &mut Rng, y0: i32, plafond: i32, at: &dyn Fn([i32; 3]) -> Cell) -> Option<Tree> {
    let (e, v) = parts(kind);
    let h = match (e, v) {
        (w::CHENE_BLANC, 0) => 5 + rng.range(0, 3),
        (w::CHENE_BLANC, _) => 6 + rng.range(0, 3),
        (w::ERABLE, _) => 6 + rng.range(0, 3),
        (w::HICKORY, _) => 8 + rng.range(0, 4),
        (w::PACANIER, _) => 7 + rng.range(0, 4),
        (w::BOULEAU_PAPIER, _) => 6 + rng.range(0, 4),
        (w::PIN_LONG, _) => 11 + rng.range(0, 5),
        (w::CYPRES, _) => 10 + rng.range(0, 5),
        (w::CORNOUILLER, _) => 3 + rng.range(0, 2),
        (w::TREMBLE, _) => 7 + rng.range(0, 5),
        (w::PONDEROSA, 0) => 12 + rng.range(0, 6),
        (w::PONDEROSA, _) => 8 + rng.range(0, 4),
        (w::DOUGLAS, 0) => 15 + rng.range(0, 8),
        (w::DOUGLAS, _) => 7 + rng.range(0, 5),
        (w::SEQUOIA, 0) => 9 + rng.range(0, 5),
        (w::SEQUOIA, _) => 28 + rng.range(0, 14),
        (w::SEQUOIA_COTIER, 0) => 10 + rng.range(0, 6),
        (w::SEQUOIA_COTIER, _) => 30 + rng.range(0, 16),
        _ => 3 + rng.range(0, 2),
    };
    let gros = large(kind) as i32;
    if y0 < 1 || y0 + h + 4 > plafond {
        return None;
    }
    // La place : le fut entier doit etre libre.
    for y in 0..=h + 1 {
        for (x, z) in (0..=gros).flat_map(|x| (0..=gros).map(move |z| (x, z))) {
            if matches!(at([x, y, z]), Cell::Hard | Cell::Mud | Cell::Roots) {
                return None;
            }
        }
    }
    let mut c = Chantier { at, cases: HashMap::new(), arbre: Tree { kind, height: h, ..Tree::default() } };
    for (x, z) in (0..=gros).flat_map(|x| (0..=gros).map(move |z| (x, z))) {
        c.arbre.soil.push([x, -1, z]);
        for y in 0..h {
            c.buche([x, y, z], 0);
        }
    }
    let sens = |rng: &mut Rng| rng.f() * std::f32::consts::TAU;
    let vers = |a: f32, r: f32| [(a.cos() * r).round() as i32, (a.sin() * r).round() as i32];
    match e {
        w::CHENE_BLANC | w::PACANIER | w::MESQUITE => {
            // Un houppier large, porte par des branches qui s'ecartent.
            let (n, loin, boule, bas) = match (e, v) {
                (w::CHENE_BLANC, 0) => (3, 2.2, (2.3, 1.7), 2),
                (w::CHENE_BLANC, _) => (6, 4.6, (2.7, 1.9), 3),
                (w::PACANIER, _) => (5, 3.0, (2.2, 2.2), 3),
                _ => (4, 2.8, (2.0, 1.1), 1),
            };
            let a0 = sens(rng);
            for k in 0..n {
                let d = vers(a0 + k as f32 * std::f32::consts::TAU / n as f32 + rng.f() * 0.5, loin + rng.f() - 0.5);
                let y = h - 1 - rng.range(0, bas);
                let monte = if e == w::PACANIER { 3 } else { 1 + rng.range(0, 2) };
                c.branche(rng, [0, y, 0], [d[0], y + monte, d[1]], boule);
            }
            c.boule(rng, [0, h, 0], boule.0 + 0.4, boule.1);
        }
        w::ERABLE => {
            c.boule(rng, [0, h - 1, 0], 3.3, 3.2);
            c.boule(rng, [0, h + 1, 0], 2.2, 1.6);
        }
        w::HICKORY => c.boule(rng, [0, h - 3, 0], 2.7, 4.6),
        w::BOULEAU_PAPIER | w::TREMBLE => {
            let r = if e == w::TREMBLE { 1.9 } else { 2.2 };
            c.boule(rng, [0, h - 2, 0], r, 3.4);
        }
        w::PIN_LONG => {
            // Un long fut nu, des touffes au bout des branches.
            let a0 = sens(rng);
            for k in 0..4 {
                let d = vers(a0 + k as f32 * 1.6, 2.0);
                let y = h - 1 - k % 3;
                c.branche(rng, [0, y, 0], [d[0], y + 1, d[1]], (1.5, 1.2));
            }
            c.boule(rng, [0, h, 0], 1.7, 1.4);
        }
        w::CYPRES => {
            // Un pied evase, un houppier plat ou pend la mousse.
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                for y in 0..1 + rng.range(0, 3) {
                    c.buche([d[0], y, d[1]], 0);
                }
            }
            let a0 = sens(rng);
            for k in 0..5 {
                let d = vers(a0 + k as f32 * 1.26, 2.6 + rng.f());
                let y = h - 2 - rng.range(0, 3);
                c.branche(rng, [0, y, 0], [d[0], y + 1, d[1]], (2.1, 1.1));
            }
            c.boule(rng, [0, h, 0], 2.4, 1.5);
            let sous: Vec<[i32; 3]> = c.arbre.leaves.iter().map(|p| [p[0], p[1] - 1, p[2]]).filter(|p| !c.cases.contains_key(p) && at(*p) == Cell::Air).collect();
            for p in sous {
                if rng.range(0, 4) == 0 {
                    for k in 0..1 + rng.range(0, 3) {
                        let q = [p[0], p[1] - k, p[2]];
                        if q[1] < 2 || c.cases.contains_key(&q) || at(q) != Cell::Air {
                            break;
                        }
                        c.arbre.extra.push((q, MOUSSE_ESPAGNOLE, 0));
                    }
                }
            }
        }
        w::CORNOUILLER => {
            // Des etages plats, en plateaux.
            c.disque(rng, [0, h - 1, 0], 2, 0);
            c.disque(rng, [0, h, 0], 2, 0);
            c.disque(rng, [0, h + 1, 0], 1, 0);
        }
        _ => {
            // Les coniferes : des etages qui retrecissent vers la pointe.
            let (nu, r) = match (e, v) {
                (w::PONDEROSA, 0) => (h / 2, 3),
                (w::PONDEROSA, _) => (h / 3, 2),
                (w::DOUGLAS, 0) => (h / 4, 4),
                (w::DOUGLAS, _) => (2, 2),
                (w::SEQUOIA, 1) => (h / 2, 4),
                (w::SEQUOIA_COTIER, 1) => (h * 2 / 5, 3),
                _ => (2, 3),
            };
            let long = (h - nu).max(1);
            for y in nu..h {
                let t = (h - y) as f32 / long as f32;
                let plein = (r as f32 * t.powf(0.75)).round() as i32;
                // Un etage large, un etage court : les branches se voient.
                let rr = if (h - y) % 2 == 0 { plein } else { (plein - 1).max(1) };
                // Le sequoia geant a des etages inegaux, le haut du sequoia cotier se serre.
                if e == w::SEQUOIA && v == 1 && rng.range(0, 5) == 0 {
                    continue;
                }
                c.disque(rng, [0, y, 0], rr.max(1), gros);
            }
            c.disque(rng, [0, h, 0], 1, gros);
            c.disque(rng, [0, h + 1, 0], if gros > 0 { 1 } else { 0 }, gros);
            if gros == 0 {
                c.feuille([0, h + 2, 0]);
            }
            // Le pied du sequoia geant s'evase.
            if e == w::SEQUOIA && v == 1 {
                for d in [[-1, 0], [-1, 1], [2, 0], [2, 1], [0, -1], [1, -1], [0, 2], [1, 2]] {
                    for y in 0..1 + rng.range(0, 4) {
                        c.buche([d[0], y, d[1]], 0);
                    }
                }
            }
        }
    }
    // La mousse d'un feuillage venu apres elle s'en va.
    let cases = std::mem::take(&mut c.cases);
    let mut arbre = c.arbre;
    arbre.extra.retain(|(p, _, _)| !cases.contains_key(p));
    Some(arbre)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T5 : chaque essence donne un arbre en plaine, tout son feuillage tient a un tronc (six cases au plus), et
    /// l'arbre reste dans sa portee.
    #[test]
    fn chaque_essence_a_son_arbre() {
        let at = |p: [i32; 3]| if p[1] < 0 { Cell::Hard } else { Cell::Air };
        for e in w::neuves() {
            for v in [0, 1] {
                for g in 0..12 {
                    let kind = ailleurs(e, v);
                    let a = trees::build(kind, &mut Rng::new(g * 31 + 5), 130, 384, &at).unwrap_or_else(|| panic!("{} ne pousse pas", w::essence_name(e)));
                    assert!(a.logs.len() >= 3 && a.leaves.len() > 12, "{} : {} buches, {} feuilles", w::essence_name(e), a.logs.len(), a.leaves.len());
                    assert_eq!((a.log(), a.leaf()), (w::log(e), w::leaves(e)));
                    let r = trees::reach(kind);
                    let cases = a.logs.iter().map(|l| l.0).chain(a.leaves.iter().copied()).chain(a.extra.iter().map(|x| x.0));
                    for p in cases {
                        assert!(p[0] >= -r && p[2] >= -r && p[0] <= r + trees::wide(kind) as i32 && p[2] <= r + trees::wide(kind) as i32, "{} deborde en {p:?}", w::essence_name(e));
                    }
                    // Le feuillage tient : de proche en proche depuis une buche.
                    let mut reste: std::collections::HashSet<[i32; 3]> = a.leaves.iter().copied().collect();
                    let mut bord: Vec<[i32; 3]> = a.logs.iter().map(|l| l.0).collect();
                    for _ in 0..6 {
                        let mut suite = Vec::new();
                        for p in bord {
                            for d in [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]] {
                                let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
                                if reste.remove(&q) {
                                    suite.push(q);
                                }
                            }
                        }
                        bord = suite;
                    }
                    assert!(reste.is_empty(), "{} : {} feuilles en l'air", w::essence_name(e), reste.len());
                }
            }
            assert!(pousse(e, par_quatre(e), &mut Rng::new(1)).is_some());
        }
    }
}
