//! Le terrain (lots S4 et S5, puis V1 a V7 du plan Terre, `docs/plan-terre/05-surface.md`) : ce qu'il y a dans une
//! colonne d'un metre de cote, de sa surface a la roche. Le jeu en fait des cubes et des tuiles d'horizon.
//!
//! Tout est calcule avec des operations exactes d'une machine a l'autre (`libm` pour les fonctions) : la meme version de
//! la recette donne partout la meme Terre.
//!
//! - **La hauteur** vient des quatre points de la grille de 30 m qui entourent la colonne, plus un peu de relief fin que
//!   cette grille ne peut pas montrer : de l'ordre du metre en plaine, de quelques metres en montagne.
//! - **L'eau** ne coule jamais : un point sec a cote de l'eau est releve d'un rien au-dessus d'elle, et la rive passe
//!   entre les deux. Les rivieres suivent leur lit (`cours`), large et profond selon leur debit.
//! - **Les sommets** connus sont releves jusqu'a leur altitude officielle, en douceur (`Pic`).
//! - **Le sol** vient de la couverture vue par satellite, du milieu (`milieu`) et de la pente ; les champs et les villes
//!   redeviennent ce que le climat y ferait pousser. Dessous, les roches de l'endroit, par strates.

use crate::cours::{Cours, Niveau, Troncon, CHUTE};
use crate::lecture::Recette;
pub use crate::milieu::{Aspect, Couvert, Matiere, Milieu, Pile, MATIERES};
use crate::milieu::{self, chaud, desert, froid, houppiers, limite_des_arbres};
use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};

/// Une colonne : ses couches, de haut en bas ; chacune descend de la precedente (la premiere, de `haut`) a son `bas`.
/// Sous la derniere, les roches de l'endroit. Une hauteur `h` est un plan : le bloc `h - 1` est dessous.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colonne {
    pub haut: i32,
    pub milieu: Milieu,
    pub couvert: Couvert,
    pub pile: Pile,
    /// De combien les strates sont soulevees ici.
    pub pli: i16,
    n: u8,
    couches: [(Matiere, i32); COUCHES],
}
const COUCHES: usize = 6;
/// Jusqu'a cette profondeur sous le sol, on connait la roche ; plus bas, la roche sans nom.
pub const ROCHES: i32 = 400;

impl Colonne {
    fn new(haut: i32) -> Colonne {
        Colonne { haut, milieu: milieu::MER_TEMPEREE, couvert: Couvert::Rien, pile: milieu::FOND_MARIN, pli: 0, n: 0, couches: [(Matiere::Roche, 0); COUCHES] }
    }
    /// Le large, sans fond connu : quand les donnees manquent.
    pub fn mer() -> Colonne {
        Colonne::new(0).couche(Matiere::Mer, -4000)
    }
    fn couche(mut self, m: Matiere, bas: i32) -> Colonne {
        let dessus = self.couches().last().map_or(self.haut, |c| c.1);
        if bas < dessus && (self.n as usize) < COUCHES {
            self.couches[self.n as usize] = (m, bas);
            self.n += 1;
        }
        self
    }
    pub fn couches(&self) -> &[(Matiere, i32)] {
        &self.couches[..self.n as usize]
    }
    /// La roche a cette hauteur.
    #[inline]
    pub fn roche(&self, y: i32) -> Matiere {
        if y < self.fond() - ROCHES {
            Matiere::Roche
        } else {
            milieu::strate(self.pile, y, self.pli as i32)
        }
    }
    /// De quoi est fait le bloc `y` ; rien au-dessus de la surface.
    #[inline]
    pub fn matiere(&self, y: i32) -> Option<Matiere> {
        if y >= self.haut {
            return None;
        }
        Some(self.couches().iter().find(|k| y >= k.1).map_or_else(|| self.roche(y), |k| k.0))
    }
    /// La matiere qu'on voit d'en haut.
    pub fn dessus(&self) -> Matiere {
        self.couches().first().map_or_else(|| self.roche(self.haut - 1), |c| c.0)
    }
    /// Le plan sous lequel tout est de la roche.
    pub fn fond(&self) -> i32 {
        self.couches().last().map_or(self.haut, |c| c.1)
    }
    /// Le sol solide : sous l'eau s'il y en a.
    pub fn sol(&self) -> i32 {
        match self.couches().first() {
            Some((m, bas)) if m.eau() => *bas,
            _ => self.haut,
        }
    }
    /// La meme colonne, soulevee de tant de metres.
    pub fn decalee(mut self, de: i32) -> Colonne {
        self.haut += de;
        self.couches[..self.n as usize].iter_mut().for_each(|c| c.1 += de);
        self
    }

    /// Ce que devient le fond d'une eau qu'on comble jusqu'au plan `haut` : son sol, sans elle.
    pub fn terre(haut: i32, eau: &Colonne) -> Colonne {
        let mut c = eau.decalee(haut - eau.sol());
        if c.couches().first().is_some_and(|k| k.0.eau()) {
            c.haut = haut;
            c.couches.copy_within(1.., 0);
            c.n -= 1;
        }
        c
    }

    /// Entre deux versions du terrain, la part `w` de `vieille` et le reste de `neuve` : le sol passe de l'une a l'autre
    /// sans marche, fait comme la plus proche des deux. Une eau garde son plan, et couvre ce qui est plus bas ; deux eaux
    /// passent en pente douce du plan de l'une a celui de l'autre, et une eau perchee descend jusqu'au sol sec qui l'attend.
    pub fn fondue(vieille: &Colonne, neuve: &Colonne, w: f64) -> Colonne {
        let pres = if w >= 0.5 { vieille } else { neuve };
        let sol = (vieille.sol() as f64 * w + neuve.sol() as f64 * (1.0 - w)).round() as i32;
        let eau = |c: &Colonne| c.couches().first().filter(|k| k.0.eau()).map(|k| (k.0, c.haut));
        let mut c = pres.decalee(sol - pres.sol());
        if eau(pres).is_some() {
            // Son eau a part : le sol d'abord.
            c.haut = sol;
            c.couches.copy_within(1.., 0);
            c.n -= 1;
        }
        let plan = match (eau(vieille), eau(neuve)) {
            (Some(a), Some(b)) => Some((eau(pres).unwrap().0, (a.1 as f64 * w + b.1 as f64 * (1.0 - w)).round() as i32)),
            (Some((m, h)), None) if neuve.haut < h => Some((m, (h as f64 * w + neuve.haut as f64 * (1.0 - w)).round() as i32)),
            (None, Some((m, h))) if vieille.haut < h => Some((m, (h as f64 * (1.0 - w) + vieille.haut as f64 * w).round() as i32)),
            (a, b) => a.or(b),
        };
        if let Some((m, plan)) = plan.filter(|e| e.1 > sol) {
            let n = (c.n as usize).min(COUCHES - 1);
            c.couches.copy_within(..n, 1);
            c.couches[0] = (m, sol);
            c.n = n as u8 + 1;
            c.haut = plan;
            c.couvert = if eau(pres).is_some() { pres.couvert } else { Couvert::Rien };
        } else if eau(pres).is_some() {
            c.couvert = Couvert::Nu;
        }
        c
    }

    /// Ce qu'on voit du sol, de loin.
    pub fn aspect(&self) -> Aspect {
        match self.dessus() {
            Matiere::Herbe => milieu::herbe(self.milieu),
            m => m as u8,
        }
    }
    /// La part du sol que les houppiers couvrent (sur 100) et leur hauteur, en metres.
    pub fn arbres(&self) -> (u8, u8) {
        let (part, haut) = houppiers(self.milieu);
        match self.couvert {
            Couvert::Foret | Couvert::Mangrove => (part, haut),
            Couvert::Fourre => (part / 5, haut * 2 / 3),
            Couvert::Herbe if matches!(self.milieu, milieu::SAVANE | milieu::CERRADO | milieu::SAVANE_AUSTRALE | milieu::DECCAN) => (4, haut),
            _ => (0, 0),
        }
    }
}

/// Un sommet que la grille de 30 m a rabote, a relever.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pic {
    pub lat: f64,
    pub lon: f64,
    /// Son altitude officielle, ce qui manque a la grille, et le rayon ou on le releve, en metres.
    pub altitude: f64,
    pub manque: f64,
    pub rayon: f64,
}

/// Un degre de latitude, en metres.
pub(crate) const DEGRE: f64 = 111_195.0;
/// Le plus grand rayon d'un pic.
const RAYON_PIC: f64 = 420.0;

/// La distance de deux points proches, en metres.
pub(crate) fn ecart(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dy, dx) = ((a.0 - b.0) * DEGRE, (a.1 - b.1) * DEGRE * libm::cos(a.0.to_radians()));
    (dx * dx + dy * dy).sqrt()
}

