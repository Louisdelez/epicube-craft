//! Les petits lieux de tous les pays : ce qu'on trouve au bord de la route, entre deux villes. Chacun est un village d'un
//! seul batiment : il se pose, epouse le sol et se dresse comme les autres (voir `villages`), il a seulement ses propres
//! cases, bien plus serrees, et ses propres envies : un phare veut la cote, un pont veut une riviere, un hospice un col.
//! Chaque pays donne son `Semis` : ses lieux, ses cases, son relief (voir `usa::haltes`, `suisse::haltes`).
use crate::gen::{Pays, Seed};
use crate::haichi::{potential, Placed, Set, Template};
use crate::hinagata::transform;
use crate::util::hash;
use crate::villages::{villes, Bati, Maquette, Sorte, Village};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Ou un lieu se pose.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Pose {
    /// Sur un sol a peu pres plat.
    Sol,
    /// Au bord de l'eau, la facade vers elle.
    Rive,
    /// Dans l'eau, la facade contre la rive.
    Large,
    /// D'une rive a l'autre d'une riviere.
    Pont,
    /// Au fond de la mer.
    Fond,
    /// Au bord d'un chemin de montagne.
    Chemin,
}

pub struct Halte {
    /// Le mot de la commande /localiser.
    pub mot: &'static str,
    pub sorte: Sorte,
    pub(crate) pose: Pose,
    pub(crate) batir: fn(u32, i32) -> Rc<Maquette>,
}

/// Une colonne de terrain, comme la voit un lieu.
#[derive(Clone, Copy)]
pub(crate) struct Terrain {
    pub h: i32,
    pub eau: i32,
    pub riviere: bool,
}

/// Les petits lieux d'un pays.
pub(crate) struct Semis {
    pub haltes: &'static [Halte],
    pub cases: Set,
    /// Le plus loin qu'un lieu s'etend de son milieu.
    pub portee: i32,
    pub terrain: fn(Seed, i32, i32) -> Terrain,
    pub contree: fn(Seed, i32, i32) -> Pays,
    /// Ce que le sol peut monter sous un lieu pose, en blocs.
    pub marge: fn(Pays) -> i32,
    /// Les ponts passent aussi les torrents, plus hauts que la mer.
    pub torrents: bool,
    /// La distance au chemin le plus proche.
    pub chemin: fn(Seed, i32, i32) -> f64,
    /// Une voie ferree passe la.
    pub voie: fn(Seed, [i32; 4]) -> bool,
}

/// Un sol ou poser un petit lieu : celui d'un pays, ou celui de la Terre.
pub(crate) struct Site<'a> {
    pub mer: i32,
    pub torrents: bool,
    pub col: &'a dyn Fn(i32, i32) -> Terrain,
    pub chemin: &'a dyn Fn(i32, i32) -> f64,
    pub marge: &'a dyn Fn(i32, i32) -> i32,
}

