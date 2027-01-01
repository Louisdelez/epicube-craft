//! L'air de la Terre (docs/plan-terre/12-air-mer-et-heure.md) : la temperature, le vent, la pression, l'humidite, les nuages et
//! la mer de chaque lieu et de chaque mois, tels que la reanalyse ERA5 les a mesures de 1990 a 2019, et les vrais cyclones.
//!
//! `donnees/air.bin` : seize grandeurs, douze mois, une grille d'un degre et demi du nord au sud depuis 180° O ; puis
//! l'altitude que ces mesures donnent au sol. `donnees/cyclones.bin` : les 4 103 cyclones de 1980 a 2025 (IBTrACS).
//!
//! Ce module dit ce qui est ordinaire (`normales`) et ou sont les cyclones ; `climat` y ajoute le temps de l'instant.
use super::{astres, globe};
use glam::DVec3;
use std::sync::OnceLock;

const L: usize = 240;
const H: usize = 121;
const N: usize = L * H;
const DEGRE: f64 = 1.5;
/// De combien l'air refroidit en montant, en degres par metre.
pub const GRADIENT: f32 = 0.0065;

fn plans() -> &'static [u8] {
    static P: OnceLock<Vec<u8>> = OnceLock::new();
    P.get_or_init(|| {
        let mut o = miniz_oxide::inflate::decompress_to_vec(include_bytes!("../../donnees/air.bin")).expect("air.bin");
        for r in o.chunks_mut(L) {
            let mut q = 0u8;
            for v in r {
                q = q.wrapping_add(*v);
                *v = q;
            }
        }
        assert_eq!(o.len(), (GRANDEURS * 12 + 1) * N);
        o
    })
}

/// Les grandeurs du fichier, dans l'ordre.
pub const GRANDEURS: usize = 16;

/// L'ordinaire d'un lieu a cette date.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Normales {
    /// La temperature moyenne ramenee au niveau de la mer, et de combien le jour et la nuit s'en ecartent.
    pub degres: f32,
    pub ecart: f32,
    /// L'humidite de l'air, en pour cent.
    pub humide: f32,
    /// Le vent moyen a dix metres du sol, vers l'est et vers le nord, et sa force moyenne, en metres par seconde.
    pub vent: [f32; 2],
    pub force: f32,
    /// La pression au niveau de la mer, en hectopascals.
    pub pression: f32,
    /// La part du ciel couverte, en pour cent.
    pub nuages: f32,
    /// La pluie d'un jour, en millimetres, et la part des jours ou il pleut, en pour cent.
    pub pluie: f32,
    pub mouille: f32,
    /// La temperature de la mer, et la part que la banquise en couvre, en pour cent.
    pub mer: f32,
    pub glace: f32,
    /// Le vent a trois mille metres (700 hPa) et a dix mille (250 hPa : le courant-jet).
    pub trois: [f32; 2],
    pub dix: [f32; 2],
    /// L'altitude du sol dans ces mesures, plus lisse que la vraie.
    pub sol: f32,
}

/// Ou l'on en est de l'annee, de 0 (1er janvier) a 1.
pub fn annee(jd: f64) -> f64 {
    let (an, _, _, _) = astres::date(jd);
    let (a, b) = (astres::julien(an, 1, 1, 0.0), astres::julien(an + 1, 1, 1, 0.0));
    (jd - a) / (b - a)
}

