//! La neige au sol (`docs/plan-realisme.md`) : ce qu'il y en a a cette date, en un lieu et a une altitude, dans une annee ordinaire.
//! Ce qui tombe s'ajoute, et chaque degre au-dessus de zero en fond une part : c'est le modele des degres-jours, celui des
//! hydrologues (Martinec ; Anderson, SNOW-17). Il part des mesures de l'air (`air::normales`) ; rien ne se retient, donc tout le
//! monde compte la meme neige.
use super::air;
use std::f64::consts::{SQRT_2, TAU};

/// L'annee se suit par pas de cinq jours.
pub const PAS: usize = 73;
/// D'un jour a l'autre, la temperature moyenne s'ecarte de celle du mois d'autant de degres.
const ECART: f64 = 3.5;
/// Ce que le vent sec et le soleil emportent sans la fondre (mm par jour), au niveau de la mer ; en altitude, bien davantage.
const SUBLIME: f64 = 0.08;
/// La plus epaisse des neiges d'un hiver (kg par metre carre).
const PLUS: f64 = 1200.0;

/// Le pas de l'annee ou tombe cette date (jour julien).
pub fn pas(jd: f64) -> usize {
    ((air::annee(jd) * PAS as f64) as usize).min(PAS - 1)
}

/// Une annee ordinaire en un lieu, de cinq jours en cinq jours.
pub struct Annee {
    /// La temperature ramenee au niveau de la mer, et l'ecart des heures autour d'elle, du jour a la nuit et d'un jour a l'autre.
    pub(super) degres: [f64; PAS],
    ecart: [f64; PAS],
    /// Ce qui tombe en un pas (mm), la ou l'air a ete mesure, et l'altitude de cette mesure.
    pub(super) eau: [f64; PAS],
    pub(super) sol: f64,
    /// Ce qu'un degre au-dessus de zero fond en un pas (mm) : bien plus sous le haut soleil de juin que sous celui de Noel.
    fonte: [f64; PAS],
}

impl Annee {
    pub fn en(lat: f64, lon: f64) -> Annee {
        let mut a = Annee { degres: [0.0; PAS], ecart: [0.0; PAS], eau: [0.0; PAS], sol: 0.0, fonte: [0.0; PAS] };
        let mois: [(f64, f64, f64); 12] = std::array::from_fn(|m| {
            let n = air::normales(lat, lon, (m as f64 + 0.5) / 12.0);
            a.sol = n.sol as f64;
            (n.degres as f64, n.pluie as f64, n.ecart as f64)
        });
        let jours = 365.25 / PAS as f64;
        let ample = 2.0 * (lat / 45.0).clamp(-1.0, 1.0);
        for k in 0..PAS {
            let m = (k as f64 + 0.5) / PAS as f64 * 12.0 - 0.5 + 12.0;
            let (i, f) = (m as usize, m.fract());
            let (b, c) = (mois[i % 12], mois[(i + 1) % 12]);
            a.degres[k] = b.0 + (c.0 - b.0) * f;
            a.eau[k] = (b.1 + (c.1 - b.1) * f) * jours;
            let jour = b.2 + (c.2 - b.2) * f;
            a.ecart[k] = libm::sqrt(ECART * ECART + jour * jour * 0.5);
            // (Le 21 juin, le 172e jour.)
            a.fonte[k] = jours * (3.0 + ample * libm::cos(((k as f64 + 0.5) / PAS as f64 - 172.0 / 365.25) * TAU));
        }
        a
    }

    /// La temperature ordinaire a l'altitude `y`.
    pub fn degres(&self, y: f64, quand: usize) -> f64 {
        self.degres[quand] - air::GRADIENT as f64 * y
    }

