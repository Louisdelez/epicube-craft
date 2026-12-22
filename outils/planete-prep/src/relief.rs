// planete-prep relief [sud nord ouest est] : le relief fusionne et l'eau (lots D4, D6 et la grille de D8), en tuiles de
// 1 degre. Sans region, toute la planete. Une tuile deja ecrite est gardee : coupe, le programme reprend.
//
//   relief   la surface solide, en demi-metres (`i16`) : terre, fond de la mer, fond du lac, dessus de la glace
//   eau      0 rien, 1 la mer, sinon le numero HydroLAKES plus un (`u32`)
//
// Au nord de 60 deg S, les terres viennent de GEDTM30 ; au sud, de Copernicus. GEDTM30 borde les cotes d'une bande a zero
// exactement, qui comble les fjords : la mer est ce qu'il laisse vide ou a zero et ou WorldCover (calque `couverture`, a
// convertir avant) voit de l'eau. Une terre qu'il n'a pas prend le contour de WorldCover et la hauteur de Copernicus, si
// sa tuile est dans le brut, sinon de GEBCO.

use crate::analyse::{niveaux, redresser};
use crate::distance::proches;
use crate::gebco::Gebco;
use crate::lacs::{Fenetre, Lacs};
use crate::sonde::GEDTM30;
use crate::tiff::{reels, Tiff};
use crate::Dossiers;
use planete_recette as recette;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Les points d'une tuile de haut en bas : un par seconde d'arc (environ 31 m).
const N: usize = 3600;
/// Une tuile de pleine mer : GEBCO a tous ses points, et le milieu entre eux.
const MER: usize = 480;
const BLOC: usize = 240;
const METRES: f32 = 30.92;
/// Les raccords, en metres : le fond de la mer rejoint la cote, une rive rejoint le niveau de son lac.
const RACCORD_MER: f32 = 900.0;
const RACCORD_LAC: f32 = 2000.0;
/// Les points de terre qui touchent l'eau.
const BORD: f32 = 45.0;
/// Jusqu'ou la mer remonte dans un estuaire que GEDTM30 donne pour de la terre basse, en points (moins que la marge).
const REMONTEE: usize = 60;
/// Les lacs dont GEBCO connait le fond.
const GRAND_LAC: f32 = 2000.0;
/// Les premieres tuiles du sud, prises dans Copernicus.
const SUD: i32 = -60;
const OUVRIERS: usize = 8;

/// Le pas en longitude, en secondes d'arc : celui de Copernicus vers les poles, ou un degre de longitude est court.
pub fn pas_lon(lat: i32) -> usize {
    match if lat < 0 { -lat - 1 } else { lat } {
        0..=59 => 1,
        60..=69 => 2,
        70..=79 => 3,
        80..=84 => 5,
        _ => 10,
    }
}

/// Le temps passe dans chaque phase, tous ouvriers ensemble, en millisecondes.
static TEMPS: [AtomicUsize; 6] = [const { AtomicUsize::new(0) }; 6];
const PHASES: [&str; 6] = ["lecture", "lacs peints", "cotes", "raccord mer", "raccord lacs", "ecriture"];

struct Chrono(std::time::Instant);

impl Chrono {
    fn new() -> Chrono {
        Chrono(std::time::Instant::now())
    }
    fn phase(&mut self, k: usize) {
        TEMPS[k].fetch_add(self.0.elapsed().as_millis() as usize, Ordering::Relaxed);
        self.0 = std::time::Instant::now();
    }
}