/// Un point de la grille de 30 m, une fois pour toutes : sa hauteur, son eau (0 : sec) et le niveau de cette eau, son
/// milieu, ses roches, et l'epaisseur de son glacier.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Noeud {
    h: f32,
    eau: u32,
    niveau: f32,
    glace: f32,
    pli: i16,
    milieu: Milieu,
    pile: Pile,
    /// Sa hauteur, son eau et le niveau de cette eau, avant les regles 6 puis depuis (`Loupe::juste`).
    eaux: [(f32, u32, f32); 2],
}
/// L'eau d'une riviere ou d'une mare que les satellites voient, sans numero de lac.
const RIVIERE: u32 = u32::MAX;
/// Jusqu'a combien de points de la grille une eau vue par les satellites cherche le lac ou la mer qu'elle prolonge.
const RIVE: i32 = 8;

/// Un coin de la grille : la hauteur dont part le terrain, son eau (0 : sec) et le niveau de cette eau, et s'il est loin
/// de toute eau.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Coin {
    h: f64,
    niveau: f64,
    sec: bool,
    n: Noeud,
}

/// La case de la grille ou tombe un point : ses quatre coins (nord-ouest, nord-est, sud-ouest, sud-est), la place du
/// point entre eux, et les rivieres qui passent par la.
#[derive(Clone, Debug)]
struct Case {
    c: [Coin; 4],
    pente: f64,
    pas: (f64, f64),
    cours: Vec<Troncon>,
    /// Un barrage tout pres : le niveau de sa retenue.
    barrage: Option<f64>,
}
type Cle = (i32, i32, i32, i32);
/// Les points de la grille gardes en memoire, pour tous les fils.
const NOEUDS: usize = 300_000;
const MORCEAUX: usize = 64;

/// Ce que la recette ne dit pas toute seule, et que le terrain garde en memoire : les pics de chaque degre carre.
pub struct Terrain {
    pub recette: Recette,
    sommets: Vec<(f64, f64, f64)>,
    pics: Mutex<HashMap<(i32, i32), Arc<Vec<Pic>>>>,
    /// Les noeuds deja faits, en morceaux : les fils qui travaillent ensemble ne s'attendent presque plus.
    noeuds: [Mutex<HashMap<Cle, Noeud>>; MORCEAUX],
    /// Les rivieres ; vues de tres loin (`fin` faux), seules les plus larges.
    cours: Cours,
    fin: bool,
}

fn hash(x: i64, y: i64, z: i64, sel: u64) -> f64 {
    let mut n = sel ^ (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (y as u64).wrapping_mul(0xd1b5_4a32_d192_ed03) ^ (z as u64).wrapping_mul(0x8cb9_2ba7_2f3d_8dd7);
    n = (n ^ n >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ n >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((n ^ n >> 31) >> 11) as f64 * (2.0 / (1u64 << 53) as f64) - 1.0
}

/// Un bruit doux entre -1 et 1, de longueur d'onde 1, dans l'espace.
pub fn bruit(p: [f64; 3], sel: u64) -> f64 {
    let b = p.map(f64::floor);
    let f = [0, 1, 2].map(|k| {
        let t = p[k] - b[k];
        t * t * (3.0 - 2.0 * t)
    });
    let [x, y, z] = b.map(|v| v as i64);
    let mut s = 0.0;
    for k in 0..8 {
        let (i, j, l) = (k & 1, k >> 1 & 1, k >> 2);
        let w = (if i == 1 { f[0] } else { 1.0 - f[0] }) * (if j == 1 { f[1] } else { 1.0 - f[1] }) * (if l == 1 { f[2] } else { 1.0 - f[2] });
        s += w * hash(x + i, y + j, z + l, sel);
    }
    s
}

/// Un bruit de plusieurs tailles, la plus grande de `onde` metres, entre -1 et 1 environ.
fn relief_fin(p: [f64; 3], onde: f64, sel: u64) -> f64 {
    let (mut s, mut a, mut o) = (0.0, 0.55, onde);
    for k in 0..3 {
        s += a * bruit(p.map(|v| v / o), sel + k);
        a *= 0.5;
        o *= 0.47;
    }
    s
}

/// Lit le terrain autour d'un endroit : garde ce qui sert d'une colonne a la suivante.
pub struct Loupe<'a> {
    t: &'a Terrain,
    /// Les eaux se tiennent (regles 6) : celle qui touche un lac ou la mer est a son niveau, une riviere descend en pente
    /// douce, et une digue separe deux eaux qui ne sont pas a la meme hauteur.
    juste: bool,
    cases: HashMap<Cle, Arc<Case>>,
    noeuds: HashMap<Cle, Noeud>,
    pics: HashMap<(i32, i32), Arc<Vec<Pic>>>,
}

impl Terrain {
    pub fn ouvrir(racine: &std::path::Path) -> io::Result<Terrain> {
        Terrain::ouvrir_avec(racine, 384 << 20, true)
    }

    /// Avec tant d'octets de memoire, et les sommets releves ou non (de tres loin, on ne les voit pas).
    pub fn ouvrir_avec(racine: &std::path::Path, memoire: usize, releves: bool) -> io::Result<Terrain> {
        let s = std::fs::read_to_string(racine.join("sommets.tsv"))?;
        let mut sommets: Vec<(f64, f64, f64)> = s
            .lines()
            .skip(1)
            .filter_map(|l| {
                let mut c = l.split('\t').skip(1).map(|v| v.parse::<f64>());
                Some((c.next()?.ok()?, c.next()?.ok()?, c.next()?.ok()?))
            })
            .collect();
        sommets.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        if !releves {
            sommets.clear();
        }
        let cours = Cours::ouvrir(racine);
        Ok(Terrain { recette: Recette::ouvrir_avec(racine, memoire), sommets, pics: Mutex::new(HashMap::new()), noeuds: std::array::from_fn(|_| Mutex::new(HashMap::new())), cours, fin: releves })
    }

    pub fn loupe(&self) -> Loupe<'_> {
        Loupe { t: self, juste: true, cases: HashMap::new(), noeuds: HashMap::new(), pics: HashMap::new() }
    }

    /// Le terrain d'avant les regles 6, pour les parties qui en gardent des morceaux.
    pub fn loupe_d_avant(&self) -> Loupe<'_> {
        Loupe { juste: false, ..self.loupe() }
    }

    /// Les pics a moins de `metres` d'un point.
    pub fn pics_pres(&self, lat: f64, lon: f64, metres: f64) -> io::Result<Vec<Pic>> {
        let (la, lo, _, _) = Recette::place(lat, lon);
        Ok(self.pics(la, lo)?.iter().filter(|p| ecart((lat, lon), (p.lat, p.lon)) < metres).copied().collect())
    }

    /// Les pics d'un degre carre : les sommets de la liste ou la grille est trop basse de peu. La liste est faite a la
    /// main par beaucoup de gens : on n'en croit que ce qui tombe pres d'un sommet du relief, a une hauteur plausible.
    fn pics(&self, la: i32, lo: i32) -> io::Result<Arc<Vec<Pic>>> {
        if let Some(p) = self.pics.lock().unwrap().get(&(la, lo)) {
            return Ok(p.clone());
        }
        let debut = self.sommets.partition_point(|s| s.0 < la as f64);
        let mut v: Vec<Pic> = Vec::new();
        for &(lat, lon, alt) in self.sommets[debut..].iter().take_while(|s| s.0 < (la + 1) as f64) {
            if !(lo as f64..(lo + 1) as f64).contains(&lon) || alt < 30.0 || lat.abs() > 84.0 {
                continue;
            }
            // Le point le plus haut du relief a 300 m a la ronde.
            let (dy, dx) = (1.0 / 3600.0, self.recette.pas_est(lat, lon)?);
            let ny = (300.0 / DEGRE / dy) as i32;
            let nx = (300.0 / DEGRE / libm::cos(lat.to_radians()) / dx) as i32;
            let (y0, x0) = ((lat / dy).round() as i32, ((lon - lo as f64) / dx).round() as i32);
            let mut plus = (f64::MIN, 0.0, 0.0, false);
            for j in -ny..=ny {
                for i in -nx..=nx {
                    let (a, b) = ((y0 + j) as f64 * dy, lo as f64 + (x0 + i) as f64 * dx);
                    let h = self.recette.relief(a, b)?;
                    if h > plus.0 {
                        plus = (h, a, b, j.abs() == ny || i.abs() == nx);
                    }
                }
            }
            let manque = alt - plus.0;
            // Au bord de la recherche, le terrain monte encore : la place du sommet est fausse.
            if plus.3 || manque < 1.0 || manque > (20.0 + alt * 0.05).min(200.0) {
                continue;
            }
            // A la place que dit la liste, si le relief y est presque aussi haut ; sinon, au point le plus haut du relief.
            let ici = alt - self.recette.relief(lat, lon)?;
            let (lat, lon, manque) = if ecart((lat, lon), (plus.1, plus.2)) < 150.0 && ici < manque * 2.0 + 40.0 { (lat, lon, ici) } else { (plus.1, plus.2, manque) };
            v.push(Pic { lat, lon, altitude: alt, manque, rayon: (60.0 + manque * 2.3).min(RAYON_PIC) });
        }
        // Le meme sommet ecrit deux fois, ou deux voisins qu'on ne distingue pas : on garde celui qui manque le moins.
        v.sort_by(|a, b| a.manque.total_cmp(&b.manque));
        let mut gardes: Vec<Pic> = Vec::new();
        for p in v {
            if let Some(q) = gardes.iter_mut().find(|q| ecart((q.lat, q.lon), (p.lat, p.lon)) < 60.0 && p.altitude > q.altitude) {
                *q = p;
                continue;
            }
            let double = |q: &Pic| {
                let e = ecart((q.lat, q.lon), (p.lat, p.lon));
                e < 60.0 || (e < 1000.0 && (q.altitude - p.altitude).abs() < 15.0)
            };
            if !gardes.iter().any(double) {
                gardes.push(p);
            }
        }
        let v = Arc::new(gardes);
        self.pics.lock().unwrap().insert((la, lo), v.clone());
        Ok(v)
    }
}

