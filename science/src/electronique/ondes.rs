//! Les ondes radio : ce qu'un courant rapide lance d'un fil dresse, ce qu'il en reste au loin, et ce qui s'y melange.
//!
//! Une antenne n'est pas un objet : tout conducteur assez grand en est une. Son courant lui echappe par sa capacite avec le sol, et
//! une part s'en va en ondes (sa resistance de rayonnement). Au loin : l'onde de sol (Sommerfeld et Norton, puis la rondeur de la
//! Terre, UIT-R P.526), l'onde du ciel que renvoie l'ionosphere, et que sa couche basse mange le jour (UIT-R P.533), et le bruit
//! naturel (UIT-R P.372).
use super::EPS0;
use crate::plan::pave;
use std::f64::consts::{PI, TAU};

/// La lumiere (m/s).
pub const C: f64 = 299_792_458.0;
/// Le ton ou l'on juge une voix, un ecouteur, un microphone (Hz).
pub const TON: f64 = 1000.0;

/// Ce qu'une machine lance dans l'air.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Onde {
    /// Sa frequence, et ce qu'elle occupe autour (Hz).
    pub f: f64,
    pub largeur: f64,
    /// Ce qui rayonne, en moyenne (W).
    pub puissance: f64,
    /// Combien de fois par seconde elle s'interrompt (Hz) ; zero : une porteuse continue. Et sa part de voix (0 a 1).
    pub ton: f64,
    pub voix: f64,
}

/// Une onde qui arrive sur une machine : son champ efficace (V/m), et d'ou elle vient (un pas unite, vers elle).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Recue {
    pub onde: Onde,
    pub champ: f64,
    pub d_ou: [f64; 3],
}

/// Un fil dresse : ce qu'il vaut dans son circuit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fouet {
    /// Sa capacite avec la terre (F), son inductance (H), et sa hauteur efficace (m) : celle ou son courant s'en va.
    pub c: f64,
    pub l: f64,
    pub haut: f64,
}

impl Fouet {
    /// Des conducteurs relies : leurs hauteurs au-dessus du sol (m), le chemin jusqu'au plus lointain (m), et leur rayon (m).
    pub fn de(hauteurs: &[f64], pied: f64, chemin: f64, rayon: f64) -> Fouet {
        let n = hauteurs.len() as f64;
        let grand = chemin.max(pave());
        let c = TAU * EPS0 * n * pave() / (2.0 * grand / rayon).ln().max(1.0);
        // Il resonne quand le chemin vaut un quart d'onde.
        let w0 = TAU * C / (4.0 * grand);
        Fouet { c, l: 1.0 / (w0 * w0 * c), haut: hauteurs.iter().map(|h| (h - pied).max(0.0)).sum::<f64>() / n }
    }
    pub fn resonance(&self) -> f64 {
        1.0 / (TAU * (self.l * self.c).sqrt())
    }
    /// Sa resistance de rayonnement a cette frequence (ohms) : au plus celle d'un quart d'onde.
    pub fn rayonne(&self, f: f64) -> f64 {
        (160.0 * PI * PI * (self.haut * f / C).powi(2)).min(36.6)
    }
}

/// La Terre entre deux points, a cet instant.
#[derive(Clone, Copy, Debug)]
pub struct Trajet {
    /// La distance (m), et la conductivite du sol (S/m).
    pub distance: f64,
    pub sol: f64,
    /// La hauteur du soleil au milieu du trajet (radians ; negative la nuit).
    pub soleil: f64,
}

