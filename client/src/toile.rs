//! Les toiles d'un engin : une voile, une enveloppe de ballon. Leurs pieces disent comment on les a cousues et ce qui les tient ; le
//! tissu, lui, se plie. On le tend en un filet de noeuds relies par des fils qui ne s'allongent pas : le vent creuse une voile du
//! cote ou il la pousse, l'air chaud gonfle une enveloppe et l'arrondit, et sans lui elle retombe sur sa nacelle.
use super::*;
use std::collections::{BTreeMap, HashSet};

type P3 = [i32; 3];

/// Les carres d'une toile, au plus, a peu pres.
const CARRES: usize = 3000;
/// Le pas de temps du tissu (s).
const PAS: f32 = 1.0 / 60.0;
/// Une voile se coupe un peu plus ample que son cadre : un creux d'un dixieme de sa corde (`flot::CREUX`) prend 8/3 de son carre.
const AMPLE: f32 = 1.0 + 8.0 / 3.0 * (shared::science::engin::flot::CREUX * shared::science::engin::flot::CREUX) as f32;
/// Ce que pese un metre carre de tissu avec l'air qu'il entraine (kg), et le tissu seul.
const LOURD: f32 = 0.7;
const TISSU: f32 = 0.12;

/// Une case de toile : la piece dont elle est, et sa matiere.
pub type Case = (u16, u8);

pub struct Toile {
    pub membre: u16,
    /// L'enveloppe dont elle est (le rang dans `EnginVu::poches`) ; rien : une voile.
    pub poche: Option<usize>,
    /// Ou sont ses noeuds, et ou ils etaient au pas d'avant (dans la grille de l'engin, m).
    pub noeuds: Vec<Vec3>,
    avant: Vec<Vec3>,
    /// Ce que chacun montre d'aire, tournee vers dehors.
    aires: Vec<Vec3>,
    libre: Vec<bool>,
    carres: Vec<Carre>,
    /// Les fils : deux noeuds et leur longueur ; ceux qui vont droit d'abord, puis, des `biais`, ceux de travers.
    fils: Vec<(u32, u32, f32)>,
    biais: usize,
    /// De chaque noeud, ceux qui l'entourent.
    autour: Vec<Vec<u32>>,
    /// Ce que l'enveloppe tient, toute gonflee (m3), et le milieu de sa bouche.
    volume: f32,
    bouche: Vec3,
    /// Le sol sous l'engin, et la boite de ce qu'il a de raide.
    sol: f32,
    boite: (Vec3, Vec3),
    horloge: f32,
    coup: u32,
    temps: f32,
    /// Depuis combien de pas plus rien n'y bouge, et ce qu'elle recevait alors.
    repos: u32,
    recu: (Vec3, f32),
}
struct Carre {
    n: [u32; 4],
    piece: u16,
    uv: [[f32; 2]; 4],
}

/// Le vent et l'air chaud que recoit une toile, dans les axes de sa grille.
pub struct Air {
    /// Le vent qu'elle sent (m/s).
    pub vent: Vec3,
    /// Vers le haut du monde.
    pub haut: Vec3,
    /// Ce que l'enveloppe a de gonfle, et ce que son air pese de moins que l'autre (kg/m3).
    pub plein: f32,
    pub leger: f32,
}

