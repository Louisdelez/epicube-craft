//! Ce que l'air et l'eau font a ce qui bouge dedans.
//!
//! - Ce qui est mince et que le courant longe des deux cotes porte : une aile, une voile, une derive, un gouvernail. On y tend un
//!   filet de tourbillons (Prandtl, Weissinger) : chaque maille a le sien, et tous ensemble empechent le fluide de traverser la
//!   surface. La portance, la trainee qu'elle coute, le souffle d'une aile sur la suivante en sortent, quel que soit le sens du
//!   vent. Trop penchee, elle decroche.
//! - Ce qui tourne avec des pales penchees est une helice ou un moulin : chaque anneau pousse le fluide qui le traverse, et le
//!   fluide pousse chaque bout de pale (Froude, Glauert).
//! - Le reste recoit la pression du fluide sur ses faces d'avant, la succion du sillage derriere, et le frottement.
use super::corps::*;
use super::{cases, Mouvement};
use crate::geometrie::*;
use crate::machine::Machine;
use crate::grille::Grille;
use crate::plan::{cube, pave, pave3, N};
use std::collections::{BTreeMap, HashMap};
use std::f64::consts::{PI, TAU};

/// Les mailles qu'un engin peut avoir.
const MAILLES: usize = 170;

/// Les facettes qu'il peut avoir, a peu pres.
const FACETTES: usize = 420;

/// Le fluide ou baigne une partie de l'engin : sa vitesse (axes du chassis), sa densite, sa viscosite cinematique.
#[derive(Clone, Copy, Debug, Default)]
pub struct Courant {
    pub v: V3,
    pub rho: f64,
    pub nu: f64,
}

/// Ce que montre un engin a l'air ou a l'eau, et ce qu'il en recoit.
#[derive(Default)]
pub struct Flot {
    pub grille: Grille,
    pub panneaux: Vec<Panneau>,
    pub facettes: Vec<Facette>,
    pub helices: Vec<Helice>,
    /// Sa taille, le long de chaque axe (m) : le frottement s'use sur toute une longueur.
    taille: V3,
    /// De chaque groupe : le couple dont le fluide retient sa rotation (N m par rad/s). Une pelle legere dans l'eau s'y affole si
    /// l'on n'en tient pas compte dans le pas meme.
    pub freins: Vec<f64>,
    air: Filet,
    eau: Filet,
    /// Les panneaux qui sont dans l'eau. Un remous de trois centimetres ne les en sort pas : sans quoi le filet se retendrait sans fin.
    noyes: Vec<bool>,
    /// Les blocs d'une toile qui n'est pas toute gonflee, et la part de leur prise au vent.
    pub prise: BTreeMap<usize, f64>,
}
/// Le creux que prend une toile tendue sur ses bords, sur sa corde : on la coupe trois pour cent plus ample que son cadre.
pub const CREUX: f64 = 0.10;

/// Un carreau d'une surface mince : ses coins, dans la grille, a droite l'un de l'autre autour de sa normale.
#[derive(Clone, Debug)]
pub struct Panneau {
    pub membre: usize,
    pub element: usize,
    pub coins: [V3; 4],
    pub normale: V3,
    pub milieu: V3,
    pub aire: f64,
    pub epais: f64,
    /// De la toile : elle se creuse du cote ou le vent la pousse.
    pub souple: bool,
    /// La surface dont il est, et ses voisins par chaque bord (u-, u+ ... dans l'ordre des coins : 0-1, 1-2, 2-3, 3-0).
    pub nappe: usize,
    voisins: [Option<usize>; 4],
}

/// Un morceau de surface d'un corps plein : son milieu (dans la grille), son aire tournee vers dehors.
#[derive(Clone, Debug)]
pub struct Facette {
    pub membre: usize,
    pub element: usize,
    pub ou: V3,
    pub aire: V3,
    /// L'aire que le fluide frotte, plus grande des qu'elle est courbe.
    pub peau: f64,
    /// Ce qu'elle s'etend de son milieu, le long de chaque axe.
    pub demi: V3,
    pub panneau: Option<usize>,
}

/// Des pales : par anneau, le rayon, sa largeur, puis de chaque pale la corde, le calage et la cambrure.
#[derive(Clone, Debug)]
pub struct Helice {
    pub membre: usize,
    pub element: usize,
    pub centre: V3,
    pub axe: V3,
    pub rayon: f64,
    pub anneaux: Vec<Anneau>,
    /// Ce qu'elle a pousse, et freine, au dernier pas.
    pub poussee: f64,
    pub couple: f64,
}
#[derive(Clone, Debug)]
pub struct Anneau {
    pub r: f64,
    pub dr: f64,
    /// (corde, calage depuis le plan du disque, cambrure, epaisseur)
    pub pales: Vec<[f64; 4]>,
    souffle: f64,
}

/// Le filet de tourbillons des surfaces qui baignent dans un meme fluide.
#[derive(Default)]
struct Filet {
    actifs: Vec<usize>,
    abrites: Vec<usize>,
    vers: V3,
    angles: Vec<f64>,
    /// Decoupe en deux triangles, ligne par ligne.
    lu: Vec<f64>,
    ordre: Vec<usize>,
    milieux: Vec<V3>,
    normales: Vec<V3>,
    /// Les bords que le fluide pousse : le carreau, celui d'en face, leur milieu et leur longueur.
    bords: Vec<(usize, Option<usize>, V3, V3)>,
    souffles: Vec<V3>,
    /// De chaque carreau, sa bande le long du vent ; de chaque bande, sa corde, sa cambrure, son epaisseur, et son dernier carreau.
    bande: Vec<usize>,
    bandes: Vec<Bande>,
    pub gamma: Vec<f64>,
    vu: bool,
    /// Depuis quand il est tendu (s) : un petit ecart attend un vingtieme de seconde.
    age: f64,
}
#[derive(Clone, Default, Debug)]
struct Bande {
    corde: f64,
    cambre: f64,
    epais: f64,
    fin: Vec<usize>,
}

/// Un effort qui freine ne peut pas renvoyer en arriere : `x`, ce qu'il ferait perdre en un pas, sur ce qu'il y a a perdre.
fn retenue(x: f64) -> f64 {
    if x < 0.5 { 1.0 } else { 1.0 / (0.5 + x) }
}

/// Le frottement d'une surface lisse, de cette longueur (la courbe de l'ITTC, 1957) ; tout petit, le courant reste en lames.
pub fn frottement(v: f64, long: f64, nu: f64) -> f64 {
    let re = (v * long / nu).max(1e3);
    if re < 5e5 { 1.328 / re.sqrt() } else { 0.075 / (re.log10() - 2.0).powi(2) }
}