fn doux(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

type Decodee = Arc<OnceLock<Vec<f32>>>;

/// GEDTM30, lu par bandes : un fil lit le disque dans l'ordre, les autres decodent.
struct Terres {
    t: Tiff,
    brutes: Mutex<HashMap<(usize, usize), Arc<Vec<u8>>>>,
    decodees: Mutex<(HashMap<(usize, usize), (Decodee, u64)>, u64)>,
}

impl Terres {
    fn vide(&self, c: (usize, usize)) -> bool {
        self.t.images[0].place(c.0, c.1).1 == 21_607
    }
    /// Les tuiles du fichier qu'il faut pour une fenetre.
    fn besoin(&self, f: &Grille) -> BTreeSet<(usize, usize)> {
        let im = &self.t.images[0];
        let mut r = BTreeSet::new();
        for j in [0, f.h / 3, f.h * 2 / 3, f.h - 1] {
            for i in [0, f.l / 3, f.l * 2 / 3, f.l - 1] {
                let (s, lon) = f.secondes(i, j);
                if let Some((c, r0)) = place(s, lon) {
                    r.insert((c / im.tl, r0 / im.th));
                }
            }
        }
        r.retain(|&c| !self.vide(c));
        r
    }
    fn charger(&self, voulues: &BTreeSet<(usize, usize)>, garder: &BTreeSet<(usize, usize)>) -> Result<(), String> {
        self.brutes.lock().unwrap().retain(|c, _| voulues.contains(c) || garder.contains(c));
        let mut manque: Vec<(usize, usize)> = {
            let m = self.brutes.lock().unwrap();
            voulues.iter().filter(|c| !m.contains_key(c)).copied().collect()
        };
        manque.sort_by_key(|c| self.t.images[0].place(c.0, c.1).0);
        for c in manque {
            let b = Arc::new(self.t.brute(0, c.0, c.1)?);
            self.brutes.lock().unwrap().insert(c, b);
        }
        Ok(())
    }
    fn tuile(&self, c: (usize, usize)) -> Option<Decodee> {
        if self.vide(c) {
            return None;
        }
        let d = {
            let mut g = self.decodees.lock().unwrap();
            g.1 += 1;
            let heure = g.1;
            if g.0.len() > 64 {
                let mut h: Vec<u64> = g.0.values().map(|v| v.1).collect();
                h.sort_unstable();
                let seuil = h[16];
                g.0.retain(|_, v| v.1 > seuil);
            }
            let e = g.0.entry(c).or_default();
            e.1 = heure;
            e.0.clone()
        };
        d.get_or_init(|| {
            let b = self.brutes.lock().unwrap().get(&c).cloned();
            let b = b.unwrap_or_else(|| Arc::new(self.t.brute(0, c.0, c.1).expect("lecture de GEDTM30")));
            reels(&self.t.images[0].decoder(&b, c.1).expect("tuile de GEDTM30"))
        });
        Some(d)
    }
}

/// La colonne et la rangee de GEDTM30 d'un point donne en secondes d'arc : ses points sont aux secondes entieres.
fn place(lat: i64, lon: i64) -> Option<(usize, usize)> {
    let c = (lon + 648_000).rem_euclid(1_296_000) + 4;
    let r = 85 * 3600 - lat + 4;
    (r >= 0 && lat >= SUD as i64 * 3600).then_some((c as usize, r as usize))
}

/// Une tuile de Copernicus : sa largeur (elle change avec la latitude), et ses 3600 rangees.
type Glace = Arc<OnceLock<Option<(usize, Vec<f32>)>>>;

struct Copernicus {
    dossier: PathBuf,
    noms: HashSet<(i32, i32)>,
    m: Mutex<(HashMap<(i32, i32), (Glace, u64)>, u64)>,
}

impl Copernicus {
    fn ouvrir(dossier: PathBuf) -> Result<Copernicus, String> {
        let mut noms = HashSet::new();
        for e in std::fs::read_dir(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))? {
            let n = e.map_err(|e| e.to_string())?.file_name().to_string_lossy().to_string();
            // Copernicus_DSM_COG_10_S83_00_E122_00_DEM.tif
            let m: Vec<&str> = n.split('_').collect();
            if m.len() == 9 && m[8] == "DEM.tif" {
                let v = |s: &str, moins: char| s[1..].parse::<i32>().map(|v| if s.starts_with(moins) { -v } else { v });
                if let (Ok(a), Ok(b)) = (v(m[4], 'S'), v(m[6], 'W')) {
                    noms.insert((a, b));
                }
            }
        }
        Ok(Copernicus { dossier, noms, m: Mutex::new((HashMap::new(), 0)) })
    }
    fn tuile(&self, c: (i32, i32)) -> Option<Glace> {
        if !self.noms.contains(&c) {
            return None;
        }
        let g = {
            let mut m = self.m.lock().unwrap();
            m.1 += 1;
            let heure = m.1;
            if m.0.len() > 40 {
                let mut h: Vec<u64> = m.0.values().map(|v| v.1).collect();
                h.sort_unstable();
                let seuil = h[10];
                m.0.retain(|_, v| v.1 > seuil);
            }
            let e = m.0.entry(c).or_default();
            e.1 = heure;
            e.0.clone()
        };
        g.get_or_init(|| {
            let (n, e) = (if c.0 < 0 { 'S' } else { 'N' }, if c.1 < 0 { 'W' } else { 'E' });
            let nom = format!("Copernicus_DSM_COG_10_{n}{:02}_00_{e}{:03}_00_DEM.tif", c.0.abs(), c.1.abs());
            let t = Tiff::ouvrir(&self.dossier.join(&nom)).expect("tuile de Copernicus");
            let im = &t.images[0];
            // L'origine de quelques tuiles est arrondie : -127,99999999999999.
            let juste = (im.origine.0 - c.1 as f64).abs() < 1e-9 && (im.origine.1 - (c.0 + 1) as f64).abs() < 1e-9;
            assert!(im.point && im.hauteur == N && juste, "{nom} : forme inattendue");
            let mut v = vec![0f32; im.largeur * im.hauteur];
            for ty in 0..im.rangees() {
                for tx in 0..im.colonnes() {
                    let b = reels(&t.tuile(0, tx, ty).expect("tuile de Copernicus"));
                    let l = im.tl.min(im.largeur - tx * im.tl);
                    for y in 0..im.th.min(im.hauteur - ty * im.th) {
                        let d = (ty * im.th + y) * im.largeur + tx * im.tl;
                        v[d..d + l].copy_from_slice(&b[y * im.tl..y * im.tl + l]);
                    }
                }
            }
            Some((im.largeur, v))
        });
        Some(g)
    }
}

