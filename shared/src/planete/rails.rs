//! Les vrais chemins de fer du Japon, des Etats-Unis et de la Suisse (`docs/plan-terre/10-trains.md`) : ou passent les
//! voies, a quelle hauteur, en tunnel ou sur un pont, leurs gares, et les lignes que suivent les trains. Le fichier est
//! fait par `planete-prep rails` ; ce qui se batit est ailleurs (`rails_pose`), comme les trains (`server::trains`).
use super::globe;
use glam::DVec3;
use std::sync::OnceLock;

/// Une latitude, une longitude dans le fichier : a un demi-metre pres. Une hauteur : au huitieme de metre.
pub const FIN: f64 = 250_000.0;
pub const HAUT: f64 = 8.0;
/// En combien de metres une ligne glisse d'une voie a l'autre.
pub const GLISSE: f64 = 45.0;
/// D'un point au suivant, jamais plus long (metres).
pub const LONG: f64 = 1000.0;

/// Ce qui porte la voie apres ce point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Mode {
    Sol = 0,
    Tunnel = 1,
    Pont = 2,
}
impl Mode {
    fn du_numero(n: u8) -> Mode {
        match n { 1 => Mode::Tunnel, 2 => Mode::Pont, _ => Mode::Sol }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub la: i32,
    pub lo: i32,
    /// Le plan sur lequel sont poses les rails.
    pub y: i16,
    pub mode: Mode,
    /// Sa distance au depart de la voie.
    pub s: f32,
}

impl Point {
    pub fn latlon(&self) -> (f64, f64) {
        (self.la as f64 / FIN, self.lo as f64 / FIN)
    }
    pub fn direction(&self) -> DVec3 {
        let (la, lo) = self.latlon();
        globe::direction_latlon(la, lo)
    }
    pub fn haut(&self) -> f64 {
        self.y as f64 / HAUT
    }
}

/// Une voie : ses points, du rang `de` au rang `a` (exclu), dans `Reseau::points`.
#[derive(Clone, Debug, PartialEq)]
pub struct Voie {
    pub de: u32,
    pub a: u32,
    pub pays: [u8; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gare {
    pub voie: u32,
    /// Sa place sur la voie, au milieu du quai.
    pub s: f32,
    pub pays: [u8; 2],
    pub region: [u8; 2],
    /// D'une grande ville : de longs quais.
    pub grande: bool,
    /// Le cote de la voie ou il y a la place d'un batiment : 1 a droite, -1 a gauche (dans le sens des points), 0 aucun.
    pub cote: i8,
    pub nom: String,
}

impl Gare {
    /// La moitie de la longueur de ses quais.
    pub fn demi(&self) -> f64 {
        if self.grande { 56.0 } else { 30.0 }
    }
}

/// Ce que suit un train, d'une gare a une autre : des bouts de voies, et ou il s'arrete.
#[derive(Clone, Debug, PartialEq)]
pub struct Ligne {
    /// 0 : une ligne de montagne, 1 : une ligne ordinaire, 2 : la grande vitesse.
    pub allure: u8,
    /// (la voie, d'ou, jusqu'ou, en metres) ; `a < de` : a rebours.
    pub bouts: Vec<(u32, f32, f32)>,
    /// Ou commence chaque bout, et la longueur en dernier.
    pub cumul: Vec<f64>,
    /// (la place sur la ligne, la gare).
    pub arrets: Vec<(f64, u32)>,
}

impl Ligne {
    pub fn long(&self) -> f64 {
        *self.cumul.last().unwrap_or(&0.0)
    }
    /// La voie et la place sur elle, a `s` metres du depart ; vrai si l'on y va dans le sens des points.
    pub fn sur_la_voie(&self, s: f64) -> (u32, f64, bool) {
        let s = s.clamp(0.0, self.long());
        let k = self.cumul.partition_point(|c| *c <= s).clamp(1, self.bouts.len()) - 1;
        let (v, de, a) = self.bouts[k];
        let d = s - self.cumul[k];
        if a >= de { (v, (de as f64 + d).min(a as f64), true) } else { (v, (de as f64 - d).max(a as f64), false) }
    }
    /// L'inverse : les places de la ligne qui sont a `s` metres du depart de cette voie, ou a moins de `marge` metres de la.
    pub fn places(&self, voie: u32, s: f64, marge: f64) -> impl Iterator<Item = f64> + '_ {
        self.bouts.iter().zip(&self.cumul).filter_map(move |(&(v, de, a), c)| {
            let (de, a) = (de as f64, a as f64);
            (v == voie && s >= de.min(a) - marge && s <= de.max(a) + marge).then(|| c + (s.clamp(de.min(a), de.max(a)) - de).abs())
        })
    }
}

#[derive(Default)]
pub struct Reseau {
    pub points: Vec<Point>,
    pub voies: Vec<Voie>,
    pub gares: Vec<Gare>,
    pub lignes: Vec<Ligne>,
    /// (la case, le segment qui part de ce point), ranges.
    cases: Vec<(u32, u32)>,
    /// Les gares de chaque voie, rangees ; les lignes qui passent sur chacune.
    gares_de: Vec<(u32, u32)>,
    lignes_de: Vec<(u32, u32)>,
}

/// Les cases de la recherche : un trente-deuxieme de degre.
const PAR_DEGRE: f64 = 32.0;
const LARGE: i64 = 360 * 32;
fn case(l: i64, c: i64) -> u32 {
    (l * LARGE + c.rem_euclid(LARGE)) as u32
}
fn rang(la: f64, lo: f64) -> (i64, i64) {
    (((la + 90.0) * PAR_DEGRE).floor() as i64, ((lo + 180.0) * PAR_DEGRE).floor() as i64)
}

/// Ecrit et lit un fichier d'entiers, sorte par sorte : bien plus serre une fois comprime.
struct Lecteur<'a>(&'a [u8]);
impl Lecteur<'_> {
    fn n<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (a, b) = self.0.split_at_checked(N)?;
        self.0 = b;
        a.try_into().ok()
    }
    fn u32(&mut self) -> Option<u32> {
        self.n().map(u32::from_le_bytes)
    }
    fn f32(&mut self) -> Option<f32> {
        self.n().map(f32::from_le_bytes)
    }
    /// Une colonne d'entiers de seize bits : les octets bas, puis les hauts.
    fn colonne(&mut self, n: usize) -> Option<Vec<i16>> {
        let (a, b) = self.0.split_at_checked(n * 2)?;
        self.0 = b;
        Some((0..n).map(|k| i16::from_le_bytes([a[k], a[n + k]])).collect())
    }
}

