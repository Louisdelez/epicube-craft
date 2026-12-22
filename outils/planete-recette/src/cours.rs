//! Les rivieres autour d'un point (lot V4 du plan Terre) : les lits calcules d'avance (`lits`), traces a la demande au
//! fond de leur vallee, et gardes par petits carres d'une minute d'arc.

use crate::lecture::{nom, Recette};
use crate::lits::{self, Lit, Point};
use crate::terrain::DEGRE;
use std::collections::HashMap;
use std::hash::Hash;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Un bout de riviere tout droit, d'une trentaine de metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Troncon {
    /// Latitude et longitude des deux bouts, et l'altitude de l'eau a chacun.
    pub a: (f64, f64),
    pub b: (f64, f64),
    pub eau: (f64, f64),
    /// La demi-largeur et la profondeur, en metres ; le debit, en litres par seconde.
    pub large: f64,
    pub profond: f64,
    pub debit: u32,
}

/// Une riviere assez grosse pour que les satellites en voient l'eau : sa ligne, ses altitudes, et jusqu'ou l'eau est a elle.
#[derive(Debug)]
struct Large {
    ligne: Vec<(f64, f64)>,
    haut: f64,
    bas: f64,
    portee: f64,
    profond: f64,
}

/// Au-dela du bord de l'eau, jusqu'ou la berge est taillee.
pub const BERGE: f64 = 60.0;
/// Plus bas que cela sous le sol, en metres, on ne creuse pas jusqu'a l'eau ; au fond d'une gorge etroite, que le relief
/// a comblee, une grande riviere peut etre bien plus bas.
fn enfouie(debit: u32) -> f64 {
    if debit >= 60_000 { 130.0 } else { 14.0 }
}
/// Les petits carres par degre, et ceux des grandes rivieres.
const SEAUX: f64 = 60.0;
const CARREAUX: f64 = 10.0;
/// A partir de ce debit (litres par seconde), une riviere peut etre bien plus large que son lit.
const GROSSE: u32 = 50_000;

type Table<K, V> = Mutex<HashMap<K, Arc<V>>>;

pub struct Cours {
    racine: PathBuf,
    degres: Table<(i32, i32), Vec<Lit>>,
    traces: Table<u32, Vec<Point>>,
    seaux: Table<(i32, i32), Vec<Troncon>>,
    larges: Table<(i32, i32), Vec<Large>>,
}

/// Jusqu'ou l'eau vue par les satellites appartient a une riviere de ce debit, en metres.
fn portee(debit: u32) -> f64 {
    150.0 + 60.0 * (debit as f64 / 1000.0).sqrt()
}

/// Range dans une table bornee : pleine, une moitie s'en va.
fn garder<K: Eq + Hash, V>(t: &Table<K, V>, k: K, v: Arc<V>, bornes: usize) {
    let mut t = t.lock().unwrap_or_else(|e| e.into_inner());
    if t.len() >= bornes {
        let mut un = false;
        t.retain(|_, _| {
            un = !un;
            un
        });
    }
    t.insert(k, v);
}
fn pris<K: Eq + Hash, V>(t: &Table<K, V>, k: &K) -> Option<Arc<V>> {
    t.lock().unwrap_or_else(|e| e.into_inner()).get(k).cloned()
}

/// L'ecart de deux longitudes, par le plus court.
fn tour(d: f64) -> f64 {
    (d + 540.0).rem_euclid(360.0) - 180.0
}

