//! Le ciel de la Terre (lots K1, K2 et K5 du plan, `docs/plan-terre/06-interieur-ciel.md`) : ou sont le soleil et la lune,
//! a la date et a l'heure du jeu. Le temps y va a l'allure de la regle `echelle_du_temps` (×1, le temps reel) ;
//! tout est vrai : les saisons, le jour et la nuit polaires, les phases, les eclipses.
//!
//! Les formules sont celles de Jean Meeus (« Astronomical Algorithms ») : le soleil a un centieme de degre pres, la lune a
//! quelques centiemes. Trois reperes :
//! - le ciel **equatorial** : `z` vers le pole nord celeste, `x` vers le point vernal ; les etoiles n'y bougent pas ;
//! - l'**espace** de `globe` : le meme axe `z`, mais `x` vers Greenwich ; il tourne avec la Terre (`tourne`) ;
//! - le lieu : la hauteur sur l'horizon est le produit avec la verticale.
use glam::{DMat3, DVec3};

/// Le jour julien du jour 0 de la partie, a son aube a Greenwich (6 h) : le 20 mars 2026, l'equinoxe de printemps.
pub const EPOQUE: f64 = 2_461_119.75;
/// La distance moyenne au soleil, en metres.
pub const UA: f64 = 1.495_978_707e11;
/// Le rayon du soleil et celui de la lune, en metres.
pub const R_SOLEIL: f64 = 6.957e8;
pub const R_LUNE: f64 = 1.7374e6;
/// Le soleil se couche quand son centre est a 50 minutes d'arc sous l'horizon : son rayon, et l'air qui courbe sa lumiere.
pub const COUCHER: f64 = -0.014_544;

/// L'instant d'un jour et d'une heure du jeu (0 : 6 h a Greenwich), en jours juliens.
pub fn instant(jour: u64, heure: f64) -> f64 {
    EPOQUE + jour as f64 + heure
}

/// L'annee, le mois, le jour et les heures (0 a 24), a Greenwich.
pub fn date(jd: f64) -> (i32, u32, u32, f64) {
    let j = jd + 0.5;
    let (z, f) = (j.floor() as i64, j - j.floor());
    // Le calendrier gregorien (Meeus, chapitre 7).
    let a = ((z as f64 - 1_867_216.25) / 36_524.25).floor() as i64;
    let b = z + 1 + a - a.div_euclid(4) + 1524;
    let c = ((b as f64 - 122.1) / 365.25).floor() as i64;
    let d = (365.25 * c as f64).floor() as i64;
    let e = ((b - d) as f64 / 30.6001).floor() as i64;
    let jour = b - d - (30.6001 * e as f64).floor() as i64;
    let mois = if e < 14 { e - 1 } else { e - 13 };
    let an = if mois > 2 { c - 4716 } else { c - 4715 };
    (an as i32, mois as u32, jour as u32, f * 24.0)
}

/// L'inverse : le jour julien d'une date, a `heures` de Greenwich.
pub fn julien(an: i32, mois: u32, jour: u32, heures: f64) -> f64 {
    let (a, m) = if mois <= 2 { (an as i64 - 1, mois as i64 + 12) } else { (an as i64, mois as i64) };
    let s = a.div_euclid(100);
    (365.25 * (a + 4716) as f64).floor() + (30.6001 * (m + 1) as f64).floor() + jour as f64 + (2 - s + s.div_euclid(4)) as f64 - 1524.5 + heures / 24.0
}

/// Les siecles depuis l'an 2000, en temps des astres (en avance de 69 secondes sur l'heure des horloges).
fn siecles(jd: f64) -> f64 {
    (jd + 69.0 / 86_400.0 - 2_451_545.0) / 36_525.0
}

fn tour(d: f64) -> f64 {
    d.rem_euclid(360.0).to_radians()
}

/// Une longitude et une latitude sur l'ecliptique (en radians), dans le ciel equatorial.
fn equatorial(lon: f64, lat: f64, t: f64) -> DVec3 {
    let e = (23.439_291 - 0.013_004_2 * t + 0.002_56 * libm::cos(tour(125.04 - 1934.136 * t))).to_radians();
    let (cb, sb) = (libm::cos(lat), libm::sin(lat));
    let v = DVec3::new(cb * libm::cos(lon), cb * libm::sin(lon), sb);
    let (ce, se) = (libm::cos(e), libm::sin(e));
    DVec3::new(v.x, v.y * ce - v.z * se, v.y * se + v.z * ce)
}

