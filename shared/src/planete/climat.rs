//! Le temps qu'il fait sur la Terre (lot K6 du plan, `docs/plan-terre/06-interieur-ciel.md`) : la pluie, la neige, l'orage,
//! les nuages et la temperature d'un lieu, a une date. Rien ne se retient : tout se calcule du lieu, de son milieu et de
//! l'instant, donc le serveur et les joueurs disent la meme chose.
//!
//! De grandes perturbations de quelques centaines de kilometres derivent vers l'est et se deforment d'un jour a l'autre.
//! Chaque milieu en prend sa part : la moitie du temps sous l'equateur, presque jamais au Sahara.
use super::astres::Ciel;
use super::globe;
use super::milieu::{self, Milieu, MILIEUX};
use crate::util::noise3;
use glam::DVec3;

/// Le climat d'un milieu : la temperature moyenne de son ete et de son hiver a l'altitude `y` (en metres), et la part du
/// temps ou il y pleut (ou neige), sur 1000, en ete et en hiver.
struct Climat {
    ete: f32,
    hiver: f32,
    y: f32,
    pluie: [f32; 2],
}
const fn c(ete: f32, hiver: f32, y: f32, pluie_ete: f32, pluie_hiver: f32) -> Climat {
    Climat { ete, hiver, y, pluie: [pluie_ete, pluie_hiver] }
}

/// Au rang de `milieu`.
static CLIMATS: [Climat; MILIEUX] = [
    c(1.0, -24.0, 0.0, 160.0, 140.0),    // MER_POLAIRE
    c(10.0, 3.0, 0.0, 200.0, 260.0),     // MER_FROIDE
    c(20.0, 10.0, 0.0, 120.0, 200.0),    // MER_TEMPEREE
    c(28.0, 25.0, 0.0, 160.0, 120.0),    // MER_CHAUDE
    c(27.0, 26.0, 100.0, 330.0, 260.0),  // AMAZONIE
    c(25.0, 24.0, 400.0, 300.0, 240.0),  // CONGO
    c(27.0, 26.0, 100.0, 320.0, 300.0),  // JUNGLE_ASIE
    c(25.0, 21.0, 800.0, 260.0, 20.0),   // CERRADO
    c(27.0, 23.0, 800.0, 220.0, 20.0),   // SAVANE
    c(28.0, 20.0, 200.0, 380.0, 15.0),   // MOUSSON
    c(30.0, 24.0, 100.0, 260.0, 10.0),   // SAVANE_AUSTRALE
    c(35.0, 14.0, 300.0, 2.0, 4.0),      // SAHARA
    c(27.0, 13.0, 1000.0, 60.0, 5.0),    // KALAHARI
    c(30.0, 13.0, 400.0, 25.0, 12.0),    // OUTBACK
    c(32.0, 12.0, 300.0, 25.0, 20.0),    // SONORA
    c(23.0, -1.0, 1400.0, 25.0, 60.0),   // GRAND_BASSIN
    c(26.0, 1.0, 1200.0, 40.0, 45.0),    // PLATEAU_ROUGE
    c(20.0, 13.0, 500.0, 0.3, 1.0),      // ATACAMA
    c(24.0, -12.0, 900.0, 30.0, 12.0),   // GOBI
    c(31.0, 24.0, 300.0, 120.0, 2.0),    // SAHEL
    c(22.0, -10.0, 300.0, 80.0, 80.0),   // STEPPE
    c(25.0, -4.0, 700.0, 100.0, 60.0),   // GRANDES_PLAINES
    c(15.0, 3.0, 300.0, 50.0, 90.0),     // PATAGONIE
    c(28.0, 12.0, 200.0, 50.0, 50.0),    // BUSH
    c(29.0, 21.0, 500.0, 230.0, 12.0),   // DECCAN
    c(25.0, 9.0, 100.0, 25.0, 150.0),    // MEDITERRANEE
    c(22.0, 10.0, 200.0, 4.0, 140.0),    // CALIFORNIE
    c(18.0, 4.0, 150.0, 150.0, 210.0),   // EUROPE_OUEST
    c(20.0, -3.0, 200.0, 140.0, 150.0),  // EUROPE_EST
    c(15.0, -2.0, 1000.0, 210.0, 190.0), // ALPES_MONTAGNE
    c(11.0, -5.0, 1700.0, 220.0, 200.0), // ALPES_SUBALPINES
    c(26.0, 6.0, 100.0, 200.0, 90.0),    // JAPON_SUD
    c(21.0, -4.0, 100.0, 150.0, 260.0),  // JAPON_NORD
    c(27.0, 7.0, 200.0, 220.0, 130.0),   // CHINE
    c(22.0, -16.0, 250.0, 180.0, 60.0),  // MANDCHOURIE
    c(22.0, -3.0, 200.0, 150.0, 150.0),  // AMERIQUE_EST
    c(27.0, 9.0, 100.0, 170.0, 130.0),   // SUD_ETATS_UNIS
    c(16.0, 5.0, 150.0, 70.0, 360.0),    // COTE_PACIFIQUE
    c(14.0, -8.0, 1800.0, 110.0, 150.0), // ROCHEUSES
    c(21.0, 10.0, 200.0, 100.0, 130.0),  // EUCALYPTUS
    c(16.0, 7.0, 200.0, 170.0, 230.0),   // NOUVELLE_ZELANDE
    c(15.0, 7.0, 200.0, 170.0, 350.0),   // VALDIVIE
    c(24.0, 10.0, 100.0, 130.0, 80.0),   // PAMPA
    c(26.0, 19.0, 400.0, 260.0, 90.0),   // MATA
    c(19.0, 16.0, 2000.0, 240.0, 60.0),  // HAUTS_PLATEAUX
    c(17.0, -28.0, 200.0, 150.0, 170.0), // TAIGA_SIBERIE
    c(16.0, -10.0, 150.0, 160.0, 190.0), // TAIGA_EUROPE
    c(16.0, -21.0, 300.0, 150.0, 150.0), // TAIGA_CANADA
    c(8.0, -25.0, 100.0, 130.0, 110.0),  // TOUNDRA
    c(11.0, 0.0, 50.0, 190.0, 280.0),    // ISLANDE
    c(7.0, -8.0, 2400.0, 220.0, 220.0),  // ALPAGE
    c(8.0, -10.0, 4500.0, 170.0, 25.0),  // TIBET
    c(9.0, 5.0, 4000.0, 160.0, 10.0),    // PUNA
    c(8.0, -11.0, 3300.0, 150.0, 180.0), // ALPINE_ROCHEUSES
    c(8.0, 2.0, 50.0, 280.0, 320.0),     // ILES_AUSTRALES
    c(-8.0, -38.0, 1500.0, 90.0, 90.0),  // GLACES
];

