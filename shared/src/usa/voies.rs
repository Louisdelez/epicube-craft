//! Le chemin de fer (lot H11). D'une ville a sa voisine court une vieille voie : du ballast dans la plaine, des
//! treteaux de bois au-dessus des creux et des rivieres, un tunnel boise sous les collines, une gare a chaque bout. Il y
//! manque des rails par endroits : les poser tous relie les deux villes, et le train repart (voir `server::horaires`).
//! Tout se calcule : une voie est la meme pour tous, d'ou qu'on la regarde.
use super::bourgs::{Avant, Patron, Style, Toit};
use super::villages::{self, Bati, Maquette, Sorte, Village};
use crate::apport::*;
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::gen::Seed;
use crate::haichi::{Placed, Template};
use crate::hinagata::transform;
use crate::ishi;
use crate::signal::{RAIL_UP, RAIL_UP_NEG};
use crate::util::hash;
use crate::woods as w;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Une voie se nomme par la case de sa premiere ville et son sens : 0 vers l'est, 1 vers le sud.
pub type Nom = (i32, i32, u8);

pub struct Voie {
    pub nom: Nom,
    /// Chaque rail, d'un bout a l'autre.
    pub pts: Vec<[i32; 3]>,
    /// Les trous : du rail `a` au rail `b`, compris.
    pub manques: Vec<[usize; 2]>,
    /// Le milieu des deux villes.
    pub villes: [[i32; 3]; 2],
    pub(super) gares: Vec<Rc<Village>>,
    pub boite: [i32; 4],
}

/// La gare, comme les petits lieux, a sa sorte.
static GARE: Sorte = villages::lieu("gare", &[]);

/// Les rails droits et plats devant chaque gare.
const QUAI: usize = 16;

thread_local! {
    static VUES: RefCell<HashMap<(Seed, Nom), Option<Rc<Voie>>>> = RefCell::default();
}

fn style() -> Style {
    Style { mur: w::planks(w::PACANIER), coin: w::planks(w::SUGI), sol: w::planks(w::HINOKI), toit: ishi::ARDOISE_BRIQUES, bois: w::SUGI, vitre: GLASS, cheminee: BRICK }
}

impl Voie {
    /// La forme du rail numero `i`.
    pub fn meta(&self, i: usize) -> u8 {
        let p = self.pts[i];
        let vers = |j: usize| [self.pts[j][0] - p[0], self.pts[j][1] - p[1], self.pts[j][2] - p[2]];
        let a = if i > 0 { vers(i - 1) } else { let d = vers(1); [-d[0], 0, -d[2]] };
        let b = if i + 1 < self.pts.len() { vers(i + 1) } else { [-a[0], 0, -a[2]] };
        for d in [a, b] {
            if d[1] == 1 {
                return if d[0] != 0 { 0 } else { 1 } | RAIL_UP | if d[0] + d[2] < 0 { RAIL_UP_NEG } else { 0 };
            }
        }
        let x = a[0] + b[0];
        let z = a[2] + b[2];
        match (x, z) {
            (1, 1) => 2,
            (1, -1) => 3,
            (-1, 1) => 4,
            (-1, -1) => 5,
            _ => if a[0] != 0 { 0 } else { 1 },
        }
    }

    /// La place et le lacet de ce qui roule a `s` rails du depart (dans le sens des numeros croissants).
    pub fn place(&self, s: f64) -> ([f64; 3], f64) {
        let n = self.pts.len() - 1;
        let au = |s: f64| {
            let s = s.clamp(0.0, n as f64);
            let i = (s as usize).min(n - 1);
            let (a, b, t) = (self.pts[i], self.pts[i + 1], s - i as f64);
            let m = |k: usize| a[k] as f64 + (b[k] - a[k]) as f64 * t;
            [m(0) + 0.5, m(1) + 0.0625, m(2) + 0.5]
        };
        // Le nez et la queue : une voiture coupe un peu les virages, comme une vraie.
        let (q, d) = (au(s - 1.6), au(s + 1.6));
        let m = au(s);
        let p = [(q[0] + d[0] + 2.0 * m[0]) / 4.0, (q[1] + d[1] + 2.0 * m[1]) / 4.0, (q[2] + d[2] + 2.0 * m[2]) / 4.0];
        (p, (d[0] - q[0]).atan2(d[2] - q[2]))
    }

