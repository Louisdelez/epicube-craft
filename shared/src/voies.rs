//! Le chemin de fer (lot H11). D'une ville a sa voisine court une vieille voie : du ballast dans la plaine, des
//! treteaux de bois au-dessus des creux et des rivieres, un tunnel boise sous les collines, une gare a chaque bout. Il y
//! manque des rails par endroits : les poser tous relie les deux villes, et le train repart (voir `server::horaires`).
//! Tout se calcule : une voie est la meme pour tous, d'ou qu'on la regarde.
//!
//! Le moteur est commun a tous les pays : chacun donne ses `Lignes` (son relief, sa gare, ses ponts de bois ou ses
//! viaducs de pierre, et la ligne de montagne qui part d'une ville vers une cime). Voir `usa::voies`, `suisse::voies`.
use crate::villages::{self, Bati, Lampe, Maquette, Sorte, Village};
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

/// Une voie se nomme par la case de sa premiere ville et son sens : 0 vers l'est, 1 vers le sud, 2 vers une cime.
pub type Nom = (i32, i32, u8);

/// Les lignes d'un pays : ses trains, et ce qui les porte.
pub struct Lignes {
    /// Le sol et l'eau d'une colonne.
    pub(crate) terrain: fn(Seed, i32, i32) -> (i32, i32),
    /// La petite gare d'une ligne ; son entree regarde le quai.
    pub(crate) gare: fn(u32) -> Rc<Maquette>,
    /// Le bois des treteaux et du boisage.
    pub(crate) bois: w::Essence,
    /// Un pont est un viaduc, tout en arches de cette famille de pierre.
    pub(crate) pierre: Option<usize>,
    /// La ligne qui part de la ville de cette case vers une cime.
    pub(crate) montagne: Option<fn(Seed, i32, i32) -> Option<Voie>>,
    /// Les trains et les bateaux partent a l'heure pile, et on y monte avec un billet.
    pub horaire: bool,
}

/// Les lignes du pays de cette graine.
pub fn lignes(seed: Seed) -> Option<&'static Lignes> {
    crate::terre::nation(seed.terre)?.lignes
}

pub struct Voie {
    pub nom: Nom,
    /// Chaque rail, d'un bout a l'autre.
    pub pts: Vec<[i32; 3]>,
    /// Les trous : du rail `a` au rail `b`, compris.
    pub manques: Vec<[usize; 2]>,
    /// Le milieu des deux villes.
    pub villes: [[i32; 3]; 2],
    pub(crate) gares: Vec<Rc<Village>>,
    pub boite: [i32; 4],
}

/// La gare, comme les petits lieux, a sa sorte.
static GARE: Sorte = Sorte { nom: "gare", contrees: &[], part: 1, rue: [GRAVEL, GRAVEL], lampe: Lampe::Aucune, marche: None, plat: None, nation: false, batir: |_| {} };

/// Les rails droits et plats devant chaque gare.
pub const QUAI: usize = 16;

thread_local! {
    static VUES: RefCell<HashMap<(Seed, Nom), Option<Rc<Voie>>>> = RefCell::default();
}

/// L'horaire d'une ligne : l'un part d'un bout, puis, une demi-periode plus tard, de l'autre. Tout est en ticks du jour
/// (24 000 par jour) : les heures sont les memes tous les jours, et pour tous.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Horaire {
    pub periode: f64,
    pub decalage: f64,
    /// Ce que dure un trajet.
    pub trajet: f64,
}

impl Horaire {
    pub fn de(trajet: f64, g: u32) -> Horaire {
        let periode = [250.0, 500.0, 1000.0, 2000.0, 3000.0, 4000.0, 6000.0, 8000.0, 12000.0].into_iter().find(|p| p / 2.0 >= trajet * 1.1 + 25.0).unwrap_or(24000.0);
        Horaire { periode, decalage: (g % 6) as f64 * 500.0, trajet: trajet.min(periode / 2.0) }
    }

    /// Ou en est la ligne a cette heure : (la part du chemin, le sens, l'attente avant de partir).
    pub fn etat(&self, t: f64) -> (f64, f64, f64) {
        let (demi, phase) = (self.periode / 2.0, (t - self.decalage).rem_euclid(self.periode));
        let (sens, phase) = if phase < demi { (1.0, phase) } else { (-1.0, phase - demi) };
        let part = (phase / self.trajet).min(1.0);
        let place = if sens > 0.0 { part } else { 1.0 - part };
        if part < 1.0 { (place, sens, 0.0) } else { (place, -sens, demi - phase) }
    }

    /// Le temps qui reste avant le prochain depart de ce bout (0 : le premier).
    pub fn prochain(&self, bout: usize, t: f64) -> f64 {
        (self.decalage + bout as f64 * self.periode / 2.0 - t).rem_euclid(self.periode)
    }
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

