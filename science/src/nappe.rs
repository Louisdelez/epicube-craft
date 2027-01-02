//! Les liquides a l'air libre : l'eau d'une mare, d'un canal, d'une mine noyee, la lave d'une coulee. Le monde est fait de cases
//! d'un metre ; un **puits** est une file de cases ouvertes l'une sur l'autre, du sol au plafond, et la hauteur du liquide
//! qu'il tient est aussi son volume (un metre carre de fond). Deux puits voisins echangent par la face qu'ils partagent.
//!
//! - Le liquide va de la plus forte charge (sa hauteur, ou la pression sous un plafond) a la plus faible. Il a de l'elan, perd sa
//!   vitesse en debouchant (Bernoulli), frotte au fond (Manning), et file en lame epaisse s'il est visqueux (Poiseuille). Sous un
//!   certain seuil, la lave ne bouge plus (Bingham).
//! - Il passe un bord a la vitesse critique : c'est la loi du deversoir.
//! - Un puits plein jusqu'au plafond a une pression : elle se corrige jusqu'a ce qu'il y entre autant qu'il en sort (Hirt et Cook,
//!   1972). D'ou les vases communicants.
//! - Ce qui tombe tombe a la gravite, puis rejoint le puits du dessous.
//! - Un liquide peut en porter un autre, plus leger : le sol du second est la surface du premier, et il ne pese plus que de la difference de
//!   leurs densites. Il s'y etale comme le dit Fay (1971).
//! - Rien ne se perd : ce qui quitte un puits entre dans un autre. Une **reserve** (la mer, un grand lac) donne et prend sans
//!   changer de niveau.
//!
//! Seuls les puits qui bougent se calculent ; les autres dorment.
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub type P3 = [i32; 3];
pub const G: f64 = 9.81;
const COTES: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];
/// Ce que les parois et la surface prennent a un clapot, meme lent (1/s).
const CLAPOT: f64 = 0.05;
/// La surface d'une eau naturelle est un peu plus basse que ses berges (m).
pub const RASE: f64 = 0.875;
/// On ne cherche pas un fond, ni une surface, plus loin.
const LOIN: i32 = 400;

/// Une table rapide et toujours dans le meme ordre.
#[derive(Default, Clone)]
pub struct Melange(u64);
impl Hasher for Melange {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        for x in b {
            self.write_u32(*x as u32);
        }
    }
    fn write_u32(&mut self, x: u32) {
        self.0 = (self.0.rotate_left(5) ^ x as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_i32(&mut self, x: i32) {
        self.write_u32(x as u32);
    }
    fn write_usize(&mut self, x: usize) {
        self.write_u32(x as u32);
    }
}
type Table<K, V> = HashMap<K, V, BuildHasherDefault<Melange>>;

/// Ce que le liquide trouve dans une case.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Case {
    /// Rien n'y passe.
    Mur,
    /// De l'air, ou ce que le liquide emporte.
    Libre,
    /// Le meme liquide, en grand : il ne baisse pas quand on y puise.
    Reserve,
    /// Le meme liquide, au repos : sa hauteur dans la case (m), la part qui en est encore liquide.
    Repos(f64, f64),
}

/// Le monde, vu par le liquide.
pub trait Lieu {
    fn case(&self, p: P3) -> Case;
    /// La case d'a cote, dans l'un des quatre sens.
    fn voisine(&self, p: P3, sens: usize) -> P3 {
        [p[0] + COTES[sens][0], p[1], p[2] + COTES[sens][1]]
    }
    /// Un mur qui fuit : le liquide ne s'y pose pas, il le traverse et tombe dessous (un feuillage).
    fn crible(&self, _p: P3) -> bool {
        false
    }
    /// La case `p` est la premiere d'un puits : si ce qui y coule flotte sur un autre liquide, de combien la surface de celui-ci est plus basse
    /// qu'elle (m).
    fn creux(&self, _p: P3) -> Option<f64> {
        None
    }
}

/// Un liquide.
#[derive(Clone, Copy, Debug)]
pub struct Liquide {
    /// kg/m3, Pa.s, Pa.
    pub densite: f64,
    pub viscosite: f64,
    pub seuil: f64,
    /// Le frottement du fond (Manning).
    pub rugueux: f64,
    /// Ce qu'un sol retient sans le laisser courir (m).
    pub film: f64,
    /// Une roche fondue : elle s'epaissit en figeant.
    pub fige: bool,
}
pub const EAU: Liquide = Liquide { densite: 1000.0, viscosite: 1.0e-3, seuil: 0.0, rugueux: 0.03, film: 0.01, fige: false };
/// Le petrole brut, entre l'eau et le miel.
pub const PETROLE: Liquide = Liquide { densite: 870.0, viscosite: 0.05, seuil: 0.0, rugueux: 0.03, film: 0.01, fige: false };
/// Un basalte a 1 150 degres : bulles comprises, cent a deux cents pascals-secondes et un petit seuil.
pub const LAVE: Liquide = Liquide { densite: 2400.0, viscosite: 130.0, seuil: 120.0, rugueux: 0.05, film: 0.05, fige: true };

impl Liquide {
    /// Sa viscosite et son seuil quand il n'en reste de liquide que cette part (Krieger et Dougherty ; au-dela de 60 % de cristaux,
    /// c'est une roche).
    fn pate(&self, liquide: f64) -> (f64, f64) {
        if !self.fige {
            return (self.viscosite, self.seuil);
        }
        let k = (1.0 - (1.0 - liquide).clamp(0.0, 1.0) / 0.65).max(1e-3);
        (self.viscosite * k.powf(-1.6), self.seuil * k.powi(-3))
    }
}

