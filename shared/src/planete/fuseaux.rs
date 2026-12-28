//! Les vrais fuseaux horaires (docs/plan-terre/12-air-mer-et-heure.md) : l'heure legale de chaque lieu, heure d'ete comprise.
//!
//! `donnees/fuseaux.bin` : les regles de l'IANA (celles de 2026 et d'apres, au format POSIX, plus les dates qu'aucune regle
//! ne dit), le fuseau de chaque pays des vraies frontieres et, pour ceux qui en ont plusieurs, une grille d'un vingtieme de
//! degre. En haute mer, l'heure nautique : un fuseau tous les quinze degres.
use super::pays;
use std::sync::OnceLock;

/// Un fuseau : son rang dans le fichier ou, en mer, `MER` plus son avance en heures.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Fuseau(i16);
const MER: i16 = 1000;
/// Le cote d'une case de la grille, en degres.
const PAS: f64 = 0.05;

/// Quand on change d'heure : le mois, la semaine (5 : la derniere) et le jour de la semaine, ou le jour de l'annee ; puis
/// l'heure, en secondes.
#[derive(Clone, Copy, Debug)]
enum Date {
    Semaine(u32, u32, u32),
    Jour(i64),
}

#[derive(Debug)]
struct Regle {
    /// L'avance sur Greenwich, en secondes, et son nom.
    hiver: (i32, String),
    ete: Option<(i32, String, [(Date, i64); 2])>,
    /// (depuis cette seconde, l'avance, l'heure d'ete, son nom), tant que la regle ne suffit pas.
    dates: Vec<(i64, i32, bool, String)>,
}

struct Pays {
    premier: u16,
    /// La premiere ligne de sa grille, et ses lignes : (premiere colonne, fuseau) a chaque changement.
    haut: usize,
    lignes: Vec<Vec<(u16, u16)>>,
}

struct Lus {
    noms: Vec<String>,
    regles: Vec<Regle>,
    /// Les stations de l'Antarctique : elles vivent a l'heure de ceux qui les ravitaillent.
    stations: Vec<(f64, f64, u16)>,
    pays: Vec<Pays>,
}

/// L'heure legale d'un lieu a un instant.
#[derive(Clone, Debug, PartialEq)]
pub struct Heure {
    pub an: i32,
    pub mois: u32,
    pub jour: u32,
    pub h: u32,
    pub min: u32,
    /// L'avance sur Greenwich, en minutes.
    pub avance: i32,
    pub ete: bool,
}

fn lus() -> &'static Lus {
    static L: OnceLock<Lus> = OnceLock::new();
    L.get_or_init(|| lire(include_bytes!("../../donnees/fuseaux.bin")).expect("fuseaux.bin"))
}

fn lire(f: &[u8]) -> Option<Lus> {
    let o = miniz_oxide::inflate::decompress_to_vec(f).ok()?;
    let mut p = 0;
    let mut pris = |n: usize| {
        let s = o.get(p..p + n);
        p += n;
        s
    };
    let deux = |s: &[u8]| u16::from_le_bytes([s[0], s[1]]);
    let (mut noms, mut regles) = (Vec::new(), Vec::new());
    for _ in 0..deux(pris(2)?) {
        let mut mots = [const { String::new() }; 3];
        for m in &mut mots {
            let n = deux(pris(2)?) as usize;
            *m = String::from_utf8(pris(n)?.to_vec()).ok()?;
        }
        regles.push(regle(&mots[1], &mots[2])?);
        noms.push(std::mem::take(&mut mots[0]));
    }
    let mut stations = Vec::new();
    for _ in 0..pris(1)?[0] {
        let s = pris(6)?;
        stations.push((deux(s) as i16 as f64 / 100.0, deux(&s[2..]) as i16 as f64 / 100.0, deux(&s[4..])));
    }
    let mut pays = Vec::new();
    for _ in 0..deux(pris(2)?) {
        let s = pris(6)?;
        let (premier, haut, n) = (deux(s), deux(&s[2..]) as usize, deux(&s[4..]));
        let mut lignes = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let c = pris(1)?[0] as usize;
            lignes.push(pris(c * 4)?.chunks(4).map(|x| (deux(x), deux(&x[2..]))).collect());
        }
        pays.push(Pays { premier, haut, lignes });
    }
    Some(Lus { noms, regles, stations, pays })
}

