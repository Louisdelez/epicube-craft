//! Les arbres des USA (lots T5, T6 et V4) : la forme de chacun, pour le monde qui se genere comme pour les pousses.
//!
//! Trois essences ont une troisieme forme, la plus vieille : le sequoia geant (le fut de cinq blocs de large), le sequoia
//! cotier (trois, jusqu'a soixante-dix-huit de haut) et le sapin de Douglas. Des arbres de plusieurs siecles : le monde
//! les porte, une pousse n'en donne pas (quatre pousses en carre donnent toujours le sequoia de deux blocs de large).
use crate::apport::{AVOCATS_BRANCHE, MIKANS_BRANCHE, MOUSSE_ESPAGNOLE, PECANS_BRANCHE, POMMES_BRANCHE};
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
            w::CHENE_BLANC | w::DOUGLAS | w::PONDEROSA | w::EPICEA | w::SAPIN_BLANC | w::SYCOMORE => (rng.range(0, 4) == 0) as Forme,
            _ => 0,
        },
    ))
}

pub fn par_quatre(e: Essence) -> bool {
    matches!(e, w::SEQUOIA | w::SEQUOIA_COTIER)
}

/// Le fruit qui pend sous le feuillage de cette essence.
pub fn fruit(e: Essence) -> Option<crate::blocks::B> {
    Some(match e {
        w::POMMIER => POMMES_BRANCHE,
        w::PACANIER => PECANS_BRANCHE,
        w::AVOCATIER => AVOCATS_BRANCHE,
        w::MIKAN => MIKANS_BRANCHE,
        _ => return crate::suisse::vergers::fruit(e),
    })
}

/// Un geant de plusieurs siecles, au fut centre sur son pied.
pub fn geant(kind: Forme) -> bool {
    kind >= trees::AILLEURS && parts(kind).1 == 2
}

fn parts(kind: Forme) -> (Essence, Forme) {
    (trees::essence(kind), (kind - trees::AILLEURS) % trees::VARIANTES)
}

pub fn large(kind: Forme) -> bool {
    par_quatre(parts(kind).0) && parts(kind).1 == 1
}

pub fn portee(kind: Forme) -> i32 {
    match parts(kind) {
        (w::SEQUOIA | w::SEQUOIA_COTIER | w::DOUGLAS, 2) => 9,
        (w::CHENE_BLANC, 1) | (w::SYCOMORE, _) => 8,
        (w::PACANIER | w::MESQUITE | w::CYPRES, _) | (w::CHATAIGNIER | w::NOYER, _) => 6,
        (w::EPICEA | w::SAPIN_BLANC, 1) => 7,
        (w::CHENE_BLANC, _) | (w::SEQUOIA, 1) => 7,
        (w::FROMAGER | w::MERANTI | w::KAURI, _) => 9,
        (w::ARAUCARIA | w::ACAJOU | w::DRAGONNIER | w::CEDRE | w::JACARANDA, _) => 7,
        (w::ACACIA | w::BAOBAB | w::EUCALYPTUS, _) => 7,
        (w::PALMIER, _) => 6,
        _ => 5,
    }
}

/// La hauteur et le rayon du houppier, a peu pres, pour le dessin du lointain.
pub fn taille(kind: Forme) -> (i32, i32) {
    let grand = parts(kind).1 == 1;
    if geant(kind) {
        return match parts(kind).0 {
            w::SEQUOIA => (54, 7),
            w::SEQUOIA_COTIER => (70, 5),
            _ => (46, 5),
        };
    }
    match parts(kind).0 {
        w::SEQUOIA => if grand { (40, 6) } else { (18, 4) },
        w::SEQUOIA_COTIER => if grand { (36, 5) } else { (20, 3) },
        w::DOUGLAS => if grand { (24, 4) } else { (16, 3) },
        w::PONDEROSA | w::PIN_LONG => (15, 3),
        w::CYPRES => (14, 4),
        w::CHENE_BLANC => if grand { (12, 6) } else { (8, 4) },
        w::PACANIER | w::HICKORY | w::ERABLE => (10, 4),
        w::EPICEA => if grand { (24, 4) } else { (16, 3) },
        w::SAPIN_BLANC => if grand { (26, 5) } else { (17, 3) },
        w::MELEZE => (15, 3),
        w::AROLE => (10, 3),
        w::PIN_SYLVESTRE => (14, 3),
        w::HETRE | w::TILLEUL | w::FRENE => (12, 4),
        w::SYCOMORE => if grand { (14, 6) } else { (11, 4) },
        w::CHATAIGNIER | w::NOYER => (10, 5),
        w::BOULEAU_PAPIER | w::TREMBLE => (10, 2),
        w::FROMAGER => (30, 7),
        w::EUCALYPTUS => (17, 4),
        w::BAOBAB => (13, 5),
        w::PALMIER => (9, 3),
        w::ACACIA => (6, 5),
        w::MERANTI => (32, 6),
        w::KAURI => (22, 6),
        w::ARAUCARIA => (18, 4),
        w::ACAJOU | w::TECK => (15, 4),
        w::CEDRE => (13, 5),
        w::AULNE | w::LENGA => (10, 3),
        w::JACARANDA => (9, 5),
        w::DRAGONNIER => (6, 4),
        w::SAXAOUL | w::TAMARIS => (3, 2),
        _ => (6, 3),
    }
}