/// Une plaque que le courant ne suit plus : la force en travers d'elle, pour cet angle.
fn plaque(sin: f64) -> f64 {
    1.17 * sin / (0.56 + 0.44 * sin.abs())
}
/// Ce qu'un profil mince porte au plus : une planche decroche tot, une planche creusee ou un vrai profil plus tard.
fn portance_max(cambre: f64, epais: f64) -> f64 {
    0.85 + 12.0 * cambre.abs().min(0.05) + 3.0 * (epais - 0.03).clamp(0.0, 0.09)
}
/// La portance et la trainee d'un bout de pale, sous cet angle.
fn polaire(alpha: f64, cambre: f64, epais: f64, cf: f64) -> (f64, f64) {
    let max = portance_max(cambre, epais);
    let cl = 0.95 * TAU * (alpha + 2.0 * cambre).sin();
    let r = cl.abs() / max;
    let k = lisse(1.0, 1.5, r);
    let (s, c) = alpha.sin_cos();
    let n = plaque(s);
    let trainee = 2.0 * cf * (1.0 + 2.0 * epais) + 0.004 + 0.01 * cl.clamp(-max, max).powi(2);
    ((1.0 - k) * cl.clamp(-max, max) + k * n * c, (1.0 - k) * trainee + k * (n * s + trainee))
}
pub(super) fn lisse(a: f64, b: f64, x: f64) -> f64 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// La vitesse que donne en `p` un tourbillon d'un metre carre par seconde, droit de `a` a `b` ; `coeur` : son rayon.
fn segment(p: V3, a: V3, b: V3, coeur: f64) -> V3 {
    let (r1, r2, r0) = (moins(p, a), moins(p, b), moins(b, a));
    let x = vectoriel(r1, r2);
    let (n1, n2) = (norme(r1).max(1e-9), norme(r2).max(1e-9));
    let d = scalaire(x, x) + coeur * coeur * scalaire(r0, r0);
    if d < 1e-14 {
        return [0.0; 3];
    }
    fois(x, (scalaire(r0, r1) / n1 - scalaire(r0, r2) / n2) / (4.0 * PI * d))
}
/// De meme, de `a` jusqu'a l'infini le long de `d`.
fn fuite(p: V3, a: V3, d: V3, coeur: f64) -> V3 {
    let r = moins(p, a);
    let x = vectoriel(d, r);
    fois(x, (1.0 + scalaire(r, d) / norme(r).max(1e-9)) / (4.0 * PI * (scalaire(x, x) + coeur * coeur)))
}

impl Flot {
    pub fn lire(machine: &Machine, lests: &[super::P3], m: &Mouvement) -> Flot {
        let mut f = Flot::default();
        if m.ordre.is_empty() {
            return f;
        }
        let n = N as i32;
        f.grille = Grille::autour(&m.ordre);
        f.taille = f.grille.dim.map(|x| (x - 2) as f64 * cube());
        // Les cases, groupe par groupe.
        let mut par_membre: Vec<Vec<([i32; 3], usize)>> = vec![Vec::new(); m.corps.membres.len()];
        for (e, p) in m.ordre.iter().enumerate() {
            match machine.pieces.get(p) {
                Some(q) => {
                    for (c, _) in cases(*p, q) {
                        let c = c.map(|x| (x / cube()).floor() as i32);
                        f.grille.remplir(c);
                        par_membre[m.membre[e]].push((c, e));
                    }
                }
                None if lests.contains(p) => {
                    for i in 0..crate::plan::CASES {
                        let q = crate::plan::place(i);
                        let c = std::array::from_fn(|k| p[k] * n + q[k] as i32);
                        f.grille.remplir(c);
                        par_membre[m.membre[e]].push((c, e));
                    }
                }
                None => {}
            }
        }
        for (g, l) in par_membre.iter().enumerate().skip(1) {
            let r = &machine.rotors[g - 1];
            if r.butees.is_none() {
                f.helices.extend(helice(g, r.axe, r.centre, l));
            }
        }
        // Ce qui est rond et tourne ne porte pas : l'air le freine comme un corps plein.
        let rond = |g: usize| g > 0 && machine.rotors[g - 1].butees.is_none() && m.roues.iter().any(|w| w.membre == g && machine.rotors[g - 1].rayon < w.rayon + 1.5 * cube());
        // Les blocs dont la surface est de toile, tenue par ce qui l'entoure.
        let souples: Vec<bool> = m.ordre.iter().map(|p| machine.pieces.get(p).is_some_and(|q| q.analyse.morceaux.iter().any(|x| x.corps.toile()))).collect();
        let mut maille = 4;
        loop {
            f.panneaux.clear();
            for (g, l) in par_membre.iter().enumerate() {
                if !rond(g) && !f.helices.iter().any(|h| h.membre == g) {
                    nappes(g, l, &souples, maille, &mut f.panneaux);
                }
            }
            if f.panneaux.len() <= MAILLES || maille >= 32 {
                break;
            }
            maille += if maille < 8 { 1 } else { 4 };
        }
        // Les faces des corps pleins : ce que rien ne cache dans la direction ou elles regardent.
        let mut faces: Vec<(usize, V3, V3, Option<usize>)> = Vec::new();
        let bouts = f.grille.bouts();
        let mut points: Vec<V3> = Vec::new();
        for (e, p) in m.ordre.iter().enumerate() {
            let mut l: Vec<(V3, V3)> = Vec::new();
            match machine.pieces.get(p) {
                Some(q) => {
                    for (o, _) in cases(*p, q) {
                        let c = o.map(|x| (x / cube()).floor() as i32);
                        let montre: Vec<[i32; 3]> = FACES.iter().copied().filter(|d| !f.grille.plein(std::array::from_fn(|k| c[k] + d[k]))).collect();
                        if montre.is_empty() {
                            continue;
                        }
                        // La vraie pente se lit dans les cases d'alentour, d'une piece a l'autre.
                        points.clear();
                        for i in 0..125 {
                            let d = [i % 5 - 2, i / 25 - 2, i / 5 % 5 - 2];
                            if f.grille.plein(std::array::from_fn(|k| c[k] + d[k])) {
                                points.push(d.map(|x| x as f64));
                            }
                        }
                        let n = normale(&points);
                        for d in montre {
                            let e = d.map(|x| x as f64);
                            let cos = scalaire(e, n);
                            if cos.abs() < 0.1 {
                                continue;
                            }
                            let aire = fois(n, cos * cube() * cube());
                            let k = (0..3).max_by(|a, b| aire[*a].abs().total_cmp(&aire[*b].abs())).unwrap();
                            if f.grille.dehors(&bouts, std::array::from_fn(|k| c[k] + d[k]), k, aire[k] > 0.0) {
                                l.push((plus(o, fois(e, 0.5 * cube())), aire));
                            }
                        }
                    }
                }
                None => {
                    for (k, d) in FACES.iter().enumerate() {
                        let voisin: P3 = std::array::from_fn(|i| p[i] * n + n / 2 + d[i] * (n / 2 + 1));
                        if f.grille.dehors(&bouts, voisin, k / 2, d[k / 2] > 0) {
                            let d = d.map(|x| x as f64);
                            l.push((plus(au_milieu(p), fois(d, 0.5 * pave())), fois(d, pave() * pave())));
                        }
                    }
                }
            }
            for (ou, aire) in l {
                let mince = f.panneaux.iter().enumerate().filter(|(_, x)| x.element == e || norme(moins(x.milieu, ou)) < pave()).find(|(_, x)| {
                    let v = moins(ou, x.milieu);
                    x.membre == m.membre[e] && scalaire(v, x.normale).abs() < 0.5 * x.epais + 1.2 * cube() && norme(v) < 0.75 * x.aire.sqrt() + 0.5 * maille as f64 * cube() && scalaire(unite(aire), x.normale).abs() > 0.5
                }).map(|x| x.0);
                faces.push((e, ou, aire, mince));
            }
        }
        // On les groupe par bouts de cinquante centimetres, ou de plus en plus gros s'il y en a trop.
        let mut gros = 1.0;
        loop {
            let mut g: BTreeMap<(usize, [i32; 3], [i8; 3], Option<usize>), (V3, V3, f64, V3, V3, usize)> = BTreeMap::new();
            for (e, ou, aire, mince) in &faces {
                // (Les panneaux portent d'ordinaire a leur place : on ne les distingue qu'un par un.)
                let q = g.entry((m.membre[*e], [0, 1, 2].map(|k| (ou[k] / pave() * [2.0, 4.0, 2.0][k] / gros - 1e-9).floor() as i32), unite(*aire).map(|x| (x * 2.2).round() as i8), *mince)).or_insert(([0.0; 3], [0.0; 3], 0.0, [f64::INFINITY; 3], [f64::NEG_INFINITY; 3], *e));
                let s = norme(*aire);
                q.3 = std::array::from_fn(|k| q.3[k].min(ou[k]));
                q.4 = std::array::from_fn(|k| q.4[k].max(ou[k]));
                q.0 = plus(q.0, fois(*ou, s));
                q.1 = plus(q.1, *aire);
                q.2 += s;
            }
            if g.len() <= FACETTES || gros > 7.0 {
                f.facettes = g.into_iter().map(|((membre, _, _, panneau), (ou, aire, s, bas, haut, element))| Facette { membre, element, ou: fois(ou, 1.0 / s), aire, peau: s, demi: std::array::from_fn(|k| 0.5 * (haut[k] - bas[k])), panneau }).collect();
                break;
            }
            gros *= 2.0;
        }
        // Les pales comptent deja dans leur helice.
        let pales: Vec<usize> = f.helices.iter().map(|h| h.membre).collect();
        f.facettes.retain(|x| !pales.contains(&x.membre));
        f
    }

