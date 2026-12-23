//! Lire la recette en un point : on ouvre les tuiles a la demande, et on garde les derniers blocs decodes.

use crate::{Tuile, Valeur};
use std::any::Any;
use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// Les octets de blocs decodes gardes, si `ouvrir` n'en dit rien (un bloc de relief pese 115 Ko).
const MEMOIRE: usize = 384 << 20;
/// Le nombre de tuiles ouvertes gardees.
const TUILES: usize = 1024;
/// Les blocs et les tuiles que chaque fil garde a portee, sans attendre les autres.
const A_PORTEE: usize = 64;
const TUILES_A_PORTEE: usize = 512;

/// Ce que la recette dit d'un point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// La surface solide (terre, fond de la mer ou du lac, dessus de la glace), en metres au-dessus de la mer.
    pub relief: f64,
    /// 0 : pas d'eau ; 1 : la mer ; sinon le numero HydroLAKES du lac, plus un.
    pub eau: u32,
    /// La classe WorldCover (0 : pas de donnee, au large ou en Antarctique).
    pub couverture: u8,
}

type Cle = (u8, i32, i32, u32);
type Bloc = Arc<dyn Any + Send + Sync>;

thread_local! {
    /// (le numero de la recette, la cle, le bloc), range par hachage.
    static BLOCS_DU_FIL: std::cell::RefCell<Vec<Option<(usize, Cle, Bloc)>>> = const { std::cell::RefCell::new(Vec::new()) };
    static TUILES_DU_FIL: std::cell::RefCell<Vec<Option<(usize, (u8, i32, i32), Option<Arc<Tuile>>)>>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn rang(c: u8, a: i32, b: i32, k: u32, places: usize) -> usize {
    let n = (c as u64) ^ (a as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (b as u64).wrapping_mul(0xd1b5_4a32_d192_ed03) ^ (k as u64 | (c as u64) << 32).wrapping_mul(0x8cb9_2ba7_2f3d_8dd7);
    (n >> 40) as usize % places
}

/// Les places ou une cle peut etre rangee, a partir de son rang : deux cles de meme rang ne se chassent pas sans fin.
const VOISINES: usize = 8;

/// La place ou ranger une cle de ce rang : une vide, ou chacune son tour.
fn place_libre<T>(v: &[Option<T>], r: usize) -> usize {
    thread_local!(static TOUR: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });
    let n = v.len();
    (0..VOISINES).map(|k| (r + k) % n).find(|k| v[*k].is_none()).unwrap_or_else(|| (r + TOUR.replace(TOUR.get().wrapping_add(1)) % VOISINES) % n)
}

/// Ce que le fil garde dans ses places, a partir de ce rang.
fn voisines<T>(v: &[Option<T>], r: usize) -> impl Iterator<Item = &T> {
    (0..if v.is_empty() { 0 } else { VOISINES }).filter_map(move |k| v[(r + k) % v.len()].as_ref())
}

/// Une reserve bornee (la somme des poids) : quand elle deborde, on jette la moitie la plus ancienne.
struct Reserve<K, V> {
    m: HashMap<K, (V, u64, usize)>,
    max: usize,
    poids: usize,
    heure: u64,
}

impl<K: std::hash::Hash + Eq + Copy, V: Clone> Reserve<K, V> {
    fn new(max: usize) -> Self {
        Reserve { m: HashMap::new(), max, poids: 0, heure: 0 }
    }
    fn prendre(&mut self, k: &K) -> Option<V> {
        self.heure += 1;
        let h = self.heure;
        self.m.get_mut(k).map(|e| {
            e.1 = h;
            e.0.clone()
        })
    }
    fn ranger(&mut self, k: K, v: V, poids: usize) {
        if self.poids + poids > self.max && !self.m.is_empty() {
            let mut h: Vec<u64> = self.m.values().map(|e| e.1).collect();
            let milieu = h.len() / 2;
            let seuil = *h.select_nth_unstable(milieu).1;
            self.m.retain(|_, e| e.1 > seuil);
            self.poids = self.m.values().map(|e| e.2).sum();
        }
        self.heure += 1;
        self.poids += poids;
        if let Some(e) = self.m.insert(k, (v, self.heure, poids)) {
            self.poids -= e.2;
        }
    }
}

/// Un lac de `lacs.bin`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lac {
    /// L'altitude de sa surface et sa profondeur moyenne, en metres.
    pub niveau: f32,
    pub profondeur: f32,
    /// Kilometres carres.
    pub aire: f32,
    /// Son deversoir.
    pub lat: f32,
    pub lon: f32,
    /// 1 lac, 2 retenue, 3 lac dont un barrage regle le niveau.
    pub sorte: u32,
}
/// La taille d'un lac dans `lacs.bin`.
pub const LAC: usize = 24;