    /// Le rail pose en cette case, s'il y en a un.
    pub fn rail(&self, p: [i32; 3]) -> Option<usize> {
        self.pts.iter().position(|q| *q == p)
    }

    /// Le trou ou se trouve ce rail.
    pub fn trou(&self, i: usize) -> Option<usize> {
        self.manques.iter().position(|m| (m[0]..=m[1]).contains(&i))
    }
}

/// La voie de ce nom, s'il y en a une.
pub fn voie(seed: Seed, nom: Nom) -> Option<Rc<Voie>> {
    if let Some(v) = VUES.with(|c| c.borrow().get(&(seed, nom)).cloned()) {
        return v;
    }
    let v = tracer(seed, nom).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 128 {
            c.clear();
        }
        c.insert((seed, nom), v.clone());
    });
    v
}

fn tracer(seed: Seed, nom: Nom) -> Option<Voie> {
    let (gx, gz, sens) = nom;
    let g = hash(gx, 0x7C1 + sens as i32, gz, seed.n);
    // Vers l'est, presque toujours ; vers le sud, quatre fois sur cinq.
    if if sens == 0 { g % 8 == 0 } else { g % 5 == 4 } {
        return None;
    }
    let a = villages::de_la_case(seed, gx, gz).filter(|v| !v.sorte.nation())?;
    let b = villages::de_la_case(seed, gx + (sens == 0) as i32, gz + (sens == 1) as i32).filter(|v| !v.sorte.nation())?;
    // (avance, travers) -> (x, z) : on ne pense la voie que dans un sens.
    let xz = |p: [i32; 2]| if sens == 0 { p } else { [p[1], p[0]] };
    let (sa, sb) = (xz([a.site[0], a.site[2]]), xz([b.site[0], b.site[2]]));
    let bord = |v: &Village, s: [i32; 2], d: i32| {
        (40..150).rev().find(|k| {
            (-4..=12).step_by(4).any(|o| {
                let p = xz([s[0] + d * k, s[1] + o]);
                v.tient(p[0], p[1], 5)
            })
        }).unwrap_or(40) + 5
    };
    let (ua, ub) = (sa[0] + bord(&a, sa, 1), sb[0] - bord(&b, sb, -1));
    if ub - ua < 4 * QUAI as i32 {
        return None;
    }
    let um = ua + (ub - ua) * (3 + (g >> 8 & 3) as i32) / 9;
    let mut plan: Vec<[i32; 2]> = (ua..=um).map(|u| [u, sa[1]]).collect();
    let pas = (sb[1] - sa[1]).signum();
    plan.extend((1..(sb[1] - sa[1]).abs()).map(|k| [um, sa[1] + pas * k]));
    plan.extend((um + (sa[1] == sb[1]) as i32..=ub).map(|u| [u, sb[1]]));
    let plan: Vec<[i32; 2]> = plan.into_iter().map(xz).collect();
    let n = plan.len();
    // Le sol sous la voie ; au-dessus de l'eau, un pont. Trop de mer : pas de voie.
    let mut eau = 0;
    let mut sol = Vec::with_capacity(n);
    for p in &plan {
        let c = super::relief::colonne(seed, p[0], p[1]);
        eau = if c.h < c.eau { eau + 1 } else { 0 };
        if eau > 70 {
            return None;
        }
        sol.push(c.h.max(c.eau + 2) + 1);
    }
    let (ya, yb) = (a.site[1] + 1, b.site[1] + 1);
    for k in 0..QUAI {
        sol[k] = ya;
        sol[n - 1 - k] = yb;
    }
    // La pente : un bloc tous les quatre au plus. Entre le plus haut et le plus bas des profils qui la respectent.
    const PENTE: f32 = 0.25;
    let balayer = |haut: bool| {
        let mut t: Vec<f32> = sol.iter().map(|y| *y as f32).collect();
        let garde = |v: &mut f32, o: f32| *v = if haut { v.max(o - PENTE) } else { v.min(o + PENTE) };
        for i in 1..n {
            let o = t[i - 1];
            garde(&mut t[i], o);
        }
        for i in (0..n - 1).rev() {
            let o = t[i + 1];
            garde(&mut t[i], o);
        }
        t
    };
    let (haut, bas) = (balayer(true), balayer(false));
    let long = (n - 2 * QUAI) as f32 * PENTE;
    if (ya - yb).abs() as f32 > long {
        return None;
    }
    let mut ys: Vec<i32> = (0..n).map(|i| {
        let m = haut[i] * 0.6 + bas[i] * 0.4;
        let (da, db) = ((i as f32 - QUAI as f32).max(0.0) * PENTE, ((n - 1 - i) as f32 - QUAI as f32).max(0.0) * PENTE);
        m.clamp(ya as f32 - da, ya as f32 + da).clamp(yb as f32 - db, yb as f32 + db).round() as i32
    }).collect();
    // Un virage est plat.
    for i in 1..n - 1 {
        if plan[i + 1][0] - plan[i][0] != plan[i][0] - plan[i - 1][0] {
            (ys[i - 1], ys[i + 1]) = (ys[i], ys[i]);
        }
    }
    if (1..n).any(|i| (ys[i] - ys[i - 1]).abs() > 1) || ys.iter().any(|y| *y as usize + 12 >= H) {
        return None;
    }
    let pts: Vec<[i32; 3]> = plan.iter().zip(&ys).map(|(p, y)| [p[0], *y, p[1]]).collect();
    // Les rails qui manquent : un trou de trois a sept, tous les soixante blocs environ.
    let mut manques = Vec::new();
    let mut i = QUAI + 12 + (g >> 4) as usize % 20;
    while i + QUAI + 12 < n {
        let r = hash(i as i32, 0x7C3, gx ^ gz << 8, seed.n) as usize;
        manques.push([i, i + 2 + r % 5]);
        i += 46 + (r >> 8) % 34;
    }
    let tete = |k: usize, v: &Village| {
        // La gare est du cote des `travers` croissants, a deux pas du rail.
        let p = if k == 0 { pts[QUAI / 2] } else { pts[n - 1 - QUAI / 2] };
        gare(sens, p, v, hash(p[0], 0x7C4, p[2], seed.n))
    };
    let gares = vec![Rc::new(tete(0, &a)), Rc::new(tete(1, &b))];
    let bornes = |k: usize| (pts.iter().map(|p| p[k]).min().unwrap_or(0), pts.iter().map(|p| p[k]).max().unwrap_or(0));
    let ((x0, x1), (z0, z1)) = (bornes(0), bornes(2));
    Some(Voie { nom, pts, manques, villes: [a.site, b.site], gares, boite: [x0 - 14, z0 - 14, x1 + 14, z1 + 14] })
}