/// Le champ efficace (V/m) de cette puissance rayonnee (W), sur ce trajet.
pub fn champ(f: f64, puissance: f64, t: &Trajet) -> f64 {
    let d = t.distance.max(1.0);
    let mhz = f / 1e6;
    // Un kilowatt sur un sol parfait donne 300 mV/m a un kilometre.
    let libre = 300.0 * (puissance / 1e3).sqrt() / d;
    // Le sol : la distance numerique de Norton.
    let x = 18_000.0 * t.sol / mhz;
    let b = (16.0 / x).atan();
    let p = PI * d * f / (C * x) * b.cos();
    let a = ((2.0 + 0.3 * p) / (2.0 + p + 0.6 * p * p) - b.sin() * (0.5 * p).sqrt() * (-0.625 * p).exp()).max(1e-3 / (1.0 + p));
    // La rondeur : au-dela de l'horizon radio, le sol fait de l'ombre.
    let km = d / 1e3;
    let courbe = 2.188 * mhz.powf(1.0 / 3.0) * 8500f64.powf(-2.0 / 3.0) * km;
    let ombre = if courbe > 0.4 { (11.0 + 10.0 * courbe.log10() - 17.6 * courbe).min(0.0) } else { 0.0 };
    let sol = libre * a * 10f64.powf(ombre / 20.0);
    sol.hypot(ciel(f, puissance, t))
}

/// Ce que l'ionosphere renvoie (V/m).
pub fn ciel(f: f64, puissance: f64, t: &Trajet) -> f64 {
    let (km, mhz) = (t.distance / 1e3, f / 1e6);
    if km < 30.0 || mhz < 0.1 {
        return 0.0;
    }
    let jour = t.soleil.sin().max(0.0);
    // La nuit, la couche haute reste, plus claire ; un saut va jusqu'a trois mille kilometres.
    let (couche, haut) = (4.0 + 5.0 * jour.sqrt(), 300.0);
    let sauts = (km / 3000.0).ceil();
    let arc = km / sauts / 6371.0;
    let demi = 0.5 * arc;
    let (dx, dy) = (6371.0 * demi.sin(), haut + 6371.0 * (1.0 - demi.cos()));
    let bout = dx.hypot(dy);
    // L'angle avec lequel elle entre dans la couche, et dans celle qui la mange, a cent kilometres.
    let incidence = |h: f64| {
        let site = (dy.atan2(dx) - demi).max(0.02);
        1.0 / (1.0 - (6371.0 * site.cos() / (6371.0 + h)).powi(2)).sqrt()
    };
    if mhz > couche * incidence(haut) {
        return 0.0;
    }
    let angle = (0.5 * PI - t.soleil).min(1.7);
    let ionise = 1.2 * (0.881 * angle).cos().max(0.0).powf(1.3);
    let mange = sauts * 677.2 * incidence(100.0) * ionise.max(0.02) / ((mhz + 1.2).powf(1.98) + 10.2);
    let perd = mange + 3.0 * (sauts - 1.0) + 9.0;
    300.0 * (puissance / 1e3).sqrt() / (2.0 * bout * sauts * 1e3) * 10f64.powf(-perd / 20.0)
}

/// Le bruit naturel, dans cette largeur de bande (V/m efficace) : la campagne calme, et les orages lointains.
pub fn bruit(f: f64, bande: f64, nuit: bool) -> f64 {
    let l = (f / 1e6).log10();
    let calme = 53.6 - 28.6 * l;
    let orages = if nuit { 72.0 - 60.0 * l } else { 45.0 - 60.0 * l };
    let fa = 10.0 * (10f64.powf(calme / 10.0) + 10f64.powf(orages.min(140.0) / 10.0)).log10();
    10f64.powf((fa + 20.0 * l + 10.0 * bande.log10() - 95.5) / 20.0) * 1e-6
}

/// Un nombre a deux parts.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cx(pub f64, pub f64);
impl Cx {
    pub fn fois(self, b: Cx) -> Cx {
        Cx(self.0 * b.0 - self.1 * b.1, self.0 * b.1 + self.1 * b.0)
    }
    pub fn plus(self, b: Cx) -> Cx {
        Cx(self.0 + b.0, self.1 + b.1)
    }
    pub fn moins(self, b: Cx) -> Cx {
        Cx(self.0 - b.0, self.1 - b.1)
    }
    pub fn sur(self, b: Cx) -> Cx {
        let d = b.0 * b.0 + b.1 * b.1;
        Cx((self.0 * b.0 + self.1 * b.1) / d, (self.1 * b.0 - self.0 * b.1) / d)
    }
    /// Sa racine, du cote des reels positifs.
    pub fn racine(self) -> Cx {
        let g = self.grand();
        let a = (0.5 * (g + self.0)).max(0.0).sqrt();
        Cx(a, (0.5 * (g - self.0)).max(0.0).sqrt().copysign(self.1))
    }
    pub fn grand(self) -> f64 {
        self.0.hypot(self.1)
    }
}

