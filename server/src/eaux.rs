//! L'eau, la lave et le petrole du monde, avec de vrais volumes (le moteur est dans `science::nappe`).
//!
//! - Une case dit sa hauteur au centimetre (voir `shared::liquide`) : un centimetre, c'est un seau de dix litres.
//! - Une eau naturelle d'au moins `GRANDE` cases ne baisse pas quand on y puise : la mer, un lac, une riviere. Une mare se vide.
//! - Seul ce qui bouge se calcule ; le reste dort dans les cases. Un bloc pose ou ote eveille l'eau qui le touche.
//! - La lave fait croute et finit en roche ; l'eau qu'elle touche part en vapeur, et emporte sa chaleur. Deux fois et demie plus lourde,
//!   elle passe sous l'eau et la pousse de cote.
//! - Le petrole, plus leger, flotte : la surface de l'eau est son sol. L'eau passe sous lui et le souleve, case par case ; la lave aussi, et
//!   l'allume (voir `feu`). Il sort des terres qui en sont gorgees.
//! - L'eau d'une flaque s'evapore et rentre dans la terre ; la pluie la refait.
use super::*;
use crate::world::World;
use shared::science::nappe::{self, refroidie, Case, Lieu, Nappe, Puits};
use rustc_hash::{FxHashMap, FxHashSet};
use shared::blocks::B;
use shared::liquide::{self as lq, BRUT};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

type P3 = [i32; 3];
/// Ce qui coule, du plus leger au plus lourd : chacun se montre avant celui qui peut prendre sa place.
const TOUS: [B; 3] = [BRUT, WATER, LAVA];
/// Combien de pas on attend que le monde montre le petrole qui a touche le feu, et qu'il ait de l'air.
const MECHE: u8 = 30;
/// Tant de metres cubes d'un seul tenant, et une eau naturelle ne se vide plus.
const GRANDE: usize = 2000;
/// Tous les combien de ticks le monde montre ce qui coule.
const MONTRE: u64 = 4;
/// Sous tant de centimetres, l'eau passe entre les herbes sans les arracher.
const HERBE: i32 = 10;
/// Au-dela de tant de puits en mouvement, le moteur va par pas deux fois plus longs.
const FOULE: usize = 5000;

fn add(p: P3, d: P3) -> P3 {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}
const SIX: [P3; 6] = [[0, -1, 0], [0, 1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
const COTES: [P3; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

/// Une case de lave mesuree.
#[derive(Clone, Copy, Debug)]
pub struct Lave {
    /// Sa hauteur ici, et celle de toute la coulee a cet endroit (m).
    pub v: f32,
    pub epais: f32,
    /// La part encore liquide, a cet instant (s du monde).
    pub liquide: f32,
    pub quand: f64,
    /// L'eau l'a touchee : mince, elle fait du verre.
    pub trempe: bool,
}
impl Lave {
    fn part(&self, t: f64) -> f64 {
        refroidie(self.epais as f64, self.liquide as f64, 0.0, (t - self.quand).max(0.0))
    }
}

#[derive(Default)]
struct Memo {
    grandes: FxHashSet<P3>,
    petites: FxHashSet<P3>,
}

#[derive(Default)]
pub struct Eaux {
    /// Les cases que d'autres viennent de changer, et le liquide qu'un bloc y a chasse.
    pub brut: Vec<P3>,
    pub chasse: Vec<(P3, B, u8)>,
    /// Les cases qu'un liquide vient de prendre a un autre, ou de lui rendre, et lequel.
    cedees: Vec<(P3, B)>,
    /// Le petrole dont l'eau, dessous, vient de monter ou de baisser.
    portees: Vec<P3>,
    /// Le petrole qui vient de toucher un feu ou la lave.
    pub allume: Vec<(P3, u8)>,
    /// Les terres gorgees de petrole que le monde vient de charger.
    pub suintements: Vec<P3>,
    eau: Nappe,
    lave: Nappe,
    huile: Nappe,
    memo: RefCell<Memo>,
    filets: FxHashMap<P3, (B, u64)>,
    pub laves: FxHashMap<P3, Lave>,
    /// L'age du monde (s), au rythme de son echelle du temps.
    pub temps: f64,
    /// L'eau et la lave qui se touchent.
    contacts: FxHashSet<(P3, P3)>,
}
impl Eaux {
    fn nappe(&self, b: B) -> &Nappe {
        match b {
            WATER => &self.eau,
            LAVA => &self.lave,
            _ => &self.huile,
        }
    }
}

/// Ce que le moteur a fait pendant un tick.
#[derive(Default)]
pub struct Coulee {
    /// Ou de l'eau s'abat, et de combien (m3).
    pub plouf: Vec<([f64; 3], f64)>,
    pub ecrits: Vec<(P3, B, u8)>,
    /// La lave devenue roche : sa hauteur, et si l'eau l'a saisie.
    pub roche: Vec<(P3, f64, bool)>,
}

struct Vue<'a> {
    w: &'a World,
    b: B,
    memo: &'a RefCell<Memo>,
    laves: &'a FxHashMap<P3, Lave>,
    temps: f64,
    /// L'eau, pour ce qui flotte dessus.
    dessous: Option<&'a Nappe>,
}
impl Vue<'_> {
    fn naturel(&self, p: P3) -> Option<bool> {
        self.w.get(p).map(|(b, m)| lq::naturel(b, m) && b == self.b || self.b == WATER && b != WATER && self.w.wet(p))
    }
    /// Cette eau naturelle fait-elle partie d'une grande ?
    fn grande(&self, p: P3) -> bool {
        let mut memo = self.memo.borrow_mut();
        if memo.grandes.contains(&p) {
            return true;
        }
        if memo.petites.contains(&p) {
            return false;
        }
        let (mut vus, mut file) = (FxHashSet::default(), VecDeque::from([p]));
        vus.insert(p);
        let mut bord = false;
        while let Some(c) = file.pop_front() {
            for d in SIX {
                let q = add(c, d);
                match self.naturel(q) {
                    None => bord = true,
                    Some(true) if vus.insert(q) => file.push_back(q),
                    _ => {}
                }
            }
            if vus.len() >= GRANDE || bord && vus.len() > 200 {
                memo.grandes.extend(vus);
                return true;
            }
        }
        memo.petites.extend(vus);
        false
    }
}
impl Lieu for Vue<'_> {
    fn case(&self, p: P3) -> Case {
        let Some((x, m)) = self.w.get(p) else { return Case::Mur };
        if x == self.b {
            if lq::mesure(x, m) {
                return match self.laves.get(&p).filter(|_| x == LAVA) {
                    Some(l) => Case::Repos(l.v as f64, l.part(self.temps)),
                    None => Case::Repos(lq::hauteur(x, m), 1.0 - lq::croute(x, m) as f64 / 6.0),
                };
            }
            if lq::filet(x, m).is_some() {
                return Case::Libre;
            }
            if !lq::naturel(x, m) {
                return Case::Repos(lq::hauteur(x, m), 1.0);
            }
            return if self.grande(p) { Case::Reserve } else { Case::Repos(pleine(self.w, p, x), 1.0) };
        }
        if self.b != LAVA && self.w.wet(p) {
            return if self.b == WATER && self.grande(p) { Case::Reserve } else { Case::Mur };
        }
        if lq::entre(self.b, x) {
            Case::Libre
        } else {
            Case::Mur
        }
    }
    fn voisine(&self, p: P3, sens: usize) -> P3 {
        let d = [[1, 0], [-1, 0], [0, 1], [0, -1]][sens];
        let q = [p[0] + d[0], p[1], p[2] + d[1]];
        if self.w.vit(q) { q } else { self.w.place_vivante(q).unwrap_or(q) }
    }
    fn crible(&self, p: P3) -> bool {
        self.b != LAVA && self.w.get(p).is_some_and(|(b, _)| shared::woods::is_leaves(b))
    }
    fn creux(&self, p: P3) -> Option<f64> {
        let eau = self.dessous?;
        let q = add(p, [0, -1, 0]);
        if self.w.wet(q) {
            return Some(1.0 - lq::RASE);
        }
        let (b, m) = self.w.get(q).filter(|(b, m)| *b != self.b && lq::liquide(*b) && lq::filet(*b, *m).is_none())?;
        // La vraie surface de l'eau qui bouge ; sinon, celle que dit sa case.
        let h = eau.tient(q).filter(|_| b == WATER).map_or_else(|| lq::hauteur(b, m), |x| x.surface() - q[1] as f64);
        Some((1.0 - h).clamp(-0.3, 1.0))
    }
}
/// La hauteur d'une eau naturelle : pleine sous une autre, un peu rase en surface.
fn pleine(w: &World, p: P3, b: B) -> f64 {
    if w.get(add(p, [0, 1, 0])).is_some_and(|(a, am)| a == b && lq::hauteur(a, am) > 0.0) { 1.0 } else { lq::RASE }
}

/// Note ce que ce puits doit montrer.
fn noter(w: &World, b: B, temps: f64, trempes: &FxHashMap<P3, Lave>, x: &Puits, de: i32, out: &mut Vec<(P3, B, u8)>, laves: &mut Vec<(P3, Option<Lave>)>) {
    for k in 0..(de.max(x.montre) + 99) / 100 {
        let q = add(x.p, [0, k, 0]);
        let Some((c, m)) = w.get(q) else { continue };
        let veut = (x.montre - k * 100).clamp(0, 100);
        if c == b {
            if b == LAVA {
                let l = (veut > 0).then(|| Lave { v: veut as f32 / 100.0, epais: x.v as f32, liquide: x.liquide as f32, quand: temps, trempe: trempes.get(&q).is_some_and(|l| l.trempe) });
                let neuf = l.map_or((AIR, 0), |_| (LAVA, lq::lave(veut, x.liquide)));
                laves.push((q, l));
                if neuf != (c, m) && !(veut == 0 && lq::filet(c, m).is_some()) {
                    out.push((q, neuf.0, neuf.1));
                }
                continue;
            }
            let a = if lq::mesure(c, m) { (m - lq::CM) as i32 } else if lq::naturel(c, m) { (pleine(w, q, c) * 100.0).round() as i32 } else { (lq::hauteur(c, m) * 100.0).round() as i32 };
            if a != veut || !lq::mesure(c, m) && !lq::naturel(c, m) && lq::filet(c, m).is_none() {
                out.push(if veut == 0 { (q, AIR, 0) } else { (q, b, lq::eau(veut)) });
            }
        } else if veut > 0 && lq::entre(b, c) {
            if b == LAVA {
                laves.push((q, Some(Lave { v: veut as f32 / 100.0, epais: x.v as f32, liquide: x.liquide as f32, quand: temps, trempe: false })));
                out.push((q, LAVA, lq::lave(veut, x.liquide)));
            } else if c == AIR || c == blocks::FIRE || veut > HERBE || b == BRUT || lq::liquide(c) {
                out.push((q, b, lq::eau(veut)));
            }
        }
    }
}

