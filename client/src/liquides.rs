//! Le dessin de l'eau et de la lave : leur surface suit la vraie hauteur de chaque case (voir `shared::liquide`), s'incline la ou
//! elles coulent, et finit en bord arrondi. Ce qui tombe se dessine en filets, qui se rejoignent en rideau. La lave passe sous l'eau,
//! et l'eau la recouvre ; le petrole flotte, pose sur la surface de l'eau qui le porte, et se souleve avec elle.
use crate::gfx::Vtx;
use crate::atlas::tile_uv;
use crate::mesh::{INSET, P};
use shared::blocks::{self, B, LAVA, WATER};
use shared::liquide as lq;
use shared::chunk::H;
use std::collections::HashSet;

const LAYER: usize = P * P;
/// `light.w` d'une eau qui tombe (le shader fait defiler sa texture et la blanchit) ; d'une surface, de `CALME` a 255 selon ce qu'elle
/// peut onduler.
const CHUTE: u8 = 200;
const CALME: u8 = 231;
/// `light.w` d'une lave ; sa couleur porte alors l'etat de sa croute (`lave_vue` en fait la chaleur).
pub const LAVE: u8 = 60;
/// `light.w` d'un petrole par terre ; un de plus, et jusqu'a douze, selon la houle de l'eau qui le porte. Sa couleur dit alors son epaisseur
/// (voir `epais`), et le shader en fait un miroir noir (`petrole_vue`).
pub const HUILE: u8 = 217;
pub fn huileux(code: u8) -> bool {
    (HUILE..=HUILE + 12).contains(&code)
}
/// L'epaisseur d'un petrole dans un octet : la racine de ses metres, sur un demi-metre.
fn epais(m: f32) -> u8 {
    ((m.max(0.0) * 2.0).sqrt().min(1.0) * 255.0).round() as u8
}
/// Ce qu'un bord libre vaut, en parts de la hauteur voisine : la surface touche le sol a 0,45 m du centre de la derniere case.
const BORD: f32 = -1.2;
/// Jusqu'ou l'on cherche, vers le haut et vers le bas, la surface ou le sol d'une colonne d'a cote (en cases) : quatre colonnes qui se
/// touchent par un coin et ne font qu'une eau doivent toutes se voir.
const LOIN: usize = 10;

/// Une colonne d'a cote, vue d'une case de liquide. Les hauteurs sont en millimetres depuis le fond de cette case : deux cases qui ne sont
/// pas au meme etage y lisent la meme chose, a leur ecart pres.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cote {
    /// Rien n'y passe.
    Mur,
    /// A sec : le dessus de son sol, et si un filet y tombe.
    Sec(i32, bool),
    /// Sa surface, le fond qui la porte, et si un filet y tombe.
    Eau(i32, i32, bool),
}

pub struct Grille<'a> {
    pub bl: &'a [B],
    pub me: &'a [u8],
    pub wet: &'a HashSet<usize>,
    /// Les pieds des chutes de toute la grille.
    pub pieds: &'a [Pied],
    /// Ce que l'on sait deja des cases sous un plafond.
    pub charge: &'a Charge,
}
/// Les cases sous un plafond, et si leur liquide l'emplit jusqu'en haut.
pub type Charge = std::cell::RefCell<std::collections::HashMap<(B, usize), bool>>;

impl Grille<'_> {
    /// Sous un plafond, un liquide monte jusqu'a lui si, la ou ce plafond s'arrete, il monte plus haut : un ponton noye, une roche en
    /// surplomb, une grotte sous un lac.
    fn en_charge(&self, b: B, i: usize) -> bool {
        if i + LAYER >= self.bl.len() || !self.mur(b, i + LAYER) {
            return false;
        }
        if let Some(oui) = self.charge.borrow().get(&(b, i)) {
            return *oui;
        }
        let (mut vus, mut oui, mut k) = (vec![i], false, 0);
        let mut deja = HashSet::from([i]);
        while let Some(&j) = vus.get(k) {
            k += 1;
            for (d, dedans) in [(1, j % P < P - 1), (-1, !j.is_multiple_of(P)), (P as isize, j / P % P < P - 1), (-(P as isize), j / P % P > 0)] {
                let la = (j as isize + d) as usize;
                if !dedans || !self.plein(b, la) {
                    continue;
                }
                oui |= self.plein(b, la + LAYER);
                if self.mur(b, la + LAYER) && deja.insert(la) {
                    vus.push(la);
                }
            }
        }
        self.charge.borrow_mut().extend(vus.into_iter().map(|j| ((b, j), oui)));
        oui
    }
    fn mouille(&self, b: B, i: usize) -> bool {
        b == WATER && !self.wet.is_empty() && self.wet.contains(&i)
    }
    /// Du meme liquide, et pas un filet.
    pub fn plein(&self, b: B, i: usize) -> bool {
        self.tient(b, i) && !(b == WATER && self.lame(i)) || b == WATER && self.noyee(i).is_some()
    }
    /// Ce liquide est vraiment dans cette case.
    fn tient(&self, b: B, i: usize) -> bool {
        i < self.bl.len() && (self.bl[i] == b && lq::filet(b, self.me[i]).is_none() || self.mouille(b, i))
    }
    /// Une lave qui n'emplit pas sa case : sa hauteur (mm).
    fn mince(&self, i: usize) -> Option<i32> {
        (i < self.bl.len() && self.bl[i] == LAVA && self.tient(LAVA, i) && !self.tient(LAVA, i + LAYER)).then(|| (lq::hauteur(LAVA, self.me[i]) * 1000.0).round() as i32)
    }
    /// La hauteur de l'eau dans sa case, sans regarder au-dessus (mm).
    fn eau(&self, i: usize) -> i32 {
        if self.tient(WATER, i + LAYER) {
            1000
        } else {
            (if self.bl[i] == WATER { lq::hauteur(WATER, self.me[i]) } else { lq::RASE } * 1000.0).round() as i32
        }
    }
    /// Un peu d'eau jetee sur une lave mince : elle se dessine sur la lave, dans la case du dessous.
    pub fn lame(&self, i: usize) -> bool {
        i >= LAYER && self.bl[i - LAYER] == LAVA && self.bl[i] == WATER && self.tient(WATER, i) && self.eau(i) <= 150 && self.mince(i - LAYER).is_some()
    }
    /// Jusqu'ou l'eau recouvre la lave de cette case (mm) : toute la case sous une eau profonde ; au bord d'une mare, elle la leche et
    /// s'amincit en trois metres.
    fn noyee(&self, i: usize) -> Option<i32> {
        let lave = self.mince(i)?;
        let haut = i + LAYER;
        if self.tient(WATER, haut) {
            return Some(if self.lame(haut) { (lave + self.eau(haut)).min(1000) } else { 1000 });
        }
        let (x, z) = ((i % P) as i32, (i / P % P) as i32);
        let mut h = 0;
        for dz in -3..=3i32 {
            for dx in -3..=3i32 {
                let (qx, qz, d) = (x + dx, z + dz, ((dx * dx + dz * dz) as f32).sqrt());
                if d > 3.2 || qx < 0 || qz < 0 || qx >= P as i32 || qz >= P as i32 {
                    continue;
                }
                let j = i - (z * P as i32 + x) as usize + (qz * P as i32 + qx) as usize;
                if self.bl[j] == WATER && self.tient(WATER, j) && !self.lame(j) {
                    let e = self.eau(j);
                    h = h.max(lave + ((e - lave) as f32 * (1.0 - d / 3.6)).round() as i32);
                }
            }
        }
        (h > lave + 10).then_some(h)
    }
    fn dessous(&self, b: B, i: usize) -> bool {
        i >= LAYER && self.plein(b, i - LAYER)
    }
    /// La hauteur du liquide dans une case qui en a (mm) : toute la case, s'il y en a au-dessus, ou s'il pousse contre un plafond.
    fn mm(&self, b: B, i: usize) -> i32 {
        if self.plein(b, i + LAYER) || self.en_charge(b, i) {
            1000
        } else if self.bl[i] == b {
            (lq::hauteur(b, self.me[i]) * 1000.0).round() as i32
        } else if b == WATER {
            self.noyee(i).unwrap_or((lq::RASE * 1000.0) as i32)
        } else {
            (lq::RASE * 1000.0) as i32
        }
    }
    /// Un filet de ce liquide.
    fn tombe(&self, b: B, i: usize) -> bool {
        i < self.bl.len() && self.bl[i] == b && !self.plein(b, i) && !(b == WATER && self.lame(i))
    }
    /// Ce liquide peut y passer, et n'y est pas.
    fn ouvert(&self, b: B, i: usize) -> bool {
        !self.plein(b, i) && (lq::entre(b, self.bl[i]) || b == WATER && self.lame(i))
    }
    /// De combien le petrole qui commence dans cette case descend dans celle d'en dessous, sur une eau qui ne l'emplit pas (mm) : voir
    /// `liquide::creux`.
    fn creux(&self, b: B, i: usize) -> i32 {
        if b != lq::BRUT || i < LAYER {
            return 0;
        }
        let (c, m) = (self.bl[i - LAYER], self.me[i - LAYER]);
        if lq::liquide(c) && lq::entre(c, b) && lq::filet(c, m).is_none() { 1000 - (lq::hauteur(c, m) * 1000.0).round() as i32 } else { 0 }
    }
    /// Le petrole couvre toute la surface de l'eau de cette case : on ne la voit de nulle part.
    fn couverte(&self, i: usize) -> bool {
        let haut = i + LAYER;
        if !self.plein(lq::BRUT, haut) {
            return false;
        }
        let Cote::Eau(s, ..) = self.cote(lq::BRUT, haut) else { return false };
        (-1..=1isize).all(|z| (-1..=1isize).all(|x| match self.cote(lq::BRUT, (haut as isize + x + z * P as isize) as usize) {
            Cote::Mur => true,
            Cote::Sec(g, _) => g >= s,
            Cote::Eau(t, ..) => (s - t).abs() < 1000,
        }))
    }
    /// La surface du petrole de la case `i`, depuis le fond de cette case (m).
    fn surface_du_petrole(&self, i: usize) -> f32 {
        match self.cote(lq::BRUT, i) {
            Cote::Eau(s, ..) => s as f32 / 1000.0,
            _ => 1.0,
        }
    }
    /// La colonne de liquide ou est la case `i`, a `y` cases au-dessus de celle qui la regarde.
    fn nappe(&self, b: B, i: usize, y: i32) -> Cote {
        let haut = (1..=LOIN).take_while(|k| self.plein(b, i + k * LAYER)).count();
        let bas = (1..=LOIN).take_while(|k| i >= k * LAYER && self.plein(b, i - k * LAYER)).count();
        let creux = self.creux(b, i - bas * LAYER);
        Cote::Eau((y + haut as i32) * 1000 + self.mm(b, i + haut * LAYER) - creux, (y - bas as i32) * 1000 - creux, self.arrose(b, i + (haut + 1) * LAYER))
    }
    /// Un filet tombe dans la colonne libre qui commence a la case `i`.
    fn arrose(&self, b: B, i: usize) -> bool {
        (0..6).map(|k| i + k * LAYER).take_while(|j| *j < self.bl.len() && !self.plein(b, *j) && !self.mur(b, *j)).any(|j| self.tombe(b, j))
    }
    fn cote(&self, b: B, i: usize) -> Cote {
        if self.plein(b, i) {
            return self.nappe(b, i, 0);
        }
        if self.mur(b, i) {
            // Ce qu'il porte, un peu plus haut.
            return match (1..=LOIN).take_while(|k| i + k * LAYER < self.bl.len()).find(|k| !self.mur(b, i + k * LAYER)) {
                Some(k) if self.plein(b, i + k * LAYER) => self.nappe(b, i + k * LAYER, k as i32),
                Some(k) => Cote::Sec(k as i32 * 1000 - self.creux(b, i + k * LAYER), self.arrose(b, i + k * LAYER)),
                None => Cote::Mur,
            };
        }
        // Son sol, ou la surface qui attend plus bas.
        let loin = LOIN.min(i / LAYER);
        match (1..=loin).find(|k| self.plein(b, i - k * LAYER) || self.mur(b, i - k * LAYER)) {
            Some(k) if self.plein(b, i - k * LAYER) => self.nappe(b, i - k * LAYER, -(k as i32)),
            Some(k) => Cote::Sec((1 - k as i32) * 1000 - self.creux(b, i - (k - 1) * LAYER), self.arrose(b, i - (k - 1) * LAYER)),
            None => Cote::Sec(-1000 * LOIN as i32, (0..=loin).any(|k| self.tombe(b, i - k * LAYER))),
        }
    }
    fn mur(&self, b: B, i: usize) -> bool {
        !self.plein(b, i) && !self.tombe(b, i) && !self.ouvert(b, i)
    }
    /// D'ou part le filet de la case `i` : la hauteur de la levre (en metres, depuis le fond de cette case ; negative s'il est encore au-dessus
    /// d'elle), et de quel cote elle est ; rien s'il ne vient de nulle part. Et combien de cases plus haut son premier bout se dessine.
    fn levre(&self, b: B, i: usize) -> (Option<(f32, [f32; 2])>, usize) {
        let plus_haut = (1..60).take_while(|k| self.tombe(b, i + k * LAYER)).count();
        let haut = i + plus_haut * LAYER;
        let bords: Vec<(f32, [f32; 2])> = [(-1i32, 0i32), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(|(x, z)| match self.cote(b, (haut as isize + x as isize + z as isize * P as isize) as usize) {
            Cote::Eau(s, f, _) if s > 0 && f <= 1000 => Some((levre(s, f) / 1000.0 + plus_haut as f32, [x as f32, z as f32])),
            _ => None,
        }).collect();
        let Some(h) = bords.iter().map(|x| x.0).reduce(f32::max) else { return (None, plus_haut) };
        let l: Vec<_> = bords.iter().filter(|x| x.0 > h - 0.3).collect();
        (Some((h, [0, 1].map(|k| l.iter().map(|x| x.1[k]).sum::<f32>() / l.len() as f32 * 0.52))), plus_haut.min((h.ceil() as i32 - 1).max(0) as usize))
    }
}