/// Lit une regle POSIX (« CET-1CEST,M3.5.0,M10.5.0/3 ») et les dates qui la precedent.
fn regle(posix: &str, dates: &str) -> Option<Regle> {
    fn nom(s: &str) -> (&str, &str) {
        if let Some(r) = s.strip_prefix('<') {
            return r.split_once('>').unwrap_or((r, ""));
        }
        s.split_at(s.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(s.len()))
    }
    fn duree(s: &str) -> Option<(i64, &str)> {
        let (moins, s) = match s.as_bytes().first()? {
            b'-' => (-1, &s[1..]),
            b'+' => (1, &s[1..]),
            _ => (1, s),
        };
        let (d, reste) = s.split_at(s.find(|c: char| !c.is_ascii_digit() && c != ':').unwrap_or(s.len()));
        let mut t = 0;
        for (v, k) in d.split(':').zip([3600, 60, 1]) {
            t += v.parse::<i64>().ok()? * k;
        }
        Some((moins * t, reste))
    }
    fn quand(s: &str) -> Option<(Date, i64)> {
        let (d, h) = s.split_once('/').unwrap_or((s, "2"));
        let jour = if let Some(m) = d.strip_prefix('M') {
            let v: Vec<u32> = m.split('.').filter_map(|x| x.parse().ok()).collect();
            Date::Semaine(*v.first()?, *v.get(1)?, *v.get(2)?)
        } else {
            // « J60 » ne compte pas le 29 fevrier ; aucun fuseau d'aujourd'hui n'a l'autre forme.
            Date::Jour(d.trim_start_matches('J').parse().ok()?)
        };
        Some((jour, duree(h)?.0))
    }
    let (base, regles) = posix.split_once(',').unwrap_or((posix, ""));
    let (n, reste) = nom(base);
    let (d, reste) = duree(reste)?;
    let hiver = (-d as i32, n.to_string());
    let ete = if reste.is_empty() {
        None
    } else {
        let (n, reste) = nom(reste);
        let avance = if reste.is_empty() { hiver.0 + 3600 } else { -duree(reste)?.0 as i32 };
        let (a, b) = regles.split_once(',')?;
        Some((avance, n.to_string(), [quand(a)?, quand(b)?]))
    };
    let dates = dates
        .split(';')
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let c: Vec<&str> = s.split(',').collect();
            Some((c[0].parse().ok()?, c.get(1)?.parse().ok()?, *c.get(2)? == "1", c.get(3)?.to_string()))
        })
        .collect();
    Some(Regle { hiver, ete, dates })
}

/// Les jours du 1er janvier 1970 a cette date.
fn jours(an: i32, mois: u32, jour: u32) -> i64 {
    (super::astres::julien(an, mois, jour, 0.0) - 2_440_587.5).round() as i64
}

impl Date {
    /// La seconde de cette date, cette annee-la, a minuit de l'heure du lieu.
    fn en(self, an: i32) -> i64 {
        let j = match self {
            Date::Jour(n) => jours(an, 1, 1) + n - 1 + (n >= 60 && jours(an, 3, 1) - jours(an, 2, 1) == 29) as i64,
            Date::Semaine(m, s, d) => {
                let un = jours(an, m, 1);
                // Le 1er janvier 1970 etait un jeudi.
                let premier = un + (d as i64 - (un + 4)).rem_euclid(7);
                let fin = if m == 12 { jours(an + 1, 1, 1) } else { jours(an, m + 1, 1) };
                let mut j = premier + (s as i64 - 1) * 7;
                while j >= fin {
                    j -= 7;
                }
                j
            }
        };
        j * 86_400
    }
}

