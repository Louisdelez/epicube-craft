//! Ce qui relie les gens sans rail (lot G9) : le bateau a vapeur des lacs et la diligence des cols.
//!
//! - Chaque grand lac a son bateau. Il va d'un debarcadere a l'autre, d'un bout du lac au bout oppose, par l'eau
//!   profonde ; le premier est pres de la cremaillere quand il y en a une.
//! - La diligence suit le chemin muletier des cols, du nord au sud, de relais en relais.
//!
//! Tout se calcule, comme les voies : la route est la meme pour tous (voir `server::horaires`, `server::diligence`).
use super::regions;
use super::relief;
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::Seed;
use crate::haichi::{Placed, Template};
use crate::hinagata::transform;
use crate::villages::{Bati, Lampe, Sorte, Village};
use crate::voies::Nom;
use crate::woods as w;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

/// La ligne d'un bateau : son nom est la case de son lac, et le sens 3.
pub struct Route {
    pub nom: Nom,
    /// Un point par bloc, d'un quai a l'autre.
    pub pts: Vec<[f64; 2]>,
    /// La tete de chaque debarcadere, ou l'on attend.
    pub quais: [[i32; 3]; 2],
    pub(crate) gares: Vec<Rc<Village>>,
    pub boite: [i32; 4],
}

impl Route {
    /// La place et le lacet du bateau a `s` blocs du premier quai.
    pub fn place(&self, s: f64) -> ([f64; 2], f64) {
        let n = self.pts.len() - 1;
        let au = |s: f64| {
            let s = s.clamp(0.0, n as f64);
            let i = (s as usize).min(n - 1);
            let (a, b, t) = (self.pts[i], self.pts[i + 1], s - i as f64);
            [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
        };
        let (q, d) = (au(s - 4.0), au(s + 4.0));
        (au(s), (d[0] - q[0]).atan2(d[1] - q[1]))
    }

    /// Le point de la route le plus pres de (x, z), et a quelle distance.
    pub fn pres(&self, x: f64, z: f64) -> (usize, f64) {
        self.pts.iter().enumerate().map(|(i, p)| (i, (p[0] - x).hypot(p[1] - z))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, f64::MAX))
    }
}

/// Un lac par case de mille blocs, au plus.
const CASE: i32 = 1024;
const G: i32 = 16;
static QUAI: Sorte = Sorte { nom: "débarcadère", contrees: &[], part: 1, rue: [GRAVEL, GRAVEL], lampe: Lampe::Aucune, marche: None, plat: None, nation: false, batir: |_| {} };

thread_local! {
    static VUES: RefCell<HashMap<(Seed, i32, i32), Option<Rc<Route>>>> = RefCell::default();
}

pub fn route(seed: Seed, nom: Nom) -> Option<Rc<Route>> {
    let k = (seed, nom.0, nom.1);
    if let Some(v) = VUES.with(|c| c.borrow().get(&k).cloned()) {
        return v;
    }
    let v = tracer(seed, nom.0, nom.1).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 64 {
            c.clear();
        }
        c.insert(k, v.clone());
    });
    v
}

/// Les routes dont la boite touche ce rectangle.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Route>> {
    let c = |v: i32| v.div_euclid(CASE);
    (c(z0)..=c(z1)).flat_map(|gz| (c(x0)..=c(x1)).map(move |gx| (gx, gz))).filter_map(|(gx, gz)| route(seed, (gx, gz, 3))).filter(|r| r.boite[0] <= x1 && r.boite[2] >= x0 && r.boite[1] <= z1 && r.boite[3] >= z0).collect()
}

const HUIT: [[i32; 2]; 8] = [[1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-1, 1], [-1, -1], [1, -1]];

