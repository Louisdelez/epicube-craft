//! Ce qui flotte et ce qui s'envole : la place que l'engin prend dans l'eau et dans l'air (Archimede).
//!
//! L'eau entre partout ou elle le peut : ce qu'un bord garde au sec porte, jusqu'a ce que ce bord passe sous l'eau. A l'envers,
//! l'air chaud reste sous ce qui le coiffe : une enveloppe ouverte en bas porte ce que l'air du dehors pese de plus que le sien.
//! Une coque qui avance leve des vagues : ce qu'elles emportent se calcule de sa forme (Michell).
use super::corps::*;
use super::{cases, Mouvement};
use crate::geometrie::*;
use crate::grille::Grille;
use crate::machine::Machine;
use crate::plan::{cube, pave, N};
use crate::unites::G;
use std::collections::{BTreeMap, VecDeque};
use std::f64::consts::PI;

/// Le cote d'un paquet de cases (m).
fn paquet() -> f64 {
    4.0 * cube()
}
/// Ce que garde d'air une toile qui vient de retomber, sur ce qu'elle tient gonflee.
const FROISSEE: f64 = 0.03;
/// Ce que l'air chaud d'une enveloppe perd par metre carre et par kelvin : il chauffe la toile, qui rayonne et que l'air lave.
const TOILE: f64 = 7.5;

/// Un paquet de cases, de vingt-cinq centimetres : ce qui y est plein, et ce que l'engin y garde au sec (m3).
#[derive(Clone, Debug)]
pub struct Paquet {
    pub membre: usize,
    pub element: usize,
    pub ou: V3,
    pub volume: f64,
    /// Ce qu'il s'etend, de son milieu, le long de chaque axe (m).
    demi: V3,
    /// Le creux dont il est ; rien : de la matiere.
    pub cale: Option<usize>,
}

impl Paquet {
    /// La part de lui sous une surface qui passe a `d` metres au-dessus de son milieu, et ce que ce milieu descend.
    fn sous(&self, r: &M3, haut: V3, d: f64) -> (f64, f64) {
        let u = retour(r, haut);
        let e = (0..3).map(|k| (u[k] * self.demi[k]).abs()).sum::<f64>().max(1e-4 * pave());
        let part = (0.5 + 0.5 * d / e).clamp(0.0, 1.0);
        (part, e * (1.0 - part))
    }
}

/// Une boite qui grandit.
#[derive(Clone, Copy)]
struct Etendue {
    somme: V3,
    poids: f64,
    bas: [i32; 3],
    haut: [i32; 3],
}
impl Etendue {
    const VIDE: Etendue = Etendue { somme: [0.0; 3], poids: 0.0, bas: [i32::MAX; 3], haut: [i32::MIN; 3] };
    fn case(&mut self, q: [i32; 3], poids: f64) {
        for k in 0..3 {
            self.somme[k] += (q[k] as f64 + 0.5) * cube() * poids;
            self.bas[k] = self.bas[k].min(q[k]);
            self.haut[k] = self.haut[k].max(q[k] + 1);
        }
        self.poids += poids;
    }
    fn paquet(&self, membre: usize, element: usize, cale: Option<usize>) -> Paquet {
        Paquet { membre, element, cale, volume: self.poids * cube().powi(3), ou: fois(self.somme, 1.0 / self.poids), demi: std::array::from_fn(|k| 0.5 * (self.haut[k] - self.bas[k]) as f64 * cube()) }
    }
}

/// Un creux que ses bords gardent au sec.
#[derive(Clone, Debug, Default)]
pub struct Cale {
    pub volume: f64,
    /// Par ou l'eau entrerait : des points, et la largeur que chacun compte (m).
    pub bords: Vec<(V3, f64)>,
    /// L'eau qui y est (kg), et ou elle s'amasse (axes du chassis).
    pub eau: f64,
    pub amas: V3,
}