/// La petite gare de bois : le porche donne sur le quai.
fn gare(sens: u8, p: [i32; 3], v: &Village, g: u32) -> Village {
    let q: Rc<Maquette> = Patron { s: style(), l: 11, p: 6, etages: 1, toit: Toit::Long, avant: Avant::Porche, metier: None, enseigne: Some("DEPOT"), g }.metier(SIGNAL).batir();
    // La facade (z negatifs) regarde le rail : il est du cote des z negatifs (vers l'est) ou des x negatifs (vers le sud).
    let rot = (0..4u8).find(|r| {
        let d = transform([0, 0, -1], 0, *r);
        [d[0], d[2]] == if sens == 0 { [0, -1] } else { [-1, 0] }
    }).unwrap_or(0);
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, rot);
    let (l, pr) = if sens == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
    let coin = if sens == 0 { [p[0] - l / 2, p[2] + 2] } else { [p[0] + 2, p[2] - pr / 2] };
    let y = v.site[1];
    let origin = [coin[0] - t[0].min(0), y - q.creux, coin[1] - t[2].min(0)];
    let pose = Placed { t: 0, origin, rot, lo: [coin[0], origin[1], coin[1]], hi: [coin[0] + l - 1, origin[1] + hi[1], coin[1] + pr - 1], depth: 0, seed: g };
    let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: true }, maquette: q };
    Village { sorte: &GARE, site: [p[0], y, p[2]], batis: vec![bati], rues: vec![], lampes: vec![] }
}

/// Les voies dont la boite touche ce rectangle.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Voie>> {
    let pas = villages::PAS;
    let mut out = Vec::new();
    for gz in (z0 - 30).div_euclid(pas) - 1..=(z1 + 30).div_euclid(pas) {
        for gx in (x0 - 30).div_euclid(pas) - 1..=(x1 + 30).div_euclid(pas) {
            out.extend((0..2).filter_map(|s| voie(seed, (gx, gz, s))).filter(|v| v.boite[0] <= x1 && v.boite[2] >= x0 && v.boite[1] <= z1 && v.boite[3] >= z0));
        }
    }
    out
}