/// Une fenetre autour d'une tuile de 1 degre, en secondes d'arc : la tuile et une marge pour les raccords.
struct Grille {
    lat: i32,
    lon: i32,
    pas: usize,
    /// La marge, en points.
    mx: usize,
    my: usize,
    l: usize,
    h: usize,
}

impl Grille {
    fn new(lat: i32, lon: i32) -> Grille {
        let pas = pas_lon(lat);
        // Le bord le plus proche du pole : c'est la que les points sont le plus serres.
        let bord = (lat.max(-lat - 1) + 1) as f32;
        let dx = METRES * pas as f32 * bord.min(89.7).to_radians().cos();
        let (mx, my) = (((RACCORD_LAC / dx).ceil() as usize).min(N / pas / 2), (RACCORD_LAC / METRES).ceil() as usize);
        Grille { lat, lon, pas, mx, my, l: N / pas + 2 * mx, h: N + 2 * my }
    }
    /// La latitude et la longitude d'un point, en secondes d'arc.
    fn secondes(&self, i: usize, j: usize) -> (i64, i64) {
        (
            (self.lat as i64 + 1) * 3600 + self.my as i64 - j as i64,
            self.lon as i64 * 3600 + (i as i64 - self.mx as i64) * self.pas as i64,
        )
    }
    fn degres(&self, i: usize, j: usize) -> (f64, f64) {
        let (a, b) = self.secondes(i, j);
        (a as f64 / 3600.0, b as f64 / 3600.0)
    }
    fn fenetre(&self) -> Fenetre {
        let (lat, lon) = self.degres(0, 0);
        Fenetre { lat, lon, py: 1.0 / 3600.0, px: self.pas as f64 / 3600.0, l: self.l, h: self.h }
    }
}

pub struct Fusion {
    couverture: PathBuf,
    terres: Terres,
    copernicus: Copernicus,
    gebco: Gebco,
    lacs: Lacs,
    niveaux: Vec<(f32, f32)>,
}

/// Ce qu'on a vu en fabriquant une tuile, pour le bilan.
#[derive(Default)]
struct Bilan {
    mer: usize,
    lac: usize,
    /// Les points de terre pris dans GEBCO, faute de mieux.
    gebco: usize,
    /// Les marches de plus de 20 m entre deux points voisins de la bande de raccord, et la plus haute.
    marches: usize,
    pire: f32,
}