impl Regle {
    /// L'avance en secondes, l'heure d'ete, et le nom, a cette seconde de Greenwich.
    fn a(&self, t: i64) -> (i32, bool, &str) {
        if self.dates.last().is_some_and(|d| t < d.0) {
            let k = self.dates.partition_point(|d| d.0 <= t).max(1) - 1;
            let d = &self.dates[k];
            return (d.1, d.2, &d.3);
        }
        if let Some((avance, nom, [debut, fin])) = &self.ete {
            let an = super::astres::date(2_440_587.5 + (t + self.hiver.0 as i64) as f64 / 86_400.0).0;
            let (a, b) = (debut.0.en(an) + debut.1 - self.hiver.0 as i64, fin.0.en(an) + fin.1 - *avance as i64);
            // Au sud, l'ete passe d'une annee a l'autre.
            if if a < b { t >= a && t < b } else { t >= a || t < b } {
                return (*avance, *avance > self.hiver.0, nom);
            }
        }
        (self.hiver.0, false, &self.hiver.1)
    }
}

/// Le fuseau d'un lieu.
pub fn fuseau(lat: f64, lon: f64) -> Fuseau {
    let lon = (lon + 180.0).rem_euclid(360.0) - 180.0;
    let l = lus();
    let mer = Fuseau(MER + (lon / 15.0).round() as i16);
    // Autour d'une station de l'Antarctique, la sienne ; ailleurs sur le continent, personne ne l'a fixee.
    if lat < -60.0 {
        let d = |s: &(f64, f64, u16)| super::globe::direction_latlon(lat, lon).dot(super::globe::direction_latlon(s.0, s.1));
        return l.stations.iter().max_by(|a, b| d(a).total_cmp(&d(b))).filter(|s| d(s) > (300_000.0 / super::globe::RAYON).cos()).map_or(mer, |s| Fuseau(s.2 as i16));
    }
    let Some(p) = pays::frontieres().map(|n| n.numero(lat, lon)).filter(|n| *n > 0).and_then(|n| l.pays.get(n as usize)).filter(|p| p.premier > 0) else { return mer };
    if p.lignes.is_empty() {
        return Fuseau(p.premier as i16);
    }
    let r = (((90.0 - lat) / PAS) as usize).clamp(p.haut, p.haut + p.lignes.len() - 1) - p.haut;
    let c = ((lon + 180.0) / PAS) as u16;
    // Sa ligne ; au large d'une ile, la plus proche qui en ait.
    let ligne = (0..8).flat_map(|d| [r.checked_sub(d), Some(r + d)]).flatten().filter_map(|k| p.lignes.get(k)).find(|l| !l.is_empty());
    Fuseau(ligne.map_or(p.premier, |l| l[l.partition_point(|x| x.0 <= c).max(1) - 1].1) as i16)
}

impl Fuseau {
    /// Son nom de l'IANA ; rien en haute mer.
    pub fn nom(self) -> &'static str {
        lus().noms.get(self.0 as usize).map_or("", |n| n)
    }

    pub fn en_mer(self) -> bool {
        self.0 >= MER / 2
    }

    /// L'avance sur Greenwich, en minutes, et si c'est l'heure d'ete, a cet instant (jour julien).
    pub fn avance(self, jd: f64) -> (i32, bool) {
        match lus().regles.get(self.0 as usize) {
            Some(r) if !self.en_mer() => {
                let a = r.a(((jd - 2_440_587.5) * 86_400.0).round() as i64);
                (a.0 / 60, a.1)
            }
            _ => ((self.0 - MER) as i32 * 60, false),
        }
    }

    pub fn heure(self, jd: f64) -> Heure {
        let (avance, ete) = self.avance(jd);
        // A la minute pleine : un quart de seconde d'avance contre les arrondis.
        let (an, mois, jour, h) = super::astres::date(jd + avance as f64 / 1440.0 + 3e-6);
        let m = ((h * 60.0) as u32).min(1439);
        Heure { an, mois, jour, h: m / 60, min: m % 60, avance, ete }
    }
}