/// L'ordinaire d'un lieu, entre les quatre points voisins de la grille et les deux mois voisins.
pub fn normales(lat: f64, lon: f64, annee: f64) -> Normales {
    let p = plans();
    let y = ((90.0 - lat) / DEGRE).clamp(0.0, H as f64 - 1.0);
    let x = ((lon + 180.0) / DEGRE).rem_euclid(L as f64);
    let (x0, y0) = (x.floor() as usize % L, (y.floor() as usize).min(H - 2));
    let (fx, fy) = ((x - x.floor()) as f32, (y - y0 as f64) as f32);
    let cases = [(y0 * L + x0, (1.0 - fx) * (1.0 - fy)), (y0 * L + (x0 + 1) % L, fx * (1.0 - fy)), ((y0 + 1) * L + x0, (1.0 - fx) * fy), ((y0 + 1) * L + (x0 + 1) % L, fx * fy)];
    let m = annee * 12.0 - 0.5;
    let (m0, fm) = ((m.floor() as i64).rem_euclid(12) as usize, (m - m.floor()) as f32);
    let mois = [(m0, 1.0 - fm), ((m0 + 1) % 12, fm)];
    let lire = |k: usize, signe: bool| -> f32 {
        let mut s = 0.0;
        for (m, a) in mois {
            let d = (k * 12 + m) * N;
            for (c, b) in cases {
                let v = p[d + c];
                s += if signe { v as i8 as f32 } else { v as f32 } * a * b;
            }
        }
        s
    };
    let racine = lire(8, false) / 40.0;
    Normales {
        degres: lire(0, false) / 2.0 - 80.0,
        ecart: lire(1, false) / 10.0,
        humide: lire(2, false),
        vent: [lire(3, true) / 5.0, lire(4, true) / 5.0],
        force: lire(5, false) / 10.0,
        pression: lire(6, false) / 2.0 + 950.0,
        nuages: lire(7, false),
        pluie: racine * racine,
        mouille: lire(9, false),
        mer: lire(10, false) / 6.0 - 5.0,
        glace: lire(11, false),
        trois: [lire(12, true) / 2.0, lire(13, true) / 2.0],
        dix: [lire(14, true), lire(15, true)],
        sol: cases.iter().map(|(c, b)| p[GRANDEURS * 12 * N + c] as f32 * b).sum::<f32>() * 25.0,
    }
}

/// La pression de la vapeur qui sature l'air a cette temperature, en hectopascals (Magnus).
pub fn sature(t: f32) -> f32 {
    6.112 * (17.62 * t / (243.12 + t)).exp()
}

/// La pression a l'altitude `y`, quand elle vaut `mer` au niveau de la mer ou il fait `t` degres.
pub fn pression(mer: f32, t: f32, y: f32) -> f32 {
    let k = t + 273.15;
    let bas = |y: f32| mer * (1.0 - GRADIENT * y / k).max(0.05).powf(5.2559);
    if y < 11_000.0 { bas(y.max(-2_000.0)) } else { bas(11_000.0) * (-(y - 11_000.0) / 6_340.0).exp() }
}

/// Ce que ressent la peau : le vent refroidit l'air froid (l'indice de l'OTAN et d'Environnement Canada), l'humidite alourdit
/// le chaud (l'humidex). `vent` en metres par seconde.
pub fn ressenti(t: f32, vent: f32, humide: f32) -> f32 {
    let v = vent * 3.6;
    if t <= 10.0 && v > 4.8 {
        let k = v.powf(0.16);
        (13.12 + 0.6215 * t - 11.37 * k + 0.3965 * t * k).min(t)
    } else if t >= 20.0 {
        t + (0.5555 * (humide / 100.0 * sature(t) - 10.0)).max(0.0)
    } else {
        t
    }
}

/// La force d'un vent sur l'echelle de Beaufort, et son nom.
pub fn beaufort(v: f32) -> (usize, &'static str) {
    const SEUILS: [f32; 12] = [0.3, 1.6, 3.4, 5.5, 8.0, 10.8, 13.9, 17.2, 20.8, 24.5, 28.5, 32.7];
    const NOMS: [&str; 13] = ["calme", "très légère brise", "légère brise", "petite brise", "jolie brise", "bonne brise", "vent frais", "grand frais", "coup de vent", "fort coup de vent", "tempête", "violente tempête", "ouragan"];
    let b = SEUILS.iter().filter(|s| v >= **s).count();
    (b, NOMS[b])
}