/// Le soleil dans le ciel equatorial, vu du centre de la Terre, en metres.
pub fn soleil_equatorial(jd: f64) -> DVec3 {
    let t = siecles(jd);
    let l0 = 280.466_46 + 36_000.769_83 * t + 0.000_303_2 * t * t;
    let m = tour(357.529_11 + 35_999.050_29 * t - 0.000_153_7 * t * t);
    let e = 0.016_708_634 - 0.000_042_037 * t;
    let c = (1.914_602 - 0.004_817 * t) * libm::sin(m) + (0.019_993 - 0.000_101 * t) * libm::sin(2.0 * m) + 0.000_289 * libm::sin(3.0 * m);
    let r = 1.000_001_018 * (1.0 - e * e) / (1.0 + e * libm::cos(m + c.to_radians()));
    let lon = l0 + c - 0.005_69 - 0.004_78 * libm::sin(tour(125.04 - 1934.136 * t));
    equatorial(tour(lon), 0.0, t) * r * UA
}

/// Les termes de la longitude et de la distance de la lune (Meeus, table 47.A, les plus grands) : les multiples de D, M,
/// M' et F, puis la longitude en millionniemes de degre et la distance en metres.
const LUNE_LR: [([i8; 4], f64, f64); 27] = [
    ([0, 0, 1, 0], 6_288_774.0, -20_905_355.0),
    ([2, 0, -1, 0], 1_274_027.0, -3_699_111.0),
    ([2, 0, 0, 0], 658_314.0, -2_955_968.0),
    ([0, 0, 2, 0], 213_618.0, -569_925.0),
    ([0, 1, 0, 0], -185_116.0, 48_888.0),
    ([0, 0, 0, 2], -114_332.0, -3_149.0),
    ([2, 0, -2, 0], 58_793.0, 246_158.0),
    ([2, -1, -1, 0], 57_066.0, -152_138.0),
    ([2, 0, 1, 0], 53_322.0, -170_733.0),
    ([2, -1, 0, 0], 45_758.0, -204_586.0),
    ([0, 1, -1, 0], -40_923.0, -129_620.0),
    ([1, 0, 0, 0], -34_720.0, 108_743.0),
    ([0, 1, 1, 0], -30_383.0, 104_755.0),
    ([2, 0, 0, -2], 15_327.0, 10_321.0),
    ([0, 0, 1, 2], -12_528.0, 0.0),
    ([0, 0, 1, -2], 10_980.0, 79_661.0),
    ([4, 0, -1, 0], 10_675.0, -34_782.0),
    ([0, 0, 3, 0], 10_034.0, -23_210.0),
    ([4, 0, -2, 0], 8_548.0, -21_636.0),
    ([2, 1, -1, 0], -7_888.0, 24_208.0),
    ([2, 1, 0, 0], -6_766.0, 30_824.0),
    ([1, 0, -1, 0], -5_163.0, -8_379.0),
    ([1, 1, 0, 0], 4_987.0, -16_675.0),
    ([2, -1, 1, 0], 4_036.0, -12_831.0),
    ([2, 0, 2, 0], 3_994.0, -10_445.0),
    ([4, 0, 0, 0], 3_861.0, -11_650.0),
    ([2, 0, -3, 0], 3_665.0, 14_403.0),
];
/// Ceux de la latitude (table 47.B).
const LUNE_B: [([i8; 4], f64); 18] = [
    ([0, 0, 0, 1], 5_128_122.0),
    ([0, 0, 1, 1], 280_602.0),
    ([0, 0, 1, -1], 277_693.0),
    ([2, 0, 0, -1], 173_237.0),
    ([2, 0, -1, 1], 55_413.0),
    ([2, 0, -1, -1], 46_271.0),
    ([2, 0, 0, 1], 32_573.0),
    ([0, 0, 2, 1], 17_198.0),
    ([2, 0, 1, -1], 9_266.0),
    ([0, 0, 2, -1], 8_822.0),
    ([2, -1, 0, -1], 8_216.0),
    ([2, 0, -2, -1], 4_324.0),
    ([2, 0, 1, 1], 4_200.0),
    ([2, 1, 0, -1], -3_359.0),
    ([2, -1, -1, 1], 2_463.0),
    ([2, -1, 0, 1], 2_211.0),
    ([2, -1, -1, -1], 2_065.0),
    ([0, 1, -1, -1], -1_870.0),
];