/// Le pied d'une chute naturelle : la case de l'eau ou elle s'abat, jusqu'ou elle la fait bouillonner (m), de combien elle tombe (m), et de
/// quel cote elle est a l'air.
#[derive(Clone, Copy, Debug)]
pub struct Pied {
    pub case: [i32; 3],
    pub rayon: f32,
    pub haut: f32,
    pub large: [f32; 2],
}

/// Les pieds de toutes les chutes naturelles de la grille.
pub fn pieds(bl: &[B], me: &[u8]) -> Vec<Pied> {
    if !me.contains(&lq::CHUTE) {
        return Vec::new();
    }
    let chute = |i: usize| i < bl.len() && me[i] == lq::CHUTE && bl[i] == WATER;
    (LAYER..bl.len()).filter(|&i| chute(i) && bl[i - LAYER] == WATER && !chute(i - LAYER)).map(|i| {
        let haut = (0..).take_while(|k| chute(i + k * LAYER)).count() as f32;
        let (x, z) = ((i % P) as i32, (i / P % P) as i32);
        let large = [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().filter(|(a, b)| {
            let (a, b) = (x + a, z + b);
            (0..P as i32).contains(&a) && (0..P as i32).contains(&b) && { let j = i / LAYER * LAYER + b as usize * P + a as usize; !chute(j) && !blocks::opaque(bl[j]) }
        }).fold([0.0; 2], |l: [f32; 2], (a, b)| [l[0] + a as f32, l[1] + b as f32]);
        Pied { case: [x, (i / LAYER) as i32 - 1, z], rayon: (haut * 0.3).clamp(1.5, 14.0), haut, large }
    }).collect()
}

/// La levre d'une chute : l'eau s'y incurve, des quatre dixiemes de sa hauteur, et de quarante centimetres au plus (mm).
fn levre(s: i32, f: i32) -> f32 {
    s as f32 - 0.4 * (s - f).min(1000) as f32
}
/// Deux colonnes voisines ne font qu'une eau quand la surface de la plus basse passe au-dessus du fond de la plus haute, ou juste dessous :
/// l'eau devale alors la marche sans la quitter. Plus bas, elle tombe ; un liquide epais (`enduit`) reste colle au mur ou il a coule.
fn liees(a: Cote, b: Cote, enduit: bool) -> bool {
    match (a, b) {
        (Cote::Eau(s, f, p), Cote::Eau(t, g, q)) => {
            let (bas, sol, arrose) = if s >= t { (t, f, q) } else { (s, g, p) };
            bas > sol - 1000 || enduit && !arrose
        }
        _ => false,
    }
}
/// De combien la surface monte d'une colonne a sa voisine (m). `enduit` : un liquide epais, dont une couche mince garde l'arete d'une marche, ou
/// l'eau s'arrondit.
fn marche(a: Cote, b: Cote, enduit: bool) -> Option<f32> {
    // D'une levre, elle plonge.
    let plonge = |a: Cote, b: Cote| match (a, b) {
        (Cote::Eau(s, f, _), Cote::Sec(g, true) | Cote::Eau(g, _, true)) if s - g > 1000 => Some((levre(s, f) - s as f32) / 500.0),
        _ => None,
    };
    match (a, b) {
        (Cote::Eau(s, f, _), Cote::Eau(t, g, _)) if enduit && (s - t).abs() > 300 && if s > t { s - f } else { t - g } < 200 => None,
        (Cote::Eau(s, ..), Cote::Eau(t, ..)) if liees(a, b, enduit) => Some((t - s) as f32 / 1000.0),
        _ => plonge(a, b).or(plonge(b, a).map(|p| -p)),
    }
}

/// Un point de la surface : sa place dans la case, sa hauteur (negative au-dela d'un bord libre), et ce qu'il peut onduler (0 a 1).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Pt {
    x: f32,
    z: f32,
    h: f32,
    onde: f32,
    /// Un bord libre est tout pres : le triangle s'arrete au sol.
    bord: bool,
    /// Le sol, sous lui.
    fond: f32,
}

/// Ou la surface touche le sol (a la hauteur `sol`), entre un point mouille et un point sec ; les deux cases voisines y trouvent la meme
/// place.
fn rive(a: Pt, b: Pt, sol: f32) -> Pt {
    let (a, b) = if a.h > b.h { (a, b) } else { (b, a) };
    let t = (a.h - sol) / (a.h - b.h);
    Pt { x: a.x + (b.x - a.x) * t, z: a.z + (b.z - a.z) * t, h: sol, onde: 0.0, bord: true, fond: sol }
}
/// La part d'un triangle qui depasse du sol : un carre (deux coins confondus pour un triangle).
fn coupe(t: [Pt; 3], sol: f32) -> Option<[Pt; 4]> {
    let mut v: Vec<Pt> = Vec::with_capacity(4);
    for k in 0..3 {
        let (a, b) = (t[k], t[(k + 1) % 3]);
        if a.h > sol {
            v.push(a);
        }
        if (a.h > sol) != (b.h > sol) {
            v.push(rive(a, b, sol));
        }
    }
    match v.len() {
        3 => Some([v[0], v[1], v[2], v[2]]),
        4 => Some([v[0], v[1], v[2], v[3]]),
        _ => None,
    }
}

/// La hauteur (m) d'un point que plusieurs colonnes se partagent (celle d'ici d'abord, puis en faisant le tour), ce qu'il ondule, s'il
/// touche un bord libre, et le sol sous lui. Tout se compte en millimetres entiers, et rien ne depend de la case d'ou l'on regarde : chacune y lit exactement
/// la meme chose, sans quoi une fente s'ouvrirait entre elles.
fn commun(l: &[Cote], enduit: bool) -> (f32, f32, bool, f32) {
    let n = l.len();
    let surface = |k: usize| match l[k] {
        Cote::Eau(s, ..) => s,
        _ => i32::MAX,
    };
    // Un mur entre deux colonnes qui ne se touchent que par leur coin.
    let mur = |k: usize, bas: i32| match l[k] {
        Cote::Mur => true,
        Cote::Sec(g, _) | Cote::Eau(_, g, _) => g >= bas,
    };
    // Ce qui ne fait qu'une eau avec la colonne d'ici, de proche en proche.
    let mut une = [true, false, false, false];
    for _ in 1..n {
        for k in 1..n {
            une[k] = une[k] || (0..n).any(|v| {
                let en_face = n == 4 && v == (k + 2) % 4;
                une[v] && v != k && liees(l[k], l[v], enduit) && !(en_face && [1, 3].iter().all(|d| mur((k + d) % 4, surface(k).min(surface(v)))))
            });
        }
    }
    let dedans = || (0..n).filter(|k| une[*k]).map(|k| match l[k] {
        Cote::Eau(s, f, _) => (s, f),
        _ => unreachable!(),
    });
    let (mut s, mut compte, mut creux, mut bas) = (0i32, 0i32, 0i32, i32::MAX);
    for (h, f) in dedans() {
        // Une flaque n'ondule pas ; une eau d'un demi-metre, pleinement.
        (s, compte, creux, bas) = (s + h, compte + 1, creux + (h - f - 50).clamp(0, 450), bas.min(h));
    }
    let moyenne = s as f32 / compte as f32;
    // Elle quitte une marche a la hauteur de sa levre, puis la devale.
    let base = dedans().filter(|(_, f)| *f > bas).map(|(h, f)| levre(h, f)).fold(moyenne, f32::max);
    let lit = dedans().map(|x| x.1).filter(|f| (*f as f32) < base).max().unwrap_or(bas - 1000);
    // Alentour : des murs, des filets, ou, plus bas, un bord.
    let (mut vides, mut filets, mut sol) = (0, 0, lit);
    for k in (0..n).filter(|k| !une[*k]) {
        match l[k] {
            Cote::Sec(h, true) | Cote::Eau(h, _, true) if base - h as f32 > 1000.0 => filets += 1,
            Cote::Sec(g, _) if (g as f32) < base => (vides, sol) = (vides + 1, sol.max(g)),
            Cote::Eau(h, ..) if (h as f32) < base => vides += 1,
            _ => {}
        }
    }
    // (Compte depuis ce sol, le meme nombre pour tous.)
    let m = base - sol as f32;
    let h = (m * compte as f32 + (m - 0.8 * (base - lit as f32).min(1000.0)) * filets as f32 + m * BORD * vides as f32) / (compte + filets + vides) as f32;
    ((sol as f32 + (h * 16.0).round() / 16.0) / 1000.0, creux as f32 / (compte * 450) as f32, vides > 0, sol as f32 / 1000.0)
}