/// Le temps qu'il fait en un lieu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Temps {
    /// Il pleut, ou il neige (`neige`) ; et l'orage gronde.
    pub pluie: bool,
    pub neige: bool,
    pub orage: bool,
    /// La part du ciel que les nuages couvrent, de 0 a 1.
    pub nuages: f32,
    /// La temperature de l'air, en degres.
    pub degres: f32,
    /// La part du temps ou il pleut ici en cette saison : ce qui fait les nuages d'alentour (`horizon.wgsl`).
    pub part: f32,
}

/// La taille des perturbations et de leurs bandes, en metres.
const GRANDES: f64 = 900_000.0;
const PETITES: f64 = 170_000.0;

/// De combien les perturbations ont derive (un angle autour des poles : vers l'est, un tour en vingt-cinq jours), et les
/// jours depuis le premier. `horizon.wgsl` refait le meme calcul pour dessiner les nuages.
pub fn derive(jd: f64) -> (f64, f64) {
    let t = jd - super::astres::EPOQUE;
    (-t * std::f64::consts::TAU / 25.0, t)
}

/// La perturbation d'un point (sa direction) : de 0 (le coeur de la pluie) a 1 (l'anticyclone), toutes les valeurs aussi
/// souvent les unes que les autres.
fn perturbation(d: DVec3, jd: f64) -> f32 {
    let (a, t) = derive(jd);
    let d = DVec3::new(d.x * a.cos() - d.y * a.sin(), d.x * a.sin() + d.y * a.cos(), d.z);
    let g = d * (globe::RAYON / GRANDES) + DVec3::splat(100.0 + t * 0.42);
    let p = d * (globe::RAYON / PETITES) + DVec3::new(300.0 + t * 1.9, 300.0 - t * 1.3, 300.0 + t);
    let n = noise3(g.x, g.y, g.z, 0xC1E1) * 0.75 + noise3(p.x, p.y, p.z, 0xC1E2) * 0.35;
    // De la valeur de ce bruit a son rang (mesure sur 400 000 tirages) ; la seconde moitie est le miroir de la premiere.
    const RANGS: [(f32, f32); 9] = [(-1.03, 0.0), (-0.675, 0.01), (-0.568, 0.03), (-0.479, 0.06), (-0.401, 0.1), (-0.303, 0.17), (-0.216, 0.25), (-0.125, 0.35), (0.0, 0.5)];
    let v = -n.abs();
    let k = RANGS.iter().position(|r| v <= r.0).unwrap_or(8).max(1);
    let (a, b) = (RANGS[k - 1], RANGS[k]);
    let r = (a.1 + (b.1 - a.1) * (v - a.0) / (b.0 - a.0)).max(0.0);
    if n < 0.0 { r } else { 1.0 - r }
}