/// Une voie (ou sa gare) passe-t-elle dans ce rectangle ?
pub fn pres(seed: Seed, r: [i32; 4]) -> bool {
    autour(seed, r[0], r[1], r[2], r[3]).iter().any(|v| v.touche(r))
}

impl Voie {
    pub(super) fn touche(&self, r: [i32; 4]) -> bool {
        self.pts.iter().any(|p| p[0] >= r[0] && p[2] >= r[1] && p[0] <= r[2] && p[2] <= r[3])
            || self.gares.iter().any(|g| g.batis[0].pose.lo[0] <= r[2] && g.batis[0].pose.hi[0] >= r[0] && g.batis[0].pose.lo[2] <= r[3] && g.batis[0].pose.hi[2] >= r[1])
    }
}

/// Pose sur ce chunk la voie `v` : le lit, les treteaux, les tunnels, les rails.
pub(super) fn poser(c: &mut Chunk, seed: Seed, v: &Voie, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    if v.boite[0] > x0 + 15 || v.boite[2] < x0 || v.boite[1] > z0 + 15 || v.boite[3] < z0 {
        return;
    }
    let (poutre, pont) = (w::log(w::SUGI), w::planks(w::SUGI));
    let n = v.pts.len();
    let dedans = |x: i32, z: i32| (x >= x0 && z >= z0 && x < x0 + 16 && z < z0 + 16).then(|| ((x - x0) as usize, (z - z0) as usize));
    let pres = |p: &[i32; 3]| p[0] >= x0 - 3 && p[0] <= x0 + 18 && p[2] >= z0 - 3 && p[2] <= z0 + 18;
    // D'abord le vide, puis le bois et le ballast, puis les rails : un virage n'efface rien.
    for (i, p) in v.pts.iter().enumerate().filter(|(_, p)| pres(p)) {
        let long_x = v.long_x(i);
        for o in -2..=2i32 {
            let (x, z) = if long_x { (p[0], p[2] + o) } else { (p[0] + o, p[2]) };
            let Some((lx, lz)) = dedans(x, z) else { continue };
            let h = hs[lz][lx];
            if o.abs() == 2 && h <= p[1] + 5 {
                // En tranchee, le talus s'adoucit d'un cran.
                for y in p[1] + 1..=(p[1] + 4).min(H as i32 - 1) {
                    if i >= QUAI && i + QUAI < n && y <= h {
                        c.set(lx, y as usize, lz, AIR);
                    }
                }
                continue;
            }
            let ciel = if h > p[1] + 5 { p[1] + 4 } else { h.max(p[1] + 7) };
            for y in p[1]..=ciel.min(H as i32 - 1) {
                c.set(lx, y as usize, lz, AIR);
            }
        }
    }
    for (i, p) in v.pts.iter().enumerate().filter(|(_, p)| pres(p)) {
        let long_x = v.long_x(i);
        let trou = v.trou(i);
        for o in -2..=2i32 {
            let (x, z) = if long_x { (p[0], p[2] + o) } else { (p[0] + o, p[2]) };
            let Some((lx, lz)) = dedans(x, z) else { continue };
            let h = hs[lz][lx];
            let lit = p[1] - 1;
            let axe = if long_x { 2 } else { 1 };
            if o.abs() == 2 {
                // Le boisage du tunnel : deux poteaux et leur linteau, une lanterne de loin en loin.
                if h > p[1] + 5 && i % 6 == 0 {
                    for y in p[1]..p[1] + 4 {
                        c.set(lx, y as usize, lz, poutre);
                    }
                }
                continue;
            }
            if h > p[1] + 5 && i % 6 == 0 {
                crate::gen::set_m(c, lx, p[1] as usize + 4, lz, poutre, axe);
                if o == 0 && i % 18 == 0 {
                    c.set(lx, p[1] as usize + 3, lz, LANTERN);
                }
            }
            let treteau = h < lit - 3;
            if treteau {
                // Dans un trou, le tablier a perdu des planches.
                if trou.is_none() || hash(x, 0x7C5, z, seed.n) % 3 == 0 {
                    c.set(lx, lit as usize, lz, pont);
                }
                if i % 5 == 0 {
                    if o != 0 {
                        for y in h + 1..lit {
                            c.set(lx, y as usize, lz, poutre);
                        }
                    }
                    for y in (h + 1..lit).filter(|y| (lit - 1 - y) % 5 == 0) {
                        crate::gen::set_m(c, lx, y as usize, lz, poutre, axe);
                    }
                }
            } else {
                for y in (h + 1).min(lit)..lit {
                    c.set(lx, y as usize, lz, GRAVEL);
                }
                c.set(lx, lit as usize, lz, if i % 2 == 0 && trou.is_none() { pont } else { GRAVEL });
            }
        }
    }
    for (i, p) in v.pts.iter().enumerate().filter(|(i, _)| v.trou(*i).is_none()) {
        if let Some((lx, lz)) = dedans(p[0], p[2]) {
            // Un butoir a chaque bout.
            let b = if i == 0 || i == n - 1 { pont } else { RAIL };
            crate::gen::set_m(c, lx, p[1] as usize, lz, b, if b == RAIL { v.meta(i) } else { 0 });
        }
    }
}