/// Ce que BedMachine dit d'un point du Groenland ou de l'Antarctique.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glace {
    /// La roche sous la glace (ou le fond de la mer), et l'epaisseur de glace, en metres.
    pub roche: f64,
    pub epaisseur: f64,
    /// 0 mer, 1 terre sans glace, 2 glace posee, 3 glace flottante, 4 lac Vostok.
    pub masque: u8,
}

/// Une grille polaire de BedMachine : son coin nord-ouest et son pas, en metres.
#[derive(Clone, Copy)]
struct Polaire {
    x0: f64,
    y0: f64,
    pas: f64,
}

/// La projection stereographique polaire sur l'ellipsoide WGS84 (Snyder, 1987) : au sud, le parallele -71 et le meridien
/// 0 ; au nord, le parallele 70 et le meridien -45.
fn polaire(lat: f64, lon: f64) -> (f64, f64) {
    let e = 0.081_819_190_842_622f64;
    let (vrai, meridien) = if lat < 0.0 { (71f64, 0f64) } else { (70.0, -45.0) };
    let t = |p: f64| {
        let s = e * libm::sin(p);
        libm::tan(std::f64::consts::FRAC_PI_4 - p / 2.0) / libm::pow((1.0 - s) / (1.0 + s), e / 2.0)
    };
    let c = vrai.to_radians();
    let es = e * libm::sin(c);
    let m = libm::cos(c) / (1.0 - es * es).sqrt();
    let r = 6_378_137.0 * m * t(lat.abs().to_radians()) / t(c);
    let a = (lon - meridien).to_radians();
    (r * libm::sin(a), if lat < 0.0 { r * libm::cos(a) } else { -r * libm::cos(a) })
}

pub struct Recette {
    /// Son numero dans ce programme : les fils y reconnaissent leurs blocs.
    id: usize,
    racine: PathBuf,
    lacs: OnceLock<Vec<Lac>>,
    /// Les lacs de barrage, du sud au nord.
    retenues: OnceLock<Vec<Lac>>,
    glaces: OnceLock<[Option<Polaire>; 2]>,
    tuiles: Mutex<Reserve<(u8, i32, i32), Option<Arc<Tuile>>>>,
    blocs: Mutex<Reserve<Cle, Bloc>>,
}

/// Les calques : trois en tuiles de 1 degre, puis ceux d'une seule grille.
const CALQUES: [&str; 13] = [
    "relief",
    "eau",
    "couverture",
    "geoide.ept",
    "climat.ept",
    "roches.ept",
    "croute.ept",
    "glace/antarctique-roche.ept",
    "glace/antarctique-epaisseur.ept",
    "glace/antarctique-masque.ept",
    "glace/groenland-roche.ept",
    "glace/groenland-epaisseur.ept",
    "glace/groenland-masque.ept",
];
/// Le premier calque d'une seule grille.
const GEOIDE: u8 = 3;

/// Le nom d'une tuile de 1 degre, par son coin sud-ouest : `N46/E006.ept`.
pub fn nom(lat: i32, lon: i32) -> String {
    let (n, e) = (if lat < 0 { 'S' } else { 'N' }, if lon < 0 { 'W' } else { 'E' });
    format!("{n}{:02}/{e}{:03}.ept", lat.abs(), lon.abs())
}

impl Recette {
    pub fn ouvrir(racine: &Path) -> Recette {
        Recette::ouvrir_avec(racine, MEMOIRE)
    }

