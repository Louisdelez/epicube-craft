//! L'eau, sa vapeur et l'air, avec leurs vraies valeurs : la pression et les masses volumiques de saturation (les equations de
//! Wagner et Pruss, publiees par l'IAPWS), l'energie de chacun, et l'etat ou se tient un melange enferme.
//!
//! Une cavite ne retient que quatre nombres : ce qu'elle a d'air (kg), d'eau en tout (kg), d'energie (J) et de place (m3). Tout le
//! reste s'en deduit : la temperature, ce qui est liquide et ce qui est vapeur, la pression.
use crate::substances::Melange;
use crate::unites::ZERO;
use std::sync::OnceLock;

/// La constante de l'air et de la vapeur (J/kg/K).
pub const R_AIR: f64 = 287.05;
pub const R_VAPEUR: f64 = 461.52;
/// La pression de l'air au niveau de la mer (Pa).
pub const ATM: f64 = 101_325.0;
/// Ce que l'eau et son tuyau cedent sous la pression (Pa). L'eau seule : 2,2 GPa ; dans un vrai tuyau, avec ses bulles, dix a
/// vingt fois moins : un coup de belier y court a 316 m/s.
pub const RAIDEUR: f64 = 1e8;
/// Les temperatures suivies (K).
pub const T_MIN: f64 = 230.0;
pub const T_MAX: f64 = 645.0;
/// Les gaz d'un fourneau montent plus haut : au-dela de `T_MAX`, l'eau n'est plus que vapeur.
pub const T_FEU: f64 = 5000.0;

const TC: f64 = 647.096;
const PC: f64 = 22.064e6;
const RHOC: f64 = 322.0;

fn psat_(t: f64) -> f64 {
    let x = 1.0 - t / TC;
    let s = -7.859_517_83 * x + 1.844_082_59 * x.powf(1.5) - 11.786_649_7 * x.powi(3) + 22.680_741_1 * x.powf(3.5) - 15.961_871_9 * x.powi(4) + 1.801_225_02 * x.powf(7.5);
    PC * (TC / t * s).exp()
}
fn rho_liquide_(t: f64) -> f64 {
    let x = (1.0 - t / TC).cbrt();
    RHOC * (1.0 + 1.992_740_64 * x + 1.099_653_42 * x.powi(2) - 0.510_839_303 * x.powi(5) - 1.754_934_79 * x.powi(16) - 45.517_035_2 * x.powi(43) - 674_694.45 * x.powi(110))
}
fn rho_vapeur_(t: f64) -> f64 {
    let x = (1.0 - t / TC).powf(1.0 / 6.0);
    RHOC * (-2.031_502_40 * x.powi(2) - 2.683_029_40 * x.powi(4) - 5.386_264_92 * x.powi(8) - 17.299_160_5 * x.powi(18) - 44.758_658_1 * x.powi(37) - 63.920_106_3 * x.powi(71)).exp()
}

/// Ce que vaut l'eau a une temperature.
#[derive(Clone, Copy, Debug, Default)]
pub struct Eau {
    /// La pression de la vapeur saturee (Pa), sa masse volumique et celle de l'eau (kg/m3).
    pub p: f64,
    pub rv: f64,
    pub rl: f64,
    /// L'energie de l'eau, et celle de la vapeur tres diluee (J/kg), depuis l'eau a 0 degre.
    pub ul: f64,
    pub u0: f64,
    /// Ce qui eloigne la vapeur d'un gaz parfait : p = rho R T (1 + b rho), et la pente de b.
    pub b: f64,
    pub db: f64,
}

impl Eau {
    /// L'energie de la vapeur de cette masse volumique (J/kg).
    pub fn uv(&self, t: f64, rho: f64) -> f64 {
        self.u0 - R_VAPEUR * t * t * self.db * rho
    }
    pub fn pv(&self, t: f64, rho: f64) -> f64 {
        rho * R_VAPEUR * t * (1.0 + self.b * rho)
    }
    /// La chaleur qu'il faut pour evaporer un kilo (J/kg).
    pub fn latente(&self, t: f64) -> f64 {
        self.uv(t, self.rv) - self.ul + self.p * (1.0 / self.rv - 1.0 / self.rl)
    }
}

/// Tout ce qui precede, de kelvin en kelvin.
fn table() -> &'static Vec<Eau> {
    static T: OnceLock<Vec<Eau>> = OnceLock::new();
    T.get_or_init(|| {
        let b = |t: f64| {
            let (p, r) = (psat_(t), rho_vapeur_(t));
            (p / (r * R_VAPEUR * t) - 1.0) / r
        };
        (0..=(T_MAX - T_MIN) as usize).map(|k| {
            let t = T_MIN + k as f64;
            let c = t - ZERO;
            // En dessous de 310 K la vapeur est si diluee que l'ecart se perd dans les decimales.
            let tb = t.max(310.0);
            Eau {
                p: psat_(t), rv: rho_vapeur_(t), rl: rho_liquide_(t),
                ul: 4184.0 * c + if c > 0.0 { 8.5e-6 * c.powi(4) } else { 0.0 },
                u0: 2_375.0e3 + 1397.0 * c + 0.2 * c * c,
                b: b(tb), db: (b(tb + 2.0) - b(tb - 2.0)) / 4.0,
            }
        }).collect()
    })
}

