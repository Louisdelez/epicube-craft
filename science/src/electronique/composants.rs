//! Ce que la forme d'une piece a d'electronique : deux conducteurs de part et d'autre d'un isolant gardent des charges ; une couche
//! mince de silicium entre deux autres fait un transistor ; une grille sur son oxyde en fait un autre ; un filament dans une ampoule
//! vide, avec d'autres conducteurs, fait une lampe de radio. Tout se lit dans les cases, rien ne se declare.
use super::*;
use crate::analyse::{filets, Analyse, Jonction as Contact, Ou};
use crate::matieres::{matiere, Matiere, Nature};
use crate::plan::{milieu, place, rang, voisine, Forme, CASES, cube, pave, N};
use std::collections::BTreeMap;

/// Ce qui passe sur la peau d'un isolant, dans l'air de tous les jours (S) : dix milliards d'ohms.
const SURFACE: f64 = 1e-10;
/// Une charge que garde la piece entre deux de ses prises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Garde {
    pub a: usize,
    pub b: usize,
    pub farads: f64,
    /// Ce qui fuit a travers l'isolant (S), la tension qui le perce (V), et le morceau perce, s'il y en a un.
    pub fuite: f64,
    pub claque: f64,
    pub isolant: Option<usize>,
}

/// Un composant de la piece : ses bornes (des prises), et le morceau qu'il chauffe.
#[derive(Clone, Debug, PartialEq)]
pub struct Pose {
    pub genre: Genre,
    pub bornes: Vec<usize>,
    pub morceau: usize,
}

/// Ce qui pousse une membrane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moteur {
    /// Le courant d'une bobine (son rang) devant une tole de fer.
    Bobine(usize),
    /// Son propre courant, d'une prise a l'autre, dans le champ d'un aimant.
    Ruban([usize; 2]),
    /// Rien ne la pousse, mais elle serre des grains de charbon : leur resistance suit la voix. Leurs deux prises.
    Grains([usize; 2]),
}

/// Une feuille mince que le courant fait trembler devant un aimant ; une voix qui la fait trembler donne un courant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Membrane {
    pub moteur: Moteur,
    pub morceau: usize,
    /// Ce qui la pousse pour un ampere (N/A), son aire (m2), son epaisseur (m) et sa densite.
    pub force: f64,
    pub aire: f64,
    pub epais: f64,
    pub densite: f64,
    /// Ce que vaut sa raideur : le module d'Young sur 1 - nu2 (Pa).
    pub raide: f64,
}

/// L'air : sa densite (kg/m3), et la vitesse du son. Et le plus faible son qui s'entende (Pa).
const AIR: f64 = 1.2;
const SON: f64 = 343.0;
const SEUIL: f64 = 2e-5;