/// Une poche ouverte en bas, ou l'air chaud s'amasse.
#[derive(Clone, Debug, Default)]
pub struct Poche {
    pub volume: f64,
    pub centre: V3,
    pub toile: f64,
    /// Son ouverture : son milieu, et jusqu'ou elle va de cote.
    pub bouche: V3,
    pub large: f64,
    pub element: usize,
    pub temperature: f64,
    /// L'air chaud qui y est vraiment (m3) : une enveloppe de tole est toujours pleine, une toile se gonfle et retombe.
    pub plein: f64,
    /// Ce que pese sa toile (kg) ; rien : des parois raides.
    pub etoffe: f64,
    /// Les blocs de cette toile.
    pub toiles: Vec<usize>,
}
impl Poche {
    /// Ce qu'elle a de gonfle, de 0 a 1.
    pub fn part(&self) -> f64 {
        self.plein / self.volume
    }
    /// Le milieu de son air chaud : il monte a mesure qu'elle se gonfle.
    pub fn milieu(&self) -> V3 {
        plus(self.bouche, fois(moins(self.centre, self.bouche), self.part().cbrt()))
    }
    fn ouverture(&self) -> f64 {
        PI * self.large * self.large
    }
}

#[derive(Default)]
pub struct Coque {
    pub paquets: Vec<Paquet>,
    pub cales: Vec<Cale>,
    pub poches: Vec<Poche>,
    /// Les cases qu'un bord garde au sec.
    sec: Grille,
    /// Ce que l'eau noie en ce moment (m3), et son milieu.
    pub noye: f64,
    pub centre: V3,
    vagues: (f64, f64, f64, f64),
}