// ------------------------------------------------------------------ les cyclones

struct Cyclone {
    nom: String,
    /// Les heures, par six, depuis le 1er janvier 1980.
    debut: u32,
    /// La latitude, la longitude, le vent en noeuds et la pression (0 : inconnue), toutes les six heures.
    points: Vec<(f32, f32, u8, u16)>,
}

/// La premiere annee et le nombre d'annees des cyclones : la partie les rejoue l'une apres l'autre, de 1980 pour 2026.
const PREMIERE: i32 = 1980;
const ANNEES: i32 = 46;

fn tous() -> &'static [Cyclone] {
    static T: OnceLock<Vec<Cyclone>> = OnceLock::new();
    T.get_or_init(|| {
        let o = miniz_oxide::inflate::decompress_to_vec(include_bytes!("../../donnees/cyclones.bin")).expect("cyclones.bin");
        let mut p = 4;
        let mut v = Vec::new();
        for _ in 0..u32::from_le_bytes([o[0], o[1], o[2], o[3]]) {
            let n = o[p] as usize;
            // « KATRINA » se dit Katrina.
            let nom: String = String::from_utf8_lossy(&o[p + 1..p + 1 + n]).chars().enumerate().map(|(k, c)| if k == 0 { c } else { c.to_ascii_lowercase() }).collect();
            p += 1 + n;
            let debut = u32::from_le_bytes([o[p], o[p + 1], o[p + 2], o[p + 3]]);
            let n = o[p + 4] as usize;
            p += 5;
            let (mut a, mut b) = (0i32, 0i32);
            let points = o[p..p + n * 6]
                .chunks(6)
                .map(|c| {
                    a += i16::from_le_bytes([c[0], c[1]]) as i32;
                    b += i16::from_le_bytes([c[2], c[3]]) as i32;
                    (a as f32 / 20.0, b as f32 / 20.0 - 180.0, c[4], if c[5] > 0 { c[5] as u16 + 850 } else { 0 })
                })
                .collect();
            p += n * 6;
            v.push(Cyclone { nom, debut, points });
        }
        v.sort_by_key(|c| c.debut);
        v
    })
}

/// Un cyclone a un instant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oeil {
    pub nom: &'static str,
    pub lat: f64,
    pub lon: f64,
    /// Son vent le plus fort, en metres par seconde, et la pression en son centre.
    pub vent: f32,
    pub pression: f32,
    /// A combien de metres de l'oeil ce vent souffle.
    pub rayon: f64,
    /// Ou il est, sur la boule.
    pub d: DVec3,
}

impl Oeil {
    /// Un petit oeil n'empeche pas de larges bandes : ce que vaut, pour elles, une distance comptee en rayons.
    pub fn etale(&self) -> f64 {
        (self.rayon * PORTEE / LARGE).min(1.0)
    }

    /// Ou en sont ses deux bandes en spirale, qui tournent dans son sens (1 au nord, -1 au sud).
    pub fn phase(&self, jd: f64) -> (f64, f64) {
        let s = if self.lat >= 0.0 { 1.0 } else { -1.0 };
        ((jd * 9.0 * s).rem_euclid(std::f64::consts::TAU), s)
    }

    /// L'air de son oeil est calme et clair.
    pub fn ouvert(&self) -> bool {
        self.vent > 33.0
    }
}

/// Les cyclones de cet instant : ceux de la meme date, quarante-six ans plus tot (puis l'on recommence).
pub fn cyclones(jd: f64) -> std::rc::Rc<Vec<Oeil>> {
    thread_local!(static VUS: std::cell::RefCell<(f64, std::rc::Rc<Vec<Oeil>>)> = std::cell::RefCell::new((f64::NAN, Default::default())));
    VUS.with_borrow_mut(|v| {
        if v.0 != jd {
            *v = (jd, std::rc::Rc::new(chercher(jd)));
        }
        v.1.clone()
    })
}