/// La temperature en degres : le climat du milieu, la saison, l'altitude (6,5 degres par kilometre), et l'heure.
fn degres(k: &Climat, ete: f32, y: f64, soleil: f32) -> f32 {
    // Dans la roche, `profondeur::degres` prend la suite ; au-dessus de douze kilometres, l'air ne refroidit plus.
    let y = y.clamp(-500.0, 12_000.0);
    let m = (k.ete + k.hiver) * 0.5 + (k.ete - k.hiver) * 0.5 * ete;
    m - (y as f32 - k.y) * 0.0065 + soleil * if k.pluie[0].max(k.pluie[1]) < 70.0 { 8.0 } else { 4.0 } - 1.0
}

/// Le temps a cette colonne du monde plat, a l'altitude `y`.
pub fn temps(x: f64, y: f64, z: f64, m: Milieu, ciel: &Ciel) -> Temps {
    let d = globe::direction(x, z);
    let k = &CLIMATS[(m as usize).min(MILIEUX - 1)];
    // Les saisons suivent le soleil avec un mois de retard, et s'effacent vers l'equateur (d'un hemisphere a l'autre).
    let retard = super::astres::saison(ciel.jd - 28.0) as f32;
    let ete = retard * (d.z as f32 * 8.0).clamp(-1.0, 1.0);
    let part = (k.pluie[0] * (1.0 + ete) + k.pluie[1] * (1.0 - ete)) / 2000.0;
    let u = perturbation(d, ciel.jd);
    let degres = degres(k, ete, y, ciel.hauteur(d) as f32);
    // Au-dessus des nuages, rien ne tombe.
    let pluie = u < part && y < PLAFOND;
    Temps { pluie, neige: degres < 1.0, orage: pluie && degres > 14.0 && u < part * 0.3, nuages: (1.0 - (u - part * 0.9).max(0.0) / (0.12 + part * 1.6)).clamp(0.0, 1.0), degres, part }
}

/// Plus haut, on est au-dessus de la pluie, en metres.
pub const PLAFOND: f64 = 9_500.0;

/// Le milieu d'un endroit, et le temps qu'il y fait.
pub fn temps_ici(x: f64, y: f64, z: f64, ciel: &Ciel) -> Temps {
    temps(x, y, z, super::source::milieu_de(x.floor() as i32, z.floor() as i32), ciel)
}

