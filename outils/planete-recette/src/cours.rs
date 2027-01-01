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
    /// Il traverse un barrage : pas de riviere ici depuis les regles 6.
    pub barree: bool,
    /// Les satellites en voient l'eau, d'un bord a l'autre : c'est elle qui fait ses rives, pas sa largeur calculee.
    pub vu: bool,
    /// L'altitude de l'eau a chaque bout depuis les regles 6 (voir `Cours::profil`), et si elle est mesuree.
    pub juste: (f64, f64),
    pub mesure: bool,
    /// Il passe loin sous le sol, d'apres `eau` puis d'apres `juste` : on ne le creuse pas.
    pub enfoui: (bool, bool),
}

/// D'ou vient le niveau d'une riviere : du calcul, d'un bout a l'autre de sa ligne ; ou des mesures faites tout le long d'elle
/// (`Cours::profil`), et l'on est alors dans son lit, ou a cote.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Niveau {
    Calcule,
    Mesure,
    Ici,
}

/// Une riviere descend d'un point a l'autre de sa ligne ; plus haut que cela, en metres, c'est une chute.
pub const CHUTE: f64 = 6.0;

impl Troncon {
    pub fn chute(&self) -> bool {
        (self.eau.0 - self.eau.1).abs() > CHUTE
    }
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

/// Ce que pese, dans la mesure d'une riviere, le niveau d'un lac ou celui d'un confluent, contre un de ses points.
const LOURD: f64 = 60.0;
/// A partir de ce debit, les satellites voient l'eau d'une riviere.
const VISIBLE: u32 = 8_000;

type Table<K, V> = Mutex<HashMap<K, Arc<V>>>;

pub struct Cours {
    racine: PathBuf,
    degres: Table<(i32, i32), Vec<Lit>>,
    traces: Table<u32, Vec<Point>>,
    profils: Table<u32, Option<Vec<f64>>>,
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
        Cours { racine, degres: Default::default(), traces: Default::default(), profils: Default::default(), seaux: Default::default(), larges: Default::default() }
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

    /// Le niveau de l'eau qu'on voit autour d'un point, a `rayon` points du relief a la ronde, et ce qu'il pese : celui d'un lac ; sinon une
    /// des valeurs basses de son relief, sans les ponts ni les arbres qui la couvrent.
    fn mesure(r: &Recette, lat: f64, lon: f64, rayon: i32) -> io::Result<Option<(f64, f64)>> {
        match r.eau(lat, lon)? {
            0 => {}
            1 => return Ok(Some((0.0, LOURD))),
            e => if let Some(l) = r.lac(e)? {
                return Ok(Some((l.niveau as f64, LOURD)));
            },
        }
        let pas = 1.0 / 3600.0;
        let cos = libm::cos(lat.to_radians()).max(0.02);
        let ici = r.relief(lat, lon)?;
        let mut v = Vec::new();
        for y in -rayon..=rayon {
            for x in -rayon..=rayon {
                let (a, b) = ((lat + y as f64 * pas).clamp(-90.0, 90.0), lon + x as f64 * pas / cos);
                if r.couverture(a, b)? == 80 && r.eau(a, b)? == 0 {
                    v.push(r.relief(a, b)?);
                }
            }
        }
        v.retain(|h| (h - ici).abs() <= 12.0);
        v.sort_by(f64::total_cmp);
        Ok((v.len() >= 3).then(|| (v[v.len() * 3 / 10], 1.0)))
    }