fn chercher(jd: f64) -> Vec<Oeil> {
    let (an, mois, jour, h) = astres::date(jd);
    let vieux = PREMIERE + (an - PREMIERE).rem_euclid(ANNEES);
    let t = (astres::julien(vieux, mois, jour, h) - astres::julien(PREMIERE, 1, 1, 0.0)) * 4.0;
    let tous = tous();
    let k = tous.partition_point(|c| c.debut as f64 <= t);
    let mut v = Vec::new();
    for c in tous[..k].iter().rev().take_while(|c| c.debut as f64 > t - 256.0) {
        let q = t - c.debut as f64;
        let i = q as usize;
        if i + 1 >= c.points.len() {
            continue;
        }
        let f = q - i as f64;
        let (a, b) = (c.points[i], c.points[i + 1]);
        let d = globe::direction_latlon(a.0 as f64, a.1 as f64).lerp(globe::direction_latlon(b.0 as f64, b.1 as f64), f).normalize();
        let (lat, lon) = globe::latlon(d);
        // Un noeud vaut 0,514 m/s. Il nait et meurt en douceur.
        let bout = (q / 2.0).min((c.points.len() - 1) as f64 - q).min(1.0) as f32;
        let vent = (a.2 as f32 + (b.2 as f32 - a.2 as f32) * f as f32) * 0.5144 * bout;
        if vent < 8.0 {
            continue;
        }
        let creux = |p: u16, v: u8| if p > 0 { p as f32 } else { 1010.0 - (v as f32 / 6.0).powf(1.55) };
        let pression = creux(a.3, a.2) + (creux(b.3, b.2) - creux(a.3, a.2)) * f as f32;
        // Les plus forts ont l'oeil serre, ceux des hautes latitudes l'ont large.
        let rayon = (62.0 - vent as f64 * 0.62 + (lat.abs() - 15.0).max(0.0) * 1.3).clamp(18.0, 90.0) * 1000.0;
        v.push(Oeil { nom: &c.nom, lat, lon, vent, pression, rayon, d });
    }
    v
}

/// Ce qu'un cyclone fait en un point.
#[derive(Clone, Copy, Debug)]
pub struct Prise {
    pub oeil: Oeil,
    /// A combien de metres de son centre on est.
    pub loin: f64,
    /// Son vent ici, vers l'est et vers le nord, et de combien il baisse la pression.
    pub vent: [f32; 2],
    pub creux: f32,
    /// Il y pleut : sous le mur de l'oeil, et sous ses bandes en spirale ; et sa part de nuages.
    pub pluie: bool,
    pub nuages: f32,
    /// On est dans l'oeil : le ciel bleu et l'air calme, au milieu.
    pub dedans: bool,
}

/// Jusqu'ou un cyclone se sent : quatorze rayons de son vent le plus fort, et jamais moins de cinq cent cinquante kilometres.
const PORTEE: f64 = 14.0;
const LARGE: f64 = 550_000.0;