impl Loupe<'_> {
    /// Oublie ce qui a servi : a appeler quand on va ailleurs.
    pub fn vider(&mut self) {
        if self.cases.len() > 4096 {
            self.cases.clear();
        }
        if self.noeuds.len() > 16_384 {
            self.noeuds.clear();
        }
        if self.pics.len() > 256 {
            self.pics.clear();
        }
    }

    /// Un point de la grille : sa hauteur et son eau, telles que la recette les donne.
    fn brut(&self, la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> io::Result<(f64, u32)> {
        if (0..w).contains(&i) && (0..h).contains(&j) {
            return self.t.recette.point_de_grille(la, lo, i as usize, j as usize);
        }
        let (lat, lon) = Self::ou(la, lo, w, h, i, j);
        Ok((self.t.recette.relief(lat, lon)?, self.t.recette.eau(lat, lon)?))
    }

    fn ou(la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> (f64, f64) {
        (((la + 1) as f64 - j as f64 / h as f64).clamp(-90.0, 90.0), lo as f64 + i as f64 / w as f64)
    }

    /// Une eau que les satellites voient, sans riviere ni lac connus : une mare, au plus bas de son contour. Rien si elle
    /// est trop grande pour etre une mare.
    fn mare(&self, la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> io::Result<Option<f64>> {
        let mut vus = std::collections::HashSet::from([(i, j)]);
        let mut file = vec![(i, j)];
        let (mut bas, mut haut) = (f64::MAX, f64::MIN);
        while let Some((x, y)) = file.pop() {
            let ici = self.brut(la, lo, w, h, x, y)?.0;
            (bas, haut) = (bas.min(ici), haut.max(ici));
            // De l'eau en pente n'en est pas : l'ombre d'une falaise.
            if haut - bas > 5.0 {
                return Ok(None);
            }
            for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let (lat, lon) = Self::ou(la, lo, w, h, a, b);
                if !vus.contains(&(a, b)) && self.t.recette.couverture(lat, lon)? == 80 && self.t.recette.eau(lat, lon)? == 0 {
                    vus.insert((a, b));
                    file.push((a, b));
                }
            }
            if vus.len() > 400 {
                return Ok(None);
            }
        }
        Ok(Some(bas))
    }

    fn noeud(&mut self, k: Cle, w: i32, h: i32) -> io::Result<Noeud> {
        if let Some(n) = self.noeuds.get(&k) {
            return Ok(*n);
        }
        let (_, _, i, j) = k;
        let morceau = &self.t.noeuds[((i as u32).wrapping_mul(0x9e37_79b1) ^ (j as u32).wrapping_mul(0x85eb_ca77)) as usize >> 16 & (MORCEAUX - 1)];
        let commun = if self.t.fin { morceau.lock().unwrap_or_else(|e| e.into_inner()).get(&k).copied() } else { None };
        let mut n = match commun {
            Some(n) => n,
            None => {
                let n = self.faire_noeud(k, w, h)?;
                if self.t.fin {
                    let mut t = morceau.lock().unwrap_or_else(|e| e.into_inner());
                    if t.len() >= NOEUDS / MORCEAUX {
                        let mut un = false;
                        t.retain(|_, _| {
                            un = !un;
                            un
                        });
                    }
                    t.insert(k, n);
                }
                n
            }
        };
        (n.h, n.eau, n.niveau) = n.eaux[self.juste as usize];
        self.noeuds.insert(k, n);
        Ok(n)
    }

    /// Le lac ou la mer que touche cette eau vue par les satellites, sans terre entre eux : a combien de points d'ici, son
    /// numero et son niveau.
    fn touche(&self, la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> io::Result<Option<(i32, u32, f64)>> {
        let mut libre = [true; 8];
        for k in 1..=RIVE {
            for (d, (x, y)) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)].into_iter().enumerate() {
                if !libre[d] {
                    continue;
                }
                let (a, b) = (i + x * k, j + y * k);
                match self.brut(la, lo, w, h, a, b)?.1 {
                    0 => {
                        let (lat, lon) = Self::ou(la, lo, w, h, a, b);
                        libre[d] = self.t.recette.couverture(lat, lon)? == 80;
                    }
                    1 => return Ok(Some((k, 1, 0.0))),
                    e => match self.t.recette.lac(e)? {
                        Some(l) => return Ok(Some((k, e, l.niveau as f64))),
                        None => libre[d] = false,
                    },
                }
            }
        }
        Ok(None)
    }

    /// Ce que le relief dit du niveau d'une eau vue par les satellites, d'apres les points mouilles des environs qui sont a
    /// peu pres a la hauteur de celui-ci : la valeur la plus courante (il donne la meme a toute une nappe), sinon une des
    /// plus basses, sans les ponts ni les arbres qui la couvrent ; et jamais dans un creux de quelques points, que l'eau
    /// d'a cote remplirait. Et s'il est net : en pente, c'est l'ombre d'une falaise.
    fn surface(&self, (la, lo, i, j): Cle, w: i32, h: i32, ici: f64) -> io::Result<Option<(f64, bool)>> {
        let (mut v, mut n) = ([0.0; 25], 0);
        for (x, y) in (0..25).map(|k| (k % 5 - 2, k / 5 - 2)) {
            let (relief, eau) = self.brut(la, lo, w, h, i + x, j + y)?;
            let (lat, lon) = Self::ou(la, lo, w, h, i + x, j + y);
            if eau == 0 && (relief - ici).abs() <= 12.0 && self.t.recette.couverture(lat, lon)? == 80 {
                (v[n], n) = (relief, n + 1);
            }
        }
        v[..n].sort_by(f64::total_cmp);
        let plein = if n >= 8 { v[n * 3 / 10] } else { f64::MIN };
        let (a, b) = (v[..n].partition_point(|r| *r < ici - 8.0), v[..n].partition_point(|r| *r <= ici + 8.0));
        let v = &v[a..b];
        let n = v.len();
        if n < 3 {
            return Ok((plein > f64::MIN).then_some((plein, false)));
        }
        let (mut mieux, mut debut) = ((0, 0.0), 0);
        for k in 1..=n {
            if k == n || v[k] != v[debut] {
                if k - debut > mieux.0 {
                    mieux = (k - debut, v[debut]);
                }
                debut = k;
            }
        }
        let (s, net) = if mieux.0 >= 4 { (mieux.1, true) } else { (v[n / 5], n >= 6 && v[n * 3 / 4] - v[n / 4] <= 3.0) };
        Ok(Some((s.max(plein), net)))
    }

    /// Une eau que les satellites voient hors des lacs de la liste : celle du lac ou de la mer qu'elle touche, si le relief
    /// la met a cette hauteur ; sinon sa riviere, qui le rejoint en pente douce ; sinon une mare. Son numero, son niveau et
    /// sa profondeur.
    fn eau_vue(&self, cle: Cle, w: i32, h: i32, relief: f64) -> io::Result<Option<(u32, f64, f64)>> {
        let (la, lo, i, j) = cle;
        let (lat, lon) = Self::ou(la, lo, w, h, i, j);
        let (touche, surface) = if self.t.fin { (self.touche(la, lo, w, h, i, j)?, self.surface(cle, w, h, relief)?) } else { (None, None) };
        let sol = surface.map_or(relief, |s| s.0);
        let riviere = self.t.cours.riviere(&self.t.recette, lat, lon, sol, self.t.fin, true)?;
        // La ligne d'une riviere peut passer sous le sol ou au-dessus : la ou son eau se voit, le relief en dit plus.
        let eau = match (riviere, surface) {
            (Some((e, p, _)), Some((s, _))) if (e - s).abs() <= 2.0 => Some((e, p)),
            // Le niveau d'une riviere, mesure tout le long d'elle, en dit plus que le relief d'un seul endroit ; hors de son lit, pourtant, une
            // nappe bien plate est une autre eau.
            // (Un trou du relief dans son lit : elle l'emplit.)
            (Some((e, p, Niveau::Ici)), Some((s, _))) if s < e => Some((e, p)),
            (Some((e, p, Niveau::Ici | Niveau::Mesure)), Some((s, net))) if (e - s).abs() < 12.0 => {
                let (sur, autre) = match riviere { Some((.., Niveau::Ici)) => (8.0, 12.0), _ if net => (2.0, 5.0), _ => (3.5, 8.0) };
                Some((e + (s - e) * (((s - e).abs() - sur) / (autre - sur)).clamp(0.0, 1.0), p))
            }
            (Some((e, p, _)), Some((s, net))) => (net || (e - s).abs() < 8.0).then_some((s, p)),
            (Some((e, p, _)), None) => ((e - relief).abs() < 8.0).then_some((e.min(relief + 1.0), p)),
            (None, Some((s, true))) => Some((s, 1.5)),
            (None, _) if self.t.fin => self.mare(la, lo, w, h, i, j)?.map(|e| (e, 1.5)),
            _ => None,
        };
        if let Some((k, lac, n)) = touche {
            let ecart = (sol - n).abs();
            if ecart < CHUTE && eau.is_none_or(|(e, _)| ecart <= (sol - e).abs() + 1.0) {
                return Ok(Some((lac, n, 1.0)));
            }
            if let Some((e, p)) = eau.filter(|(e, _)| (e - n).abs() <= CHUTE) {
                let long = ((e - n).abs() / 0.6).clamp(1.0, RIVE as f64);
                return Ok(Some((RIVIERE, n + (e - n) * (k as f64 / long).min(1.0), p)));
            }
        }
        Ok(eau.map(|(e, p)| (RIVIERE, e, p)))
    }

    fn faire_noeud(&self, (la, lo, i, j): Cle, w: i32, h: i32) -> io::Result<Noeud> {
        let r = &self.t.recette;
        let (relief, eau) = self.brut(la, lo, w, h, i, j)?;
        let (lat, lon) = Self::ou(la, lo, w, h, i, j);
        let mut n = Noeud { h: relief as f32, eau, niveau: 0.0, glace: 0.0, pli: 0, milieu: milieu::mer(lat), pile: milieu::FOND_MARIN, eaux: [(0.0, 0, 0.0); 2] };
        if eau == 1 {
            n.h = n.h.min(-1.0);
            n.eaux = [(n.h, n.eau, n.niveau); 2];
            return Ok(n);
        }
        let cos = libm::cos(lat.to_radians()).max(0.02);
        let autour = |metres: f64, k: usize| {
            let (x, y) = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)][k];
            ((lat + y * metres / DEGRE).clamp(-90.0, 90.0), lon + x * metres / DEGRE / cos)
        };
        if eau > 1 {
            n.niveau = r.lac(eau)?.map_or(0.0, |l| l.niveau);
            n.h = n.h.min(n.niveau - 1.0);
            n.eaux = [(n.h, n.eau, n.niveau); 2];
        } else {
            let classe = r.couverture(lat, lon)?;
            n.eaux = [(n.h, n.eau, n.niveau); 2];
            if classe == 80 {
                // Au bord, l'eau est basse.
                let large = (0..4).try_fold(true, |v, k| Ok::<bool, io::Error>(v && { let (a, b) = autour(30.0, k); r.couverture(a, b)? == 80 }))?;
                if let Some((eau, e, p)) = self.eau_vue((la, lo, i, j), w, h, relief)? {
                    let h = if eau == RIVIERE { e - if large { p } else { 1.5 } } else { relief.min(e - 1.0) };
                    n.eaux[1] = (h as f32, eau, e as f32);
                }
                let riviere = self.t.cours.riviere(r, lat, lon, relief, self.t.fin, false)?.filter(|(e, ..)| (e - relief).abs() < 8.0);
                let eau = match riviere {
                    Some((e, p, _)) => Some((e, if large { p } else { 1.5 })),
                    None if self.t.fin => self.mare(la, lo, w, h, i, j)?.map(|e| (e, 1.5)),
                    None => None,
                };
                if let Some((e, p)) = eau {
                    n.eaux[0] = ((e - p) as f32, RIVIERE, e as f32);
                }
            } else if classe == 70 {
                // Un glacier est epais en son milieu, mince sur ses bords.
                let mut part = 0.0;
                for (metres, poids) in [(90.0, 0.03), (240.0, 0.045), (600.0, 0.05)] {
                    for k in 0..8 {
                        let (a, b) = autour(metres, k);
                        part += if r.couverture(a, b)? == 70 { poids } else { 0.0 };
                    }
                }
                n.glace = (6.0 + 260.0 * part * part * part) as f32;
            }
        }
        // Le climat et les roches sont donnes par grandes cases carrees : leurs bords deviennent des lisieres.
        let p = espace(lat, lon);
        let b = |onde: f64, sel: u64| bruit(p.map(|v| v / onde), sel);
        let (y, x) = (b(1500.0, 0x41) * 520.0 + b(310.0, 0x42) * 130.0, b(1500.0, 0x43) * 520.0 + b(310.0, 0x44) * 130.0);
        let climat = proche(1.0 / 120.0, 8, lat + y / DEGRE, lon + x / DEGRE / cos, |a, b| r.climat(a, b))?;
        n.milieu = milieu::milieu(lat, lon, climat, relief);
        let (y, x) = (b(31_000.0, 0x45) * 15_000.0 + b(4_700.0, 0x46) * 2_500.0, b(31_000.0, 0x47) * 15_000.0 + b(4_700.0, 0x48) * 2_500.0);
        let roche = proche(0.5, 2, lat + y / DEGRE, lon + x / DEGRE / cos, |a, b| r.roche(a, b))?;
        let roche = if roche == 1 && relief > 300.0 {
            // Du sol meuble dans des montagnes : la grande case voisine deborde. La roche est celle d'a cote.
            let (mut bas, mut haut) = (relief, relief);
            for k in 0..4 {
                let (a, b) = autour(900.0, k);
                let v = r.relief(a, b)?;
                (bas, haut) = (bas.min(v), haut.max(v));
            }
            let dure = if haut - bas > 140.0 { proche(0.5, 1, lat, lon, |a, b| r.roche(a, b).map(|v| if v == 1 { 0 } else { v }))? } else { 0 };
            if dure == 0 { 1 } else { dure }
        } else {
            roche
        };
        n.pile = if jura(lat, lon) && relief > 520.0 { milieu::CARBONATES } else { milieu::pile(roche, n.milieu) };
        n.pli = (b(8_300.0, 0x49) * 85.0 + b(1_900.0, 0x4a) * 24.0) as i16;
        Ok(n)
    }

    fn case(&mut self, la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> io::Result<Arc<Case>> {
        if let Some(c) = self.cases.get(&(la, lo, i, j)) {
            return Ok(c.clone());
        }
        // Les quatre coins et leurs voisins : un carre de 4 x 4 points.
        let mut b = [[None; 4]; 4];
        for (y, l) in b.iter_mut().enumerate() {
            for (x, v) in l.iter_mut().enumerate() {
                *v = Some(self.noeud((la, lo, i + x as i32 - 1, j + y as i32 - 1), w, h)?);
            }
        }
        let b = b.map(|l| l.map(Option::unwrap));
        let c: [Coin; 4] = std::array::from_fn(|k| {
            let (x, y) = (1 + k % 2, 1 + k / 2);
            let n = b[y][x];
            let mut c = Coin { h: n.h as f64, niveau: n.niveau as f64, sec: n.eau == 0, n };
            if n.eau != 0 {
                return c;
            }
            for v in b[y - 1..=y + 1].iter().flat_map(|l| &l[x - 1..=x + 1]).filter(|v| v.eau != 0) {
                // Un point de la rive : au-dessus de l'eau d'a cote, sans quoi elle coulerait.
                c.h = c.h.max(v.niveau as f64 + 0.6);
                c.sec = false;
            }
            c
        });
        let (lat, lon) = ((la + 1) as f64 - (j as f64 + 0.5) / h as f64, lo as f64 + (i as f64 + 0.5) / w as f64);
        let pas = (DEGRE / w as f64 * libm::cos(lat.to_radians()).max(1e-4), DEGRE / h as f64);
        let gx = ((c[1].h + c[3].h) - (c[0].h + c[2].h)) / (2.0 * pas.0);
        let gy = ((c[2].h + c[3].h) - (c[0].h + c[1].h)) / (2.0 * pas.1);
        let sec = c.iter().any(|c| c.n.eau != 1);
        let mut cours = if self.t.fin && sec { self.t.cours.autour(&self.t.recette, lat, lon, (pas.0 * pas.0 + pas.1 * pas.1).sqrt() / 2.0)? } else { Vec::new() };
        if self.juste {
            cours.retain(|t| !t.barree && !t.enfoui.1);
            for t in &mut cours {
                let (a, b) = (self.relevee(t.a, t.juste.0, w, h)?, self.relevee(t.b, t.juste.1, w, h)?);
                (t.eau, t.vu) = ((a.0, b.0), t.large > 12.0 && a.1 && b.1);
            }
        } else {
            cours.retain(|t| !t.enfoui.0);
        }
        let barrage = if self.t.fin && sec { self.t.recette.retenue(lat, lon, 400.0)? } else { None };
        let r = Arc::new(Case { c, pente: (gx * gx + gy * gy).sqrt(), pas, cours, barrage });
        self.cases.insert((la, lo, i, j), r.clone());
        Ok(r)
    }

    /// Le niveau d'une riviere au bout d'un troncon : celui de l'eau qu'on y voit, si sa ligne passe dessous ou au-dessus. Et
    /// s'il y en a.
    fn relevee(&mut self, (lat, lon): (f64, f64), eau: f64, w: i32, h: i32) -> io::Result<(f64, bool)> {
        let (la, lo, x, y) = Recette::place(lat, lon);
        let (i, j) = ((x * w as f64).round() as i32, (y * h as f64).round() as i32);
        for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1), (2, 0), (-2, 0), (0, 2), (0, -2)] {
            let n = self.noeud((la, lo, i + a, j + b), w, h)?;
            if n.eau != 0 {
                let vue = n.niveau as f64;
                let ici = self.t.recette.relief(lat, lon)? - vue;
                let pres = a.abs() + b.abs() < 2;
                let a_elle = (vue - eau).abs() < 14.0 && if vue > eau { ici > -2.0 } else { ici < 2.5 && pres };
                return Ok((if a_elle { vue } else { eau }, pres));
            }
        }
        Ok((eau, false))
    }

    fn pics(&mut self, la: i32, lo: i32) -> io::Result<Arc<Vec<Pic>>> {
        if let Some(p) = self.pics.get(&(la, lo)) {
            return Ok(p.clone());
        }
        // Ceux du degre carre et de ses voisins : un pic deborde de sa tuile.
        let mut v = Vec::new();
        for a in (la - 1).max(-90)..=(la + 1).min(89) {
            for b in lo - 1..=lo + 1 {
                v.extend(self.t.pics(a, (b + 180).rem_euclid(360) - 180)?.iter().copied());
            }
        }
        let marge = 0.02;
        v.retain(|p| {
            let dx = (p.lon - lo as f64 - 0.5 + 180.0).rem_euclid(360.0) - 180.0;
            (p.lat - la as f64 - 0.5).abs() < 0.5 + marge && dx.abs() < 0.5 + marge * 8.0
        });
        let v = Arc::new(v);
        self.pics.insert((la, lo), v.clone());
        Ok(v)
    }

    /// La colonne d'un metre a cette latitude et cette longitude. `lieu` : sa place dans l'espace, en metres depuis le
    /// centre de la Terre (de quoi semer le relief fin sans couture).
    pub fn colonne(&mut self, lat: f64, lon: f64, lieu: [f64; 3]) -> io::Result<Colonne> {
        let (la, lo, x, y) = Recette::place(lat, lon);
        let (w, h) = self.t.recette.grille_du_relief(la, lo)?;
        let (gx, gy) = (x * w as f64, y * h as f64);
        let (i, j) = (gx.floor(), gy.floor());
        let (fx, fy) = (gx - i, gy - j);
        let c = self.case(la, lo, w as i32, h as i32, i as i32, j as i32)?;
        let b = |onde: f64, sel: u64| bruit(lieu.map(|v| v / onde), sel);
        let coins = |fx: f64, fy: f64| [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy];
        let poids = coins(fx, fy);
        // L'eau de la case ; ses limites, droites sur la grille, ondulent (et pas sur les bords de la case, pour que la
        // voisine soit d'accord).
        let nappe = if self.juste && c.c.iter().any(|c| c.n.eau > 1) {
            let (x, y) = (fx + 1.2 * b(19.0, 0x3a) * fx * (1.0 - fx), fy + 1.2 * b(19.0, 0x3b) * fy * (1.0 - fy));
            nappe(&c.c, &coins(x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)), &poids)
        } else {
            None
        };
        let du_sol = nappe.as_ref().map_or(poids, |n| n.sol);
        let mut r: f64 = (0..4).map(|k| du_sol[k] * c.c[k].h).sum();
        // Les classes de la couverture ont dix metres de cote : on les lit un peu a cote, au hasard, pour que leurs bords ne
        // soient pas des escaliers.
        let terre = c.c.iter().any(|c| c.n.eau == 0);
        let (jx, jy) = if terre { (b(5.0, 0x31), b(5.0, 0x32)) } else { (0.0, 0.0) };
        let classe = if terre {
            let la = (lat + jy * 9.0 / DEGRE).clamp(-90.0, 90.0);
            self.t.recette.couverture(la, lon + jx * 9.0 * (c.pas.1 / c.pas.0) / DEGRE)?
        } else {
            0
        };
        // Le relief fin, eteint au bord de l'eau et dans les marais, ou l'eau affleure.
        let sec: f64 = (0..4).filter(|k| c.c[*k].sec).map(|k| poids[k]).sum();
        let pente = c.pente;
        let plat = r;
        if sec > 0.0 && !matches!(classe, 90 | 95) {
            r += sec * (0.3 + 3.2 * pente.min(1.6)) * relief_fin(lieu, 23.0, 0x7e44);
        }
        for p in self.pics(la, lo)?.iter() {
            let dy = (lat - p.lat) * DEGRE;
            if dy.abs() >= p.rayon {
                continue;
            }
            let dx = ((lon - p.lon + 180.0).rem_euclid(360.0) - 180.0) * DEGRE * libm::cos(p.lat.to_radians());
            let d = (dx * dx + dy * dy).sqrt() / p.rayon;
            if d < 1.0 {
                let k = (1.0 - d) * (1.0 - d);
                r = (r + p.manque * k).min(p.altitude);
                // La pointe elle-meme, a sa hauteur juste.
                if dx.abs() < 1.5 && dy.abs() < 1.5 {
                    r = p.altitude;
                }
            }
        }
        let mut sol = r.round() as i32;

        // Le milieu et les roches : ceux d'un des quatre coins, au hasard pres des limites.
        let k = (fx + 0.45 * jx > 0.5) as usize + 2 * (fy + 0.45 * jy > 0.5) as usize;
        let k = if c.c[k].n.eau == 1 { (0..4).filter(|k| c.c[*k].n.eau != 1).max_by(|a, b| poids[*a].total_cmp(&poids[*b])).unwrap_or(k) } else { k };
        let n = c.c[k].n;
        let pli = (0..4).map(|k| poids[k] * c.c[k].n.pli as f64).sum::<f64>() / if matches!(n.pile, milieu::CANYON | milieu::MEUBLE | milieu::ROUGE) { 8.0 } else { 1.0 };
        let mut col = Colonne { milieu: n.milieu, pile: n.pile, pli: pli as i16, ..Colonne::new(sol) };

        // La riviere la plus proche : la distance a son bord, l'altitude de son eau, et son lit.
        let cos = c.pas.0 / c.pas.1 * w as f64 / h as f64;
        let cours = c
            .cours
            .iter()
            // Sur un glacier, la riviere coule dessous.
            .filter(|t| classe != 70 && !(t.vu && nappe.is_none()))
            .map(|t| {
                let (d, u) = crate::cours::au_segment(lat, lon, cos, t.a, t.b);
                // Une chute tombe d'un coup, au milieu du troncon ; en haut, son lit remonte jusqu'au seuil.
                let (u, profond) = match self.juste && t.chute() {
                    true if u < 0.5 => (0.0, t.profond.min(1.0 + (0.5 - u) * 9.0)),
                    true => (1.0, t.profond),
                    false => (u, t.profond),
                };
                (d - t.large - jx * (0.2 * t.large).min(1.2), t.eau.0 + (t.eau.1 - t.eau.0) * u, t, profond)
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        // Dans une case d'eau vue, la riviere n'est pas plus basse que cette eau.
        let cours = cours.map(|(d, eau, t, p)| (d, nappe.as_ref().filter(|n| n.niveau < eau + 14.0).map_or(eau, |n| eau.max(n.niveau)), t, p));
        let lit = cours.filter(|c| c.0 < 0.0).map(|(d, eau, t, p)| {
            let k = 1.0 + d / t.large;
            (eau.round() as i32, (t.profond * (1.0 - k * k)).min(p).round().max(1.0) as i32, t.debit)
        });

        // L'eau du coin mouille le plus proche ; depuis les regles 6, celle de la case en ce point.
        let eau = match &nappe {
            Some(n) => Some((n.coin, n.niveau, n.seuil)),
            None => (0..4).filter(|k| c.c[*k].n.eau != 0).max_by(|a, b| poids[*a].total_cmp(&poids[*b])).map(|k| (c.c[k], c.c[k].niveau, f64::MIN)),
        };
        if let Some(n) = &nappe {
            sol = sol.max(n.digue.round() as i32).max(n.seuil.round() as i32);
            // Un bord qui affleure : il tient l'eau d'un metre plus haut, juste en amont.
            if sol >= n.niveau.round() as i32 {
                sol = sol.max((n.niveau + 0.3).round() as i32);
            }
            // La roche au pied d'une chute : elle l'a creusee, et tombe droit dans son bassin.
            if n.bassin > 0.0 {
                sol = sol.min((n.niveau - 1.5 - 0.35 * n.bassin).round() as i32);
            }
            col.haut = sol;
        }
        if let Some((e, niveau, seuil)) = eau {
            let niveau = niveau.round() as i32;
            if sol < niveau {
                if let (RIVIERE, Some((_, p, _))) = (e.n.eau, lit) {
                    sol = sol.min(niveau - p).max(seuil.round() as i32);
                }
                if e.n.eau == 1 {
                    col.milieu = milieu::mer(lat);
                }
                return Ok(self.sous_l_eau(lat, lon, lieu, e.n.eau, Colonne { haut: niveau, ..col }, sol, pente));
            }
        }
        // La ou l'eau d'une riviere se voit, ses rives sont celles qu'on voit.
        let (lit, cours) = if cours.as_ref().is_some_and(|c| c.2.vu) { (None, None) } else { (lit, cours) };
        match (lit, cours) {
            // Au desert, un petit cours d'eau est a sec : un lit de gravier.
            (Some((eau, _, debit)), _) if debit < 400 && desert(n.milieu) => return Ok(Colonne { haut: sol.min(eau), ..col }.couche(Matiere::Gravier, sol.min(eau) - 2)),
            (Some((eau, p, _)), _) => return Ok(self.sous_l_eau(lat, lon, lieu, RIVIERE, Colonne { haut: eau, ..col }, eau - p, pente)),
            (None, Some((d, eau, ..))) => {
                // La berge tient l'eau, et monte de plus en plus vite.
                if d < 2.5 {
                    sol = sol.max(eau.floor() as i32 + 1);
                }
                sol = sol.min((eau + 1.0 + 0.5 * d + d * d / 12.0).round() as i32).max(if d < 2.5 { eau.floor() as i32 + 1 } else { i32::MIN });
                col.haut = sol;
                if d < 3.0 + 3.0 * jx && pente < 0.4 {
                    return Ok(col.couche(if jy > 0.25 { Matiere::Gravier } else if jy < -0.4 { Matiere::Argile } else { Matiere::Sable }, sol - 2));
                }
            }
            _ => {}
        }
        self.a_l_air(lat, lon, lieu, col, pente, &c, sec, classe, plat)
    }

    #[allow(clippy::too_many_arguments)]
    fn sous_l_eau(&self, lat: f64, lon: f64, lieu: [f64; 3], eau: u32, mut c: Colonne, sol: i32, pente: f64) -> Colonne {
        use Matiere::*;
        let b = |onde: f64, sel: u64| bruit(lieu.map(|v| v / onde), sel);
        let (plaque, niveau) = (b(38.0, 0x51), c.haut);
        c = if eau == 1 && banquise(lat, lon + 1.5 * b(9_000.0, 0x53), lat + 0.8 * b(14_000.0, 0x54)) && b(170.0, 0x52).abs() > 0.05 {
            // La banquise qui ne fond jamais, et ses chenaux ouverts.
            let creux = if b(23.0, 0x55) > 0.5 { 1 } else { 0 };
            Colonne { haut: 1 + creux, ..c }.couche(Neige, 0).couche(Glace, -2).couche(Mer, sol)
        } else {
            c.couche(if eau == 1 { Mer } else { Lac }, sol)
        };
        let fond = niveau - sol;
        if pente > 0.7 {
            return c;
        }
        let m = match eau {
            1 if fond > 900 => Argile,
            1 if fond > 180 => if plaque > 0.3 { Gravier } else { Vase },
            1 if lat.abs() > 50.0 => if plaque > -0.1 { Gravier } else { Sable },
            1 if plaque > 0.62 => Gravier,
            1 if (fond as f64) < 55.0 + 12.0 * plaque => self.sable(lat, lon, lieu),
            1 => Sable,
            RIVIERE if pente > 0.05 => Gravier,
            _ if fond > 12 => if plaque > 0.0 { Gravier } else { Argile },
            _ if chaud(c.milieu) => if plaque > 0.1 { Vase } else { Sable },
            _ => if plaque > 0.25 { Gravier } else if plaque < -0.45 { Argile } else { Sable },
        };
        c.couche(m, sol - 3)
    }

    /// Le sable des rives de la mer : du quartz, ou les debris des coraux la ou ils vivent (regles 6).
    fn sable(&self, lat: f64, lon: f64, lieu: [f64; 3]) -> Matiere {
        if !self.juste || lat.abs() > 31.0 {
            return Matiere::Sable;
        }
        let b = |sel: u64| bruit(lieu.map(|v| v / 30_000.0), sel);
        if milieu::sable_de_corail(lat + 0.5 * b(0x5a), lon + 0.5 * b(0x5b)) { Matiere::SableCorail } else { Matiere::Sable }
    }

    /// Le dessus d'une terre ferme (lots V1 a V3, V5) : la classe vue par satellite, le milieu, la hauteur et la pente.
    #[allow(clippy::too_many_arguments)]
    fn a_l_air(&self, lat: f64, lon: f64, lieu: [f64; 3], mut c: Colonne, pente: f64, case: &Case, sec: f64, classe: u8, plat: f64) -> io::Result<Colonne> {
        use Matiere::*;
        let r = &self.t.recette;
        let (sol, m) = (c.haut, c.milieu);
        let b = |onde: f64, sel: u64| bruit(lieu.map(|v| v / onde), sel);
        // Une pente un peu differente d'un endroit a l'autre : la roche affleure par plaques.
        let raide = pente + 0.22 * b(17.0, 0x33);
        // La limite des neiges eternelles.
        let neiges = limite_des_arbres(lat) + 650.0;
        if classe == 70 || (classe == 0 && (m == milieu::GLACES || lat < -60.0)) {
            let glace = if lat.abs() >= 58.0 { r.glace(lat, lon)? } else { None };
            return Ok(match glace {
                // Une terre sans glace.
                Some(g) if g.masque == 1 && classe == 0 => c,
                Some(g) if g.masque >= 2 => {
                    let roche = g.roche.floor() as i32;
                    let n = c.couche(Neige, sol - 3);
                    // La glace qui flotte : la mer dessous, puis son fond.
                    if g.masque == 3 && roche < sol - g.epaisseur as i32 - 1 {
                        n.couche(Glace, sol - (g.epaisseur as i32).max(3)).couche(Mer, roche)
                    } else {
                        let fond = roche.min(sol - 4);
                        n.couche(Glace, fond.max(sol - 60)).couche(GlaceBleue, fond)
                    }
                }
                // Un glacier de montagne, plus mince quand il est raide ; en bas, sa glace est a nu.
                _ if raide > 1.3 => c,
                _ => {
                    let e = (0..4).map(|k| case.c[k].n.glace as f64).sum::<f64>() / 4.0 / (1.0 + 2.5 * pente);
                    let fond = sol - 2 - e as i32;
                    let c = if (sol as f64) < neiges - 350.0 + 90.0 * b(60.0, 0x36) && e > 12.0 { c } else { c.couche(Neige, sol - 2) };
                    c.couche(Glace, fond.max(sol - 24)).couche(GlaceBleue, fond)
                }
            });
        }
        // Un barrage : ses pentes sont de la pierre nue.
        if case.barrage.is_some_and(|n| pente > 0.3 && (sol as f64) < n + 12.0 && (sol as f64) > n - 320.0) {
            return Ok(c);
        }
        let (tache, plaque) = (b(9.0, 0x34), b(47.0, 0x35));
        // Les champs et les villes redeviennent ce que le climat y ferait pousser.
        let classe = match classe {
            40 | 50 => {
                let n = 0.75 * b(110.0, 0x37) + 0.5 * b(27.0, 0x38);
                let u = 50.0 + 62.0 * n / (n.abs() + 0.25);
                let (foret, fourre) = milieu::foret_naturelle(m);
                if sol as f64 > limite_des_arbres(lat) {
                    30
                } else if u < foret as f64 {
                    10
                } else if u < (foret + fourre) as f64 {
                    20
                } else if desert(m) {
                    60
                } else {
                    30
                }
            }
            0 => 30,
            c => c,
        };
        if raide > if classe == 10 { 1.35 } else { 0.85 } {
            return Ok(c);
        }
        // Une plage : basse, douce, au bord de la mer.
        if sec < 1.0 && sol <= 4 && raide < 0.3 && case.c.iter().any(|c| c.n.eau == 1) && !matches!(classe, 90 | 95) && (sol <= 1 || !matches!(classe, 10 | 20)) {
            c.couvert = Couvert::Plage;
            let galets = lat.abs() > 57.0 || m == milieu::ISLANDE || (lat.abs() > 38.0 && plaque < -0.3);
            return Ok(c.couche(if galets { Gravier } else { self.sable(lat, lon, lieu) }, sol - 3));
        }
        let e = (3.6 - 3.0 * pente).max(1.0) as i32;
        let nu = classe == 60;
        c.couvert = match classe {
            10 => Couvert::Foret,
            20 => Couvert::Fourre,
            60 => Couvert::Nu,
            80 | 90 => Couvert::Marais,
            95 => Couvert::Mangrove,
            100 => Couvert::Toundra,
            _ => Couvert::Herbe,
        };
        // Une flaque : la ou le sol est si plat que rien autour ne peut etre plus bas.
        let flaque = pente < 0.015 && (plat - plat.round()).abs() < 0.2 && sol == plat.round() as i32 && tache > 0.22;
        // Le dessus, le dessous, et son epaisseur.
        let (dessus, dessous, e) = match c.couvert {
            Couvert::Marais | Couvert::Mangrove if flaque => {
                c.couvert = Couvert::Marais;
                return Ok(c.couche(Lac, sol - 1).couche(if froid(m) { Tourbe } else { Vase }, sol - 4));
            }
            Couvert::Mangrove => (Vase, Vase, 4),
            Couvert::Marais if froid(m) => (if plaque > 0.3 { Mousse } else if tache < -0.2 { Tourbe } else { Herbe }, Tourbe, 4),
            Couvert::Marais => (if tache < -0.35 { Vase } else { Herbe }, Argile, 4),
            _ if desert(m) && (nu || c.couvert != Couvert::Foret) => {
                if nu && c.pile == milieu::EVAPORITES && pente < 0.02 {
                    (Sel, Sel, 5)
                } else if nu && raide > 0.36 {
                    return Ok(c);
                } else {
                    let (a, b) = match m {
                        milieu::OUTBACK | milieu::KALAHARI => (SableRouge, if nu { SableRouge } else { TerreRouge }),
                        milieu::PLATEAU_ROUGE => (if plaque > 0.1 { TerreAride } else { SableRouge }, SableRouge),
                        milieu::GRAND_BASSIN => (if plaque > 0.25 { Gravier } else { TerreAride }, TerreAride),
                        milieu::SONORA => (if plaque > 0.05 { TerreAride } else { Sable }, TerreAride),
                        milieu::GOBI => (if plaque > -0.15 { Gravier } else { Sable }, Gravier),
                        milieu::ATACAMA => (if plaque > 0.3 { Gravier } else { Sable }, Gravier),
                        // Les regs entre les dunes.
                        _ if pente < 0.06 && b(420.0, 0x39) > 0.25 => (Gravier, Sable),
                        _ => (Sable, Sable),
                    };
                    (a, b, 3 + (3.0 * (plaque + 1.0)) as i32)
                }
            }
            Couvert::Nu if raide > 0.42 => return Ok(c),
            Couvert::Nu if c.pile == milieu::EVAPORITES && pente < 0.015 && !chaud(m) => (Sel, Sel, 5),
            Couvert::Nu if sol as f64 > neiges - 500.0 && tache > 0.35 => (Neige, Gravier, 2),
            Couvert::Nu if chaud(m) => (if tache > 0.0 { TerreRouge } else { TerreAride }, TerreRouge, e),
            Couvert::Nu if matches!(m, milieu::MEDITERRANEE | milieu::CALIFORNIE | milieu::BUSH | milieu::STEPPE | milieu::GRANDES_PLAINES | milieu::PATAGONIE) => (if tache > 0.4 { Gravier } else { TerreAride }, Terre, e),
            Couvert::Nu => (if tache > 0.45 && m != milieu::ISLANDE { TerreAride } else { Gravier }, Gravier, 2),
            Couvert::Toundra => (if tache > 0.35 { Gravier } else if plaque > -0.25 { Mousse } else { Herbe }, Terre, 2),
            Couvert::Foret => match m {
                milieu::TAIGA_SIBERIE | milieu::TAIGA_EUROPE | milieu::TAIGA_CANADA | milieu::ROCHEUSES | milieu::ALPES_SUBALPINES | milieu::MANDCHOURIE => (if tache > 0.12 { Humus } else if plaque > 0.35 { Mousse } else { Herbe }, Terre, e),
                milieu::COTE_PACIFIQUE | milieu::VALDIVIE | milieu::NOUVELLE_ZELANDE => (if plaque > 0.1 { Mousse } else if tache > 0.3 { Humus } else { Herbe }, Terre, e),
                _ if chaud(m) => (if tache > 0.5 { Humus } else { Herbe }, TerreRouge, e + 4),
                milieu::MEDITERRANEE | milieu::CALIFORNIE | milieu::EUCALYPTUS | milieu::BUSH => (if tache > 0.45 { TerreAride } else { Herbe }, Terre, e),
                _ => (if tache > 0.48 { Humus } else { Herbe }, Terre, e),
            },
            _ => match m {
                milieu::SAHEL | milieu::BUSH => (if tache > 0.0 { if m == milieu::BUSH { TerreRouge } else { TerreAride } } else { Herbe }, if m == milieu::BUSH { TerreRouge } else { Terre }, e),
                milieu::SAVANE | milieu::CERRADO | milieu::SAVANE_AUSTRALE | milieu::DECCAN => (if tache > 0.45 { TerreRouge } else { Herbe }, TerreRouge, e + 2),
                _ if chaud(m) => (Herbe, TerreRouge, e + 4),
                milieu::MEDITERRANEE | milieu::CALIFORNIE | milieu::PATAGONIE | milieu::PUNA | milieu::TIBET | milieu::STEPPE => (if tache > 0.33 { if sol > 2500 { Gravier } else { TerreAride } } else { Herbe }, Terre, e),
                milieu::TOUNDRA | milieu::ISLANDE | milieu::ILES_AUSTRALES => (if plaque > 0.25 { Mousse } else { Herbe }, Terre, 2),
                _ => (Herbe, Terre, e),
            },
        };
        Ok(c.couche(dessus, sol - 1).couche(dessous, sol - 1 - e))
    }
}