impl Site<'_> {
    /// Les cinq hauteurs d'un rectangle : le milieu, les quatre coins.
    fn assise(&self, r: [i32; 4]) -> [Terrain; 5] {
        let c = self.col;
        [c((r[0] + r[2]) / 2, (r[1] + r[3]) / 2), c(r[0], r[1]), c(r[2], r[1]), c(r[0], r[3]), c(r[2], r[3])]
    }

    /// Pose le lieu `h` autour de (x, z), s'il s'y trouve bien.
    pub(crate) fn poser(&self, h: &'static Halte, x: i32, z: i32, g: u32) -> Option<Village> {
        let (mer, col) = (self.mer, self.col);
        let mut ici = [x, z];
        let mut tour = (g >> 5 & 3) as u8;
        let mut long = 0;
        let mut eau = None;
        match h.pose {
            Pose::Sol => {}
            Pose::Fond => {
                if col(x, z).h > mer - 9 {
                    return None;
                }
            }
            Pose::Rive | Pose::Large => {
                // La rive la plus proche, dans un des quatre sens : la facade (z negatifs) regarde l'eau, ou la terre pour
                // ce qui se dresse au large.
                let pas = |t: u8| {
                    let d = transform([0, 0, -1], 0, t);
                    [d[0], d[2]]
                };
                let sec = |p: [i32; 2]| col(p[0], p[1]).h > mer + 1;
                if !sec(ici) {
                    return None;
                }
                let (t, k) = (0..4u8).filter_map(|t| {
                    let d = pas(t);
                    (4..72).step_by(4).find(|k| !sec([x + d[0] * k, z + d[1] * k])).map(|k| (t, k))
                }).min_by_key(|v| v.1)?;
                let d = pas(t);
                if h.pose == Pose::Large {
                    // Il faut de l'eau sous tout le batiment, et pas une simple mare ; sa facade se retourne.
                    let q = (h.batir)(g, 0);
                    let loin = k + q.dim[2] - 6;
                    if (k + 4..loin).step_by(4).any(|e| col(x + d[0] * e, z + d[1] * e).h >= mer) {
                        return None;
                    }
                    (tour, ici) = ((t + 2) & 3, [x + d[0] * (k - 5 + q.dim[2] / 2), z + d[1] * (k - 5 + q.dim[2] / 2)]);
                } else {
                    let recul = 12;
                    (tour, ici) = (t, [x + d[0] * (k - recul), z + d[1] * (k - recul)]);
                }
            }
            Pose::Chemin => {
                // Le chemin a moins de 120 blocs : on se pose juste a cote.
                let pres = (-30..=30i32).map(|k| x + k * 4).min_by(|a, b| (self.chemin)(*a, z).total_cmp(&(self.chemin)(*b, z)))?;
                if (self.chemin)(pres, z) > 8.0 {
                    return None;
                }
                ici = [pres + if g >> 7 & 1 == 0 { 15 } else { -15 }, z];
                // La facade regarde le chemin.
                tour = if ici[0] > pres { 3 } else { 1 };
                if transform([0, 0, -1], 0, tour)[0].signum() != (pres - ici[0]).signum() {
                    tour ^= 2;
                }
            }
            Pose::Pont => {
                // Une riviere a moins de 96 blocs, et ses deux rives en face l'une de l'autre.
                let lit = |x: i32, z: i32| {
                    let c = col(x, z);
                    c.h < c.eau && (c.eau == mer || self.torrents)
                };
                let (ex, ez) = (0..24i32).flat_map(|k| [(k * 6, 0), (-k * 6, 0), (0, k * 6), (0, -k * 6), (k * 4, k * 4), (-k * 4, k * 4)]).map(|d| (x + d.0, z + d.1)).find(|p| lit(p.0, p.1))?;
                let mieux = [(1, 0), (0, 1)].into_iter().filter_map(|(a, b)| {
                    let bord = |s: i32| (1..26).find(|k| (0..3).all(|e| !lit(ex + a * s * (k + e), ez + b * s * (k + e))));
                    bord(1).zip(bord(-1)).map(|(p, m)| (p + m, a, b, p, m))
                }).min()?;
                let (_, a, b, p, m) = mieux;
                long = p + m + 9;
                ici = [ex + a * (p - m) / 2, ez + b * (p - m) / 2];
                tour = if a != 0 { 1 } else { 0 };
                let (c1, c2) = (col(ex + a * (p + 3), ez + b * (p + 3)).h, col(ex - a * (m + 3), ez - b * (m + 3)).h);
                if (c1 - c2).abs() > if self.torrents { 6 } else { 3 } || long > 48 {
                    return None;
                }
                eau = Some(c1.max(c2).max(col(ex, ez).eau.max(mer) + 2));
            }
        }
        let q = (h.batir)(g, long);
        let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
        let c = [ici[0] - l / 2, ici[1] - p / 2];
        let r = [c[0], c[1], c[0] + l - 1, c[1] + p - 1];
        let sols = self.assise(r);
        let y = match h.pose {
            Pose::Pont => eau?,
            Pose::Large => mer,
            Pose::Fond => sols.iter().map(|c| c.h).min()?.max(3),
            _ => {
                let (bas, haut) = (sols.iter().map(|c| c.h).min()?, sols.iter().map(|c| c.h).max()?);
                let marge = (self.marge)(ici[0], ici[1]) + if h.pose == Pose::Rive { 3 } else { 0 };
                if haut - bas > marge || sols[0].h <= mer + 1 || h.pose != Pose::Rive && (bas <= mer || sols.iter().any(|c| c.riviere)) {
                    return None;
                }
                sols[0].h.max(mer + 1)
            }
        };
        let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
        let t = transform(hi, 0, tour);
        let origin = [r[0] - t[0].min(0), y - q.creux, r[1] - t[2].min(0)];
        if origin[1] < 3 || origin[1] + hi[1] >= crate::chunk::H as i32 - 2 {
            return None;
        }
        let pose = Placed { t: 0, origin, rot: tour, lo: [r[0], origin[1], r[1]], hi: [r[2], origin[1] + hi[1], r[3]], depth: 0, seed: g };
        let epouse = matches!(h.pose, Pose::Sol | Pose::Rive | Pose::Chemin) && q.creux == 0;
        let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: epouse }, maquette: q };
        Some(Village { sorte: &h.sorte, site: [ici[0], y, ici[1]], batis: vec![bati], rues: vec![], lampes: vec![] })
    }
}

type Cle = (u32, Seed, i32, i32);
thread_local! {
    static VUS: RefCell<HashMap<Cle, Option<Rc<Village>>>> = RefCell::default();
}