/// a x = b, a deux parts, avec pivot : `b` devient x.
pub fn resoudre(a: &mut [Cx], b: &mut [Cx]) -> bool {
    let n = b.len();
    for k in 0..n {
        let m = a[k * n..(k + 1) * n].iter().fold(0.0f64, |m, x| m.max(x.grand()));
        if m == 0.0 {
            return false;
        }
        a[k * n..(k + 1) * n].iter_mut().for_each(|x| *x = Cx(x.0 / m, x.1 / m));
        b[k] = Cx(b[k].0 / m, b[k].1 / m);
    }
    for k in 0..n {
        let p = (k..n).max_by(|i, j| a[i * n + k].grand().total_cmp(&a[j * n + k].grand())).unwrap();
        if a[p * n + k].grand() < 1e-16 {
            return false;
        }
        if p != k {
            (0..n).for_each(|c| a.swap(p * n + c, k * n + c));
            b.swap(p, k);
        }
        for i in k + 1..n {
            let f = a[i * n + k].sur(a[k * n + k]);
            if f == Cx(0.0, 0.0) {
                continue;
            }
            for c in k + 1..n {
                a[i * n + c] = a[i * n + c].moins(f.fois(a[k * n + c]));
            }
            b[i] = b[i].moins(f.fois(b[k]));
        }
    }
    for k in (0..n).rev() {
        let mut s = b[k];
        for c in k + 1..n {
            s = s.moins(a[k * n + c].fois(b[c]));
        }
        b[k] = s.sur(a[k * n + k]);
    }
    b.iter().all(|x| x.0.is_finite() && x.1.is_finite())
}

/// Un tour d'un courant (instant, amperes) : la valeur efficace de chacun de ses harmoniques, du premier au `n`-ieme.
pub fn harmoniques(tour: &[(f64, f64)], n: usize) -> Vec<f64> {
    let Some((t0, _)) = tour.first() else { return vec![0.0; n] };
    let t = tour.last().unwrap().0 - t0;
    (1..=n).map(|k| {
        let w = TAU * k as f64 / t;
        let (mut a, mut b) = (0.0, 0.0);
        for q in tour.windows(2) {
            let (h, m) = (q[1].0 - q[0].0, 0.5 * (q[0].1 + q[1].1));
            // Exact pour un courant droit entre deux instants, a la courbure pres.
            let p = w * (0.5 * (q[0].0 + q[1].0) - t0);
            let s = if w * h < 1e-6 { 1.0 } else { (0.5 * w * h).sin() / (0.5 * w * h) };
            a += h * m * p.cos() * s;
            b += h * m * p.sin() * s;
        }
        (a * a + b * b).sqrt() * std::f64::consts::SQRT_2 / t
    }).collect()
}