impl Fusion {
    /// Le relief brut d'une fenetre : `NaN` la ou il n'y a pas de terre.
    fn brut(&self, f: &Grille) -> Vec<f32> {
        let mut h = vec![f32::NAN; f.l * f.h];
        let im = &self.terres.t.images[0];
        for j in 0..f.h {
            let ligne = &mut h[j * f.l..j * f.l + f.l];
            let (lat, _) = f.secondes(0, j);
            if lat > 90 * 3600 || lat < -90 * 3600 {
                continue;
            }
            let mut tenue: Option<((usize, usize), Option<Decodee>)> = None;
            let mut glace: Option<((i32, i32), Option<Glace>)> = None;
            // Un entier de latitude est la premiere rangee de la tuile d'en dessous.
            let clat = (-(-lat).div_euclid(3600)) as i32 - 1;
            let cy = ((clat as i64 + 1) * 3600 - lat) as usize;
            for (i, v) in ligne.iter_mut().enumerate() {
                let (_, lon) = f.secondes(i, j);
                if let Some((c, r)) = place(lat, lon) {
                    let k = (c / im.tl, r / im.th);
                    if tenue.as_ref().is_none_or(|t| t.0 != k) {
                        tenue = Some((k, self.terres.tuile(k)));
                    }
                    if let Some(t) = &tenue.as_ref().unwrap().1 {
                        let q = t.get().unwrap()[(r % im.th) * im.tl + c % im.tl];
                        if q.abs() < 1e30 {
                            *v = redresser(q, || self.gebco.a(lat as f64 / 3600.0, lon as f64 / 3600.0));
                            continue;
                        }
                    }
                }
                let lon = (lon + 648_000).rem_euclid(1_296_000) - 648_000;
                let k = (clat, lon.div_euclid(3600) as i32);
                if glace.as_ref().is_none_or(|t| t.0 != k) {
                    glace = Some((k, self.copernicus.tuile(k)));
                }
                if let Some((l, t)) = glace.as_ref().unwrap().1.as_ref().and_then(|t| t.get().unwrap().as_ref()) {
                    let x = (lon.rem_euclid(3600) as usize * l + 1800) / 3600;
                    let q = t[cy * l + x.min(l - 1)];
                    // Copernicus met la mer a zero, exactement.
                    if q != 0.0 {
                        *v = q;
                    }
                }
            }
        }
        h
    }

    /// La classe WorldCover de chaque point d'une fenetre ; 0 sans donnee.
    fn classes(&self, f: &Grille) -> Vec<u8> {
        let mut v = vec![0u8; f.l * f.h];
        let (haut, gauche) = f.secondes(0, 0);
        let (bas, droite) = f.secondes(f.l - 1, f.h - 1);
        for la in bas.div_euclid(3600)..=haut.div_euclid(3600) {
            for lo in gauche.div_euclid(3600)..=droite.div_euclid(3600) {
                let c = self.couverture.join(recette::nom(la as i32, ((lo + 180).rem_euclid(360) - 180) as i32));
                let t = match recette::Tuile::ouvrir(&c) {
                    Ok(t) => t,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                    Err(e) => panic!("{} : {e}", c.display()),
                };
                // Les rangees et les colonnes de la fenetre dans cette tuile, avec la case de 10 m qu'elles touchent.
                let y: Vec<(usize, usize)> = (0..f.h)
                    .map(|j| (j, (la + 1) * 3600 - f.secondes(0, j).0))
                    .filter(|(_, s)| (0..3600).contains(s))
                    .map(|(j, s)| (j, s as usize * t.hauteur / 3600))
                    .collect();
                let x: Vec<(usize, usize)> = (0..f.l)
                    .map(|i| (i, f.secondes(i, 0).1 - lo * 3600))
                    .filter(|(_, s)| (0..3600).contains(s))
                    .map(|(i, s)| (i, s as usize * t.largeur / 3600))
                    .collect();
                for y in y.chunk_by(|a, b| a.1 / t.bloc == b.1 / t.bloc) {
                    for x in x.chunk_by(|a, b| a.1 / t.bloc == b.1 / t.bloc) {
                        let (bx, by) = (x[0].1 / t.bloc, y[0].1 / t.bloc);
                        let b = t.bloc::<u8>(bx, by).expect("tuile de couverture");
                        let l = t.taille(bx, by).0;
                        for &(j, cy) in y {
                            for &(i, cx) in x {
                                v[j * f.l + i] = b[(cy % t.bloc) * l + cx % t.bloc];
                            }
                        }
                    }
                }
            }
        }
        v
    }