/// Les neuf points d'une case : les coins, le milieu des cotes, le centre, ranges en [z][x]. `autour` : les colonnes, celle d'ici au milieu.
fn neuf(autour: &[[Cote; 3]; 3], enduit: bool) -> [[Pt; 3]; 3] {
    let ici = autour[1][1];
    std::array::from_fn(|j| {
        std::array::from_fn(|i| {
            let (h, onde, bord, fond) = match (i, j) {
                (1, 1) => commun(&[ici], enduit),
                (_, 1) => commun(&[ici, autour[1][i]], enduit),
                (1, _) => commun(&[ici, autour[j][1]], enduit),
                _ => commun(&[ici, autour[1][i], autour[j][i], autour[j][1]], enduit),
            };
            Pt { x: i as f32 * 0.5, z: j as f32 * 0.5, h, onde, bord, fond }
        })
    })
}

/// La pente de la surface vers +x et vers +z en un des neuf points, d'apres les colonnes qui s'y touchent : les cases qui se partagent ce
/// point y lisent la meme. Le shader en fait une surface lisse.
fn pente(a: &[[Cote; 3]; 3], x: usize, z: usize, enduit: bool) -> [f32; 2] {
    let rangs: [&[usize]; 3] = [&[0, 1], &[1], &[1, 2]];
    let paires: [&[(usize, usize)]; 3] = [&[(0, 1)], &[(0, 1), (1, 2)], &[(1, 2)]];
    let moyenne = |long: usize, large: usize, lire: &dyn Fn(usize, usize) -> Cote| {
        let (mut s, mut n) = (0.0, 0.0f32);
        for r in rangs[large] {
            for (a, b) in paires[long] {
                if let Some(m) = marche(lire(*a, *r), lire(*b, *r), enduit) {
                    (s, n) = (s + m, n + 1.0);
                }
            }
        }
        s / n.max(1.0)
    };
    [moyenne(x, z, &|k, r| a[r][k]), moyenne(z, x, &|k, r| a[k][r])]
}
/// Une pente dans deux octets, plus fine pres de zero : `coule_la` la relit ; les deux autres gardent `reste`. Un liquide plat et sans rien a dire
/// reste `plat`.
fn code_pente(p: [[f32; 2]; 4], plat: [[u8; 4]; 4], reste: [[u8; 2]; 4]) -> [[u8; 4]; 4] {
    if p.iter().flatten().all(|v| v.abs() < 1e-4) && reste.iter().all(|r| r[0] == 0 || r[1] == 254) {
        return plat;
    }
    std::array::from_fn(|k| {
        let o = |v: f32| (128.0 + 127.0 * (v.abs() * 0.5).sqrt().min(1.0).copysign(v)).round() as u8;
        [o(p[k][0]), o(p[k][1]), reste[k][0], reste[k][1]]
    })
}
/// Une valeur connue aux neuf points d'une case, entre eux.
fn entre(s: &[[f32; 3]; 3], x: f32, z: f32) -> f32 {
    let (u, v) = (x * 2.0, z * 2.0);
    let (i, j) = ((u as usize).min(1), (v as usize).min(1));
    let (u, v) = (u - i as f32, v - j as f32);
    (s[j][i] * (1.0 - u) + s[j][i + 1] * u) * (1.0 - v) + (s[j + 1][i] * (1.0 - u) + s[j + 1][i + 1] * u) * v
}

/// Ce que `dessiner` ecrit : les sommets et les carres d'une des deux passes.
pub struct Encre<'a> {
    pub v: &'a mut Vec<Vtx>,
    pub i: &'a mut Vec<u32>,
}
impl Encre<'_> {
    /// Un carre ; `t` : la place de chaque sommet dans la tuile (0 a 1).
    fn carre_de(&mut self, tuile: blocks::Tile, p: [[f32; 3]; 4], t: [[f32; 2]; 4], couleur: [[u8; 4]; 4], lumiere: [[u8; 4]; 4]) {
        let (u0, v0) = tile_uv(tuile);
        let s = 1.0 / 32.0 - 2.0 * INSET;
        let base = self.v.len() as u32;
        for k in 0..4 {
            self.v.push(Vtx { pos: p[k], uv: [u0 + INSET + t[k][0].clamp(0.0, 1.0) * s, v0 + INSET + t[k][1].clamp(0.0, 1.0) * s], color: couleur[k], light: lumiere[k], tint: crate::gfx::NO_TINT });
        }
        self.i.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
}

/// La section d'un filet (m2), de la grosseur que dit sa meta.
fn section(gros: u8) -> f32 {
    0.0028 * (1u32 << gros) as f32
}