    /// Au prochain pas, les filets se retendent au moindre ecart.
    pub fn relacher(&mut self) {
        (self.air.age, self.eau.age) = (1.0, 1.0);
    }

    /// Ce que ces fluides lui font : ajoute a chaque bloc de l'engin ce qu'il recoit (autour de l'origine du chassis). `eau` : l'eau et la
    /// hauteur de sa surface le long de `haut` (la verticale, dans les axes du chassis).
    #[allow(clippy::too_many_arguments)]
    pub fn pousser(&mut self, corps: &Corps, air: Courant, eau: Option<(Courant, f64)>, haut: V3, seche: &dyn Fn(V3) -> bool, recus: &mut [V6], h: f64) {
        // Les surfaces minces, dans l'un et dans l'autre fluide.
        let places = corps.places();
        let mut portent = vec![false; self.panneaux.len()];
        self.noyes.resize(self.panneaux.len(), false);
        for (n, p) in self.noyes.iter_mut().zip(&self.panneaux) {
            *n = eau.is_some_and(|(_, y)| scalaire(places[p.membre].point(p.milieu), haut) < y + if *n { 0.03 * pave() } else { -0.03 * pave() });
        }
        self.freins = vec![0.0; corps.membres.len()];
        for (dans_l_eau, c) in [(false, Some(air)), (true, eau.map(|e| e.0))] {
            let filet = if dans_l_eau { &mut self.eau } else { &mut self.air };
            let Some(c) = c.filter(|c| c.rho > 1e-7) else { continue };
            // Le vent que recoit l'engin.
            let v = moins(c.v, coupe(&corps.v).1);
            let fort = norme(v);
            if fort < 0.3 || self.panneaux.is_empty() {
                filet.gamma.clear();
                continue;
            }
            let ici: Vec<usize> = (0..self.panneaux.len()).filter(|k| {
                let p = &self.panneaux[*k];
                let vif = p.membre > 0 && corps.vitesses[p.membre - 1].abs() > 6.0;
                !vif && self.noyes[*k] == dans_l_eau
            }).collect();
            filet.age += h;
            filet.tendre(&self.panneaux, &self.grille, corps, &ici, fois(v, 1.0 / fort), if dans_l_eau { Some(seche) } else { None });
            filet.actifs.iter().for_each(|k| portent[*k] = true);
            filet.pousser(&self.panneaux, corps, c, recus, &mut self.freins, h);
        }
        // Les corps pleins. Ce qui les freine ne peut pas les faire reculer : on compte ce que chacun cede.
        let mut pleins: Vec<(usize, usize, V6, f64)> = Vec::with_capacity(self.facettes.len());
        for x in &self.facettes {
            if x.panneau.is_some_and(|k| portent[k]) {
                continue;
            }
            let p = places[x.membre];
            let (centre, aire) = (p.point(x.ou), par(&p.r, x.aire));
            let s = norme(aire);
            // Au ras de l'eau, une part de la facette est dedans.
            let u = retour(&p.r, haut);
            let e = (0..3).map(|k| (u[k] * x.demi[k]).abs()).sum::<f64>() + 0.01 * pave();
            let mut part = eau.map_or(0.0, |(_, y)| (0.5 + 0.5 * (y - scalaire(centre, haut)) / e).clamp(0.0, 1.0));
            if part > 0.0 && seche(plus(x.ou, fois(x.aire, 0.5 * cube() / s))) {
                part = 0.0;
            }
            let prise = self.prise.get(&x.element).copied().unwrap_or(1.0);
            for (part, c, ou) in [(part, eau.map(|e| e.0), moins(centre, fois(haut, e * (1.0 - part)))), (1.0 - part, Some(air), plus(centre, fois(haut, e * part)))] {
                let Some(c) = c.filter(|_| part > 0.0) else { continue };
                let v = moins(c.v, corps.vitesse(x.membre, ou));
                let n = norme(v);
                if n < 1e-3 {
                    continue;
                }
                let cos = scalaire(v, aire) / (n * s);
                let q = 0.5 * c.rho * n * n * part * prise;
                let mut force = if cos < 0.0 { fois(aire, -0.75 * q * cos * cos) } else { fois(aire, 0.33 * q * lisse(0.15, 0.5, cos)) };
                let glisse = moins(v, fois(aire, scalaire(v, aire) / (s * s)));
                let long = (0..3).map(|k| (v[k] * self.taille[k]).abs()).sum::<f64>() / n;
                force = plus(force, fois(glisse, frottement(n, long.max(0.3 * pave()), c.nu) * x.peau * q / n));
                pleins.push((x.element, x.membre, force_en(ou, force), 2.0 * norme(force) / n));
            }
        }
        let mut cede = vec![0.0; corps.membres.len()];
        for (_, g, _, k) in &pleins {
            cede[*g] += k;
        }
        let tout = corps.masse();
        let somme: f64 = cede.iter().sum();
        for (e, g, w, _) in pleins {
            let mut k = retenue(h * somme / tout);
            if g > 0 {
                let r = corps.membres[g].inertie.masse;
                k = k.min(retenue(h * cede[g] / r.max(1e-3 * pave())));
            }
            for (a, b) in recus[e].iter_mut().zip(w) {
                *a += k * b;
            }
        }
        // Les helices.
        for x in &mut self.helices {
            let p = places[x.membre];
            let (ou, u) = (p.point(x.centre), par(&p.r, x.axe));
            let c = eau.filter(|(_, y)| scalaire(ou, haut) < *y).map_or(air, |e| e.0);
            let v = moins(c.v, corps.vitesse(x.membre, ou));
            let w = corps.vitesses[x.membre - 1];
            let (t, q) = x.tourner(scalaire(v, u), w, c);
            // Un couple ne renverse pas une helice en un pas.
            let i = corps.inertie_vue(x.membre - 1);
            let k = retenue(2.0 * h * (q / w.abs().max(1e-3)).abs() / i);
            (x.poussee, x.couple) = (t, q * k);
            for (a, b) in recus[x.element].iter_mut().zip(force_en(ou, fois(u, t))) {
                *a += b;
            }
            // Le fluide retient les pales : son couple passe par l'arbre, le chassis ne le sent que par la.
            for (a, b) in recus[x.element].iter_mut().zip(joint(fois(u, q * k), [0.0; 3])) {
                *a += b;
            }
        }
    }
}