impl World {
    pub fn eaux_dorment(&self) -> bool {
        let e = &self.eaux;
        e.brut.is_empty() && e.chasse.is_empty() && e.cedees.is_empty() && e.portees.is_empty() && e.allume.is_empty() && e.suintements.is_empty() && e.filets.is_empty() && TOUS.iter().all(|b| e.nappe(*b).vide())
    }
    /// Combien de puits bougent.
    #[cfg(test)]
    pub fn eaux_actives(&self) -> usize {
        TOUS.iter().map(|b| self.eaux.nappe(*b).actifs()).sum()
    }

    /// L'eau mesuree d'une colonne qu'on vient de relire reprend son cours, et la terre gorgee de petrole fait sa flaque.
    pub fn reveiller_les_eaux(&mut self, c: &shared::chunk::Chunk, key: (i32, i32)) {
        for s in 0..shared::chunk::H / 16 {
            if c.b.may_hold(s, |b| b == shared::apport::SUINTEMENT) {
                let neuves = (s * 4096..(s + 1) * 4096).filter(|i| c.b[*i] == shared::apport::SUINTEMENT && c.m[*i] & 1 == 0);
                self.eaux.suintements.extend(neuves.map(|i| [key.0 * 16 + (i % 16) as i32, (i / 256) as i32, key.1 * 16 + ((i / 16) % 16) as i32]));
            }
            if c.b.may_hold(s, lq::liquide) && c.m.may_hold(s, |m| m > lq::CM) {
                for i in s * 4096..(s + 1) * 4096 {
                    let (x, z, y) = ((i % 16) as i32, ((i / 16) % 16) as i32, (i / 256) as i32);
                    let dessus = (i + 256 < shared::chunk::H * 256).then(|| (c.b[i + 256], c.m[i + 256]));
                    self.reveiller_case((c.b[i], c.m[i]), [key.0 * 16 + x, y, key.1 * 16 + z], dessus);
                }
            }
        }
    }
    /// Ce cube vient de se charger : l'eau mesuree qui attendait contre lui, ou au-dessus, comme devant un mur, reprend son cours.
    pub fn reveiller_le_bord(&mut self, k: P3) {
        for (sens, d) in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, 1, 0]].into_iter().enumerate() {
            let n = add(k, d);
            let Some(c) = self.chunks.get(&(n[0], n[2])).map(|c| &c.c).filter(|c| c.a_le_cube(n[1])) else { continue };
            let s = (n[1] - c.bas) as usize;
            if !c.b.may_hold(s, lq::liquide) || !c.m.may_hold(s, |m| m > lq::CM) {
                continue;
            }
            for i in 0..256 {
                let (u, v) = (i % 16, i / 16);
                // La face de ce voisin qui touche le cube.
                let q = [[0, u, v], [15, u, v], [u, v, 0], [u, v, 15], [u, 0, v]][sens];
                let p = [n[0] * 16 + q[0], n[1] * 16 + q[1], n[2] * 16 + q[2]];
                if c.at(q[0] as usize, p[1], q[2] as usize).is_some_and(|(b, m)| lq::mesure(b, m)) {
                    self.eaux.brut.push(p);
                }
            }
        }
    }
    pub fn reveiller_case(&mut self, (b, m): (B, u8), p: P3, dessus: Option<(B, u8)>) {
        if lq::filet(b, m).is_some() && m != 8 && m != lq::CHUTE || lq::mesure(b, m) && dessus.is_none_or(|d| d.0 != b) {
            self.eaux.brut.push(p);
        }
    }

    /// Travaille sur la nappe de ce liquide ; ce qu'elle a a montrer s'ecrit dans le monde.
    fn avec_nappe<R>(&mut self, b: B, f: impl FnOnce(&mut Nappe, &Vue, &mut dyn FnMut(&Puits, i32)) -> R) -> R {
        let mut e = std::mem::take(&mut self.eaux);
        let (mut out, mut lav) = (Vec::new(), Vec::new());
        let r = {
            let Eaux { eau, lave, huile, memo, laves, temps, .. } = &mut e;
            let (n, dessous) = match b {
                WATER => (eau, None),
                LAVA => (lave, None),
                _ => (huile, Some(&*eau)),
            };
            let v = Vue { w: self, b, memo, laves, temps: *temps, dessous };
            f(n, &v, &mut |x, de| noter(self, b, v.temps, v.laves, x, de, &mut out, &mut lav))
        };
        for (p, l) in lav {
            match l {
                Some(l) => e.laves.insert(p, l),
                None => e.laves.remove(&p),
            };
        }
        self.eaux = e;
        for (p, b, m) in out {
            self.ecrire_liquide(p, b, m);
        }
        r
    }
    /// Le moteur ecrit : personne n'a touche a l'eau, c'est elle qui bouge.
    pub fn ecrire_liquide(&mut self, p: P3, b: B, m: u8) {
        let avant = self.get(p);
        let dessus = add(p, [0, 1, 0]);
        self.eaux_coulent = true;
        self.set(p, b, m);
        // Le feu court a la surface du petrole : il monte et descend avec elle.
        if b != BRUT && avant.is_some_and(|x| x.0 == BRUT) && self.get(dessus).is_some_and(|x| x.0 == blocks::FIRE) {
            self.set(dessus, AIR, 0);
            let sous = add(p, [0, -1, 0]);
            self.eaux.allume.push((if b == AIR { sous } else { dessus }, MECHE));
            // L'herbe qu'il couvrait a brule avec lui.
            if b == AIR && self.get(sous).is_some_and(|x| x.0 == blocks::GRASS) {
                self.set(sous, blocks::DIRT, 0);
            }
        }
        self.eaux_coulent = false;
        match avant {
            // Le plus lourd prend la place ; l'autre passe ailleurs.
            Some((a, am)) if a != b && lq::liquide(a) && lq::liquide(b) => {
                if lq::hauteur(a, am) > 0.0 {
                    self.eaux.chasse.push((p, a, am));
                }
                self.eaux.cedees.push((p, b));
            }
            Some((LAVA, _)) if b == AIR => self.eaux.cedees.push((p, LAVA)),
            // L'eau qui arrive ou s'en va change le sol et les murs du petrole d'a cote.
            Some((a, _)) if (a == WATER) != (b == WATER) && b != BRUT && self.petrole_pres(p) => self.eaux.cedees.push((p, WATER)),
            Some((WATER, _)) if self.get(dessus).is_some_and(|x| x.0 == BRUT) => self.eaux.portees.push(dessus),
            Some((blocks::FIRE, _)) if b == BRUT => self.eaux.allume.push((p, MECHE)),
            _ => {}
        }
        if lq::liquide(b) {
            for d in SIX {
                let q = add(p, d);
                match (b, self.get(q).unwrap_or((AIR, 0))) {
                    (WATER, (LAVA, _)) => {
                        self.eaux.contacts.insert((p, q));
                    }
                    (LAVA, (WATER, _)) => {
                        self.eaux.contacts.insert((q, p));
                    }
                    (LAVA, (BRUT, _)) => self.eaux.allume.push((q, MECHE)),
                    (BRUT, (x, xm)) if matches!(x, LAVA | blocks::FIRE | blocks::ONIBI) || shared::tamashii::is_irori(x) && xm & 1 == 1 => self.eaux.allume.push((p, MECHE)),
                    _ => {}
                }
            }
        }
    }
    /// Du petrole touche-t-il cette case, par le dessus ou par un cote ?
    fn petrole_pres(&self, p: P3) -> bool {
        self.eaux.huile.connait(p) || SIX[1..].iter().any(|d| self.get(add(p, *d)).is_some_and(|x| x.0 == BRUT))
    }
    /// Par ou s'en va un liquide dont on vient de prendre la place : le petrole, droit au-dessus de ce qui passe sous lui ; un autre, par les
    /// cotes, puis par le dessus ; enferme, au plus pres de la.
    fn issues(&self, p: P3, b: B) -> Vec<P3> {
        let ici = |q: &P3| self.get(*q).map_or(blocks::BEDROCK, |x| x.0);
        let libre = |q: &P3| ici(q) == b || lq::entre(b, ici(q));
        let plus_lourd = |q: &P3| lq::liquide(ici(q)) && lq::entre(ici(q), b);
        if b == BRUT && plus_lourd(&p) {
            let haut = (1..64).map(|k| add(p, [0, k, 0])).find(|q| !plus_lourd(q));
            if let Some(q) = haut.filter(libre) {
                return vec![q];
            }
        }
        let cotes: Vec<P3> = COTES.iter().map(|d| add(p, *d)).filter(libre).collect();
        if !cotes.is_empty() {
            return cotes;
        }
        let (mut vus, mut file) = (FxHashSet::default(), VecDeque::from([p]));
        while let Some(c) = file.pop_front().filter(|_| vus.len() < 600) {
            for q in [[0, 1, 0], COTES[0], COTES[1], COTES[2], COTES[3], [0, -1, 0]].map(|d| add(c, d)) {
                if libre(&q) {
                    return vec![q];
                }
                if plus_lourd(&q) && vus.insert(q) {
                    file.push_back(q);
                }
            }
        }
        vec![add(p, [0, 1, 0])]
    }

    /// Ce que d'autres ont change eveille l'eau et la lave qui y touchent.
    pub fn eaux_suivre(&mut self) {
        for _ in 0..400 {
            if self.eaux.brut.is_empty() && self.eaux.chasse.is_empty() && self.eaux.cedees.is_empty() && self.eaux.portees.is_empty() {
                return;
            }
            let (mut brut, mut portees) = (std::mem::take(&mut self.eaux.brut), std::mem::take(&mut self.eaux.portees));
            for l in [&mut brut, &mut portees] {
                l.sort_unstable();
                l.dedup();
            }
            let mut cedees = std::mem::take(&mut self.eaux.cedees);
            cedees.sort_unstable();
            cedees.dedup();
            let mut chasse = std::mem::take(&mut self.eaux.chasse);
            // Ce que le moteur tenait la ou un plus lourd est passe s'en va aussi, meme si le monde ne l'avait pas encore montre.
            let mut tenu: FxHashMap<(P3, B), f64> = chasse.iter().map(|x| ((x.0, x.1), -1.0)).collect();
            for &(p, a) in cedees.iter().filter(|x| self.get(x.0).is_some_and(|c| c.0 == x.1)) {
                for b in TOUS.into_iter().filter(|b| *b != a && self.eaux.nappe(*b).tient(p).is_some()) {
                    if tenu.insert((p, b), -1.0).is_none() {
                        chasse.push((p, b, lq::eau(1)));
                    }
                }
            }
            let dans = |x: &Puits, y: i32| (x.montre - (y - x.p[1]) * 100).clamp(0, 100) as f64 / 100.0;
            for ((p, b), v) in &mut tenu {
                *v = self.eaux.nappe(*b).tient(*p).map_or(-1.0, |x| dans(x, p[1]));
            }
            self.eaux.memo.get_mut().petites.clear();
            for b in TOUS {
                if !self.eaux.nappe(b).vide() {
                    // Ce qui vient de changer ne se recouvre pas.
                    let vu: Vec<P3> = brut.iter().copied().chain(cedees.iter().filter(|x| x.1 != b).map(|x| x.0)).collect();
                    let faites: FxHashSet<P3> = vu.iter().copied().collect();
                    let mut out = Vec::new();
                    self.avec_nappe(b, |n, v, _| {
                        let mut lav = Vec::new();
                        for p in &vu {
                            n.relire(v, *p, &mut |x, de| {
                                for y in x.p[1]..x.p[1] + (de.max(x.montre) + 99) / 100 {
                                    if let Some(v) = tenu.get_mut(&([x.p[0], y, x.p[2]], b)) {
                                        *v = dans(x, y);
                                    }
                                }
                                noter(v.w, b, v.temps, v.laves, x, de, &mut out, &mut lav)
                            });
                        }
                    });
                    for (p, b, m) in out.into_iter().filter(|x| !faites.contains(&x.0)) {
                        self.ecrire_liquide(p, b, m);
                    }
                }
            }
            // Le liquide chasse par un bloc (ou par la lave) passe a cote, sinon au-dessus ; celui d'une grande eau s'y perd, meme si l'on y a pose tout
            // un ponton d'un coup.
            let prises: FxHashSet<(P3, B)> = chasse.iter().filter(|x| lq::naturel(x.1, x.2)).map(|x| (x.0, x.1)).collect();
            let mut perdues: FxHashSet<(P3, B)> = FxHashSet::default();
            let mut vues: FxHashSet<(P3, B)> = FxHashSet::default();
            for &x in &prises {
                if !vues.insert(x) {
                    continue;
                }
                let (mut groupe, mut k, mut grande) = (vec![x], 0, false);
                while k < groupe.len() {
                    let (p, b) = groupe[k];
                    k += 1;
                    for d in SIX {
                        let q = (add(p, d), b);
                        if prises.contains(&q) {
                            if vues.insert(q) {
                                groupe.push(q);
                            }
                        } else {
                            grande = grande || self.grande_eau(q.0, b);
                        }
                    }
                }
                if grande {
                    perdues.extend(groupe);
                }
            }
            for (p, b, m) in chasse {
                let lave = if b == LAVA { self.eaux.laves.remove(&p) } else { None };
                let v = tenu.get(&(p, b)).copied().filter(|v| *v >= 0.0).unwrap_or_else(|| lave.map_or_else(|| lq::hauteur(b, m), |l| l.v as f64));
                if v > 0.0 && !perdues.contains(&(p, b)) {
                    let ou = self.issues(p, b);
                    let part = v / ou.len() as f64;
                    self.avec_nappe(b, |n, lieu, dire| ou.iter().for_each(|q| {
                        n.verser(lieu, *q, part, 1.0);
                        // (Souleve, le petrole ne disparait pas le temps d'un clin d'oeil.)
                        if b == BRUT {
                            n.montrer_ici(lieu, *q, &mut |x, de| dire(x, de));
                        }
                    }));
                }
            }
            let portees: Vec<P3> = portees.into_iter().filter(|p| self.get(*p).is_some_and(|x| x.0 == BRUT)).collect();
            if !portees.is_empty() {
                self.avec_nappe(BRUT, |n, v, _| portees.iter().for_each(|p| n.eveiller(v, *p)));
            }
            // (Celui qui a pris ou rendu une case le sait deja.)
            let tour = |p: P3| std::iter::once(p).chain(SIX.iter().map(move |d| add(p, *d)));
            let mut autour: Vec<(P3, Option<B>)> = brut.iter().flat_map(|p| tour(*p).map(|q| (q, None))).chain(cedees.iter().flat_map(|(p, a)| tour(*p).map(|q| (q, Some(*a))))).collect();
            autour.sort_unstable();
            autour.dedup_by(|x, avant| x.0 == avant.0 && (avant.1.is_none() || avant.1 == x.1));
            for (q, qui) in autour {
                let Some((b, m)) = self.get(q) else { continue };
                if qui == Some(b) {
                    continue;
                }
                // Le rideau d'une chute naturelle : il s'en va la ou l'eau n'arrive plus, et reprend la ou elle revient.
                if b == AIR || b == WATER && lq::filet(b, m).is_some() {
                    let la = m == lq::CHUTE && b == WATER;
                    if la != self.chute_nourrie(q) && (la || b == AIR) && self.vit(q) {
                        self.ecrire_liquide(q, if la { AIR } else { WATER }, if la { 0 } else { lq::CHUTE });
                        self.eaux.brut.push(q);
                        continue;
                    }
                    if la {
                        continue;
                    }
                }
                let garde = !lq::liquide(b) && self.wet(q);
                if !lq::liquide(b) && !garde || !self.vit(q) {
                    continue;
                }
                let b = if garde { WATER } else { b };
                if !garde && (m == 8 || lq::filet(b, m).is_some() && !self.eaux.filets.contains_key(&q)) {
                    // Une chute d'avant, ou dont la source s'est tue.
                    self.ecrire_liquide(q, AIR, 0);
                    self.eaux.brut.push(q);
                    continue;
                }
                if garde || lq::naturel(b, m) {
                    // Une eau naturelle ne bouge que si quelque chose s'ouvre a cote d'elle, ou dessous.
                    let ouvert = [[0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d| {
                        self.get(add(q, *d)).is_some_and(|(c, cm)| c == b && !lq::naturel(c, cm) && cm != lq::CHUTE || lq::entre(b, c))
                    });
                    if !ouvert {
                        continue;
                    }
                }
                if !garde && self.detacher(q, b) {
                    continue;
                }
                self.avec_nappe(b, |n, v, _| n.eveiller(v, q));
            }
        }
    }

    /// Une chute naturelle passe-t-elle ici : le meme rideau au-dessus, ou l'eau d'une riviere a cote de celui qui commence la ?
    fn chute_nourrie(&self, q: P3) -> bool {
        let rideau = |p: P3| self.get(p) == Some((WATER, lq::CHUTE));
        let riviere = |p: P3| COTES.iter().any(|d| self.get(add(p, *d)).is_some_and(|(b, m)| b == WATER && lq::naturel(b, m)));
        rideau(add(q, [0, 1, 0])) || rideau(q) && riviere(q)
    }

    /// Un liquide que plus rien ne porte tombe, avec tout ce qui etait dessus.
    fn detacher(&mut self, p: P3, b: B) -> bool {
        let libre = |w: &World, q: P3| w.get(q).is_some_and(|(c, cm)| lq::filet(c, cm).is_some() && c == b || lq::entre(b, c));
        if !libre(self, add(p, [0, -1, 0])) || self.grande_eau(p, b) {
            return false;
        }
        let (mut v, mut q) = (0.0, p);
        while let Some((c, m)) = self.get(q).filter(|(c, m)| *c == b && lq::hauteur(*c, *m) > 0.0) {
            v += match self.eaux.laves.remove(&q) {
                Some(l) => l.v as f64,
                None if lq::naturel(c, m) => pleine(self, q, c),
                None => lq::hauteur(c, m),
            };
            self.ecrire_liquide(q, AIR, 0);
            self.eaux.brut.extend(COTES.map(|d| add(q, d)));
            q = add(q, [0, 1, 0]);
        }
        self.avec_nappe(b, |n, lieu, _| n.verser(lieu, p, v, 1.0));
        true
    }

    /// Cette case est-elle d'une eau (ou d'une lave) qui ne se vide pas ?
    pub fn grande_eau(&self, p: P3, b: B) -> bool {
        self.get(p).is_some_and(|(c, m)| c == b && lq::naturel(c, m) || b == WATER && c != WATER && self.wet(p))
            && Vue { w: self, b, memo: &self.eaux.memo, laves: &self.eaux.laves, temps: self.eaux.temps, dessous: None }.grande(p)
    }

    /// Prend jusqu'a `v` metres cubes au liquide de cette case. Rend ce qu'on a eu.
    pub fn puiser(&mut self, p: P3, b: B, v: f64) -> f64 {
        if self.fige() {
            return 0.0;
        }
        self.eaux_suivre();
        if !self.get(p).is_some_and(|x| x.0 == b) {
            return 0.0;
        }
        self.avec_nappe(b, |n, lieu, _| n.puiser(lieu, p, v))
    }
    /// Verse `v` metres cubes dans cette case. Rend ce qui n'y a pas trouve de place.
    pub fn verser(&mut self, p: P3, b: B, v: f64) -> f64 {
        if self.fige() {
            return v;
        }
        self.eaux_suivre();
        // Lache sous l'eau, le petrole remonte.
        let p = if b == BRUT { (0..64).map(|k| add(p, [0, k, 0])).find(|q| self.get(*q).is_none_or(|x| x.0 != WATER && !self.wet(*q))).unwrap_or(p) } else { p };
        self.avec_nappe(b, |n, lieu, _| n.verser(lieu, p, v, 1.0))
    }

    /// Le liquide ou baigne ce point, d'apres sa vraie hauteur.
    pub fn bain(&self, p: [f64; 3]) -> Option<B> {
        let q = p.map(|x| x.floor() as i32);
        if self.wet(q) {
            return Some(WATER);
        }
        lq::au_point(self, p.into())
    }
    /// Ce corps, haut de `h` metres, passe-t-il par les flammes d'un petrole qui brule ?
    pub fn petrole_en_feu(&self, p: [f64; 3], h: f64) -> bool {
        let [x, y, z] = p.map(|v| v.floor() as i32);
        let est = |y: i32, b: B| self.get([x, y, z]).is_some_and(|c| c.0 == b);
        let Some(bas) = (y..=y + h.ceil() as i32).find(|y| est(*y, BRUT)) else { return false };
        let feu = (bas..bas + 64).find(|y| !est(*y, BRUT)).is_some_and(|y| est(y, blocks::FIRE));
        feu && lq::brut_en(self, x, bas, z).is_some_and(|(_, surface)| (p[1] - 0.05..p[1] + h).contains(&surface))
    }
    /// La profondeur de liquide sous la surface, a partir de cette case en descendant (m) ; sous le petrole, l'eau qui le porte compte.
    pub fn profondeur(&self, p: P3) -> f64 {
        let Some((mut b, h)) = lq::haut_en(self, p[0], p[1], p[2]) else { return 0.0 };
        let mut d = h;
        for k in 1..8 {
            match lq::haut_en(self, p[0], p[1] - k, p[2]) {
                Some((c, _)) if c == b => d += 1.0,
                Some((c, h)) if b == BRUT => (b, d) = (c, d + h),
                _ => break,
            }
        }
        d
    }

    /// Tout le liquide de cette colonne, au-dessus et au-dessous de cette case (m).
    pub fn fond_total(&self, p: P3) -> f64 {
        let Some((b, _)) = lq::haut_en(self, p[0], p[1], p[2]) else { return 0.0 };
        let haut = (0..8).take_while(|k| lq::haut_en(self, p[0], p[1] + k, p[2]).is_some_and(|(c, h)| (c == b || c == BRUT) && h > 0.0)).last().unwrap_or(0);
        self.profondeur(add(p, [0, haut, 0]))
    }

    /// Un pas du moteur : `dt` secondes vraies, `echelle` secondes du monde pour chacune.
    pub fn eaux_pas(&mut self, tick: u64, dt: f64, echelle: f64, chaud: bool) -> Coulee {
        let mut c = Coulee::default();
        self.eaux.temps += dt * echelle;
        self.eaux_suivre();
        let lent = self.eaux.eau.actifs() > FOULE;
        if !self.eaux.eau.vide() && (!lent || tick % 2 == 0) {
            let dt = if lent { dt * 2.0 } else { dt };
            let b = self.avec_nappe(WATER, |n, v, _| n.pas(v, &nappe::EAU, dt));
            c.plouf = b.plouf.into_iter().map(|(p, v, _)| (p, v)).collect();
        }
        if !self.eaux.lave.vide() && tick % 2 == 1 {
            self.avec_nappe(LAVA, |n, v, _| {
                n.pas(v, &nappe::LAVE, dt * 2.0);
                if !chaud {
                    n.refroidir(dt * 2.0 * echelle);
                }
            });
        }
        if !self.eaux.huile.vide() {
            self.avec_nappe(BRUT, |n, v, _| n.pas(v, &nappe::PETROLE, dt));
        }
        if tick % MONTRE == 0 {
            self.montrer_les_eaux(tick, &mut c);
        }
        if tick % 40 == 7 && !chaud && !self.eaux.laves.is_empty() {
            self.figer_les_laves(&mut c);
        }
        if tick % 1200 == 11 || self.eaux.memo.get_mut().grandes.len() > 400_000 {
            *self.eaux.memo.get_mut() = Memo::default();
        }
        c
    }

    fn montrer_les_eaux(&mut self, tick: u64, c: &mut Coulee) {
        for b in TOUS {
            if self.eaux.nappe(b).vide() && self.eaux.filets.is_empty() {
                continue;
            }
            let (mut out, mut lav, mut tombe) = (Vec::new(), Vec::new(), FxHashMap::<P3, f64>::default());
            self.avec_nappe(b, |n, v, _| {
                n.montrer(4, &mut |x, de| noter(v.w, b, v.temps, v.laves, x, de, &mut out, &mut lav));
                // Tout le chemin que chaque paquet vient de faire, et non sa place du moment : ils partent au rythme ou l'on regarde, et des cases
                // resteraient toujours seches. Ce qu'une case en tient, en moyenne, est la section du filet : le debit sur la vitesse.
                for g in &n.chutes {
                    const DUREE: f64 = MONTRE as f64 / TPS as f64;
                    let depuis = (g.vy / nappe::G).clamp(0.01, DUREE);
                    let pas = (g.vy * depuis * 2.0).ceil().max(1.0);
                    for k in 0..pas as i32 {
                        let s = (k as f64 + 0.5) / pas * depuis;
                        *tombe.entry([g.cle[0], (g.y + g.vy * s - 0.5 * nappe::G * s * s).floor() as i32, g.cle[2]]).or_default() += g.v / pas * (depuis / DUREE);
                    }
                }
            });
            for (p, l) in lav {
                match l {
                    Some(l) => self.eaux.laves.insert(p, l),
                    None => self.eaux.laves.remove(&p),
                };
            }
            for (p, v) in tombe {
                // Un filet de tant de metres carres de section.
                let gros = ((v / 0.002).log2().clamp(0.0, (lq::FILETS - 1) as f64)) as u8;
                let Some((x, m)) = self.get(p) else { continue };
                let deja = lq::filet(x, m).filter(|_| x == b);
                // (Le rideau d'une chute naturelle est deja la.)
                if x != AIR && (deja.is_none() || m == lq::CHUTE) {
                    continue;
                }
                self.eaux.filets.insert(p, (b, tick));
                if deja.is_none_or(|d| d.abs_diff(gros) > 1) {
                    out.push((p, b, lq::FILET + gros));
                }
            }
            c.ecrits.append(&mut out);
        }
        let finis: Vec<P3> = self.eaux.filets.iter().filter(|(_, x)| tick.abs_diff(x.1) > 2 * MONTRE).map(|x| *x.0).collect();
        for p in finis {
            self.eaux.filets.remove(&p);
            if self.get(p).is_some_and(|(b, m)| lq::filet(b, m).is_some()) {
                c.ecrits.push((p, AIR, 0));
            }
        }
    }

    /// La lave qui dort fait croute ; figee, elle est roche.
    fn figer_les_laves(&mut self, c: &mut Coulee) {
        let t = self.eaux.temps;
        let l: Vec<(P3, Lave)> = self.eaux.laves.iter().map(|(p, l)| (*p, *l)).collect();
        let mut brut = Vec::new();
        for (p, l) in l {
            let Some((b, m)) = self.get(p) else { continue };
            if b != LAVA {
                self.eaux.laves.remove(&p);
                continue;
            }
            let part = l.part(t);
            if part < 0.04 {
                self.eaux.laves.remove(&p);
                brut.push(p);
                c.roche.push((p, l.v as f64, l.trempe && l.epais < 0.4));
                continue;
            }
            let neuf = lq::lave((l.v * 100.0).round() as i32, part);
            if neuf != m && lq::mesure(b, m) {
                c.ecrits.push((p, LAVA, neuf));
            }
        }
        // Le puits qui la tenait l'oublie.
        if !brut.is_empty() {
            self.avec_nappe(LAVA, |n, v, _| brut.iter().for_each(|p| n.relire(v, *p, &mut |_, _| {})));
        }
    }

    /// Ces cases s'en vont : l'eau y reprend sa place dans le monde. (Elles seules : endormir toute la colonne d'un cube qui part arretait net
    /// une cuve en train de se vider au-dessus.)
    pub fn eaux_rendre(&mut self, ici: impl Fn(P3) -> bool) {
        for _ in 0..4 {
            for b in TOUS {
                self.avec_nappe(b, |n, _, dire| n.rendre(&ici, &mut |x, de| dire(x, de)));
            }
            if self.eaux.chasse.is_empty() {
                break;
            }
            self.eaux_suivre();
        }
        let l: Vec<P3> = self.eaux.filets.keys().filter(|p| ici(**p)).copied().collect();
        for p in l {
            self.eaux.filets.remove(&p);
            if self.get(p).is_some_and(|(b, m)| lq::filet(b, m).is_some()) {
                self.ecrire_liquide(p, AIR, 0);
            }
        }
    }
    /// Avant d'ecrire le monde : chaque case dit sa hauteur au centimetre. (Un liquide y prend parfois la place d'un autre : on suit celui-ci
    /// jusqu'a ce que chacun ait la sienne, sans quoi il manquerait a la sauvegarde.)
    pub fn eaux_au_net(&mut self) {
        for _ in 0..16 {
            for b in TOUS {
                self.avec_nappe(b, |n, _, dire| n.montrer(1, &mut |x, de| dire(x, de)));
            }
            if self.eaux.chasse.is_empty() {
                break;
            }
            self.eaux_suivre();
        }
    }

    pub fn ecrire_les_laves(&self, dir: &Path) {
        let mut l: Vec<_> = self.eaux.laves.iter().collect();
        l.sort_unstable_by_key(|x| *x.0);
        let mut t = format!("{}\n", self.eaux.temps);
        for (p, l) in l {
            t += &format!("{} {} {} {} {} {} {} {}\n", p[0], p[1], p[2], l.v, l.epais, l.liquide, l.quand, l.trempe as u8);
        }
        crate::disque::ecrire_en_gardant_plus_tard(fichier(dir, self.dim), t.into_bytes());
    }
    pub fn lire_les_laves(&mut self, dir: &Path) {
        let lu = crate::disque::lire(&fichier(dir, self.dim), |octets| {
            let texte = std::str::from_utf8(octets).ok()?;
            let mut l = texte.lines();
            let temps: f64 = l.next()?.trim().parse().ok()?;
            let mut v = FxHashMap::default();
            for l in l.filter(|l| !l.trim().is_empty()) {
                let n: Vec<f64> = l.split_whitespace().map(|x| x.parse().ok()).collect::<Option<_>>()?;
                let [x, y, z, h, epais, liquide, quand, trempe] = n[..] else { return None };
                v.insert([x as i32, y as i32, z as i32], Lave { v: h as f32, epais: epais as f32, liquide: liquide as f32, quand, trempe: trempe > 0.0 });
            }
            Some((temps, v))
        });
        if let crate::disque::Lu::Bon((temps, laves)) = lu {
            (self.eaux.temps, self.eaux.laves) = (temps, laves);
        }
    }
}
fn fichier(dir: &Path, dim: shared::terre::Terre) -> PathBuf {
    dir.join(format!("laves-{dim}.txt"))
}