/// Jusqu'ou une chute creuse a son pied (m).
const BASSIN: f64 = 12.0;

/// L'eau d'une case en un point (regles 6).
struct Nappe {
    /// Le coin dont elle a la sorte : le plus proche.
    coin: Coin,
    /// Son niveau, qui passe en pente douce d'un coin a l'autre d'une meme eau.
    niveau: f64,
    /// Le dessus de la digue qui la separe d'une eau d'une autre hauteur (tres bas s'il n'y en a pas).
    digue: f64,
    /// Le dessus du seuil d'ou elle tombe, si une chute est tout pres (tres bas sinon).
    seuil: f64,
    /// Au pied d'une chute, ce qu'il reste jusqu'au bord du bassin qu'elle a creuse (m) ; moins que zero ailleurs.
    bassin: f64,
    /// Le poids de chaque coin dans la hauteur du sol : rien pour ceux qui sont de l'autre cote d'une digue ou d'une chute.
    sol: [f64; 4],
}

fn nappe(c: &[Coin; 4], poids: &[f64; 4], sol: &[f64; 4]) -> Option<Nappe> {
    // Deux coins d'une meme eau : on va de l'un a l'autre sans digue ni chute.
    let joints = |a: usize, b: usize| (c[a].niveau - c[b].niveau).abs() <= if c[a].n.eau == RIVIERE || c[b].n.eau == RIVIERE { CHUTE } else { 1.0 };
    let mouilles = || (0..4).filter(|k| c[*k].n.eau != 0);
    let k = mouilles().max_by(|a, b| poids[*a].total_cmp(&poids[*b]))?;
    let (mut s, mut p) = (0.0, 0.0);
    for q in mouilles().filter(|q| joints(k, *q)) {
        // Par les ecarts : un lac plat le reste au bit pres.
        s += poids[q] * (c[q].niveau - c[k].niveau);
        p += poids[q];
    }
    let mut n = Nappe { coin: c[k], niveau: c[k].niveau + if p > 0.0 { s / p } else { 0.0 }, digue: f64::MIN, seuil: f64::MIN, bassin: -1.0, sol: *sol };
    for q in mouilles().filter(|q| !joints(k, *q)) {
        n.sol[q] = 0.0;
        // La distance a la limite des deux eaux, en metres. Un coin qui joint les deux ne compte pas.
        let d = mouilles().map(|m| poids[m] * (joints(k, m) as i32 - joints(q, m) as i32) as f64).sum::<f64>().max(0.0) * 15.0;
        let (haut, bas) = (c[k].niveau.max(c[q].niveau), c[k].niveau.min(c[q].niveau));
        if c[k].n.eau == RIVIERE && c[q].n.eau == RIVIERE {
            // Une chute : en haut, le lit remonte jusqu'au seuil, ou l'eau est mince.
            if c[k].niveau > c[q].niveau {
                n.seuil = n.seuil.max(n.niveau - 1.0 - 0.3 * d);
            } else {
                n.bassin = n.bassin.max(BASSIN - d);
            }
        } else {
            // Une digue : au plus haut a la limite, elle descend des deux cotes.
            n.digue = n.digue.max(haut + 1.0 - (d - 2.5).max(0.0) * ((haut - bas + 2.0) / 10.0).max(1.2));
        }
    }
    let s: f64 = n.sol.iter().sum();
    n.sol = if s > 0.0 { n.sol.map(|v| v / s) } else { *sol };
    Some(n)
}