/// La longitude et la latitude de la lune sur l'ecliptique (en degres), et sa distance en metres.
fn lune_ecliptique(t: f64) -> (f64, f64, f64) {
    let l = 218.316_447_7 + 481_267.881_234_21 * t - 0.001_578_6 * t * t;
    let a = [
        tour(297.850_192_1 + 445_267.111_403_4 * t - 0.001_881_9 * t * t),
        tour(357.529_109_2 + 35_999.050_290_9 * t),
        tour(134.963_396_4 + 477_198.867_505_5 * t + 0.008_741_4 * t * t),
        tour(93.272_095_0 + 483_202.017_523_3 * t - 0.003_653_9 * t * t),
    ];
    let e = 1.0 - 0.002_516 * t;
    let arg = |k: &[i8; 4]| (0..4).map(|i| k[i] as f64 * a[i]).sum::<f64>();
    // L'orbite de la Terre s'arrondit lentement : les termes du soleil baissent avec elle.
    let part = |k: &[i8; 4]| if k[1] != 0 { e } else { 1.0 };
    let (mut sl, mut sr, mut sb) = (0.0, 0.0, 0.0);
    for (k, cl, cr) in &LUNE_LR {
        sl += cl * part(k) * libm::sin(arg(k));
        sr += cr * part(k) * libm::cos(arg(k));
    }
    for (k, c) in &LUNE_B {
        sb += c * part(k) * libm::sin(arg(k));
    }
    let a1 = tour(119.75 + 131.849 * t);
    sl += 3958.0 * libm::sin(a1) + 1962.0 * libm::sin(l.to_radians() - a[3]);
    sb += -2235.0 * libm::sin(l.to_radians());
    (l + sl * 1e-6, sb * 1e-6, 385_000_560.0 + sr)
}

/// La lune dans le ciel equatorial, vue du centre de la Terre, en metres.
pub fn lune_equatorial(jd: f64) -> DVec3 {
    let t = siecles(jd);
    let (l, b, r) = lune_ecliptique(t);
    let nutation = -0.004_78 * libm::sin(tour(125.04 - 1934.136 * t));
    equatorial(tour(l + nutation), b.to_radians(), t) * r
}

/// L'angle dont Greenwich a tourne devant les etoiles (le temps sideral), en radians.
pub fn sideral(jd: f64) -> f64 {
    let d = jd - 2_451_545.0;
    tour(280.460_618_37 + 360.985_647_366_29 * d)
}

/// Du ciel equatorial a l'espace de `globe`, qui tourne avec la Terre.
pub fn tourne(jd: f64) -> DMat3 {
    DMat3::from_rotation_z(-sideral(jd))
}