impl Reseau {
    /// Range ce qu'il faut pour chercher vite.
    pub fn indexer(mut self) -> Reseau {
        for v in &self.voies {
            for i in v.de..v.a.saturating_sub(1) {
                let (p, q) = (self.points[i as usize].latlon(), self.points[i as usize + 1].latlon());
                let ((l0, c0), (l1, c1)) = (rang(p.0.min(q.0), p.1.min(q.1)), rang(p.0.max(q.0), p.1.max(q.1)));
                self.cases.extend((l0..=l1).flat_map(|l| (c0..=c1).map(move |c| (case(l, c), i))));
            }
        }
        self.cases.sort_unstable();
        self.gares_de = self.gares.iter().enumerate().map(|(i, g)| (g.voie, i as u32)).collect();
        self.gares_de.sort_unstable();
        self.lignes_de = self.lignes.iter().enumerate().flat_map(|(i, l)| l.bouts.iter().map(move |b| (b.0, i as u32))).collect();
        self.lignes_de.sort_unstable();
        self.lignes_de.dedup();
        self
    }

    pub fn ecrire(&self) -> Vec<u8> {
        let mut o = Vec::new();
        let e = |o: &mut Vec<u8>, n: usize| o.extend_from_slice(&(n as u32).to_le_bytes());
        e(&mut o, self.voies.len());
        for v in &self.voies {
            e(&mut o, (v.a - v.de) as usize);
            o.extend_from_slice(&v.pays);
            let p = &self.points[v.de as usize];
            o.extend_from_slice(&p.la.to_le_bytes());
            o.extend_from_slice(&p.lo.to_le_bytes());
            o.extend_from_slice(&p.y.to_le_bytes());
        }
        let colonne = |o: &mut Vec<u8>, f: &dyn Fn(&Point, &Point) -> i32| {
            let v: Vec<[u8; 2]> = self.voies.iter().flat_map(|v| (v.de + 1..v.a).map(|i| {
                let d = f(&self.points[i as usize - 1], &self.points[i as usize]);
                i16::try_from(d).expect("deux points trop loin l'un de l'autre").to_le_bytes()
            })).collect();
            o.extend(v.iter().map(|b| b[0]));
            o.extend(v.iter().map(|b| b[1]));
        };
        colonne(&mut o, &|a, b| b.la - a.la);
        colonne(&mut o, &|a, b| b.lo - a.lo);
        colonne(&mut o, &|a, b| b.y as i32 - a.y as i32);
        o.extend(self.points.iter().map(|p| p.mode as u8));
        e(&mut o, self.gares.len());
        for g in &self.gares {
            e(&mut o, g.voie as usize);
            o.extend_from_slice(&g.s.to_le_bytes());
            o.extend_from_slice(&[g.pays[0], g.pays[1], g.region[0], g.region[1], g.grande as u8, g.cote as u8, g.nom.len() as u8]);
            o.extend_from_slice(g.nom.as_bytes());
        }
        e(&mut o, self.lignes.len());
        for l in &self.lignes {
            o.push(l.allure);
            e(&mut o, l.bouts.len());
            for b in &l.bouts {
                e(&mut o, b.0 as usize);
                o.extend_from_slice(&b.1.to_le_bytes());
                o.extend_from_slice(&b.2.to_le_bytes());
            }
            e(&mut o, l.arrets.len());
            for a in &l.arrets {
                o.extend_from_slice(&(a.0 as f32).to_le_bytes());
                e(&mut o, a.1 as usize);
            }
        }
        o
    }