    /// Avec tant d'octets de memoire pour les blocs decodes.
    pub fn ouvrir_avec(racine: &Path, memoire: usize) -> Recette {
        static NUMERO: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        Recette {
            id: NUMERO.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            racine: racine.to_path_buf(),
            lacs: OnceLock::new(),
            retenues: OnceLock::new(),
            glaces: OnceLock::new(),
            tuiles: Mutex::new(Reserve::new(TUILES)),
            blocs: Mutex::new(Reserve::new(memoire)),
        }
    }

    fn tuile(&self, c: u8, lat: i32, lon: i32) -> io::Result<Option<Arc<Tuile>>> {
        let r = rang(c, lat, lon, 0, TUILES_A_PORTEE);
        let pris = TUILES_DU_FIL.with_borrow(|v| voisines(v, r).find(|e| e.0 == self.id && e.1 == (c, lat, lon)).map(|e| e.2.clone()));
        if let Some(t) = pris {
            return Ok(t);
        }
        let t = self.tuile_commune(c, lat, lon)?;
        TUILES_DU_FIL.with_borrow_mut(|v| {
            v.resize_with(TUILES_A_PORTEE, || None);
            let k = place_libre(v, r);
            v[k] = Some((self.id, (c, lat, lon), t.clone()));
        });
        Ok(t)
    }

    fn tuile_commune(&self, c: u8, lat: i32, lon: i32) -> io::Result<Option<Arc<Tuile>>> {
        if let Some(t) = self.tuiles.lock().unwrap().prendre(&(c, lat, lon)) {
            return Ok(t);
        }
        let calque = self.racine.join(CALQUES[c as usize]);
        let t = match Tuile::ouvrir(&if c < GEOIDE { calque.join(nom(lat, lon)) } else { calque }) {
            Ok(t) => Some(Arc::new(t)),
            // La couverture n'a pas de tuile au large ; le relief et l'eau en ont partout.
            Err(e) if e.kind() == io::ErrorKind::NotFound && c == 2 => None,
            Err(e) => return Err(io::Error::new(e.kind(), format!("{} {} : {e}", CALQUES[c as usize], nom(lat, lon)))),
        };
        self.tuiles.lock().unwrap().ranger((c, lat, lon), t.clone(), 1);
        Ok(t)
    }

    /// Un point de la grille d'une tuile.
    fn grille<V: Valeur>(&self, c: u8, lat: i32, lon: i32, t: &Tuile, x: usize, y: usize) -> io::Result<V> {
        let (bx, by) = (x / t.bloc, y / t.bloc);
        let cle = (c, lat, lon, (by * t.colonnes() + bx) as u32);
        let i = (y % t.bloc) * t.taille(bx, by).0 + x % t.bloc;
        let lire = |b: &Bloc| b.downcast_ref::<Vec<V>>().expect("un calque n'a qu'une sorte de valeurs")[i];
        let r = rang(c, lat, lon, cle.3, A_PORTEE);
        let ici = BLOCS_DU_FIL.with_borrow(|v| voisines(v, r).find(|e| e.0 == self.id && e.1 == cle).map(|e| lire(&e.2)));
        if let Some(v) = ici {
            return Ok(v);
        }
        let pris = self.blocs.lock().unwrap().prendre(&cle);
        let b = match pris {
            Some(b) => b,
            None => {
                let v = t.bloc::<V>(bx, by)?;
                let poids = v.len() * V::TAILLE;
                let b: Bloc = Arc::new(v);
                self.blocs.lock().unwrap().ranger(cle, b.clone(), poids);
                b
            }
        };
        let v = lire(&b);
        BLOCS_DU_FIL.with_borrow_mut(|f| {
            f.resize_with(A_PORTEE, || None);
            let k = place_libre(f, r);
            f[k] = Some((self.id, cle, b));
        });
        Ok(v)
    }