fn tracer(seed: Seed, gx: i32, gz: i32) -> Option<Route> {
    let mer = seed.sea();
    let (x0, z0) = (gx * CASE + 24, gz * CASE + 24);
    let n = (CASE - 48) / G;
    let mut vus: HashMap<[i32; 2], (i32, i32)> = HashMap::new();
    let mut sol = |p: [i32; 2]| *vus.entry(p).or_insert_with(|| {
        let c = super::eaux::colonne(seed, p[0], p[1]);
        (c.h, c.eau)
    });
    let au = |c: [i32; 2]| [x0 + c[0] * G, z0 + c[1] * G];
    // L'eau profonde, a huit blocs a la ronde.
    let mut large: HashSet<[i32; 2]> = HashSet::new();
    for c in (0..n).flat_map(|a| (0..n).map(move |b| [a, b])) {
        let p = au(c);
        let mut profond = |p: [i32; 2]| { let (h, eau) = sol(p); eau == mer && h < mer - 3 };
        if profond(p) && [[8, 0], [-8, 0], [0, 8], [0, -8]].iter().all(|d| profond([p[0] + d[0], p[1] + d[1]])) {
            large.insert(c);
        }
    }
    // Le plus grand lac de la case.
    let parcours = |de: [i32; 2]| {
        let mut vus: HashMap<[i32; 2], ([i32; 2], i32)> = HashMap::from([(de, (de, 0))]);
        let mut file = VecDeque::from([de]);
        while let Some(c) = file.pop_front() {
            let k = vus[&c].1;
            for d in HUIT {
                let q = [c[0] + d[0], c[1] + d[1]];
                let droit = d[0] == 0 || d[1] == 0 || large.contains(&[c[0] + d[0], c[1]]) && large.contains(&[c[0], c[1] + d[1]]);
                if large.contains(&q) && droit && !vus.contains_key(&q) {
                    vus.insert(q, (c, k + 1));
                    file.push_back(q);
                }
            }
        }
        vus
    };
    let mut reste: Vec<[i32; 2]> = large.iter().copied().collect();
    reste.sort();
    let mut lac: Vec<[i32; 2]> = Vec::new();
    while let Some(c) = reste.first().copied() {
        let mut ici: Vec<[i32; 2]> = parcours(c).into_keys().collect();
        ici.sort();
        reste.retain(|c| ici.binary_search(c).is_err());
        if ici.len() > lac.len() {
            lac = ici;
        }
    }
    if lac.len() < 24 {
        return None;
    }
    // Les quais possibles : de l'eau profonde, tout droit jusqu'a une rive basse. (la case, le sens de la terre, sa
    // distance, sa hauteur)
    let mut quais: Vec<([i32; 2], [i32; 2], i32, i32)> = Vec::new();
    for c in &lac {
        let p = au(*c);
        for d in &HUIT[..4] {
            let Some(k) = (4..56).find(|k| sol([p[0] + d[0] * k, p[1] + d[1] * k]).0 >= mer) else { continue };
            let h = sol([p[0] + d[0] * (k + 5), p[1] + d[1] * (k + 5)]).0;
            if (mer..mer + 7).contains(&h) && k >= 24 {
                quais.push((*c, *d, k, h));
            }
        }
    }
    // Le premier, pres d'une cremaillere s'il y en a une ; le second, au plus loin par l'eau.
    let gares: Vec<[i32; 3]> = crate::voies::autour(seed, x0, z0, x0 + CASE, z0 + CASE).iter().filter(|v| v.nom.2 == 2).map(|v| v.pts[0]).collect();
    let premier = quais.iter().min_by_key(|q| {
        let p = au(q.0);
        (gares.iter().map(|g| (g[0] - p[0]).abs() + (g[2] - p[1]).abs()).min().unwrap_or(0), q.0, q.1)
    })?;
    let chemins = parcours(premier.0);
    let second = quais.iter().filter(|q| chemins.contains_key(&q.0)).max_by_key(|q| (chemins[&q.0].1, q.0, q.1))?;
    if chemins[&second.0].1 < 9 {
        return None;
    }
    // Le debarcadere avance de vingt et un blocs ; le bateau s'arrete six blocs plus loin.
    const LONG: i32 = 21;
    let quai = |q: &([i32; 2], [i32; 2], i32, i32)| {
        let (p, d) = (au(q.0), q.1);
        let rive = [p[0] + d[0] * (q.2 + 2), p[1] + d[1] * (q.2 + 2)];
        let bout = [rive[0] - d[0] * (LONG + 5), rive[1] - d[1] * (LONG + 5)];
        // La facade (z = 0) est contre la terre : la maquette court vers l'eau.
        let m = super::bourgs::debarcadere(LONG);
        let rot = (0..4u8).find(|r| { let t = transform([0, 0, 1], 0, *r); [t[0], t[2]] == [-d[0], -d[1]] }).unwrap_or(0);
        let hi = [m.dim[0] - 1, m.dim[1] - 1, m.dim[2] - 1];
        let t = transform(hi, 0, rot);
        let milieu = transform([hi[0] / 2, 0, 0], 0, rot);
        let origin = [rive[0] - milieu[0], mer - 1, rive[1] - milieu[2]];
        let (a, z) = (origin, [origin[0] + t[0], origin[1] + hi[1], origin[2] + t[2]]);
        let (lo, haut) = ([a[0].min(z[0]), a[1], a[2].min(z[2])], [a[0].max(z[0]), z[1], a[2].max(z[2])]);
        let pose = Placed { t: 0, origin, rot, lo, hi: haut, depth: 0, seed: seed.n };
        let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: false }, maquette: m };
        let tete = [rive[0] - d[0] * (LONG - 3), mer + 1, rive[1] - d[1] * (LONG - 3)];
        (Rc::new(Village { sorte: &QUAI, site: tete, batis: vec![bati], rues: vec![], lampes: vec![] }), tete, bout)
    };
    let (a, b) = (quai(premier), quai(second));
    let mut cases = vec![second.0];
    while *cases.last().unwrap() != premier.0 {
        cases.push(chemins[cases.last().unwrap()].0);
    }
    cases.reverse();
    // Pas de demi-tour en quittant le quai : la premiere case ne sert a rien si la suivante est plus pres.
    let loin = |c: [i32; 2], p: [i32; 2]| { let q = au(c); (q[0] - p[0]).pow(2) + (q[1] - p[1]).pow(2) };
    while cases.len() > 4 && loin(cases[1], a.2) <= loin(cases[0], a.2) + 2 * G * G {
        cases.remove(0);
    }
    while cases.len() > 4 && loin(cases[cases.len() - 2], b.2) <= loin(cases[cases.len() - 1], b.2) + 2 * G * G {
        cases.pop();
    }
    let mut coins: Vec<[f64; 2]> = vec![[a.2[0] as f64 + 0.5, a.2[1] as f64 + 0.5]];
    coins.extend(cases.iter().map(|c| au(*c)).map(|p| [p[0] as f64 + 0.5, p[1] as f64 + 0.5]));
    coins.push([b.2[0] as f64 + 0.5, b.2[1] as f64 + 0.5]);
    // On arrondit les angles, puis on compte un point par bloc.
    for _ in 0..3 {
        let mut doux = vec![coins[0]];
        for p in coins.windows(2) {
            for t in [0.25, 0.75] {
                doux.push([p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t]);
            }
        }
        doux.push(coins[coins.len() - 1]);
        coins = doux;
    }
    let mut pts = vec![coins[0]];
    let mut reste = 1.0;
    for p in coins.windows(2) {
        let long = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
        let mut fait = 0.0;
        while long - fait >= reste {
            fait += reste;
            reste = 1.0;
            let t = fait / long;
            pts.push([p[0][0] + (p[1][0] - p[0][0]) * t, p[0][1] + (p[1][1] - p[0][1]) * t]);
        }
        reste -= long - fait;
    }
    let bornes = |k: usize| (pts.iter().map(|p| p[k] as i32).min().unwrap_or(0) - 40, pts.iter().map(|p| p[k] as i32).max().unwrap_or(0) + 40);
    let ((bx0, bx1), (bz0, bz1)) = (bornes(0), bornes(1));
    Some(Route { nom: (gx, gz, 3), pts, quais: [a.1, b.1], gares: vec![a.0, b.0], boite: [bx0, bz0, bx1, bz1] })
}