    /// Le long d'une riviere que voient les satellites, le niveau de son eau en chaque point : mesure sur le relief, puis remis dans le
    /// bon sens. Le relief tremble de quelques metres ; l'eau, elle, ne remonte jamais, et sort d'un lac a son niveau. None : on ne la
    /// voit pas assez.
    fn profil(&self, r: &Recette, l: &Lit, pts: &[Point]) -> io::Result<Arc<Option<Vec<f64>>>> {
        if let Some(v) = pris(&self.profils, &l.id) {
            return Ok(v);
        }
        let n = pts.len();
        let mut vus: Vec<(usize, f64, f64)> = Vec::new();
        if l.debit > VISIBLE && n >= 2 {
            for k in (0..n).step_by(2).chain([n - 1]) {
                // (Un confluent se mesure de plus loin : les rivieres qui s'y joignent y lisent toutes le meme niveau.)
                let bout = k == 0 || k == n - 1;
                if let Some((h, p)) = Self::mesure(r, pts[k].lat, pts[k].lon, if bout { 5 } else { 2 })? {
                    if vus.last().is_none_or(|v| v.0 < k) {
                        vus.push((k, h, if bout { LOURD } else { p }));
                    }
                }
            }
        }
        let v = Arc::new((vus.len() * 5 >= n && vus.len() >= 3).then(|| redresser(&vus, n)));
        garder(&self.profils, l.id, v.clone(), 4000);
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
            let profil = self.profil(r, l, &pts)?;
            let (large, profond) = (l.demi_largeur(), l.profondeur());
            let (my, mx) = ((large + BERGE) / DEGRE, (large + BERGE) / DEGRE / cos);
            for (k, w) in pts.windows(2).enumerate() {
                let x = [tour(w[0].lon - bas.1), tour(w[1].lon - bas.1)];
                if w[0].lat.max(w[1].lat) + my < bas.0 || w[0].lat.min(w[1].lat) - my > bas.0 + cote || x[0].max(x[1]) + mx < 0.0 || x[0].min(x[1]) - mx > cote {
                    continue;
                }
                // Une riviere que les donnees font passer loin sous le sol (une erreur du relief en amont) y reste cachee.
                let m = ((w[0].lat + w[1].lat) / 2.0, (w[0].lon + w[1].lon) / 2.0);
                let relief = r.relief(m.0, m.1)?;
                let juste = profil.as_ref().as_ref().map_or((w[0].eau, w[1].eau), |p| (p[k], p[k + 1]));
                let eau = (juste.0 + juste.1) / 2.0;
                let enfoui = (relief - (w[0].eau + w[1].eau) / 2.0 > enfouie(l.debit), relief - eau > enfouie(l.debit));
                if enfoui.0 && enfoui.1 {
                    continue;
                }
                let barree = ((juste.0 - juste.1).abs() > CHUTE || relief - eau > 8.0) && Self::barrage(r, m, cos, eau)?;
                v.push(Troncon { a: (w[0].lat, w[0].lon), b: (w[1].lat, w[1].lon), eau: (w[0].eau, w[1].eau), large, profond, debit: l.debit, barree, vu: false, juste, mesure: profil.is_some(), enfoui });
            }
            Ok(())
        })?;
        let v = Arc::new(v);
        garder(&self.seaux, k, v.clone(), 4000);
        Ok(v)
    }

    /// Un barrage est-il tout pres : la retenue elle-meme, plus haute que cette eau, ou la place que la liste lui donne ?
    fn barrage(r: &Recette, (lat, lon): (f64, f64), cos: f64, eau: f64) -> io::Result<bool> {
        for metres in [60.0, 130.0, 260.0, 400.0] {
            for (x, y) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)] {
                let e = r.eau((lat + y * metres / DEGRE).clamp(-90.0, 90.0), lon + x * metres / DEGRE / cos)?;
                if e > 1 && r.lac(e)?.is_some_and(|l| l.sorte >= 2 && l.niveau as f64 > eau + 3.0) {
                    return Ok(true);
                }
            }
        }
        Ok(r.retenue(lat, lon, 400.0)?.is_some())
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

    /// Une eau vue par les satellites en ce point : le niveau et la profondeur de la riviere a qui elle est, et ce que vaut ce niveau.
    /// `juste` (regles 6) : celle dont le niveau va le mieux avec le relief, et qu'un satellite peut voir ; sinon, la plus proche.
    pub fn riviere(&self, r: &Recette, lat: f64, lon: f64, relief: f64, fin: bool, juste: bool) -> io::Result<Option<(f64, f64, Niveau)>> {
        let cos = libm::cos(lat.to_radians()).max(0.02);
        if fin {
            let k = ((lat * SEAUX).floor() as i32, (lon * SEAUX).floor() as i32);
            let mut mieux = (f64::MAX, 0.0, 0.0, Niveau::Calcule);
            for a in k.0 - 1..=k.0 + 1 {
                for b in k.1 - 1..=k.1 + 1 {
                    for t in self.seau(r, (a, b))?.iter() {
                        let (d, u) = au_segment(lat, lon, cos, t.a, t.b);
                        // Une chute n'a d'eau qu'en haut et en bas : ses voisines le disent.
                        if if juste { t.barree || t.enfoui.1 || (t.juste.0 - t.juste.1).abs() > CHUTE } else { t.enfoui.0 } {
                            continue;
                        }
                        let e = if juste { t.juste } else { t.eau };
                        let niveau = match juste && t.mesure {
                            true if d < t.large.max(30.0) + 30.0 => Niveau::Ici,
                            true => Niveau::Mesure,
                            false => Niveau::Calcule,
                        };
                        let (d, eau) = (d / portee(t.debit), e.0 + (e.1 - e.0) * u);
                        let note = match niveau {
                            // Dans son lit, c'est elle.
                            Niveau::Ici => d - 1.0,
                            _ if juste => d + (eau - relief).abs() / 4.0 + if t.large < 4.0 { 0.5 } else { 0.0 },
                            _ => d,
                        };
                        if d < 1.0 && note < mieux.0 {
                            mieux = (note, eau, t.profond, niveau);
                        }
                    }
                }
            }
            if mieux.0 < f64::MAX {
                return Ok(Some((mieux.1, mieux.2, mieux.3)));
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
                    mieux = (d, Some((relief.clamp(l.bas, l.haut), l.profond, Niveau::Calcule)));
                }
            }
        }
        Ok(mieux.1)
    }
}