/// Le rayon du houppier au sol : deux arbres ne s'y melent pas.
pub fn houppier(kind: Forme) -> i32 {
    match parts(kind) {
        (w::SEQUOIA, 2) => 7,
        (w::SEQUOIA_COTIER | w::DOUGLAS, 2) => 5,
        (w::CHENE_BLANC, 1) | (w::SYCOMORE, 1) => 6,
        (w::CHATAIGNIER | w::NOYER, _) => 4,
        (w::MELEZE | w::PIN_SYLVESTRE, _) | (w::EPICEA, 0) => 2,
        (w::SEQUOIA | w::SEQUOIA_COTIER, 1) => 5,
        (w::FROMAGER | w::MERANTI | w::KAURI, _) => 6,
        (w::ACACIA | w::BAOBAB, _) => 5,
        (w::ACAJOU | w::CEDRE | w::JACARANDA | w::DRAGONNIER, _) => 4,
        (w::GENEVRIER | w::SAXAOUL | w::TAMARIS | w::EBENIER, _) => 2,
        (w::BOULEAU_PAPIER | w::TREMBLE | w::PIN_LONG | w::CORNOUILLER | w::OLIVIER, _) | (w::PONDEROSA | w::DOUGLAS, 1) => 2,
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
    if geant(kind) && matches!(e, w::SEQUOIA | w::SEQUOIA_COTIER | w::DOUGLAS) {
        return construire_geant(kind, rng, y0, plafond, at);
    }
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
        (w::POMMIER | w::MIKAN, _) => 3 + rng.range(0, 2),
        (w::AVOCATIER, _) => 5 + rng.range(0, 3),
        (w::TREMBLE, _) => 7 + rng.range(0, 5),
        (w::PONDEROSA, 0) => 12 + rng.range(0, 6),
        (w::PONDEROSA, _) => 8 + rng.range(0, 4),
        (w::DOUGLAS, 0) => 15 + rng.range(0, 8),
        (w::DOUGLAS, _) => 7 + rng.range(0, 5),
        (w::SEQUOIA, 0) => 9 + rng.range(0, 5),
        (w::SEQUOIA, _) => 28 + rng.range(0, 14),
        (w::SEQUOIA_COTIER, 0) => 10 + rng.range(0, 6),
        (w::SEQUOIA_COTIER, _) => 30 + rng.range(0, 16),
        (w::EPICEA, 0) => 11 + rng.range(0, 6),
        (w::EPICEA, _) => 18 + rng.range(0, 7),
        (w::SAPIN_BLANC, 0) => 12 + rng.range(0, 6),
        (w::SAPIN_BLANC, _) => 19 + rng.range(0, 8),
        (w::MELEZE, _) => 11 + rng.range(0, 5),
        (w::AROLE, _) => 6 + rng.range(0, 4),
        (w::PIN_SYLVESTRE, _) => 10 + rng.range(0, 5),
        (w::HETRE, _) => 8 + rng.range(0, 4),
        (w::TILLEUL, _) => 8 + rng.range(0, 4),
        (w::SYCOMORE, 0) => 7 + rng.range(0, 3),
        (w::SYCOMORE, _) => 9 + rng.range(0, 3),
        (w::FRENE, _) => 9 + rng.range(0, 4),
        (w::CHATAIGNIER | w::NOYER, _) => 6 + rng.range(0, 3),
        (w::CERISIER | w::ABRICOTIER, _) => 4 + rng.range(0, 2),
        (w::PALMIER, _) => 6 + rng.range(0, 5),
        (w::ACACIA, _) => 4 + rng.range(0, 3),
        (w::BAOBAB, _) => 8 + rng.range(0, 5),
        (w::FROMAGER, _) => 23 + rng.range(0, 11),
        (w::EUCALYPTUS, _) => 12 + rng.range(0, 8),
        (w::MERANTI, _) => 27 + rng.range(0, 12),
        (w::KAURI, _) => 17 + rng.range(0, 8),
        (w::ARAUCARIA, _) => 14 + rng.range(0, 7),
        (w::ACAJOU, _) => 13 + rng.range(0, 6),
        (w::TECK, _) => 12 + rng.range(0, 5),
        (w::CEDRE, _) => 10 + rng.range(0, 5),
        (w::AULNE, _) => 8 + rng.range(0, 4),
        (w::LENGA, _) => 7 + rng.range(0, 5),
        (w::JACARANDA | w::EBENIER, _) => 5 + rng.range(0, 3),
        (w::FOUGERE_ARBORESCENTE, _) => 3 + rng.range(0, 4),
        (w::GENEVRIER, _) => 4 + rng.range(0, 4),
        (w::DRAGONNIER, _) => 4 + rng.range(0, 2),
        (w::SAXAOUL | w::TAMARIS, _) => 1 + rng.range(0, 2),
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
        w::CHENE_BLANC | w::PACANIER | w::MESQUITE | w::CHATAIGNIER | w::NOYER | w::SYCOMORE => {
            // Un houppier large, porte par des branches qui s'ecartent.
            let (n, loin, boule, bas) = match (e, v) {
                (w::CHENE_BLANC, 0) => (3, 2.2, (2.3, 1.7), 2),
                (w::CHENE_BLANC, _) => (6, 4.6, (2.7, 1.9), 3),
                (w::PACANIER, _) => (5, 3.0, (2.2, 2.2), 3),
                (w::CHATAIGNIER, _) => (5, 3.2, (2.4, 1.9), 2),
                (w::NOYER, _) => (4, 3.0, (2.5, 1.8), 2),
                (w::SYCOMORE, 0) => (4, 2.6, (2.5, 2.1), 2),
                (w::SYCOMORE, _) => (6, 4.2, (2.8, 2.2), 3),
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
        w::POMMIER | w::MIKAN | w::AVOCATIER | w::CERISIER | w::ABRICOTIER => {
            // Un verger : un fut court, une boule basse ou l'on cueille debout.
            let r = if e == w::MIKAN { 2.0 } else { 2.5 };
            c.boule(rng, [0, h, 0], r, 1.9);
        }
        w::ERABLE => {
            c.boule(rng, [0, h - 1, 0], 3.3, 3.2);
            c.boule(rng, [0, h + 1, 0], 2.2, 1.6);
        }
        w::HICKORY | w::FRENE => c.boule(rng, [0, h - 3, 0], 2.7, 4.6),
        w::HETRE | w::TILLEUL => {
            // Un dome haut et plein, presque jusqu'au pied.
            c.boule(rng, [0, h - 3, 0], 3.4, 3.8);
            c.boule(rng, [0, h, 0], 2.4, 1.8);
        }
        w::PIN_SYLVESTRE => {
            // Un fut nu et orange, un parasol de touffes en haut.
            let a0 = sens(rng);
            for k in 0..5 {
                let d = vers(a0 + k as f32 * 1.3, 2.2 + rng.f());
                let y = h - 1 - k % 2;
                c.branche(rng, [0, y, 0], [d[0], y + 1, d[1]], (1.7, 1.0));
            }
            c.boule(rng, [0, h, 0], 2.0, 1.2);
        }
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
        w::PALMIER => {
            // Des palmes qui montent un peu puis retombent, tout en haut d'un fut nu.
            for (x, z) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                for (d, y) in [(1, 0), (2, 0), (3, 0), (4, 0), (4, -1)] {
                    c.feuille([x * d, h - 1 + y, z * d]);
                }
            }
            for (x, z) in [(1, 1), (-1, 1), (-1, -1), (1, -1)] {
                for (d, f, y) in [(1, 1, 0), (2, 1, 0), (2, 2, 0), (2, 2, -1), (3, 2, -1)] {
                    c.feuille([x * d, h - 1 + y, z * f]);
                }
            }
            c.feuille([0, h, 0]);
        }
        w::ACACIA => {
            // Un parasol : des branches qui montent en biais vers un houppier tout plat.
            let a0 = sens(rng);
            for k in 0..4 {
                let d = vers(a0 + k as f32 * 1.57 + rng.f() * 0.4, 2.6 + rng.f());
                let bas = h - 1 - rng.range(0, 2);
                c.branche(rng, [0, bas, 0], [d[0], h + 1, d[1]], (0.6, 0.6));
                let r = 2 + rng.range(0, 2);
                c.disque(rng, [d[0], h + 1, d[1]], r, 0);
            }
            c.buche([0, h, 0], 0);
            c.disque(rng, [0, h + 1, 0], 3, 0);
            c.disque(rng, [0, h + 2, 0], 3, 0);
        }
        w::BAOBAB => {
            // Un tronc enorme, qui se serre en haut, et de courtes branches presque nues.
            for (x, z) in (-1..=1).flat_map(|x: i32| (-1..=1).map(move |z: i32| (x, z))).filter(|p| *p != (0, 0)) {
                c.arbre.soil.push([x, -1, z]);
                let haut = if x * z == 0 { h - 1 } else { h - 3 };
                for y in (-3..haut).rev() {
                    if !c.buche([x, y, z], 0) {
                        break;
                    }
                }
            }
            let a0 = sens(rng);
            for k in 0..7 {
                let d = vers(a0 + k as f32 * 0.9, 3.4 + rng.f());
                let y = h - 1 - k % 2;
                let monte = 2 + rng.range(0, 2);
                c.branche(rng, [0, y, 0], [d[0], y + monte, d[1]], (1.6, 0.9));
            }
            c.boule(rng, [0, h + 1, 0], 1.6, 1.0);
        }
        w::FROMAGER => {
            // Un geant des forets humides : des contreforts, un fut nu, un vaste houppier plat au-dessus des autres.
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                c.arbre.soil.push([d[0], -1, d[1]]);
                for y in (-3..h - 5).rev() {
                    if !c.buche([d[0], y, d[1]], 0) {
                        break;
                    }
                }
                for y in (-3..2 + rng.range(0, 3)).rev() {
                    if !c.buche([d[0] * 2, y, d[1] * 2], 0) {
                        break;
                    }
                }
            }
            let a0 = sens(rng);
            for k in 0..8 {
                let d = vers(a0 + k as f32 * 0.8, 3.6 + (k % 2) as f32 * 1.6);
                let y = h - 4 + k % 3;
                c.branche(rng, [0, y, 0], [d[0], y + 3, d[1]], (2.9, 1.6));
            }
            c.boule(rng, [0, h, 0], 3.2, 1.9);
        }
        w::EUCALYPTUS => {
            // Un long fut pale, des bouquets legers au bout de branches dressees.
            let a0 = sens(rng);
            for k in 0..6 {
                let d = vers(a0 + k as f32 * 1.9, 2.4 + rng.f() * 1.4);
                let y = h - 2 - k;
                c.branche(rng, [0, y, 0], [d[0], y + 3, d[1]], (1.8, 1.2));
            }
            c.boule(rng, [0, h, 0], 2.0, 1.5);
        }
        w::MERANTI | w::ACAJOU | w::KAURI => {
            // Les geants des forets humides : un long fut nu, une tete en chou-fleur au-dessus des autres. Le kauri a un
            // tronc enorme et trapu.
            let gros_pied = e != w::ACAJOU;
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]].into_iter().filter(|_| gros_pied) {
                c.arbre.soil.push([d[0], -1, d[1]]);
                let haut = if e == w::KAURI { h - 4 } else { 2 + rng.range(0, 4) };
                for y in (-3..haut).rev() {
                    if !c.buche([d[0], y, d[1]], 0) {
                        break;
                    }
                }
            }
            let (n, loin, boule) = match e {
                w::MERANTI => (7, 3.8, (2.5, 1.8)),
                w::KAURI => (7, 4.0, (2.4, 1.5)),
                _ => (5, 2.6, (2.3, 1.7)),
            };
            let a0 = sens(rng);
            for k in 0..n {
                let d = vers(a0 + k as f32 * std::f32::consts::TAU / n as f32, loin - (k % 2) as f32 * 1.2);
                let y = h - 3 - k % 3;
                c.branche(rng, [0, y, 0], [d[0], y + 3, d[1]], boule);
            }
            c.boule(rng, [0, h, 0], 2.8, 1.8);
        }
        w::ARAUCARIA => {
            // Un candelabre : des couronnes de branches droites, de plus en plus courtes, tout en haut d'un fut nu.
            for k in 0..4 {
                let (y, r) = (h - 1 - k * 2, if k == 0 { 2 } else { 4 });
                let biais = (k % 2) as f32 * 0.52 + 0.1;
                for q in 0..6 {
                    let d = vers(biais + q as f32 * std::f32::consts::TAU / 6.0, r as f32);
                    c.branche(rng, [0, y, 0], [d[0], y + (k < 2) as i32, d[1]], (1.1, 0.8));
                }
            }
            c.boule(rng, [0, h, 0], 1.6, 1.0);
        }
        w::CEDRE => {
            // De grands plateaux horizontaux, separes par le ciel.
            for (k, y) in (0..).zip((3..=h).rev().step_by(3)) {
                let r = (2 + k).min(4);
                let d = vers(sens(rng), 1.4);
                for q in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                    for l in 1..r {
                        c.buche([q[0] * l, y - 1, q[1] * l], if q[0] != 0 { AXIS_X } else { AXIS_Z });
                    }
                }
                c.disque(rng, [d[0], y, d[1]], r, 0);
            }
            c.disque(rng, [0, h + 1, 0], 1, 0);
        }
        w::GENEVRIER => {
            // Une flamme serree, garnie jusqu'au pied.
            for y in 0..=h + 1 {
                let r = if y > h - 1 { 0 } else if y == 0 || y > h - 2 { 1 } else { 1 + (rng.range(0, 3) == 0) as i32 };
                c.disque(rng, [0, y, 0], r, 0);
            }
        }
        w::AULNE => c.boule(rng, [0, h - 3, 0], 2.3, 3.9),
        w::TECK => {
            c.boule(rng, [0, h - 3, 0], 2.8, 3.0);
            c.boule(rng, [0, h, 0], 2.2, 1.8);
        }
        w::LENGA => {
            // Un tronc tordu par le vent, des nuages de petites feuilles en etages, tous du meme cote.
            let a = sens(rng);
            for k in 0..4 {
                let d = vers(a + (rng.f() - 0.5) * 2.2, 1.6 + rng.f() * 1.6);
                let y = h - 1 - k * 2;
                if y > 1 {
                    c.branche(rng, [0, y, 0], [d[0], y + 1, d[1]], (2.0, 0.9));
                }
            }
            c.boule(rng, [0, h, 0], 1.9, 1.1);
        }
        w::SAXAOUL | w::TAMARIS => {
            // Des buissons d'arbre : trois ou quatre troncs tordus qui partent du pied.
            let a0 = sens(rng);
            let boule = if e == w::TAMARIS { (1.5, 1.2) } else { (1.5, 0.9) };
            for k in 0..3 {
                let d = vers(a0 + k as f32 * 2.1, 1.6);
                let y = h + rng.range(0, 2);
                c.branche(rng, [0, h - 1, 0], [d[0], y, d[1]], boule);
            }
            c.boule(rng, [0, h, 0], boule.0, boule.1);
        }
        w::FOUGERE_ARBORESCENTE => {
            // Une rosette de frondes qui retombent, au bout d'un stipe noir.
            for (x, z) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                for (d, y) in [(1, 0), (2, 0), (2, -1), (3, -1)] {
                    c.feuille([x * d, h + y, z * d]);
                }
            }
            for (x, z) in [(1, 1), (-1, 1), (-1, -1), (1, -1)] {
                c.feuille([x, h, z]);
                c.feuille([x * 2, h - 1, z]);
            }
            c.feuille([0, h, 0]);
        }
        w::JACARANDA => {
            // Un parasol large et leger, tout en fleurs mauves.
            let a0 = sens(rng);
            for k in 0..5 {
                let d = vers(a0 + k as f32 * 1.26, 2.8 + rng.f());
                let y = h - 2 + k % 2;
                c.branche(rng, [0, y, 0], [d[0], y + 2, d[1]], (1.9, 1.0));
            }
            c.boule(rng, [0, h + 1, 0], 2.2, 1.0);
        }
        w::EBENIER => c.boule(rng, [0, h - 1, 0], 2.2, 2.4),
        w::DRAGONNIER => {
            // Un parapluie retourne : des branches nues qui se divisent, une calotte plate et dense.
            let a0 = sens(rng);
            for k in 0..6 {
                let d = vers(a0 + k as f32 * 1.05, 2.6);
                c.branche(rng, [0, h - 1, 0], [d[0], h + 1, d[1]], (0.6, 0.6));
            }
            c.disque(rng, [0, h + 2, 0], 4, 0);
            c.disque(rng, [0, h + 3, 0], 2, 0);
        }
        w::OLIVIER => {
            // Un tronc court qui se fend, une tete ronde et grise.
            let a = sens(rng);
            for k in 0..2 {
                let d = vers(a + k as f32 * 3.1, 1.3);
                c.branche(rng, [0, h - 2, 0], [d[0], h, d[1]], (1.9, 1.4));
            }
            c.boule(rng, [0, h, 0], 1.8, 1.4);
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
                (w::EPICEA, 0) => (2, 3),
                (w::EPICEA, _) => (3, 4),
                (w::SAPIN_BLANC, 0) => (3, 3),
                (w::SAPIN_BLANC, _) => (h / 4, 4),
                (w::MELEZE, _) => (3, 3),
                (w::AROLE, _) => (1, 3),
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
                // Le meleze est clair : un etage sur deux seulement, on voit le ciel entre eux.
                if e == w::MELEZE && (h - y) % 2 == 1 && y < h - 2 {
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
    // Quelques fruits en bouton pendent deja sous le feuillage.
    if let Some(f) = fruit(e) {
        let sous: Vec<[i32; 3]> = c.arbre.leaves.iter().map(|p| [p[0], p[1] - 1, p[2]]).filter(|p| p[1] > 0 && !c.cases.contains_key(p) && at(*p) == Cell::Air).collect();
        for p in sous {
            if rng.range(0, 5) == 0 {
                let age = rng.range(0, 4) as u8;
                c.arbre.extra.push((p, f, age));
            }
        }
    }
    // La mousse d'un feuillage venu apres elle s'en va.
    let cases = std::mem::take(&mut c.cases);
    let mut arbre = c.arbre;
    arbre.extra.retain(|(p, _, _)| !cases.contains_key(p));
    Some(arbre)
}

/// Les trois geants (lot T6). Seul le coeur du tronc demande de la place : sur une pente, les buches du tour descendent
/// jusqu'a la terre, et celles qui butent dessus s'arretent.
fn construire_geant(kind: Forme, rng: &mut Rng, y0: i32, plafond: i32, at: &dyn Fn([i32; 3]) -> Cell) -> Option<Tree> {
    let e = parts(kind).0;
    let h = match e {
        w::SEQUOIA => 44 + rng.range(0, 17),
        w::SEQUOIA_COTIER => 60 + rng.range(0, 19),
        _ => 38 + rng.range(0, 15),
    };
    if y0 < 1 || y0 + h + 4 > plafond || (0..=h + 1).any(|y| matches!(at([0, y, 0]), Cell::Hard | Cell::Mud | Cell::Roots)) {
        return None;
    }
    let mut c = Chantier { at, cases: HashMap::new(), arbre: Tree { kind, height: h, ..Tree::default() } };
    // Le rayon du fut a chaque hauteur : le carre de l'ecart le plus grand qu'il couvre.
    let fut = |y: i32| -> i32 {
        let t = y as f32 / h as f32;
        match e {
            w::SEQUOIA => if y < 2 { 8 } else if t < 0.55 { 5 } else if t < 0.8 { 2 } else if t < 0.93 { 1 } else { 0 },
            w::SEQUOIA_COTIER => if y < 1 { 4 } else if t < 0.62 { 2 } else if t < 0.88 { 1 } else { 0 },
            _ => if t < 0.3 { 2 } else if t < 0.75 { 1 } else { 0 },
        }
    };
    let pied = fut(0);
    for (x, z) in (-2..=2).flat_map(|x: i32| (-2..=2).map(move |z: i32| (x, z))).filter(|(x, z)| x * x + z * z <= pied) {
        c.arbre.soil.push([x, -1, z]);
        for y in 1..=8 {
            if !c.buche([x, -y, z], 0) {
                break;
            }
        }
        for y in 0..h {
            if x * x + z * z > fut(y) {
                break;
            }
            c.buche([x, y, z], 0);
        }
    }
    // Le pied s'evase : des contreforts autour du fut.
    let loin = if e == w::SEQUOIA { 3 } else { 2 };
    for k in 0..12 {
        let a = k as f32 * std::f32::consts::TAU / 12.0;
        let (x, z) = ((a.cos() * loin as f32).round() as i32, (a.sin() * loin as f32).round() as i32);
        let haut = rng.range(0, if e == w::SEQUOIA { 6 } else { 4 });
        for y in (-8..haut).rev() {
            if !c.buche([x, y, z], 0) {
                break;
            }
        }
    }
    let vers = |a: f32, r: f32| [(a.cos() * r).round() as i32, (a.sin() * r).round() as i32];
    if e == w::SEQUOIA {
        // De grosses branches courtes, chacune sa touffe ronde, sur la moitie haute ; la cime est arrondie.
        let mut a = rng.f() * std::f32::consts::TAU;
        let mut y = h * 45 / 100;
        while y < h - 3 {
            let t = (y as f32 / h as f32 - 0.45) / 0.55;
            let d = vers(a, 5.0 - 2.6 * t);
            let monte = 1 + rng.range(0, 2);
            c.branche(rng, [0, y, 0], [d[0], y + monte, d[1]], (2.5 - 0.5 * t, 1.7));
            a += 2.399;
            y += if t < 0.3 { 2 } else { 1 };
        }
        c.boule(rng, [0, h, 0], 2.6, 2.4);
    } else {
        // Une fleche d'etages inegaux ; le sequoia cotier se serre, le Douglas s'etale et pend.
        let (nu, r) = if e == w::SEQUOIA_COTIER { (h * 42 / 100, 4.2f32) } else { (h * 30 / 100, 5.0) };
        let long = (h - nu) as f32;
        for y in nu..h {
            let t = (h - y) as f32 / long;
            let plein = r * t.powf(0.6) * (1.0 - 0.5 * (t - 0.8).max(0.0) / 0.2);
            let rr = match (h - y) % 3 {
                0 => plein,
                1 => plein - 1.0,
                _ => plein - 2.0,
            };
            c.disque(rng, [0, y, 0], (rr.round() as i32).max(1), 0);
        }
        c.disque(rng, [0, h, 0], 1, 0);
        c.feuille([0, h + 1, 0]);
        c.feuille([0, h + 2, 0]);
    }
    Some(c.arbre)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T6 : les geants ont leur taille, leur fut descend jusqu'au sol d'une pente, et rien ne deborde.
    #[test]
    fn les_geants_tiennent_sur_une_pente() {
        for (e, bas, haut, large) in [(w::SEQUOIA, 44, 60, 5), (w::SEQUOIA_COTIER, 60, 78, 3), (w::DOUGLAS, 38, 52, 3)] {
            let kind = ailleurs(e, 2);
            // Le sol monte d'un bloc sur deux vers l'est.
            let sol = |p: [i32; 3]| (p[0] as f32 * 0.5).floor() as i32 - 1;
            let at = |p: [i32; 3]| if p[1] <= sol(p) { Cell::Hard } else { Cell::Air };
            for g in 0..10 {
                let a = trees::build(kind, &mut Rng::new(g * 17 + 3), 130, 384, &at).unwrap();
                assert!((bas..=haut).contains(&a.height), "{} : {}", w::essence_name(e), a.height);
                let buches: std::collections::HashSet<[i32; 3]> = a.logs.iter().map(|l| l.0).collect();
                assert_eq!((-3..=3).filter(|x| buches.contains(&[*x, 6, 0])).count(), large);
                for p in buches.iter().filter(|p| p[1] < 4) {
                    let mut q = *p;
                    while buches.contains(&q) {
                        q[1] -= 1;
                    }
                    assert_eq!(q[1], sol(q), "{} : une buche en l'air en {p:?}", w::essence_name(e));
                }
                let r = trees::reach(kind);
                assert!(a.logs.iter().map(|l| l.0).chain(a.leaves.iter().copied()).all(|p| p[0].abs() <= r && p[2].abs() <= r));
            }
        }
    }

    /// T5 : chaque essence donne un arbre en plaine, tout son feuillage tient a un tronc (six cases au plus), et
    /// l'arbre reste dans sa portee.
    #[test]
    fn chaque_essence_a_son_arbre() {
        let at = |p: [i32; 3]| if p[1] < 0 { Cell::Hard } else { Cell::Air };
        for e in w::neuves() {
            for v in if geant(ailleurs(e, 2)) { 0..3 } else { 0..2 } {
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