impl Voie {
    fn long_x(&self, i: usize) -> bool {
        let j = if i + 1 < self.pts.len() { i } else { i - 1 };
        self.pts[j][0] != self.pts[j + 1][0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graines() -> Vec<Seed> {
        [3u32, 7, 41].map(|g| crate::terre::graine(Seed::current(g), crate::terre::USA)).to_vec()
    }

    /// H11 : des voies d'une ville a l'autre, d'un seul tenant, sans pente de plus d'un bloc, avec des trous a combler,
    /// et elles se trouvent partout ou il y a des villes.
    #[test]
    fn des_voies_relient_les_villes() {
        let t = std::time::Instant::now();
        let (mut combien, mut long, mut trous, mut rails) = (0, 0, 0, 0);
        for seed in graines() {
            for (gx, gz, s) in (-9..3).flat_map(|x| (-4..4).flat_map(move |z| [(x, z, 0), (x, z, 1)])) {
                let Some(v) = voie(seed, (gx, gz, s)) else { continue };
                combien += 1;
                long += v.pts.len();
                trous += v.manques.len();
                rails += v.manques.iter().map(|m| m[1] - m[0] + 1).sum::<usize>();
                for (i, w) in v.pts.windows(2).enumerate() {
                    let d = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
                    assert_eq!(d[0].abs() + d[2].abs(), 1, "{:?} au rail {i}", v.nom);
                    assert!(d[1].abs() <= 1, "{:?} au rail {i} : {d:?}", v.nom);
                }
                assert!(!v.manques.is_empty() && v.manques.windows(2).all(|m| m[0][1] + 20 < m[1][0]), "{:?} {:?}", v.nom, v.manques);
                let (p, yaw) = v.place(v.pts.len() as f64 / 2.0);
                assert!(p.iter().all(|c| c.is_finite()) && yaw.is_finite());
            }
        }
        println!("{combien} voies, {} rails en moyenne, {} trous, {} a poser, {:?}", long / combien.max(1), trous / combien.max(1), rails / combien.max(1), t.elapsed());
        assert!(combien >= 40, "{combien} voies");
    }

    /// La voie se lit dans les chunks : chaque rail est la ou le plan le dit, sur un lit solide, et le train passe.
    #[test]
    fn la_voie_est_posee() {
        let seed = graines()[0];
        let v = (-9..3).flat_map(|x| (-4..4).flat_map(move |z| [(x, z, 0), (x, z, 1)])).find_map(|n| voie(seed, n)).unwrap();
        let mut chunks: HashMap<(i32, i32), Chunk> = HashMap::new();
        for (i, p) in v.pts.iter().enumerate() {
            let k = (p[0] >> 4, p[2] >> 4);
            let c = chunks.entry(k).or_insert_with(|| super::super::chunk(seed, k.0, k.1));
            let lit = |y: i32| (c.get((p[0] & 15) as usize, y as usize, (p[2] & 15) as usize), c.m[crate::chunk::idx((p[0] & 15) as usize, y as usize, (p[2] & 15) as usize)]);
            if i > 0 && i + 1 < v.pts.len() {
                assert_eq!(lit(p[1]), if v.trou(i).is_some() { (AIR, 0) } else { (RAIL, v.meta(i)) }, "rail {i} sur {} en {p:?}", v.pts.len());
            }
            assert!(v.trou(i).is_some() || opaque(lit(p[1] - 1).0), "le lit du rail {i}");
            assert!((1..4).all(|k| !opaque(lit(p[1] + k).0)), "le train ne passe pas au rail {i} : {:?}", lit(p[1] + 1));
        }
    }
}