/// Ce que boit un sol (m/s), d'apres les mesures de permeabilite.
fn boit(b: B) -> f64 {
    match b {
        blocks::SAND | blocks::AKASUNA | blocks::GRAVEL | shared::apport::SABLE_CORAIL => 3.0e-5,
        blocks::FARMLAND => 6.0e-6,
        blocks::DIRT | blocks::GRASS => 3.0e-6,
        _ => 0.0,
    }
}

impl Server {
    /// L'eau et la lave du monde actif vivent un tick.
    pub(crate) fn tick_eaux(&mut self) {
        if shared::terre::fige(self.dim) {
            let e = &mut self.world.eaux;
            (e.brut, e.chasse, e.allume, e.suintements) = Default::default();
            return;
        }
        let chaud = shared::terre::chaud(self.dim);
        let (tick, echelle) = (self.tick, self.echelle());
        let c = self.world.eaux_pas(tick, DT, echelle, chaud);
        for (p, b, m) in c.ecrits {
            self.poser_liquide(p, b, m);
        }
        for (p, v, verre) in c.roche {
            self.poser_la_roche(p, v, verre);
        }
        // Le petrole qui a touche le feu prend, des que le monde le montre.
        let mut allume = std::mem::take(&mut self.world.eaux.allume);
        allume.sort_unstable();
        allume.dedup_by_key(|x| x.0);
        for (p, reste) in allume {
            // (Un filet d'eau qui tombe encore dessus l'en empeche un instant.)
            if !(self.world.get(p).is_some_and(|x| x.0 == BRUT) && self.ignite(p)) && reste > 0 {
                self.world.eaux.allume.push((p, reste - 1));
            }
        }
        if tick % 20 == 3 {
            for p in std::mem::take(&mut self.world.eaux.suintements) {
                match self.world.get(p) {
                    // (Le cube du dessus n'est pas encore la.)
                    Some(_) if self.world.get(add(p, [0, 1, 0])).is_none() => self.world.eaux.suintements.push(p),
                    Some((shared::apport::SUINTEMENT, m)) if m & 1 == 0 => self.suinter(p, m),
                    _ => {}
                }
            }
        }
        // Quelques eclaboussures, la ou il en tombe le plus.
        if tick % 3 == 0 {
            let mut l = c.plouf;
            l.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (p, v) in l.into_iter().take(6) {
                self.puffs("eclaboussure", p, [0.25, 0.05, 0.25], 0.05, (v * 400.0).clamp(1.0, 8.0) as u16);
            }
        }
        if tick % 10 == 5 {
            self.eau_contre_lave(0.5 * echelle.min(60.0));
        }
    }