/// Le nom d'un milieu sans climat a lui serait un oubli : la table les a tous (sa taille est verifiee a la compilation).
const _: () = assert!(CLIMATS.len() == milieu::MILIEUX);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::planete::milieu::*;

    /// La part du temps ou il pleut, neige, tonne, dans un mois (a partir du jour 0 : le 20 mars).
    fn mois(lat: f64, lon: f64, y: f64, m: Milieu, jours: std::ops::Range<u64>) -> (f64, f64, f64, f64) {
        let (x, z) = globe::colonne_de(lat, lon);
        let (mut n, mut p, mut s, mut o, mut t) = (0.0, 0.0, 0.0, 0.0, 0.0);
        // Dix annees de suite : une seule serait une affaire de chance.
        for an in 0..10 {
            for j in jours.clone() {
                for h in 0..8 {
                    let r = temps(x, y, z, m, &Ciel::new(j + an * 365, h as f64 / 8.0));
                    n += 1.0;
                    p += r.pluie as u8 as f64;
                    s += (r.pluie && r.neige) as u8 as f64;
                    o += r.orage as u8 as f64;
                    t += r.degres as f64;
                }
            }
        }
        (p / n, s / n, o / n, t / n)
    }

    /// K6 : la pluie des tropiques, la neige de Siberie en hiver, le desert sec.
    #[test]
    fn chaque_climat_a_son_temps() {
        let (hiver, ete) = (280..340, 95..155);
        let a = mois(-3.1, -60.0, 60.0, AMAZONIE, hiver.clone());
        assert!(a.0 > 0.2 && a.1 == 0.0 && a.2 > 0.03 && a.3 > 22.0, "Amazonie {a:?}");
        let s = mois(62.0, 100.0, 300.0, TAIGA_SIBERIE, hiver.clone());
        assert!((0.08..0.28).contains(&s.0) && s.0 == s.1 && s.2 == 0.0 && s.3 < -20.0, "Siberie en hiver {s:?}");
        let s = mois(62.0, 100.0, 300.0, TAIGA_SIBERIE, ete.clone());
        assert!(s.0 > 0.08 && s.1 < 0.01 && s.3 > 10.0, "Siberie en ete {s:?}");
        let s = mois(25.5, 9.0, 1100.0, SAHARA, 0..365);
        assert!(s.0 < 0.02, "Sahara {s:?}");
        let (sec, mouille) = (mois(20.0, 79.0, 300.0, MOUSSON, hiver.clone()), mois(20.0, 79.0, 300.0, MOUSSON, ete.clone()));
        assert!(sec.0 < 0.08 && mouille.0 > 0.25, "mousson {sec:?} {mouille:?}");
        // Au sud, l'ete est en janvier.
        let (janvier, juillet) = (mois(-35.0, -60.0, 50.0, PAMPA, hiver), mois(-35.0, -60.0, 50.0, PAMPA, ete));
        assert!(janvier.3 > juillet.3 + 8.0, "pampa {janvier:?} {juillet:?}");
        // La neige des sommets, l'ete aussi ; et rien au-dessus des nuages.
        assert!(mois(46.0, 7.7, 4400.0, ALPAGE, 95..155).1 > 0.1);
        assert_eq!(mois(46.0, 7.7, 11_000.0, ALPAGE, 95..155).0, 0.0);
    }

    /// Le ciel de quelques lieux, a une date (a lire).
    #[test]
    #[ignore]
    fn voir_le_temps() {
        let c = Ciel::du(super::super::astres::julien(2026, 10, 10, 12.0));
        for (n, lat, lon, m) in [("Geneve", 46.4, 6.6, EUROPE_OUEST), ("Brest", 48.4, -4.5, EUROPE_OUEST), ("Paris", 48.8, 2.3, EUROPE_OUEST), ("Dublin", 53.3, -6.2, EUROPE_OUEST), ("Bordeaux", 44.8, -0.6, EUROPE_OUEST), ("Berlin", 52.5, 13.4, EUROPE_EST), ("Oslo", 59.9, 10.7, TAIGA_EUROPE), ("Manaus", -3.1, -60.0, AMAZONIE), ("Kisangani", 0.5, 25.2, CONGO), ("Singapour", 1.4, 103.8, JUNGLE_ASIE), ("Seattle", 47.6, -122.0, COTE_PACIFIQUE), ("Reykjavik", 64.1, -21.9, ISLANDE)] {
            let (x, z) = globe::colonne_de(lat, lon);
            println!("{n} {:?}", temps(x, 100.0, z, m, &c));
        }
    }

    /// Le bruit des perturbations donne toutes les valeurs aussi souvent, et ne change pas d'un coup.
    #[test]
    fn les_perturbations_sont_bien_reparties() {
        let mut rng = crate::util::Rng::new(5);
        let mut v: Vec<f32> = (0..40_000)
            .map(|_| {
                let d = globe::direction_latlon(libm::asin(rng.d() * 2.0 - 1.0).to_degrees(), rng.d() * 360.0);
                perturbation(d, super::super::astres::EPOQUE + rng.d() * 5000.0)
            })
            .collect();
        v.sort_by(f32::total_cmp);
        for q in [0.02, 0.05, 0.1, 0.2, 0.35, 0.5, 0.65, 0.8, 0.95] {
            let a = v[(q * v.len() as f64) as usize];
            assert!((a as f64 - q).abs() < 0.03, "au rang {q} : {a}");
        }
        let d = globe::direction_latlon(47.0, 2.0);
        for k in 0..2000 {
            let t = super::super::astres::EPOQUE + k as f64 / 200.0;
            assert!((perturbation(d, t) - perturbation(d, t + 0.005)).abs() < 0.06);
        }
    }
}