    /// L'epaisseur de la neige (m) a l'altitude `y`, au pas `quand` de l'annee.
    pub fn neige(&self, y: f64, quand: usize) -> f64 {
        // Plus haut, il tombe davantage.
        let monte = (1.0 + (y - self.sol) * 5e-4).clamp(0.4, 2.5);
        let part = (y.max(0.0) / 2000.0).powi(2);
        let sec = SUBLIME * (1.0 + 1.5 * part) * 365.25 / PAS as f64;
        let mut masse = 0.0f64;
        // Deux hivers de suite : le premier donne ce qui restait au debut du second.
        for k in 0..PAS + quand + 1 {
            let k = k % PAS;
            let t = self.degres(y, k);
            // La part du temps ou c'est de la neige, et les degres au-dessus de zero (en moyenne) ; les heures suivent une loi normale.
            let e = self.ecart[k];
            let froids = 0.5 * libm::erfc((t - 1.0) / e / SQRT_2);
            let x = t / e;
            let chauds = e * (libm::exp(-x * x / 2.0) / 2.506_628_274_631 + x * 0.5 * libm::erfc(-x / SQRT_2));
            masse = (masse + froids * self.eau[k] * monte - chauds * self.fonte[k] - sec).clamp(0.0, PLUS);
        }
        // Une neige epaisse est vieille et tassee.
        masse / (200.0 + 150.0 * (masse / 300.0).min(1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le premier janvier, le premier avril et le premier aout, contre ce que les stations mesurent d'ordinaire (centimetres).
    #[test]
    fn la_neige_est_celle_des_stations() {
        type Cm = (f64, f64);
        let lieux: [(&str, f64, f64, f64, [Cm; 3]); 16] = [
            ("Montreux", 46.43, 6.91, 400.0, [(0.0, 3.0), (0.0, 0.5), (0.0, 0.0)]),
            ("Alpes, 1000 m", 46.45, 7.05, 1000.0, [(8.0, 35.0), (0.0, 15.0), (0.0, 0.0)]),
            ("Alpes, 1500 m", 46.35, 7.15, 1500.0, [(25.0, 75.0), (20.0, 130.0), (0.0, 0.0)]),
            ("Davos", 46.81, 9.84, 1560.0, [(25.0, 80.0), (20.0, 130.0), (0.0, 0.0)]),
            ("Weissfluhjoch", 46.83, 9.81, 2540.0, [(70.0, 200.0), (150.0, 300.0), (0.0, 20.0)]),
            ("Moscou", 55.75, 37.62, 150.0, [(8.0, 35.0), (0.0, 35.0), (0.0, 0.0)]),
            ("Yakoutsk", 62.03, 129.73, 100.0, [(15.0, 35.0), (10.0, 45.0), (0.0, 0.0)]),
            ("Sapporo", 43.06, 141.35, 20.0, [(10.0, 60.0), (0.0, 60.0), (0.0, 0.0)]),
            ("Oslo", 59.91, 10.75, 20.0, [(3.0, 35.0), (0.0, 30.0), (0.0, 0.0)]),
            ("Winnipeg", 49.9, -97.14, 240.0, [(5.0, 30.0), (0.0, 30.0), (0.0, 0.0)]),
            ("Helsinki", 60.2, 24.9, 20.0, [(3.0, 25.0), (0.0, 30.0), (0.0, 0.0)]),
            ("Paris", 48.86, 2.35, 40.0, [(0.0, 0.5), (0.0, 0.0), (0.0, 0.0)]),
            ("New York", 40.71, -74.0, 10.0, [(0.0, 5.0), (0.0, 0.5), (0.0, 0.0)]),
            ("Le Caire", 30.04, 31.24, 20.0, [(0.0, 0.0); 3]),
            ("Tokyo", 35.68, 139.76, 20.0, [(0.0, 0.5), (0.0, 0.0), (0.0, 0.0)]),
            ("Ushuaia", -54.8, -68.3, 30.0, [(0.0, 0.5), (0.0, 2.0), (0.0, 40.0)]),
        ];
        for (nom, lat, lon, y, vrais) in lieux {
            let a = Annee::en(lat, lon);
            let cm = [0, PAS * 90 / 365, PAS * 212 / 365].map(|q| a.neige(y, q) * 100.0);
            for (x, (bas, haut)) in cm.iter().zip(vrais) {
                assert!((bas - 0.5..=haut + 0.5).contains(x), "{nom} : {cm:.1?}, mesure : {vrais:?}");
            }
        }
    }
}