    /// Un seau d'eau jete sur ce bloc y eteint le foyer ou les bougies, ou regonfle le hoshi-momen. Vrai s'il a servi.
    pub(crate) fn mouiller(&mut self, p: P3) -> bool {
        let Some((b, m)) = self.world.get(p) else { return false };
        if b == shared::momen::HOSHI_MOMEN {
            return self.waterlog(p);
        }
        self.douse_irori(p);
        self.snuff_candle(p);
        if self.world.get(p) == Some((b, m)) {
            return false;
        }
        self.sound(p, shared::proto::sound::SPLASH, 0);
        true
    }

    /// Ce que laisse un metre de glace qui fond : l'eau du lac dont elle etait la peau, sinon quatre-vingt-douze centimetres.
    pub(crate) fn eau_de_fonte(&self, p: P3) -> (B, u8) {
        let lac = SIX.iter().any(|d| self.world.get(add(p, *d)).is_some_and(|(b, m)| lq::naturel(b, m) && b == WATER));
        (WATER, if lac { 0 } else { lq::eau(92) })
    }

    /// Ce que la pluie donne ici (m/s) : quatre millimetres a l'heure, dix fois plus sous un orage.
    fn pluie_ici(&self, p: P3) -> f64 {
        if self.precip_at(add(p, [0, 1, 0])) != crate::meteo::Precip::Rain {
            return 0.0;
        }
        let orage = if shared::terre::globe(self.dim) { self.temps_terre(p).orage } else { self.weather.thunder };
        if orage { 1.1e-5 } else { 1.1e-6 }
    }