impl Helice {
    /// La poussee le long de son axe et le couple du fluide autour (sur l'helice), pour ce vent le long de l'axe et cette rotation.
    pub fn tourner(&mut self, vent: f64, w: f64, c: Courant) -> (f64, f64) {
        let (mut t, mut q) = (0.0, 0.0);
        if (w * self.rayon).abs() < 0.05 && vent.abs() < 0.05 {
            return (0.0, 0.0);
        }
        let b = self.anneaux.iter().map(|a| a.pales.len()).max().unwrap_or(1) as f64;
        for a in &mut self.anneaux {
            if a.pales.is_empty() {
                continue;
            }
            // `s` : la vitesse que l'anneau ajoute au vent, le long de l'axe. Les pales y donnent une force, le fluide qui passe en prend une
            // autre : la vraie est la ou elles se valent.
            let r = a.r;
            let force = |s: f64, tourne: f64| {
                let (axial, plan) = (vent + s, tourne - w * r);
                let v = axial.hypot(plan).max(1e-6);
                let (mut ft, mut fq) = (0.0, 0.0);
                for [corde, calage, cambre, epais] in &a.pales {
                    // La pale va le long de (cos, sin) du calage, dans (le plan, l'axe) ; le vent y arrive de (plan, axial).
                    let (sc, cc) = calage.sin_cos();
                    let (long, travers) = (plan * cc + axial * sc, -plan * sc + axial * cc);
                    let sens = if long >= 0.0 { 1.0 } else { -1.0 };
                    let alpha = travers.atan2(long.abs());
                    let (cl, cd) = polaire(alpha, *cambre, epais / corde, frottement(v, *corde, c.nu));
                    let k = 0.5 * c.rho * v * corde * a.dr;
                    // La portance est en travers du vent, la trainee le long.
                    ft += k * (cl * plan * sens + cd * axial);
                    fq += k * (cd * plan - cl * axial * sens) * r;
                }
                (ft, fq)
            };
            let bout = {
                // Pres du bout des pales, le fluide passe a cote (Prandtl).
                let phi = ((vent + a.souffle).abs() / (w * r).hypot(vent + a.souffle).max(1e-6)).max(0.05);
                let f = 0.5 * b * (self.rayon - r).max(0.0) / (r * phi);
                (2.0 / PI * (-f).exp().acos()).max(0.05)
            };
            let anneau = TAU * r * a.dr * c.rho * bout;
            let mut tourne = 0.0;
            let mut s = a.souffle;
            for _ in 0..3 {
                // La force sur le fluide est l'opposee de celle des pales : il part de l'autre cote.
                let ecart = |s: f64| {
                    let (t, _) = force(s, tourne);
                    let pris = if vent.abs() > 1e-6 && s * vent < 0.0 && (s / vent).abs() > 1.0 / 3.0 && (s / vent).abs() < 1.5 {
                        // Un moulin trop charge : son sillage bouillonne (Glauert).
                        let x = (s / vent).abs();
                        0.5 * vent * vent * (8.0 / 9.0 + (x - 1.0 / 3.0) * 5.0 / 3.0) * s.signum()
                    } else {
                        2.0 * s * (vent + s).abs()
                    };
                    -t - anneau * pris
                };
                let large = 1.5 * vent.abs() + (w * r).abs() + 0.1;
                let (mut bas, mut haut) = (-large, large);
                for _ in 0..26 {
                    let m = 0.5 * (bas + haut);
                    if ecart(m) > 0.0 { bas = m } else { haut = m }
                }
                s = 0.5 * (bas + haut);
                let (_, q) = force(s, tourne);
                // Et il tourne un peu avec elle.
                let debit = anneau * (vent + s).abs() * r;
                tourne = if debit > 1e-9 { (-q / debit / 2.0).clamp(-0.4 * (w * r).abs(), 0.4 * (w * r).abs()) } else { 0.0 };
            }
            a.souffle = s;
            let (ft, fq) = force(s, tourne);
            t += ft;
            q += fq;
        }
        (t, q)
    }
}

/// Un rotor a-t-il des pales ? Des lames separees, penchees sur son disque, toutes du meme cote.
fn helice(membre: usize, k: usize, centre: V3, l: &[([i32; 3], usize)]) -> Option<Helice> {
    let (u, v) = ((k + 1) % 3, (k + 2) % 3);
    let en: Vec<(f64, f64, f64)> = l.iter().map(|(c, _)| {
        let p: V3 = std::array::from_fn(|i| (c[i] as f64 + 0.5) * cube() - centre[i]);
        (p[u].hypot(p[v]), p[v].atan2(p[u]), p[k])
    }).collect();
    let rayon = en.iter().map(|x| x.0).fold(0.0, f64::max) + 0.4 * cube();
    let n = ((rayon / (2.0 * cube())) as usize).clamp(2, 14);
    let dr = rayon / n as f64;
    let mut anneaux = Vec::new();
    let (mut penche, mut poids) = (0.0, 0.0);
    for i in 0..n {
        let r = (i as f64 + 0.5) * dr;
        let mut pts: Vec<(f64, f64, f64)> = en.iter().filter(|x| (x.0 - r).abs() <= 0.5 * dr.max(cube())).copied().collect();
        if pts.is_empty() || r < 0.12 * rayon {
            continue;
        }
        pts.sort_by(|a, b| a.1.total_cmp(&b.1));
        // Les lames : des paquets que des vides separent.
        let vide = (1.6 * cube() / r).min(0.8);
        let trou = (0..pts.len()).find(|i| {
            let a = pts[(i + pts.len() - 1) % pts.len()].1;
            (pts[*i].1 - a).rem_euclid(TAU) > vide || pts.len() == 1
        });
        let Some(trou) = trou else { continue };
        pts.rotate_left(trou);
        let mut paquets: Vec<Vec<(f64, f64, f64)>> = Vec::new();
        for (r_, a, z) in pts {
            let suite = paquets.last().and_then(|p| p.last()).is_some_and(|x: &(f64, f64, f64)| (a - x.1).rem_euclid(TAU) <= vide);
            if suite { paquets.last_mut().unwrap().push((r_, a, z)) } else { paquets.push(vec![(r_, a, z)]) }
        }
        let mut pales = Vec::new();
        for p in &paquets {
            // Le moyeu n'a pas de pales : ce qui n'occupe que le dedans de l'anneau.
            if p.iter().map(|x| x.0).fold(0.0, f64::max) < r + 0.15 * dr {
                continue;
            }
            let a0 = p[0].1;
            let q: Vec<(f64, f64)> = p.iter().map(|x| ((x.1 - a0).rem_euclid(TAU) * r, x.2)).collect();
            let n = q.len() as f64;
            let (mx, mz) = (q.iter().map(|x| x.0).sum::<f64>() / n, q.iter().map(|x| x.1).sum::<f64>() / n);
            let (mut xx, mut zz, mut xz) = (0.0, 0.0, 0.0);
            for (x, z) in &q {
                (xx, zz, xz) = (xx + (x - mx).powi(2), zz + (z - mz).powi(2), xz + (x - mx) * (z - mz));
            }
            // La direction ou la lame s'etend le plus.
            let calage = 0.5 * (2.0 * xz).atan2(xx - zz);
            let (s, c) = calage.sin_cos();
            let (mut bas, mut haut, mut bt, mut ht) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
            for (x, z) in &q {
                let (le, tr) = ((x - mx) * c + (z - mz) * s, -(x - mx) * s + (z - mz) * c);
                (bas, haut, bt, ht) = (bas.min(le), haut.max(le), bt.min(tr), ht.max(tr));
            }
            let corde = haut - bas + cube();
            let epais = (n * cube() * cube() / (corde * (dr / cube()).round().max(1.0))).max(0.2 * cube()).min(ht - bt + cube());
            if corde < 2.2 * epais || q.last().unwrap().0 / r > 2.6 {
                continue;
            }
            // Son creux : ce que son milieu s'ecarte de la ligne de ses bouts.
            let moyen = |a: f64, b: f64| {
                let l: Vec<f64> = q.iter().map(|(x, z)| ((x - mx) * c + (z - mz) * s, -(x - mx) * s + (z - mz) * c)).filter(|x| x.0 >= bas + a * (haut - bas) - 1e-9 && x.0 <= bas + b * (haut - bas) + 1e-9).map(|x| x.1).collect();
                l.iter().sum::<f64>() / l.len().max(1) as f64
            };
            let cambre = if corde > 5.0 * cube() { ((moyen(0.35, 0.65) - 0.5 * (moyen(0.0, 0.2) + moyen(0.8, 1.0))) / corde).clamp(-0.12, 0.12) } else { 0.0 };
            // En dessous d'une demi-case, c'est l'escalier du dessin.
            let cambre = if cambre.abs() * corde < 0.45 * cube() { 0.0 } else { cambre };
            pales.push([corde, calage, cambre, epais]);
            let w = corde * r * r;
            penche += w * (2.0 * calage).sin();
            poids += w * (2.0 * calage).sin().abs().max(0.05);
        }
        if !pales.is_empty() {
            anneaux.push(Anneau { r, dr, pales, souffle: 0.0 });
        }
    }
    if anneaux.len() < 2 || poids <= 0.0 || (penche / poids).abs() < 0.5 || penche.abs() < 0.05 * anneaux.iter().flat_map(|a| a.pales.iter().map(move |p| p[0] * a.r * a.r)).sum::<f64>() {
        return None;
    }
    Some(Helice { membre, element: l[0].1, centre: { let mut c = centre; c[k] = l.iter().map(|x| (x.0[k] as f64 + 0.5) * cube()).sum::<f64>() / l.len() as f64; c }, axe: axe(k), rayon, anneaux, poussee: 0.0, couple: 0.0 })
}