/// La chaine du Jura, plus etroite que les cases de la carte des roches : du Rhone au Rhin, a l'ouest du Plateau suisse.
fn jura(lat: f64, lon: f64) -> bool {
    // Le long de la chaine (0 au Rhone, 1 au Rhin) et en travers, en kilometres vers le nord-ouest.
    let (x, y) = ((lon - 5.75) * 76.5, (lat - 45.6) * 111.2);
    let (u, v) = ((x * 0.690 + y * 0.724) / 285.0, y * 0.690 - x * 0.724);
    // Son pied dessine un arc.
    (0.0..1.0).contains(&u) && (38.0 * (u / 0.3).min(1.0).min((1.0 - u) / 0.35)..95.0).contains(&v)
}

/// La place d'un point dans l'espace, en metres depuis le centre : de quoi semer du bruit.
fn espace(lat: f64, lon: f64) -> [f64; 3] {
    let (a, b) = (lat.to_radians(), lon.to_radians());
    let c = libm::cos(a);
    [c * libm::cos(b), c * libm::sin(b), libm::sin(a)].map(|v| v * 6_371_000.0)
}

/// La valeur d'une grille mondiale en un point, ou la plus proche des environs si elle y est nulle.
fn proche(pas: f64, loin: i32, lat: f64, lon: f64, f: impl Fn(f64, f64) -> io::Result<u8>) -> io::Result<u8> {
    for k in 0..=loin {
        for (x, y) in [(0, 1), (0, -1), (1, 0), (-1, 0), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            let v = f((lat + (y * k) as f64 * pas).clamp(-90.0, 90.0), lon + (x * k) as f64 * pas)?;
            if v != 0 {
                return Ok(v);
            }
        }
    }
    Ok(0)
}