/// Un filet qui tombe. Il sort de la levre d'ou il coule, large et mince, se courbe en tombant, et se resserre en jet ; cote a cote, ou de
/// coin a coin, ils font un rideau. Sa couleur dit l'air qu'il a entraine (rouge : 0 a la levre, 1 quelques metres plus bas) et depuis combien de temps il
/// tombe (vert : 255 pour quatre secondes), pour que ses brins le suivent.
fn filet(out: &mut Encre, g: &Grille, b: B, i: usize, ou: [f32; 3], own: [u8; 4]) {
    let voisin = |x: i32, z: i32| (i as isize + x as isize + z as isize * P as isize) as usize;
    let eau = b == WATER;
    let gros_en = |j: usize| (j < g.bl.len() && g.bl[j] == b).then(|| lq::filet(b, g.me[j])).flatten();
    // La levre : d'ou il vient, et de combien il part au-dessus du fond de sa case. Plus haut qu'elle, il n'y a encore rien.
    let (mut vers, mut haut, mut sort) = ([0.0f32; 2], 1.0f32, false);
    let (levre, debut) = g.levre(b, i);
    if let Some((h, v)) = levre {
        if h <= 0.0 {
            return;
        }
        if debut == 0 {
            (vers, haut, sort) = (v, h, true);
        }
    }
    // En bas, il entre dans ce qui l'attend.
    let fond = if g.dessous(b, i) { g.mm(b, i - LAYER) as f32 / 1000.0 - 1.0 } else { 0.0 };
    // D'ou il tombe (m), ce qu'il a d'air, et depuis quand : il part a un metre et demi par seconde, puis la pesanteur l'accelere.
    let chute = debut as f32;
    // (Ce qui depend de sa grosseur vaut autant des deux cotes, la ou il touche le filet d'au-dessus, ou d'au-dessous.)
    let fondu = |j: usize, y: f32, f: &dyn Fn(u8) -> f32| {
        let ici = f(gros_en(j).unwrap_or(0));
        let bout = |k: usize| gros_en(k).map_or(ici, |v| (ici + f(v)) * 0.5);
        let (h, b) = (bout(j + LAYER), bout(j.wrapping_sub(LAYER)));
        b + (h - b) * y.clamp(0.0, 1.0)
    };
    let air = |y: f32, t: f32| ((chute + t) / (1.5 + 0.8 * fondu(i, y, &|v| v as f32))).min(1.0);
    let depuis = |t: f32| ((2.25 + 19.62 * (chute + t)).sqrt() - 1.5) / 9.81;
    // Sa section a cette hauteur ; l'eau foisonne de son air.
    let epais = |j: usize, y: f32| fondu(j, y, &section) * if eau { 1.3 } else { 1.0 };
    let mince = |s: f32| (s * 0.5).clamp(0.012, 0.3);
    // Ses anneaux, du haut vers le bas : a quelle hauteur, apres combien de metres dans cette case, et de combien il est encore decale.
    let n = if sort { 4 } else { 1 };
    let anneaux: Vec<(f32, f32, f32)> = (0..=n).map(|k| {
        let t = (k as f32 / n as f32).powi(if sort { 2 } else { 1 });
        let y = haut + (fond - haut) * t;
        // (Le bas de la case est a un metre de la levre, ou qu'elle soit : le filet d'au-dessous compte ainsi.)
        let t = (haut - y) / if sort { haut } else { 1.0 };
        (y, t, 1.0 - t.clamp(0.0, 1.0).sqrt())
    }).collect();
    let l = [own[0], own[1], own[2], if eau { CHUTE } else if b == lq::BRUT { HUILE } else { LAVE }];
    let tuile = blocks::tile(b, 0, 2);
    // (Une grande chute naturelle est nourrie de bord a bord ; un filet mince se dechire.)
    let nourri = |y: f32| if g.me[i] == lq::CHUTE { 255 } else { fondu(i, y, &|v| v as f32 * 20.0).round() as u8 };
    let mut bande = |p: [[f32; 2]; 2], q: [[f32; 2]; 2], (h0, t0): (f32, f32), (h1, t1): (f32, f32)| {
        let c = |h: f32, t: f32| if eau { [(air(h, t) * 255.0).round() as u8, (depuis(t) * 63.75).round() as u8, nourri(h), 255] } else if b == lq::BRUT { [255; 4] } else { [250, 250, 250, 255] };
        let v = |p: [f32; 2], h: f32| [ou[0] + p[0], ou[1] + h, ou[2] + p[1]];
        let u = |p: [f32; 2]| ((p[0] + p[1]) * 0.5).clamp(0.0, 1.0);
        let h = |h: f32| (1.0 - h).clamp(0.0, 1.0);
        out.carre_de(tuile, [v(q[1], h1), v(q[0], h1), v(p[0], h0), v(p[1], h0)], [[u(q[1]), h(h1)], [u(q[0]), h(h1)], [u(p[0]), h(h0)], [u(p[1]), h(h0)]], [c(h1, t1), c(h1, t1), c(h0, t0), c(h0, t0)], [l; 4]);
    };
    // Ses bras, depuis le milieu de sa case : vers le bord d'ou tombe un autre filet, ou vers le coin, si rien d'autre ne l'y relie ; et de
    // combien cet autre est lui-meme decale. Un bras seul finit en pointe de l'autre cote.
    let la = |x: i32, z: i32| gros_en(voisin(x, z)).is_some();
    let mut bras: Vec<([f32; 2], Option<usize>, [f32; 2])> = [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
        .into_iter()
        .filter(|&(x, z)| la(x, z) && (x == 0 || z == 0 || !la(x, 0) && !la(0, z)))
        .map(|(x, z)| {
            let part = match g.levre(b, voisin(x, z)) {
                (Some((h, v)), 0) if h > 0.0 => v,
                _ => [0.0; 2],
            };
            ([x as f32 * 0.5, z as f32 * 0.5], Some(voisin(x, z)), part)
        })
        .collect();
    if let [(d, ..)] = bras[..] {
        bras.push((d.map(|v| v * -0.5), None, vers));
    }
    // La gauche de chaque bras ; au milieu, deux bras se joignent d'onglet (la gauche de l'un est la droite de l'autre).
    let unite = |v: [f32; 2]| v.map(|x| x / v[0].hypot(v[1]).max(1e-6));
    let gauches: Vec<[f32; 2]> = bras.iter().map(|(d, ..)| unite([-d[1], d[0]])).collect();
    let coudes = match gauches[..] {
        [a, b] => {
            let m = unite([b[0] - a[0], b[1] - a[1]]);
            let r = 1.0 / (m[0] * b[0] + m[1] * b[1]).max(0.4);
            vec![m.map(|v| -v * r), m.map(|v| v * r)]
        }
        _ => gauches.clone(),
    };
    for w in anneaux.windows(2) {
        let (a, b) = (w[0], w[1]);
        for (k, (d, autre, part)) in bras.iter().enumerate() {
            // Le milieu, a gauche et a droite ; le bout, de meme : son voisin y lit les memes points.
            let points = |(y, _, reste): (f32, f32, f32)| {
                let s = mince(epais(i, y));
                let e = autre.map_or(0.0, |j| (mince(epais(j, y)) + s) * 0.5);
                let c = [0, 1].map(|x| 0.5 + vers[x] * reste);
                let f = [0, 1].map(|x| 0.5 + d[x] + (vers[x] + part[x]) * 0.5 * reste);
                let a_cote = |p: [f32; 2], n: [f32; 2], e: f32| [p[0] + n[0] * e, p[1] + n[1] * e];
                [a_cote(c, coudes[k], s), a_cote(c, coudes[k], -s), a_cote(f, gauches[k], e), a_cote(f, gauches[k], -e)]
            };
            let (p, q) = (points(a), points(b));
            for (x, y) in [(2, 0), (1, 3)] {
                bande([p[x], p[y]], [q[x], q[y]], (a.0, a.1), (b.0, b.1));
            }
        }
        if bras.is_empty() {
            // Un jet : a la levre, large comme elle ; il se ramasse en tombant, puis l'air le disperse.
            let coin = |k: usize, (y, t, reste): (f32, f32, f32)| {
                let s = epais(i, y);
                let r = ((s / std::f32::consts::PI).sqrt() * (1.0 + 0.5 * if eau { air(y, t) } else { 0.0 })).min(0.46);
                let o = (k % 8) as f32 * std::f32::consts::FRAC_PI_4;
                let serre = if sort { (t * 1.6).min(1.0).sqrt() } else { 1.0 };
                let plat = vers[0].abs() > vers[1].abs();
                let (long, large) = (mince(s) + (r - mince(s)) * serre, 0.48 + (r - 0.48) * serre);
                let (rx, rz) = if plat { (long, large) } else { (large, long) };
                [0.5 + vers[0] * reste + o.cos() * rx, 0.5 + vers[1] * reste + o.sin() * rz]
            };
            for k in 0..8 {
                bande([coin(k, a), coin(k + 1, a)], [coin(k, b), coin(k + 1, b)], (a.0, a.1), (b.0, b.1));
            }
        }
    }
}

/// Dessine le liquide `b` d'une case (l'eau, aussi, d'une case de lave qu'elle recouvre). `ou` : son coin dans le monde ; `own` : sa
/// lumiere ; `coin(x, z)` : la lumiere d'un coin du dessus.
#[allow(clippy::too_many_arguments)]
pub fn dessiner(out: &mut Encre, g: &Grille, b: B, i: usize, y: usize, ou: [f32; 3], own: [u8; 4], coin: impl Fn(f32, f32) -> [u8; 3]) {
    let m = if g.bl[i] == b { g.me[i] } else { 0 };
    let voisin = |x: i32, z: i32| (i as isize + x as isize + z as isize * P as isize) as usize;
    let (eau, huile) = (b == WATER, b == lq::BRUT);
    // Le petrole qui flotte se dessine a sa vraie place, plus bas que sa case ; tout se mesure depuis la.
    let pied = if huile { i - (1..=LOIN).take_while(|k| i >= k * LAYER && g.plein(b, i - k * LAYER)).count() * LAYER } else { i };
    let creux = g.creux(b, pied);
    let ou = [ou[0], ou[1] - creux as f32 / 1000.0, ou[2]];
    let cote = |x: i32, z: i32| match g.cote(b, voisin(x, z)) {
        Cote::Eau(s, f, t) => Cote::Eau(s + creux, f + creux, t),
        Cote::Sec(g, t) => Cote::Sec(g + creux, t),
        Cote::Mur => Cote::Mur,
    };
    // Et il suit la houle de l'eau qui le porte.
    let porte = huile && pied >= LAYER && g.plein(WATER, pied - LAYER);
    let houle: [[f32; 3]; 3] = if porte {
        let n = neuf(&std::array::from_fn(|z| std::array::from_fn(|x| g.cote(WATER, pied - LAYER + x + z * P - 1 - P))), false);
        n.map(|l| l.map(|p| p.onde))
    } else {
        [[0.0; 3]; 3]
    };
    let tuile = blocks::tile(b, 0, 2);
    // La couleur d'une lave est l'etat de sa croute, qui passe en douceur d'une case a l'autre ; celle d'une eau dit ou une chute la fait
    // ecumer.
    let etats: [[f32; 3]; 3] = {
        let de = |x: i32, z: i32| {
            let j = voisin(x, z);
            let j = [j, j + LAYER, j.wrapping_sub(LAYER)].into_iter().find(|j| g.tient(b, *j) && (!eau || !g.plein(b, j + LAYER)))?;
            if !eau {
                return Some(if huile { 255.0 } else { 250.0 - 50.0 * lq::croute(b, g.me[j]).min(4) as f32 });
            }
            let tombe = (j + LAYER < g.bl.len() && g.bl[j + LAYER] == b).then(|| lq::filet(b, g.me[j + LAYER])).flatten();
            Some(tombe.map_or(0.0, |v| 60.0 + 60.0 * (v as f32 / 7.0).min(1.0)))
        };
        let moyenne = |l: &[(i32, i32)]| {
            let v: Vec<f32> = l.iter().filter_map(|(x, z)| de(*x, *z)).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        };
        // Une grande chute blanchit tout son bassin, de moins en moins en s'eloignant.
        let (gx, gz) = ((i % P) as f32, (i / P % P) as f32);
        let bouillonne = |x: f32, z: f32| {
            let pres = g.pieds.iter().filter(|p| (p.case[1] - y as i32).abs() <= 1).map(|p| 1.0 - (gx + x - p.case[0] as f32 - 0.5).hypot(gz + z - p.case[2] as f32 - 0.5) / p.rayon);
            if eau { pres.fold(0.0, f32::max) * 120.0 } else { 0.0 }
        };
        std::array::from_fn(|j| std::array::from_fn(|i| {
            let (x, z) = (i as i32 - 1, j as i32 - 1);
            let la = match (x, z) {
                (0, 0) => moyenne(&[(0, 0)]),
                (x, 0) => moyenne(&[(0, 0), (x, 0)]),
                (0, z) => moyenne(&[(0, 0), (0, z)]),
                (x, z) => moyenne(&[(0, 0), (x, 0), (0, z), (x, z)]),
            };
            la.max(bouillonne(i as f32 * 0.5, j as f32 * 0.5))
        }))
    };
    let etat = |x: f32, z: f32| entre(&etats, x, z).round() as u8;
    let teinte = |s: u8, x: f32, z: f32| {
        let c = if eau { s } else { etat(x, z) };
        [c, c, c, 255]
    };
    let repos = if eau { 0 } else if huile { HUILE + porte as u8 } else { LAVE };
    if lq::filet(b, m).is_some() {
        // Un filet n'arrete pas le jour : il a la lumiere de l'air qui l'entoure.
        let own = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].into_iter().map(|(x, z)| coin(x, z)).fold(own, |o, c| [o[0].max(c[0]), o[1].max(c[1]), o[2], o[3]]);
        return filet(out, g, b, i, ou, own);
    }
    let plafond = y + 1 < H && i + LAYER < g.bl.len() && g.mur(b, i + LAYER);
    let plein = y + 1 < H && (g.plein(b, i + LAYER) || plafond && blocks::opaque(g.bl[i + LAYER]) && g.en_charge(b, i));
    let flotte = g.dessous(b, i);
    // Les colonnes d'alentour. (Au milieu d'une eau calme et profonde, rien ne sert de les mesurer.)
    let niveau = g.mm(b, i);
    let calme = !huile && !plein && flotte && (-1..=1).all(|z| (-1..=1).all(|x| {
        let j = voisin(x, z);
        g.plein(b, j) && !g.plein(b, j + LAYER) && g.plein(b, j - LAYER) && g.mm(b, j) == niveau
    }));
    let autour: [[Cote; 3]; 3] = if calme {
        [[Cote::Eau(niveau, -1000, false); 3]; 3]
    } else {
        std::array::from_fn(|z| std::array::from_fn(|x| if !plein || (x, z) == (1, 1) || (x + z) % 2 == 1 { cote(x as i32 - 1, z as i32 - 1) } else { Cote::Mur }))
    };
    // (Ce qu'il faut pour fermer le flanc d'une eau qui tombe.)
    let tombe = |x: i32, z: i32| matches!(autour[(z + 1) as usize][(x + 1) as usize], Cote::Sec(g, true) | Cote::Eau(g, _, true) if g < 0);
    let h = (!plein || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(x, z)| tombe(*x, *z))).then(|| {
        let autour = if plein { std::array::from_fn(|z| std::array::from_fn(|x| cote(x as i32 - 1, z as i32 - 1))) } else { autour };
        let mut h = neuf(&autour, huile);
        if plafond {
            h.iter_mut().flatten().for_each(|p| p.h = p.h.min(1.0));
        }
        h
    });
    let sol = match autour[1][1] {
        Cote::Eau(_, f, _) => f as f32 / 1000.0,
        _ => 0.0,
    };
    let onde = |p: &Pt| {
        if eau {
            CALME + (p.onde * (255 - CALME) as f32).round() as u8
        } else if porte {
            HUILE + 1 + (entre(&houle, p.x.clamp(0.0, 1.0), p.z.clamp(0.0, 1.0)) * 11.0).round() as u8
        } else {
            repos
        }
    };
    // Les flancs : contre une vitre, une barriere, un demi-bloc ; et, derriere un rideau, ce qui n'est pas encore tombe. (Partout ailleurs la
    // surface descend d'elle-meme jusqu'au sol, ou jusqu'a l'eau d'a cote.)
    for (f, x, z) in [(0usize, 1i32, 0i32), (1, -1, 0), (4, 0, 1), (5, 0, -1)] {
        let la = voisin(x, z);
        let rideau = tombe(x, z);
        if !rideau && !(g.mur(b, la) && !blocks::opaque(g.bl[la])) {
            continue;
        }
        // En deux moities : le haut suit la surface, qui a un point au milieu du cote.
        let suit = h.is_some() && (rideau || !plein);
        for moitie in 0..if suit { 2 } else { 1 } {
            let p = crate::mesh::FACES[f].1.map(|c| {
                let long = |v: f32| if suit { (v + moitie as f32) * 0.5 } else { v };
                let (cx, cz) = if x != 0 { (c[0], long(c[2])) } else { (long(c[0]), c[2]) };
                let Some(h) = h.as_ref().filter(|_| suit && c[1] > 0.5) else { return Pt { x: cx, z: cz, h: c[1], onde: 0.0, bord: false, fond: 0.0 } };
                let q = h[(cz * 2.0) as usize][(cx * 2.0) as usize];
                Pt { h: q.h.clamp(0.0, 1.0), ..q }
            });
            if p.iter().all(|c| c.h < 0.01) {
                continue;
            }
            let t = p.map(|c| [if x != 0 { c.z } else { c.x }, 1.0 - c.h]);
            out.carre_de(tuile, p.map(|c| [ou[0] + c.x, ou[1] + c.h, ou[2] + c.z]), t, p.map(|c| teinte(crate::mesh::SHADE[f], c.x, c.z)), p.map(|c| [own[0], own[1], own[2], onde(&c)]));
        }
    }
    // Le dessous, quand on le voit. (Celui du petrole, c'est sa surface qui le montre : elle est noire des deux cotes.)
    if y > 0 && !huile && !flotte && !blocks::opaque(g.bl[i - LAYER]) && g.bl[i - LAYER] != b {
        let p = crate::mesh::FACES[3].1;
        out.carre_de(tuile, p.map(|c| [ou[0] + c[0], ou[1], ou[2] + c[2]]), p.map(|c| [c[0], c[2]]), p.map(|c| teinte(120, c[0], c[2])), [[own[0], own[1], own[2], if eau { CALME } else { repos }]; 4]);
    }
    let Some(h) = h.filter(|_| !plein && !(eau && g.couverte(i))) else { return };
    // Le dessus.
    let coins = [[coin(0.0, 0.0), coin(1.0, 0.0)], [coin(0.0, 1.0), coin(1.0, 1.0)]];
    let lum = |p: &Pt| {
        let c: [u8; 3] = std::array::from_fn(|k| {
            let l = |z: usize| coins[z][0][k] as f32 * (1.0 - p.x) + coins[z][1][k] as f32 * p.x;
            (l(0) * (1.0 - p.z) + l(1) * p.z).round() as u8
        });
        [c[0], c[1], c[2], onde(p)]
    };
    let pentes: [[[f32; 3]; 3]; 2] = if calme { [[[0.0; 3]; 3]; 2] } else { std::array::from_fn(|k| std::array::from_fn(|z| std::array::from_fn(|x| pente(&autour, x, z, huile)[k]))) };
    // (`dx` : d'une case voisine, ou la surface deborde.)
    let mut carre_en = |vrai: [Pt; 4], dx: f32| {
        let q = vrai.map(|p| Pt { x: p.x.clamp(0.0, 1.0), z: p.z.clamp(0.0, 1.0), ..p });
        // Le petrole dit ce qu'il a d'epais en chaque point : rien a son bord ; la ou il descend une marche, la couche dont il l'enduit.
        let dit = q.map(|p| if huile { epais((p.h - p.fond).max(if p.bord { 0.0 } else { 0.005 })) } else { etat(p.x, p.z) });
        let plat = if huile { dit.map(|e| [e, e, e, 255]) } else { q.map(|p| teinte(255, p.x, p.z)) };
        let c = code_pente(q.map(|p| [entre(&pentes[0], p.x, p.z), entre(&pentes[1], p.x, p.z)]), plat, dit.map(|e| [e, if eau { 255 } else { 254 }]));
        // (Au ras du sol, un rien au-dessus de lui.)
        out.carre_de(tuile, vrai.map(|p| [ou[0] + p.x, ou[1] + p.h + (0.005 - (p.h - p.fond) * 0.1).clamp(0.0, 0.005), ou[2] + p.z]), vrai.map(|p| [p.x - dx, p.z]), c, q.map(|p| lum(&p)))
    };
    // Un front en biais monte en escalier d'une case a l'autre : dans le creux de chaque marche, un conge dans la case seche, et son bord
    // devient une ligne. (C'est la case d'a cote, selon x, qui le dessine.)
    for (x, z) in [(-1i32, -1i32), (-1, 1), (1, -1), (1, 1)] {
        let la = |x: i32, z: i32| autour[(z + 1) as usize][(x + 1) as usize];
        let en_coin = [la(x, z), la(0, z)];
        let pied = h[(z + 1) as usize][(x + 1) as usize];
        if flotte || pied.h <= 0.0 || la(x, 0) != Cote::Sec(0, false) || !en_coin.iter().all(|c| matches!(c, Cote::Eau(s, 0, _) if *s <= 1000)) {
            continue;
        }
        let bord = |px: f32, pz: f32, h: f32| Pt { x: px, z: pz, h, onde: 0.0, bord: true, fond: 0.0 };
        let milieu = bord(0.5 + x as f32, 0.5, -1.45 * pied.h);
        let autre = bord(0.5 + x as f32, pied.z, commun(&[en_coin[0], Cote::Sec(0, false)], huile).0);
        for t in [[milieu, h[1][(x + 1) as usize], pied], [milieu, pied, autre]] {
            let sens = (t[1].x - t[0].x) * (t[2].z - t[0].z) - (t[1].z - t[0].z) * (t[2].x - t[0].x);
            if let Some(q) = coupe(if sens < 0.0 { t } else { [t[0], t[2], t[1]] }, 0.0) {
                carre_en(q, x as f32);
            }
        }
    }
    let mut carre = |q: [Pt; 4]| carre_en(q, 0.0);
    let (o, tout) = (h[1][1], h.iter().flatten());
    if tout.clone().all(|p| p.h == o.h && p.onde == o.onde) {
        carre([h[2][0], h[2][2], h[0][2], h[0][0]]);
    } else if tout.clone().all(|p| !p.bord) {
        // Quatre quarts, pliees du centre au coin.
        for [a, c, d] in [[(1, 0), (0, 0), (0, 1)], [(2, 1), (2, 0), (1, 0)], [(1, 2), (2, 2), (2, 1)], [(0, 1), (0, 2), (1, 2)]] {
            carre([o, h[a.1][a.0], h[c.1][c.0], h[d.1][d.0]]);
        }
    } else {
        let tour = [(0, 0), (1, 0), (2, 0), (2, 1), (2, 2), (1, 2), (0, 2), (0, 1)];
        for k in 0..8 {
            let (a, c) = (tour[k], tour[(k + 1) % 8]);
            let t = [o, h[c.1][c.0], h[a.1][a.0]];
            if t.iter().all(|p| !p.bord) {
                carre([t[0], t[1], t[2], t[2]]);
            } else if let Some(q) = coupe(t, sol) {
                carre(q);
            }
        }
    }
}