    pub fn lire(brut: &[u8]) -> Option<Reseau> {
        let mut f = Lecteur(brut);
        let mut r = Reseau::default();
        let n = f.u32()?;
        let mut tetes = Vec::new();
        for _ in 0..n {
            let long = f.u32()?;
            let pays = f.n()?;
            let (la, lo) = (i32::from_le_bytes(f.n()?), i32::from_le_bytes(f.n()?));
            tetes.push((long, pays, la, lo, i16::from_le_bytes(f.n()?)));
        }
        let pas: usize = tetes.iter().map(|t| t.0 as usize - 1).sum();
        let (la, lo, y) = (f.colonne(pas)?, f.colonne(pas)?, f.colonne(pas)?);
        let mut k = 0;
        for (long, pays, a, b, h) in tetes {
            let de = r.points.len() as u32;
            let mut p = Point { la: a, lo: b, y: h, mode: Mode::Sol, s: 0.0 };
            let (mut avant, mut s) = (p.direction(), 0.0);
            r.points.push(p);
            for _ in 1..long {
                (p.la, p.lo, p.y) = (p.la + la[k] as i32, p.lo + lo[k] as i32, p.y + y[k]);
                k += 1;
                let d = p.direction();
                s += (d - avant).length() * globe::RAYON;
                (avant, p.s) = (d, s as f32);
                r.points.push(p);
            }
            r.voies.push(Voie { de, a: de + long, pays });
        }
        for p in &mut r.points {
            p.mode = Mode::du_numero(f.n::<1>()?[0]);
        }
        for _ in 0..f.u32()? {
            let (voie, s) = (f.u32()?, f.f32()?);
            let [a, b, c, d, grande, cote, long] = f.n()?;
            let (nom, reste) = f.0.split_at_checked(long as usize)?;
            f.0 = reste;
            r.gares.push(Gare { voie, s, pays: [a, b], region: [c, d], grande: grande != 0, cote: cote as i8, nom: std::str::from_utf8(nom).ok()?.to_string() });
        }
        for _ in 0..f.u32()? {
            let allure = f.n::<1>()?[0];
            let bouts = (0..f.u32()?).map(|_| Some((f.u32()?, f.f32()?, f.f32()?))).collect::<Option<Vec<_>>>()?;
            let arrets = (0..f.u32()?).map(|_| Some((f.f32()? as f64, f.u32()?))).collect::<Option<Vec<_>>>()?;
            let mut cumul = vec![0.0];
            for b in &bouts {
                cumul.push(cumul[cumul.len() - 1] + (b.2 as f64 - b.1 as f64).abs());
            }
            r.lignes.push(Ligne { allure, bouts, cumul, arrets });
        }
        Some(r.indexer())
    }