/// Un puits et ce qu'il tient.
#[derive(Clone, Debug)]
pub struct Puits {
    /// Sa premiere case ouverte, au-dessus du sol.
    pub p: P3,
    /// La hauteur du liquide (m).
    pub v: f64,
    /// La part encore liquide (1, sauf pour la lave).
    pub liquide: f64,
    /// Une grande eau : sa surface ne bouge pas.
    pub reserve: bool,
    /// Son fond est un feuillage.
    crible: bool,
    /// Son fond est la surface d'un autre liquide, plus basse de tant que sa premiere case (m).
    flotte: bool,
    creux: f64,
    /// Sa charge (m), quand il est plein jusqu'au plafond.
    h: f64,
    /// Le premier mur au-dessus, s'il est connu.
    plafond: i32,
    /// Jusqu'ou on a regarde autour.
    vu: i32,
    pub actif: bool,
    calme: u16,
    /// Sa hauteur quand il s'est endormi, et celle que le monde montre (cm).
    dodo: f64,
    pub montre: i32,
    aretes: Vec<u32>,
    mort: bool,
    /// La plus grande vitesse qui le traverse (m/s), et de quel cote.
    pub vitesse: [f64; 2],
    /// L'elan de ce qui y arrive, par sens.
    arrive: [f32; 4],
}

/// La face commune de deux puits.
#[derive(Clone, Debug)]
struct Arete {
    a: u32,
    b: u32,
    /// Le seuil et le linteau ; le vrai seuil, si un liquide porte l'un des deux puits.
    bas: i32,
    haut: i32,
    seuil: f64,
    /// Un linteau la ferme en haut.
    clos: bool,
    sens: u8,
    /// De `a` vers `b` (m/s).
    u: f64,
    q: f64,
    aire: f64,
    frein: f64,
}

/// De l'eau qui tombe vers un puits.
#[derive(Clone, Debug)]
pub struct Chute {
    pub cle: P3,
    pub y: f64,
    pub vy: f64,
    pub v: f64,
    pub liquide: f64,
}

/// Ce qui s'est passe pendant un pas.
#[derive(Clone, Debug, Default)]
pub struct Bilan {
    /// Ou une chute arrive, et de combien (m3), a quelle vitesse.
    pub plouf: Vec<([f64; 3], f64, f64)>,
    /// Ce que les reserves ont donne (m3 ; negatif : repris).
    pub puise: f64,
}

#[derive(Clone, Debug, Default)]
pub struct Nappe {
    pub puits: Vec<Puits>,
    aretes: Vec<Arete>,
    /// Les puits de chaque colonne.
    de: Table<(i32, i32), Vec<u32>>,
    pub chutes: Vec<Chute>,
    /// Les trous sous une grande eau : la premiere case libre, et la hauteur d'eau au-dessus (m).
    trous: Vec<(P3, f64)>,
    /// Ce que les arrondis n'ont pas encore rendu (cm).
    reste: f64,
    /// La vraie hauteur des puits oublies depuis peu, et le centimetre qu'ils montrent : relus a l'arrondi, ils feraient une marche.
    vrais: Table<(i32, i32), Vec<(i32, i32, f64)>>,
    tours: u32,
    /// Des puits viennent d'etre oublies : leurs faces s'en vont avant le prochain pas, sinon leurs voisins s'y videraient.
    morts: bool,
}

fn plus(p: P3, dy: i32) -> P3 {
    [p[0], p[1] + dy, p[2]]
}

impl Nappe {
    pub fn vide(&self) -> bool {
        self.puits.is_empty() && self.chutes.is_empty() && self.trous.is_empty() && self.vrais.is_empty()
    }
    pub fn actifs(&self) -> usize {
        self.puits.iter().filter(|x| x.actif).count()
    }
    /// Tout le liquide qu'elle calcule (m3), reserves a part.
    pub fn volume(&self) -> f64 {
        self.puits.iter().filter(|x| !x.mort && !x.reserve).map(|x| x.v).sum::<f64>() + self.chutes.iter().map(|c| c.v).sum::<f64>()
            + (self.reste + self.vrais.values().flatten().map(|(_, m, v)| v * 100.0 - *m as f64).sum::<f64>()) / 100.0
    }
    /// Le puits dont le sol est ici.
    pub fn au(&self, p: P3) -> Option<&Puits> {
        self.indice(p).map(|i| &self.puits[i as usize])
    }
    fn indice(&self, p: P3) -> Option<u32> {
        self.de.get(&(p[0], p[2]))?.iter().copied().find(|i| self.puits[*i as usize].p == p)
    }
    /// A-t-elle affaire a cette colonne ?
    pub fn connait(&self, p: P3) -> bool {
        self.de.contains_key(&(p[0], p[2]))
    }
    /// Le puits eveille qui tient cette case, et la hauteur de sa surface.
    pub fn tient(&self, p: P3) -> Option<&Puits> {
        self.de.get(&(p[0], p[2]))?.iter().map(|i| &self.puits[*i as usize]).find(|x| !x.reserve && p[1] >= x.p[1] && (p[1] as f64) < x.p[1] as f64 + x.v.max(1.0))
    }