/// Les surfaces minces d'un groupe : par carreaux de `maille` cases, ce qui n'a que quelques cases d'epaisseur.
fn nappes(membre: usize, l: &[([i32; 3], usize)], souples: &[bool], maille: i32, sortie: &mut Vec<Panneau>) {
    struct Bout {
        u: f64,
        v: f64,
        w: f64,
        t: f64,
        e: usize,
    }
    struct Carre {
        cle: (i32, i32),
        w: f64,
        pente: (f64, f64),
        centre: (f64, f64),
        bornes: [f64; 4],
        t: f64,
        n: usize,
        e: usize,
        rang: usize,
    }
    for k in 0..3 {
        let (ku, kv) = ((k + 1) % 3, (k + 2) % 3);
        let mut colonnes: HashMap<(i32, i32), Vec<(i32, usize)>> = HashMap::new();
        for (c, e) in l {
            colonnes.entry((c[ku], c[kv])).or_default().push((c[k], *e));
        }
        let mut carres: BTreeMap<(i32, i32), Vec<Bout>> = BTreeMap::new();
        for ((u, v), mut c) in colonnes {
            c.sort();
            let mut i = 0;
            while i < c.len() {
                let mut j = i;
                while j + 1 < c.len() && c[j + 1].0 == c[j].0 + 1 {
                    j += 1;
                }
                if j - i < 4 {
                    carres.entry((u.div_euclid(maille), v.div_euclid(maille))).or_default().push(Bout { u: u as f64 + 0.5, v: v as f64 + 0.5, w: 0.5 * (c[i].0 + c[j].0) as f64 + 0.5, t: (j - i + 1) as f64, e: c[i].1 });
                }
                i = j + 1;
            }
        }
        let mut pieces: Vec<Carre> = Vec::new();
        let mut ou: BTreeMap<(i32, i32), Vec<usize>> = BTreeMap::new();
        for (cle, mut b) in carres {
            b.sort_by(|x, y| x.w.total_cmp(&y.w).then(x.u.total_cmp(&y.u)).then(x.v.total_cmp(&y.v)));
            let mut i = 0;
            while i < b.len() {
                let mut j = i;
                while j + 1 < b.len() && b[j + 1].w - b[j].w < 1.6 {
                    j += 1;
                }
                let g = &b[i..=j];
                i = j + 1;
                let n = g.len() as f64;
                if n < 0.3 * (maille * maille) as f64 {
                    continue;
                }
                let m = |f: &dyn Fn(&Bout) -> f64| g.iter().map(f).sum::<f64>() / n;
                let (mu, mv, mw) = (m(&|x| x.u), m(&|x| x.v), m(&|x| x.w));
                let (uu, vv, uv) = (m(&|x| (x.u - mu).powi(2)), m(&|x| (x.v - mv).powi(2)), m(&|x| (x.u - mu) * (x.v - mv)));
                let (uw, vw) = (m(&|x| (x.u - mu) * (x.w - mw)), m(&|x| (x.v - mv) * (x.w - mw)));
                let det = uu * vv - uv * uv;
                let pente = if det > 1e-3 { ((uw * vv - vw * uv) / det, (vw * uu - uw * uv) / det) } else { (0.0, 0.0) };
                // Trop penchee, c'est la surface d'un autre axe.
                let max = pente.0.abs().max(pente.1.abs());
                if max > 1.02 || (max > 0.98 && k > 0) {
                    continue;
                }
                let borne = |f: &dyn Fn(&Bout) -> f64| g.iter().map(f).fold((f64::INFINITY, f64::NEG_INFINITY), |a, x| (a.0.min(x), a.1.max(x)));
                let (bu, bv) = (borne(&|x| x.u), borne(&|x| x.v));
                ou.entry(cle).or_default().push(pieces.len());
                pieces.push(Carre { cle, w: mw, pente, centre: (mu, mv), bornes: [bu.0 - 0.5, bu.1 + 0.5, bv.0 - 0.5, bv.1 + 0.5], t: m(&|x| x.t), n: g.len(), e: g[g.len() / 2].e, rang: 0 });
            }
        }
        // Qui prolonge qui.
        let hauteur = |c: &Carre, u: f64, v: f64| c.w + c.pente.0 * (u - c.centre.0) + c.pente.1 * (v - c.centre.1);
        const BORDS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];
        let voisin = |i: usize, d: (i32, i32)| -> Option<usize> {
            let c = &pieces[i];
            let q = ou.get(&(c.cle.0 + d.0, c.cle.1 + d.1))?;
            let bord = |a: i32, d: i32| match d { 0 => (a as f64 + 0.5) * maille as f64, 1 => (a + 1) as f64 * maille as f64, _ => a as f64 * maille as f64 };
            let (u, v) = (bord(c.cle.0, d.0), bord(c.cle.1, d.1));
            q.iter().copied().map(|j| (j, (hauteur(c, u, v) - hauteur(&pieces[j], u, v)).abs())).filter(|x| x.1 < 1.8).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0)
        };
        let voisins: Vec<[Option<usize>; 4]> = (0..pieces.len()).map(|i| BORDS.map(|d| voisin(i, d))).collect();
        // (Un voisin l'est des deux cotes, ou ne l'est pas.)
        let voisins: Vec<[Option<usize>; 4]> = (0..pieces.len()).map(|i| std::array::from_fn(|b| voisins[i][b].filter(|j| voisins[*j][(b + 2) % 4] == Some(i)))).collect();
        let mut nappe = vec![usize::MAX; pieces.len()];
        let deja = sortie.iter().map(|p| p.nappe + 1).max().unwrap_or(0);
        let mut n = 0;
        for i in 0..pieces.len() {
            if nappe[i] != usize::MAX {
                continue;
            }
            let (mut lot, mut z) = (vec![i], 0);
            nappe[i] = n;
            while z < lot.len() {
                for j in voisins[lot[z]].iter().flatten() {
                    if nappe[*j] == usize::MAX {
                        nappe[*j] = n;
                        lot.push(*j);
                    }
                }
                z += 1;
            }
            // Un baton n'est pas une aile : il faut etre bien plus large qu'epais.
            let cases: usize = lot.iter().map(|j| pieces[*j].n).sum();
            let epais = lot.iter().map(|j| pieces[*j].t * pieces[*j].n as f64).sum::<f64>() / cases as f64;
            let etendue = |a: usize| lot.iter().map(|j| pieces[*j].bornes[a + 1]).fold(f64::NEG_INFINITY, f64::max) - lot.iter().map(|j| pieces[*j].bornes[a]).fold(f64::INFINITY, f64::min);
            let long = etendue(0).max(etendue(2));
            if (cases as f64 / long) < 3.5 * epais {
                lot.iter().for_each(|j| nappe[*j] = usize::MAX - 1);
                continue;
            }
            n += 1;
        }
        // La hauteur d'un coin : la moyenne de ce qu'en disent les carreaux qui le partagent.
        let debut = sortie.len();
        let mut gardes = Vec::new();
        for i in 0..pieces.len() {
            if nappe[i] < usize::MAX - 1 {
                pieces[i].rang = debut + gardes.len();
                gardes.push(i);
            }
        }
        for i in &gardes {
            let c = &pieces[*i];
            let v = &voisins[*i];
            let m = maille as f64;
            let (g0, g1, g2, g3) = (c.cle.0 as f64 * m, (c.cle.0 + 1) as f64 * m, c.cle.1 as f64 * m, (c.cle.1 + 1) as f64 * m);
            // Un bord libre s'arrete ou s'arrete la matiere.
            let (u0, u1) = (if v[3].is_some() { g0 } else { c.bornes[0] }, if v[1].is_some() { g1 } else { c.bornes[1] });
            let (v0, v1) = (if v[0].is_some() { g2 } else { c.bornes[2] }, if v[2].is_some() { g3 } else { c.bornes[3] });
            let coin = |b: usize, d: usize, u: f64, w: f64| {
                let mut l = vec![hauteur(c, u, w)];
                // (Chacun une fois : tous ceux qui le partagent doivent trouver le meme.)
                let mut vus = vec![*i];
                for (x, y) in [(b, d), (d, b)] {
                    if let Some(j) = v[x] {
                        vus.push(j);
                        vus.extend(voisins[j][y]);
                    }
                }
                vus.sort();
                vus.dedup();
                l.extend(vus.iter().filter(|j| *j != i).map(|j| hauteur(&pieces[*j], u, w)));
                let moyenne = l.iter().sum::<f64>() / l.len() as f64;
                let mut p = [0.0; 3];
                (p[ku], p[kv], p[k]) = (u * cube(), w * cube(), moyenne * cube());
                p
            };
            let coins = [coin(0, 3, u0, v0), coin(0, 1, u1, v0), coin(2, 1, u1, v1), coin(2, 3, u0, v1)];
            let x = vectoriel(moins(coins[2], coins[0]), moins(coins[3], coins[1]));
            sortie.push(Panneau {
                membre, element: c.e, coins, normale: unite(x), milieu: fois(coins.iter().fold([0.0; 3], |a, b| plus(a, *b)), 0.25), aire: 0.5 * norme(x), epais: c.t * cube(), souple: souples[c.e], nappe: deja + nappe[*i],
                voisins: std::array::from_fn(|b| v[b].filter(|j| nappe[*j] < usize::MAX - 1).map(|j| pieces[j].rang)),
            });
        }
    }
}

