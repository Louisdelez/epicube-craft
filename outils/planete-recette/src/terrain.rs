//! Le terrain nu (lots S4 et S5 du plan Terre, `docs/plan-terre/04-terre-nue.md`) : ce qu'il y a dans une colonne d'un
//! metre de cote, de sa surface a la roche. Le jeu en fait des cubes et des tuiles d'horizon.
//!
//! Tout est calcule avec des operations exactes d'une machine a l'autre (`libm` pour les fonctions) : la meme version de
//! la recette donne partout la meme Terre.
//!
//! - **La hauteur** vient des quatre points de la grille de 30 m qui entourent la colonne, plus un peu de relief fin que
//!   cette grille ne peut pas montrer : de l'ordre du metre en plaine, de quelques metres en montagne.
//! - **L'eau** ne coule jamais : un point sec a cote de l'eau est releve d'un rien au-dessus d'elle, et la rive passe
//!   entre les deux.
//! - **Les sommets** connus sont releves jusqu'a leur altitude officielle, en douceur (`Pic`).

use crate::lecture::Recette;
use std::collections::HashMap;
use std::io;
use std::sync::{Arc, Mutex};

/// Ce dont une couche est faite. Les numeros voyagent dans les tuiles d'horizon : ils ne changent pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Matiere {
    Mer = 0,
    Lac = 1,
    Roche = 2,
    Terre = 3,
    Sable = 4,
    Gravier = 5,
    Neige = 6,
    Glace = 7,
}
pub const MATIERES: [Matiere; 8] = [Matiere::Mer, Matiere::Lac, Matiere::Roche, Matiere::Terre, Matiere::Sable, Matiere::Gravier, Matiere::Neige, Matiere::Glace];

/// Une colonne : ses couches, de haut en bas ; chacune descend de la precedente (la premiere, de `haut`) a son `bas`.
/// Sous la derniere, la roche, jusqu'en bas. Une hauteur `h` est un plan : le bloc `h - 1` est dessous.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colonne {
    pub haut: i32,
    n: u8,
    couches: [(Matiere, i32); 5],
}