/// Une langue de flamme : deux plans en croix autour de `pied`, tournes de `a`, hauts de `haut` et larges de deux fois `large`. Son pied rond
/// trempe un peu dans ce qu'elle brule.
fn langue(out: &mut Encre, tuile: blocks::Tile, pied: [f32; 3], forme: [f32; 3], envers: bool, clair: [[u8; 4]; 2]) {
    langue_couchee(out, tuile, pied, forme, [0.0; 2], envers, clair);
}

/// De meme, le haut pousse par le vent de tant de metres.
fn langue_couchee(out: &mut Encre, tuile: blocks::Tile, pied: [f32; 3], [large, haut, a]: [f32; 3], vent: [f32; 2], envers: bool, [l0, l1]: [[u8; 4]; 2]) {
    let (g, d) = if envers { (1.0, 0.0) } else { (0.0, 1.0) };
    let (y0, y1) = (pied[1] - 0.15, pied[1] - 0.15 + haut);
    for q in [a, a + std::f32::consts::FRAC_PI_2] {
        let (s, c) = (q.sin() * large, q.cos() * large);
        let (x1, z1) = (pied[0] + vent[0], pied[2] + vent[1]);
        let p = [[pied[0] - c, y0, pied[2] - s], [pied[0] + c, y0, pied[2] + s], [x1 + c, y1, z1 + s], [x1 - c, y1, z1 - s]];
        out.carre_de(tuile, p, [[g, 1.0], [d, 1.0], [d, 0.0], [g, 0.0]], [[255; 4]; 4], [l0, l0, l1, l1]);
    }
}

/// Un feu d'herbe ou de bois : trois langues, une grande et deux petites, rangees autrement dans chaque case.
pub fn feu(out: &mut Encre, ou: [f32; 3], tuile: blocks::Tile, own: [u8; 4], hasard: impl Fn(usize) -> f32) {
    for k in 0..3 {
        let (large, haut) = if k == 0 { (0.38 + 0.12 * hasard(1), 1.15 + 0.6 * hasard(2)) } else { (0.24 + 0.14 * hasard(k + 2), 0.6 + 0.5 * hasard(k + 4)) };
        let o = [0, 1].map(|c| 0.5 + (hasard(k * 2 + c + 8) - 0.5) * if k == 0 { 0.3 } else { 0.8 });
        let a = hasard(k + 14) * std::f32::consts::FRAC_PI_2;
        langue(out, tuile, [ou[0] + o[0], ou[1], ou[2] + o[1]], [large, haut, a], hasard(k + 17) < 0.5, [own, [own[0], own[1], 0, 128]]);
    }
}