    /// Les segments (le rang de leur premier point) qui peuvent passer a moins de `rayon` metres d'ici, ranges.
    pub fn segments(&self, la: f64, lo: f64, rayon: f64) -> Vec<u32> {
        let dl = rayon / 110_000.0;
        let dc = dl / libm::cos((la.abs() + dl).min(89.0).to_radians()).max(0.01);
        let ((l0, c0), (l1, c1)) = (rang(la - dl, lo - dc), rang(la + dl, lo + dc));
        let mut v: Vec<u32> = (l0..=l1).flat_map(|l| (c0..=c1).map(move |c| case(l, c))).flat_map(|k| {
            let i = self.cases.partition_point(|x| x.0 < k);
            self.cases[i..].iter().take_while(move |x| x.0 == k).map(|x| x.1)
        }).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    /// La voie d'un point.
    pub fn voie_de(&self, i: u32) -> u32 {
        self.voies.partition_point(|v| v.a <= i) as u32
    }
    pub fn gares_de(&self, voie: u32) -> impl Iterator<Item = u32> + '_ {
        let i = self.gares_de.partition_point(|x| x.0 < voie);
        self.gares_de[i..].iter().take_while(move |x| x.0 == voie).map(|x| x.1)
    }
    pub fn lignes_de(&self, voie: u32) -> impl Iterator<Item = u32> + '_ {
        let i = self.lignes_de.partition_point(|x| x.0 < voie);
        self.lignes_de[i..].iter().take_while(move |x| x.0 == voie).map(|x| x.1)
    }

    /// Le point de l'axe a `s` metres du depart d'une voie : sa direction, sa hauteur, et le rang du point d'avant.
    pub fn place(&self, voie: u32, s: f64) -> (DVec3, f64, u32) {
        let v = &self.voies[voie as usize];
        let p = &self.points[v.de as usize..v.a as usize];
        let i = p.partition_point(|q| q.s as f64 <= s).clamp(1, p.len() - 1) - 1;
        let (a, b) = (&p[i], &p[i + 1]);
        let t = ((s - a.s as f64) / (b.s as f64 - a.s as f64).max(1e-6)).clamp(0.0, 1.0);
        ((a.direction().lerp(b.direction(), t)).normalize(), a.haut() + (b.haut() - a.haut()) * t, v.de + i as u32)
    }

    /// L'axe d'une ligne a `s` metres de son depart : sa direction et sa hauteur. La ou elle passe d'une voie a une autre, qui
    /// commence parfois quelques metres a cote, on glisse de l'une a l'autre.
    pub fn sur_la_ligne(&self, l: &Ligne, s: f64) -> (DVec3, f64) {
        let s = s.clamp(0.0, l.long());
        let k = l.cumul.partition_point(|c| *c <= s).clamp(1, l.bouts.len()) - 1;
        let (v, q, _) = l.sur_la_voie(s);
        let (mut d, mut y, _) = self.place(v, q);
        let (c0, c1) = (l.cumul[k], l.cumul[k + 1]);
        let rampe = GLISSE.min((c1 - c0) / 2.0);
        for (autre, loin, sens) in [(k.checked_sub(1), s - c0, -0.5), ((k + 1 < l.bouts.len()).then_some(k), c1 - s, 0.5)] {
            let Some(j) = autre.filter(|_| loin < rampe) else { continue };
            let (a, b) = (&l.bouts[j], &l.bouts[j + 1]);
            let (a, b) = (self.place(a.0, a.2 as f64), self.place(b.0, b.1 as f64));
            let t = 1.0 - loin / rampe;
            let part = sens * t * t * (3.0 - 2.0 * t);
            d += (b.0 - a.0) * part;
            y += (b.1 - a.1) * part;
        }
        (d.normalize(), y)
    }

    /// Le milieu du quai d'une gare : sa direction et sa hauteur.
    pub fn quai(&self, g: u32) -> (DVec3, f64) {
        let g = &self.gares[g as usize];
        let (d, y, _) = self.place(g.voie, g.s as f64);
        (d, y)
    }

    /// Les voies a moins de `rayon` metres d'ici : (la distance, la voie, la place sur elle), une fois chacune.
    pub fn pres(&self, d: DVec3, rayon: f64) -> Vec<(f64, u32, f64)> {
        let (la, lo) = globe::latlon(d);
        let c = d * globe::RAYON;
        let mut v: Vec<(f64, u32, f64)> = Vec::new();
        for i in self.segments(la, lo, rayon) {
            let (p, q) = (&self.points[i as usize], &self.points[i as usize + 1]);
            let (a, b) = (p.direction() * globe::RAYON, q.direction() * globe::RAYON);
            let t = ((c - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
            let loin = c.distance(a.lerp(b, t));
            if loin > rayon {
                continue;
            }
            let (k, s) = (self.voie_de(i), p.s as f64 + (q.s - p.s) as f64 * t);
            match v.iter_mut().find(|x| x.1 == k) {
                Some(x) if x.0 <= loin => {}
                Some(x) => *x = (loin, k, s),
                None => v.push((loin, k, s)),
            }
        }
        v
    }
}

/// Tout le reseau, lu une fois.
pub fn reseau() -> &'static Reseau {
    static R: OnceLock<Reseau> = OnceLock::new();
    R.get_or_init(|| {
        const F: &[u8] = include_bytes!("../../donnees/rails.bin");
        miniz_oxide::inflate::decompress_to_vec(F).ok().and_then(|b| Reseau::lire(&b)).unwrap_or_default()
    })
}