/// Un courant qui sonne et s'eteint : sa frequence, sa largeur (Hz), et le carre de son courant dans le temps (A2 s).
pub fn sonnerie(l: &[(f64, f64)]) -> Option<(f64, f64, f64)> {
    let grand = l.iter().fold(0.0f64, |m, x| m.max(x.1.abs()));
    if grand <= 0.0 {
        return None;
    }
    let energie: f64 = l.windows(2).map(|w| 0.5 * (w[1].0 - w[0].0) * (w[0].1 * w[0].1 + w[1].1 * w[1].1)).sum();
    // Les cretes entre deux passages par zero.
    let (mut zeros, mut cretes, mut crete) = (Vec::new(), Vec::new(), 0.0f64);
    for w in l.windows(2) {
        crete = crete.max(w[0].1.abs());
        if w[0].1 * w[1].1 < 0.0 {
            zeros.push(w[0].0 + (w[1].0 - w[0].0) * w[0].1 / (w[0].1 - w[1].1));
            cretes.push(crete);
            crete = 0.0;
        }
    }
    let debut = cretes.iter().position(|c| *c > 0.5 * grand)?;
    let fin = cretes.iter().rposition(|c| *c > 0.05 * grand)?;
    if fin < debut + 2 {
        return None;
    }
    let f = 0.5 * (fin - debut) as f64 / (zeros[fin] - zeros[debut]);
    let perte = (cretes[debut] / cretes[fin]).max(1.0001).ln() / (fin - debut) as f64;
    Some((f, (2.0 * f * perte / PI).max(1.0 / (zeros[fin] - zeros[debut])), energie))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_champ_a_ses_vraies_valeurs() {
        let t = |km: f64, soleil: f64| Trajet { distance: km * 1e3, sol: 0.01, soleil };
        let v = |f: f64, km: f64, s: f64| champ(f, 1e3, &t(km, s)) * 1e3;
        println!("un kilowatt a 1 MHz : {:.0} mV/m a 1 km, {:.2} a 50 km, {:.3} a 100 km, {:.5} a 500 km le jour, {:.4} la nuit", v(1e6, 1.0, 1.0), v(1e6, 50.0, 1.0), v(1e6, 100.0, 1.0), v(1e6, 500.0, 1.0), v(1e6, 500.0, -0.8));
        // Trois cents millivolts par metre a un kilometre ; les courbes de l'UIT-R P.368 donnent 0,3 a 0,7 mV/m a cent.
        assert!((270.0..305.0).contains(&v(1e6, 1.0, 1.0)) && (0.25..0.8).contains(&v(1e6, 100.0, 1.0)));
        // Les petites ondes portent la nuit : quelques dixiemes de millivolt a cinq cents kilometres, et presque rien le jour.
        assert!((0.03..0.6).contains(&v(1e6, 500.0, -0.8)) && v(1e6, 500.0, 1.0) < 0.1 * v(1e6, 500.0, -0.8));
        // Au-dela de ce que l'ionosphere renvoie, plus rien.
        assert!(ciel(60e6, 1e3, &t(1000.0, 1.0)) == 0.0 && ciel(10e6, 1e3, &t(2000.0, 1.0)) > 0.0);
        println!("bruit dans 3 kHz a 1 MHz : {:.2} uV/m le jour, {:.1} la nuit", bruit(1e6, 3e3, false) * 1e6, bruit(1e6, 3e3, true) * 1e6);
    }
    #[test]
    fn un_mat_est_une_antenne() {
        // Vingt metres de haut : un quart d'onde a 3,75 MHz ; a 1 MHz, 40 pi2 (h/lambda)2 = 1,76 ohm.
        let h: Vec<f64> = (0..20).map(|k| k as f64 + 0.5).collect();
        let f = Fouet::de(&h, 0.0, 20.0, 0.005);
        println!("vingt metres : {:.0} pF, {:.1} uH, resonne a {:.2} MHz, rayonne {:.2} ohms a 1 MHz", f.c * 1e12, f.l * 1e6, f.resonance() / 1e6, f.rayonne(1e6));
        assert!((f.resonance() / 3.747e6 - 1.0).abs() < 1e-3 && (f.rayonne(1e6) - 1.76).abs() < 0.1 && (90e-12..180e-12).contains(&f.c));
    }
    #[test]
    fn les_harmoniques_d_un_creneau() {
        let l: Vec<(f64, f64)> = (0..=4000).map(|k| (k as f64 / 4000.0, if k % 4000 < 2000 { 1.0 } else { -1.0 })).collect();
        let h = harmoniques(&l, 5);
        // 4/pi, zero, 4/(3 pi)...
        assert!((h[0] - 0.9003).abs() < 2e-3 && h[1] < 2e-3 && (h[2] - 0.3001).abs() < 2e-3);
        let l: Vec<(f64, f64)> = (0..6000).map(|k| k as f64 * 2e-8).map(|t| (t, (-t * 5e4).exp() * (TAU * 1e6 * t).sin())).collect();
        let (f, b, e) = sonnerie(&l).unwrap();
        // Un amortissement de 5e4 par seconde : une largeur de 15,9 kHz ; et l'energie 1 / 4a.
        assert!((f / 1e6 - 1.0).abs() < 1e-3 && (b / 15.9e3 - 1.0).abs() < 0.08 && (e / 5e-6 - 1.0).abs() < 0.02, "{f} {b} {e}");
    }
}