    /// La pente a cet endroit, en degres, dans le sens des numeros croissants.
    pub fn pente(&self, s: f64) -> f64 {
        let n = self.pts.len() - 1;
        let y = |s: f64| self.pts[(s.round().max(0.0) as usize).min(n)][1] as f64;
        ((y(s + 3.0) + y(s + 2.0) - y(s - 2.0) - y(s - 3.0)) / 10.0).atan().to_degrees()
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
    let v = lignes(seed).and_then(|l| if nom.2 == 2 { l.montagne.and_then(|f| f(seed, nom.0, nom.1)) } else { tracer(seed, l, nom) }).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 128 {
            c.clear();
        }
        c.insert((seed, nom), v.clone());
    });
    v
}

fn tracer(seed: Seed, l: &Lignes, nom: Nom) -> Option<Voie> {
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
        let (h, niveau) = (l.terrain)(seed, p[0], p[1]);
        eau = if h < niveau { eau + 1 } else { 0 };
        if eau > 70 {
            return None;
        }
        sol.push(h.max(niveau + 2) + 1);
    }
    let (ya, yb) = (a.site[1] + 1, b.site[1] + 1);
    for k in 0..QUAI {
        sol[k] = ya;
        sol[n - 1 - k] = yb;
    }
    let ys = profil(&plan, &sol, 0.25)?;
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
        gare(l, sens, p, v.site[1], hash(p[0], 0x7C4, p[2], seed.n))
    };
    let gares = vec![Rc::new(tete(0, &a)), Rc::new(tete(1, &b))];
    let bornes = |k: usize| (pts.iter().map(|p| p[k]).min().unwrap_or(0), pts.iter().map(|p| p[k]).max().unwrap_or(0));
    let ((x0, x1), (z0, z1)) = (bornes(0), bornes(2));
    Some(Voie { nom, pts, manques, villes: [a.site, b.site], gares, boite: [x0 - 14, z0 - 14, x1 + 14, z1 + 14] })
}

/// Les hauteurs d'une voie qui suit `plan` au plus pres du sol `sol`, sans jamais monter de plus de `pente` par rail ;
/// ses deux quais sont plats, ses virages aussi. None : la pente ne suffit pas.
pub(crate) fn profil(plan: &[[i32; 2]], sol: &[i32], pente: f32) -> Option<Vec<i32>> {
    let n = plan.len();
    let (ya, yb) = (sol[0], sol[n - 1]);
    // Entre le plus haut et le plus bas des profils qui respectent la pente.
    let balayer = |haut: bool| {
        let mut t: Vec<f32> = sol.iter().map(|y| *y as f32).collect();
        let garde = |v: &mut f32, o: f32| *v = if haut { v.max(o - pente) } else { v.min(o + pente) };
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
    let long = (n - 2 * QUAI) as f32 * pente;
    if (ya - yb).abs() as f32 > long {
        return None;
    }
    let mut ys: Vec<i32> = (0..n).map(|i| {
        let m = haut[i] * 0.6 + bas[i] * 0.4;
        let (da, db) = ((i as f32 - QUAI as f32).max(0.0) * pente, ((n - 1 - i) as f32 - QUAI as f32).max(0.0) * pente);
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
    Some(ys)
}

/// La gare : son entree donne sur le quai. `y` : le sol ou elle se pose.
pub(crate) fn gare(l: &Lignes, sens: u8, p: [i32; 3], y: i32, g: u32) -> Village {
    let q = (l.gare)(g);
    // La facade (z negatifs) regarde le rail : il est du cote des z negatifs (vers l'est) ou des x negatifs (vers le sud).
    let rot = (0..4u8).find(|r| {
        let d = transform([0, 0, -1], 0, *r);
        [d[0], d[2]] == if sens == 0 { [0, -1] } else { [-1, 0] }
    }).unwrap_or(0);
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, rot);
    let (long, pr) = if sens == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
    let coin = if sens == 0 { [p[0] - long / 2, p[2] + 2] } else { [p[0] + 2, p[2] - pr / 2] };
    let origin = [coin[0] - t[0].min(0), y - q.creux, coin[1] - t[2].min(0)];
    let pose = Placed { t: 0, origin, rot, lo: [coin[0], origin[1], coin[1]], hi: [coin[0] + long - 1, origin[1] + hi[1], coin[1] + pr - 1], depth: 0, seed: g };
    let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: true }, maquette: q };
    Village { sorte: &GARE, site: [p[0], y, p[2]], batis: vec![bati], rues: vec![], lampes: vec![] }
}