/// La distance d'un point a un segment, en metres, et la place du plus pres sur le segment (de 0 a 1).
pub fn au_segment(lat: f64, lon: f64, cos: f64, a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
    let m = |p: (f64, f64)| (tour(p.1 - lon) * DEGRE * cos, (p.0 - lat) * DEGRE);
    let (p, q) = (m(a), m(b));
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let n = dx * dx + dy * dy;
    let t = if n > 1e-9 { (-(p.0 * dx + p.1 * dy) / n).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (p.0 + dx * t, p.1 + dy * t);
    ((x * x + y * y).sqrt(), t)
}

impl Cours {
    /// Les lits sont a cote de la recette (`lits/v1`), ou la ou le dit `EPICUBE_LITS`. Sans eux, pas de riviere.
    pub fn ouvrir(recette: &Path) -> Cours {
        let racine = std::env::var_os("EPICUBE_LITS").map(PathBuf::from).unwrap_or_else(|| recette.join("../../lits/v1"));
        Cours { racine, degres: Default::default(), traces: Default::default(), seaux: Default::default(), larges: Default::default() }
    }

    fn degre(&self, la: i32, lo: i32) -> io::Result<Arc<Vec<Lit>>> {
        let k = (la, (lo + 180).rem_euclid(360) - 180);
        if let Some(v) = pris(&self.degres, &k) {
            return Ok(v);
        }
        let v = match lits::lire(&self.racine.join(nom(k.0, k.1).replace(".ept", ".epl"))) {
            Ok(v) => v,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e),
        };
        let v = Arc::new(v);
        garder(&self.degres, k, v.clone(), 300);
        Ok(v)
    }

    /// Les lits dont une boite, elargie de `marge` (en metres, selon le lit), touche un carre.
    fn pres(&self, bas: (f64, f64), cote: f64, loin: f64, marge: impl Fn(&Lit) -> Option<f64>, mut f: impl FnMut(&Lit) -> io::Result<()>) -> io::Result<()> {
        let cos = libm::cos((bas.0 + cote / 2.0).to_radians()).max(0.02);
        let (my, mx) = (loin / DEGRE, loin / DEGRE / cos);
        let mut vus = std::collections::HashSet::new();
        for la in ((bas.0 - my).floor() as i32).max(-90)..=((bas.0 + cote + my).floor() as i32).min(89) {
            for lo in (bas.1 - mx).floor() as i32..=(bas.1 + cote + mx).floor() as i32 {
                for l in self.degre(la, lo)?.iter() {
                    let Some(m) = marge(l) else { continue };
                    let (my, mx) = (m / DEGRE, m / DEGRE / cos);
                    let (mut n, mut s, mut e, mut o) = (f64::MIN, f64::MAX, f64::MIN, f64::MAX);
                    for p in l.guide.iter().chain([&l.de, &l.a]) {
                        let (x, y) = (tour(p.0 as f64 * 1e-6 - bas.1), p.1 as f64 * 1e-6);
                        (n, s, e, o) = (n.max(y), s.min(y), e.max(x), o.min(x));
                    }
                    if n + my >= bas.0 && s - my <= bas.0 + cote && e + mx >= 0.0 && o - mx <= cote && vus.insert(l.id) {
                        f(l)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn trace(&self, r: &Recette, l: &Lit) -> io::Result<Arc<Vec<Point>>> {
        if let Some(v) = pris(&self.traces, &l.id) {
            return Ok(v);
        }
        let v = Arc::new(lits::tracer(r, l)?);
        garder(&self.traces, l.id, v.clone(), 4000);
        Ok(v)
    }

    /// Les troncons d'un petit carre et de ses bords.
    fn seau(&self, r: &Recette, k: (i32, i32)) -> io::Result<Arc<Vec<Troncon>>> {
        let k = (k.0, (k.1 + 10_800).rem_euclid(21_600) - 10_800);
        if let Some(v) = pris(&self.seaux, &k) {
            return Ok(v);
        }
        let (bas, cote) = ((k.0 as f64 / SEAUX, k.1 as f64 / SEAUX), 1.0 / SEAUX);
        let cos = libm::cos((bas.0 + cote / 2.0).to_radians()).max(0.02);
        let mut v = Vec::new();
        // La plus large (l'Amazone) deborde d'un kilometre et demi.
        self.pres(bas, cote, 4600.0, |l| Some(l.couloir() + 60.0 + BERGE + l.demi_largeur()), |l| {
            let pts = self.trace(r, l)?;
            let (large, profond) = (l.demi_largeur(), l.profondeur());
            let (my, mx) = ((large + BERGE) / DEGRE, (large + BERGE) / DEGRE / cos);
            for w in pts.windows(2) {
                let x = [tour(w[0].lon - bas.1), tour(w[1].lon - bas.1)];
                if w[0].lat.max(w[1].lat) + my < bas.0 || w[0].lat.min(w[1].lat) - my > bas.0 + cote || x[0].max(x[1]) + mx < 0.0 || x[0].min(x[1]) - mx > cote {
                    continue;
                }
                // Une riviere que les donnees font passer loin sous le sol (une erreur du relief en amont) y reste cachee.
                let eau = (w[0].eau + w[1].eau) / 2.0;
                if r.relief((w[0].lat + w[1].lat) / 2.0, (w[0].lon + w[1].lon) / 2.0)? - eau > enfouie(l.debit) {
                    continue;
                }
                v.push(Troncon { a: (w[0].lat, w[0].lon), b: (w[1].lat, w[1].lon), eau: (w[0].eau, w[1].eau), large, profond, debit: l.debit });
            }
            Ok(())
        })?;
        let v = Arc::new(v);
        garder(&self.seaux, k, v.clone(), 4000);
        Ok(v)
    }

    /// Les troncons dont l'eau ou la berge touche le disque de ce rayon.
    pub fn autour(&self, r: &Recette, lat: f64, lon: f64, rayon: f64) -> io::Result<Vec<Troncon>> {
        let cos = libm::cos(lat.to_radians()).max(0.02);
        // Le carre contient deja ses bords ; un disque a cheval sur deux carres demande les deux.
        let (my, mx) = (rayon / DEGRE, rayon / DEGRE / cos);
        let mut o: Vec<Troncon> = Vec::new();
        for a in ((lat - my) * SEAUX).floor() as i32..=((lat + my) * SEAUX).floor() as i32 {
            for b in ((lon - mx) * SEAUX).floor() as i32..=((lon + mx) * SEAUX).floor() as i32 {
                for t in self.seau(r, (a, b))?.iter() {
                    if au_segment(lat, lon, cos, t.a, t.b).0 < t.large + BERGE + rayon && !o.contains(t) {
                        o.push(*t);
                    }
                }
            }
        }
        Ok(o)
    }

    /// Une eau vue par les satellites en ce point : le niveau et la profondeur de la riviere a qui elle est.
    pub fn riviere(&self, r: &Recette, lat: f64, lon: f64, relief: f64, fin: bool) -> io::Result<Option<(f64, f64)>> {
        let cos = libm::cos(lat.to_radians()).max(0.02);
        if fin {
            let k = ((lat * SEAUX).floor() as i32, (lon * SEAUX).floor() as i32);
            let mut mieux = (1.0, 0.0, 0.0);
            for a in k.0 - 1..=k.0 + 1 {
                for b in k.1 - 1..=k.1 + 1 {
                    for t in self.seau(r, (a, b))?.iter() {
                        let (d, u) = au_segment(lat, lon, cos, t.a, t.b);
                        let d = d / portee(t.debit);
                        if d < mieux.0 {
                            mieux = (d, t.eau.0 + (t.eau.1 - t.eau.0) * u, t.profond);
                        }
                    }
                }
            }
            if mieux.0 < 1.0 {
                return Ok(Some((mieux.1, mieux.2)));
            }
        }
        // Une tres large riviere, dont la ligne passe plus loin : a la hauteur que le relief donne a son eau.
        let k = ((lat * CARREAUX).floor() as i32, (lon * CARREAUX).floor() as i32);
        let v = match pris(&self.larges, &k) {
            Some(v) => v,
            None => {
                let mut v = Vec::new();
                self.pres((k.0 as f64 / CARREAUX, k.1 as f64 / CARREAUX), 1.0 / CARREAUX, 28_000.0, |l| (l.debit > GROSSE).then(|| portee(l.debit).min(28_000.0)), |l| {
                    let ligne = l.guide.iter().map(|p| (p.1 as f64 * 1e-6, p.0 as f64 * 1e-6)).collect();
                    v.push(Large { ligne, haut: l.haut as f64 / 10.0, bas: l.bas as f64 / 10.0, portee: portee(l.debit).min(28_000.0), profond: l.profondeur() });
                    Ok(())
                })?;
                let v = Arc::new(v);
                garder(&self.larges, k, v.clone(), 4000);
                v
            }
        };
        let mut mieux = (1.0, None);
        for l in v.iter() {
            for w in l.ligne.windows(2) {
                let d = au_segment(lat, lon, cos, w[0], w[1]).0 / l.portee;
                if d < mieux.0 {
                    mieux = (d, Some((relief.clamp(l.bas, l.haut), l.profond)));
                }
            }
        }
        Ok(mieux.1)
    }
}