/// La mer gelee toute l'annee (lot V3) : le nord de l'ocean Arctique, colle au Canada et au Groenland, et l'ouest de la mer
/// de Weddell.
fn banquise(lat: f64, lon: f64, bord: f64) -> bool {
    let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    if lat > 0.0 {
        bord > if (-128.0..=-8.0).contains(&lon) { 79.5 } else { 82.5 }
    } else {
        bord < -68.5 && (-62.0..=-48.0).contains(&lon) || bord < -71.5 && (-135.0..=-100.0).contains(&lon)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// L'eau d'une case, entre ses coins : un lac plat, une riviere en pente douce, une digue entre deux lacs inegaux, un
    /// seuil mince en haut d'une chute.
    #[test]
    fn les_eaux_d_une_case_se_tiennent() {
        let coin = |eau: u32, niveau: f64| {
            let h = if eau == 0 { niveau } else { niveau - 4.0 };
            let n = Noeud { h: h as f32, eau, niveau: niveau as f32, glace: 0.0, pli: 0, milieu: milieu::ALPES_SUBALPINES, pile: milieu::CARBONATES, eaux: [(0.0, 0, 0.0); 2] };
            Coin { h, niveau: if eau == 0 { 0.0 } else { niveau }, sec: eau == 0, n }
        };
        let p = |x: f64| [(1.0 - x) * 0.5, x * 0.5, (1.0 - x) * 0.5, x * 0.5];
        let en = |ouest: (u32, f64), est: (u32, f64), x: f64| nappe(&[coin(ouest.0, ouest.1), coin(est.0, est.1), coin(ouest.0, ouest.1), coin(est.0, est.1)], &p(x), &p(x)).unwrap();
        for k in 0..=30 {
            let x = k as f64 / 30.0;
            assert_eq!(en((7, 372.0), (7, 372.0), x).niveau, 372.0);
            // La riviere : trois metres en trente, jamais plus d'un metre par marche.
            let n = en((RIVIERE, 375.0), (RIVIERE, 372.0), x);
            assert!((n.niveau - (375.0 - 3.0 * x)).abs() < 1e-9 && n.digue == f64::MIN && n.seuil == f64::MIN);
            // Deux lacs : chacun son niveau, et une digue plus haute que les deux a la limite.
            let n = en((7, 380.0), (8, 372.0), x);
            assert_eq!(n.niveau, if x < 0.5 { 380.0 } else { 372.0 });
            assert!(if (x - 0.5).abs() < 0.06 { n.digue > 380.5 } else { (x - 0.5).abs() < 0.4 || n.digue < 379.0 }, "{x} : {}", n.digue);
            // Une chute : l'eau d'en haut mince au bord, et le sol d'en bas qui ne la tire pas.
            let n = en((RIVIERE, 400.0), (RIVIERE, 360.0), x);
            assert_eq!((n.niveau, n.seuil > f64::MIN), if x < 0.5 { (400.0, true) } else { (360.0, false) });
            assert!(x >= 0.5 || (n.seuil - (399.0 - 0.3 * (1.0 - 2.0 * x) * 15.0)).abs() < 1e-9 && n.sol[1] == 0.0 && n.sol[3] == 0.0);
            // A son pied, son bassin.
            assert_eq!(n.bassin > 0.0, x >= 0.5 && (2.0 * x - 1.0) * 15.0 < BASSIN - 1e-9, "{x} : {}", n.bassin);
        }
    }

    #[test]
    fn les_couches_descendent() {
        let c = Colonne::new(0).couche(Matiere::Mer, -10).couche(Matiere::Sable, -13).couche(Matiere::Terre, -13);
        assert_eq!((c.dessus(), c.sol(), c.fond(), c.couches().len()), (Matiere::Mer, -10, -13, 2));
        let c = Colonne::new(12);
        assert_eq!((c.dessus(), c.sol(), c.fond(), c.matiere(12), c.matiere(12 - ROCHES - 1)), (Matiere::Basalte, 12, 12, None, Some(Matiere::Roche)));
    }

    #[test]
    fn le_jura_est_a_sa_place() {
        assert!([(46.9, 6.7), (46.42, 6.05), (47.1, 6.8), (47.25, 7.5)].iter().all(|p| jura(p.0, p.1)));
        assert!([(46.52, 6.63), (46.95, 7.45), (47.37, 8.54), (47.3, 5.0), (46.2, 6.15), (45.9, 6.9)].iter().all(|p| !jura(p.0, p.1)));
    }

    #[test]
    fn le_bruit_est_doux_et_borne() {
        for k in 0..2000 {
            let p = [k as f64 * 0.37 + 6e6, k as f64 * -0.11, 40.0];
            let (a, b) = (bruit(p, 1), bruit([p[0] + 0.01, p[1], p[2]], 1));
            assert!(a.abs() <= 1.0 && (a - b).abs() < 0.05);
        }
    }
}