/// Pas une ligne : pour les parties d'avant les trains.
pub fn aucun() -> &'static Reseau {
    static R: OnceLock<Reseau> = OnceLock::new();
    R.get_or_init(Reseau::default)
}

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn le_fichier_se_lit_et_se_reecrit() {
        let r = reseau();
        assert!(r.voies.len() > 1500 && r.gares.len() > 10_000 && r.lignes.len() > 1200, "{} voies", r.voies.len());
        let relu = Reseau::lire(&r.ecrire()).unwrap();
        assert!(relu.points == r.points && relu.voies == r.voies && relu.gares == r.gares);
        for pays in [b"JP", b"US", b"CH"] {
            assert!(r.gares.iter().filter(|g| &g.pays == pays).count() > 1000);
        }
        // De vraies gares, a leur vraie place.
        for (nom, la, lo) in [("Zermatt", 46.0240, 7.7480), ("Gornergrat", 45.9836, 7.7816), ("Tokyo", 35.6812, 139.7671), ("Denver", 39.7539, -105.0000)] {
            let d = globe::direction_latlon(la, lo);
            let loin = (0..r.gares.len() as u32).filter(|g| r.gares[*g as usize].nom == nom).map(|g| r.quai(g).0.distance(d) * globe::RAYON).fold(f64::MAX, f64::min);
            assert!(loin < 300.0, "{nom} : {loin} m");
        }
    }

    /// Une ligne ne saute nulle part, ne monte jamais trop, et ses arrets sont a leur gare.
    #[test]
    fn les_lignes_se_suivent() {
        let r = reseau();
        let (mut sauts, mut loins) = (Vec::new(), Vec::new());
        for (i, l) in r.lignes.iter().enumerate() {
            assert!(l.arrets.len() > 1 && l.arrets.windows(2).all(|w| w[1].0 > w[0].0), "ligne {i}");
            assert_eq!(l.bouts.len() + 1, l.cumul.len());
            for c in &l.cumul[1..l.cumul.len() - 1] {
                let mut avant = r.sur_la_ligne(l, c - 60.0);
                for m in -119..=120 {
                    let p = r.sur_la_ligne(l, c + m as f64 / 2.0);
                    let pas = p.0.distance(avant.0) * globe::RAYON;
                    if pas > 1.1 || (p.1 - avant.1).abs() > 0.7 {
                        sauts.push((i, *c as i32, m, pas, p.1 - avant.1));
                    }
                    avant = p;
                }
            }
            for (s, g) in &l.arrets {
                let (v, q, _) = l.sur_la_voie(*s);
                let loin = r.place(v, q).0.distance(r.quai(*g).0) * globe::RAYON;
                // A un embranchement, le quai est sur une autre voie : le train s'arrete a sa hauteur, a quelques metres.
                loins.push((loin as i32, i, r.gares[*g as usize].nom.as_str()));
                // `places` est l'inverse de `sur_la_voie`.
                assert!(l.places(v, q, 0.1).any(|x| (x - s).abs() < 0.5), "ligne {i}, {s}");
            }
        }
        loins.sort_unstable_by(|a, b| b.cmp(a));
        assert!(loins[0].0 < 45 && loins.iter().filter(|l| l.0 > 6).count() * 50 < loins.len(), "{} sur {} : {:?}", loins.iter().filter(|l| l.0 > 6).count(), loins.len(), &loins[..12]);
        assert!(sauts.is_empty(), "{} sauts : {:?}", sauts.len(), &sauts[..sauts.len().min(20)]);
        // La plus forte pente du monde est de 48 % ; aucune ici ne la passe.
        for v in &r.voies {
            for w in r.points[v.de as usize..v.a as usize].windows(2) {
                let d = (w[1].s - w[0].s) as f64;
                assert!((w[1].haut() - w[0].haut()).abs() <= d * 0.52 + 0.3, "{:?}", w);
            }
        }
    }

    #[test]
    fn on_trouve_les_voies_d_ici() {
        let r = reseau();
        let (d, _) = r.quai(r.gares.iter().position(|g| g.nom == "Gornergrat").unwrap() as u32);
        let v = r.pres(d, 50.0);
        assert!(v.iter().any(|v| v.0 < 1.0), "{v:?}");
        assert!(r.pres(globe::direction_latlon(0.0, -140.0), 300.0).is_empty(), "rien en plein ocean");
    }
}