    /// La tuile de 1 degre qui contient un point, et la place du point dedans, comptee depuis son coin nord-ouest.
    pub(crate) fn place(lat: f64, lon: f64) -> (i32, i32, f64, f64) {
        let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
        // La rangee du haut appartient a la tuile : une latitude entiere est tout en haut de celle d'en dessous.
        let la = ((lat.clamp(-90.0, 90.0)).ceil() as i32 - 1).clamp(-90, 89);
        let lo = (lon.floor() as i32).clamp(-180, 179);
        (la, lo, lon - lo as f64, (la + 1) as f64 - lat)
    }

    /// La hauteur de la surface solide, en metres : entre les quatre points les plus proches.
    pub fn relief(&self, lat: f64, lon: f64) -> io::Result<f64> {
        let (la, lo, x, y) = Self::place(lat, lon);
        let t = self.tuile(0, la, lo)?.unwrap();
        let (gx, gy) = (x * t.largeur as f64, y * t.hauteur as f64);
        let (i, j) = ((gx + 1e-9).floor(), (gy + 1e-9).floor());
        let (fx, fy) = ((gx - i).max(0.0), (gy - j).max(0.0));
        let au = |i: usize, j: usize| -> io::Result<f64> {
            if i < t.largeur && j < t.hauteur {
                return Ok(self.grille::<i16>(0, la, lo, &t, i, j)? as f64 / 2.0);
            }
            if j >= t.hauteur && la == -90 {
                return self.relief(-90.0 + 1.0 / t.hauteur as f64, lon); // le pole lui-meme : la derniere rangee
            }
            // Le bord d'une tuile est a sa voisine, qui n'a pas toujours le meme pas.
            self.relief((la + 1) as f64 - j as f64 / t.hauteur as f64, lo as f64 + i as f64 / t.largeur as f64)
        };
        let (i, j) = (i as usize, j as usize);
        let mut h = 0.0;
        for (di, dj, p) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
            if p > 1e-9 {
                h += p * au(i + di, j + dj)?;
            }
        }
        Ok(h)
    }

    /// La taille de la grille de relief (et d'eau) d'une tuile : largeur, hauteur.
    pub(crate) fn grille_du_relief(&self, la: i32, lo: i32) -> io::Result<(usize, usize)> {
        let t = self.tuile(0, la, lo)?.unwrap();
        Ok((t.largeur, t.hauteur))
    }

    /// Le relief et l'eau d'un point de la grille d'une tuile.
    pub(crate) fn point_de_grille(&self, la: i32, lo: i32, i: usize, j: usize) -> io::Result<(f64, u32)> {
        let (t, e) = (self.tuile(0, la, lo)?.unwrap(), self.tuile(1, la, lo)?.unwrap());
        Ok((self.grille::<i16>(0, la, lo, &t, i, j)? as f64 / 2.0, self.grille(1, la, lo, &e, i * e.largeur / t.largeur, j * e.hauteur / t.hauteur)?))
    }

    /// D'un point a son voisin de l'est, en degres.
    pub(crate) fn pas_est(&self, lat: f64, lon: f64) -> io::Result<f64> {
        let (la, lo, _, _) = Self::place(lat, lon);
        Ok(1.0 / self.grille_du_relief(la, lo)?.0 as f64)
    }

    /// Le point de grille le plus proche (l'eau), ou la case qui contient le point (la couverture).
    fn proche<V: Valeur>(&self, c: u8, lat: f64, lon: f64) -> io::Result<V> {
        let (la, lo, x, y) = Self::place(lat, lon);
        let Some(t) = self.tuile(c, la, lo)? else { return Ok(V::default()) };
        let arrondi = if c == 1 { 0.5 } else { 0.0 };
        let i = ((x * t.largeur as f64 + arrondi) as usize).min(t.largeur - 1);
        let j = ((y * t.hauteur as f64 + arrondi) as usize).min(t.hauteur - 1);
        self.grille(c, la, lo, &t, i, j)
    }

    pub fn eau(&self, lat: f64, lon: f64) -> io::Result<u32> {
        self.proche(1, lat, lon)
    }

    pub fn couverture(&self, lat: f64, lon: f64) -> io::Result<u8> {
        self.proche(2, lat, lon)
    }

    pub fn point(&self, lat: f64, lon: f64) -> io::Result<Point> {
        Ok(Point { relief: self.relief(lat, lon)?, eau: self.eau(lat, lon)?, couverture: self.couverture(lat, lon)? })
    }

    /// Un point d'un calque d'une seule grille.
    fn seule<V: Valeur>(&self, c: u8, x: usize, y: usize) -> io::Result<V> {
        let t = self.tuile(c, 0, 0)?.unwrap();
        self.grille(c, 0, 0, &t, x.min(t.largeur - 1), y.min(t.hauteur - 1))
    }

    /// La hauteur du niveau de la mer au-dessus de l'ellipsoide WGS84 (EGM2008), en metres.
    pub fn geoide(&self, lat: f64, lon: f64) -> io::Result<f64> {
        let (x, y) = (lon.rem_euclid(360.0) * 24.0, (90.0 - lat.clamp(-90.0, 90.0)) * 24.0);
        let (i, j) = (x.floor(), y.floor().min(4319.0));
        let (fx, fy) = (x - i, y - j);
        let (i, j) = (i as usize, j as usize);
        let au = |i: usize, j: usize| -> io::Result<f64> {
            Ok((self.seule::<i16>(GEOIDE, i % 8640, j)? as f64 + 32_768.0) * 0.003 - 108.0)
        };
        Ok((au(i, j)? * (1.0 - fx) + au(i + 1, j)? * fx) * (1.0 - fy) + (au(i, j + 1)? * (1.0 - fx) + au(i + 1, j + 1)? * fx) * fy)
    }

    /// La place d'un point dans une grille mondiale de `n` cases par degre, qui part de 180 deg O et 90 deg N.
    fn case(lat: f64, lon: f64, n: f64) -> (usize, usize) {
        let lon = (lon + 180.0).rem_euclid(360.0);
        ((lon * n) as usize, ((90.0 - lat.clamp(-90.0, 90.0)) * n) as usize)
    }
    /// La classe de Koppen-Geiger, de 1 (foret tropicale) a 30 (glace) ; 0 en mer.
    pub fn climat(&self, lat: f64, lon: f64) -> io::Result<u8> {
        let (x, y) = Self::case(lat, lon, 120.0);
        self.seule(4, x, y)
    }
    /// La classe de roche GLiM, de 1 a 16 ; 0 en mer.
    pub fn roche(&self, lat: f64, lon: f64) -> io::Result<u8> {
        let (x, y) = Self::case(lat, lon, 2.0);
        self.seule(5, x, y)
    }
    /// Les neuf limites de la croute, de la surface au manteau, en metres au-dessus de la mer.
    pub fn croute(&self, lat: f64, lon: f64) -> io::Result<[f64; 9]> {
        let (x, y) = Self::case(lat, lon, 1.0);
        let mut r = [0.0; 9];
        for (c, v) in r.iter_mut().enumerate() {
            *v = self.seule::<i16>(6, x, c * 180 + y.min(179))? as f64 * 10.0;
        }
        Ok(r)
    }

    /// La glace d'un point, s'il est dans une grille de BedMachine.
    pub fn glace(&self, lat: f64, lon: f64) -> io::Result<Option<Glace>> {
        if lat.abs() < 58.0 {
            return Ok(None);
        }
        let g = self.glaces.get_or_init(|| {
            ["antarctique", "groenland"].map(|n| {
                let s = std::fs::read_to_string(self.racine.join("glace").join(format!("{n}.txt"))).ok()?;
                let v: Vec<f64> = s.split_whitespace().filter_map(|m| m.parse().ok()).collect();
                (v.len() == 3).then(|| Polaire { x0: v[0], y0: v[1], pas: v[2] })
            })
        });
        let (k, c) = if lat < 0.0 { (0, 7) } else { (1, 10) };
        let p = g[k].ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "grille de BedMachine absente"))?;
        let (x, y) = polaire(lat, lon);
        let (x, y) = ((x - p.x0) / p.pas, (p.y0 - y) / p.pas);
        let t = self.tuile(c, 0, 0)?.unwrap();
        if x < 0.0 || y < 0.0 || x >= (t.largeur - 1) as f64 || y >= (t.hauteur - 1) as f64 {
            return Ok(None);
        }
        let (i, j) = (x as usize, y as usize);
        let (fx, fy) = (x - i as f64, y - j as f64);
        // Entre quatre points ; un point sans donnee ne compte pas.
        let entre = |c: u8| -> io::Result<Option<f64>> {
            let (mut s, mut n) = (0.0, 0.0);
            for (a, b, w) in [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)] {
                let v = self.seule::<i16>(c, i + a, j + b)?;
                if v != i16::MIN {
                    s += w * v as f64 / 2.0;
                    n += w;
                }
            }
            Ok((n > 0.0).then(|| s / n))
        };
        let (Some(roche), Some(epaisseur)) = (entre(c)?, entre(c + 1)?) else { return Ok(None) };
        let masque = self.seule(c + 2, (x + 0.5) as usize, (y + 0.5) as usize)?;
        Ok(Some(Glace { roche, epaisseur, masque }))
    }

    /// Le lac d'une valeur d'eau (`eau` au-dessus de 1).
    pub fn lac(&self, eau: u32) -> io::Result<Option<Lac>> {
        if self.lacs.get().is_none() {
            let b = std::fs::read(self.racine.join("lacs.bin"))?;
            let f = |c: &[u8], k: usize| f32::from_le_bytes(c[k * 4..k * 4 + 4].try_into().unwrap());
            let v = b
                .chunks_exact(LAC)
                .map(|c| Lac { niveau: f(c, 0), profondeur: f(c, 1), aire: f(c, 2), lat: f(c, 3), lon: f(c, 4), sorte: c[20] as u32 })
                .collect();
            let _ = self.lacs.set(v);
        }
        Ok(eau.checked_sub(2).and_then(|k| self.lacs.get().unwrap().get(k as usize)).copied())
    }

    /// Le niveau de la retenue dont le barrage est a moins de `metres` d'ici, s'il y en a une.
    pub fn retenue(&self, lat: f64, lon: f64, metres: f64) -> io::Result<Option<f64>> {
        self.lac(2)?;
        let v = self.retenues.get_or_init(|| {
            let mut v: Vec<Lac> = self.lacs.get().unwrap().iter().filter(|l| l.sorte >= 2).copied().collect();
            v.sort_by(|a, b| a.lat.total_cmp(&b.lat).then(a.lon.total_cmp(&b.lon)));
            v
        });
        let m = metres / 111_195.0;
        let cos = libm::cos(lat.to_radians()).max(0.02);
        let i = v.partition_point(|l| (l.lat as f64) < lat - m);
        Ok(v[i..]
            .iter()
            .take_while(|l| l.lat as f64 <= lat + m)
            .find(|l| {
                let (y, x) = (l.lat as f64 - lat, (l.lon as f64 - lon) * cos);
                x * x + y * y < m * m
            })
            .map(|l| l.niveau as f64))
    }

    /// L'altitude de la surface de l'eau, s'il y en a.
    pub fn niveau(&self, lat: f64, lon: f64) -> io::Result<Option<f64>> {
        Ok(match self.eau(lat, lon)? {
            0 => None,
            1 => Some(0.0),
            e => self.lac(e)?.map(|l| l.niveau as f64),
        })
    }
}

#[cfg(test)]
mod essais {
    use super::polaire;
    #[test]
    fn la_projection_polaire_tombe_sur_les_valeurs_connues() {
        // EPSG:3031 et EPSG:3413, sur leur parallele de reference et leur meridien : le rayon d'un parallele a l'echelle 1.
        let (x, y) = polaire(-71.0, 0.0);
        assert!(x.abs() < 1e-6 && (y - 2_082_760.109).abs() < 1.0, "{x} {y}");
        let (x, y) = polaire(-71.0, 90.0);
        assert!((x - 2_082_760.109).abs() < 1.0 && y.abs() < 1e-6, "{x} {y}");
        let (x, y) = polaire(70.0, -45.0);
        assert!(x.abs() < 1e-6 && (y + 2_187_927.9).abs() < 2.0, "{x} {y}");
        assert!(polaire(-90.0, 12.0).0.abs() < 1e-6);
    }
}