    /// Le puits qui passe par cette case ; on le lit dans le monde s'il dormait.
    pub fn puits_de(&mut self, lieu: &impl Lieu, p: P3) -> Option<u32> {
        let ici = lieu.case(p);
        if ici == Case::Mur {
            return None;
        }
        // Une grande eau : seule compte sa surface.
        if ici == Case::Reserve {
            let haut = (1..LOIN).find(|k| lieu.case(plus(p, *k)) != Case::Reserve).unwrap_or(LOIN);
            return Some(self.ranger(Puits { reserve: true, v: RASE, vu: i32::MAX, ..Puits::neuf(plus(p, haut - 1)) }));
        }
        let mut bas = 0;
        loop {
            match lieu.case(plus(p, bas - 1)) {
                Case::Mur => break,
                // De l'eau posee sur la grande eau en fait partie.
                Case::Reserve => return self.puits_de(lieu, plus(p, bas - 1)),
                _ => bas -= 1,
            }
            if bas < -LOIN {
                return None;
            }
        }
        let fond = plus(p, bas);
        if let Some(i) = self.indice(fond) {
            return Some(i);
        }
        let (mut v, mut chaud) = (0.0, 0.0);
        for k in 0..LOIN {
            let Case::Repos(x, l) = lieu.case(plus(fond, k)) else { break };
            v += x;
            chaud += x * l;
            if x < 0.999 {
                break;
            }
        }
        let liquide = if v > 0.0 { chaud / v } else { 1.0 };
        let montre = (v * 100.0).round() as i32;
        if let Some(l) = self.vrais.get_mut(&(fond[0], fond[2])) {
            if let Some(k) = l.iter().position(|x| x.0 == fond[1]) {
                let (_, m, vrai) = l.swap_remove(k);
                if m == montre {
                    v = vrai;
                } else {
                    self.reste += vrai * 100.0 - m as f64;
                }
            }
        }
        let porte = lieu.creux(fond);
        Some(self.ranger(Puits { v, liquide, dodo: v, montre, crible: lieu.crible(plus(fond, -1)), flotte: porte.is_some(), creux: porte.unwrap_or(0.0), ..Puits::neuf(fond) }))
    }
    fn ranger(&mut self, x: Puits) -> u32 {
        if let Some(i) = self.indice(x.p) {
            return i;
        }
        let i = self.puits.len() as u32;
        self.de.entry((x.p[0], x.p[2])).or_default().push(i);
        self.puits.push(x);
        i
    }