impl Colonne {
    fn new(haut: i32) -> Colonne {
        Colonne { haut, n: 0, couches: [(Matiere::Roche, 0); 5] }
    }
    /// Le large, sans fond connu : quand les donnees manquent.
    pub fn mer() -> Colonne {
        Colonne::new(0).couche(Matiere::Mer, -4000)
    }
    fn couche(mut self, m: Matiere, bas: i32) -> Colonne {
        let dessus = self.couches().last().map_or(self.haut, |c| c.1);
        if bas < dessus && self.n < 5 {
            self.couches[self.n as usize] = (m, bas);
            self.n += 1;
        }
        self
    }
    pub fn couches(&self) -> &[(Matiere, i32)] {
        &self.couches[..self.n as usize]
    }
    /// La matiere qu'on voit d'en haut.
    pub fn dessus(&self) -> Matiere {
        self.couches().first().map_or(Matiere::Roche, |c| c.0)
    }
    /// Le plan sous lequel tout est de la roche.
    pub fn fond(&self) -> i32 {
        self.couches().last().map_or(self.haut, |c| c.1)
    }
    /// Le sol solide : sous l'eau s'il y en a.
    pub fn sol(&self) -> i32 {
        match self.couches().first() {
            Some((Matiere::Mer | Matiere::Lac, bas)) => *bas,
            _ => self.haut,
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
const DEGRE: f64 = 111_195.0;
/// Le plus grand rayon d'un pic.
const RAYON_PIC: f64 = 420.0;

/// La distance de deux points proches, en metres.
fn ecart(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dy, dx) = ((a.0 - b.0) * DEGRE, (a.1 - b.1) * DEGRE * libm::cos(a.0.to_radians()));
    (dx * dx + dy * dy).sqrt()
}

/// Un coin de la grille : la hauteur dont part le terrain, son eau (0 : sec) et le niveau de cette eau, et s'il est loin
/// de toute eau.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Coin {
    h: f64,
    eau: u32,
    niveau: f64,
    sec: bool,
}

/// La case de la grille ou tombe un point : ses quatre coins (nord-ouest, nord-est, sud-ouest, sud-est), et la place du
/// point entre eux.
#[derive(Clone, Copy, Debug)]
struct Case {
    c: [Coin; 4],
    pente: f64,
    pas: (f64, f64),
}

/// Ce que la recette ne dit pas toute seule, et que le terrain garde en memoire : les pics de chaque degre carre.
pub struct Terrain {
    pub recette: Recette,
    sommets: Vec<(f64, f64, f64)>,
    pics: Mutex<HashMap<(i32, i32), Arc<Vec<Pic>>>>,
}

fn hash(x: i64, y: i64, z: i64, sel: u64) -> f64 {
    let mut n = sel ^ (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (y as u64).wrapping_mul(0xd1b5_4a32_d192_ed03) ^ (z as u64).wrapping_mul(0x8cb9_2ba7_2f3d_8dd7);
    n = (n ^ n >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ n >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    ((n ^ n >> 31) >> 11) as f64 * (2.0 / (1u64 << 53) as f64) - 1.0
}

/// Un bruit doux entre -1 et 1, de longueur d'onde 1, dans l'espace.
fn bruit(p: [f64; 3], sel: u64) -> f64 {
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
    cases: HashMap<(i32, i32, i32, i32), Case>,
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
        Ok(Terrain { recette: Recette::ouvrir_avec(racine, memoire), sommets, pics: Mutex::new(HashMap::new()) })
    }

    pub fn loupe(&self) -> Loupe<'_> {
        Loupe { t: self, cases: HashMap::new(), pics: HashMap::new() }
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
        if self.pics.len() > 256 {
            self.pics.clear();
        }
    }

    /// Un point de la grille : sa hauteur et son eau, telles que la recette les donne.
    fn brut(&self, la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> io::Result<(f64, u32)> {
        if (0..w).contains(&i) && (0..h).contains(&j) {
            return self.t.recette.point_de_grille(la, lo, i as usize, j as usize);
        }
        let lat = ((la + 1) as f64 - j as f64 / h as f64).clamp(-90.0, 90.0);
        let lon = lo as f64 + i as f64 / w as f64;
        Ok((self.t.recette.relief(lat, lon)?, self.t.recette.eau(lat, lon)?))
    }

    fn niveau(&self, eau: u32) -> io::Result<f64> {
        Ok(match eau {
            0 | 1 => 0.0,
            e => self.t.recette.lac(e)?.map_or(0.0, |l| l.niveau as f64),
        })
    }

    fn case(&mut self, la: i32, lo: i32, w: i32, h: i32, i: i32, j: i32) -> io::Result<Case> {
        if let Some(c) = self.cases.get(&(la, lo, i, j)) {
            return Ok(*c);
        }
        // Les quatre coins et leurs voisins : un carre de 4 x 4 points.
        let mut b = [[(0.0, 0u32); 4]; 4];
        for (y, l) in b.iter_mut().enumerate() {
            for (x, v) in l.iter_mut().enumerate() {
                *v = self.brut(la, lo, w, h, i + x as i32 - 1, j + y as i32 - 1)?;
            }
        }
        let mut c = [Coin::default(); 4];
        for (k, c) in c.iter_mut().enumerate() {
            let (x, y) = (1 + k % 2, 1 + k / 2);
            let (r, eau) = b[y][x];
            *c = Coin { h: r, eau, niveau: self.niveau(eau)?, sec: eau == 0 };
            if eau != 0 {
                c.h = r.min(c.niveau - 1.0);
                continue;
            }
            for l in &b[y - 1..=y + 1] {
                for v in &l[x - 1..=x + 1] {
                    if v.1 != 0 {
                        // Un point de la rive : au-dessus de l'eau d'a cote, sans quoi elle coulerait.
                        c.h = c.h.max(self.niveau(v.1)? + 0.6);
                        c.sec = false;
                    }
                }
            }
        }
        let lat = (la + 1) as f64 - (j as f64 + 0.5) / h as f64;
        let pas = (DEGRE / w as f64 * libm::cos(lat.to_radians()).max(1e-4), DEGRE / h as f64);
        let gx = ((c[1].h + c[3].h) - (c[0].h + c[2].h)) / (2.0 * pas.0);
        let gy = ((c[2].h + c[3].h) - (c[0].h + c[1].h)) / (2.0 * pas.1);
        let r = Case { c, pente: (gx * gx + gy * gy).sqrt(), pas };
        self.cases.insert((la, lo, i, j), r);
        Ok(r)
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
        let poids = [(1.0 - fx) * (1.0 - fy), fx * (1.0 - fy), (1.0 - fx) * fy, fx * fy];
        let mut r: f64 = (0..4).map(|k| poids[k] * c.c[k].h).sum();
        // Le relief fin, eteint au bord de l'eau.
        let sec: f64 = (0..4).filter(|k| c.c[*k].sec).map(|k| poids[k]).sum();
        let pente = c.pente;
        if sec > 0.0 {
            let grain = 0.45 + 3.2 * pente.min(1.6);
            r += sec * grain * relief_fin(lieu, 23.0, 0x7e44);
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
        let sol = r.round() as i32;

        // L'eau du coin mouille le plus proche.
        let eau = (0..4).filter(|k| c.c[*k].eau != 0).max_by(|a, b| poids[*a].total_cmp(&poids[*b])).map(|k| c.c[k]);
        if let Some(e) = eau {
            let niveau = e.niveau.round() as i32;
            if sol < niveau {
                return self.sous_l_eau(lat, lon, e.eau, niveau, sol, pente);
            }
        }
        self.a_l_air(lat, lon, lieu, sol, pente, &c, sec)
    }

    fn sous_l_eau(&self, lat: f64, lon: f64, eau: u32, niveau: i32, sol: i32, pente: f64) -> io::Result<Colonne> {
        let m = if eau == 1 { Matiere::Mer } else { Matiere::Lac };
        let c = Colonne::new(niveau).couche(m, sol);
        Ok(if pente > 0.7 {
            c
        } else if eau != 1 && niveau - sol > 12 {
            c.couche(Matiere::Gravier, sol - 2)
        } else {
            let _ = (lat, lon);
            c.couche(Matiere::Sable, sol - 3)
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn a_l_air(&self, lat: f64, lon: f64, lieu: [f64; 3], sol: i32, pente: f64, c: &Case, sec: f64) -> io::Result<Colonne> {
        use Matiere::*;
        let r = &self.t.recette;
        // Les classes ont dix metres de cote : on les lit un peu a cote, au hasard, pour que leurs bords ne soient pas des
        // escaliers.
        let (jx, jy) = (bruit(lieu.map(|v| v / 5.0), 0x31), bruit(lieu.map(|v| v / 5.0), 0x32));
        let la = (lat + jy * 9.0 / DEGRE).clamp(-90.0, 90.0);
        let lo = lon + jx * 9.0 * (c.pas.1 / c.pas.0) / DEGRE;
        let climat = r.climat(lat, lon)?;
        let classe = r.couverture(la, lo)?;
        let colonne = Colonne::new(sol);
        // Une pente un peu differente d'un endroit a l'autre : la roche affleure par plaques.
        let raide = pente + 0.22 * bruit(lieu.map(|v| v / 17.0), 0x33);
        if classe == 70 || (classe == 0 && (climat == 30 || lat < -60.0)) {
            let glace = if lat.abs() >= 58.0 { r.glace(lat, lon)? } else { None };
            return Ok(match glace {
                // Une terre sans glace.
                Some(g) if g.masque == 1 && classe == 0 => colonne,
                Some(g) if g.masque >= 2 => {
                    let roche = g.roche.floor() as i32;
                    let n = colonne.couche(Neige, sol - 2);
                    // La glace qui flotte : la mer dessous, puis son fond.
                    if g.masque == 3 && roche < sol - g.epaisseur as i32 - 1 {
                        n.couche(Glace, sol - (g.epaisseur as i32).max(3)).couche(Mer, roche)
                    } else {
                        n.couche(Glace, roche.min(sol - 3))
                    }
                }
                // Un glacier de montagne : de la glace sous la neige, plus mince quand il est raide.
                _ if raide > 1.3 => colonne,
                _ => colonne.couche(Neige, sol - 2).couche(Glace, sol - 2 - (40.0 / (1.0 + 4.0 * pente)) as i32),
            });
        }
        if raide > 0.85 {
            return Ok(colonne);
        }
        // Une plage : basse, douce, au bord de la mer.
        if sec < 1.0 && sol <= 4 && raide < 0.3 && c.c.iter().any(|c| c.eau == 1 || (!c.sec && c.eau == 0 && c.h < 4.0)) {
            return Ok(colonne.couche(Sable, sol - 3));
        }
        let desert = matches!(climat, 4 | 5);
        Ok(match classe {
            60 if desert && raide < 0.38 => colonne.couche(Sable, sol - 4),
            60 if desert || raide > 0.45 => colonne,
            60 => colonne.couche(Gravier, sol - 2),
            _ if desert && raide < 0.3 => colonne.couche(Sable, sol - 3),
            _ => colonne.couche(Terre, sol - (3.6 - 3.0 * pente).max(1.0) as i32),
        })
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_couches_descendent() {
        let c = Colonne::new(0).couche(Matiere::Mer, -10).couche(Matiere::Sable, -13).couche(Matiere::Terre, -13);
        assert_eq!((c.dessus(), c.sol(), c.fond(), c.couches().len()), (Matiere::Mer, -10, -13, 2));
        let c = Colonne::new(12);
        assert_eq!((c.dessus(), c.sol(), c.fond()), (Matiere::Roche, 12, 12));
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