/// Tend les toiles d'un groupe. `raides` : ce qui n'est pas de toile, et la tient.
pub fn tendre(membre: u16, cases: &HashMap<P3, Case>, raides: &HashSet<P3>, poches: &[([f32; 3], f32)]) -> Vec<Toile> {
    if cases.is_empty() {
        return Vec::new();
    }
    let s = [4, 8, 16].into_iter().find(|s| cases.len() / (s * s) as usize <= CARRES).unwrap_or(32i32);
    // Un noeud du reseau pris dans la toile n'est ni d'un cote ni de l'autre : elle s'y trouerait. On le cale la ou il y en a le moins.
    let mut pris = vec![0usize; (s * s * s) as usize];
    let mut long = vec![[0usize; 3]; s as usize];
    for c in cases.keys() {
        let [x, y, z] = c.map(|x| x.rem_euclid(s));
        pris[(x + s * (y + s * z)) as usize] += 1;
        [x, y, z].iter().enumerate().for_each(|(k, x)| long[*x as usize][k] += 1);
    }
    let cale: P3 = (0..s * s * s).map(|i| [i % s, i / s % s, i / s / s]).min_by_key(|c| (pris[(c[0] + s * (c[1] + s * c[2])) as usize], (0..3).map(|k| long[c[k] as usize][k]).sum::<usize>())).unwrap();
    let gros = |c: &P3| -> P3 { std::array::from_fn(|k| (c[k] - cale[k]).div_euclid(s)) };
    // De chaque maille : ses cases de toile, et si quelque chose la tient.
    let mut mailles: BTreeMap<P3, (Vec<P3>, bool)> = BTreeMap::new();
    for c in cases.keys() {
        let e = mailles.entry(gros(c)).or_default();
        e.0.push(*c);
        e.1 |= (0..6).any(|f| { let mut q = *c; q[f / 2] += 1 - 2 * (f as i32 % 2); raides.contains(&q) });
    }
    let point = |c: &P3| Vec3::new(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5) / 16.0;
    // La ou une ligne du reseau perce la toile, un carre relie les quatre mailles qui l'entourent.
    let mut rang: HashMap<P3, u32> = HashMap::new();
    let (mut noeuds, mut libre): (Vec<Vec3>, Vec<bool>) = Default::default();
    let mut cles: Vec<P3> = Vec::new();
    let mut carres: Vec<Carre> = Vec::new();
    for a in 0..3 {
        let (b, c) = ((a + 1) % 3, (a + 2) % 3);
        let mut lignes: BTreeMap<(i32, i32), Vec<i32>> = BTreeMap::new();
        for q in cases.keys().filter(|q| (q[b] - cale[b]).rem_euclid(s) == 0 && (q[c] - cale[c]).rem_euclid(s) == 0) {
            lignes.entry((q[b], q[c])).or_default().push(q[a]);
        }
        let mut deja: HashSet<P3> = HashSet::new();
        for ((qb, qc), mut l) in lignes {
            l.sort_unstable();
            let mut i = 0;
            while i < l.len() {
                let mut j = i;
                while j + 1 < l.len() && l[j + 1] == l[j] + 1 {
                    j += 1;
                }
                let (de, a_) = (l[i], l[j]);
                i = j + 1;
                // Elle longe la toile au lieu de la percer.
                if a_ - de > 3 {
                    continue;
                }
                let mut perce = [0; 3];
                (perce[a], perce[b], perce[c]) = ((de + a_) / 2, qb, qc);
                let g = gros(&perce);
                if !deja.insert(g) {
                    continue;
                }
                let ici = point(&perce);
                let n = [(-1, -1), (0, -1), (0, 0), (-1, 0)].map(|(x, y)| {
                    let mut k = g;
                    k[b] += x;
                    k[c] += y;
                    *rang.entry(k).or_insert_with(|| {
                        let m = mailles.get(&k);
                        noeuds.push(m.map_or(ici, |m| m.0.iter().map(point).sum::<Vec3>() / m.0.len() as f32));
                        libre.push(m.is_none_or(|m| !m.1));
                        cles.push(k);
                        noeuds.len() as u32 - 1
                    })
                });
                // Sa part de la tuile : un metre de toile la montre en entier.
                let (piece, matiere) = cases[&perce];
                let (u0, v0) = ((g[b] * s).rem_euclid(16) as f32 / 16.0, (g[c] * s).rem_euclid(16) as f32 / 16.0);
                let t = (s as f32 / 16.0).min(1.0);
                let (tu, tv) = atlas::tile_uv(shared::apport::T_SCIENCE + matiere as shared::blocks::Tile);
                let uv = [(0.0, 0.0), (t, 0.0), (t, t), (0.0, t)].map(|(x, y): (f32, f32)| [tu + (u0 + x).clamp(0.004, 0.996) / 32.0, tv + (v0 + y).clamp(0.004, 0.996) / 32.0]);
                carres.push(Carre { n, piece, uv });
            }
        }
    }
    orienter(&mut carres);
    border(&mut noeuds, &carres, &cles, &mailles, s);
    // Chaque toile a part.
    let mut chef: Vec<u32> = (0..noeuds.len() as u32).collect();
    fn trouver(l: &mut [u32], mut i: u32) -> u32 {
        while l[i as usize] != i {
            l[i as usize] = l[l[i as usize] as usize];
            i = l[i as usize];
        }
        i
    }
    for q in &carres {
        for k in 1..4 {
            let (x, y) = (trouver(&mut chef, q.n[0]), trouver(&mut chef, q.n[k]));
            chef[x as usize] = y;
        }
    }
    let mut par_chef: BTreeMap<u32, Vec<Carre>> = BTreeMap::new();
    for q in carres {
        par_chef.entry(trouver(&mut chef, q.n[0])).or_default().push(q);
    }
    let (mut bas, mut haut) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for c in raides {
        (bas, haut) = (bas.min(point(c)), haut.max(point(c)));
    }
    if raides.is_empty() {
        (bas, haut) = (Vec3::ZERO, Vec3::ZERO);
    }
    par_chef.into_values().filter(|l| l.len() > 2).map(|mut carres| {
        let mut vers: HashMap<u32, u32> = HashMap::new();
        let (mut n, mut l) = (Vec::new(), Vec::new());
        for q in &mut carres {
            for k in &mut q.n {
                *k = *vers.entry(*k).or_insert_with(|| {
                    n.push(noeuds[*k as usize]);
                    l.push(libre[*k as usize]);
                    n.len() as u32 - 1
                });
            }
        }
        let mut t = Toile { membre, poche: None, avant: n.clone(), aires: vec![Vec3::ZERO; n.len()], noeuds: n, libre: l, carres, fils: Vec::new(), biais: 0, autour: Vec::new(), volume: 0.0, bouche: Vec3::ZERO, sol: bas.y - 0.03, boite: (bas, haut), horloge: f32::NAN, coup: 0, temps: 0.0, repos: 0, recu: Default::default() };
        // Est-ce une enveloppe ? Sa bouche dit ou son air s'arrete.
        for (k, (b, v)) in poches.iter().enumerate() {
            let tient = t.contenance(Vec3::from(*b));
            if tient.abs() > 0.5 * v {
                if tient < 0.0 {
                    t.carres.iter_mut().for_each(|q| q.n.swap(1, 3));
                    t.carres.iter_mut().for_each(|q| q.uv.swap(1, 3));
                }
                (t.poche, t.bouche, t.volume) = (Some(k), Vec3::from(*b), tient.abs());
            }
        }
        // Le bord d'une voile est droit ; celui d'une bouche garde son tour.
        t.aligner(if t.poche.is_some() { 3 } else { 40 });
        if t.poche.is_some() {
            t.arrondir();
        }
        t.filer();
        t
    }).collect()
}