pub fn eau(t: f64) -> Eau {
    let l = table();
    if t > T_MAX {
        // De la vapeur, comme un gaz parfait dont la chaleur monte (NIST) : de 1,6 a 2,6 kJ/kg/K.
        let d = |t: f64| 1159.4 * t + 0.386_3 * t * t - 2.82e-5 * t * t * t;
        return Eau { p: 1e9, rv: 1e6, rl: 1e9, ul: 4.4e6, u0: l[l.len() - 1].u0 + d(t) - d(T_MAX), b: 0.0, db: 0.0 };
    }
    let x = (t.clamp(T_MIN, T_MAX - 1e-6)) - T_MIN;
    let (k, f) = (x as usize, x.fract());
    let (a, b) = (&l[k], &l[(k + 1).min(l.len() - 1)]);
    let m = |x: f64, y: f64| x + (y - x) * f;
    // La pression monte en exponentielle : son logarithme s'interpole.
    let e = |x: f64, y: f64| x * (y / x).powf(f);
    Eau { p: e(a.p, b.p), rv: e(a.rv, b.rv), rl: m(a.rl, b.rl), ul: m(a.ul, b.ul), u0: m(a.u0, b.u0), b: m(a.b, b.b), db: m(a.db, b.db) }
}

/// La temperature ou l'eau bout sous cette pression (K).
pub fn ebullition(p: f64) -> f64 {
    let l = table();
    let k = l.partition_point(|e| e.p < p).clamp(1, l.len() - 1);
    let (a, b) = (l[k - 1].p, l[k].p);
    T_MIN + (k - 1) as f64 + ((p / a).ln() / (b / a).ln()).clamp(0.0, 1.0)
}

/// La viscosite de l'eau liquide et celle d'un gaz (Pa s).
pub fn visqueuse(t: f64) -> f64 {
    2.414e-5 * 10f64.powf(247.8 / (t.clamp(255.0, 640.0) - 140.0))
}
pub const VISCOSITE_GAZ: f64 = 1.6e-5;

/// L'etat d'une cavite.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Etat {
    pub t: f64,
    /// La pression a la surface de l'eau (Pa).
    pub p: f64,
    /// Ce qui est liquide, ce qui est vapeur (kg), et la place des gaz (m3).
    pub liquide: f64,
    pub vapeur: f64,
    pub gaz: f64,
    /// Le volume d'un kilo d'eau (m3).
    pub vl: f64,
    /// La pression de la vapeur seule (Pa).
    pub pv: f64,
}

/// Ce que ces gaz secs et `mw` kg d'eau ont d'energie a `t` kelvins dans `v` m3, et la vapeur qui s'y tient (kg).
fn energie(air: &Melange, mw: f64, v: f64, t: f64) -> (f64, f64) {
    let e = eau(t);
    let place = v - mw / e.rl;
    let mv = if place <= 0.0 { 0.0 } else { (e.rv * place / (1.0 - e.rv / e.rl)).min(mw) };
    let uv = if mv > 0.0 { e.uv(t, mv / (v - (mw - mv) / e.rl).max(1e-9)) } else { 0.0 };
    (air.u(t) + (mw - mv) * e.ul + mv * uv, mv)
}

/// L'energie de ce melange a cette temperature (J).
pub fn energie_a(air: &Melange, mw: f64, v: f64, t: f64) -> f64 {
    energie(air, mw, v, t).0
}

/// L'etat d'une cavite de `v` m3 qui tient ces gaz secs, `mw` kg d'eau et `u` joules ; `t0` : ou elle en etait.
pub fn etat(air: &Melange, mw: f64, u: f64, v: f64, t0: f64) -> Etat {
    let t = if air.kg + mw < 1e-12 { t0 } else {
        // L'energie monte toujours avec la temperature : on encadre, et l'on suit la pente.
        let (mut bas, mut haut) = (T_MIN, T_FEU);
        let mut t = t0.clamp(T_MIN + 1.0, T_FEU - 1.0);
        for _ in 0..60 {
            let (e, _) = energie(air, mw, v, t);
            if e > u { haut = t } else { bas = t }
            let pente = (energie(air, mw, v, t + 0.01).0 - e) / 0.01;
            let mut neuf = t + (u - e) / pente.max(1e-9);
            if !(neuf > bas && neuf < haut) {
                neuf = 0.5 * (bas + haut);
            }
            if (neuf - t).abs() < 1e-7 {
                t = neuf;
                break;
            }
            t = neuf;
        }
        t
    };
    de_temperature(air, mw, v, t)
}