/// Une planete vue de la Terre : sa direction (le repere des etoiles), son eclat et sa couleur.
#[derive(Clone, Copy, Debug)]
pub struct Planete {
    pub nom: &'static str,
    pub dir: DVec3,
    pub magnitude: f64,
    pub couleur: [u8; 3],
}
/// Les orbites (JPL, « Approximate Positions of the Planets », de 1800 a 2050) : demi-grand axe (ua), excentricite, inclinaison, longitude
/// moyenne, longitude du perihelie et du noeud (degres) en l'an 2000, puis ce qu'elles changent par siecle.
#[rustfmt::skip]
const ORBITES: [[f64; 12]; 6] = [
    [0.38709927, 0.20563593, 7.00497902, 252.25032350, 77.45779628, 48.33076593, 0.00000037, 0.00001906, -0.00594749, 149472.67411175, 0.16047689, -0.12534081],
    [0.72333566, 0.00677672, 3.39467605, 181.97909950, 131.60246718, 76.67984255, 0.00000390, -0.00004107, -0.00078890, 58517.81538729, 0.00268329, -0.27769418],
    [1.00000261, 0.01671123, -0.00001531, 100.46457166, 102.93768193, 0.0, 0.00000562, -0.00004392, -0.01294668, 35999.37244981, 0.32327364, 0.0],
    [1.52371034, 0.09339410, 1.84969142, -4.55343205, -23.94362959, 49.55953891, 0.00001847, 0.00007882, -0.00813131, 19140.30268499, 0.44441088, -0.29257343],
    [5.20288700, 0.04838624, 1.30439695, 34.39644051, 14.72847983, 100.47390909, -0.00011607, -0.00013253, -0.00183714, 3034.74612775, 0.21252668, 0.20469106],
    [9.53667594, 0.05386179, 2.48599187, 49.95424423, 92.59887831, 113.66242448, -0.00125060, -0.00050991, 0.00193609, 1222.49362201, -0.41897216, -0.28867794],
];
/// Autour du soleil, en unites astronomiques, sur l'ecliptique.
fn autour_du_soleil(k: usize, t: f64) -> DVec3 {
    let o = &ORBITES[k];
    let [a, e, i, l, w, n] = [0, 1, 2, 3, 4, 5].map(|j| o[j] + o[j + 6] * t);
    let m = (l - w).rem_euclid(360.0).to_radians();
    let mut x = m + e * libm::sin(m);
    for _ in 0..8 {
        x -= (x - e * libm::sin(x) - m) / (1.0 - e * libm::cos(x));
    }
    let p = DVec3::new(a * (libm::cos(x) - e), a * (1.0 - e * e).sqrt() * libm::sin(x), 0.0);
    DMat3::from_rotation_z(n.to_radians()) * DMat3::from_rotation_x(i.to_radians()) * DMat3::from_rotation_z((w - n).to_radians()) * p
}
/// Les cinq planetes qu'on voit a l'oeil nu, a cet instant.
pub fn planetes(jd: f64) -> [Planete; 5] {
    let t = siecles(jd);
    let terre = autour_du_soleil(2, t);
    [(0, "Mercure", [255, 236, 214]), (1, "Venus", [255, 250, 232]), (3, "Mars", [255, 176, 120]), (4, "Jupiter", [255, 238, 210]), (5, "Saturne", [250, 226, 176])].map(|(k, nom, couleur)| {
        let p = autour_du_soleil(k, t);
        let v = p - terre;
        let (r, d) = (p.length(), v.length());
        // L'angle du soleil a la Terre, vu d'elle.
        let a = (-p).angle_between(-v).to_degrees();
        let eclat = match k {
            0 => -0.42 + 0.038 * a - 2.73e-4 * a * a + 2e-6 * a.powi(3),
            1 => -4.40 + 9e-4 * a + 2.39e-4 * a * a - 6.5e-7 * a.powi(3),
            3 => -1.52 + 0.016 * a,
            4 => -9.40 + 0.005 * a,
            _ => -9.3 + 0.044 * a,
        };
        Planete { nom, dir: (DMat3::from_rotation_x(23.439_291f64.to_radians()) * v).normalize(), magnitude: eclat + 5.0 * libm::log10(r * d), couleur }
    })
}

/// Le ciel d'un instant, dans l'espace de `globe`, en metres depuis le centre de la Terre.
#[derive(Clone, Copy, Debug)]
pub struct Ciel {
    pub jd: f64,
    pub soleil: DVec3,
    pub lune: DVec3,
}

/// Le ciel d'un jour et d'une heure du jeu, garde d'un appel a l'autre : on le lit souvent dans le meme instant.
pub fn maintenant(jour: u64, heure: f64) -> Ciel {
    thread_local!(static VU: std::cell::Cell<Option<Ciel>> = const { std::cell::Cell::new(None) });
    let jd = instant(jour, heure);
    if let Some(c) = VU.get().filter(|c| c.jd == jd) {
        return c;
    }
    let c = Ciel::du(jd);
    VU.set(Some(c));
    c
}

/// De l'ete (1) a l'hiver (-1) au nord a cet instant, sans le reste du ciel.
pub fn saison(jd: f64) -> f64 {
    (soleil_equatorial(jd).normalize().z / 0.3978).clamp(-1.0, 1.0)
}

/// Ce qu'un lieu voit d'une eclipse.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eclipse {
    /// La part du diametre du soleil que la lune cache (0 : rien, 1 et plus : tout).
    pub soleil: f64,
    /// La part du diametre de la lune dans l'ombre de la Terre.
    pub lune: f64,
}

impl Ciel {
    pub fn new(jour: u64, heure: f64) -> Ciel {
        Ciel::du(instant(jour, heure))
    }