/// Le niveau d'une riviere en chacun de ses `n` points, d'apres les mesures `(point, niveau, poids)` : le plus proche d'elles qui ne remonte
/// jamais. Entre deux chutes, il descend en douceur.
fn redresser(vus: &[(usize, f64, f64)], n: usize) -> Vec<f64> {
    // Des mesures voisines qui remontent se fondent en une seule, a leur moyenne.
    let mut blocs: Vec<(f64, f64, usize)> = Vec::new();
    for &(_, h, p) in vus {
        let mut b = (h * p, p, 1);
        while let Some(a) = blocs.pop_if(|a| a.0 / a.1 < b.0 / b.1) {
            b = (a.0 + b.0, a.1 + b.1, a.2 + b.2);
        }
        blocs.push(b);
    }
    let droits: Vec<f64> = blocs.iter().flat_map(|b| std::iter::repeat_n(b.0 / b.1, b.2)).collect();
    // D'une mesure a l'autre, tout droit.
    let mut v = vec![0.0; n];
    let mut k = 0;
    for (i, h) in v.iter_mut().enumerate() {
        while k + 1 < vus.len() && vus[k + 1].0 <= i {
            k += 1;
        }
        let (a, b) = (vus[k].0, vus.get(k + 1).map_or(usize::MAX, |b| b.0));
        *h = if i <= a || b == usize::MAX { droits[k] } else { droits[k] + (droits[k + 1] - droits[k]) * (i - a) as f64 / (b - a) as f64 };
    }
    for _ in 0..3 {
        let avant = v.clone();
        for i in 0..n {
            // (Sans passer une chute.)
            let (mut a, mut b) = (i, i);
            while a > 0 && i - a < 4 && avant[a - 1] - avant[a] < CHUTE / 2.0 {
                a -= 1;
            }
            while b + 1 < n && b - i < 4 && avant[b] - avant[b + 1] < CHUTE / 2.0 {
                b += 1;
            }
            let m = (i - a).min(b - i);
            v[i] = avant[i - m..=i + m].iter().sum::<f64>() / (2 * m + 1) as f64;
        }
    }
    // Un lac reste a son niveau d'un bord a l'autre.
    for (k, &(i, h, p)) in vus.iter().enumerate() {
        if p == LOURD && (h - droits[k]).abs() < 0.5 {
            v[i] = h;
        }
    }
    for i in 1..n {
        v[i] = v[i].min(v[i - 1]);
    }
    v
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Une riviere qui sort d'un lac : le relief tremble, son niveau descend toujours, et part de celui du lac.
    #[test]
    fn une_riviere_ne_remonte_jamais() {
        let releve = [402.5, 402.5, 405.0, 404.0, 405.0, 406.0, 403.0, 402.0, 404.0, 403.0, 399.0, 396.0, 400.0, 401.0, 402.0, 400.0, 398.0, 399.0, 397.0, 398.0];
        let vus: Vec<(usize, f64, f64)> = releve.iter().enumerate().map(|(k, h)| (k * 2, *h, if k < 2 { LOURD } else { 1.0 })).collect();
        let v = redresser(&vus, 41);
        println!("{:?}", v.iter().map(|h| (h * 10.0).round() / 10.0).collect::<Vec<_>>());
        assert!(v.windows(2).all(|w| w[1] <= w[0]), "elle remonte");
        assert!((v[0] - 402.5).abs() < 0.3 && v[40] < 400.0 && v[40] > 396.0);
        // Une vraie chute reste une chute : vingt metres d'un point au suivant.
        let vus: Vec<(usize, f64, f64)> = (0..20).map(|k| (k, if k < 10 { 380.0 } else { 358.0 }, 1.0)).collect();
        let v = redresser(&vus, 20);
        assert_eq!((v[9], v[10]), (380.0, 358.0));
    }
}