/// Le cyclone qui tient ce lieu, s'il y en a un.
pub fn cyclone(d: DVec3, jd: f64) -> Option<Prise> {
    // Le plus proche, compte en rayons : deux cyclones se cotoient souvent.
    let pres = |o: &Oeil| o.d.angle_between(d) / o.rayon;
    let o = *cyclones(jd).iter().filter(|o| o.d.dot(d) > 0.9).min_by(|a, b| pres(a).total_cmp(&pres(b)))?;
    let loin = o.d.angle_between(d) * globe::RAYON;
    let r = loin / o.rayon;
    let q = r * o.etale();
    if q > PORTEE {
        return None;
    }
    let bord = ((PORTEE - q) / 4.0).clamp(0.0, 1.0);
    let v = o.vent * (if r < 1.0 { r * r.sqrt() } else { r.powf(-0.62) } * bord) as f32;
    // Il tourne dans le sens contraire des aiguilles d'une montre au nord, dans l'autre au sud, et rentre un peu.
    let [est, sud] = globe::est_sud(d);
    let dehors = (d - o.d * o.d.dot(d)).try_normalize().unwrap_or(est);
    let (e, n) = (dehors.dot(est), -dehors.dot(sud));
    let (phase, s) = o.phase(jd);
    let (t, i) = (v * 0.94, v * 0.34);
    let vent = [(-n * s) as f32 * t - e as f32 * i, (e * s) as f32 * t - n as f32 * i];
    let dedans = o.ouvert() && r < 0.45;
    // Deux bandes en spirale, qui tournent.
    let bande = libm::sin(libm::atan2(n, e) * 2.0 * s + (r.max(0.3)).ln() * 5.0 - phase);
    let pluie = !dedans && (r < 1.9 || q < 7.0 && bande > 0.1 + q * 0.1);
    // Une nappe pleine autour du mur, puis des bras (`ciel.wgsl` refait le meme calcul).
    let nuages = if dedans { 0.1 } else { ((8.0 - q) / 3.0 + 0.8 * bande * ((q - 2.0) / 3.0).clamp(0.0, 1.0)).clamp(0.0, 1.0) as f32 };
    Some(Prise { oeil: o, loin, vent, creux: (1010.0 - o.pression).max(0.0) * (1.0 / (1.0 + r * r * 0.5)) as f32, pluie, nuages, dedans })
}