impl Membrane {
    /// Ce qu'il faut de force pour un metre par seconde (N s/m) : sa masse, sa raideur de plaque ronde tenue par son bord, et l'air
    /// des deux cotes. Puis ce que l'air en emporte d'un cote : le son.
    fn freine(&self, f: f64) -> (f64, f64) {
        use std::f64::consts::{PI, TAU};
        let (w, a) = (TAU * f, (self.aire / PI).sqrt());
        let raideur = 192.0 * self.raide * self.epais.powi(3) / 12.0 * self.aire / a.powi(4);
        let ka = w * a / SON;
        // Un piston rond dans un mur.
        let r = 0.5 * ka * ka / (1.0 + 0.5 * ka * ka);
        let x = 8.0 * ka / (3.0 * PI) / (1.0 + 4.0 / 3.0 * ka * ka);
        let air = AIR * SON * self.aire;
        let masse = w * 1.84 * self.densite * self.epais * self.aire + 2.0 * air * x;
        let ressort = masse - raideur / w;
        // Ce qui s'use dans la tole : un facteur de qualite de cinq.
        (ressort.hypot(2.0 * air * r + 0.2 * masse), air * r)
    }
    /// Le niveau du son a un metre (dB), pour ce courant efficace.
    pub fn son(&self, i: f64, f: f64) -> f64 {
        let (z, r) = self.freine(f);
        let watts = (self.force * i / z).powi(2) * r;
        let p = (watts * AIR * SON / (4.0 * std::f64::consts::PI)).sqrt();
        20.0 * (p / SEUIL).max(1e-9).log10()
    }
    /// La tension que donne un son de ce niveau (dB) contre elle.
    pub fn capte(&self, db: f64, f: f64) -> f64 {
        let p = SEUIL * 10f64.powf(db / 20.0);
        self.force * p * self.aire / self.freine(f).0
    }
    /// La part de leur resistance que des grains de charbon gagnent et perdent sous un son de ce niveau : un cinquieme par pascal.
    pub fn serre(&self, db: f64) -> f64 {
        if matches!(self.moteur, Moteur::Grains(_)) { (0.2 * SEUIL * 10f64.powf(db / 20.0)).min(0.6) } else { 0.0 }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Composants {
    pub gardes: Vec<Garde>,
    pub poses: Vec<Pose>,
    pub membranes: Vec<Membrane>,
    /// La part de chaque contact (dans l'ordre de `Analyse::contacts`) dont une couche mince fait un transistor : du cote P, puis N.
    pub partages: BTreeMap<usize, [f64; 2]>,
}

impl Composants {
    /// Y a-t-il de quoi demander les pas courts de l'electronique ? Quelques picofarads n'y suffisent pas.
    pub fn vifs(&self) -> bool {
        self.gardes.iter().any(|g| g.farads > 1e-10) || self.poses.iter().any(|p| !matches!(p.genre, Genre::Jonction(_)))
    }
}

fn semi(a: &Analyse, m: usize) -> Option<&'static Semi> {
    a.morceaux[m].corps.m().semi.as_ref()
}
/// Le morceau de cette case.
fn en(a: &Analyse, i: usize) -> Option<usize> {
    (a.cases[i] as usize).checked_sub(1)
}

/// Lit les composants d'une piece.
pub fn lire(a: &Analyse) -> Composants {
    let mut c = Composants::default();
    condensateurs(a, &mut c);
    bipolaires(a, &mut c);
    champs(a, &mut c);
    lampes(a, &mut c);
    membranes(a, &mut c);
    c
}

/// Le champ des aimants de la piece (T), case par case.
fn aimants(a: &Analyse, p: crate::geometrie::V3) -> crate::geometrie::V3 {
    use crate::geometrie::*;
    let mut b = [0.0; 3];
    for m in a.morceaux.iter().filter(|m| m.corps.forme == Forme::Aimant && m.corps.m().remanence > 0.0) {
        let u = FACES[m.corps.axe as usize % 6].map(|x| x as f64);
        let k = m.corps.m().remanence * cube().powi(3) / (4.0 * std::f64::consts::PI);
        for c in &m.cases {
            let v = moins(p, milieu(*c as usize));
            let r2 = scalaire(v, v).max(cube() * cube());
            b = plus(b, fois(moins(fois(v, 3.0 * scalaire(u, v) / r2), u), k / (r2 * r2.sqrt())));
        }
    }
    b
}

/// Une feuille mince devant un aimant. De fer, une bobine la pousse : la force vient du champ de l'un fois celui de l'autre, tant que
/// la tole porte ce flux ; si mince qu'elle sature, elle n'est plus qu'une lame aimantee dans la pente du champ de la bobine. D'un
/// autre metal, son propre courant la pousse (Laplace).
fn membranes(a: &Analyse, c: &mut Composants) {
    use crate::geometrie::*;
    for (k, m) in a.morceaux.iter().enumerate().filter(|m| m.1.corps.m().mot == "charbon_grains") {
        let [p, q] = m.prises[..] else { continue };
        // La lame mince qui les presse, et que l'air pousse.
        let lame = a.contacts.iter().filter_map(|x| [(x.a, x.b), (x.b, x.a)].into_iter().find(|c| a.prises[c.0].morceau == k).map(|c| a.prises[c.1].morceau)).find(|l| a.morceaux[*l].corps.mince());
        if let Some(l) = lame {
            let l = &a.morceaux[l];
            c.membranes.push(Membrane { moteur: Moteur::Grains([p, q]), morceau: k, force: 0.0, aire: l.cases.len() as f64 * cube() * cube(), epais: l.corps.d(), densite: l.corps.m().densite, raide: 0.0 });
        }
    }
    if a.dipoles.is_empty() {
        return;
    }
    for (k, m) in a.morceaux.iter().enumerate() {
        let (Some(n), true) = (m.normale, m.corps.d() < 3e-3 * pave() && m.cases.len() >= 4 && m.corps.m().nature == Nature::Metal) else { continue };
        let n = n as usize;
        let mut pose = |moteur, force: f64, raide| {
            if force > 1e-3 * pave() {
                c.membranes.push(Membrane { moteur, morceau: k, force, aire: m.cases.len() as f64 * cube() * cube(), epais: m.corps.d(), densite: m.corps.m().densite, raide });
            }
        };
        let champs: Vec<(V3, V3)> = m.cases.iter().map(|i| (milieu(*i as usize), aimants(a, milieu(*i as usize)))).collect();
        if m.corps.m().mu < 1.5 {
            if let [p, q] = m.prises[..] {
                let force = filets(a, k).iter().zip(&champs).map(|(i, (_, b))| vectoriel(*i, *b)[n] * cube()).sum::<f64>().abs();
                pose(Moteur::Ruban([p, q]), force, 0.0);
            }
            continue;
        }
        for (b, bob) in a.bobines.iter().enumerate() {
            let (libre, sature) = champs.iter().map(|(p, aimant)| {
                let vers = |s: f64| crate::analyse::champ(&bob.bouts, plus(*p, fois(axe(n), s * cube())))[n] * bob.noyau;
                let pente = (vers(0.5) - vers(-0.5)) / cube() * aimant[n].signum();
                (cube() * cube() * aimant[n] * vers(0.0) / crate::unites::MU0, cube() * cube() * m.corps.d() * m.corps.m().saturation / crate::unites::MU0 * pente)
            }).fold((0.0, 0.0), |a: (f64, f64), x| (a.0 + x.0, a.1 + x.1));
            let (libre, sature) = (libre.abs(), sature.abs());
            // Le fer : son module d'Young sur 1 - nu2.
            pose(Moteur::Bobine(b), libre * sature / (libre + sature).max(1e-30), 2.1e11 / 0.91);
        }
    }
}

/// Ce que deux conducteurs gardent de part et d'autre d'un isolant : en ligne droite, d'une case a la prochaine qui conduit.
fn condensateurs(a: &Analyse, c: &mut Composants) {
    let conduit = |i: usize| en(a, i).filter(|m| a.morceaux[*m].conduit() && a.morceaux[*m].corps.m().nature != Nature::Electrolyte && !a.morceaux[*m].bobine());
    // Entre deux morceaux : (farads, siemens, la tension la plus basse qui perce, l'isolant).
    let mut l: BTreeMap<(usize, usize), (f64, f64, f64, Option<usize>)> = BTreeMap::new();
    let mut lames: BTreeMap<(usize, usize, usize), (f64, f64)> = BTreeMap::new();
    for i in 0..CASES {
        let Some(m) = conduit(i) else { continue };
        for axe in 0..3 {
            let f = 2 * axe;
            let (mut j, mut epais, mut fuite, mut claque, mut vu, mut lame) = (voisine(i, f), 0.0, 0.0, 0.0, None, None);
            while let Some(k) = j {
                // Un bain ou un bobinage arrete le champ, et ne se compte pas ; une plaquette gravee ne passe que par ses broches.
                if en(a, k).is_some_and(|m| a.morceaux[m].conduit() || a.morceaux[m].corps.forme == Forme::Grave) {
                    break;
                }
                let x: &Matiere = a.plan.corps_de(k).map_or(matiere(0), |c| c.m());
                let seul = |k: Option<usize>| k.is_some_and(|k| conduit(k).is_some());
                let corps = a.plan.corps_de(k).filter(|c| c.mince() && seul(voisine(k, f)) && seul(voisine(k, f ^ 1)));
                let d = corps.map_or(cube(), |c| c.d());
                epais += d / x.epsilon;
                fuite += d * x.resistivite;
                // Le champ se partage comme les permittivites : le plus faible cede d'abord.
                claque = if vu.is_none() { x.claquage * x.epsilon } else { f64::min(claque, x.claquage * x.epsilon) };
                vu = vu.or(en(a, k));
                if corps.is_some() && x.mot == "lame_d_air" {
                    lame = Some((en(a, k).unwrap(), d));
                }
                j = voisine(k, f);
            }
            let (Some(k), true) = (j, epais > 0.0) else { continue };
            let Some(n) = conduit(k) else { continue };
            if n == m {
                continue;
            }
            let aire = a.morceaux[m].corps.de_face().min(a.morceaux[n].corps.de_face());
            let cle = (m.min(n), m.max(n));
            if let Some((q, d)) = lame {
                let e = lames.entry((cle.0, cle.1, q)).or_insert((d, 0.0));
                e.0 = e.0.min(d);
                e.1 += aire;
                continue;
            }
            // Une grille sur du silicium se compte avec son canal.
            if [m, n].iter().any(|x| semi(a, *x).is_some_and(|s| !s.fort())) && epais < 1e-4 {
                continue;
            }
            let e = l.entry(cle).or_insert((0.0, 0.0, f64::INFINITY, None));
            e.0 += EPS0 * aire / epais;
            e.1 += aire / fuite;
            if claque * epais < e.2 {
                (e.2, e.3) = (claque * epais, vu);
            }
        }
    }
    for ((m, n), (farads, fuite, claque, isolant)) in l {
        if let (Some(x), Some(y)) = (a.prise(m, None), a.prise(n, None)) {
            c.gardes.push(Garde { a: x, b: y, farads, fuite: fuite + SURFACE, claque, isolant });
        }
    }
    for ((m, n, q), (d, aire)) in lames {
        if let (Some(x), Some(y)) = (a.prise(m, None), a.prise(n, None)) {
            c.poses.push(Pose { genre: Genre::Eclateur(Eclateur::air(d, aire, 101_325.0)), bornes: vec![x, y], morceau: q });
        }
    }
}

/// La prise du morceau `m` contre le morceau `n`.
fn contre(a: &Analyse, m: usize, n: usize) -> Option<usize> {
    a.morceaux[m].prises.iter().copied().find(|p| a.prises[*p].ou == Ou::Contre(n as u16))
}

/// Une base mince entre deux zones de l'autre type.
fn bipolaires(a: &Analyse, c: &mut Composants) {
    // (un bout, la base, l'autre bout) : l'aire, et l'aire sur l'epaisseur.
    let mut l: BTreeMap<(usize, usize, usize), (f64, f64)> = BTreeMap::new();
    for i in 0..CASES {
        let Some((b, s)) = en(a, i).and_then(|b| Some((b, semi(a, b)?))) else { continue };
        for axe in 0..3 {
            let dans = |k: Option<usize>| k.is_some_and(|k| en(a, k) == Some(b));
            if dans(voisine(i, 2 * axe + 1)) {
                continue;
            }
            let (mut n, mut k) = (1, i);
            while dans(voisine(k, 2 * axe)) {
                k = voisine(k, 2 * axe).unwrap();
                n += 1;
            }
            let bout = |k: Option<usize>| en(a, k?).filter(|m| semi(a, *m).is_some_and(|x| x.n != s.n));
            let (Some(x), Some(y)) = (bout(voisine(i, 2 * axe + 1)), bout(voisine(k, 2 * axe))) else { continue };
            let corps = &a.morceaux[b].corps;
            let large = n as f64 * if corps.mince() { corps.d() } else { cube() };
            if x == y || large > 6.0 * s.portee() {
                continue;
            }
            let aire = a.morceaux[x].corps.de_face().min(a.morceaux[y].corps.de_face()).min(corps.de_face());
            let e = l.entry((x.min(y), b, x.max(y))).or_default();
            e.0 += aire;
            e.1 += aire / large;
        }
    }
    let mut pris: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for ((x, b, y), (aire, sur)) in l {
        let (base, bx, by) = (*semi(a, b).unwrap(), semi(a, x).unwrap(), semi(a, y).unwrap());
        let (Some(pc), Some(pb), Some(pe)) = (contre(a, x, b), contre(a, b, x), contre(a, y, b)) else { continue };
        *pris.entry((b, x)).or_default() += aire;
        *pris.entry((b, y)).or_default() += aire;
        let g = Bipolaire { sens: if base.n { -1.0 } else { 1.0 }, aire, large: aire / sur, base, bouts: [bx.dopage, by.dopage] };
        c.poses.push(Pose { genre: Genre::Bipolaire(g), bornes: vec![pc, pb, pe], morceau: if bx.dopage < by.dopage { x } else { y } });
    }
    for (k, t) in a.contacts.iter().enumerate() {
        if let Contact::Diode { aire } = t.genre {
            let (p, n) = (a.prises[t.a].morceau, a.prises[t.b].morceau);
            let part = |b: usize, x: usize| pris.get(&(b, x)).map_or(0.0, |s| (s / aire).min(1.0));
            let q = [part(p, n), part(n, p)];
            if q != [0.0; 2] {
                c.partages.insert(k, q);
            }
        }
    }
}

/// Une grille sur un isolant mince, au-dessus de silicium peu dope que touchent deux zones de l'autre type.
fn champs(a: &Analyse, c: &mut Composants) {
    // Par grille, corps et cote : les cases couvertes, et la capacite de l'isolant (F/m2).
    type Couvert = BTreeMap<(usize, usize), BTreeMap<(usize, usize), f64>>;
    let mut l: Couvert = BTreeMap::new();
    for i in 0..CASES {
        let Some(b) = en(a, i).filter(|b| semi(a, *b).is_some_and(|s| !s.fort())) else { continue };
        for f in 0..6 {
            let Some(o) = voisine(i, f) else { continue };
            let Some(corps) = a.plan.corps_de(o).filter(|x| x.mince() && !x.m().conduit() && x.m().nature == Nature::Isolant && x.m().mot != "lame_d_air") else { continue };
            let Some(g) = voisine(o, f).and_then(|g| en(a, g)).filter(|g| a.morceaux[*g].conduit() && *g != b) else { continue };
            l.entry((g, b)).or_default().insert((i, f), corps.m().epsilon * EPS0 / corps.d());
        }
    }
    for ((g, b), cases) in l {
        let s = *semi(a, b).unwrap();
        let cote = |i: usize, f: usize| (0..6).filter(move |k| k / 2 != f / 2).filter_map(move |k| voisine(i, k));
        // Les zones qui touchent le bord du canal.
        let mut zones: Vec<usize> = cases.keys().flat_map(|(i, f)| cote(*i, *f)).filter_map(|j| en(a, j)).filter(|m| semi(a, *m).is_some_and(|x| x.n != s.n)).collect();
        zones.sort();
        zones.dedup();
        let cox = cases.values().sum::<f64>() / cases.len() as f64;
        for (k, d) in zones.iter().enumerate() {
            for q in &zones[..k] {
                let forme = canal(a, &cases, *d, *q);
                let (Some(pd), Some(ps), Some(pg), Some(pb)) = (contre(a, *d, b), contre(a, *q, b), a.prise(g, None), a.prise(b, None)) else { continue };
                if forme < 1e-6 {
                    continue;
                }
                let x = Champ { sens: if s.n { -1.0 } else { 1.0 }, corps: s, cox, sortie: a.morceaux[g].corps.m().sortie, aire: cases.len() as f64 * cube() * cube(), forme };
                c.poses.push(Pose { genre: Genre::Champ(x), bornes: vec![pd, pg, ps, pb], morceau: b });
            }
        }
    }
}

/// La largeur du canal sur sa longueur, d'une zone a l'autre : ce que laisserait passer une feuille d'un siemens par carre.
fn canal(a: &Analyse, cases: &BTreeMap<(usize, usize), f64>, d: usize, s: usize) -> f64 {
    let cles: Vec<(usize, usize)> = cases.keys().copied().collect();
    let rang_de = |c: (usize, usize)| cles.binary_search(&c).ok();
    let mut voisins: Vec<Vec<usize>> = Vec::new();
    let (mut diag, mut bord) = (Vec::new(), Vec::new());
    for (i, f) in &cles {
        let (mut l, mut g, mut b) = (Vec::new(), 0.0, 0.0);
        for k in (0..6).filter(|k| k / 2 != f / 2) {
            let Some(j) = voisine(*i, k) else { continue };
            if let Some(r) = rang_de((j, *f)) {
                l.push(r);
                g += 1.0;
            } else if let Some(m) = en(a, j).filter(|m| *m == d || *m == s) {
                g += 2.0;
                if m == d { b += 2.0 }
            }
        }
        voisins.push(l);
        diag.push(g);
        bord.push(b);
    }
    // Gauss et Seidel suffisent a deux cent cinquante cases.
    let mut x = vec![0.5; cles.len()];
    for _ in 0..4000 {
        let mut ecart = 0.0f64;
        for k in 0..x.len() {
            if diag[k] == 0.0 {
                continue;
            }
            let v = (bord[k] + voisins[k].iter().map(|j| x[*j]).sum::<f64>()) / diag[k];
            ecart = ecart.max((v - x[k]).abs());
            x[k] += 1.6 * (v - x[k]);
        }
        if ecart < 1e-9 {
            break;
        }
    }
    bord.iter().zip(&x).map(|(b, x)| b * (1.0 - x)).sum()
}

/// Une ampoule vide, un filament, d'autres conducteurs : ce que chacun d'eux fait aux electrons du filament.
fn lampes(a: &Analyse, c: &mut Composants) {
    let mut vus = vec![false; CASES];
    for depart in &a.pompe {
        if vus[*depart as usize] {
            continue;
        }
        // Le creux, et ce qui y affleure : un fil laisse le vide passer autour de lui.
        let fil = |i: usize| en(a, i).filter(|m| a.morceaux[*m].corps.forme == Forme::Fil && a.morceaux[*m].conduit());
        let (mut lot, mut k) = (vec![*depart as usize], 0);
        vus[*depart as usize] = true;
        let mut bords: Vec<(usize, usize, usize)> = Vec::new();
        while k < lot.len() {
            let i = lot[k];
            k += 1;
            for f in 0..6 {
                let Some(j) = voisine(i, f) else { continue };
                if a.pompe(j) || fil(j).is_some() {
                    if !std::mem::replace(&mut vus[j], true) {
                        lot.push(j);
                    }
                } else if let Some(m) = en(a, j).filter(|m| a.morceaux[*m].conduit()) {
                    bords.push((i, f, m));
                }
            }
        }
        lot.sort();
        let mut electrodes: Vec<usize> = bords.iter().map(|b| b.2).chain(lot.iter().filter_map(|i| fil(*i))).collect();
        electrodes.sort();
        electrodes.dedup();
        // Ce que des contacts relient ne fait qu'une electrode.
        let mut groupe: BTreeMap<usize, usize> = electrodes.iter().map(|m| (*m, *m)).collect();
        for t in a.contacts.iter().filter(|t| t.genre == Contact::Franche) {
            let (x, y) = (a.prises[t.a].morceau, a.prises[t.b].morceau);
            if let (Some(gx), Some(gy)) = (groupe.get(&x).copied(), groupe.get(&y).copied()) {
                groupe.values_mut().filter(|g| **g == gx.max(gy)).for_each(|g| *g = gx.min(gy));
            }
        }
        for k in electrodes.iter().copied() {
            let m = &a.morceaux[k];
            if m.corps.forme != Forme::Fil || m.corps.d() > 2e-3 * pave() || m.corps.m().fusion < 1900.0 || m.prises.len() < 2 {
                continue;
            }
            let mut autres: Vec<usize> = groupe.values().copied().filter(|g| *g != groupe[&k]).collect();
            autres.sort();
            autres.dedup();
            if autres.is_empty() {
                continue;
            }
            if let Some(l) = lampe(a, &lot, &bords, &groupe, k, &autres) {
                let bouts = [m.prises[0], m.prises[1]];
                let bornes = bouts.into_iter().chain(autres.iter().map(|g| a.morceaux[*g].prises[0])).collect();
                let plaque = l.arrete.iter().enumerate().max_by(|x, y| x.1.total_cmp(y.1)).map_or(k, |x| autres[x.0]);
                c.poses.push(Pose { genre: Genre::Lampe(l), bornes, morceau: plaque });
            }
        }
    }
}

/// Le champ dans le vide autour du filament `k`, chaque autre electrode tenue a un volt a son tour (equation de Laplace).
fn lampe(a: &Analyse, lot: &[usize], bords: &[(usize, usize, usize)], groupe: &BTreeMap<usize, usize>, k: usize, autres: &[usize]) -> Option<Lampe> {
    let rang_de = |i: usize| lot.binary_search(&i).ok();
    let n = lot.len();
    let voisins: Vec<Vec<usize>> = lot.iter().map(|i| (0..6).filter_map(|f| voisine(*i, f)).filter_map(rang_de).collect()).collect();
    // Un fil au milieu d'une case se voit de ses voisines comme un puits rond (Peaceman).
    let mut tenus: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
    for (i, _, m) in bords {
        tenus[rang_de(*i)?].push((groupe[m], 2.0));
    }
    for (r, i) in lot.iter().enumerate() {
        if let Some(m) = en(a, *i) {
            let rayon = 0.5 * a.morceaux[m].corps.d();
            tenus[r].push((groupe[&m], std::f64::consts::TAU / (0.208 * cube() / rayon).max(1.2).ln()));
        }
    }
    let diag: Vec<f64> = (0..n).map(|r| voisins[r].len() as f64 + tenus[r].iter().map(|t| t.1).sum::<f64>()).collect();
    let cathode = groupe[&k];
    let (mut influence, mut arrete) = (Vec::new(), Vec::new());
    for g in autres {
        let mut x = vec![0.0; n];
        let b: Vec<f64> = (0..n).map(|r| tenus[r].iter().filter(|t| t.0 == *g).map(|t| t.1).sum()).collect();
        for _ in 0..600 {
            let mut ecart = 0.0f64;
            for r in 0..n {
                let v = (b[r] + voisins[r].iter().map(|j| x[*j]).sum::<f64>()) / diag[r];
                ecart = ecart.max((v - x[r]).abs());
                x[r] += 1.7 * (v - x[r]);
            }
            if ecart < 1e-7 {
                break;
            }
        }
        influence.push((0..n).map(|r| tenus[r].iter().filter(|t| t.0 == cathode).map(|t| t.1).sum::<f64>() * x[r]).sum::<f64>() * EPS0 * cube());
    }
    // Ce que voient les electrons en partant de chaque case du filament, dans trente-deux directions.
    let m = &a.morceaux[k];
    let grille = |g: usize| groupe.iter().filter(|x| *x.1 == g).all(|x| a.morceaux[*x.0].corps.forme == Forme::Fil);
    let long = m.cases.len() as f64 * cube();
    let axe = (0..3).max_by_key(|x| {
        let l: Vec<usize> = m.cases.iter().map(|c| place(*c as usize)[*x]).collect();
        l.iter().max().unwrap() - l.iter().min().unwrap()
    })?;
    let mut touche = vec![0.0; autres.len()];
    let mut perveance = 0.0;
    for c in &m.cases {
        let p = milieu(*c as usize);
        // La grille la plus proche commande : l'espace qui la separe du filament porte la charge.
        let pres = autres.iter().filter(|g| grille(**g)).flat_map(|g| groupe.iter().filter(move |x| x.1 == g)).flat_map(|x| a.morceaux[*x.0].cases.iter()).map(|q| crate::geometrie::norme(crate::geometrie::moins(milieu(*q as usize), p))).fold(f64::INFINITY, f64::min);
        for d in 0..32 {
            let angle = (d as f64 + 0.5) / 32.0 * std::f64::consts::TAU;
            let mut u = [0.0; 3];
            (u[(axe + 1) % 3], u[(axe + 2) % 3]) = (angle.cos(), angle.sin());
            let (mut r, mut vu) = (0.5 * cube(), None);
            while r < 1.0 && vu.is_none() {
                r += 0.1 * cube();
                let q = std::array::from_fn::<f64, 3, _>(|x| (p[x] + u[x] * r + 0.5) * N as f64);
                if q.iter().any(|x| *x < 0.0 || *x >= N as f64) {
                    break;
                }
                let i = rang(q.map(|x| x as usize));
                match en(a, i).and_then(|m| groupe.get(&m).map(|g| (m, *g))) {
                    Some((m, g)) if g != cathode => {
                        // Un fil n'arrete que ce qui le heurte.
                        let l = &a.morceaux[m].corps;
                        if l.forme == Forme::Fil {
                            if let Some(t) = autres.iter().position(|x| *x == g) {
                                touche[t] += 0.1 * l.d() / cube();
                            }
                        } else {
                            vu = Some(g);
                        }
                    }
                    None if !a.pompe(i) && fil_de(a, i, k).is_none() => break,
                    _ => {}
                }
            }
            if let Some(t) = vu.and_then(|g| autres.iter().position(|x| *x == g)) {
                touche[t] += 1.0;
                perveance += 2.33e-6 * cube() / 32.0 * std::f64::consts::TAU / r.min(pres);
            }
        }
    }
    let somme: f64 = influence.iter().sum();
    let vus: f64 = touche.iter().sum();
    if somme <= 0.0 || vus <= 0.0 || perveance <= 0.0 {
        return None;
    }
    arrete.extend(touche.iter().map(|t| t / vus));
    Some(Lampe { aire: std::f64::consts::PI * m.corps.d() * long, sortie: m.corps.m().sortie, perveance, capas: influence.clone(), influence: influence.iter().map(|x| x / somme).collect(), arrete })
}
fn fil_de(a: &Analyse, i: usize, k: usize) -> Option<usize> {
    en(a, i).filter(|m| *m == k)
}

/// Ce qu'un appareil de mesure dirait d'une piece : pour l'atelier. Rien n'en depend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trait {
    /// Farads, et la tension qu'il tient (V).
    Condensateur { farads: f64, volts: f64 },
    /// Henrys et tours.
    Bobinage { henrys: f64, tours: f64 },
    /// La tension ou il laisse passer un milliampere, et celle qui le force a l'envers (V).
    Redresseur { seuil: f64, claque: f64 },
    /// Un NPN ou un PNP, et ce que le collecteur donne pour un ampere de base.
    Transistor { npn: bool, gain: f64 },
    /// Un canal d'electrons ou de trous, et la tension de grille qui l'ouvre (V).
    Grille { n: bool, seuil: f64 },
    /// Les electrodes d'une lampe a vide, son filament a part.
    Lampe { electrodes: usize },
    /// La tension d'une etincelle (V).
    Eclateur { volts: f64 },
    /// Le son a un metre pour dix milliamperes (dB).
    Membrane { db: f64 },
    Grains,
}