    /// Separe la mer des terres : apres, `NaN` veut dire « la mer ». Rend les points de terre pris dans GEBCO.
    fn cotes(&self, f: &Grille, h: &mut [f32]) -> usize {
        let sol = self.classes(f);
        let mut iles = 0;
        let large: Vec<bool> = h.iter().map(|v| v.is_nan()).collect();
        for k in 0..h.len() {
            // Au sud, la mer de Copernicus est deja vide, et WorldCover n'y va pas.
            if f.secondes(0, k / f.l).0 < SUD as i64 * 3600 {
                continue;
            }
            let eau = matches!(sol[k], 0 | 80);
            if h[k] == 0.0 && eau {
                h[k] = f32::NAN;
            } else if h[k].is_nan() && !eau {
                let (a, b) = f.degres(k % f.l, k / f.l);
                h[k] = self.gebco.a(a, b).max(1.0);
                iles += 1;
            } else if h[k].is_nan() && sol[k] == 0 {
                // Au-dela de WorldCover (83 deg N), GEBCO seul dit s'il y a une ile.
                let (a, b) = f.degres(k % f.l, k / f.l);
                let g = if a > 82.5 { self.gebco.a(a, b) } else { 0.0 };
                if g > 5.0 {
                    h[k] = g;
                    iles += 1;
                }
            }
        }
        // La mer entre dans les estuaires : l'eau de WorldCover que GEDTM30 met au ras de la mer, de proche en proche.
        let monte = |h: &[f32], c: usize| sol[c] == 80 && h[c] > -0.5 && h[c] < 2.0;
        let mut bord: Vec<usize> = (0..h.len())
            .filter(|&c| {
                let (x, y) = (c % f.l, c / f.l);
                monte(h, c)
                    && ((x > 0 && h[c - 1].is_nan()) || (x + 1 < f.l && h[c + 1].is_nan()) || (y > 0 && h[c - f.l].is_nan()) || (y + 1 < f.h && h[c + f.l].is_nan()))
            })
            .collect();
        bord.iter().for_each(|&c| h[c] = f32::NAN);
        for _ in 1..REMONTEE {
            let mut suite = Vec::new();
            for &k in &bord {
                let (x, y) = (k % f.l, k / f.l);
                for (c, bon) in [(k.wrapping_sub(1), x > 0), (k + 1, x + 1 < f.l), (k.wrapping_sub(f.l), y > 0), (k + f.l, y + 1 < f.h)] {
                    if bon && monte(h, c) {
                        h[c] = f32::NAN;
                        suite.push(c);
                    }
                }
            }
            if suite.is_empty() {
                break;
            }
            bord = suite;
        }
        // Les canaux d'un polder ne sont pas la mer : une petite eau fermee, entouree de terres plus basses que la mer.
        // On part d'une rive sous la mer ; une eau qui rejoint le large ou depasse la marge s'abandonne aussitot.
        let mut ouverte: HashSet<usize> = HashSet::new();
        for depart in 0..h.len() {
            let (x, y) = (depart % f.l, depart / f.l);
            if !h[depart].is_nan() || large[depart] || x == 0 || y == 0 || x + 1 == f.l || y + 1 == f.h {
                continue;
            }
            if !(h[depart - 1] < 0.0 || h[depart + 1] < 0.0 || h[depart - f.l] < 0.0 || h[depart + f.l] < 0.0) || ouverte.contains(&depart) {
                continue;
            }
            let mut dedans: HashSet<usize> = HashSet::from([depart]);
            let mut amas = vec![depart];
            let (mut x0, mut x1, mut y0, mut y1) = (x, x, y, y);
            let (mut somme, mut rive, mut q, mut ouvert) = (0.0f64, 0, 0, false);
            while q < amas.len() && !ouvert {
                let k = amas[q];
                q += 1;
                let (x, y) = (k % f.l, k / f.l);
                (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
                // Pas plus large que la marge : la tuile voisine en juge donc de meme.
                ouvert = large[k] || x == 0 || y == 0 || x + 1 == f.l || y + 1 == f.h || x1 - x0 >= f.mx || y1 - y0 >= f.my || ouverte.contains(&k);
                if ouvert {
                    break;
                }
                for c in [k - 1, k + 1, k - f.l, k + f.l] {
                    if !h[c].is_nan() {
                        somme += h[c] as f64;
                        rive += 1;
                    } else if dedans.insert(c) {
                        amas.push(c);
                    }
                }
            }
            if ouvert {
                ouverte.extend(amas);
            } else if somme < 0.0 {
                let v = (somme / rive as f64) as f32;
                amas.iter().for_each(|&k| h[k] = v);
            }
        }
        iles
    }

    /// Rien d'autre que la mer autour de cette tuile : aucune source de terre n'y a de donnees.
    fn large(&self, f: &Grille) -> bool {
        // Au-dela de WorldCover, il faut chercher les iles dans GEBCO.
        if f.lat >= 81 || !self.terres.besoin(f).is_empty() {
            return false;
        }
        let voisins = || (-1..=1).flat_map(|a| (-1..=1).map(move |b| (f.lat + a, (f.lon + b + 180).rem_euclid(360) - 180)));
        // Le relief s'arrete au sud de 60 deg S pour GEDTM30 ; une fenetre deborde de moins d'une tuile.
        voisins().all(|c| !self.copernicus.noms.contains(&c) && !self.couverture.join(recette::nom(c.0, c.1)).exists() && !self.lacs.presents(c))
    }

    /// GEBCO tel quel.
    fn pleine_mer(&self, lat: i32, lon: i32) -> (Vec<u8>, Vec<u8>, Bilan) {
        let v: Vec<i16> = (0..MER * MER)
            .map(|k| self.gebco.a((lat + 1) as f64 - (k / MER) as f64 / MER as f64, lon as f64 + (k % MER) as f64 / MER as f64))
            .map(|v| (v.min(-1.0) * 2.0).round() as i16)
            .collect();
        (recette::ecrire(&v, MER, MER, BLOC, 3), recette::ecrire_unie(1u32, MER, MER), Bilan { mer: 1, ..Bilan::default() })
    }

    /// Le relief et l'eau d'une tuile de 1 degre, encodes.
    fn tuile(&self, lat: i32, lon: i32) -> (Vec<u8>, Vec<u8>, Bilan) {
        let f = Grille::new(lat, lon);
        if self.large(&f) {
            return self.pleine_mer(lat, lon);
        }
        let mut chrono = Chrono::new();
        let mut h = self.brut(&f);
        chrono.phase(0);
        let mut eau = vec![0u32; h.len()];
        let des_lacs = self.lacs.peindre(&f.fenetre(), &mut eau);
        eau.iter_mut().filter(|e| **e > 0).for_each(|e| *e += 1);
        chrono.phase(1);
        let mut bilan = Bilan::default();
        // Seule une fenetre qui touche la mer a besoin de ses cotes.
        if h.iter().any(|v| v.is_nan() || *v == 0.0) {
            bilan.gebco = self.cotes(&f, &mut h);
        }
        chrono.phase(2);

        let des_terres = h.iter().any(|v| !v.is_nan());
        if !des_terres && !des_lacs {
            return self.pleine_mer(lat, lon);
        }

        let milieu = f.degres(0, f.h / 2).0;
        let dx = METRES * f.pas as f32 * (milieu.to_radians().cos() as f32).max(0.004);
        let mer = |h: &[f32], eau: &[u32], k: usize| h[k].is_nan() && eau[k] == 0;
        let a = |k: usize| {
            let (a, b) = f.degres(k % f.l, k / f.l);
            self.gebco.a(a, b)
        };
        if (0..h.len()).any(|k| mer(&h, &eau, k)) {
            let (d, _) = proches(|k| !mer(&h, &eau, k), f.l, f.h, dx, METRES, RACCORD_LAC);
            // Les terres qui touchent la mer restent au-dessus d'elle : une digue devant les polders.
            let (bord, _) = proches(|k| mer(&h, &eau, k), f.l, f.h, dx, METRES, BORD);
            for k in 0..h.len() {
                if mer(&h, &eau, k) {
                    let t = doux(d[k] / RACCORD_MER);
                    h[k] = a(k).min(-1.0) * t - (1.0 - t);
                    eau[k] = 1;
                } else if bord[k] <= BORD && eau[k] == 0 {
                    h[k] = h[k].max(0.5);
                }
            }
            // Les marches du raccord.
            for j in f.my..f.h - f.my {
                for i in f.mx..f.l - f.mx {
                    let k = j * f.l + i;
                    if eau[k] == 1 && d[k] <= RACCORD_MER + BORD {
                        let e = (h[k] - h[k + 1]).abs().max((h[k] - h[k + f.l]).abs());
                        if e > 20.0 && eau[k + 1] <= 1 && eau[k + f.l] <= 1 {
                            bilan.marches += 1;
                            bilan.pire = bilan.pire.max(e);
                        }
                    }
                }
            }
        }

        chrono.phase(3);
        if des_lacs {
            let lac = |k: usize| eau[k] > 1;
            let (dedans, _) = proches(|k| !lac(k), f.l, f.h, dx, METRES, RACCORD_LAC);
            let (dehors, qui) = proches(lac, f.l, f.h, dx, METRES, RACCORD_LAC);
            for k in 0..h.len() {
                if lac(k) {
                    let n = eau[k] as usize - 2;
                    let l = &self.lacs.lacs[n];
                    let niveau = self.niveau(n).0;
                    let d = dedans[k].min(RACCORD_LAC);
                    let g = if l.aire >= GRAND_LAC { a(k) } else { f32::INFINITY };
                    h[k] = if g < niveau - 2.0 {
                        let t = doux(d / RACCORD_MER);
                        g * t + (niveau - 1.0) * (1.0 - t)
                    } else {
                        // Une cuvette : le fond descend depuis la rive, puis s'aplatit.
                        let rayon = (2000.0 * l.aire / l.rive.max(0.1)).clamp(60.0, 2.0 * RACCORD_MER);
                        let fond = 1.5 * l.profondeur.max(1.0);
                        niveau - (fond * doux((d / (0.6 * rayon)).min(1.0))).max(1.0)
                    };
                } else if eau[k] == 0 && dehors[k] <= RACCORD_LAC {
                    let (niveau, decalage) = self.niveau(eau[qui[k] as usize] as usize - 2);
                    h[k] += decalage * (1.0 - doux(dehors[k] / RACCORD_LAC));
                    if dehors[k] <= BORD {
                        h[k] = h[k].max(niveau + 0.5);
                    }
                }
            }
        }

        chrono.phase(4);
        let n = N / f.pas;
        let (mut r, mut e) = (Vec::with_capacity(n * N), Vec::with_capacity(n * N));
        for j in f.my..f.my + N {
            let k = j * f.l + f.mx;
            r.extend(h[k..k + n].iter().map(|v| (v * 2.0).round().clamp(-32_767.0, 32_767.0) as i16));
            e.extend_from_slice(&eau[k..k + n]);
        }
        bilan.mer = e.iter().filter(|e| **e == 1).count();
        bilan.lac = e.iter().filter(|e| **e > 1).count();
        let t = (recette::ecrire(&r, n, N, BLOC, 3), recette::ecrire(&e, n, N, BLOC, 9), bilan);
        chrono.phase(5);
        t
    }

    fn niveau(&self, n: usize) -> (f32, f32) {
        let v = self.niveaux[n];
        if v.0.is_nan() {
            (self.lacs.lacs[n].altitude, 0.0)
        } else {
            v
        }
    }
}

/// Ecrit un fichier d'un coup : a cote, puis renomme. Une tuile presente est donc toujours entiere.
pub fn poser(c: &Path, b: &[u8]) -> Result<(), String> {
    let faute = |e: std::io::Error| format!("{} : {e}", c.display());
    std::fs::create_dir_all(c.parent().unwrap()).map_err(faute)?;
    let t = c.with_extension("part");
    std::fs::write(&t, b).map_err(faute)?;
    std::fs::rename(&t, c).map_err(faute)
}

pub fn lance(d: &Dossiers, args: &[String]) -> Result<(), String> {
    let depart = std::time::Instant::now();
    let r: Vec<i32> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let (sud, nord, ouest, est) = match r[..] {
        [] => (-90, 90, -180, 180),
        [s, n, o, e] if s < n && o < e && s >= -90 && n <= 90 && o >= -180 && e <= 180 => (s, n, o, e),
        _ => return Err("region : sud nord ouest est, en degres entiers".into()),
    };
    let lacs = Lacs::ouvrir(&d.travail)?;
    let fu = Fusion {
        couverture: d.recette.join("couverture"),
        terres: Terres {
            t: Tiff::ouvrir(&d.archive_brut.join(GEDTM30))?,
            brutes: Mutex::default(),
            decodees: Mutex::default(),
        },
        copernicus: Copernicus::ouvrir(d.archive_brut.join("copernicus-glo30").join("2021"))?,
        gebco: Gebco::ouvrir(&d.travail)?,
        niveaux: niveaux(&d.travail, &lacs)?,
        lacs,
    };
    println!("pret en {:.0?}", depart.elapsed());
    let journal = Mutex::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(d.travail.join("bilan-relief.csv"))
            .map_err(|e| e.to_string())?,
    );
    let chemin = |calque: &str, lat, lon| d.recette.join(calque).join(recette::nom(lat, lon));
    let (faites, octets) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let total = ((nord - sud) * (est - ouest)) as usize;
    let echec: Mutex<Option<String>> = Mutex::new(None);
    // Par quart de tour, du nord au sud : ce qu'il faut de GEDTM30 pour une bande tient en memoire.
    for o in (ouest..est).step_by(90) {
        let bandes: Vec<Vec<(i32, i32)>> = (sud..nord)
            .rev()
            .map(|lat| {
                let v: Vec<_> = (o..(o + 90).min(est))
                    .map(|lon| (lat, lon))
                    .filter(|c| !chemin("eau", c.0, c.1).exists() || !chemin("relief", c.0, c.1).exists())
                    .collect();
                faites.fetch_add((90.min(est - o)) as usize - v.len(), Ordering::Relaxed);
                v
            })
            .filter(|b| !b.is_empty())
            .collect();
        let besoins: Vec<BTreeSet<(usize, usize)>> =
            bandes.iter().map(|b| b.iter().flat_map(|c| fu.terres.besoin(&Grille::new(c.0, c.1))).collect()).collect();
        let rien = BTreeSet::new();
        if let Some(b) = besoins.first() {
            fu.terres.charger(b, &rien)?;
        }
        for (k, bande) in bandes.iter().enumerate() {
            let suivant = AtomicUsize::new(0);
            std::thread::scope(|s| {
                // La bande d'apres se lit pendant que celle-ci se calcule.
                let prochaine = besoins.get(k + 1).unwrap_or(&rien);
                s.spawn(|| {
                    if let Err(e) = fu.terres.charger(prochaine, &besoins[k]) {
                        *echec.lock().unwrap() = Some(e);
                    }
                });
                for _ in 0..OUVRIERS {
                    s.spawn(|| loop {
                        let q = suivant.fetch_add(1, Ordering::Relaxed);
                        let Some(&(lat, lon)) = bande.get(q) else { break };
                        let (r, e, b) = fu.tuile(lat, lon);
                        octets.fetch_add(r.len() + e.len(), Ordering::Relaxed);
                        let pose = poser(&chemin("relief", lat, lon), &r).and_then(|_| poser(&chemin("eau", lat, lon), &e));
                        if let Err(e) = pose {
                            *echec.lock().unwrap() = Some(e);
                            break;
                        }
                        faites.fetch_add(1, Ordering::Relaxed);
                        if b.marches + b.gebco + b.lac > 0 {
                            use std::io::Write;
                            let l = format!("{lat};{lon};{};{};{};{};{:.0};{}\n", b.mer, b.lac, b.gebco, b.marches, b.pire, r.len());
                            let _ = journal.lock().unwrap().write_all(l.as_bytes());
                        }
                    });
                }
            });
            if let Some(e) = echec.lock().unwrap().take() {
                return Err(e);
            }
            println!(
                "{:>6.0?} : bande {} faite, longitudes {o} a {} ; {} tuiles sur {total}, {:.1} Go ecrits",
                depart.elapsed(),
                bande[0].0,
                o + 90,
                faites.load(Ordering::Relaxed),
                octets.load(Ordering::Relaxed) as f64 / 1e9
            );
        }
    }
    let t: Vec<String> = PHASES.iter().zip(&TEMPS).map(|(n, t)| format!("{n} {:.0} s", t.load(Ordering::Relaxed) as f64 / 1000.0)).collect();
    println!("temps des ouvriers : {}", t.join(", "));
    println!("relief et eau finis en {:.0?}", depart.elapsed());
    Ok(())
}
