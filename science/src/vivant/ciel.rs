//! Une journee du ciel, telle qu'une plante la recoit : lumiere, chaleur, air et pluie. Les equations sont celles de la FAO
//! (cahier 56, « Evapotranspiration des cultures ») : la lumiere au-dessus de l'air d'apres la latitude et la date, ce que les
//! nuages en laissent, et l'eau qu'une pelouse bien arrosee rend a l'air (Penman-Monteith).
use std::f64::consts::PI;

/// Une journee, en un lieu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jour {
    /// La temperature moyenne, la plus basse, la plus haute (degres Celsius).
    pub t: f64,
    pub froid: f64,
    pub chaud: f64,
    /// La lumiere du soleil recue au sol (MJ/m2), et la duree du jour (h).
    pub lumiere: f64,
    pub duree: f64,
    /// Le vent a deux metres (m/s), la vapeur de l'air (kPa) et sa pression (kPa).
    pub vent: f64,
    pub vapeur: f64,
    pub air: f64,
    /// La pluie (mm, ou litres par metre carre).
    pub pluie: f64,
}

/// La vapeur d'un air sature (kPa).
pub fn sature(t: f64) -> f64 {
    0.6108 * (17.27 * t / (t + 237.3)).exp()
}

/// La lumiere au-dessus de l'air (MJ/m2 par jour) et la duree du jour (h), a cette latitude (degres), le `jour` de l'annee.
pub fn soleil(lat: f64, jour: f64) -> (f64, f64) {
    let (phi, x) = (lat.to_radians(), 2.0 * PI * jour / 365.0);
    let (dr, delta) = (1.0 + 0.033 * x.cos(), 0.409 * (x - 1.39).sin());
    let ws = (-phi.tan() * delta.tan()).clamp(-1.0, 1.0).acos();
    let ra = 24.0 * 60.0 / PI * 0.0820 * dr * (ws * phi.sin() * delta.sin() + phi.cos() * delta.cos() * ws.sin());
    (ra.max(0.0), 24.0 / PI * ws)
}

impl Jour {
    /// La journee d'un lieu : sa latitude, le jour de l'annee, sa temperature moyenne et l'ecart du jour a la nuit, la part du
    /// ciel que couvrent les nuages, l'humidite (0 a 1), le vent a dix metres (m/s), la pluie (mm) et l'altitude (m).
    #[allow(clippy::too_many_arguments)]
    pub fn du_lieu(lat: f64, jour: f64, t: f64, ecart: f64, nuages: f64, humide: f64, vent: f64, pluie: f64, altitude: f64) -> Jour {
        let (ra, duree) = soleil(lat, jour);
        Jour {
            t,
            froid: t - 0.5 * ecart,
            chaud: t + 0.5 * ecart,
            // (Angstrom : un ciel couvert laisse le quart de la lumiere, un ciel clair les trois quarts.)
            lumiere: (0.25 + 0.5 * (1.0 - nuages.clamp(0.0, 1.0))) * ra * (1.0 + 2.67e-5 * altitude.max(0.0)),
            duree,
            vent: vent * 0.748,
            vapeur: humide.clamp(0.02, 1.0) * sature(t),
            air: 101.3 * ((293.0 - 0.0065 * altitude) / 293.0).max(0.1).powf(5.26),
            pluie,
        }
    }
    /// La lumiere qui sert aux plantes (MJ/m2) : pres de la moitie.
    pub fn par(&self) -> f64 {
        0.48 * self.lumiere
    }
    /// L'eau que rend a l'air une pelouse bien arrosee (mm par jour), de Penman et Monteith.
    pub fn et0(&self, lat: f64, jour: f64, altitude: f64) -> f64 {
        let (ra, _) = soleil(lat, jour);
        self.boit((0.75 + 2e-5 * altitude) * ra)
    }
    /// La meme, quand on sait la lumiere qu'un ciel sans nuage donnerait (MJ/m2).
    pub fn boit(&self, clair: f64) -> f64 {
        let pente = 4098.0 * sature(self.t) / (self.t + 237.3).powi(2);
        let gamma = 0.665e-3 * self.air;
        let es = 0.5 * (sature(self.froid) + sature(self.chaud));
        let k4 = |t: f64| (t + 273.16).powi(4);
        let couvert = (1.35 * (self.lumiere / clair.max(0.1)).min(1.0) - 0.35).clamp(0.05, 1.0);
        let perdu = 4.903e-9 * 0.5 * (k4(self.froid) + k4(self.chaud)) * (0.34 - 0.14 * self.vapeur.max(0.0).sqrt()) * couvert;
        let net = 0.77 * self.lumiere - perdu;
        ((0.408 * pente * net + gamma * 900.0 / (self.t + 273.0) * self.vent * (es - self.vapeur).max(0.0)) / (pente + gamma * (1.0 + 0.34 * self.vent))).max(0.0)
    }
    /// Une lampe au lieu du soleil : sa lumiere utile (W/m2) et ses heures.
    pub fn eclaire(&mut self, watts: f64, heures: f64) {
        self.lumiere += watts * heures * 3600.0 / 0.48 * 1e-6;
        if watts > 1.0 {
            self.duree = self.duree.max(heures);
        }
    }
    /// La temperature a cette part de la journee (0 : la plus froide ; 0,5 : la plus chaude).
    pub fn a(&self, x: f64) -> f64 {
        self.t - 0.5 * (self.chaud - self.froid) * (2.0 * PI * x).cos()
    }
}