impl Coque {
    pub fn lire(machine: &Machine, m: &Mouvement) -> Coque {
        let g = &m.flot.grille;
        let mut c = Coque::default();
        let n: usize = g.dim.iter().product();
        // Trop grand, on ne cherche pas ses creux.
        if n == 0 {
            return c;
        }
        let creuse = n <= 40_000_000;
        c.sec = Grille { min: g.min, dim: g.dim, plein: vec![0; n / 64 + 1] };
        let element: BTreeMap<P3, usize> = m.ordre.iter().enumerate().map(|(k, p)| (*p, k)).collect();
        let bloc = |q: [i32; 3]| element.get(&q.map(|x| x.div_euclid(N as i32))).copied();
        let mut paquets: BTreeMap<(usize, [i32; 3]), (Etendue, usize)> = BTreeMap::new();
        let v1 = cube().powi(3);
        let (dx, dy, dz) = (g.dim[0], g.dim[1], g.dim[2]);
        let en = |x: usize, y: usize, z: usize| (y * dz + z) * dx + x;
        let plein = |i: usize| g.plein[i / 64] >> (i % 64) & 1 == 1;
        let place = |i: usize| [(i % dx) as i32 + g.min[0], (i / (dx * dz)) as i32 + g.min[1], (i / dx % dz) as i32 + g.min[2]];
        let milieu = |q: [i32; 3]| q.map(|x| (x as f64 + 0.5) * cube());
        if creuse {
            for envers in [false, true] {
                // De proche en proche depuis le dehors, par le plus bas passage (par le plus haut, a l'envers) : `niveau` dit la hauteur
                // qu'il faut franchir pour sortir.
                let couche = |y: usize| if envers { dy - 1 - y } else { y };
                let mut niveau = vec![u16::MAX; n];
                let mut files: Vec<VecDeque<u32>> = vec![VecDeque::new(); dy];
                for y in 0..dy {
                    for z in 0..dz {
                        for x in 0..dx {
                            if x == 0 || z == 0 || y == 0 || x == dx - 1 || z == dz - 1 || y == dy - 1 {
                                let i = en(x, y, z);
                                niveau[i] = couche(y) as u16;
                                files[couche(y)].push_back(i as u32);
                            }
                        }
                    }
                }
                for h in 0..dy {
                    while let Some(i) = files[h].pop_front() {
                        let i = i as usize;
                        let (x, y, z) = (i % dx, i / (dx * dz), i / dx % dz);
                        let mut va = |j: usize, y: usize| {
                            if niveau[j] == u16::MAX && !plein(j) {
                                let l = couche(y).max(h);
                                niveau[j] = l as u16;
                                files[l].push_back(j as u32);
                            }
                        };
                        if x > 0 { va(i - 1, y) }
                        if x + 1 < dx { va(i + 1, y) }
                        if z > 0 { va(i - dx, y) }
                        if z + 1 < dz { va(i + dx, y) }
                        if y > 0 { va(i - dx * dz, y - 1) }
                        if y + 1 < dy { va(i + dx * dz, y + 1) }
                    }
                }
                // Les creux : les cases plus basses que ce qu'il faut franchir. (Un vide enferme de partout en est un aussi.)
                let garde = |i: usize| !plein(i) && (niveau[i] == u16::MAX || (niveau[i] as usize) > couche(i / (dx * dz)));
                let mut vu = vec![false; n];
                for i in 0..n {
                    if vu[i] || !garde(i) || (envers && niveau[i] == u16::MAX) {
                        continue;
                    }
                    let (mut lot, mut k) = (vec![i as u32], 0);
                    vu[i] = true;
                    let mut bords: BTreeMap<[i32; 3], (V3, f64)> = BTreeMap::new();
                    let mut toile: BTreeMap<[i32; 3], V3> = BTreeMap::new();
                    let mut centre = [0.0; 3];
                    while k < lot.len() {
                        let j = lot[k] as usize;
                        k += 1;
                        let q = place(j);
                        centre = plus(centre, milieu(q));
                        let (x, y, z) = (j % dx, j / (dx * dz), j / dx % dz);
                        let l = [(x > 0, j.wrapping_sub(1)), (x + 1 < dx, j + 1), (z > 0, j.wrapping_sub(dx)), (z + 1 < dz, j + dx), (y > 0, j.wrapping_sub(dx * dz)), (y + 1 < dy, j + dx * dz)];
                        for (f, (ok, w)) in l.into_iter().enumerate() {
                            if !ok {
                                continue;
                            }
                            if plein(w) {
                                // L'aire d'une surface courbe : les marches de l'escalier s'ajoutent en vecteurs, pas en longueurs.
                                let e = toile.entry(q.map(|x| x.div_euclid(4))).or_insert([0.0; 3]);
                                e[[0, 0, 2, 2, 1, 1][f]] += if f % 2 == 0 { -1.0 } else { 1.0 };
                            } else if garde(w) {
                                if !std::mem::replace(&mut vu[w], true) {
                                    lot.push(w as u32);
                                }
                            } else {
                                // Une case de son bord : au ras de la matiere, c'est par la que l'eau passe.
                                let e = bords.entry(place(w).map(|x| x.div_euclid(4))).or_insert(([0.0; 3], 0.0));
                                e.0 = plus(e.0, milieu(place(w)));
                                e.1 += 1.0;
                            }
                        }
                    }
                    let volume = lot.len() as f64 * v1;
                    let centre = fois(centre, 1.0 / lot.len() as f64);
                    // Un trou d'une main ne compte pas ; une poche d'air chaud se mesure en metres cubes.
                    if volume < if envers { 2.0 } else { 0.004 } {
                        continue;
                    }
                    let proche = |p: V3| (0..m.ordre.len()).min_by(|a, b| norme(moins(m.masses[*a].centre, p)).total_cmp(&norme(moins(m.masses[*b].centre, p)))).unwrap_or(0);
                    if envers {
                        let s: f64 = bords.values().map(|b| b.1).sum();
                        let bouche = fois(bords.values().fold([0.0; 3], |a, b| plus(a, b.0)), 1.0 / s.max(1.0));
                        // De quoi sont ses parois ?
                        let mut parois: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
                        for q in toile.keys().map(|q| q.map(|x| x * 4)) {
                            for f in std::iter::once([0; 3]).chain(FACES.map(|f| f.map(|x| 4 * x))) {
                                if let Some(e) = bloc(std::array::from_fn(|k| q[k] + f[k])) {
                                    parois.entry(e).or_insert_with(|| machine.pieces.get(&m.ordre[e]).map_or((0.0, 1.0), |q| {
                                        q.analyse.morceaux.iter().fold((0.0, 0.0), |a, x| if x.corps.toile() { (a.0 + x.masse, a.1) } else { (a.0, a.1 + x.masse) })
                                    }));
                                }
                            }
                        }
                        let (etoffe, raide) = parois.values().fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + if x.0 > 0.0 { 0.0 } else { x.1 }));
                        let toiles: Vec<usize> = parois.iter().filter(|x| x.1 .0 > 0.0).map(|x| *x.0).collect();
                        let etoffe = if etoffe > raide { etoffe } else { 0.0 };
                        let large = bords.values().map(|b| { let d = moins(fois(b.0, 1.0 / b.1), bouche); d[0].hypot(d[2]) }).fold(0.0, f64::max) + 0.15 * pave();
                        c.poches.push(Poche { volume, centre, toile: toile.values().map(|v| norme(*v)).sum::<f64>() * cube() * cube(), bouche, large, element: proche(plus(centre, [0.0, 0.5 * volume.cbrt(), 0.0])), temperature: 0.0, plein: if etoffe > 0.0 { FROISSEE * volume } else { volume }, etoffe, toiles });
                        continue;
                    }
                    let cale = c.cales.len();
                    let mut bords: Vec<(V3, f64)> = bords.into_values().map(|(p, w)| (moins(fois(p, 1.0 / w), [0.0, 0.5 * cube(), 0.0]), paquet())).collect();
                    // Du plus loin au milieu : seul le tour compte.
                    if bords.len() > 40 {
                        let mi = fois(bords.iter().fold([0.0; 3], |a, b| plus(a, b.0)), 1.0 / bords.len() as f64);
                        let mut l: Vec<(V3, f64)> = Vec::new();
                        for k in 0..32 {
                            let (s, co) = (k as f64 * PI / 16.0).sin_cos();
                            let b = *bords.iter().max_by(|a, b| (moins(a.0, mi)[0] * co + moins(a.0, mi)[2] * s).total_cmp(&(moins(b.0, mi)[0] * co + moins(b.0, mi)[2] * s))).unwrap();
                            if !l.iter().any(|x| x.0 == b.0) {
                                l.push(b);
                            }
                        }
                        bords = l;
                    }
                    for j in &lot {
                        let j = *j as usize;
                        c.sec.plein[j / 64] |= 1 << (j % 64);
                        let q = place(j);
                        let e = paquets.entry((cale, q.map(|x| x.div_euclid(4)))).or_insert((Etendue::VIDE, bloc(q).unwrap_or(usize::MAX)));
                        e.0.case(q, 1.0);
                    }
                    c.cales.push(Cale { volume, bords, ..Default::default() });
                    for (_, e) in paquets.iter_mut().filter(|x| x.0 .0 == cale) {
                        if e.1 == usize::MAX {
                            e.1 = proche(fois(e.0.somme, 1.0 / e.0.poids));
                        }
                    }
                }
            }
        }
        for ((cale, _), (p, e)) in &paquets {
            c.paquets.push(p.paquet(0, *e, Some(*cale)));
        }
        // La matiere elle-meme.
        let mut pleins: BTreeMap<(usize, [i32; 3]), Etendue> = BTreeMap::new();
        for (e, p) in m.ordre.iter().enumerate() {
            match machine.pieces.get(p) {
                Some(q) => {
                    for (o, k) in cases(*p, q) {
                        let corps = q.analyse.morceaux[k].corps;
                        let taille_ = q.analyse.morceaux[k].part;
                        let r = o.map(|x| (x / cube()).floor() as i32);
                        let mut part = corps.volume() * taille_;
                        if corps.plate() {
                            // Une tole ne prend que son epaisseur ; mais au bord d'un creux sec, l'eau s'arrete a elle, et une double peau
                            // enferme de l'air.
                            let mut pres = 0;
                            let mut sec = false;
                            for f in FACES {
                                let w = std::array::from_fn(|i| r[i] + f[i]);
                                pres += g.plein(w) as u32;
                                sec |= c.sec.plein(w);
                            }
                            if sec || pres >= 5 {
                                part = 1.0;
                            }
                        }
                        pleins.entry((e, r.map(|x| x.div_euclid(4)))).or_insert(Etendue::VIDE).case(r, part);
                    }
                }
                None => {
                    for i in (0..crate::plan::CASES).map(crate::plan::place) {
                        let r: [i32; 3] = std::array::from_fn(|k| p[k] * N as i32 + i[k] as i32);
                        pleins.entry((e, r.map(|x| x.div_euclid(8) * 2))).or_insert(Etendue::VIDE).case(r, 1.0);
                    }
                }
            }
        }
        for ((e, _), p) in pleins {
            if p.poids > 0.0 {
                c.paquets.push(p.paquet(m.membre[e], e, None));
            }
        }
        c
    }

    /// Ce point est-il dans un creux que l'eau n'a pas rempli ?
    pub fn seche(&self, p: V3) -> bool {
        self.sec.plein(p.map(|x| (x / cube()).floor() as i32)) && self.cales.iter().all(|c| c.eau < 900.0 * c.volume)
    }

    /// Au debut d'un battement : l'eau entre par-dessus les bords et s'amasse au plus bas, l'air chaud des poches se refroidit.
    /// `eau` : sa densite, et la hauteur de sa surface le long de `haut`.
    pub fn vivre(&mut self, corps: &Corps, eau: Option<(f64, f64)>, haut: V3, dehors: (f64, f64), chaleurs: &BTreeMap<P3, f64>, dt: f64) {
        let place = corps.places()[0];
        for (k, c) in self.cales.iter_mut().enumerate() {
            if let Some((rho, y)) = eau {
                for (p, large) in &c.bords {
                    let d = y - scalaire(place.point(*p), haut);
                    // (Dedans, l'eau peut deja etre aussi haute : elle n'entre plus quand tout est plein.)
                    let vide = (rho * c.volume - c.eau).max(0.0);
                    if d > 0.0 && vide > 0.0 {
                        c.eau += (0.6 * rho * large * d.min(1.0) * (2.0 * G * d).sqrt() * dt).min(vide);
                    }
                }
            }
            if c.eau > 0.0 {
                let mut l: Vec<(f64, V3, f64)> = self.paquets.iter().filter(|p| p.cale == Some(k)).map(|p| { let q = place.point(p.ou); (scalaire(q, haut), q, p.volume) }).collect();
                l.sort_by(|a, b| a.0.total_cmp(&b.0));
                let rho = eau.map_or(1000.0, |e| e.0);
                let (mut reste, mut s) = (c.eau / rho, [0.0; 3]);
                for (_, q, v) in l {
                    let v = v.min(reste);
                    s = plus(s, fois(q, v));
                    reste -= v;
                    if reste <= 0.0 {
                        break;
                    }
                }
                c.amas = fois(s, rho / c.eau);
            }
        }
        let (t0, rho0) = dehors;
        for p in &mut self.poches {
            p.temperature = p.temperature.max(t0);
            // Ce qui brule sous sa bouche, ou dedans, lui donne sa chaleur.
            let (mut q, mut loin) = (0.0, 0.0);
            for (ou, j) in chaleurs {
                let d = moins(au_milieu(ou), p.bouche);
                if d[0].hypot(d[2]) < p.large + 0.7 * pave() && d[1] > -4.0 * pave() && d[1] < p.volume.cbrt() * 1.5 {
                    q += j;
                    loin += j * (-d[1]).max(0.5 * pave());
                }
            }
            // La toile se gonfle. Le panache du feu entraine l'air qu'il traverse, d'autant plus qu'il monte (Zukoski, Heskestad) : c'est
            // lui qui entre par la bouche.
            let kw = q / dt / 1000.0;
            let mut jet = 0.0;
            if kw > 0.1 && p.part() < 1.0 {
                let z = loin / q;
                let entre = (0.071 * kw.cbrt() * z.powf(5.0 / 3.0) + 0.0018 * kw) * dt;
                let dedans = rho0 * t0 / p.temperature * p.plein;
                p.temperature = (dedans * p.temperature + entre * t0) / (dedans + entre);
                p.plein = (dedans + entre) * p.temperature / (rho0 * t0);
                // Au milieu du panache, l'air monte : ce qu'il pousse tient la toile ouverte.
                jet = 0.5 * rho0 * (1.03 * kw.cbrt() / z.cbrt()).powi(2);
            }
            // Ce que la toile pese de plus que l'air chaud n'en porte appuie dessus, et le chasse par la bouche (Bernoulli).
            if p.etoffe > 0.0 {
                let part = p.part().min(1.0);
                let trop = G * (p.etoffe * part.powf(2.0 / 3.0) - rho0 * (1.0 - t0 / p.temperature) * p.plein);
                let appui = trop / p.plein.powf(2.0 / 3.0) - jet;
                if appui > 0.0 {
                    p.plein = (p.plein - 0.6 * p.ouverture() * (2.0 * appui / rho0).sqrt() * dt).max(FROISSEE * p.volume);
                }
            }
            let c = 1005.0 * rho0 * t0 / p.temperature * p.plein;
            let perte = TOILE * p.toile * p.part().min(1.0).powf(2.0 / 3.0);
            let avant = p.temperature;
            // (L'air qui se dilate sort par le bas, et emporte sa part : un kilo reste un kilo chauffe a pression constante.)
            let t = (p.temperature + q / c + perte * dt / c * t0) / (1.0 + perte * dt / c);
            p.temperature = t.min(1200.0);
            // Pleine, ce qui se dilate sort, et ce qui se resserre laisse entrer l'air du dehors ; a demi pleine, c'est la toile qui suit.
            if p.part() < 0.999 {
                p.plein *= p.temperature / avant;
            }
            p.plein = p.plein.min(p.volume);
        }
    }

    /// Les masses qu'il porte dans ses creux : l'eau, et l'air chaud de ses poches (axes du chassis ; kg).
    pub fn charges(&self, corps: &Corps, dehors: (f64, f64)) -> Vec<(V3, f64)> {
        let mut l: Vec<(V3, f64)> = self.cales.iter().filter(|c| c.eau > 0.0).map(|c| (c.amas, c.eau)).collect();
        l.extend(self.poches.iter().map(|p| (corps.places()[0].point(p.milieu()), p.plein * dehors.1 * dehors.0 / p.temperature.max(dehors.0))));
        l
    }

    /// Archimede, et les vagues que l'engin leve : ajoute a chaque bloc ce qu'il recoit.
    #[allow(clippy::too_many_arguments)]
    pub fn porter(&mut self, corps: &Corps, eau: Option<(f64, f64, V3)>, haut: V3, air: (f64, f64), g: f64, recus: &mut [V6], h: f64) {
        let places = corps.places();
        for p in &self.poches {
            let c = places[0].point(p.milieu());
            for (a, b) in recus[p.element].iter_mut().zip(force_en(c, fois(haut, air.1 * g * p.plein))) {
                *a += b;
            }
        }
        (self.noye, self.centre) = (0.0, [0.0; 3]);
        let Some((rho, y, courant)) = eau else { return };
        let mut mouilles: Vec<(V3, f64)> = Vec::new();
        let mut ligne = 0.0;
        for p in &self.paquets {
            let q = places[p.membre].point(p.ou);
            let d = y - scalaire(q, haut);
            let (part, descend) = p.sous(&places[p.membre].r, haut, d);
            if part <= 0.0 {
                continue;
            }
            let v = part * p.volume;
            // La poussee passe par le milieu de ce qui est sous l'eau.
            let q = moins(q, fois(haut, descend));
            for (a, b) in recus[p.element].iter_mut().zip(force_en(q, fois(haut, rho * g * v))) {
                *a += b;
            }
            self.noye += v;
            self.centre = plus(self.centre, fois(q, v));
            if part < 1.0 {
                ligne += p.volume / (2.0 * norme(p.demi) / 3f64.sqrt());
            }
            mouilles.push((q, v));
        }
        if self.noye <= 0.0 {
            return;
        }
        self.centre = fois(self.centre, 1.0 / self.noye);
        // Ce qui danse sur l'eau leve des vagues, et s'y use ; une coque qui avance en traine d'autres.
        let v = moins(corps.vitesse(0, self.centre), courant);
        let monte = scalaire(v, haut);
        let m = corps.masse();
        if ligne > 0.0 {
            let c = 0.5 * (rho * g * ligne * m).sqrt() * ligne.min(1.0).sqrt();
            let f = -c * monte / (1.0 + h * c / m);
            let e = self.paquets[0].element;
            for (a, b) in recus[e].iter_mut().zip(force_en(self.centre, fois(haut, f))) {
                *a += b;
            }
        }
        let plat = moins(v, fois(haut, monte));
        let vite = norme(plat);
        if ligne > 0.0 && vite > 0.4 {
            let u = fois(plat, 1.0 / vite);
            let (v0, w0, _, d0) = self.vagues;
            let cle = u[0].atan2(u[2]);
            if (vite / v0.max(1e-3) - 1.0).abs() > 0.04 || (self.noye / w0.max(1e-9) - 1.0).abs() > 0.08 || (cle - d0).abs() > 0.08 {
                let travers = vectoriel(haut, u);
                let l: Vec<(f64, f64, f64, f64)> = mouilles.iter().map(|(q, w)| (scalaire(*q, u), scalaire(*q, travers), y - scalaire(*q, haut), *w)).collect();
                self.vagues = (vite, self.noye, michell(&l, vite, rho, g).min(0.12 * rho * g * self.noye) / (vite * vite), cle);
            }
            let k = self.vagues.2 * vite;
            let f = fois(plat, -k / (1.0 + h * k / m));
            // Elles tirent sur toute la coque : chacun sa part.
            for p in &self.paquets {
                let q = places[p.membre].point(p.ou);
                let part = p.sous(&places[p.membre].r, haut, y - scalaire(q, haut)).0 * p.volume / self.noye;
                if part > 0.0 {
                    for (a, b) in recus[p.element].iter_mut().zip(force_en(self.centre, fois(f, part))) {
                        *a += b;
                    }
                }
            }
        }
    }

    /// Ce que l'eau qui l'entoure ajoute a son inertie, le long de chaque axe du chassis (kg).
    pub fn entraine(&self, haut: V3, rho: f64) -> V3 {
        if self.noye <= 0.0 {
            return [0.0; 3];
        }
        // Une coque deux fois plus large que profonde : autant d'eau qu'elle en deplace la suit de haut en bas, la moitie de cote.
        let m = rho * self.noye;
        std::array::from_fn(|k| m * (0.1 + 0.9 * haut[k] * haut[k]))
    }
}