/// Le nom de sa force (l'echelle de Saffir et Simpson), selon la mer ou il est.
pub fn titre(o: &Oeil) -> String {
    let nom = if o.nom.is_empty() { "sans nom" } else { o.nom };
    let quoi = if o.vent < 17.5 {
        "Dépression tropicale"
    } else if o.vent < 33.0 {
        "Tempête tropicale"
    } else if o.lat > 0.0 && (100.0..180.0).contains(&o.lon) {
        "Typhon"
    } else if o.lat > 0.0 && !(30.0..100.0).contains(&o.lon) {
        "Ouragan"
    } else {
        "Cyclone"
    };
    let c = [33.0, 43.0, 50.0, 58.0, 70.0].iter().filter(|s| o.vent >= **s).count();
    if c > 0 { format!("{quoi} {nom} (catégorie {c})") } else { format!("{quoi} {nom}") }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les moyennes sont celles des vrais lieux.
    #[test]
    fn chaque_lieu_a_ses_normales() {
        let la = |la: f64, lo: f64, m: f64| normales(la, lo, (m - 0.5) / 12.0);
        let t = |n: Normales, y: f32| n.degres - GRADIENT * y;
        for (n, lat, lon, y, jan, juil) in [("Geneve", 46.2, 6.1, 400.0, 2.0, 20.0), ("Yakoutsk", 62.0, 129.7, 100.0, -36.0, 19.0), ("Manaus", -3.1, -60.0, 60.0, 26.5, 27.0), ("Tokyo", 35.7, 139.7, 20.0, 5.0, 26.0), ("New York", 40.7, -74.0, 10.0, 1.0, 25.0), ("Vostok", -78.5, 106.8, 3480.0, -32.0, -66.0), ("Le Cap", -33.9, 18.5, 20.0, 21.0, 13.0), ("Le Caire", 30.0, 31.2, 20.0, 14.0, 29.0)] {
            let (a, b) = (t(la(lat, lon, 1.0), y), t(la(lat, lon, 7.0), y));
            println!("{n} : janvier {a:.1} (vrai {jan}), juillet {b:.1} (vrai {juil})");
            assert!((a - jan).abs() < 5.0 && (b - juil).abs() < 5.0, "{n} {a} {b}");
        }
        let (ete, hiver) = (la(20.0, 79.0, 7.0), la(20.0, 79.0, 1.0));
        assert!(ete.pluie > 6.0 && hiver.pluie < 1.0 && ete.humide > hiver.humide, "mousson {ete:?} {hiver:?}");
        // Les alizes vont vers l'ouest, les quarantiemes vers l'est, le jet passe sur le Japon, la banquise au pole.
        assert!(la(15.0, -40.0, 1.0).vent[0] < -4.0 && la(-50.0, 80.0, 1.0).vent[0] > 6.0);
        assert!(la(35.0, 140.0, 1.0).dix[0] > 45.0);
        assert!(la(88.0, 0.0, 2.0).glace > 85.0 && la(45.0, -30.0, 2.0).glace == 0.0);
        assert!(la(5.0, 160.0, 7.0).mer > 28.0 && la(70.0, 0.0, 1.0).mer < 8.0);
    }

    #[test]
    fn l_air_se_ressent() {
        assert!((ressenti(-20.0, 10.0, 60.0) + 34.0).abs() < 2.0 && ressenti(35.0, 1.0, 70.0) > 48.0 && ressenti(15.0, 9.0, 90.0) == 15.0);
        assert!((pression(1013.0, 15.0, 8849.0) - 314.0).abs() < 8.0 && pression(1013.0, 15.0, 0.0) == 1013.0 && pression(1013.0, 15.0, 100_000.0) < 0.01);
        assert_eq!((beaufort(0.1).0, beaufort(12.0).0, beaufort(40.0).1), (0, 6, "ouragan"));
    }

    /// Les cyclones naissent en leur saison, tournent dans leur sens, et leur oeil est calme.
    #[test]
    fn les_vrais_cyclones_passent() {
        assert_eq!(tous().len(), 4103);
        let n = |mois: u32, nord: bool| -> usize { (0..46).map(|a| cyclones(astres::julien(2026 + a, mois, 5, 0.0)).iter().filter(|o| (o.lat > 0.0) == nord).count()).sum() };
        assert!(n(9, true) > 5 * n(2, true).max(1) && n(2, false) > 5 * n(9, false).max(1), "{} {} {} {}", n(9, true), n(2, true), n(2, false), n(9, false));
        // Katrina (2005) revient en 2051, le 28 aout, au milieu du golfe du Mexique.
        let jd = astres::julien(2051, 8, 28, 18.0);
        let k = *cyclones(jd).iter().find(|o| o.nom == "Katrina").expect("Katrina");
        assert!((k.lat - 26.3).abs() < 0.3 && (k.lon + 88.6).abs() < 0.4 && k.vent > 70.0, "{k:?}");
        assert_eq!(titre(&k), "Ouragan Katrina (catégorie 5)");
        let a = |dlat: f64| cyclone(globe::direction_latlon(k.lat + dlat, k.lon), jd).unwrap();
        let (oeil, mur, loin) = (a(0.0), a(k.rayon / 111_195.0), a(4.0));
        assert!(oeil.dedans && !oeil.pluie && oeil.vent[0].hypot(oeil.vent[1]) < 2.0);
        // Au nord de l'oeil, le vent va vers l'ouest.
        assert!(mur.pluie && mur.vent[0] < -60.0 && mur.creux > loin.creux && loin.vent[0] > mur.vent[0], "{mur:?} {loin:?}");
        assert!(cyclone(globe::direction_latlon(46.0, 6.0), jd).is_none());
        // Une nappe pleine autour du mur ; plus loin, deux bras et du ciel entre eux.
        let autour = |q: f64| {
            let r = q / k.etale() * k.rayon / globe::RAYON;
            let [est, sud] = globe::est_sud(k.d);
            (0..72).map(|i| (i as f64 * 5.0).to_radians()).map(|a| cyclone((k.d + (est * a.cos() + sud * a.sin()) * r.tan()).normalize(), jd).unwrap().nuages).fold((1.0f32, 0.0f32), |m, n| (m.0.min(n), m.1.max(n)))
        };
        assert!(autour(2.0).0 > 0.95 && autour(6.5).0 < 0.1 && autour(6.5).1 > 0.9, "{:?} {:?}", autour(2.0), autour(6.5));
    }
}