// ------------------------------------------------------------------------------------------------ la diligence

/// D'un relais au suivant, le long du chemin.
pub const RELAIS: f64 = 384.0;

/// Le chemin muletier le plus proche.
pub fn chemin(x: f64) -> i32 {
    (x / relief::COL_PAS as f64).round() as i32
}

/// Le milieu du chemin `k` a cette latitude, et le dessus de son sol.
pub fn sur_le_chemin(seed: Seed, k: i32, z: f64) -> [f64; 3] {
    let zi = z.floor() as i32;
    let au = |z: i32| {
        let x = relief::axe(seed, k, z);
        (x, super::eaux::colonne(seed, x.round() as i32, z).h as f64 + 1.0)
    };
    let t = z - zi as f64;
    // La moyenne de sept colonnes : les marches d'un bloc se prennent en pente.
    let y = |z: i32| (z - 3..=z + 3).map(|z| au(z).1).sum::<f64>() / 7.0;
    let x = au(zi).0 * (1.0 - t) + au(zi + 1).0 * t;
    [x, y(zi) * (1.0 - t) + y(zi + 1) * t, z]
}

/// La diligence passe-t-elle ici ? Un chemin sec, sans marche.
pub fn carrossable(seed: Seed, k: i32, z: f64) -> bool {
    let zi = z.floor() as i32;
    let au = |z: i32| super::eaux::colonne(seed, relief::axe(seed, k, z).round() as i32, z);
    let (a, b) = (au(zi), au(zi + 1));
    a.eau <= a.h && (a.h - b.h).abs() <= 2 && regions::lieu(seed, relief::axe(seed, k, zi).round() as i32, zi).u >= 0.0
}