impl Filet {
    /// Tend le filet pour ce vent, si celui d'avant ne convient plus.
    #[allow(clippy::too_many_arguments)]
    fn tendre(&mut self, panneaux: &[Panneau], grille: &Grille, corps: &Corps, ici: &[usize], vers: V3, seche: Option<&dyn Fn(V3) -> bool>) {
        // Deux degres d'ecart, s'il est tendu depuis un battement ; dix, tout de suite.
        let (droit, tourne) = if self.age > 0.05 { (0.9992, 0.03) } else { (0.985, 0.17) };
        let change = !self.vu || scalaire(self.vers, vers) < droit || self.angles.iter().zip(&corps.angles).enumerate().any(|(k, (a, b))| (a - b).abs() > tourne && ici.iter().any(|i| panneaux[*i].membre == k + 1)) || {
            // (L'eau monte et descend : d'autres carreaux y baignent.)
            let mut avant: Vec<usize> = self.actifs.iter().chain(&self.abrites).copied().collect();
            avant.sort();
            avant != ici
        };
        if !change {
            return;
        }
        (self.vu, self.age, self.vers, self.angles) = (true, 0.0, vers, corps.angles.clone());
        // Une face qu'un mur cache du vent, et pas l'autre : une coque, une caisse. Elle ne porte pas des deux cotes.
        let amont = fois(vers, -1.0);
        (self.actifs, self.abrites) = ici.iter().partition(|k| {
            let p = &panneaux[**k];
            if p.membre > 0 {
                return true;
            }
            if let Some(s) = seche {
                if s(plus(p.milieu, fois(p.normale, 0.5 * p.epais + cube()))) || s(moins(p.milieu, fois(p.normale, 0.5 * p.epais + cube()))) {
                    return false;
                }
            }
            // (Une aile creuse se cache un peu a elle-meme : il faut aussi un mur en face.)
            let cache = [1.0, -1.0].map(|s| {
                let (d, pres) = (fois(p.normale, s), 0.5 * p.epais + 3.0 * cube());
                let ou = plus(p.milieu, fois(d, pres));
                grille.portee(ou, amont, 60.0).is_finite() && grille.portee(ou, d, 60.0).is_finite()
            });
            cache[0] == cache[1]
        });
        let n = self.actifs.len();
        self.lu = vec![0.0; n * n];
        self.gamma = vec![0.0; n];
        self.bords.clear();
        self.bandes.clear();
        self.bande = vec![0; n];
        if n == 0 {
            (self.milieux, self.normales, self.souffles) = Default::default();
            return;
        }
        let rang: HashMap<usize, usize> = self.actifs.iter().enumerate().map(|(i, k)| (*k, i)).collect();
        // Les carreaux, dans les axes du chassis, glisses d'un quart de leur longueur dans le vent.
        let mut coins: Vec<[V3; 4]> = Vec::with_capacity(n);
        self.milieux.clear();
        self.normales.clear();
        let mut longs: Vec<(f64, V3)> = Vec::with_capacity(n);
        for k in &self.actifs {
            let p = &panneaux[*k];
            let l = corps.places()[p.membre];
            let c = p.coins.map(|c| l.point(c));
            let normale = par(&l.r, p.normale);
            let mut plat = moins(vers, fois(normale, scalaire(vers, normale)));
            if norme(plat) < 0.05 {
                // Le vent la prend de face : elle n'a plus d'avant ni d'arriere.
                plat = moins(c[1], c[0]);
            }
            let plat = unite(plat);
            let (a, b) = (moins(c[1], c[0]), moins(c[3], c[0]));
            // La longueur d'un carreau dans le sens du vent : son aire sur sa largeur.
            let travers = vectoriel(normale, plat);
            let long = p.aire / (scalaire(a, travers).abs() + scalaire(b, travers).abs()).max(1e-6);
            longs.push((long, plat));
            self.normales.push(normale);
        }
        // Une toile se creuse sous le vent : sa pente change de son bord d'attaque a sa chute. Droit dans le vent, elle faseye, plate.
        let plates = self.normales.clone();
        for i in 0..n {
            let p = &panneaux[self.actifs[i]];
            if !p.souple {
                continue;
            }
            let (ou, (long, plat), normale) = (corps.places()[p.membre].point(p.milieu), longs[i], plates[i]);
            let travers = vectoriel(normale, plat);
            let demi = 0.5 * p.aire / long;
            let (mut bas, mut haut) = (0.0f64, 0.0f64);
            for (j, k) in self.actifs.iter().enumerate() {
                let q = &panneaux[*k];
                let d = moins(corps.places()[q.membre].point(q.milieu), ou);
                if q.nappe == p.nappe && scalaire(d, travers).abs() < demi {
                    let x = scalaire(d, plat);
                    (bas, haut) = (bas.min(x - 0.5 * longs[j].0), haut.max(x + 0.5 * longs[j].0));
                }
            }
            (bas, haut) = (bas.min(-0.5 * long), haut.max(0.5 * long));
            let x = (0.25 * long - bas) / (haut - bas);
            let cote = (scalaire(vers, normale) / 0.06).clamp(-1.0, 1.0);
            self.normales[i] = unite(moins(normale, fois(plat, 4.0 * CREUX * cote * (1.0 - 2.0 * x))));
        }
        for (i, k) in self.actifs.iter().enumerate() {
            let p = &panneaux[*k];
            let l = corps.places()[p.membre];
            let c = p.coins.map(|c| l.point(c));
            let (long, plat) = longs[i];
            let v = |k: usize, b: usize| panneaux[k].voisins[b].filter(|j| rang.contains_key(j));
            // Au bout d'une aile, le dernier tourbillon part un quart de carreau en dedans (Hough).
            let rentre = |k: usize, b: usize| {
                if v(k, b).is_some() {
                    return None;
                }
                let (p, i) = (&panneaux[k], rang[&k]);
                let bord = par(&l.r, moins(p.coins[(b + 1) % 4], p.coins[b]));
                let dehors = unite(vectoriel(bord, self.normales[i]));
                let large = p.aire / norme(bord).max(1e-6);
                Some(fois(dehors, -0.25 * large * (1.0 - 2.0 * scalaire(dehors, longs[i].1).powi(2)).max(0.0)))
            };
            // Un coin glisse avec le carreau qui le suit dans le vent, le meme pour tous ceux qui le partagent : des carreaux de
            // longueurs ou de pentes differentes se raccordent, et aucun tourbillon ne passe tout contre un autre.
            let c: [V3; 4] = std::array::from_fn(|q| {
                let (b, d) = (q, (q + 3) % 4);
                let (x, y) = (v(*k, b), v(*k, d));
                let coin = x.and_then(|x| v(x, d)).or(y.and_then(|y| v(y, b)));
                let tous: Vec<usize> = [Some(*k), x, y, coin].into_iter().flatten().collect();
                let vers = unite(tous.iter().fold([0.0; 3], |a, j| plus(a, longs[rang[j]].1)));
                let (mut suit, mut poids) = (0.0, 0.0);
                for j in &tous {
                    let long = longs[rang[j]].0;
                    let apres = scalaire(moins(l.point(panneaux[*j].milieu), c[q]), vers) / long;
                    if apres > 0.05 {
                        (suit, poids) = (suit + apres * long, poids + apres);
                    }
                }
                let g = 0.25 * if poids > 0.0 { suit / poids } else { tous.iter().map(|j| longs[rang[j]].0).sum::<f64>() / tous.len() as f64 };
                let mut p = plus(c[q], fois(vers, g));
                for (bord, autre) in [(b, y), (d, x)] {
                    if let Some(r) = rentre(*k, bord) {
                        let r2 = autre.and_then(|j| rentre(j, bord)).unwrap_or(r);
                        p = plus(p, fois(plus(r, r2), 0.5));
                    }
                }
                p
            });
            let dedans = (0..4).filter_map(|b| rentre(*k, b)).fold([0.0; 3], plus);
            self.milieux.push(plus(plus(l.point(p.milieu), fois(plat, 0.25 * long)), fois(dedans, 0.5)));
            coins.push(c);
        }
        // Les tourbillons de chaque carreau : ses quatre bords ; par ceux d'ou le vent s'en va, ils filent a l'infini.
        let mut brins: Vec<(Vec<(V3, V3)>, Vec<(V3, V3)>)> = Vec::with_capacity(n);
        let mut coeur = Vec::with_capacity(n);
        for i in 0..n {
            let (c, p) = (&coins[i], &panneaux[self.actifs[i]]);
            let (mut lies, mut libres) = (Vec::new(), Vec::new());
            for b in 0..4 {
                let (a, z) = (c[b], c[(b + 1) % 4]);
                let voisin = p.voisins[b].and_then(|j| rang.get(&j).copied());
                let dehors = unite(vectoriel(moins(z, a), self.normales[i]));
                if voisin.is_none() && scalaire(dehors, longs[i].1) > 0.1 {
                    libres.push((a, z));
                    continue;
                }
                lies.push((a, z));
                if voisin.is_none_or(|j| j > i) {
                    self.bords.push((i, voisin, fois(plus(a, z), 0.5), moins(z, a)));
                }
            }
            coeur.push(0.02 * p.aire.sqrt());
            brins.push((lies, libres));
        }
        let souffle = |p: V3, j: usize| {
            let mut v = [0.0; 3];
            for (a, z) in &brins[j].0 {
                v = plus(v, segment(p, *a, *z, coeur[j]));
            }
            for (a, z) in &brins[j].1 {
                v = plus(v, moins(fuite(p, *a, vers, 6.0 * coeur[j]), fuite(p, *z, vers, 6.0 * coeur[j])));
            }
            v
        };
        for i in 0..n {
            for j in 0..n {
                self.lu[i * n + j] = scalaire(souffle(self.milieux[i], j), self.normales[i]);
            }
        }
        self.ordre = triangles(&mut self.lu, n);
        self.souffles = self.bords.iter().flat_map(|b| (0..n).map(|j| souffle(b.2, j)).collect::<Vec<_>>()).collect();
        // Les bandes, le long du vent.
        let mut cles: BTreeMap<(usize, i64), usize> = BTreeMap::new();
        for i in 0..n {
            let p = &panneaux[self.actifs[i]];
            let premier = (0..n).find(|j| panneaux[self.actifs[*j]].nappe == p.nappe).unwrap();
            let travers = unite(vectoriel(self.normales[premier], longs[premier].1));
            let large = p.aire / longs[i].0;
            let x = (scalaire(moins(self.milieux[i], self.milieux[premier]), travers) / large.max(1e-6 * pave())).round() as i64;
            let suivant = cles.len();
            self.bande[i] = *cles.entry((p.nappe, x)).or_insert(suivant);
        }
        for b in 0..cles.len() {
            let l: Vec<usize> = (0..n).filter(|i| self.bande[*i] == b).collect();
            let le_long = |i: usize| scalaire(self.milieux[i], longs[l[0]].1);
            let (bas, haut) = l.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |a, i| (a.0.min(le_long(*i)), a.1.max(le_long(*i))));
            let pas = longs[l[0]].0;
            let corde = haut - bas + pas;
            // Son creux : la pente change d'un bout a l'autre.
            let pente = |i: usize| scalaire(self.normales[i], longs[l[0]].1);
            let (tete, fin): (Vec<usize>, Vec<usize>) = (l.iter().copied().filter(|i| le_long(*i) < bas + 0.5 * pas).collect(), l.iter().copied().filter(|i| le_long(*i) > haut - 0.5 * pas).collect());
            let m = |l: &[usize]| l.iter().map(|i| pente(*i)).sum::<f64>() / l.len().max(1) as f64;
            let cambre = (m(&fin) - m(&tete)).abs() / 8.0 * corde / (corde - pas).max(pas);
            let epais = l.iter().map(|i| panneaux[self.actifs[*i]].epais).sum::<f64>() / l.len() as f64 / corde;
            self.bandes.push(Bande { corde, cambre, epais, fin });
        }
    }

    /// Ce que ce vent fait a ses carreaux.
    fn pousser(&mut self, panneaux: &[Panneau], corps: &Corps, c: Courant, recus: &mut [V6], freins: &mut [f64], h: f64) {
        let n = self.actifs.len();
        if n == 0 {
            return;
        }
        let vent = |i: usize, p: V3| moins(c.v, corps.vitesse(panneaux[self.actifs[i]].membre, p));
        let locaux: Vec<V3> = (0..n).map(|i| vent(i, self.milieux[i])).collect();
        let b: Vec<f64> = (0..n).map(|i| -scalaire(locaux[i], self.normales[i])).collect();
        self.gamma = resoudre(&self.lu, &self.ordre, n, &b);
        let mut forces = vec![[0.0; 3]; n];
        for (k, (i, j, ou, l)) in self.bords.iter().enumerate() {
            let mut v = vent(*i, *ou);
            for (s, g) in self.souffles[k * n..(k + 1) * n].iter().zip(&self.gamma) {
                v = plus(v, fois(*s, *g));
            }
            let g = self.gamma[*i] - j.map_or(0.0, |j| self.gamma[j]);
            let f = fois(vectoriel(v, *l), c.rho * g);
            match j {
                Some(j) => {
                    forces[*i] = plus(forces[*i], fois(f, 0.5));
                    forces[*j] = plus(forces[*j], fois(f, 0.5));
                }
                None => forces[*i] = plus(forces[*i], f),
            }
        }
        // Deux carreaux presque l'un sur l'autre se renvoient un tourbillon sans fin : aucun ne porte plus que l'aspiration d'un bord
        // d'attaque, cinq ou six fois la pression du vent.
        for i in 0..n {
            let max = 6.0 * 0.5 * c.rho * scalaire(locaux[i], locaux[i]) * panneaux[self.actifs[i]].aire;
            let f = norme(forces[i]);
            if f > max {
                forces[i] = fois(forces[i], max / f);
            }
        }
        // Une bande qui en demande trop decroche.
        let decroche: Vec<(f64, f64)> = self.bandes.iter().map(|b| {
            let g = b.fin.iter().map(|i| self.gamma[*i].abs()).sum::<f64>() / b.fin.len().max(1) as f64;
            let v = b.fin.iter().map(|i| norme(locaux[*i])).sum::<f64>() / b.fin.len().max(1) as f64;
            let r = 2.0 * g / (v * b.corde).max(1e-9) / portance_max(b.cambre, b.epais);
            (lisse(1.0, 1.6, r), 1.0 / r.max(1.0))
        }).collect();
        let mut tout = Vec::with_capacity(n);
        let (mut cede, mut tourne) = (0.0, 0.0);
        for i in 0..n {
            let p = &panneaux[self.actifs[i]];
            let v = locaux[i];
            let n = norme(v).max(1e-6);
            let (k, reste) = decroche[self.bande[i]];
            let b = &self.bandes[self.bande[i]];
            let sin = scalaire(v, self.normales[i]) / n;
            let q = 0.5 * c.rho * n * n * p.aire;
            let seche = fois(self.normales[i], q * plaque(sin));
            let cf = frottement(n, b.corde, c.nu);
            let profil = q * (2.0 * cf * (1.0 + 2.0 * b.epais) + 0.004);
            let f = plus(plus(fois(forces[i], (1.0 - k) * reste), fois(seche, k)), fois(v, profil / n));
            let raide = 0.5 * c.rho * n * p.aire * 5.0;
            cede += raide;
            tourne += raide * scalaire(self.milieux[i], self.milieux[i]);
            if p.membre > 0 {
                let (l, g) = (corps.places()[p.membre], &corps.membres[p.membre]);
                freins[p.membre] += raide * norme(vectoriel(par(&l.r, g.axe), moins(self.milieux[i], l.point(g.centre)))).powi(2);
            }
            tout.push((p.element, force_en(self.milieux[i], f)));
        }
        let k = retenue(h * cede / corps.masse()).min(retenue(h * tourne / corps.membres[0].inertie.i.iter().enumerate().map(|(k, l)| l[k]).fold(f64::INFINITY, f64::min).max(1e-6 * pave3() * pave() * pave())));
        for (e, w) in tout {
            for (a, b) in recus[e].iter_mut().zip(w) {
                *a += k * b;
            }
        }
    }
}