/// « UTC+5:30 ».
pub fn ecart(avance: i32) -> String {
    let (h, m) = (avance.abs() / 60, avance.abs() % 60);
    match (avance, m) {
        (0, _) => "UTC".into(),
        (a, 0) => format!("UTC{}{h}", if a < 0 { '-' } else { '+' }),
        (a, _) => format!("UTC{}{h}:{m:02}", if a < 0 { '-' } else { '+' }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planete::astres::julien;

    /// Chaque ville a son heure d'hiver et son heure d'ete, telles que l'IANA les donne.
    #[test]
    fn chaque_ville_a_son_heure() {
        let (jan, juil) = (julien(2027, 1, 15, 12.0), julien(2027, 7, 15, 12.0));
        for (n, la, lo, nom, hiver, ete) in [
            ("Geneve", 46.2, 6.15, "Europe/Zurich", 60, 120),
            ("Tokyo", 35.68, 139.69, "Asia/Tokyo", 540, 540),
            ("New York", 40.71, -74.0, "America/New_York", -300, -240),
            ("Chicago", 41.88, -87.63, "America/Chicago", -360, -300),
            ("Denver", 39.74, -104.99, "America/Denver", -420, -360),
            ("Phoenix", 33.45, -112.07, "America/Phoenix", -420, -420),
            ("Los Angeles", 34.05, -118.24, "America/Los_Angeles", -480, -420),
            ("Anchorage", 61.2, -149.9, "America/Anchorage", -540, -480),
            ("Honolulu", 21.3, -157.85, "Pacific/Honolulu", -600, -600),
            ("Delhi", 28.6, 77.2, "Asia/Kolkata", 330, 330),
            ("Katmandou", 27.7, 85.3, "Asia/Kathmandu", 345, 345),
            ("Urumqi", 43.8, 87.6, "Asia/Shanghai", 480, 480),
            ("Sydney", -33.87, 151.2, "Australia/Sydney", 660, 600),
            ("Adelaide", -34.93, 138.6, "Australia/Adelaide", 630, 570),
            ("Vladivostok", 43.1, 131.9, "Asia/Vladivostok", 600, 600),
            ("Moscou", 55.75, 37.6, "Europe/Moscow", 180, 180),
            ("Sao Paulo", -23.55, -46.63, "America/Sao_Paulo", -180, -180),
            ("Manaus", -3.1, -60.0, "America/Cuiaba", -240, -240),
            ("La Reunion", -21.1, 55.5, "Indian/Reunion", 240, 240),
            ("Paris", 48.85, 2.35, "Europe/Paris", 60, 120),
            ("Teheran", 35.7, 51.4, "Asia/Tehran", 210, 210),
            ("Vancouver", 49.25, -123.1, "America/Vancouver", -420, -420),
            ("Atlantique", 40.0, -40.0, "", -180, -180),
            ("McMurdo", -77.85, 166.7, "Antarctica/McMurdo", 780, 720),
        ] {
            let f = fuseau(la, lo);
            assert_eq!((f.nom(), f.avance(jan).0, f.avance(juil).0), (nom, hiver, ete), "{n}");
        }
    }

    /// L'heure change a la bonne minute, et la date suit.
    #[test]
    fn on_change_d_heure_a_la_minute() {
        let z = fuseau(46.2, 6.15);
        // Le dernier dimanche de mars 2026 est le 29, et d'octobre le 25 : a une heure a Greenwich.
        let a = |m, j, h: f64| z.heure(julien(2026, m, j, h));
        assert_eq!((a(3, 29, 0.99).h, a(3, 29, 1.0).h, a(3, 29, 1.0).ete), (1, 3, true));
        assert_eq!((a(10, 25, 0.99).h, a(10, 25, 1.0).h, a(10, 25, 1.0).ete), (2, 2, false));
        // A Tokyo, c'est deja demain.
        let t = fuseau(35.68, 139.69).heure(julien(2026, 12, 31, 20.5));
        assert_eq!((t.an, t.mois, t.jour, t.h, t.min), (2027, 1, 1, 5, 30));
        assert_eq!([ecart(330), ecart(-420), ecart(0)], ["UTC+5:30", "UTC-7", "UTC"]);
    }

    /// Toutes les regles se lisent, et aucune ne sort de ce qui existe sur Terre.
    #[test]
    fn toutes_les_regles_se_lisent() {
        for (n, r) in lus().noms.iter().zip(&lus().regles) {
            for m in 1..=12 {
                let a = r.a(((julien(2028, m, 10, 0.0) - 2_440_587.5) * 86_400.0) as i64);
                assert!((-43_200..=50_400).contains(&a.0) && a.0 % 900 == 0, "{n} {a:?}");
            }
        }
    }
}