/// Le numero du relais que l'on a passe.
pub fn relais(z: f64) -> i64 {
    (z / RELAIS).floor() as i64
}

/// Pose dans ce chunk son relais : le banc, l'abri, le tableau des heures, la lanterne, au bord du chemin.
pub(super) fn poser_relais(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    let n = ((z0 + 8) as f64 / RELAIS).round() as i32;
    let z = n * RELAIS as i32;
    if z + 3 < z0 || z - 3 > z0 + 15 {
        return;
    }
    let k = chemin((x0 + 8) as f64);
    let axe = relief::axe(seed, k, z).round() as i32;
    if (axe - x0 - 8).abs() > 24 || !carrossable(seed, k, z as f64) {
        return;
    }
    let y = super::eaux::colonne(seed, axe, z).h;
    let bois = w::MELEZE;
    // Quatre blocs a l'est du chemin : une dalle, deux poteaux, un toit ; de quoi s'asseoir.
    for (dx, dz) in (3..=6).flat_map(|a| (-2..=2i32).map(move |b| (a, b))) {
        let (x, zz) = (axe + dx, z + dz);
        if !(x0..x0 + 16).contains(&x) || !(z0..z0 + 16).contains(&zz) {
            continue;
        }
        let (lx, lz) = ((x - x0) as usize, (zz - z0) as usize);
        for yy in (hs[lz][lx].min(y) + 1).min(y)..=y {
            c.set(lx, yy as usize, lz, crate::ishi::block(crate::ishi::PIERRE_SECHE));
        }
        for yy in y + 1..=(y + 6).max(hs[lz][lx]) {
            c.set(lx, yy as usize, lz, AIR);
        }
        let mur = dx == 6;
        if mur || dz.abs() == 2 && dx == 5 {
            for yy in y + 1..=y + 3 {
                c.set(lx, yy as usize, lz, w::planks(bois));
            }
        }
        c.set(lx, y as usize + 4, lz, crate::ishi::id(crate::ishi::TAVILLONS, crate::ishi::SLAB).unwrap_or(AIR));
        if dx == 5 && dz.abs() == 1 {
            crate::gen::set_m(c, lx, y as usize + 1, lz, crate::apport::BANC, crate::villages::MX);
        }
        if dx == 5 && dz == 0 {
            crate::gen::set_m(c, lx, y as usize + 2, lz, crate::apport::TABLEAU_HEURES, crate::villages::MX);
        }
        if dx == 3 && dz.abs() == 2 {
            for yy in y + 1..=y + 3 {
                c.set(lx, yy as usize, lz, w::fence(bois));
            }
        }
        if dx == 4 && dz == 0 {
            crate::gen::set_m(c, lx, y as usize + 3, lz, LANTERN, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G9 : les lacs ont leur bateau ; il va d'un quai a l'autre sans jamais toucher terre ni bondir.
    #[test]
    fn le_vapeur_va_d_un_quai_a_l_autre() {
        let r = crate::util::en_parallele(&[3u32, 7, 41], |&g| {
            let seed = crate::terre::graine(Seed::current(g), crate::terre::SUISSE);
            let v = autour(seed, -3500, -1500, 3500, 6000);
            let mut pres = 0;
            for r in &v {
                for (i, p) in r.pts.windows(2).enumerate() {
                    let d = (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]);
                    assert!(d > 0.4 && d < 1.3, "un bond de {d} au point {i} de {:?}", r.nom);
                    let c = super::super::eaux::colonne(seed, p[0][0].floor() as i32, p[0][1].floor() as i32);
                    assert!(c.h < seed.sea() && c.eau == seed.sea(), "{:?} touche le fond au point {i} sur {}", r.nom, r.pts.len());
                }
                let voie = crate::voies::autour(seed, r.quais[0][0] - 220, r.quais[0][2] - 220, r.quais[0][0] + 220, r.quais[0][2] + 220);
                pres += voie.iter().any(|v| v.nom.2 == 2 && (v.pts[0][0] - r.quais[0][0]).abs() + (v.pts[0][2] - r.quais[0][2]).abs() < 260) as i32;
            }
            println!("graine {g} : {} bateaux, {pres} pres d'une cremaillere, {:?} blocs", v.len(), v.iter().map(|r| r.pts.len()).collect::<Vec<_>>());
            (v.len(), pres)
        });
        assert!(r.iter().all(|r| r.0 >= 3) && r.iter().any(|r| r.1 >= 1), "{r:?}");
    }

    /// G9 : le chemin de la diligence passe les Alpes d'un bout a l'autre, en pente douce, et il a ses relais.
    #[test]
    fn la_diligence_passe_les_cols() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::SUISSE);
        let mut avant = sur_le_chemin(seed, 0, 0.0);
        let mut coupes = 0;
        for i in 1..11_000 {
            let z = i as f64 * 0.5;
            coupes += !carrossable(seed, 0, z) as i32;
            let p = sur_le_chemin(seed, 0, z);
            assert!((p[0] - avant[0]).abs() < 1.2 && (p[1] - avant[1]).abs() < 0.6, "un bond en z = {z} : {avant:?} {p:?}");
            avant = p;
        }
        assert_eq!(coupes, 0);
        let p = sur_le_chemin(seed, 0, RELAIS * 2.0);
        let (x, y) = (p[0].round() as i32 + 5, p[1].round() as i32);
        let c = super::super::chunk(seed, x >> 4, (RELAIS as i32 * 2) >> 4);
        assert!((y - 2..y + 5).any(|y| c.get((x & 15) as usize, y as usize, 0) == crate::apport::TABLEAU_HEURES), "pas de relais en {p:?}");
    }
}