/// Un feu qui court dans l'herbe : de petites flammes partout, et dans certaines cases une grande, haute de `haut` metres. Le vent les couche
/// vers `vers` (un huitieme de tour).
pub fn feu_d_herbe(out: &mut Encre, ou: [f32; 3], tuile: blocks::Tile, own: [u8; 4], (haut, vers): (f32, Option<u8>), hasard: impl Fn(usize) -> f32) {
    let cap = vers.map_or([0.0; 2], |v| {
        let (s, c) = (v as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        [c, s]
    });
    let clair = |k: usize| [[own[0], own[1], if k == 0 { own[2] } else { 0 }, if k == 0 { own[3] } else { 128 }], [own[0], own[1], 0, 128]];
    for k in 0..3 {
        let (large, h) = (0.2 + 0.2 * hasard(k + 2), (0.35 + 0.2 * haut.min(3.0)) * (0.7 + 0.7 * hasard(k + 4)));
        let o = [0, 1].map(|c| 0.5 + (hasard(k * 2 + c + 8) - 0.5) * 0.9);
        langue_couchee(out, tuile, [ou[0] + o[0], ou[1], ou[2] + o[1]], [large, h, hasard(k + 14) * std::f32::consts::FRAC_PI_2], cap.map(|c| c * h * 0.6), hasard(k + 17) < 0.5, clair(0));
    }
    // La grande : des rideaux l'un au-dessus de l'autre, de plus en plus etroits. (Un front n'est pas un mur : elles montent par endroits.)
    let haut = haut * (0.55 + 0.6 * hasard(0));
    if haut < 1.0 || hasard(1) < 0.35 {
        return;
    }
    let (mut y, mut k) = (0.0f32, 0);
    while y < haut * 0.8 && haut - y > 0.5 {
        let (t, grand) = (y / haut, 1.5f32.min(haut - y));
        let (large, a) = ((0.45 + 0.3 * hasard(k + 20)) * (1.0 - 0.5 * t), hasard(k + 3) * std::f32::consts::FRAC_PI_2);
        let o = [0, 1].map(|c| 0.5 + cap[c] * y * 0.6 + (hasard(k * 3 + c + 5) - 0.5) * 0.4);
        langue_couchee(out, tuile, [ou[0] + o[0], ou[1] + y, ou[2] + o[1]], [large, grand, a], cap.map(|c| c * grand * 0.6), hasard(k + 30) >= 0.5, clair(k));
        (y, k) = (y + grand * 0.55, k + 1);
    }
}

/// Les flammes d'un petrole qui brule, au-dessus de la case de feu `i` : elles partent de sa vraie surface, et montent de deux metres pour une
/// flaque, de cinq au milieu d'une grande. (Heskestad, 1983, leur en donnerait quatre, et douze : l'ecran n'en montre que le bas.) Elles
/// penchent vers le milieu du feu, ou l'air monte le plus fort. `hasard(k)` : de 0 a 1, le meme pour une case.
pub fn flammes(out: &mut Encre, g: &Grille, i: usize, ou: [f32; 3], tuile: blocks::Tile, own: [u8; 4], hasard: impl Fn(usize) -> f32) {
    let feu = |x: i32, z: i32| {
        let (px, pz) = ((i % P) as i32 + x, (i / P % P) as i32 + z);
        (0..P as i32).contains(&px) && (0..P as i32).contains(&pz) && {
            let j = (i as isize + x as isize + z as isize * P as isize) as usize;
            g.bl[j] == blocks::FIRE && g.bl[j - LAYER] == lq::BRUT
        }
    };
    let (mut n, mut vers) = (0.0f32, [0.0f32; 2]);
    for (x, z) in (-2..=2).flat_map(|x| (-2..=2).map(move |z| (x, z))).filter(|&(x, z)| (x, z) != (0, 0) && feu(x, z)) {
        (n, vers) = (n + 1.0, [vers[0] + x as f32, vers[1] + z as f32]);
    }
    // Un feu n'est pas range : de grandes flammes, de petites entre deux, chacune de sa largeur et de son cote.
    let fond = (n / 24.0).sqrt();
    let haut = if n > 8.0 && hasard(11) < 0.4 { 1.0 + 0.8 * hasard(0) } else { (2.0 + 3.0 * fond) * (0.7 + 0.6 * hasard(0)) };
    let penche = vers.map(|v| (v / 24.0).clamp(-0.6, 0.6));
    let bas = ou[1] - 1.0 + g.surface_du_petrole(i - LAYER);
    let (mut y, mut k) = (0.0f32, 1);
    while y < haut * 0.8 && haut - y > 0.5 {
        // Des rideaux de flammes l'un au-dessus de l'autre, de plus en plus etroits.
        let (t, grand) = (y / haut, (1.35 + 0.2 * k as f32).min(haut - y));
        let (large, a) = ((0.6 + 0.6 * fond * hasard(k + 20)) * (1.0 - 0.45 * t), hasard(k) * std::f32::consts::FRAC_PI_2);
        let o = [0, 1].map(|c| 0.5 + penche[c] * t * 1.6 + (hasard(k * 3 + c) - 0.5) * 0.6);
        let clair = [if k > 1 { 128 } else { 0 }, 128].map(|bouge| [own[0], own[1], 0, bouge]);
        langue(out, tuile, [ou[0] + o[0], bas + y, ou[2] + o[1]], [large, grand, a], hasard(k + 30) >= 0.5, clair);
        (y, k) = (y + grand * 0.55, k + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un lac, et un petrole dessus : une nappe ronde de deux centimetres, loin des bords.
    fn lac_noir() -> (Vec<B>, Vec<u8>) {
        let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 6], vec![0u8; LAYER * 6]);
        for i in 0..LAYER * 4 {
            let (x, y, z) = (i % P, i / LAYER, i / P % P);
            let d2 = (x as i32 - 24).pow(2) + (z as i32 - 24).pow(2);
            (bl[i], me[i]) = match y {
                0 => (blocks::STONE, 0),
                1 | 2 => (WATER, 0),
                _ if d2 <= 20 => (lq::BRUT, lq::eau(2)),
                _ => continue,
            };
        }
        (bl, me)
    }
    fn tout(bl: &[B], me: &[u8], b: B, y: usize) -> Vec<Vtx> {
        let wet = HashSet::new();
        let g = Grille { bl, me, wet: &wet, pieds: &[], charge: &Default::default() };
        let (mut v, mut n) = (Vec::new(), Vec::new());
        for i in (LAYER * y..LAYER * (y + 1)).filter(|i| bl[*i] == b) {
            let (x, z) = (i % P, i / P % P);
            if (2..P - 2).contains(&x) && (2..P - 2).contains(&z) {
                dessiner(&mut Encre { v: &mut v, i: &mut n }, &g, b, i, y, [x as f32, y as f32, z as f32], [255, 0, 0, 0], |_, _| [255, 0, 0]);
            }
        }
        v
    }

    /// La nappe est posee sur l'eau, et non dans la case d'au-dessus ; elle s'y amincit jusqu'a rien, la suit dans sa houle, et la cache la
    /// ou elle la couvre.
    #[test]
    fn le_petrole_est_pose_sur_l_eau() {
        let (bl, me) = lac_noir();
        let noir = tout(&bl, &me, lq::BRUT, 3);
        assert!(noir.len() > 200);
        for p in &noir {
            let r = (p.pos[0] - 24.5).hypot(p.pos[2] - 24.5);
            assert!((2.87..2.9).contains(&p.pos[1]) && r < 5.3, "{:?}", p.pos);
            assert!(p.light[3] == HUILE + 12, "houle : {}", p.light[3]);
        }
        // Son bord est une ligne ronde, ou il n'a plus d'epaisseur.
        let bord: Vec<f32> = noir.iter().filter(|p| p.color[if p.color[3] == 255 { 0 } else { 2 }] == 0).map(|p| (p.pos[0] - 24.5).hypot(p.pos[2] - 24.5)).collect();
        assert!(bord.len() > 30 && bord.iter().all(|r| (4.2..5.3).contains(r)), "{bord:?}");
        assert!(noir.iter().any(|p| p.color[0].max(p.color[2]) >= epais(0.0195)));
        // L'eau se voit autour de lui, et pas dessous.
        let eau = tout(&bl, &me, WATER, 2);
        let pres = eau.iter().map(|p| (p.pos[0] - 24.5).hypot(p.pos[2] - 24.5)).fold(f32::MAX, f32::min);
        assert!((1.5..4.6).contains(&pres), "{pres}");
    }

    /// Un plancher pose au fond d'un lac : rien ne se dessine que la surface, tout en haut.
    #[test]
    fn un_lac_n_a_qu_une_surface() {
        let (mut bl, me) = (vec![blocks::AIR; LAYER * 10], vec![0u8; LAYER * 10]);
        // (Un plancher de trois blocs, un de onze, et une dalle de verre.)
        for i in 0..LAYER * 8 {
            let (x, y, z) = (i % P, i / LAYER, i / P % P);
            let dans = |a: usize, b: usize, c: usize| (a..b).contains(&x) && (a..b).contains(&z) && y == c;
            bl[i] = if y == 0 { blocks::STONE } else if dans(20, 23, 4) || dans(28, 39, 5) { blocks::PLANKS } else if dans(8, 11, 4) { blocks::GLASS } else { WATER };
        }
        for y in 1..8 {
            let v = tout(&bl, &me, WATER, y);
            let verre = |p: &Vtx| (8.0..=11.0).contains(&p.pos[0]) && (8.0..=11.0).contains(&p.pos[2]) && p.pos[1] <= 5.01;
            assert!(v.iter().all(|p| p.pos[1] > 7.5 || verre(p)), "{y} : {:?}", v.iter().map(|p| p.pos).find(|p| p[1] <= 7.5));
        }
        // Un pont pose au ras de l'eau : elle passe dessous, a son niveau, comme a cote.
        for i in LAYER * 8..LAYER * 9 {
            if (20..23).contains(&(i % P)) {
                bl[i] = blocks::PLANKS;
            }
        }
        let v = tout(&bl, &me, WATER, 7);
        let sous = v.iter().filter(|p| (20.5..22.5).contains(&p.pos[0])).count();
        assert!(sous > 100 && v.iter().all(|p| (p.pos[1] - v[0].pos[1]).abs() < 0.01), "{sous}");
    }

    /// Contre une berge, il va jusqu'a elle, a plat, et ne monte pas dessus ; par terre, il n'a pas de houle.
    #[test]
    fn le_petrole_s_arrete_a_la_berge() {
        let (mut bl, mut me) = lac_noir();
        for i in LAYER..LAYER * 4 {
            let (x, y) = (i % P, i / LAYER);
            if x > 24 {
                (bl[i], me[i]) = if y < 3 { (blocks::STONE, 0) } else { (blocks::AIR, 0) };
            }
        }
        let noir = tout(&bl, &me, lq::BRUT, 3);
        let berge: Vec<_> = noir.iter().filter(|p| p.pos[0] > 24.99 && (p.pos[2] - 24.5).abs() < 2.0).collect();
        assert!(!berge.is_empty() && berge.iter().all(|p| p.pos[0] < 25.001 && (2.894..2.9).contains(&p.pos[1])), "{:?}", berge.iter().map(|p| p.pos).collect::<Vec<_>>());
        let flaque = dessine(lq::BRUT, |x, y, z| (y == 1 && (20..23).contains(&x) && (20..23).contains(&z)).then_some((lq::BRUT, lq::eau(3))));
        assert!(flaque.len() > 40 && flaque.iter().all(|p| p.light[3] == HUILE && (0.999..1.04).contains(&p.pos[1])));
    }

    /// Un centimetre de petrole qui descend une marche l'enduit, sans la quitter ni l'arrondir.
    #[test]
    fn le_petrole_enduit_une_marche() {
        let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 6], vec![0u8; LAYER * 6]);
        for i in 0..LAYER * 3 {
            let (haut, y) = (i % P >= 24, i / LAYER);
            bl[i] = if y == 0 || y == 1 && haut { blocks::STONE } else { blocks::AIR };
            if y == 1 + haut as usize {
                (bl[i], me[i]) = (lq::BRUT, lq::eau(1));
            }
        }
        let wet = HashSet::new();
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
        let case = |x: usize, y: usize| {
            let (mut v, mut n) = (Vec::new(), Vec::new());
            dessiner(&mut Encre { v: &mut v, i: &mut n }, &g, lq::BRUT, place_de(x, y, 24), y, [x as f32, y as f32, 24.0], [255, 0, 0, 0], |_, _| [255, 0, 0]);
            v
        };
        // Partout plate, et noire (voir `petrole_vue` : plus rien ne se voit au travers de trois millimetres) ; de l'arete au pied.
        let (bas, haut) = (case(23, 1), case(24, 2));
        assert!(bas.iter().chain(&haut).all(|p| p.color[3] == 255 && p.color[0] >= epais(0.003)));
        assert!(haut.iter().all(|p| p.pos[1] > 2.0) && bas.iter().any(|p| p.pos[1] > 2.0) && bas.iter().any(|p| p.pos[1] < 1.02));
    }

    /// Une nappe de un a trois centimetres sur un sol tout en marches, d'un a trois metres : elle le couvre partout, et le sol ne perce nulle part.
    #[test]
    fn le_sol_ne_perce_pas_la_nappe() {
        let mut graine = 7u32;
        let mut tirer = |n: u32| {
            graine = graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (graine >> 16) % n
        };
        let haut: Vec<usize> = (0..LAYER).map(|_| [1, 1, 1, 2, 2, 3, 4][tirer(7) as usize]).collect();
        let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 8], vec![0u8; LAYER * 8]);
        for (k, &h) in haut.iter().enumerate() {
            (0..h).for_each(|y| bl[y * LAYER + k] = blocks::STONE);
            (bl[h * LAYER + k], me[h * LAYER + k]) = (lq::BRUT, lq::eau(1 + tirer(3) as i32));
        }
        let wet = HashSet::new();
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
        let (mut perce, mut pire) = (0, String::new());
        for (x, z) in (4..P - 4).flat_map(|x| (4..P - 4).map(move |z| (x, z))) {
            let y = haut[z * P + x];
            let (mut v, mut n) = (Vec::new(), Vec::new());
            dessiner(&mut Encre { v: &mut v, i: &mut n }, &g, lq::BRUT, place_de(x, y, z), y, [x as f32, y as f32, z as f32], [255, 0, 0, 0], |_, _| [255, 0, 0]);
            for (i, j) in (0..8).flat_map(|i| (0..8).map(move |j| (i, j))) {
                let (px, pz) = (x as f32 + 0.0625 + i as f32 * 0.125, z as f32 + 0.0625 + j as f32 * 0.125);
                let dessus = n.chunks(3).filter_map(|t| {
                    let [a, b, c] = [0, 1, 2].map(|k| v[t[k] as usize].pos);
                    let aire = (b[0] - a[0]) * (c[2] - a[2]) - (c[0] - a[0]) * (b[2] - a[2]);
                    let u = ((b[0] - px) * (c[2] - pz) - (c[0] - px) * (b[2] - pz)) / aire;
                    let w = ((c[0] - px) * (a[2] - pz) - (a[0] - px) * (c[2] - pz)) / aire;
                    (aire.abs() > 1e-6 && u >= -1e-4 && w >= -1e-4 && u + w <= 1.0001).then(|| a[1] * u + b[1] * w + c[1] * (1.0 - u - w))
                }).fold(-1.0, f32::max);
                if dessus < y as f32 {
                    perce += 1;
                    if pire.is_empty() {
                        pire = format!("{px} {pz} : {dessus}, sol {y}, autour {:?}", [-1i32, 0, 1].map(|dz| [-1i32, 0, 1].map(|dx| haut[((z as i32 + dz) * P as i32 + x as i32 + dx) as usize])));
                    }
                }
            }
        }
        assert!(perce == 0, "{perce} points nus ; {pire}");
    }

    /// Ses flammes partent de sa surface, le pied trempe de quinze centimetres.
    #[test]
    fn le_petrole_brule_a_sa_surface() {
        let (mut bl, me) = lac_noir();
        let feux: Vec<usize> = (LAYER * 3..LAYER * 4).filter(|i| bl[*i] == lq::BRUT).map(|i| i + LAYER).collect();
        feux.iter().for_each(|i| bl[*i] = blocks::FIRE);
        let wet = HashSet::new();
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
        let monte = |i: usize| {
            let (mut v, mut n) = (Vec::new(), Vec::new());
            flammes(&mut Encre { v: &mut v, i: &mut n }, &g, i, [0.0, 4.0, 0.0], 0, [255; 4], |_| 0.5);
            let bas = v.iter().map(|p| p.pos[1]).fold(f32::MAX, f32::min);
            assert!((bas - 2.745).abs() < 1e-3, "{bas}");
            v.iter().map(|p| p.pos[1]).fold(0.0, f32::max) - bas
        };
        let (milieu, bord) = (monte(place_de(24, 4, 24)), monte(place_de(20, 4, 24)));
        assert!(milieu > bord && (4.0..7.0).contains(&milieu), "{milieu} {bord}");
    }

    /// Une flaque d'une case finit en rond : son bord passe a la meme distance du centre dans toutes les directions.
    #[test]
    fn une_flaque_est_ronde() {
        let de = |ici: Cote, autour: Cote| neuf(&std::array::from_fn(|z| std::array::from_fn(|x| if (x, z) == (1, 1) { ici } else { autour })), false);
        let h = de(Cote::Eau(20, 0, false), Cote::Sec(0, false));
        let bord = |p: Pt| {
            let r = rive(h[1][1], p, 0.0);
            (r.x - 0.5).hypot(r.z - 0.5)
        };
        let (cote, coin) = (bord(h[1][2]), bord(h[2][2]));
        assert!((cote - coin).abs() < 0.06 && (0.38..0.5).contains(&cote), "{cote} {coin}");
        // Contre des murs, elle va jusqu'au bord, et elle y est plate.
        assert!(de(Cote::Eau(500, 0, false), Cote::Mur).iter().flatten().all(|p| p.h == 0.5 && !p.bord));
    }

    /// Deux colonnes qui ne font qu'une eau donnent exactement la meme hauteur et la meme ondulation a leur cote commun, meme quand leurs
    /// surfaces sont a des etages differents : pas de fente.
    #[test]
    fn les_bords_se_rejoignent() {
        const HAUT: usize = 16;
        let place = |x: usize, y: usize, z: usize| (y * P + z) * P + x;
        let mut graine = 7u32;
        let mut tirer = |n: u32| {
            graine = graine.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (graine >> 16) % n
        };
        let (mut vus, mut marches, mut noyees) = (0, 0, 0);
        for tour in 0..6 {
            // Un relief en marches, de l'eau de toutes les profondeurs, des murs, du sec, des filets, un peu de lave mince.
            let (mut bl, mut me) = (vec![blocks::AIR; LAYER * HAUT], vec![0u8; LAYER * HAUT]);
            for z in 1..P - 1 {
                for x in 1..P - 1 {
                    let n = tirer(20);
                    let sol = if n == 0 { 9 } else { 1 + (x + 2 * z) / 5 % 4 + tirer(2) as usize };
                    for y in 0..sol {
                        bl[place(x, y, z)] = blocks::STONE;
                    }
                    match n {
                        1..=3 => {}
                        4 => {
                            // Une lave mince, seule au bord de l'eau, ou sous une lame, ou sous une eau profonde.
                            (bl[place(x, sol, z)], me[place(x, sol, z)]) = (LAVA, lq::lave(5 + tirer(60) as i32, 0.9));
                            let dessus = [0, 0, 4, 60][tirer(4) as usize];
                            if dessus > 0 {
                                (bl[place(x, sol + 1, z)], me[place(x, sol + 1, z)]) = (WATER, lq::eau(dessus));
                            }
                        }
                        5 => (0..3).for_each(|k| (bl[place(x, sol + k, z)], me[place(x, sol + k, z)]) = (WATER, lq::FILET + 3)),
                        _ => {
                            let cm = 1 + tirer([90, 180, 320][tour % 3]) as i32;
                            for k in 0..=(cm - 1) / 100 {
                                let i = place(x, sol + k as usize, z);
                                (bl[i], me[i]) = (WATER, lq::eau((cm - k * 100).min(100)));
                            }
                        }
                    }
                }
            }
            let wet = HashSet::new();
            let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
            noyees += (LAYER..LAYER * 10).filter(|i| bl[*i] == LAVA && g.plein(WATER, *i)).count();
            // La surface de chaque colonne : a quel etage, ses neuf points, et ce qui l'entoure.
            let case = |x: usize, z: usize| {
                let y = (1..HAUT - 7).rev().find(|y| g.plein(WATER, place(x, *y, z)))?;
                let i = place(x, y, z);
                let autour: [[Cote; 3]; 3] = std::array::from_fn(|b| std::array::from_fn(|a| g.cote(WATER, i + a + b * P - 1 - P)));
                Some((y, neuf(&autour, false), autour))
            };
            for z in 2..P - 3 {
                for x in 2..P - 3 {
                    let Some((y, a, autour)) = case(x, z) else { continue };
                    for (b, la, sens) in [(case(x + 1, z), autour[1][2], 0), (case(x, z + 1), autour[2][1], 1)] {
                        let Some((yb, b, _)) = b else { continue };
                        if !liees(autour[1][1], la, false) {
                            continue;
                        }
                        for k in 0..3 {
                            let (p, q) = if sens == 0 { (a[k][2], b[k][0]) } else { (a[2][k], b[0][k]) };
                            let ecart = (p.h + y as f32) - (q.h + yb as f32);
                            assert!(ecart.abs() < 1e-4 && (p.onde - q.onde).abs() < 1e-4 && p.bord == q.bord, "tour {tour}, en {x} {y} {z} et {yb}, {sens} {k} : {p:?} {q:?}");
                        }
                        vus += 1;
                        marches += (y != yb) as i32;
                    }
                }
            }
        }
        assert!(vus > 2000 && marches > 500 && noyees > 50, "{vus} {marches} {noyees}");
    }

    /// L'eau qui devale un escalier le couvre : du haut en bas, elle ne laisse voir aucune marche.
    #[test]
    fn un_escalier_sous_l_eau_est_couvert() {
        // Des marches d'un metre, droites puis en biais ; quinze centimetres d'eau sur chacune.
        for biais in [0, 1] {
            let sol = |x: usize, z: usize| 7usize.saturating_sub((x + biais * z) / 3).max(1);
            let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 16], vec![0u8; LAYER * 16]);
            for i in 0..LAYER * 16 {
                let (x, y, z) = (i % P, i / LAYER, i / P % P);
                match sol(x, z) {
                    s if y < s => bl[i] = blocks::STONE,
                    s if y == s => (bl[i], me[i]) = (WATER, lq::eau(15)),
                    _ => {}
                }
            }
            let wet = HashSet::new();
            let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
            let (mut v, mut n) = (Vec::new(), Vec::new());
            for z in 8..16 {
                for x in 1..16 {
                    let y = sol(x, z);
                    dessiner(&mut Encre { v: &mut v, i: &mut n }, &g, WATER, place_de(x, y, z), y, [x as f32, y as f32, z as f32], [255, 0, 0, 0], |_, _| [255, 0, 0]);
                }
            }
            // Un rayon qui descend en biais, face a la pente, touche l'eau avant la pierre.
            let touche = |o: [f32; 3], d: [f32; 3]| {
                n.chunks(3).filter_map(|t| {
                    let p = |k: usize| glam::Vec3::from(v[t[k] as usize].pos);
                    let (o, d) = (glam::Vec3::from(o), glam::Vec3::from(d));
                    let (a, b) = (p(1) - p(0), p(2) - p(0));
                    let q = d.cross(b);
                    let det = a.dot(q);
                    if det.abs() < 1e-9 {
                        return None;
                    }
                    let (u, s) = ((o - p(0)).dot(q) / det, (o - p(0)).cross(a));
                    let w = d.dot(s) / det;
                    (u >= -1e-4 && w >= -1e-4 && u + w <= 1.0001).then(|| b.dot(s) / det).filter(|t| *t > 0.0)
                }).fold(f32::INFINITY, f32::min)
            };
            let pierre = |o: [f32; 3], d: [f32; 3]| (0..4000).map(|k| k as f32 * 0.005).find(|t| {
                let p: [f32; 3] = std::array::from_fn(|k| o[k] + d[k] * t);
                (p[1] as usize) < sol(p[0] as usize, p[2] as usize)
            }).unwrap_or(f32::INFINITY);
            let (mut nus, mut tout) = (0, 0);
            for a in 0..60 {
                for b in 0..40 {
                    let but = [5.0 + a as f32 * 0.1, 1.5, 10.0 + b as f32 * 0.1];
                    let d = [-0.75f32, -0.66, 0.05];
                    let o = [but[0] + 6.0, but[1] + 6.0 * 0.88, but[2]];
                    (nus, tout) = (nus + (touche(o, d) > pierre(o, d) + 0.02) as i32, tout + 1);
                }
            }
            assert!(nus * 100 <= tout, "biais {biais} : {nus} rayons sur {tout} voient la pierre");
        }
    }
    fn place_de(x: usize, y: usize, z: usize) -> usize {
        (y * P + z) * P + x
    }

    /// Tout ce que dessinent les cases de ce liquide, dans une grille ou elles sont posees sur de la pierre.
    fn dessine(b: B, pose: impl Fn(usize, usize, usize) -> Option<(B, u8)>) -> Vec<Vtx> {
        let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 9], vec![0u8; LAYER * 9]);
        bl[..LAYER].fill(blocks::STONE);
        for i in LAYER..LAYER * 9 {
            if let Some(c) = pose(i % P, i / LAYER, i / P % P) {
                (bl[i], me[i]) = c;
            }
        }
        let wet = HashSet::new();
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
        let (mut v, mut n) = (Vec::new(), Vec::new());
        for i in LAYER..LAYER * 8 {
            let (x, y, z) = (i % P, i / LAYER, i / P % P);
            if bl[i] == b && (1..P - 1).contains(&x) && (1..P - 1).contains(&z) {
                dessiner(&mut Encre { v: &mut v, i: &mut n }, &g, b, i, y, [x as f32, y as f32, z as f32], [255, 0, 0, 0], |_, _| [255, 0, 0]);
            }
        }
        v
    }

    /// Un front qui avance en biais est une ligne, a sept centimetres pres, et pas un escalier.
    #[test]
    fn un_front_en_biais_n_a_pas_de_dents() {
        for (b, m) in [(WATER, lq::eau(12)), (LAVA, lq::lave(30, 1.0))] {
            let v = dessine(b, |x, y, z| (y == 1 && x + z <= 20 && x > 0 && z > 0).then_some((b, m)));
            let mut bords = 0;
            for p in v.iter().filter(|p| p.pos[1] < 1.006 && (3.0..17.0).contains(&p.pos[0]) && (3.0..17.0).contains(&p.pos[2])) {
                // La ligne passe au milieu des cotes : x + z = 21,5.
                let ecart = (p.pos[0] + p.pos[2] - 21.5) / std::f32::consts::SQRT_2;
                assert!(ecart.abs() < 0.11, "{b} : {ecart} en {:?}", p.pos);
                bords += 1;
            }
            assert!(bords > 50, "{b} : {bords}");
        }
    }

    /// Un jet passe d'une case a l'autre sans saut : ni sa grosseur, ni l'air qui le blanchit, ni l'age de ses brins.
    #[test]
    fn un_jet_est_continu() {
        let gros = [3u8, 5, 4, 6, 5, 3];
        let v = dessine(WATER, |x, y, z| match (x, z) {
            (10, 10) if (2..8).contains(&y) => Some((WATER, lq::FILET + gros[y - 2])),
            (9, 10) if y == 7 => Some((WATER, lq::eau(40))),
            (9, 10) if y < 7 => Some((blocks::STONE, 0)),
            _ => None,
        });
        for y in 3..7 {
            let la: Vec<_> = v.iter().filter(|p| (p.pos[1] - y as f32).abs() < 1e-4 && p.pos[0] > 10.0).collect();
            let rayon = |p: &Vtx| (p.pos[0] - 10.5).hypot(p.pos[2] - 10.5);
            assert!(la.len() >= 32, "{y} : {}", la.len());
            for p in &la {
                let q = la[0];
                assert!(p.color == q.color && (rayon(p) - rayon(q)).abs() < 0.02, "a {y} m : {:?} et {:?}, {} et {}", p.color, q.color, rayon(p), rayon(q));
            }
        }
    }

    /// Un rideau qui suit une falaise en biais, ou qui tourne avec elle, n'a pas de trou : rien ne passe entre deux filets.
    #[test]
    fn un_rideau_en_biais_n_a_pas_de_trou() {
        // La falaise : en biais, a une marche par metre, puis tous les deux, puis tous les trois metres ; et un coin droit.
        let falaises: [fn(i32, i32) -> bool; 4] = [|x, z| z < x, |x, z| z < x / 2 + 5, |x, z| z < x / 3 + 6, |x, z| z < 10 || x < 8];
        for (n, roche) in falaises.iter().enumerate() {
            let v = dessine(WATER, |x, y, z| {
                let (x, z) = (x as i32, z as i32);
                if y > 7 {
                    None
                } else if roche(x, z) {
                    Some(if y < 7 { (blocks::STONE, 0) } else { (WATER, lq::eau(60)) })
                } else {
                    [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|d| roche(x + d.0, z + d.1)).then_some((WATER, lq::CHUTE))
                }
            });
            // A mi-hauteur, ses traits vus d'en haut ; une droite qui va du vide a la roche en coupe toujours un.
            let traits: Vec<[[f32; 2]; 2]> = v.chunks(4).filter_map(|q| {
                let bouts: Vec<[f32; 2]> = (0..4).filter_map(|k| {
                    let (a, b) = (q[k].pos, q[(k + 1) % 4].pos);
                    ((a[1] - 3.5) * (b[1] - 3.5) < 0.0).then(|| {
                        let t = (3.5 - a[1]) / (b[1] - a[1]);
                        [a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t]
                    })
                }).collect();
                (bouts.len() == 2).then(|| [bouts[0], bouts[1]])
            }).collect();
            assert!(traits.len() > 20, "{n} : {}", traits.len());
            let croise = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]| {
                let cote = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
                cote(a, b, c) * cote(a, b, d) <= 0.0 && cote(c, d, a) * cote(c, d, b) <= 0.0
            };
            for k in 0..240 {
                let (x, z) = (5.013 + k as f32 * 0.05, 5.007 + k as f32 * 0.05);
                // (Le coin droit est au nord et a l'ouest.)
                let (a, b) = if n == 3 { ([x + 5.0 - (x - 5.0) * 0.5, 17.0 - (x - 5.0) * 0.5], [7.5, 9.5]) } else { ([x - 1.0, 18.0f32.min(z + 12.0)], [x + 1.0, 2.0]) };
                let (a, b) = if n == 3 && k % 2 == 0 { ([9.0 + k as f32 * 0.03, 16.0], [9.0 + k as f32 * 0.03, 9.0]) } else { (a, b) };
                assert!(traits.iter().any(|t| croise(a, b, t[0], t[1])), "falaise {n} : on passe de {a:?} a {b:?}");
            }
        }
    }

    /// Une grande chute blanchit son bassin : tout pres d'elle, et de moins en moins en s'eloignant.
    #[test]
    fn une_chute_fait_bouillonner_son_bassin() {
        let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 34], vec![0u8; LAYER * 34]);
        for i in 0..LAYER * 32 {
            let (x, y, z) = (i % P, i / LAYER, i / P % P);
            (bl[i], me[i]) = match (x, y) {
                (_, 0) => (blocks::STONE, 0),
                (_, 1) => (WATER, 0),
                (x, y) if x < 10 => if y < 31 { (blocks::STONE, 0) } else { (WATER, 0) },
                (10, _) if z > 4 && z < 40 => (WATER, lq::CHUTE),
                _ => continue,
            };
        }
        let pieds = pieds(&bl, &me);
        assert_eq!((pieds.len(), pieds[0].case, pieds[0].haut, pieds[0].large), (35, [10, 1, 5], 30.0, [1.0, -1.0]));
        assert_eq!(pieds[20].large, [1.0, 0.0]);
        let wet = HashSet::new();
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &pieds, charge: &Default::default() };
        // (L'ecume est dans le bleu, de 0 a 120 ; 255 : une eau calme.)
        let mousse = |x: usize| {
            let (mut v, mut n) = (Vec::new(), Vec::new());
            dessiner(&mut Encre { v: &mut v, i: &mut n }, &g, WATER, place_de(x, 1, 20), 1, [x as f32, 1.0, 20.0], [255, 0, 0, 0], |_, _| [255, 0, 0]);
            v.iter().map(|p| p.color[2] as i32 % 255).max().unwrap()
        };
        let l: Vec<i32> = (11..22).map(mousse).collect();
        println!("ecume de metre en metre : {l:?}");
        assert!(l[0] > 100 && l.windows(2).all(|w| w[1] <= w[0]) && l[4] > 40 && l[10] == 0);
    }

    /// Un seau d'eau jete sur une lave mince s'etale sur elle ; sous une eau profonde, elle est toute couverte.
    #[test]
    fn l_eau_repose_sur_la_lave() {
        let (mut bl, mut me) = (vec![blocks::AIR; LAYER * 5], vec![0u8; LAYER * 5]);
        let i = LAYER + 20 * P + 20;
        bl[i - LAYER] = blocks::STONE;
        (bl[i], me[i]) = (LAVA, lq::lave(20, 1.0));
        (bl[i + LAYER], me[i + LAYER]) = (WATER, lq::eau(2));
        let wet = HashSet::new();
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
        assert!(g.lame(i + LAYER) && !g.plein(WATER, i + LAYER) && g.plein(WATER, i));
        assert_eq!(g.mm(WATER, i), 220);
        me[i + LAYER] = lq::eau(70);
        let g = Grille { bl: &bl, me: &me, wet: &wet, pieds: &[], charge: &Default::default() };
        assert!(!g.lame(i + LAYER) && g.plein(WATER, i + LAYER) && g.plein(WATER, i));
        assert_eq!(g.mm(WATER, i), 1000);
    }
}