impl Semis {
    /// Pose le lieu `h` autour de (x, z), s'il s'y trouve bien.
    fn poser(&self, seed: Seed, h: &'static Halte, x: i32, z: i32, g: u32) -> Option<Village> {
        let site = Site { mer: seed.sea(), torrents: self.torrents, col: &|x, z| (self.terrain)(seed, x, z), chemin: &|x, z| (self.chemin)(seed, x, z), marge: &|x, z| (self.marge)((self.contree)(seed, x, z)) };
        site.poser(h, x, z, g)
    }

    fn de_la_case(&self, seed: Seed, gx: i32, gz: i32) -> Option<Rc<Village>> {
        if let Some(v) = VUS.with(|c| c.borrow().get(&(self.cases.salt as u32, seed, gx, gz)).cloned()) {
            return v;
        }
        let (cx, cz) = potential(seed.n, &self.cases, gx * self.cases.spacing, gz * self.cases.spacing);
        let (x, z) = (cx * 16 + 8, cz * 16 + 8);
        let g = hash(x, 0x7B1, z, seed.n);
        let p = (self.contree)(seed, x, z);
        // Au sort parmi ceux qui veulent cette contree ; si le premier n'y tient pas, le suivant essaie.
        let veulent: Vec<&'static Halte> = self.haltes.iter().filter(|h| h.sorte.contrees.contains(&p)).collect();
        let n = veulent.len();
        let v = (0..n).find_map(|k| self.poser(seed, veulent[(g as usize + k) % n], x, z, g >> 3)).filter(|v| {
            // Jamais sur une ville ni sur la voie du train.
            let b = &v.batis[0].pose;
            !(self.voie)(seed, [b.lo[0] - 6, b.lo[2] - 6, b.hi[0] + 6, b.hi[2] + 6]) &&
            villes(seed, b.lo[0] - 12, b.lo[2] - 12, b.hi[0] + 12, b.hi[2] + 12).iter().all(|o| !o.batis.iter().any(|o| o.pose.lo[0] - 12 <= b.hi[0] && o.pose.hi[0] + 12 >= b.lo[0] && o.pose.lo[2] - 12 <= b.hi[2] && o.pose.hi[2] + 12 >= b.lo[2]) && !o.tient(v.site[0], v.site[2], 40))
        });
        let v = v.map(Rc::new);
        VUS.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() > 1024 {
                c.clear();
            }
            c.insert((self.cases.salt as u32, seed, gx, gz), v.clone());
        });
        v
    }

    /// Les petits lieux qui touchent ce rectangle de colonnes. Un lieu de rive ou de pont peut glisser loin de sa case.
    pub(crate) fn autour(&self, seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
        let (pas, m) = (self.cases.spacing * 16, self.portee + 8);
        let loin = m + 150;
        let mut out = Vec::new();
        for gz in (z0 - loin).div_euclid(pas)..=(z1 + loin).div_euclid(pas) {
            for gx in (x0 - loin).div_euclid(pas)..=(x1 + loin).div_euclid(pas) {
                let Some(v) = self.de_la_case(seed, gx, gz) else { continue };
                let b = &v.batis[0].pose;
                if x1 >= b.lo[0] - 8 && x0 <= b.hi[0] + 8 && z1 >= b.lo[2] - 8 && z0 <= b.hi[2] + 8 {
                    out.push(v);
                }
            }
        }
        out
    }

    /// Le lieu de ce nom le plus proche, a `r` blocs au plus.
    pub(crate) fn chercher(&self, seed: Seed, mot: &str, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
        let h = self.haltes.iter().find(|h| h.mot == mot)?;
        let pas = self.cases.spacing * 16;
        let (gx, gz) = (x.div_euclid(pas), z.div_euclid(pas));
        let mut mieux: Option<(i64, [i32; 3])> = None;
        for k in 0..=r / pas + 1 {
            for (a, b) in (-k..=k).flat_map(|a| (-k..=k).map(move |b| (a, b))).filter(|(a, b)| a.abs().max(b.abs()) == k) {
                if let Some(v) = self.de_la_case(seed, gx + a, gz + b).filter(|v| std::ptr::eq(v.sorte, &h.sorte)) {
                    let d = ((v.site[0] - x) as i64).pow(2) + ((v.site[2] - z) as i64).pow(2);
                    if d <= (r as i64).pow(2) && mieux.is_none_or(|m| d < m.0) {
                        mieux = Some((d, v.site));
                    }
                }
            }
            if mieux.is_some_and(|(d, _)| d <= (((k - 1).max(0) * pas) as i64).pow(2)) {
                break;
            }
        }
        mieux.map(|m| m.1)
    }
}