impl Composants {
    /// Ce qu'on en mesurerait, le plus parlant d'abord.
    pub fn traits(&self, a: &Analyse) -> Vec<Trait> {
        let mut l = Vec::new();
        // Les redresseurs que font ses contacts, de morceau a morceau.
        let m = |p: usize| a.prises[p].morceau;
        let semi = |p: usize| a.morceaux[m(p)].corps.m().semi.as_ref();
        let jonctions: Vec<([usize; 2], Jonction)> = a.contacts.iter().enumerate().filter_map(|(n, c)| {
            let (Contact::Diode { aire } | Contact::Barriere { aire }) = c.genre else { return None };
            Some(([m(c.a), m(c.b)], Jonction::entre(semi(c.a), semi(c.b), aire, self.partages.get(&n).copied().unwrap_or([0.0; 2]))))
        }).collect();
        // Tout ce qui passe entre ces trois morceaux, sous ces tensions : le courant qui entre par le rang `par`.
        let entre = |prises: &[usize], v: &[f64], par: usize| -> f64 {
            let mut s = 0.0;
            for (b, j) in &jonctions {
                if let [Some(x), Some(y)] = b.map(|b| prises.iter().position(|q| *q == b)) {
                    let i = j.courant(v[x] - v[y], 300.0).0;
                    s += if x == par { i } else if y == par { -i } else { 0.0 };
                }
            }
            for p in &self.poses {
                let places: Vec<usize> = p.bornes.iter().filter_map(|b| prises.iter().position(|q| *q == m(*b))).collect();
                if places.len() != p.bornes.len() || !matches!(p.genre, Genre::Bipolaire(_)) {
                    continue;
                }
                let u: Vec<f64> = places.iter().map(|k| v[*k]).collect();
                let (mut i, mut j) = ([0.0; BORNES], [0.0; BORNES * BORNES]);
                p.genre.courants(&u, 300.0, &mut i, &mut j);
                s += places.iter().zip(i).filter(|x| *x.0 == par).map(|x| x.1).sum::<f64>();
            }
            s
        };
        // La tension ou ce courant est atteint (A).
        let monte = |i: f64, f: &dyn Fn(f64) -> f64| {
            let (mut bas, mut haut) = (0.0, 3.0);
            for _ in 0..50 {
                let m = 0.5 * (bas + haut);
                if f(m) > i { haut = m } else { bas = m }
            }
            bas
        };
        let mut pris: Vec<usize> = Vec::new();
        for p in &self.poses {
            let b: Vec<usize> = p.bornes.iter().map(|b| m(*b)).collect();
            match &p.genre {
                Genre::Bipolaire(x) => {
                    // Un bout ou l'autre fait l'emetteur : le meilleur sens.
                    let gain = [[b[0], b[1], b[2]], [b[2], b[1], b[0]]].iter().map(|q| {
                        let u = |v: f64| [x.sens * 5.0, x.sens * v, 0.0];
                        // Un milliampere ; une grande piece de puissance, davantage.
                        let v = monte((1e3 * x.aire).clamp(1e-3, 1.0), &|v| x.sens * entre(q, &u(v), 0));
                        x.sens * entre(q, &u(v), 0) / (x.sens * entre(q, &u(v), 1)).max(1e-15)
                    }).fold(0.0, f64::max);
                    // Une base trop epaisse ne fait que deux jonctions.
                    if gain > 0.5 {
                        l.push(Trait::Transistor { npn: x.sens > 0.0, gain });
                        pris.extend(b);
                    }
                }
                Genre::Champ(x) => {
                    l.push(Trait::Grille { n: x.sens > 0.0, seuil: x.sens * x.seuil(300.0).0 });
                    pris.extend(b);
                }
                Genre::Lampe(x) => l.push(Trait::Lampe { electrodes: x.influence.len() }),
                Genre::Eclateur(x) => l.push(Trait::Eclateur { volts: x.amorce }),
                Genre::Jonction(_) => {}
            }
        }
        for (_, x) in jonctions.iter().filter(|x| !x.0.iter().any(|b| pris.contains(b))) {
            l.push(Trait::Redresseur { seuil: monte(1e-3, &|v| x.courant(v, 300.0).0), claque: x.claque });
        }
        for m in &self.membranes {
            l.push(match m.moteur {
                Moteur::Grains(_) => Trait::Grains,
                _ => Trait::Membrane { db: m.son(10e-3, ondes::TON) },
            });
        }
        l.extend(a.bobines.iter().map(|b| Trait::Bobinage { henrys: b.inductance * b.noyau, tours: b.tours }));
        // Les charges entre deux memes conducteurs s'ajoutent.
        let mut g: BTreeMap<(usize, usize), (f64, f64)> = BTreeMap::new();
        for x in self.gardes.iter().filter(|_| pris.is_empty()) {
            let [a, b] = [m(x.a), m(x.b)];
            let e = g.entry((a.min(b), a.max(b))).or_insert((0.0, f64::INFINITY));
            *e = (e.0 + x.farads, e.1.min(x.claque));
        }
        let mut g: Vec<(f64, f64)> = g.into_values().filter(|x| x.0 > 2e-11).collect();
        g.sort_by(|a, b| b.0.total_cmp(&a.0));
        l.extend(g.into_iter().map(|(farads, volts)| Trait::Condensateur { farads, volts }));
        l.dedup();
        l
    }
}