/// Une gare dont le milieu est en `c` et dont la facade regarde vers `vers` ; `y` : la hauteur de son plancher.
pub(crate) fn gare_a(q: Rc<Maquette>, vers: [i32; 2], c: [i32; 2], y: i32, g: u32) -> Village {
    let rot = (0..4u8).find(|r| {
        let d = transform([0, 0, -1], 0, *r);
        [d[0], d[2]] == vers
    }).unwrap_or(0);
    let hi = [q.dim[0] - 1, q.dim[1] - 1, q.dim[2] - 1];
    let t = transform(hi, 0, rot);
    let (lx, lz) = (t[0].abs(), t[2].abs());
    let coin = [c[0] - lx / 2, c[1] - lz / 2];
    let origin = [coin[0] - t[0].min(0), y - q.creux, coin[1] - t[2].min(0)];
    let pose = Placed { t: 0, origin, rot, lo: [coin[0], origin[1], coin[1]], hi: [coin[0] + lx, origin[1] + hi[1], coin[1] + lz], depth: 0, seed: g };
    let bati = Bati { pose, gabarit: Template { lo: [0; 3], hi, conns: &[], rigid: true, beard: true }, maquette: q };
    Village { sorte: &GARE, site: [c[0], y, c[1]], batis: vec![bati], rues: vec![], lampes: vec![] }
}

/// Les voies dont la boite touche ce rectangle.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Voie>> {
    let Some((l, pas)) = lignes(seed).zip(villages::urbanisme(seed).map(|u| u.cases.spacing * 16)) else { return vec![] };
    let sens = if l.montagne.is_some() { 3 } else { 2 };
    let mut out = Vec::new();
    for gz in (z0 - 30).div_euclid(pas) - 1..=(z1 + 30).div_euclid(pas) {
        for gx in (x0 - 30).div_euclid(pas) - 1..=(x1 + 30).div_euclid(pas) {
            out.extend((0..sens).filter_map(|s| voie(seed, (gx, gz, s))).filter(|v| v.boite[0] <= x1 && v.boite[2] >= x0 && v.boite[1] <= z1 && v.boite[3] >= z0));
        }
    }
    out
}

/// Une voie (ou sa gare) passe-t-elle dans ce rectangle ?
pub fn pres(seed: Seed, r: [i32; 4]) -> bool {
    autour(seed, r[0], r[1], r[2], r[3]).iter().any(|v| v.touche(r))
}

impl Voie {
    pub(crate) fn touche(&self, r: [i32; 4]) -> bool {
        self.pts.iter().any(|p| p[0] >= r[0] && p[2] >= r[1] && p[0] <= r[2] && p[2] <= r[3])
            || self.gares.iter().any(|g| g.batis[0].pose.lo[0] <= r[2] && g.batis[0].pose.hi[0] >= r[0] && g.batis[0].pose.lo[2] <= r[3] && g.batis[0].pose.hi[2] >= r[1])
    }
}

/// Pose sur ce chunk la voie `v` : le lit, les treteaux, les tunnels, les rails.
pub(crate) fn poser(c: &mut Chunk, seed: Seed, v: &Voie, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    if v.boite[0] > x0 + 15 || v.boite[2] < x0 || v.boite[1] > z0 + 15 || v.boite[3] < z0 {
        return;
    }
    let Some(l) = lignes(seed) else { return };
    let (poutre, pont) = (w::log(l.bois), w::planks(l.bois));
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
            if let Some(p) = l.pierre.filter(|_| treteau) {
                // Le viaduc : une pile tous les dix rails, une arche entre deux ; rien ne tombe sur la voie d'en dessous.
                let (bl, k) = (ishi::block(p), i % 10);
                let fond = match k.min(10 - k) {
                    0 => h + 1,
                    1 => lit - 4,
                    2 => lit - 2,
                    _ => lit - 1,
                };
                let sous = v.sous(x, z, lit).map_or(h + 1, |y| y + 6);
                for y in fond.max(sous).max(h + 1)..=lit {
                    c.set(lx, y as usize, lz, bl);
                }
                if o != 0 && k % 5 == 0 && trou.is_none() {
                    // Le parapet, hors du passage.
                    c.set(lx, lit as usize, lz, bl);
                }
            } else if treteau {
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
    /// La voie qui passe sous celle-ci, tout pres de cette colonne : la hauteur de son rail (une spirale se croise).
    fn sous(&self, x: i32, z: i32, lit: i32) -> Option<i32> {
        if self.nom.2 != 2 {
            return None;
        }
        self.pts.iter().filter(|p| (p[0] - x).abs() <= 2 && (p[2] - z).abs() <= 2 && p[1] + 5 < lit).map(|p| p[1]).max()
    }

    fn long_x(&self, i: usize) -> bool {
        let j = if i + 1 < self.pts.len() { i } else { i - 1 };
        self.pts[j][0] != self.pts[j + 1][0]
    }
}