/// La resistance des vagues d'une coque mince (Michell, 1898) : `l`, ce qu'elle deplace, paquet par paquet : le long, de cote, la
/// profondeur, le volume.
pub fn michell(l: &[(f64, f64, f64, f64)], v: f64, rho: f64, g: f64) -> f64 {
    let k0 = g / (v * v);
    let mut r = 0.0;
    const PAS: usize = 60;
    // L'angle des vagues, de zero a un quart de tour ; tout pres du quart de tour, elles sont trop courtes pour compter.
    for i in 0..PAS {
        let t = (i as f64 + 0.5) / PAS as f64 * 0.5 * PI;
        let lambda = 1.0 / t.cos();
        let k = k0 * lambda * lambda;
        if k * 0.5 * paquet() > 25.0 {
            break;
        }
        for sens in [1.0, -1.0] {
            let (mut re, mut im) = (0.0, 0.0);
            let (kx, ky) = (k0 * lambda, sens * k * t.sin());
            // Un paquet n'est pas un point.
            let fin = |k: f64| { let a = 0.5 * k * paquet(); if a.abs() < 1e-6 { 1.0 } else { a.sin() / a } };
            let forme = fin(kx) * fin(ky);
            for (x, y, z, w) in l {
                let a = w * (-k * z.max(0.0)).exp();
                let p = kx * x + ky * y;
                re += a * p.cos();
                im += a * p.sin();
            }
            r += 0.5 * (0.5 * kx * forme).powi(2) * (re * re + im * im) * lambda.powi(3);
        }
    }
    4.0 * rho * g * g / (PI * v * v) * r * 0.5 * PI / PAS as f64
}