    /// Quelque chose a change dans cette case ou a cote : son puits s'eveille.
    pub fn eveiller(&mut self, lieu: &impl Lieu, p: P3) {
        if let Some(i) = self.puits_de(lieu, p) {
            let x = &mut self.puits[i as usize];
            if !x.reserve {
                (x.actif, x.calme) = (true, 0);
            } else {
                // Une grande eau ne s'eveille que vers les puits plus bas qu'elle.
                let q = x.p;
                // Un trou sous elle : elle s'y vide, de toute la pression de sa hauteur.
                let sous = plus(p, -1);
                if matches!(lieu.case(sous), Case::Libre | Case::Repos(..)) && lieu.case(p) == Case::Reserve && self.trous.iter().all(|t| t.0 != sous) {
                    self.trous.push((sous, (q[1] - p[1]) as f64 + RASE));
                }
                for s in 0..4 {
                    for k in 0..=(q[1] - p[1]).clamp(0, 64) {
                        let w = lieu.voisine(plus(q, -k), s);
                        if matches!(lieu.case(w), Case::Libre | Case::Repos(..)) {
                            if let Some(j) = self.puits_de(lieu, w).filter(|j| !self.puits[*j as usize].reserve) {
                                let y = &mut self.puits[j as usize];
                                (y.actif, y.calme) = (true, 0);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Ce liquide a perdu de sa chaleur ici : il en reste cette part de moins a l'etat liquide.
    pub fn perdre(&mut self, p: P3, part: f64) {
        for i in self.de.get(&(p[0], p[2])).into_iter().flatten() {
            let x = &mut self.puits[*i as usize];
            if !x.reserve && p[1] >= x.p[1] && (p[1] as f64) < x.p[1] as f64 + x.v.max(1.0) {
                x.liquide = (x.liquide - part).max(0.0);
            }
        }
    }

    /// Verse `v` metres cubes dans cette case. Rend ce qui n'a pas trouve de place.
    pub fn verser(&mut self, lieu: &impl Lieu, p: P3, v: f64, liquide: f64) -> f64 {
        let Some(i) = self.puits_de(lieu, p) else { return v };
        let x = &mut self.puits[i as usize];
        if x.reserve {
            return 0.0;
        }
        // De haut, cela tombe.
        if p[1] as f64 > x.surface() + 1.0 {
            self.chutes.push(Chute { cle: x.p, y: p[1] as f64 + 0.5, vy: 0.0, v, liquide });
            (x.actif, x.calme) = (true, 0);
            return 0.0;
        }
        x.liquide = (x.liquide * x.v + liquide * v) / (x.v + v).max(1e-12);
        x.v += v;
        (x.actif, x.calme) = (true, 0);
        0.0
    }

    /// Prend jusqu'a `v` metres cubes au puits de cette case. Rend ce qu'on a eu.
    pub fn puiser(&mut self, lieu: &impl Lieu, p: P3, v: f64) -> f64 {
        let Some(i) = self.puits_de(lieu, p) else { return 0.0 };
        let x = &mut self.puits[i as usize];
        if x.reserve {
            return v;
        }
        let pris = v.min(x.v);
        x.v -= pris;
        (x.actif, x.calme) = (true, 0);
        pris
    }

    /// Le monde a change dans ces colonnes : leurs puits se relisent. `dire` montre d'abord ce qu'ils tiennent.
    pub fn relire(&mut self, lieu: &impl Lieu, p: P3, dire: &mut impl FnMut(&Puits, i32)) {
        let mut vieux = Vec::new();
        for s in 0..5 {
            let q = if s < 4 { lieu.voisine(p, s) } else { p };
            vieux.extend(self.de.get(&(q[0], q[2])).into_iter().flatten().copied().filter(|i| {
                let x = &self.puits[*i as usize];
                x.reserve || (x.p[1] - 1..=x.vu.max(x.p[1])).contains(&q[1])
            }));
        }
        for i in vieux {
            self.oublier(i as usize, dire);
        }
        if let Some(l) = self.vrais.get_mut(&(p[0], p[2])) {
            l.retain(|(y, m, v)| {
                let ici = *y <= p[1] + 1;
                self.reste += if ici { v * 100.0 - *m as f64 } else { 0.0 };
                !ici
            });
        }
    }
    /// Les puits oublies de ces colonnes rendent leurs fractions de centimetre : l'un prend celles des autres, rien ne se perd.
    fn arrondir(&mut self, mut ici: impl FnMut(P3) -> bool, dire: &mut impl FnMut(&Puits, i32)) {
        let mut l: Vec<(P3, i32, f64)> = Vec::new();
        self.vrais.retain(|c, x| {
            x.retain(|(y, m, v)| {
                let p = [c.0, *y, c.1];
                let part = ici(p);
                if part {
                    l.push((p, *m, *v));
                }
                !part
            });
            !x.is_empty()
        });
        l.sort_unstable_by_key(|x| x.0);
        for (p, m, v) in l {
            let x = v * 100.0 + self.reste;
            let cm = x.round().max(0.0) as i32;
            self.reste = x - cm as f64;
            if cm != m {
                dire(&Puits { v: cm as f64 / 100.0, montre: cm, ..Puits::neuf(p) }, m);
            }
        }
    }
    fn oublier(&mut self, i: usize, dire: &mut impl FnMut(&Puits, i32)) {
        self.montrer_un(i, 0, dire);
        let x = &mut self.puits[i];
        x.mort = true;
        let p = x.p;
        self.morts = true;
        self.retirer(p, i as u32);
    }
    fn retirer(&mut self, p: P3, i: u32) {
        if let Some(l) = self.de.get_mut(&(p[0], p[2])) {
            l.retain(|k| *k != i);
        }
    }

    /// Ce que le monde doit montrer : chaque puits dont la hauteur a change d'au moins `seuil` centimetres (tous, s'ils dorment).
    pub fn montrer(&mut self, seuil: i32, dire: &mut impl FnMut(&Puits, i32)) {
        for i in 0..self.puits.len() {
            let x = &self.puits[i];
            if seuil <= 1 || x.actif {
                self.montrer_un(i, seuil, dire);
            } else if !x.reserve && !x.mort {
                // Ce qui dort se montre au centimetre, mais garde sa vraie hauteur : arrondie, elle ferait une marche, et la marche un
                // courant sans fin. Les restes de ceux qu'on a oublies reviennent des qu'ils font un centimetre.
                let x = &mut self.puits[i];
                if self.reste.abs() >= 1.0 && x.v * 100.0 + self.reste.trunc() >= 0.0 {
                    x.v += self.reste.trunc() / 100.0;
                    self.reste = self.reste.fract();
                    x.dodo = x.v;
                }
                let cm = (x.v * 100.0).round() as i32;
                if cm != x.montre {
                    let de = std::mem::replace(&mut x.montre, cm);
                    dire(x, de);
                }
            }
        }
        if seuil <= 1 || self.puits.is_empty() && self.chutes.is_empty() && self.trous.is_empty() {
            self.arrondir(|_| true, dire);
        }
    }
    fn montrer_un(&mut self, i: usize, seuil: i32, dire: &mut impl FnMut(&Puits, i32)) {
        let x = &mut self.puits[i];
        if x.reserve || x.mort {
            return;
        }
        let cm = (x.v * 100.0 + if seuil <= 1 { self.reste } else { 0.0 }).round().max(0.0) as i32;
        if seuil <= 1 {
            // Le centimetre pres se rend au suivant : rien ne se perd.
            self.reste += x.v * 100.0 - cm as f64;
            x.v = cm as f64 / 100.0;
            x.dodo = x.v;
        }
        if (cm - x.montre).abs() >= seuil.max(1) {
            let de = std::mem::replace(&mut x.montre, cm);
            dire(x, de);
        }
    }

    /// Montre tout de suite ce que tient le puits de cette case, a deux centimetres pres.
    pub fn montrer_ici(&mut self, lieu: &impl Lieu, p: P3, dire: &mut impl FnMut(&Puits, i32)) {
        if let Some(i) = self.puits_de(lieu, p) {
            self.montrer_un(i as usize, 2, dire);
        }
    }

    /// Oublie tout ce qui touche ces cases, apres l'avoir montre au centimetre.
    pub fn rendre(&mut self, mut ici: impl FnMut(P3) -> bool, dire: &mut impl FnMut(&Puits, i32)) {
        for i in 0..self.chutes.len() {
            if !ici(self.chutes[i].cle) {
                continue;
            }
            let c = std::mem::replace(&mut self.chutes[i].v, 0.0);
            match self.indice(self.chutes[i].cle) {
                Some(k) => self.puits[k as usize].v += c,
                None => self.reste += c * 100.0,
            }
        }
        self.chutes.retain(|c| c.v > 0.0);
        self.trous.retain(|t| !ici(t.0));
        self.arrondir(&mut ici, dire);
        for i in 0..self.puits.len() {
            let x = &self.puits[i];
            let (p, haut) = (x.p, x.v.max(x.montre as f64 / 100.0).ceil().max(1.0) as i32);
            if !x.mort && (0..haut).any(|k| ici(plus(p, k))) {
                self.oublier(i, dire);
            }
        }
        self.tasser();
    }

    /// Retire les puits morts ou endormis loin de tout ce qui bouge.
    fn tasser(&mut self) {
        self.morts = false;
        let garde: Vec<bool> = {
            let mut g: Vec<bool> = self.puits.iter().map(|x| x.actif && !x.mort).collect();
            for e in &self.aretes {
                let (a, b) = (e.a as usize, e.b as usize);
                if self.puits[a].actif && !self.puits[a].mort || self.puits[b].actif && !self.puits[b].mort {
                    g[a] |= !self.puits[a].mort;
                    g[b] |= !self.puits[b].mort;
                }
            }
            for c in &self.chutes {
                if let Some(i) = self.indice(c.cle) {
                    g[i as usize] |= !self.puits[i as usize].mort;
                }
            }
            // Ce qu'il n'a pas encore montre, il le garde.
            for (x, g) in self.puits.iter().zip(&mut g) {
                *g |= !x.mort && !x.reserve && ((x.v * 100.0 - x.montre as f64).abs() > 0.501);
            }
            g
        };
        let mut neuf = vec![u32::MAX; self.puits.len()];
        let mut l = Vec::with_capacity(self.puits.len());
        for (i, mut x) in std::mem::take(&mut self.puits).into_iter().enumerate() {
            if garde[i] {
                neuf[i] = l.len() as u32;
                x.aretes.clear();
                l.push(x);
            } else if !x.mort && !x.reserve {
                self.vrais.entry((x.p[0], x.p[2])).or_default().push((x.p[1], x.montre, x.v));
            }
        }
        self.puits = l;
        self.de.clear();
        for (i, x) in self.puits.iter().enumerate() {
            self.de.entry((x.p[0], x.p[2])).or_default().push(i as u32);
        }
        // Un puits dont un voisin s'en va devra le retrouver s'il s'eveille.
        for e in std::mem::take(&mut self.aretes) {
            let (a, b) = (neuf[e.a as usize], neuf[e.b as usize]);
            if a != u32::MAX && b != u32::MAX {
                let k = self.aretes.len() as u32;
                self.aretes.push(Arete { a, b, ..e });
                self.puits[a as usize].aretes.push(k);
                self.puits[b as usize].aretes.push(k);
            } else {
                for i in [a, b] {
                    if i != u32::MAX && !self.puits[i as usize].reserve {
                        let x = &mut self.puits[i as usize];
                        x.vu = x.p[1];
                    }
                }
            }
        }
    }

    /// Regarde autour de ce puits, jusqu'a la hauteur de son liquide : ses voisins, et son plafond.
    fn etendre(&mut self, lieu: &impl Lieu, i: usize) {
        let (p, v, vu, plafond) = { let x = &self.puits[i]; (x.p, x.v, x.vu, x.plafond) };
        let but = (p[1] + v.ceil().max(1.0) as i32).min(plafond);
        if vu > but || vu >= plafond {
            return;
        }
        for y in vu..=but {
            if y > p[1] && matches!(lieu.case([p[0], y, p[2]]), Case::Mur | Case::Reserve) {
                self.puits[i].plafond = y;
                self.fermer(i, None, y);
                break;
            }
            for s in 0..4 {
                let q = lieu.voisine([p[0], y, p[2]], s);
                if lieu.case(q) == Case::Mur {
                    self.fermer(i, Some(s), y);
                    continue;
                }
                let Some(j) = self.puits_de(lieu, q).filter(|j| *j as usize != i) else { continue };
                let deja = self.puits[i].aretes.iter().copied().find(|k| {
                    let e = &self.aretes[*k as usize];
                    (e.a == j || e.b == j) && e.haut >= y && e.bas <= y
                });
                match deja {
                    Some(k) => {
                        let e = &mut self.aretes[k as usize];
                        e.haut = e.haut.max(y + 1);
                    }
                    None => {
                        let k = self.aretes.len() as u32;
                        self.aretes.push(Arete { a: i as u32, b: j, bas: y, haut: y + 1, seuil: y as f64, clos: false, sens: s as u8, u: 0.0, q: 0.0, aire: 0.0, frein: 1.0 });
                        self.puits[i].aretes.push(k);
                        self.puits[j as usize].aretes.push(k);
                    }
                }
            }
            self.puits[i].vu = y + 1;
        }
    }

    /// Un mur borde ce puits a la hauteur `y` : les faces qui montaient jusque-la s'arretent.
    fn fermer(&mut self, i: usize, sens: Option<usize>, y: i32) {
        for k in &self.puits[i].aretes {
            let e = &mut self.aretes[*k as usize];
            let s = if e.a as usize == i { e.sens } else { e.sens ^ 1 } as usize;
            e.clos |= e.haut == y && sens.is_none_or(|x| x == s);
        }
    }

    /// Un pas de temps (s).
    pub fn pas(&mut self, lieu: &impl Lieu, l: &Liquide, dt: f64) -> Bilan {
        let mut bilan = Bilan::default();
        self.tours += 1;
        if self.morts || self.tours % 16 == 0 {
            self.tasser();
        }
        for (p, haut) in std::mem::take(&mut self.trous) {
            if lieu.case(plus(p, 1)) != Case::Reserve {
                continue;
            }
            let Some(i) = self.puits_de(lieu, p) else { continue };
            let cle = self.puits[i as usize].p;
            let en_l_air: f64 = self.chutes.iter().filter(|c| c.cle == cle).map(|c| c.v).sum();
            let place = (p[1] + 1 - cle[1]) as f64 - self.puits[i as usize].v - en_l_air;
            // La veine se contracte en passant : six dixiemes de ce que dit Torricelli.
            let m = (0.6 * (2.0 * G * haut).sqrt() * dt).min(place.max(0.0));
            let trop = -place;
            if trop > 1e-9 {
                // Ce qui n'y tient plus remonte dans la grande eau.
                let x = &mut self.puits[i as usize];
                let rend = trop.min(x.v);
                x.v -= rend;
                bilan.puise -= rend;
            }
            if m > 1e-9 {
                self.verser(lieu, p, m, 1.0);
                bilan.puise += m;
            }
            if m > 1e-9 || self.puits[i as usize].actif {
                self.trous.push((p, haut));
            }
        }
        let mut i = 0;
        while i < self.puits.len() {
            if self.puits[i].actif {
                self.etendre(lieu, i);
            }
            i += 1;
        }
        // Ce qui flotte monte et descend avec ce qui le porte ; il passe au-dessus du plus haut des deux sols, ou du mur qui les separe.
        if l.densite < EAU.densite {
            for x in self.puits.iter_mut().filter(|x| !x.reserve && !x.mort) {
                let porte = lieu.creux(x.p);
                (x.flotte, x.creux) = (porte.is_some(), porte.unwrap_or(0.0));
            }
            for e in &mut self.aretes {
                let (a, b) = (&self.puits[e.a as usize], &self.puits[e.b as usize]);
                e.seuil = if e.bas == a.p[1].max(b.p[1]) { a.sol().max(b.sol()) } else { e.bas as f64 };
            }
        }
        // La surface et la charge de chacun.
        let n = self.puits.len();
        let mut surf = vec![0.0f64; n];
        let mut h = vec![0.0f64; n];
        let mut plein = vec![false; n];
        for (i, x) in self.puits.iter().enumerate() {
            surf[i] = x.surface();
            // (Presque plein vaut plein : sinon un trou noye perdrait sa pression et son elan un pas sur deux.)
            plein[i] = !x.reserve && x.plafond != i32::MAX && surf[i] >= x.toit() - 0.02;
            h[i] = if plein[i] { x.h.max(x.toit()) } else { surf[i] };
        }
        // Les vitesses.
        let puits = &self.puits;
        for k in 0..self.aretes.len() {
            let e = &self.aretes[k];
            let (a, b) = (e.a as usize, e.b as usize);
            if !(puits[a].actif || puits[b].actif) {
                let e = &mut self.aretes[k];
                (e.u, e.q) = (0.0, 0.0);
                continue;
            }
            let (bas, haut) = (e.seuil, e.haut as f64);
            // (Sur l'eau, il ne pese que de ce qu'elle n'en porte pas, et rien ne le frotte que l'eau qu'il entraine.)
            let porte = puits[a].flotte && puits[b].flotte;
            let g = if porte { G * (1.0 - l.densite / EAU.densite) } else { G };
            let fond = |i: usize| (surf[i] - bas).clamp(0.0, if e.clos { haut - bas } else { f64::MAX });
            let (da, db) = (fond(a), fond(b));
            // Un jet qui sort d'un trou pousse depuis son milieu.
            let noye = |i: usize| e.clos && surf[i] >= haut - 1e-9;
            let pied = if noye(a) != noye(b) { (bas + haut) * 0.5 } else { bas };
            let moteur = g * (h[a].max(pied) - h[b].max(pied));
            // Ce qui peut passer vient de l'amont : sa profondeur, la section de la veine et sa plus grande vitesse. Un bord qui
            // se deverse prend la vitesse critique de toute l'energie qui arrive, elan compris. Une eau lente se contracte en
            // passant, jusqu'a la hauteur de l'aval ; une eau deja lancee passe de toute sa profondeur. (Sinon chaque bosse
            // attirerait plus d'eau que le creux d'a cote : une pente se couvrirait de dents de scie.)
            let passe = |u: f64| {
                let (am, pro, des, s) = if u > 0.0 { (a, da, db, e.sens) } else { (b, db, da, e.sens ^ 1) };
                let suit = puits[am].arrive[s as usize] as f64;
                let retenu = if des <= 1e-4 && !puits[am].reserve && !puits[am].crible { l.film } else { 0.0 };
                if noye(am) {
                    return (pro, pro, f64::MAX, suit);
                }
                let critique = (pro + suit * suit / (2.0 * g)) * 2.0 / 3.0;
                let veine = critique.max(des).min(pro);
                let aire = (veine + (pro - veine) * (suit / u.abs().max(1e-6)).min(1.0) - retenu).max(0.0);
                (pro, aire, if des < critique { (g * critique).sqrt().max(suit) } else { f64::MAX }, suit)
            };
            let sens = if e.u != 0.0 && e.u * moteur < 0.0 { e.u } else { moteur };
            let (pro, aire, _, suit) = passe(sens);
            let mut u = e.u;
            // Devant elle, un sol sec : rien n'y retient l'eau qui arrive, elle continue sur sa lancee.
            if (if sens > 0.0 { db } else { da }) <= 1e-4 && u.abs() < suit {
                u = suit * sens.signum();
            }
            let mut frein = 1.0;
            if aire <= 1e-9 {
                u = 0.0;
            } else {
                let am = if sens > 0.0 { a } else { b };
                let (mu, seuil) = l.pate(puits[am].liquide);
                // Un conduit plein frotte sur ses quatre parois ; une lame, sur son fond.
                let ep = if noye(am) { pro * 0.25 } else { pro.min(1.5) };
                let retient = 1.5 * seuil / (l.densite * ep);
                let force = if moteur.abs() > retient { moteur - retient * moteur.signum() } else { 0.0 };
                // L'elan de ce qui arrive deja dans ce sens ne se paie pas deux fois.
                let fond = if porte { 0.005 * u.abs() / ep } else { G * l.rugueux * l.rugueux * u.abs() / ep.powf(4.0 / 3.0) + 3.0 * mu / (l.densite * ep * ep) };
                let perd = CLAPOT + 0.5 * (u.abs() - suit).max(0.0) + fond;
                let part = |i: usize| if puits[i].reserve { 0.0 } else { 4.0 };
                frein = 1.0 / (1.0 + dt * dt * g * aire * (part(a) + part(b)));
                // Ce qui arrive plus vite pousse.
                let pousse = suit * (suit - u.abs()).max(0.0) * sens.signum();
                u = (u + dt * (force * frein + pousse)) / (1.0 + dt * perd);
                if force == 0.0 && seuil > 0.0 {
                    u = 0.0;
                }
            }
            let (_, aire, max, _) = passe(if u == 0.0 { sens } else { u });
            u = u.clamp(-max, max);
            let e = &mut self.aretes[k];
            (e.u, e.aire, e.q, e.frein) = (u, aire, u * aire, frein);
        }
        // Les puits pleins : leur pression change jusqu'a ce qu'il en sorte autant qu'il en entre.
        let pleins: Vec<usize> = (0..n).filter(|i| plein[*i]).collect();
        for _ in 0..if pleins.is_empty() { 0 } else { 30 } {
            let mut pire = 0.0f64;
            for i in &pleins {
                let x = &self.puits[*i];
                let (mut net, mut coef) = (0.0, 0.0);
                for k in &x.aretes {
                    let e = &self.aretes[*k as usize];
                    net += if e.b as usize == *i { e.q } else { -e.q };
                    coef += dt * G * e.frein * e.aire;
                }
                let place = (x.plafond - x.p[1]) as f64 - x.v;
                let trop = net - place / dt;
                if coef <= 1e-12 {
                    continue;
                }
                let neuf = (h[*i] + 1.5 * trop / coef).max(x.toit());
                let d = neuf - h[*i];
                if d == 0.0 {
                    continue;
                }
                pire = pire.max(d.abs());
                h[*i] = neuf;
                for k in x.aretes.clone() {
                    let e = &mut self.aretes[k as usize];
                    let du = dt * G * e.frein * d * if e.a as usize == *i { 1.0 } else { -1.0 };
                    if e.aire > 0.0 {
                        e.u += du;
                        e.q = e.u * e.aire;
                    }
                }
            }
            if pire < 1e-4 {
                break;
            }
        }
        // Personne ne donne plus qu'il n'a, ni ne recoit plus qu'il ne tient.
        let mut sort = vec![0.0f64; n];
        let mut entre = vec![0.0f64; n];
        for e in &mut self.aretes {
            let (am, _) = if e.q > 0.0 { (e.a as usize, e.b) } else { (e.b as usize, e.a) };
            if !self.puits[am].reserve {
                // Un pas ne vide jamais un puits sous le seuil qu'il passe.
                let dispo = (surf[am] - e.seuil).max(0.0) * 0.8;
                e.q = e.q.clamp(-dispo / dt, dispo / dt);
            }
            sort[am] += e.q.abs() * dt;
        }
        let garde: Vec<f64> = (0..n).map(|i| if self.puits[i].reserve || sort[i] <= self.puits[i].v { 1.0 } else { self.puits[i].v / sort[i] }).collect();
        for e in &mut self.aretes {
            let (am, av) = if e.q > 0.0 { (e.a as usize, e.b as usize) } else { (e.b as usize, e.a as usize) };
            e.q *= garde[am];
            entre[av] += e.q.abs() * dt;
        }
        // Un puits plein ne prend que ce qu'il rend lui-meme : on remonte de l'un a l'autre.
        let mut prend = vec![1.0f64; n];
        let serres: Vec<usize> = (0..n).filter(|i| !self.puits[*i].reserve && self.puits[*i].plafond != i32::MAX && entre[*i] > 0.0).collect();
        for _ in 0..if serres.is_empty() { 0 } else { 12 } {
            let mut change = 0.0f64;
            for i in &serres {
                let x = &self.puits[*i];
                let sort: f64 = x.aretes.iter().map(|k| &self.aretes[*k as usize]).filter(|e| if e.q > 0.0 { e.a as usize == *i } else { e.b as usize == *i }).map(|e| e.q.abs() * dt * prend[if e.q > 0.0 { e.b } else { e.a } as usize]).sum();
                let neuf = (((x.plafond - x.p[1]) as f64 - x.v + sort).max(0.0) / entre[*i]).min(1.0);
                change = change.max((prend[*i] - neuf).abs());
                prend[*i] = neuf;
            }
            if change < 1e-4 {
                break;
            }
        }
        // Le transport.
        let mut bouge = vec![0.0f64; n];
        let mut net = vec![0.0f64; n];
        let mut chaud: Vec<f64> = if l.fige { self.puits.iter().map(|x| x.v * x.liquide).collect() } else { Vec::new() };
        for x in &mut self.puits {
            x.vitesse = [0.0; 2];
            x.arrive = [0.0; 4];
        }
        for k in 0..self.aretes.len() {
            let e = &self.aretes[k];
            if e.q == 0.0 {
                continue;
            }
            let (am, av) = if e.q > 0.0 { (e.a as usize, e.b as usize) } else { (e.b as usize, e.a as usize) };
            let m = e.q.abs() * dt * prend[av];
            if prend[av] < 1.0 {
                self.aretes[k].u *= prend[av];
            }
            if m <= 0.0 {
                continue;
            }
            let e = &self.aretes[k];
            let (bas, d, u) = (e.seuil, COTES[e.sens as usize], e.u);
            for i in [am, av] {
                let x = &mut self.puits[i];
                if u.abs() > x.vitesse[0].hypot(x.vitesse[1]) {
                    x.vitesse = [u * d[0] as f64, u * d[1] as f64];
                }
            }
            let s = if e.q > 0.0 { e.sens } else { e.sens ^ 1 } as usize;
            let y = &mut self.puits[av].arrive[s];
            *y = y.max(u.abs() as f32);
            bouge[am] += m;
            bouge[av] += m;
            let liquide = self.puits[am].liquide;
            if self.puits[am].reserve {
                bilan.puise += m;
            } else {
                net[am] -= m;
                if l.fige {
                    chaud[am] -= m * liquide;
                }
            }
            let x = &self.puits[av];
            if bas - surf[av] > 0.75 {
                let cle = x.p;
                self.lacher(Chute { cle, y: bas, vy: 0.5 * G * dt, v: m, liquide });
            } else if x.reserve {
                bilan.puise -= m;
            } else {
                net[av] += m;
                if l.fige {
                    chaud[av] += m * liquide;
                }
            }
        }
        for i in 0..n {
            let x = &mut self.puits[i];
            if x.reserve {
                continue;
            }
            x.v = (x.v + net[i]).max(0.0);
            x.h = h[i];
            if l.fige && x.v > 1e-9 {
                x.liquide = (chaud[i] / x.v).clamp(0.0, 1.0);
            }
            if x.actif {
                // Un remous de deux centimetres par seconde dans une eau profonde ne change plus rien.
                if (x.v - x.dodo).abs() < 1e-3 && bouge[i] < (0.02 * x.v).max(1e-2) * dt {
                    x.calme += 1;
                } else {
                    (x.calme, x.dodo) = (0, x.v);
                }
                if x.calme > 24 {
                    (x.actif, x.dodo) = (false, x.v);
                }
            } else if (x.v - x.dodo).abs() > 0.005 {
                (x.actif, x.calme) = (true, 0);
            }
        }
        self.cribler(lieu, dt);
        self.tomber(lieu, dt, &mut bilan);
        bilan
    }

    /// De l'eau commence a tomber : avec celle qui vient de partir du meme endroit, s'il y en a.
    fn lacher(&mut self, x: Chute) {
        match self.chutes.iter_mut().rev().take(64).find(|c| c.cle == x.cle && (c.y - x.y).abs() < 0.3 && c.vy < 1.0) {
            Some(c) => {
                c.liquide = (c.liquide * c.v + x.liquide * x.v) / (c.v + x.v);
                c.v += x.v;
            }
            None => self.chutes.push(x),
        }
    }

    /// Un feuillage ne retient pas l'eau : en un clin d'oeil elle le traverse, et tombe de ses feuilles du bas. S'il trempe deja, elle reste.
    fn cribler(&mut self, lieu: &impl Lieu, dt: f64) {
        for i in 0..self.puits.len() {
            let x = &self.puits[i];
            if !x.crible || x.v <= 0.0 {
                continue;
            }
            let p = x.p;
            let Some(q) = (1..LOIN).map(|k| plus(p, -k)).find(|q| !lieu.crible(*q)) else { continue };
            let ouvert = match lieu.case(q) {
                Case::Libre => true,
                Case::Repos(h, _) => h < 0.99,
                _ => false,
            };
            let Some(j) = ouvert.then(|| self.puits_de(lieu, q)).flatten() else { continue };
            let cle = self.puits[j as usize].p;
            let x = &mut self.puits[i];
            let m = if x.v < 4e-3 { x.v } else { x.v * (1.0 - (-dt / 0.05).exp()) };
            x.v -= m;
            let liquide = x.liquide;
            self.lacher(Chute { cle, y: q[1] as f64 + 0.95, vy: 0.5 * G * dt, v: m, liquide });
        }
    }

    /// Ce qui tombe.
    fn tomber(&mut self, lieu: &impl Lieu, dt: f64, bilan: &mut Bilan) {
        let mut k = 0;
        while k < self.chutes.len() {
            let c = &mut self.chutes[k];
            // L'air freine une gerbe : une quinzaine de metres par seconde au plus.
            c.vy = (c.vy + (G - c.vy * c.vy * G / 225.0) * dt).min(15.0);
            c.y -= c.vy * dt;
            let (cle, y) = (c.cle, c.y);
            let i = match self.indice(cle) {
                Some(i) => i,
                // (Un bloc, ou un liquide plus lourd, a pu prendre la place ou il allait tomber : il se pose dessus.)
                None => match (0..4).find_map(|k| self.puits_de(lieu, [cle[0], (y.floor() as i32).max(cle[1]) + k, cle[2]])) {
                    Some(i) => i,
                    None => {
                        self.reste += self.chutes.swap_remove(k).v * 100.0;
                        continue;
                    }
                },
            };
            let x = &mut self.puits[i as usize];
            if y > x.surface() {
                k += 1;
                continue;
            }
            let c = self.chutes.swap_remove(k);
            bilan.plouf.push(([x.p[0] as f64 + 0.5, x.surface(), x.p[2] as f64 + 0.5], c.v, c.vy));
            if x.reserve {
                bilan.puise -= c.v;
                continue;
            }
            x.liquide = (x.liquide * x.v + c.liquide * c.v) / (x.v + c.v);
            x.v += c.v;
            (x.actif, x.calme) = (true, 0);
        }
    }

    /// La lave perd sa chaleur par le dessus et par le sol : sa croute epaissit comme la racine du temps (Stefan ; 8 cm en une
    /// heure, mesures de Hon et al., 1994, a Hawaii), et le rouge vif d'une coulee qui court rayonne davantage.
    pub fn refroidir(&mut self, dt: f64) {
        for x in self.puits.iter_mut().filter(|x| !x.reserve && x.v > 0.0) {
            x.liquide = refroidie(x.v, x.liquide, x.vitesse[0].hypot(x.vitesse[1]), dt);
        }
    }
}

/// La croute de la lave (m par racine de seconde), dessus et dessous ensemble.
pub const CROUTE: f64 = 2.2e-3;
/// Ce qui reste de liquide d'une lave epaisse de `v` metres, `dt` secondes plus tard.
pub fn refroidie(v: f64, liquide: f64, vitesse: f64, dt: f64) -> f64 {
    let croute = (1.0 - liquide) * v;
    let plus = (croute * croute + CROUTE * CROUTE * dt).sqrt();
    // Trente kilowatts par metre carre la ou le rouge se voit ; figer un metre cube en rend 1,4 milliard de joules.
    let vif = 3.0e4 * (vitesse / 0.3).min(1.0) * dt / 1.4e9;
    (1.0 - (plus + vif) / v.max(1e-3)).clamp(0.0, liquide)
}

impl Puits {
    /// Son vrai sol, et sa surface.
    fn sol(&self) -> f64 {
        self.p[1] as f64 - self.creux
    }
    pub fn surface(&self) -> f64 {
        self.sol() + self.v
    }
    /// Jusqu'ou il peut monter. (Une case tient un metre de liquide, ou qu'il commence : porte plus bas, il s'arrete plus bas.)
    fn toit(&self) -> f64 {
        self.plafond as f64 - self.creux
    }
    fn neuf(p: P3) -> Puits {
        Puits { p, v: 0.0, liquide: 1.0, reserve: false, crible: false, flotte: false, creux: 0.0, h: 0.0, plafond: i32::MAX, vu: p[1], actif: false, calme: 0, dodo: 0.0, montre: 0, aretes: Vec::new(), mort: false, vitesse: [0.0; 2], arrive: [0.0; 4] }
    }
}