    pub fn du(jd: f64) -> Ciel {
        let m = tourne(jd);
        Ciel { jd, soleil: m * soleil_equatorial(jd), lune: m * lune_equatorial(jd) }
    }

    /// Vers le soleil, d'ou qu'on soit sur la Terre.
    pub fn vers_le_soleil(&self) -> DVec3 {
        self.soleil.normalize()
    }

    /// Vers la lune, vue de ce point de l'espace : elle est assez proche pour qu'on ne la voie pas partout au meme endroit.
    pub fn vers_la_lune(&self, oeil: DVec3) -> DVec3 {
        (self.lune - oeil).normalize()
    }

    /// La hauteur du soleil sur l'horizon d'une direction (la verticale du lieu) : son sinus.
    pub fn hauteur(&self, haut: DVec3) -> f64 {
        haut.dot(self.vers_le_soleil())
    }

    /// L'angle dont la lune est en avance sur le soleil, en radians : 0 nouvelle, pi/2 premier quartier, pi pleine.
    pub fn age(&self) -> f64 {
        let t = siecles(self.jd);
        let (l, _, _) = lune_ecliptique(t);
        let v = tourne(self.jd).transpose() * self.soleil;
        // La longitude du soleil sur l'ecliptique.
        let e = 23.439_291f64.to_radians();
        let s = libm::atan2(v.y * libm::cos(e) + v.z * libm::sin(e), v.x);
        (l.to_radians() - s).rem_euclid(std::f64::consts::TAU)
    }

    /// La phase du jeu (0 pleine, 2 dernier quartier, 4 nouvelle, 6 premier quartier).
    pub fn phase(&self) -> usize {
        ((self.age() / std::f64::consts::TAU * 8.0 + 4.0).round() as usize) % 8
    }

    /// L'heure solaire d'une longitude (0 a l'aube, 0,25 a midi), ou en est vraiment le soleil : jamais loin de l'heure du
    /// jeu, a un quart d'heure pres selon la saison.
    pub fn heure_solaire(&self, lon: f64) -> f64 {
        let s = libm::atan2(self.soleil.y, self.soleil.x).to_degrees();
        ((lon - s) / 360.0 + 0.25).rem_euclid(1.0)
    }

    /// Les eclipses vues de ce point.
    pub fn eclipse(&self, oeil: DVec3) -> Eclipse {
        let (s, l) = (self.soleil - oeil, self.lune - oeil);
        let (rs, rl) = (R_SOLEIL / s.length(), R_LUNE / l.length());
        // Sous l'horizon, on ne voit rien.
        let leve = oeil == DVec3::ZERO || self.hauteur(oeil.normalize()) > -0.02;
        let soleil = if leve { ((rs + rl - s.angle_between(l)) / (2.0 * rs)).max(0.0) } else { 0.0 };
        // L'ombre de la Terre a la distance de la lune, un peu plus grande que la Terre : son air aussi arrete la lumiere.
        let d = self.lune.length();
        let ombre = 1.02 * (6.371e6 / d + 6.371e6 / self.soleil.length() - R_SOLEIL / self.soleil.length());
        let lune = ((ombre + R_LUNE / d - self.lune.angle_between(-self.soleil)) / (2.0 * R_LUNE / d)).max(0.0);
        Eclipse { soleil, lune }
    }

    /// De l'ete (1) a l'hiver (-1), au nord ; le contraire au sud.
    pub fn saison(&self) -> f64 {
        saison(self.jd)
    }
}