/// Tourne tous les carres du meme cote, de voisin en voisin.
fn orienter(carres: &mut [Carre]) {
    let mut bords: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
    for (i, q) in carres.iter().enumerate() {
        for k in 0..4 {
            let (a, b) = (q.n[k], q.n[(k + 1) % 4]);
            bords.entry((a.min(b), a.max(b))).or_default().push(i);
        }
    }
    let mut vu = vec![false; carres.len()];
    for i in 0..carres.len() {
        if vu[i] {
            continue;
        }
        vu[i] = true;
        let mut file = vec![i];
        while let Some(i) = file.pop() {
            for k in 0..4 {
                let (a, b) = (carres[i].n[k], carres[i].n[(k + 1) % 4]);
                for j in &bords[&(a.min(b), a.max(b))] {
                    if std::mem::replace(&mut vu[*j], true) {
                        continue;
                    }
                    let q = &mut carres[*j];
                    // Deux voisins bien tournes parcourent leur bord en sens contraires.
                    if (0..4).any(|k| (q.n[k], q.n[(k + 1) % 4]) == (a, b)) {
                        q.n.swap(1, 3);
                        q.uv.swap(1, 3);
                    }
                    file.push(*j);
                }
            }
        }
    }
}

/// Les noeuds du bord vont jusqu'au bord de la toile.
fn border(noeuds: &mut [Vec3], carres: &[Carre], cles: &[P3], mailles: &BTreeMap<P3, (Vec<P3>, bool)>, s: i32) {
    let mut bords: HashMap<(u32, u32), u32> = HashMap::new();
    let mut voisins: Vec<Vec<u32>> = vec![Vec::new(); noeuds.len()];
    for q in carres {
        for k in 0..4 {
            let (a, b) = (q.n[k], q.n[(k + 1) % 4]);
            *bords.entry((a.min(b), a.max(b))).or_default() += 1;
            voisins[a as usize].push(b);
            voisins[b as usize].push(a);
        }
    }
    let mut suite: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for ((a, b), n) in &bords {
        if *n == 1 {
            suite.entry(*a).or_default().push(*b);
            suite.entry(*b).or_default().push(*a);
        }
    }
    let avant = noeuds.to_vec();
    for i in suite.keys().map(|i| *i as usize) {
        let l = &voisins[i];
        let dedans = l.iter().map(|j| avant[*j as usize]).sum::<Vec3>() / l.len() as f32;
        let Some(d) = (avant[i] - dedans).try_normalize() else { continue };
        let mut loin = 0.0f32;
        for k in 0..27 {
            let q = [cles[i][0] + k % 3 - 1, cles[i][1] + k / 3 % 3 - 1, cles[i][2] + k / 9 - 1];
            for c in mailles.get(&q).iter().flat_map(|m| &m.0) {
                let v = Vec3::new(c[0] as f32 + 0.5, c[1] as f32 + 0.5, c[2] as f32 + 0.5) / 16.0 - avant[i];
                let x = v.dot(d);
                if (v - d * x).length() < 0.6 * s as f32 / 16.0 {
                    loin = loin.max(x + 0.5 / 16.0);
                }
            }
        }
        noeuds[i] = avant[i] + d * loin;
    }
}