    fn poser_liquide(&mut self, p: P3, b: B, m: u8) {
        if let Some((vieux, _)) = self.world.get(p) {
            if vieux != b && vieux != AIR && !lq::liquide(vieux) {
                if !blocks::holds_fluid(vieux) {
                    return;
                }
                if b == WATER || b == BRUT && vieux != blocks::FIRE {
                    if vieux == blocks::FIRE {
                        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_FEU_ETEINT);
                    }
                    self.break_block(p, true);
                }
            }
        }
        self.world.ecrire_liquide(p, b, m);
    }

    /// De la lave figee : un bloc de roche, ou la couche qu'elle fait.
    fn poser_la_roche(&mut self, p: P3, v: f64, verre: bool) {
        let roche = if verre { blocks::OBSIDIAN } else { blocks::BASALT };
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_LAVE_ETEINTE);
        if v > 0.93 {
            self.world.set(p, roche, 0);
        } else {
            self.world.set(p, AIR, 0);
            self.mettre_en_tas(p, Stack::new(roche as items::Id, 1), v * 2650.0);
        }
    }

    /// L'eau bout sur la lave : la chaleur qui passe a travers la croute la change en vapeur, et la lave en perd autant.
    fn eau_contre_lave(&mut self, s: f64) {
        let l: Vec<(P3, P3)> = self.world.eaux.contacts.iter().copied().collect();
        for (k, (e, f)) in l.into_iter().enumerate() {
            let haut = |p: P3, b: B| self.world.get(p).filter(|x| x.0 == b).map_or(0.0, |(b, m)| lq::hauteur(b, m));
            let (he, hf) = (haut(e, WATER), haut(f, LAVA));
            if he <= 0.0 || hf <= 0.0 {
                self.world.eaux.contacts.remove(&(e, f));
                continue;
            }
            // Cote a cote, elles se touchent sur la hauteur de la moins profonde.
            let aire = if e[1] == f[1] { he.min(hf) } else { 1.0 };
            let t = self.world.eaux.temps;
            // (Sous l'eau, ce qu'une lave perd en faisant sa croute passe aussi dans l'eau.)
            let (croute, rendu) = match self.world.eaux.laves.get_mut(&f) {
                Some(l) => {
                    let perdu = if l.trempe { (l.liquide as f64 - l.part(t)).max(0.0) * l.epais as f64 * 1.4e9 } else { 0.0 };
                    l.trempe = true;
                    ((1.0 - l.part(t)) * l.epais as f64, perdu)
                }
                None => (0.02, 0.0),
            };
            // Mille degres a travers la croute ; deux milliards et demi de joules pour un metre cube de vapeur.
            let joules = 1.5 * 1000.0 / croute.max(0.005) * s * aire;
            self.world.puiser(e, WATER, (joules + rendu) / 2.6e9);
            if let Some(l) = self.world.eaux.laves.get_mut(&f) {
                let perdu = joules / 1.4e9 / l.epais.max(0.01) as f64;
                (l.liquide, l.quand) = ((l.part(t) - perdu).max(0.0) as f32, t);
                self.world.eaux.lave.perdre(f, perdu);
            }
            if k < 12 && self.rng.range(0, 3) == 0 {
                let p = [e[0] as f64 + 0.5, e[1] as f64 + 0.6, e[2] as f64 + 0.5];
                self.puffs("nuage", p, [0.3, 0.2, 0.3], 0.03, 3);
                if self.rng.range(0, 6) == 0 {
                    self.sound(e, shared::proto::sound::BLOC, shared::proto::sound::BLOC_LAVE_ETEINTE);
                }
            }
        }
    }

    /// Entre deux ticks au hasard d'une case : 4 096 cases tirees trois par trois (s du monde).
    fn entre_deux_passages(&self) -> f64 {
        4096.0 / self.game.get(shared::gamerules::RANDOM_TICK_SPEED).max(1) as f64 * DT * self.echelle()
    }

    /// Une terre gorgee de petrole en laisse sourdre par ses faces a l'air : de quoi faire sa flaque la premiere fois qu'on y passe, puis deux
    /// litres par jour. Au fond de l'eau, il remonte.
    pub(crate) fn suinter(&mut self, p: P3, m: u8) {
        let ouvert = |b: B| matches!(b, WATER | BRUT) || lq::entre(BRUT, b);
        let Some(q) = SIX[1..].iter().map(|d| add(p, *d)).find(|q| self.world.get(*q).is_some_and(|x| ouvert(x.0)) || self.world.wet(*q)) else { return };
        let neuf = m & 1 == 0;
        let v = if neuf { 0.02 + 0.13 * self.rng.d() } else { 2.0e-3 / 86_400.0 * self.entre_deux_passages() };
        // (Le monde ne montre pas moins d'un seau.)
        let n = v / lq::SEAU;
        let v = (n.trunc() + (self.rng.d() < n.fract()) as i32 as f64) * lq::SEAU;
        if v > 0.0 && self.world.verser(q, BRUT, v) < v && neuf {
            self.world.set(p, shared::apport::SUINTEMENT, m | 1);
        }
    }

    /// Un tick au hasard sur la surface d'une flaque : elle s'evapore, la terre la boit, la pluie refait celle de l'eau.
    pub(crate) fn flaque_vit(&mut self, p: P3, b: B, m: u8) {
        if !lq::mesure(b, m) || self.world.get(add(p, [0, 1, 0])).is_none_or(|x| x.0 == b) {
            return;
        }
        let s = self.entre_deux_passages();
        let mut fond = add(p, [0, -1, 0]);
        let mut epais = lq::hauteur(b, m);
        while let Some((_, fm)) = self.world.get(fond).filter(|x| x.0 == b) {
            epais += lq::hauteur(b, fm);
            fond[1] -= 1;
        }
        let sol = self.world.get(fond).map_or(0.0, |x| boit(x.0));
        // La vase finit par boucher le fond d'un vrai bassin.
        let sol = if epais > 0.3 { sol * 0.05 } else { sol };
        let dehors = self.dehors(p[0] as f64 + 0.5, p[1] as f64 + 1.5, p[2] as f64 + 0.5);
        let air = 5.0e-3 / 86_400.0 * if dehors { 1.0 } else { 0.3 };
        let pluie = if dehors && b == WATER { self.pluie_ici(p) } else { 0.0 };
        // Cinquante fois plus epais que l'eau, le petrole met des jours a rentrer dans la terre ; ses essences s'en vont vite, le reste lentement.
        let (sol, air) = if b == BRUT { (sol * 0.02, air * 0.06) } else { (sol, air) };
        let cm = (pluie - sol - air) * s * 100.0;
        let n = cm.trunc() + if self.rng.d() < cm.fract().abs() { cm.signum() } else { 0.0 };
        if n > 0.0 {
            self.world.verser(p, b, n.min(20.0) / 100.0);
        } else if n < 0.0 {
            self.world.puiser(p, b, -n / 100.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;

    /// Un plateau de pierre a 199, de l'air au-dessus, et un joueur.
    fn plateau(r: i32) -> Server {
        let mut srv = Server::new(7, None);
        for cx in 0..=(r >> 4) {
            for cz in 0..=(r >> 4) {
                srv.world.ensure((cx, cz));
            }
        }
        for x in 0..r {
            for z in 0..r {
                for y in 190..=215 {
                    srv.world.set([x, y, z], if y <= 199 { STONE } else { AIR }, 0);
                }
            }
        }
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [2.5, 200.0, 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv
    }
    /// Une cuve de pierre autour de la boite [a, b].
    fn cuve(srv: &mut Server, a: P3, b: P3) {
        for x in a[0] - 1..=b[0] + 1 {
            for z in a[2] - 1..=b[2] + 1 {
                for y in a[1]..=b[1] {
                    if x < a[0] || z < a[2] || x > b[0] || z > b[2] {
                        srv.world.set([x, y, z], STONE, 0);
                    }
                }
            }
        }
    }
    fn emplir(srv: &mut Server, a: P3, b: P3, quoi: B) {
        for x in a[0]..=b[0] {
            for z in a[2]..=b[2] {
                for y in a[1]..=b[1] {
                    srv.world.set([x, y, z], quoi, 0);
                }
            }
        }
    }
    fn couler(srv: &mut Server, secondes: u64) {
        for _ in 0..secondes * 20 {
            srv.tick += 1;
            srv.tick_eaux();
        }
    }
    /// Tout ce qu'il y a de ce liquide sur le plateau (m3), une fois pose dans les cases.
    fn total(srv: &mut Server, r: i32, b: B) -> f64 {
        srv.world.eaux_au_net();
        let mut v = 0.0;
        for x in 0..r {
            for z in 0..r {
                for y in 190..=215 {
                    if let Some((c, m)) = srv.world.get([x, y, z]).filter(|c| c.0 == b) {
                        v += if lq::naturel(c, m) { pleine(&srv.world, [x, y, z], b) } else { lq::hauteur(c, m) };
                    }
                }
            }
        }
        v
    }
    fn main(srv: &mut Server, id: items::Id) {
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(id, 1));
    }
    fn tient(srv: &Server) -> items::Id {
        srv.clients[&1].inv[0].unwrap().id
    }

    /// Un seau prend dix litres et les rend : versee par terre, l'eau s'etale sans qu'il s'en perde, et ne se refait pas.
    #[test]
    fn un_seau_vaut_dix_litres() {
        let mut srv = plateau(16);
        cuve(&mut srv, [3, 200, 3], [5, 200, 5]);
        emplir(&mut srv, [3, 200, 3], [5, 200, 5], WATER);
        couler(&mut srv, 2);
        let avant = total(&mut srv, 16, WATER);
        assert!((avant - 9.0 * lq::RASE).abs() < 0.05, "{avant} m3");
        for k in 1..=5 {
            main(&mut srv, items::BUCKET);
            srv.use_item(1, Some(([4, 200, 4], [4, 201, 4])));
            assert_eq!(tient(&srv), items::WATER_BUCKET, "seau {k}");
            couler(&mut srv, 2);
        }
        couler(&mut srv, 20);
        let apres = total(&mut srv, 16, WATER);
        assert!((avant - apres - 0.05).abs() < 0.05, "{avant} puis {apres} m3");
        // Verse ailleurs : une flaque de dix litres, et c'est tout.
        main(&mut srv, items::WATER_BUCKET);
        srv.use_item(1, Some(([7, 199, 2], [7, 200, 2])));
        assert_eq!(tient(&srv), items::BUCKET);
        couler(&mut srv, 30);
        let flaque = total(&mut srv, 16, WATER) - apres;
        assert!((flaque - 0.01).abs() < 0.03, "{flaque} m3");
    }

    /// Une mare qu'on perce se vide dans le trou ; rien ne nait ni ne se perd.
    #[test]
    fn une_mare_percee_se_vide() {
        let mut srv = plateau(16);
        cuve(&mut srv, [3, 200, 3], [6, 201, 6]);
        emplir(&mut srv, [3, 200, 3], [6, 201, 6], WATER);
        emplir(&mut srv, [9, 196, 4], [12, 199, 5], AIR);
        // Rien ne passe le bord du plateau.
        cuve(&mut srv, [1, 200, 1], [14, 200, 14]);
        couler(&mut srv, 3);
        let avant = total(&mut srv, 16, WATER);
        srv.world.set([7, 200, 4], AIR, 0);
        for k in 0..9 {
            couler(&mut srv, 10);
            println!("  {} s : {:.2} m3, {} en mouvement, moteur {:.2}", (k + 1) * 10, total(&mut srv, 16, WATER), srv.world.eaux_actives(), srv.world.eaux.eau.volume());
        }
        let apres = total(&mut srv, 16, WATER);
        println!("la mare : {avant:.2} puis {apres:.2} m3 ; reste {:?}", srv.world.get([4, 200, 4]));
        assert!((avant - apres).abs() < 0.02 * avant, "{avant} puis {apres} m3");
        assert!(srv.world.get([4, 201, 4]).is_some_and(|c| c.0 == AIR), "le haut s'est vide");
        assert!((196..=199).any(|y| srv.world.get([10, y, 4]).is_some_and(|c| c.0 == WATER)), "le trou s'emplit");
    }

    /// Un lac ne baisse pas : il noie la galerie qu'on ouvre a son pied, et s'arrete a son niveau.
    #[test]
    fn un_lac_noie_la_galerie() {
        let mut srv = plateau(48);
        cuve(&mut srv, [1, 200, 1], [24, 203, 24]);
        emplir(&mut srv, [1, 200, 1], [24, 203, 24], WATER);
        // Une chambre close contre lui.
        cuve(&mut srv, [27, 200, 4], [32, 205, 8]);
        couler(&mut srv, 1);
        srv.world.set([25, 200, 6], AIR, 0);
        srv.world.set([26, 200, 6], AIR, 0);
        for p in [[25, 201, 6], [26, 201, 6], [26, 200, 5], [26, 200, 7]] {
            srv.world.set(p, STONE, 0);
        }
        for k in 0..12 {
            if srv.world.eaux_dorment() {
                break;
            }
            couler(&mut srv, 50);
            println!("  {} s : {:.3} m, {} en mouvement", (k + 1) * 50, srv.world.profondeur([30, 203, 6]), srv.world.eaux_actives());
        }
        srv.world.eaux_au_net();
        let haut = srv.world.profondeur([30, 203, 6]);
        println!("la chambre : {haut:.2} m");
        assert!((haut - 3.875).abs() < 0.1, "{haut} m");
        assert_eq!(srv.world.get([12, 203, 12]), Some((WATER, 0)), "le lac ne baisse pas");
        assert!(srv.world.eaux_dorment(), "tout s'arrete");
    }

    /// Un metre cube de lave s'etale en epais, refroidit en quelques heures et reste en roche, au poids pres.
    #[test]
    fn la_lave_finit_en_roche() {
        let mut srv = plateau(16);
        srv.world.verser([8, 200, 8], LAVA, 1.0);
        couler(&mut srv, 30);
        let v = total(&mut srv, 16, LAVA);
        assert!((v - 1.0).abs() < 0.1, "{v} m3");
        let cases = (0..16).flat_map(|x| (0..16).map(move |z| [x, 200, z])).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == LAVA)).count();
        println!("la lave : {cases} cases");
        assert!((4..=60).contains(&cases), "{cases} cases");
        // Un jour du monde en une minute.
        srv.temps.pas = DT * 1440.0;
        couler(&mut srv, 90);
        assert!(total(&mut srv, 16, LAVA) < 0.01, "elle a fige");
        let roche = srv.world.tas.l.values().map(|t| t.kg).sum::<f64>() + 2650.0 * (0..16).flat_map(|x| (0..16).map(move |z| [x, 200, z])).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == blocks::BASALT)).count() as f64;
        assert!((roche - 2650.0 * v).abs() < 300.0, "{roche} kg de roche");
    }

    /// Une cuve de lave percee au pied se vide, moins vite qu'une cuve d'eau.
    #[test]
    fn une_cuve_de_lave_se_vide() {
        let mut dehors = Vec::new();
        for b in [WATER, LAVA] {
            let mut srv = plateau(48);
            let (a, z) = ([18, 200, 28], [28, 203, 36]);
            cuve(&mut srv, a, z);
            emplir(&mut srv, a, z, b);
            couler(&mut srv, 3);
            srv.world.set([23, 200, 27], AIR, 0);
            for s in 1..=8 {
                couler(&mut srv, 1);
                println!("{b} apres {s} s : le trou {:?}, devant {:?} {:?}", srv.world.get([23, 200, 27]), srv.world.get([23, 200, 26]), srv.world.get([23, 200, 25]));
            }
            let tout = total(&mut srv, 48, b);
            let reste: f64 = (18..=28).flat_map(|x| (28..=36).flat_map(move |z| (200..=203).map(move |y| [x, y, z]))).filter_map(|p| srv.world.get(p).filter(|c| c.0 == b).map(|c| if lq::naturel(c.0, c.1) { pleine(&srv.world, p, b) } else { lq::hauteur(c.0, c.1) })).sum();
            println!("{b} : {tout:.1} m3 en tout, {:.1} dehors", tout - reste);
            dehors.push(tout - reste);
        }
        assert!(dehors[0] > 25.0 && dehors[1] > 10.0 && dehors[1] < dehors[0], "{dehors:?}");
    }

    /// La lave, bien plus lourde, passe sous l'eau et la pousse ; il ne s'en perd que ce qui bout.
    #[test]
    fn la_lave_passe_sous_l_eau() {
        let mut srv = plateau(48);
        let (a, z) = ([18, 200, 28], [28, 203, 36]);
        cuve(&mut srv, [2, 200, 2], [45, 200, 45]);
        for x in 2..=45 {
            for z in 2..=45 {
                srv.world.set([x, 200, z], WATER, lq::eau(30));
            }
        }
        cuve(&mut srv, a, z);
        emplir(&mut srv, a, z, LAVA);
        couler(&mut srv, 3);
        let avant = total(&mut srv, 48, WATER);
        srv.world.set([23, 200, 27], AIR, 0);
        couler(&mut srv, 8);
        let (eau, lave) = (total(&mut srv, 48, WATER), total(&mut srv, 48, LAVA));
        let dedans: f64 = (18..=28).flat_map(|x| (28..=36).flat_map(move |z| (200..=203).map(move |y| [x, y, z]))).filter_map(|p| srv.world.get(p).filter(|c| c.0 == LAVA).map(|c| if lq::naturel(c.0, c.1) { pleine(&srv.world, p, LAVA) } else { lq::hauteur(c.0, c.1) })).sum();
        println!("l'eau : {avant:.1} puis {eau:.1} m3 ; {:.1} m3 de lave dehors", lave - dedans);
        assert!(lave - dedans > 8.0, "{} m3 dehors", lave - dedans);
        assert!(eau > avant * 0.97 && eau < avant + 0.5, "{avant} puis {eau} m3 d'eau");
    }

    /// Versee dans un lac, elle coule au fond ; figee, l'eau reprend toute la place.
    #[test]
    fn la_lave_coule_au_fond_du_lac() {
        let mut srv = plateau(48);
        cuve(&mut srv, [2, 200, 2], [45, 202, 45]);
        emplir(&mut srv, [2, 200, 2], [45, 202, 45], WATER);
        couler(&mut srv, 1);
        srv.world.verser([24, 203, 24], LAVA, 1.5);
        couler(&mut srv, 6);
        let fond = (2..=45).flat_map(|x| (2..=45).map(move |z| [x, 200, z])).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == LAVA)).count();
        let haut = (2..=45).flat_map(|x| (2..=45).flat_map(move |z| [[x, 201, z], [x, 202, z]])).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == LAVA)).count();
        println!("au fond : {fond} cases ; plus haut : {haut}");
        assert!(fond >= 3 && haut == 0, "{fond} {haut}");
        srv.temps.pas = DT * 1440.0;
        couler(&mut srv, 60);
        assert!(total(&mut srv, 48, LAVA) < 0.01, "elle a fige");
        let vides: Vec<P3> = (2..=45).flat_map(|x| (2..=45).flat_map(move |z| (200..=202).map(move |y| [x, y, z]))).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == AIR)).collect();
        assert!(vides.is_empty(), "l'eau n'est pas revenue en {vides:?}");
    }

    /// L'eau versee sur la lave part en vapeur, et la lave mince et trempee fait de l'obsidienne.
    #[test]
    fn l_eau_bout_sur_la_lave() {
        let mut srv = plateau(16);
        cuve(&mut srv, [4, 200, 4], [6, 201, 6]);
        for x in 4..=6 {
            for z in 4..=6 {
                srv.world.verser([x, 200, z], LAVA, 0.15);
            }
        }
        couler(&mut srv, 5);
        for x in 4..=6 {
            for z in 4..=6 {
                srv.world.verser([x, 201, z], WATER, 0.3);
            }
        }
        let avant = total(&mut srv, 16, WATER);
        srv.temps.pas = DT * 60.0;
        couler(&mut srv, 120);
        let apres = total(&mut srv, 16, WATER);
        println!("l'eau : {avant:.2} puis {apres:.2} m3");
        assert!(apres < avant - 0.1, "{avant} puis {apres} m3");
        assert!(total(&mut srv, 16, LAVA) < 0.01, "la lave a fige");
    }

    /// Ce qui coule se retrouve apres une sauvegarde.
    #[test]
    fn l_eau_se_garde() {
        let d = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/essai-eaux");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (mut eau, mut lave, mut huile) = (0.0, 0.0, 0.0);
        for tour in 0..2 {
            let mut srv = Server::new(7, Some(d.clone()));
            srv.world.ensure((0, 0));
            if tour == 0 {
                emplir(&mut srv, [0, 190, 0], [15, 199, 15], STONE);
                emplir(&mut srv, [0, 200, 0], [15, 215, 15], AIR);
                cuve(&mut srv, [3, 200, 3], [12, 201, 12]);
                srv.world.verser([5, 200, 5], WATER, 3.0);
                couler(&mut srv, 2);
                cuve(&mut srv, [9, 200, 9], [10, 202, 10]);
                srv.world.verser([9, 200, 9], LAVA, 1.2);
                srv.world.verser([4, 200, 11], BRUT, 2.0);
                couler(&mut srv, 2);
                (eau, lave, huile) = (total(&mut srv, 16, WATER), total(&mut srv, 16, LAVA), total(&mut srv, 16, BRUT));
                assert!((huile - 2.0).abs() < 0.05, "{huile} m3 de petrole");
                srv.world.save(vec![]);
            } else {
                let (e, l, h) = (total(&mut srv, 16, WATER), total(&mut srv, 16, LAVA), total(&mut srv, 16, BRUT));
                assert!((e - eau).abs() < 0.02 && (l - lave).abs() < 0.02 && (h - huile).abs() < 0.02, "{eau} {lave} {huile} puis {e} {l} {h}");
                assert!(!srv.world.eaux.laves.is_empty(), "la lave sait ou elle en est");
            }
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Par terre, le petrole s'etale sans qu'il s'en perde ; un seau vide en remplit un bidon de dix litres, et le bidon se vide ou l'on veut.
    #[test]
    fn le_petrole_se_puise_et_se_verse() {
        let mut srv = plateau(32);
        srv.world.verser([6, 200, 6], BRUT, 1.0);
        couler(&mut srv, 30);
        let v = total(&mut srv, 32, BRUT);
        let flaque: Vec<P3> = (0..32).flat_map(|x| (0..32).map(move |z| [x, 200, z])).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == BRUT)).collect();
        println!("{v:.2} m3 sur {} cases", flaque.len());
        assert!((v - 1.0).abs() < 0.03 && (25..=110).contains(&flaque.len()), "{v} m3, {} cases", flaque.len());
        let p = *flaque.iter().find(|p| (p[0] - 3).abs() <= 2 && (p[2] - 4).abs() <= 2).unwrap();
        main(&mut srv, items::BUCKET);
        srv.use_item(1, Some((p, [p[0], 201, p[2]])));
        let bidons = |srv: &Server| items::count(&srv.clients[&1].inv, shared::apport::PETROLE);
        assert_eq!((tient(&srv), bidons(&srv)), (items::BUCKET, 1), "le seau reste en main, le petrole va dans un bidon");
        couler(&mut srv, 5);
        let apres = total(&mut srv, 32, BRUT);
        assert!((v - apres - 0.01).abs() < 0.006, "{v} puis {apres} m3");
        srv.clients.get_mut(&1).unwrap().inv.fill(None);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(shared::apport::PETROLE, 2));
        srv.use_item(1, Some(([1, 199, 2], [1, 200, 2])));
        assert_eq!(bidons(&srv), 1);
        couler(&mut srv, 5);
        let v = total(&mut srv, 32, BRUT);
        assert!((v - apres - 0.01).abs() < 0.006, "{apres} puis {v} m3");
    }

    /// Sur l'eau, il flotte a sa vraie hauteur. Elle monte, elle le souleve ; elle s'en va, il redescend avec elle. Rien ne s'en perd.
    #[test]
    fn le_petrole_flotte_et_suit_l_eau() {
        let mut srv = plateau(16);
        cuve(&mut srv, [3, 200, 3], [7, 204, 7]);
        let verser = |srv: &mut Server, b: B, v: f64| {
            for (x, z) in (3..=7).flat_map(|x| (3..=7).map(move |z| (x, z))) {
                srv.world.verser([x, 200, z], b, v);
            }
        };
        verser(&mut srv, WATER, 0.5);
        couler(&mut srv, 2);
        verser(&mut srv, BRUT, 0.2);
        couler(&mut srv, 20);
        let la = |srv: &Server, y: f64| srv.world.bain([5.5, 200.0 + y, 5.5]);
        let niveau = |srv: &mut Server| {
            srv.world.eaux_au_net();
            let y = (200..206).find(|y| srv.world.get([5, *y, 5]).is_some_and(|c| c.0 == BRUT)).expect("le petrole");
            let (bas, haut) = lq::brut_en(&srv.world, 5, y, 5).unwrap();
            (bas - 200.0, haut - 200.0)
        };
        let proche = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 0.04 && (a.1 - b.1).abs() < 0.04;
        let n = niveau(&mut srv);
        assert!(proche(n, (0.5, 0.7)), "{n:?}");
        assert_eq!([0.3, 0.6, 0.8].map(|y| la(&srv, y)), [Some(WATER), Some(BRUT), None]);
        assert!((srv.world.fond_total([5, 200, 5]) - 0.7).abs() < 0.05, "on nage dans les deux");
        // Un metre quarante d'eau de plus, versee dessous.
        for _ in 0..7 {
            verser(&mut srv, WATER, 0.2);
            couler(&mut srv, 3);
        }
        couler(&mut srv, 20);
        let (n, v) = (niveau(&mut srv), total(&mut srv, 16, BRUT));
        println!("l'eau montee : {n:?}, {v:.2} m3");
        assert!(proche(n, (1.9, 2.1)) && (v - 5.0).abs() < 0.1, "{n:?} {v}");
        // On la puise : il redescend.
        for _ in 0..7 {
            for (x, z) in (3..=7).flat_map(|x| (3..=7).map(move |z| (x, z))) {
                srv.world.puiser([x, 200, z], WATER, 0.2);
            }
            couler(&mut srv, 3);
        }
        couler(&mut srv, 20);
        let (n, v, e) = (niveau(&mut srv), total(&mut srv, 16, BRUT), total(&mut srv, 16, WATER));
        println!("l'eau baissee : {n:?}, {v:.2} m3 de petrole, {e:.2} d'eau");
        assert!(proche(n, (0.5, 0.7)) && (v - 5.0).abs() < 0.1 && (e - 12.5).abs() < 0.2, "{n:?} {v} {e}");
        // Le mur perce, l'eau part par-dessous, puis lui ; il n'en reste pas en l'air.
        cuve(&mut srv, [1, 200, 1], [14, 200, 14]);
        srv.world.set([8, 200, 5], AIR, 0);
        couler(&mut srv, 40);
        let (v, e) = (total(&mut srv, 16, BRUT), total(&mut srv, 16, WATER));
        let pendu = (0..16).flat_map(|x| (0..16).flat_map(move |z| (200..206).map(move |y| [x, y, z]))).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == BRUT && lq::filet(c.0, c.1).is_none()) && srv.world.get(add(*p, [0, -1, 0])).is_none_or(|c| c.0 == AIR)).count();
        println!("la cuve percee : {v:.2} et {e:.2} m3, {pendu} cases en l'air");
        assert!((v - 5.0).abs() < 0.15 && (e - 12.5).abs() < 0.3 && pendu == 0, "{v} {e} {pendu}");
    }

    /// Une seule etincelle, et toute la nappe brule ; de l'eau jetee dessus passe dessous sans l'eteindre ; la nappe s'use, et le feu avec elle.
    #[test]
    fn le_petrole_brule_et_l_eau_n_y_fait_rien() {
        let mut srv = plateau(16);
        srv.game.set(shared::gamerules::ECHELLE_DU_TEMPS, "1").unwrap();
        cuve(&mut srv, [3, 200, 3], [8, 202, 8]);
        let cases = || (3..=8).flat_map(|x| (3..=8).map(move |z| (x, z)));
        for (x, z) in cases() {
            srv.world.verser([x, 200, z], BRUT, 0.1);
        }
        couler(&mut srv, 3);
        let feux = |srv: &Server| cases().filter(|(x, z)| (200..205).any(|y| srv.world.get([*x, y, *z]).is_some_and(|c| c.0 == blocks::FIRE))).count();
        assert!(srv.ignite([3, 200, 3]), "il prend");
        srv.run_updates(600);
        assert!(feux(&srv) >= 34, "{} cases brulent", feux(&srv));
        // Dedans, on brule ; a deux metres au-dessus, non.
        assert!(srv.world.petrole_en_feu([5.5, 200.0, 5.5], 1.8) && !srv.world.petrole_en_feu([5.5, 202.5, 5.5], 1.8));
        // Trente centimetres d'eau : elle passe dessous, et il brule toujours.
        for (x, z) in cases() {
            srv.world.verser([x, 202, z], WATER, 0.3);
        }
        srv.run_updates(400);
        let (v, e) = (total(&mut srv, 16, BRUT), total(&mut srv, 16, WATER));
        println!("apres l'eau : {} cases brulent, {v:.2} m3 de petrole, {e:.2} d'eau", feux(&srv));
        assert!(feux(&srv) >= 30 && (3.2..3.65).contains(&v) && (e - 10.8).abs() < 0.3, "{} {v} {e}", feux(&srv));
        assert!(srv.world.get([5, 200, 5]).is_some_and(|c| c.0 == WATER) && srv.world.bain([5.5, 200.35, 5.5]) == Some(BRUT));
        // Une heure du monde en une minute : il n'en reste rien, ni du feu.
        srv.game.set(shared::gamerules::ECHELLE_DU_TEMPS, "60").unwrap();
        srv.run_updates(1200);
        let (v, e) = (total(&mut srv, 16, BRUT), total(&mut srv, 16, WATER));
        println!("une heure apres : {} cases brulent, {v:.3} m3 de petrole, {e:.2} d'eau", feux(&srv));
        assert!(feux(&srv) == 0 && v < 0.2 && e > 10.0, "{} {v} {e}", feux(&srv));
    }

    /// Trois centimetres de petrole sur de l'herbe : brules, il reste la terre nue.
    #[test]
    fn un_feu_de_petrole_brule_l_herbe() {
        let mut srv = plateau(16);
        srv.game.set(shared::gamerules::ECHELLE_DU_TEMPS, "60").unwrap();
        cuve(&mut srv, [3, 200, 3], [6, 202, 6]);
        let cases = || (3..=6).flat_map(|x| (3..=6).map(move |z| (x, z)));
        for (x, z) in cases() {
            srv.world.set([x, 199, z], blocks::GRASS, 0);
            srv.world.verser([x, 200, z], BRUT, 0.03);
        }
        couler(&mut srv, 3);
        assert!(cases().all(|(x, z)| srv.world.get([x, 199, z]) == Some((blocks::GRASS, 0))) && srv.ignite([4, 200, 4]));
        srv.run_updates(800);
        let nues = cases().filter(|(x, z)| srv.world.get([*x, 199, *z]) == Some((blocks::DIRT, 0))).count();
        // (Un fond de flaque peut revenir la ou le feu est deja passe.)
        assert!(nues == 16 && total(&mut srv, 16, BRUT) < 0.05, "{nues} {}", total(&mut srv, 16, BRUT));
    }

    /// La lave passe sous le petrole, et l'allume.
    #[test]
    fn la_lave_allume_le_petrole() {
        let mut srv = plateau(16);
        srv.game.set(shared::gamerules::ECHELLE_DU_TEMPS, "1").unwrap();
        cuve(&mut srv, [3, 200, 3], [6, 202, 6]);
        for (x, z) in (3..=6).flat_map(|x| (3..=6).map(move |z| (x, z))) {
            srv.world.verser([x, 200, z], BRUT, 0.2);
        }
        couler(&mut srv, 3);
        srv.world.verser([4, 202, 4], LAVA, 1.5);
        srv.run_updates(300);
        let feux = (3..=6).flat_map(|x| (3..=6).map(move |z| (x, z))).filter(|(x, z)| (200..205).any(|y| srv.world.get([*x, y, *z]).is_some_and(|c| c.0 == blocks::FIRE))).count();
        let v = total(&mut srv, 16, BRUT);
        println!("{feux} cases brulent, {v:.2} m3");
        assert!(feux >= 10 && (v - 3.2).abs() < 0.15, "{feux} {v}");
    }

    /// Une terre gorgee de petrole fait sa flaque, une fois ; sous l'eau, il remonte a la surface.
    #[test]
    fn le_petrole_sort_de_terre() {
        use shared::apport::SUINTEMENT;
        let mut srv = plateau(16);
        cuve(&mut srv, [8, 200, 8], [12, 202, 12]);
        emplir(&mut srv, [8, 200, 8], [12, 202, 12], WATER);
        for p in [[3, 199, 3], [10, 199, 10]] {
            srv.world.set(p, SUINTEMENT, 0);
            srv.world.eaux.suintements.push(p);
        }
        couler(&mut srv, 10);
        for p in [[3, 199, 3], [10, 199, 10]] {
            assert_eq!(srv.world.get(p), Some((SUINTEMENT, 1)), "une seule fois");
        }
        let haut = |srv: &Server, y: i32, r: std::ops::RangeInclusive<i32>| r.clone().flat_map(|x| r.clone().map(move |z| [x, y, z])).filter(|p| srv.world.get(*p).is_some_and(|c| c.0 == BRUT)).count();
        srv.world.eaux_au_net();
        let (terre, eau) = (haut(&srv, 200, 0..=6), haut(&srv, 203, 8..=12));
        let v = total(&mut srv, 16, BRUT);
        println!("{terre} cases par terre, {eau} sur l'eau, {v:.2} m3");
        assert!(terre >= 2 && eau >= 2 && (0.03..0.31).contains(&v), "{terre} {eau} {v}");
    }

    /// Un metre cube verse sur un arbre en traverse les feuilles : il finit au sol, et l'arbre reste sec.
    #[test]
    fn l_eau_traverse_un_feuillage() {
        let mut srv = plateau(32);
        emplir(&mut srv, [8, 204, 8], [12, 206, 12], blocks::LEAVES);
        emplir(&mut srv, [10, 200, 10], [10, 205, 10], blocks::LOG);
        srv.world.verser([10, 207, 10], WATER, 1.0);
        couler(&mut srv, 20);
        let la = (0..32).flat_map(|x| (0..32).map(move |z| (x, z))).filter(|(x, z)| srv.world.get([*x, 207, *z]).is_some_and(|c| c.0 == WATER)).count();
        let v = total(&mut srv, 32, WATER);
        println!("{v:.2} m3 au sol, {la} feuilles mouillees");
        assert!(la == 0 && (v - 1.0).abs() < 0.06, "{v} m3, {la} feuilles");
    }

    /// Une chute naturelle : son rideau tient sans que rien ne coule, s'arrete a ce qu'on y pose, et reprend quand on l'ote.
    #[test]
    fn une_chute_naturelle_tombe_toujours() {
        let mut srv = plateau(16);
        // Un bief de pierre a huit metres de haut, plein d'une eau naturelle, ouvert vers +x ou pend le rideau.
        for (x, z) in (3..=8).flat_map(|x| (3..=9).map(move |z| (x, z))) {
            for y in 200..=208 {
                srv.world.set([x, y, z], if x == 3 || z == 3 || z == 9 || y < 208 { STONE } else { WATER }, 0);
            }
        }
        for (y, z) in (200..=208).flat_map(|y| (4..=8).map(move |z| (y, z))) {
            srv.world.set([9, y, z], WATER, lq::CHUTE);
        }
        let rideau = |srv: &mut Server| (200..=208).filter(|y| srv.world.get([9, *y, 6]) == Some((WATER, lq::CHUTE))).count();
        couler(&mut srv, 3);
        assert_eq!((rideau(&mut srv), srv.world.eaux_actives()), (9, 0), "le rideau tient, sans rien a calculer");
        srv.world.set([9, 205, 6], STONE, 0);
        couler(&mut srv, 3);
        assert_eq!(rideau(&mut srv), 3, "sous la pierre, plus d'eau");
        srv.world.set([9, 205, 6], AIR, 0);
        couler(&mut srv, 3);
        assert_eq!(rideau(&mut srv), 9, "il reprend");
        srv.world.set([8, 208, 6], STONE, 0);
        couler(&mut srv, 3);
        assert_eq!(rideau(&mut srv), 0, "sa riviere bouchee, il s'en va");
    }

    /// Un etang perche sans berge, comme l'ancien terrain en gardait, que l'on derange : il coule en nappe, sans laisser de colonnes debout.
    #[test]
    fn un_etang_perche_coule_en_nappe() {
        let mut srv = plateau(64);
        for (x, z) in (0..64).flat_map(|x| (0..64).map(move |z| (x, z))) {
            for y in 194..=205 {
                let bord = x == 0 || z == 0 || x == 63 || z == 63;
                let eau = (8..40).contains(&x) && y >= 200 && y < 205 || x >= 50 && (195..=198).contains(&y);
                srv.world.set([x, y, z], if bord || y == 194 || y < 200 && x < 50 { STONE } else if eau { WATER } else { AIR }, 0);
            }
        }
        srv.world.set([40, 200, 30], STONE, 0);
        srv.world.set([40, 200, 30], AIR, 0);
        for s in [1, 4, 15, 40] {
            let t = std::time::Instant::now();
            couler(&mut srv, s);
            let ms = t.elapsed().as_secs_f64() * 1000.0 / (s * 20) as f64;
            let haut = |x: i32, z: i32| (194..=206).rev().find_map(|y| srv.world.get([x, y, z]).filter(|c| c.0 == WATER && lq::filet(c.0, c.1).is_none()).map(|c| y as f64 - 200.0 + lq::hauteur(c.0, c.1))).unwrap_or(0.0);
            println!("  {s} s de plus, {ms:.2} ms par pas, {} puits :", srv.world.eaux_actives());
            for z in [10, 30] {
                println!("    {}", (4..60).map(|x| format!("{:.1}", haut(x, z))).collect::<Vec<_>>().join(" "));
            }
            let debout = (9..39).flat_map(|x| (2..62).map(move |z| (x, z))).filter(|&(x, z)| [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|d| haut(x, z) - haut(x + d.0, z + d.1) > 1.5).count() >= 2).count();
            println!("    {debout} colonnes debout");
            assert_eq!(debout, 0, "apres {s} s de plus");
        }
    }

    /// On ne se noie que la tete sous l'eau, et l'eau n'arrete une chute que si elle est assez profonde.
    #[test]
    fn la_hauteur_de_l_eau_compte() {
        let mut srv = plateau(16);
        cuve(&mut srv, [3, 200, 3], [6, 204, 6]);
        for x in 3..=6 {
            for z in 3..=6 {
                srv.world.verser([x, 200, z], WATER, 0.6);
            }
        }
        couler(&mut srv, 5);
        assert_eq!(srv.world.bain([4.5, 200.5, 4.5]), Some(WATER));
        assert_eq!(srv.world.bain([4.5, 200.7, 4.5]), None, "au-dessus de la surface");
        assert!((srv.world.fond_total([4, 200, 4]) - 0.6).abs() < 0.05);
    }
}