/// L'etat du meme melange quand on connait sa temperature.
pub fn de_temperature(air: &Melange, mw: f64, v: f64, t: f64) -> Etat {
    let e = eau(t);
    let (_, mv) = energie(air, mw, v, t);
    let (ml, vl, n) = (mw - mv, 1.0 / e.rl, air.nr * t);
    if ml <= 1e-12 {
        let pv = e.pv(t, mv / v);
        return Etat { t, p: n / v + pv, liquide: 0.0, vapeur: mv, gaz: v, vl, pv };
    }
    // L'eau cede un peu : c est ce qu'elle perd de volume par pascal. La place des gaz : x + c q, et l'air y fait q = n / place.
    let (c, pv) = (ml * vl / RAIDEUR, e.p);
    let x = v - ml * vl + c * (pv - ATM);
    let r = (x * x + 4.0 * c * n).sqrt();
    let q = if x > 0.0 { 2.0 * n / (x + r) } else { (r - x) / (2.0 * c) };
    Etat { t, p: pv + q, liquide: ml, vapeur: mv, gaz: (x + c * q).max(0.0), vl, pv }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pres(x: f64, vrai: f64, a: f64, quoi: &str) {
        assert!((x / vrai - 1.0).abs() < a, "{quoi} : {x} au lieu de {vrai}");
    }

    /// Les tables de la vapeur : temperature, pression, masses volumiques, energies.
    #[test]
    fn les_tables_de_la_vapeur() {
        // Degres, bars, kg/m3 de vapeur, kg/m3 d'eau, kJ/kg d'eau, kJ/kg de vapeur, kJ/kg pour evaporer.
        for (c, p, rv, rl, ul, uv, l) in [
            (20.0, 0.023_39, 0.017_31, 998.2, 83.9, 2402.3, 2453.5), (60.0, 0.199_46, 0.130_4, 983.2, 251.2, 2455.9, 2357.7), (100.0, 1.0142, 0.5982, 958.35, 419.1, 2506.0, 2256.4),
            (150.0, 4.7616, 2.548, 917.0, 631.7, 2559.1, 2113.8), (180.0, 10.028, 5.159, 887.0, 761.9, 2582.8, 2014.2), (200.0, 15.549, 7.861, 864.7, 850.5, 2594.2, 1939.7), (250.0, 39.76, 19.97, 798.9, 1080.7, 2601.8, 1715.3),
        ] {
            let t = c + ZERO;
            let e = eau(t);
            pres(e.p, p * 1e5, 0.003, "pression");
            pres(e.rv, rv, 0.004, "vapeur");
            pres(e.rl, rl, 0.002, "eau");
            pres(e.ul, ul * 1e3, 0.006, "energie de l'eau");
            pres(e.uv(t, e.rv), uv * 1e3, 0.006, "energie de la vapeur");
            pres(e.latente(t), l * 1e3, 0.01, "chaleur latente");
            pres(ebullition(e.p), t, 1e-4, "ebullition");
        }
        // De la vapeur surchauffee : 300 degres, 10 bars, 3,876 kg/m3, 2 793,6 kJ/kg.
        let e = eau(573.15);
        pres(e.pv(573.15, 3.876), 1e6, 0.02, "surchauffee");
        pres(e.uv(573.15, 3.876), 2793.6e3, 0.01, "energie surchauffee");
    }

    #[test]
    fn un_etat_se_retrouve_de_son_energie() {
        for (air, mw, v) in [(1.2, 0.0, 1.0), (0.0, 1.0, 1.0), (0.1, 100.0, 0.5), (0.05, 499.0, 0.5), (0.0, 501.0, 0.5), (0.0, 0.01, 0.5), (1e-6, 35.0, 0.035)] {
            for t in [250.0, 280.0, 373.0, 420.0, 500.0, 900.0, 1800.0] {
                if t > 600.0 && mw > 0.1 {
                    continue;
                }
                let gaz = Melange::air(air);
                let u = energie_a(&gaz, mw, v, t);
                let e = etat(&gaz, mw, u, v, 300.0);
                assert!((e.t - t).abs() < 1e-4, "{air} {mw} {v} : {} au lieu de {t}", e.t);
                assert!((e.liquide + e.vapeur - mw).abs() < 1e-9);
                assert!(e.p > 0.0 && e.p.is_finite(), "{e:?}");
            }
        }
        // L'air : la loi des gaz parfaits.
        let gaz = Melange::air(1.2041);
        let e = etat(&gaz, 0.0, energie_a(&gaz, 0.0, 1.0, 293.15), 1.0, 300.0);
        pres(e.p, 101_325.0, 1e-3, "un metre cube d'air");
        // Une bouteille pleine se comprime a peine.
        let e = de_temperature(&Melange::default(), 500.0, 500.0 / eau(293.15).rl * 0.999, 293.15);
        pres(e.p, ATM + 1e-3 * RAIDEUR, 0.03, "de l'eau serree");
    }
}