/// Decoupe une matrice pleine en deux triangles ; rend l'ordre des lignes.
fn triangles(a: &mut [f64], n: usize) -> Vec<usize> {
    let mut ordre: Vec<usize> = (0..n).collect();
    for k in 0..n {
        let p = (k..n).max_by(|x, y| a[x * n + k].abs().total_cmp(&a[y * n + k].abs())).unwrap();
        if p != k {
            for j in 0..n {
                a.swap(k * n + j, p * n + j);
            }
            ordre.swap(k, p);
        }
        let d = a[k * n + k];
        if d.abs() < 1e-12 {
            a[k * n + k] = 1e-12;
            continue;
        }
        let (haut, bas) = a.split_at_mut((k + 1) * n);
        let ligne = &haut[k * n + k + 1..(k + 1) * n];
        for l in bas.chunks_exact_mut(n) {
            let m = l[k] / d;
            l[k] = m;
            if m != 0.0 {
                l[k + 1..].iter_mut().zip(ligne).for_each(|(x, y)| *x -= m * y);
            }
        }
    }
    ordre
}
fn resoudre(a: &[f64], ordre: &[usize], n: usize, b: &[f64]) -> Vec<f64> {
    let mut x: Vec<f64> = ordre.iter().map(|k| b[*k]).collect();
    for i in 1..n {
        x[i] -= a[i * n..i * n + i].iter().zip(&x).map(|(a, b)| a * b).sum::<f64>();
    }
    for i in (0..n).rev() {
        let s: f64 = a[i * n + i + 1..(i + 1) * n].iter().zip(&x[i + 1..]).map(|(a, b)| a * b).sum();
        x[i] = (x[i] - s) / a[i * n + i];
    }
    x
}