impl Toile {
    /// Ce que tient cette surface, vue de sa bouche (m3).
    fn contenance(&self, bouche: Vec3) -> f32 {
        self.carres.iter().map(|q| {
            let p = q.n.map(|k| self.noeuds[k as usize] - bouche);
            (p[0].dot(p[1].cross(p[2])) + p[0].dot(p[2].cross(p[3]))) / 6.0
        }).sum()
    }
    /// Ce que l'escalier des cases met de dents a ses bords s'en va, sauf aux vrais coins.
    fn aligner(&mut self, tours: usize) {
        let mut bords: HashMap<(u32, u32), u32> = HashMap::new();
        for q in &self.carres {
            (0..4).for_each(|k| *bords.entry((q.n[k].min(q.n[(k + 1) % 4]), q.n[k].max(q.n[(k + 1) % 4]))).or_default() += 1);
        }
        let mut suite: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for ((a, b), _) in bords.iter().filter(|x| *x.1 == 1) {
            suite.entry(*a).or_default().push(*b);
            suite.entry(*b).or_default().push(*a);
        }
        for _ in 0..tours {
            let avant = self.noeuds.clone();
            for (i, l) in suite.iter().filter(|x| x.1.len() == 2 && self.libre[*x.0 as usize]) {
                let (p, a, b) = (avant[*i as usize], avant[l[0] as usize], avant[l[1] as usize]);
                if (a - p).normalize_or_zero().dot((b - p).normalize_or_zero()) < -0.4 {
                    self.noeuds[*i as usize] = p * 0.5 + (a + b) * 0.25;
                }
            }
        }
        self.avant.clone_from(&self.noeuds);
    }
    fn peser(&mut self) {
        self.aires.fill(Vec3::ZERO);
        for q in &self.carres {
            let p = q.n.map(|k| self.noeuds[k as usize]);
            let a = (p[2] - p[0]).cross(p[3] - p[1]) * 0.125;
            for k in q.n {
                self.aires[k as usize] += a;
            }
        }
    }
    /// La forme que l'air donne a l'enveloppe : ses aretes s'arrondissent, sans qu'elle perde de volume.
    fn arrondir(&mut self) {
        let mut l: Vec<HashSet<u32>> = vec![HashSet::new(); self.noeuds.len()];
        let mut bords: HashMap<(u32, u32), u32> = HashMap::new();
        for q in &self.carres {
            for k in 0..4 {
                let (a, b) = (q.n[k], q.n[(k + 1) % 4]);
                l[a as usize].insert(b);
                l[b as usize].insert(a);
                *bords.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        // La bouche garde sa place.
        let mut fixe: Vec<bool> = self.libre.iter().map(|x| !x).collect();
        for ((a, b), n) in bords {
            if n == 1 {
                (fixe[a as usize], fixe[b as usize]) = (true, true);
            }
        }
        for _ in 0..70 {
            let avant = self.noeuds.clone();
            for (i, v) in l.iter().enumerate().filter(|x| !fixe[x.0]) {
                let m = v.iter().map(|j| avant[*j as usize]).sum::<Vec3>() / v.len() as f32;
                self.noeuds[i] = avant[i].lerp(m, 0.5);
            }
            self.peser();
            let peau: f32 = self.aires.iter().map(|a| a.length()).sum();
            let manque = (self.volume - self.contenance(self.bouche)) / peau;
            for i in (0..fixe.len()).filter(|i| !fixe[*i]) {
                self.noeuds[i] += self.aires[i].normalize_or_zero() * manque;
            }
        }
        self.avant.clone_from(&self.noeuds);
    }
    /// Ses fils, longs comme on l'a coupee : le long des carres, et en travers.
    fn filer(&mut self) {
        let mut vus: HashSet<(u32, u32)> = HashSet::new();
        let mut bords: HashMap<(u32, u32), u32> = HashMap::new();
        for q in &self.carres {
            (0..4).for_each(|k| *bords.entry((q.n[k].min(q.n[(k + 1) % 4]), q.n[k].max(q.n[(k + 1) % 4]))).or_default() += 1);
        }
        let ample = if self.poche.is_some() { 1.0 } else { AMPLE };
        for (travers, q) in self.carres.iter().map(|q| (0, q)).chain(self.carres.iter().map(|q| (1, q))) {
            if travers == 1 && self.biais == 0 {
                self.biais = self.fils.len();
            }
            for (a, b) in [&[(0, 1), (1, 2), (2, 3), (3, 0)][..], &[(0, 2), (1, 3)]][travers].iter().copied() {
                let (a, b) = (q.n[a].min(q.n[b]), q.n[a].max(q.n[b]));
                if vus.insert((a, b)) {
                    // (Une ralingue borde la toile : elle, on la coupe juste.)
                    let ample = if bords.get(&(a, b)) == Some(&1) { 1.0 } else { ample };
                    self.fils.push((a, b, self.noeuds[a as usize].distance(self.noeuds[b as usize]) * ample));
                }
            }
        }
        self.autour = vec![Vec::new(); self.noeuds.len()];
        for (a, b) in bords.keys() {
            self.autour[*a as usize].push(*b);
            self.autour[*b as usize].push(*a);
        }
        self.peser();
    }

    /// Le tissu jusqu'a cet instant.
    pub fn vivre(&mut self, clock: f32, air: &Air, loin: bool) {
        if !self.horloge.is_finite() {
            self.affaisser(air);
        }
        if !self.horloge.is_finite() || clock < self.horloge || clock - self.horloge > 0.5 {
            self.horloge = clock - PAS;
        }
        // Rien ne la tient : on la laisse tendue.
        if self.libre.iter().all(|x| *x) {
            return;
        }
        let change = (air.vent - self.recu.0).length() > 0.25 || (air.plein - self.recu.1).abs() > 0.002;
        if change {
            self.repos = 0;
        }
        let mut n = 0;
        while self.horloge + PAS <= clock && n < 3 {
            self.horloge += PAS;
            n += 1;
            self.coup = self.coup.wrapping_add(1);
            // Au loin, elle bouge au ralenti : cela ne se voit pas.
            if self.repos > 40 || loin && self.coup % 3 != 0 {
                continue;
            }
            if self.repos == 0 {
                self.recu = (air.vent, air.plein);
            }
            self.pas(air);
        }
        if n == 3 {
            self.horloge = clock;
        }
        self.peser();
    }
    /// Vue pour la premiere fois a demi pleine, elle est deja tassee : elle ne se degonfle pas sous nos yeux.
    fn affaisser(&mut self, air: &Air) {
        if self.poche.is_none() || air.plein > 0.98 {
            return;
        }
        for i in (0..self.noeuds.len()).filter(|i| self.libre[*i]) {
            let monte = (self.noeuds[i] - self.bouche).dot(air.haut);
            self.noeuds[i] -= air.haut * (monte.max(0.0) * (1.0 - air.plein.max(0.04)));
        }
        self.avant.clone_from(&self.noeuds);
    }
    fn pas(&mut self, air: &Air) {
        self.temps += PAS;
        self.peser();
        let vite = air.vent.length();
        let fil = air.vent.normalize_or_zero();
        // Gonflee, l'air chaud pousse plus en haut qu'en bas ; et la toile garde ce qu'on y a mis.
        let gonfle = self.poche.map(|_| 900.0 * (air.plein - self.contenance(self.bouche) / self.volume));
        let mut bouge = 0.0f32;
        for i in 0..self.noeuds.len() {
            if !self.libre[i] {
                continue;
            }
            let (p, aire) = (self.noeuds[i], self.aires[i]);
            let n = aire.normalize_or_zero();
            let v = (p - self.avant[i]) / PAS;
            // Le vent tremble : une voile qu'il longe bat.
            let onde = (p.dot(fil) * 5.0 - self.temps * (2.0 + 2.5 * vite)).sin() * 0.10 * vite;
            let w = air.vent.dot(n) + onde - v.dot(n);
            let mut pression = 0.6 * w * w.abs() * if gonfle.is_some() { 0.4 } else { 1.3 };
            if let Some(g) = gonfle {
                pression += (g + air.leger * 9.81 * (p - self.bouche).dot(air.haut).max(0.0) * air.plein.sqrt()).clamp(-60.0, 60.0);
            }
            let a = n * (pression / LOURD).clamp(-150.0, 150.0) - air.haut * (9.81 * TISSU / LOURD);
            let neuf = p + (v * PAS * 0.97).clamp_length_max(0.12) + a * PAS * PAS;
            self.avant[i] = p;
            self.noeuds[i] = neuf;
        }
        let tours = if self.poche.is_some() { 10 } else { 40 };
        for tour in 0..tours {
            // (De travers, un tissu cede davantage : une fois sur deux suffit.)
            for &(a, b, l) in &self.fils[..if tour % 2 == 0 { self.fils.len() } else { self.biais }] {
                let (a, b) = (a as usize, b as usize);
                let d = self.noeuds[b] - self.noeuds[a];
                let long = d.length();
                if long < 1e-5 {
                    continue;
                }
                // Un fil tire ; il ne pousse presque pas, et le tissu fait des plis.
                let mut k = (long - l) / long;
                if k < 0.0 {
                    k *= 0.04;
                }
                match (self.libre[a], self.libre[b]) {
                    (true, true) => {
                        self.noeuds[a] += d * (0.5 * k);
                        self.noeuds[b] -= d * (0.5 * k);
                    }
                    (true, false) => self.noeuds[a] += d * k,
                    (false, true) => self.noeuds[b] -= d * k,
                    _ => {}
                }
            }
            if tour % 3 == 0 && self.poche.is_some() && air.plein < 0.95 {
                self.heurter();
            }
        }
        // Un tissu fort se plie sans se froisser : un pli trop court s'efface.
        let l = self.noeuds.clone();
        for (i, v) in self.autour.iter().enumerate().filter(|x| self.libre[x.0]) {
            let m = v.iter().map(|j| l[*j as usize]).sum::<Vec3>() / v.len() as f32;
            // (Sur un bord, il n'a de voisins que d'un cote : on ne l'y tire pas.)
            if v.len() == 4 {
                self.noeuds[i] = l[i].lerp(m, if self.poche.is_some() { 0.02 } else { 0.06 });
            }
        }
        for (p, q) in self.noeuds.iter().zip(&self.avant) {
            bouge = bouge.max(p.distance_squared(*q));
        }
        // (Un quart de millimetre par pas.)
        self.repos = if bouge < 0.00025 * 0.00025 { self.repos + 1 } else { 0 };
    }
    /// La toile qui retombe s'arrete au sol, et sur la nacelle.
    fn heurter(&mut self) {
        let (bas, haut) = self.boite;
        let (bas, haut) = (bas - 0.1, haut + 0.1);
        for i in 0..self.noeuds.len() {
            if !self.libre[i] {
                continue;
            }
            let p = &mut self.noeuds[i];
            if p.y < self.sol {
                p.y = self.sol;
                // Par terre, elle ne glisse guere.
                let a = self.avant[i];
                (p.x, p.z) = (a.x + 0.3 * (p.x - a.x), a.z + 0.3 * (p.z - a.z));
            }
            if p.cmpgt(bas).all() && p.cmplt(haut).all() {
                let l = [(p.x - bas.x, Vec3::NEG_X), (haut.x - p.x, Vec3::X), (haut.y - p.y, Vec3::Y), (p.z - bas.z, Vec3::NEG_Z), (haut.z - p.z, Vec3::Z)];
                let (d, vers) = l.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                *p += vers * d;
            }
        }
    }

    /// Le premier de ses carres que rencontre ce rayon (dans sa grille) : a quelle distance, de quelle piece, et sa normale.
    pub fn viser(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u16, Vec3)> {
        let mut pres: Option<(f32, u16, Vec3)> = None;
        for q in &self.carres {
            let p = q.n.map(|k| self.noeuds[k as usize]);
            for [a, b, c] in [[p[0], p[1], p[2]], [p[0], p[2], p[3]]] {
                let n = (b - a).cross(c - a);
                let vers = d.dot(n);
                if vers.abs() < 1e-9 {
                    continue;
                }
                let t = (a - o).dot(n) / vers;
                if t < 0.0 || t > pres.map_or(max, |e| e.0) {
                    continue;
                }
                let x = o + d * t;
                if [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (*v - *u).cross(x - *u).dot(n) >= -1e-7) {
                    pres = Some((t, q.piece, n.normalize_or_zero() * -vers.signum()));
                }
            }
        }
        pres
    }

    /// Le montre : `m` et `o` le placent dans l'image.
    pub fn dessiner(&self, out: &mut Vec<Vtx>, m: Mat3, o: Vec3, oeil: Vec3, lumiere: &impl Fn(Vec3) -> [u8; 4]) {
        // De chaque noeud : sa place, sa normale, sa lumiere.
        let l: Vec<(Vec3, Vec3, [u8; 4])> = self.noeuds.iter().zip(&self.aires).map(|(p, a)| {
            let (q, n) = (o + m * *p, m * a.normalize_or_zero());
            (q, n, lumiere(q + n * 0.2))
        }).collect();
        out.reserve(6 * self.carres.len());
        for q in &self.carres {
            let p = q.n.map(|k| &l[k as usize]);
            let plan = (p[2].0 - p[0].0).cross(p[3].0 - p[1].0);
            // On en voit l'endroit ou l'envers.
            let (cote, ordre) = if plan.dot(oeil - p[0].0) >= 0.0 { (1.0, [0, 1, 2, 0, 2, 3]) } else { (-1.0, [0, 2, 1, 0, 3, 2]) };
            for k in ordre {
                let c = (255.0 * pieces::ombre(p[k].1 * cote)) as u8;
                out.push(Vtx { pos: p[k].0.to_array(), uv: q.uv[k], color: [c, c, c, 255], light: p[k].2, tint: gfx::NO_TINT });
            }
        }
    }
    /// Jusqu'ou elle va d'un point (m).
    pub fn loin(&self, c: Vec3) -> f32 {
        self.noeuds.iter().map(|p| p.distance(c)).fold(0.0, f32::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::science::exemples as ex;

    /// Les cases de toile et le reste d'un montage, dans un seul groupe.
    fn cases(l: &ex::Montage) -> (HashMap<P3, Case>, HashSet<P3>) {
        let (mut toile, mut raide) = (HashMap::new(), HashSet::new());
        for (i, (p, plan, t)) in l.iter().enumerate() {
            let r = shared::science::geometrie::tour(*t);
            for k in 0..4096usize {
                let Some(c) = plan.corps_de(k) else { continue };
                let q = shared::science::geometrie::tourne(&r, shared::science::plan::milieu(k)).map(|x| (((x + 0.5) * 16.0) as i32).min(15));
                let q = [0, 1, 2].map(|k| p[k] * 16 + q[k]);
                if c.toile() { toile.insert(q, (i as u16, c.matiere)); } else { raide.insert(q); }
            }
        }
        (toile, raide)
    }
    fn souffler(t: &mut Toile, secondes: f32, air: &Air) -> std::time::Duration {
        let debut = std::time::Instant::now();
        let mut h = 10.0;
        t.horloge = h;
        for _ in 0..(secondes * 60.0) as usize {
            h += PAS;
            t.vivre(h + 0.001, air, false);
        }
        debut.elapsed()
    }

    /// Froide, la toile retombe ; l'air chaud la gonfle, et elle est ronde.
    #[test]
    fn un_ballon_se_gonfle_et_retombe() {
        let l = ex::montgolfiere(13);
        let (toile, raide) = cases(&l);
        let debut = std::time::Instant::now();
        let mut v = tendre(0, &toile, &raide, &[([6.5, 3.0, 6.5], 1076.0)]);
        assert_eq!(v.len(), 1, "une seule toile");
        let t = &mut v[0];
        println!("{} noeuds, {} carres, {} fils, {} tenus, {:.0} m3, tendu en {:?}", t.noeuds.len(), t.carres.len(), t.fils.len(), t.libre.iter().filter(|x| !**x).count(), t.volume, debut.elapsed());
        assert!(t.poche.is_some() && t.libre.iter().any(|x| !x) && t.carres.len() < 3500);
        let mut bords: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (i, q) in t.carres.iter().enumerate() {
            (0..4).for_each(|k| bords.entry((q.n[k].min(q.n[(k + 1) % 4]), q.n[k].max(q.n[(k + 1) % 4]))).or_default().push(i));
        }
        for ((a, _), l) in bords.iter().filter(|x| x.1.len() != 2) {
            assert!(l.len() == 1 && t.noeuds[*a as usize].y < 3.6, "elle n'est ouverte qu'a sa bouche");
        }
        let haut = |t: &Toile| t.noeuds.iter().map(|p| p.y).fold(0.0, f32::max);
        // Ronde : a mi-hauteur, tous ses noeuds sont a la meme distance de l'axe.
        let ronde = |t: &Toile| {
            let r: Vec<f32> = t.noeuds.iter().filter(|p| (p.y - 10.5).abs() < 1.0).map(|p| (p.x - 6.5).hypot(p.z - 6.5)).collect();
            let m = r.iter().sum::<f32>() / r.len() as f32;
            (m, r.iter().map(|x| (x / m - 1.0).abs()).fold(0.0, f32::max))
        };
        println!("tendue : haut {:.1}, rayon et ecart {:?}", haut(t), ronde(t));
        assert!(ronde(t).1 < 0.07, "elle n'a plus d'angles");
        let air = |plein: f32, leger: f32| Air { vent: Vec3::ZERO, haut: Vec3::Y, plein, leger };
        t.vivre(10.0, &air(0.03, 0.0), false);
        assert!(haut(t) < 5.0, "elle nait tassee : {}", haut(t));
        let temps = souffler(t, 12.0, &air(0.03, 0.0));
        let froid = haut(t);
        println!("froide : haut {froid:.1}, tient {:.0} m3, {:?} par pas", t.contenance(t.bouche), temps / 720);
        assert!(froid < 7.0, "elle retombe sur sa nacelle");
        assert!(t.noeuds.iter().all(|p| p.is_finite() && p.y >= -0.1));
        for k in 1..=8 {
            souffler(t, 4.0, &air(k as f32 / 8.0, 0.25));
            println!("gonflee a {} % : haut {:.1}, tient {:.0} m3", 100 * k / 8, haut(t), t.contenance(t.bouche));
        }
        let (r, e) = ronde(t);
        println!("chaude : haut {:.1}, rayon {r:.1}, ecart {e:.3}", haut(t));
        assert!(haut(t) > 15.5 && e < 0.10 && (t.contenance(t.bouche) / t.volume - 1.0).abs() < 0.08);
    }

    /// Le vent creuse la voile du cote ou il la pousse, d'un dixieme de sa corde.
    #[test]
    fn une_voile_se_gonfle_au_vent() {
        let l: ex::Montage = ex::voilier(true).into_iter().filter(|x| x.0[1] >= 2).collect();
        let (toile, raide) = cases(&l);
        let mut v = tendre(1, &toile, &raide, &[]);
        assert_eq!(v.len(), 1);
        let t = &mut v[0];
        let aire: f32 = { t.peser(); t.aires.iter().map(|a| a.length()).sum() };
        println!("{} noeuds, {} carres, {aire:.2} m2", t.noeuds.len(), t.carres.len());
        assert!((aire - 6.2).abs() < 0.5, "un triangle de cinq metres sur deux et demi");
        let z0 = 7.5 / 16.0;
        for sens in [1.0f32, -1.0] {
            let temps = souffler(t, 4.0, &Air { vent: Vec3::new(-6.5, 0.0, 2.0 * sens), haut: Vec3::Y, plein: 1.0, leger: 0.0 });
            // A deux metres de haut : la corde va du mat a la chute, que le vent ecarte un peu (elle vrille) ; le creux se mesure d'elle.
            let mut l: Vec<glam::Vec2> = t.noeuds.iter().filter(|p| (p.y - 4.1).abs() < 0.13).map(|p| glam::Vec2::new(p.x, (p.z - z0) * sens)).collect();
            l.sort_by(|a, b| a.x.total_cmp(&b.x));
            let (chute, mat) = (l[0], *l.last().unwrap());
            let corde = mat - chute;
            let creux = l.iter().map(|p| corde.perp_dot(*p - chute) / corde.length_squared()).fold(0.0f32, |a, x| a.max(x.abs()));
            let vrille = (chute.y - mat.y).atan2(corde.x).to_degrees();
            println!("vent {sens} : creux {:.1} % de {:.2} m, vrille {vrille:.0} degres, {:?} par pas", 100.0 * creux, corde.length(), temps / 240);
            assert!((0.04..0.14).contains(&creux) && (2.0..20.0).contains(&vrille));
        }
    }
}