/// Le prochain lever du soleil apres cet instant, sur la verticale `haut` ; None pendant la nuit et le jour polaires.
pub fn prochain_lever(jd: f64, haut: DVec3) -> Option<f64> {
    let h = |t: f64| Ciel::du(t).hauteur(haut) - COUCHER;
    let pas = 1.0 / 96.0;
    let mut a = h(jd);
    for k in 1..=100 {
        let t = jd + k as f64 * pas;
        let b = h(t);
        if a < 0.0 && b >= 0.0 {
            let (mut bas, mut haut) = (t - pas, t);
            for _ in 0..24 {
                let m = (bas + haut) * 0.5;
                if h(m) < 0.0 { bas = m } else { haut = m }
            }
            return Some(haut);
        }
        a = b;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planete::globe;

    const GENEVE: (f64, f64) = (46.2044, 6.1432);

    /// Les planetes sont la ou on les a vues : Jupiter et Saturne se touchent presque le 21 decembre 2020, Venus passe devant le soleil le
    /// 6 juin 2012, Mars est au plus pres et au plus brillant fin aout 2003.
    #[test]
    fn les_planetes_sont_a_leur_place() {
        let p = planetes(2_459_205.25);
        let e = p[3].dir.angle_between(p[4].dir).to_degrees();
        assert!(e < 0.25, "Jupiter et Saturne : {e:.2} degres");
        let jd = 2_456_084.56;
        let e = planetes(jd)[1].dir.angle_between(soleil_equatorial(jd).normalize()).to_degrees();
        assert!(e < 0.35, "Venus et le soleil : {e:.2} degres");
        let mars = planetes(2_452_879.9)[2];
        assert!((-3.1..-2.6).contains(&mars.magnitude), "{mars:?}");
        for p in planetes(2_461_041.5) {
            println!("{:8} magnitude {:.1}", p.nom, p.magnitude);
        }
    }

    /// La verticale d'un lieu : celle de son fil a plomb (l'ellipsoide), pas la direction depuis le centre.
    fn haut(lat: f64, lon: f64) -> DVec3 {
        let (la, lo) = (lat.to_radians(), lon.to_radians());
        DVec3::new(la.cos() * lo.cos(), la.cos() * lo.sin(), la.sin())
    }

    /// L'instant ou le soleil passe l'horizon, entre deux heures de Greenwich.
    fn passe(j: (i32, u32, u32), de: f64, a: f64, lieu: (f64, f64)) -> f64 {
        let h = |t: f64| Ciel::du(julien(j.0, j.1, j.2, t)).hauteur(haut(lieu.0, lieu.1)) - COUCHER;
        let (mut x, mut y) = (de, a);
        assert!(h(x) * h(y) < 0.0);
        for _ in 0..40 {
            let m = (x + y) / 2.0;
            if h(m) * h(x) > 0.0 { x = m } else { y = m }
        }
        x
    }

    #[test]
    fn les_dates_vont_et_viennent() {
        assert_eq!(julien(2000, 1, 1, 12.0), 2_451_545.0);
        assert_eq!(julien(1957, 10, 4, 0.81 * 24.0), 2_436_116.31);
        let (a, m, j, h) = date(instant(0, 0.0));
        assert_eq!((a, m, j, h.round() as i32), (2026, 3, 20, 6));
        for k in 0..2000u64 {
            let t = instant(k, 0.3);
            let (a, m, j, h) = date(t);
            assert!((julien(a, m, j, h) - t).abs() < 1e-6);
        }
    }

    /// K1 : a Geneve, le soleil se couche a la bonne heure (de Greenwich), quatre jours de l'annee.
    #[test]
    fn le_soleil_se_couche_a_geneve() {
        for (j, vrai) in [((2026, 3, 20), 17.0 + 44.0 / 60.0), ((2026, 6, 21), 19.0 + 34.0 / 60.0), ((2026, 9, 23), 17.0 + 31.0 / 60.0), ((2026, 12, 21), 15.0 + 52.0 / 60.0)] {
            let h = passe(j, 13.0, 22.0, GENEVE);
            assert!((h - vrai).abs() < 4.0 / 60.0, "{j:?} : {h:.3} au lieu de {vrai:.3}");
        }
    }

    /// K1 : le soleil de minuit au cap Nord en juin, la nuit polaire en decembre ; l'equateur a ses douze heures.
    #[test]
    fn le_jour_et_la_nuit_polaires() {
        let nord = haut(71.17, 25.78);
        let h = |mois, jour| (0..48).map(|k| Ciel::du(julien(2026, mois, jour, k as f64 / 2.0)).hauteur(nord)).fold((1.0f64, -1.0f64), |a, v| (a.0.min(v), a.1.max(v)));
        assert!(h(6, 21).0 > 0.0 && h(12, 21).1 < 0.0);
        assert_eq!(prochain_lever(julien(2026, 12, 21, 0.0), nord), None);
        for mois in 1..=12 {
            let j = (2026, mois, 15);
            let d = passe(j, 12.0, 23.0, (0.0, 0.0)) - passe(j, 0.5, 12.0, (0.0, 0.0));
            assert!((d - 12.1).abs() < 0.05, "{mois} : {d}");
        }
    }

    /// La lune de l'exemple de Meeus (chapitre 47).
    #[test]
    fn la_lune_de_meeus() {
        let (l, b, r) = lune_ecliptique((2_448_724.5 - 2_451_545.0) / 36_525.0);
        assert!((l.rem_euclid(360.0) - 133.162_655).abs() < 0.02, "{}", l.rem_euclid(360.0));
        assert!((b + 3.229_126).abs() < 0.01 && (r / 1000.0 - 368_409.7).abs() < 60.0, "{b} {r}");
    }

    /// K2 : les treize pleines lunes de 2026, a vingt minutes pres.
    #[test]
    fn les_pleines_lunes_de_2026() {
        let vraies = [(1, 3, 10.05), (2, 1, 22.15), (3, 3, 11.63), (4, 2, 2.2), (5, 1, 17.38), (5, 31, 8.75), (6, 29, 23.95), (7, 29, 14.6), (8, 28, 4.3), (9, 26, 16.82), (10, 26, 4.2), (11, 24, 14.88), (12, 24, 1.47)];
        for (m, j, h) in vraies {
            let t = julien(2026, m, j, h);
            let ecart = (Ciel::du(t).age() - std::f64::consts::PI) / std::f64::consts::TAU * 29.53 * 24.0;
            assert!(ecart.abs() < 0.35, "{m}/{j} : {ecart} heures");
            assert_eq!(Ciel::du(t).phase(), 0);
            assert_eq!(Ciel::du(t + 14.77).phase(), 4);
        }
    }

    /// K2 : l'eclipse totale de soleil du 12 aout 2026 passe sur l'Islande et l'Espagne, pas sur le Japon ; celles de lune
    /// du 3 mars (totale) et du 28 aout (partielle).
    #[test]
    fn les_eclipses_de_2026() {
        let vu = |lat: f64, lon: f64, h: f64| Ciel::du(julien(2026, 8, 12, h)).eclipse(globe::direction_latlon(lat, lon) * globe::RAYON).soleil;
        let plus = |lat, lon| (0..360).map(|k| vu(lat, lon, 16.0 + k as f64 / 120.0)).fold(0.0, f64::max);
        assert!(plus(64.15, -21.94) > 0.98, "Reykjavik {}", plus(64.15, -21.94));
        assert!(plus(42.34, -3.70) > 0.98, "Burgos {}", plus(42.34, -3.70));
        assert!((0.85..0.99).contains(&plus(46.2, 6.14)), "Geneve {}", plus(46.2, 6.14));
        assert_eq!(plus(35.7, 139.7), 0.0);
        let lune = |m, j, h| Ciel::du(julien(2026, m, j, h)).eclipse(DVec3::ZERO).lune;
        assert!((lune(3, 3, 11.57) - 1.15).abs() < 0.05, "{}", lune(3, 3, 11.57));
        assert!((lune(8, 28, 4.22) - 0.93).abs() < 0.05, "{}", lune(8, 28, 4.22));
        assert_eq!(lune(6, 29, 23.95), 0.0);
    }

    /// K5 : au meme instant, il fait jour a Tokyo et nuit a Geneve.
    #[test]
    fn le_jour_a_tokyo_et_la_nuit_a_geneve() {
        // 6 h 45 plus tot que l'aube de Greenwich : 0 h a Geneve en gros, 8 h passees a Tokyo.
        let c = Ciel::new(1, -0.27);
        assert!(c.hauteur(haut(35.68, 139.77)) > 0.3 && c.hauteur(haut(GENEVE.0, GENEVE.1)) < -0.3);
        // Midi au soleil : la ou l'heure solaire dit 0,25.
        assert!((c.heure_solaire(0.0) - 0.73).abs() < 0.012, "{}", c.heure_solaire(0.0));
        let lever = prochain_lever(c.jd, haut(GENEVE.0, GENEVE.1)).unwrap();
        assert!((date(lever).3 - 5.6).abs() < 0.2, "{}", date(lever).3);
    }

    /// Un tour du ciel par jour sideral : une etoile revient quatre minutes plus tot chaque jour.
    #[test]
    fn les_etoiles_avancent_de_quatre_minutes() {
        let a = sideral(EPOQUE);
        let b = sideral(EPOQUE + 1.0 - 235.909 / 86_400.0);
        assert!((a - b).abs() < 1e-5, "{a} {b}");
    }
}
