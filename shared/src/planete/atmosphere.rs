//! La lumiere du ciel : ce que l'air de la Terre fait de celle du soleil et de la lune. Les molecules (Rayleigh) repandent le bleu,
//! les poussieres et les gouttes (Mie) blanchissent autour du soleil, l'ozone garde le bleu du crepuscule. Tout le reste en decoule :
//! le zenith plus sombre que l'horizon, le soleil rouge a son lever, le ciel noir vu de tres haut.
//!
//! Les coefficients sont ceux d'Eric Bruneton et de Sebastien Hillaire (« A Scalable and Production Ready Sky and Atmosphere
//! Rendering Technique », 2020). `client/src/ciel.wgsl` refait le meme calcul pour chaque pixel ; ici, il donne au jeu la couleur de
//! l'horizon, du zenith et du soleil, et l'exposition de l'oeil.
use glam::DVec3;

/// Ce que les molecules repandent par metre au niveau de la mer (rouge, vert, bleu), et la hauteur ou l'air s'amincit d'un facteur e.
/// (Le rouge, le vert et le bleu d'un ecran ne sont pas trois raies : ces nombres, et ceux de l'ozone, rendent a moins d'un centieme pres ce
/// que donne le meme calcul fait sur trente-deux longueurs d'onde, du plein jour au crepuscule.)
pub const RAYLEIGH: DVec3 = DVec3::new(7.06e-6, 14.2e-6, 32.2e-6);
pub const H_AIR: f64 = 8000.0;
/// Les aerosols : ce qu'ils repandent, ce qu'ils absorbent, leur hauteur.
pub const MIE: f64 = 3.996e-6;
pub const MIE_ABSORBE: f64 = 4.4e-6;
pub const H_MIE: f64 = 1200.0;
pub const MIE_G: f64 = 0.8;
/// L'ozone absorbe, autour de vingt-cinq kilometres.
pub const OZONE: DVec3 = DVec3::new(2.51e-6, 1.735e-6, 0.023e-6);
pub const RAYON: f64 = 6.371e6;
pub const HAUT: f64 = 100_000.0;
/// La pleine lune eclaire quatre cent mille fois moins que le soleil.
pub const LUNE: f64 = 2.5e-6;
/// Ce qu'eclaire la lune quand l'angle du soleil a la Terre, vu d'elle, est de `a` degres (0 : pleine) ; le soleil vaut 1. (Allen :
/// au quartier, dix fois moins que pleine, et non la moitie.)
pub fn lune(a: f64) -> f64 {
    LUNE * 10f64.powf(-0.4 * (0.026 * a + 4e-9 * a.powi(4)))
}
/// L'exposition de plein jour : ce qui fait d'un ciel de midi un ciel bleu a l'ecran.
pub const EXPOSITION: f64 = 20.0;

/// Combien d'air au niveau de la mer vaut le chemin qui part d'une couche de hauteur `h_c`, a l'altitude `h`, jusqu'a l'espace ; `mu` :
/// le cosinus de l'angle au zenith. (La fonction de Chapman, d'apres Christian Schuler.)
pub fn chemin(h: f64, mu: f64, h_c: f64) -> f64 {
    let x = (RAYON + h) / h_c;
    let c = (x * std::f64::consts::FRAC_PI_2).sqrt();
    let droit = c / ((c - 1.0) * mu.abs() + 1.0);
    let ch = if mu >= 0.0 {
        droit
    } else {
        // Le rayon plonge d'abord : deux fois le chemin depuis son point le plus bas, moins le bout de derriere.
        let x0 = (1.0 - mu * mu).max(0.0).sqrt() * x;
        2.0 * (x0 * std::f64::consts::FRAC_PI_2).sqrt() * (x - x0).min(60.0).exp() - droit
    };
    h_c * (-h / h_c).exp() * ch
}
/// Ce que l'ozone ajoute au chemin (m d'ozone plein) : trois couches emboitees, de dix a quarante kilometres, que le rayon traverse de
/// biais. Au couchant il en longe six cents kilometres : c'est ce qui bleuit le crepuscule.
fn ozone(h: f64, mu: f64) -> f64 {
    let r = RAYON + h;
    // Ou l'on est sur le rayon, depuis son point le plus bas ; et ou il perce chaque hauteur.
    let ici = r * mu;
    let perce = |haut: f64| ((haut - h) * (2.0 * RAYON + haut + h) + ici * ici).max(0.0).sqrt();
    let mut s = 0.0;
    for (bas, haut, part) in [(10e3, 40e3, 1.0 / 6.0), (15e3, 35e3, 1.0 / 3.0), (20e3, 30e3, 1.0 / 3.0)] {
        let (a, b) = (perce(bas), perce(haut));
        s += part * ((b - a) - (ici.clamp(-b, b) - ici.clamp(-a, a)));
    }
    s
}

/// La part de la lumiere d'un astre qui arrive a l'altitude `h` (rouge, vert, bleu) ; `mu` : le sinus de sa hauteur. `brume` : tant de
/// fois les aerosols d'un beau jour.
pub fn traverse(h: f64, mu: f64, brume: f64) -> DVec3 {
    traverse_sur(h, mu, brume, 0.0)
}
/// De combien la hauteur du soleil sur l'horizon change le long d'un bout de chemin de `dt` metres qui monte de `monte` metre par metre.
fn fondu(dt: f64, h: f64, monte: f64) -> f64 {
    dt * (1.0 / RAYON + monte.abs() / (2.0 * RAYON * h.max(100.0)).sqrt())
}
/// La meme, en moyenne sur un bout de chemin ou cette hauteur change de `large` : l'ombre de la Terre s'y fond.
fn traverse_sur(h: f64, mu: f64, brume: f64, large: f64) -> DVec3 {
    // La Terre le cache ; son disque de trente-deux minutes passe peu a peu (et l'air, qui courbe les rayons, le releve d'un demi-degre).
    let r = RAYON + h.max(0.0);
    let bord = -(1.0 - (RAYON / r).powi(2)).max(0.0).sqrt();
    let large = large + 0.0093;
    let vu = ((mu - bord + 0.00585) / large + 0.5).clamp(0.0, 1.0);
    if vu <= 0.0 {
        return DVec3::ZERO;
    }
    let mu = mu.max(bord);
    let t = RAYLEIGH * chemin(h, mu, H_AIR) + DVec3::splat((MIE + MIE_ABSORBE) * brume * chemin(h, mu, H_MIE)) + OZONE * ozone(h, mu);
    DVec3::new((-t.x).exp(), (-t.y).exp(), (-t.z).exp()) * vu
}

fn phase_air(c: f64) -> f64 {
    3.0 / (16.0 * std::f64::consts::PI) * (1.0 + c * c)
}
fn phase_mie(c: f64) -> f64 {
    let g = MIE_G;
    3.0 / (8.0 * std::f64::consts::PI) * (1.0 - g * g) * (1.0 + c * c) / ((2.0 + g * g) * (1.0 + g * g - 2.0 * g * c).powf(1.5))
}

/// Un astre qui eclaire l'air : sa direction et sa force (le soleil : 1).
#[derive(Clone, Copy, Debug)]
pub struct Astre {
    pub vers: DVec3,
    pub force: f64,
}

/// La lumiere du ciel (y vers le haut) dans la direction `d`, vue de l'altitude `h` ; le soleil vaut 1 hors de l'air.
pub fn ciel(h: f64, d: DVec3, astres: &[Astre], brume: f64) -> DVec3 {
    let h = h.max(1.0);
    let r = RAYON + h;
    let mu = d.y;
    // De la ou le regard entre dans l'air (de l'espace) jusqu'au sol, ou jusqu'au haut de l'air.
    let sol = mu * mu * r * r - (r * r - RAYON * RAYON);
    let air = mu * mu * r * r + (RAYON + HAUT).powi(2) - r * r;
    if air <= 0.0 {
        return DVec3::ZERO;
    }
    let debut = (-mu * r - air.sqrt()).max(0.0);
    let fin = if mu < 0.0 && sol >= 0.0 { -mu * r - sol.sqrt() } else { -mu * r + air.sqrt() };
    if fin <= debut {
        return DVec3::ZERO;
    }
    const N: usize = 24;
    let (mut l, mut passe, mut avant) = (DVec3::ZERO, DVec3::ONE, debut);
    for k in 0..N {
        let u = (k as f64 + 1.0) / N as f64;
        // Du sol, les pas s'allongent ; de l'espace, ils sont egaux.
        let bout = debut + (fin - debut) * u * if debut > 0.0 { 1.0 } else { u };
        let (t, dt) = ((avant + bout) / 2.0, bout - avant);
        avant = bout;
        let p = DVec3::new(0.0, r, 0.0) + d * t;
        let rp = p.length();
        let hp = (rp - RAYON).max(0.0);
        let (air, mie) = ((-hp / H_AIR).exp(), (-hp / H_MIE).exp() * brume);
        let diffus = RAYLEIGH * air;
        let perdu = diffus + DVec3::splat((MIE + MIE_ABSORBE) * mie) + OZONE * (1.0 - (hp - 25_000.0).abs() / 15_000.0).max(0.0);
        let reste = (-perdu * dt).to_array().map(f64::exp);
        let reste = DVec3::from(reste);
        let mut s = DVec3::ZERO;
        for a in astres.iter().filter(|a| a.force > 0.0) {
            let ma = p.dot(a.vers) / rp;
            let c = d.dot(a.vers);
            let direct = traverse_sur(hp, ma, brume, fondu(dt, hp, d.dot(p) / rp)) * a.force;
            s += direct * (diffus * phase_air(c) + DVec3::splat(MIE * mie * phase_mie(c)));
            // Ce qui a deja rebondi : presque pareil dans toutes les directions.
            s += deja(hp, ma) * a.force * (diffus + DVec3::splat(MIE * mie));
        }
        l += passe * s * (DVec3::ONE - reste) / perdu.max(DVec3::splat(1e-12));
        passe *= reste;
    }
    l
}

/// La lumiere qui a deja rebondi dans l'air au moins une fois (methode de Hillaire, 2020) : la table va du soleil au nadir au soleil au
/// zenith (en largeur, serree autour de l'horizon) et du sol au haut de l'air. Elle garde des logarithmes en base deux : du jour a la nuit
/// noire, il y a un facteur cent millions.
pub const DIFFUS: [usize; 2] = [96, 24];
pub fn diffus() -> &'static [[f32; 3]] {
    static T: std::sync::OnceLock<Vec<[f32; 3]>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let [l, h] = DIFFUS;
        let mut t = vec![[0.0f32; 3]; l * h];
        std::thread::scope(|s| {
            for (k, lignes) in t.chunks_mut(l * h / 8).enumerate() {
                s.spawn(move || {
                    for (i, c) in lignes.iter_mut().enumerate() {
                        let i = i + k * l * h / 8;
                        let x = (i % l) as f64 / (l - 1) as f64 * 2.0 - 1.0;
                        let y = (i / l) as f64 / (h - 1) as f64;
                        *c = rebondie(y * y * HAUT, x * x.abs()).to_array().map(|v| v.max(1e-12).log2() as f32);
                    }
                });
            }
        });
        t
    })
}
/// Ce que recoit de toutes parts un point a l'altitude `h`, le soleil (de force 1) a cette hauteur (`mu` : son sinus).
fn rebondie(h: f64, mu: f64) -> DVec3 {
    /// Ce que le sol renvoie, en moyenne (un cinquieme).
    const SOL: f64 = 0.2;
    const COTES: usize = 64;
    let r = RAYON + h.max(1.0);
    let soleil = DVec3::new((1.0 - mu * mu).max(0.0).sqrt(), mu, 0.0);
    let (mut lumiere, mut encore) = (DVec3::ZERO, DVec3::ZERO);
    for k in 0..COTES {
        let y = 1.0 - (2 * k + 1) as f64 / COTES as f64;
        let (a, c) = (k as f64 * 2.399_963, (1.0 - y * y).sqrt());
        let d = DVec3::new(a.cos() * c, y, a.sin() * c);
        let sol = y * y * r * r - (r * r - RAYON * RAYON);
        let touche = y < 0.0 && sol >= 0.0;
        let fin = if touche { -y * r - sol.sqrt() } else { -y * r + (y * y * r * r + (RAYON + HAUT).powi(2) - r * r).max(0.0).sqrt() };
        let (mut passe, mut avant) = (DVec3::ONE, 0.0);
        for j in 1..=20 {
            let u = j as f64 / 20.0;
            let bout = fin * u * u;
            let (t, dt) = ((avant + bout) / 2.0, bout - avant);
            avant = bout;
            let p = DVec3::new(0.0, r, 0.0) + d * t;
            let rp = p.length();
            let hp = (rp - RAYON).max(0.0);
            let mie = (-hp / H_MIE).exp();
            let repand = RAYLEIGH * (-hp / H_AIR).exp() + DVec3::splat(MIE * mie);
            let perdu = repand + DVec3::splat(MIE_ABSORBE * mie) + OZONE * (1.0 - (hp - 25_000.0).abs() / 15_000.0).max(0.0);
            let reste = DVec3::from((-perdu * dt).to_array().map(f64::exp));
            let part = passe * repand * (DVec3::ONE - reste) / perdu.max(DVec3::splat(1e-12));
            lumiere += part * traverse_sur(hp, p.dot(soleil) / rp, 1.0, fondu(dt, hp, d.dot(p) / rp)) / (4.0 * std::f64::consts::PI);
            encore += part;
            passe *= reste;
        }
        if touche {
            let p = (DVec3::new(0.0, r, 0.0) + d * fin).normalize();
            lumiere += passe * traverse(0.0, p.dot(soleil), 1.0) * p.dot(soleil).max(0.0) * SOL / std::f64::consts::PI;
        }
    }
    let n = COTES as f64;
    lumiere / n / (DVec3::ONE - encore / n)
}
/// La meme, lue dans la table.
pub fn deja(h: f64, mu: f64) -> DVec3 {
    let [l, n] = DIFFUS;
    let t = diffus();
    let x = (mu.signum() * mu.abs().sqrt() * 0.5 + 0.5).clamp(0.0, 1.0) * (l - 1) as f64;
    let y = (h / HAUT).clamp(0.0, 1.0).sqrt() * (n - 1) as f64;
    let (i, j) = ((x as usize).min(l - 2), (y as usize).min(n - 2));
    let (a, b) = (x - i as f64, y - j as f64);
    let at = |i: usize, j: usize| DVec3::from(t[j * l + i].map(|v| v as f64));
    let v = (at(i, j) * (1.0 - a) + at(i + 1, j) * a) * (1.0 - b) + (at(i, j + 1) * (1.0 - a) + at(i + 1, j + 1) * a) * b;
    DVec3::from(v.to_array().map(f64::exp2))
}

/// Combien l'oeil s'ouvre : plein jour, 1 ; la nuit, des milliers de fois, mais pas assez pour qu'elle paraisse claire.
pub fn oeil(h: f64, astres: &[Astre], brume: f64) -> f64 {
    static JOUR: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    let jour = *JOUR.get_or_init(|| clarte(0.0, &[Astre { vers: DVec3::new(0.0, 0.7, -0.714), force: 1.0 }], 1.0));
    (jour / clarte(h.min(3000.0), astres, brume).max(1e-12)).max(1.0).powf(0.74).min(9000.0)
}
/// La clarte du ciel, en moyenne : le zenith et quatre cotes.
fn clarte(h: f64, astres: &[Astre], brume: f64) -> f64 {
    let d = [DVec3::Y, DVec3::new(0.87, 0.5, 0.0), DVec3::new(-0.87, 0.5, 0.0), DVec3::new(0.0, 0.5, 0.87), DVec3::new(0.0, 0.5, -0.87)];
    d.into_iter().map(|d| ciel(h, d, astres, brume).dot(DVec3::new(0.2126, 0.7152, 0.0722))).sum::<f64>() / 5.0
}
/// Une lumiere a l'ecran (0 a 1), a cette exposition.
pub fn ecran(l: DVec3, expo: f64) -> [f32; 3] {
    (l * EXPOSITION * expo).to_array().map(|x| (1.0 - (-x.max(0.0)).exp()).powf(1.0 / 2.2) as f32)
}

/// La clarte moyenne autour d'un nuage : celle du ciel, et celle que le sol renvoie (un cinquieme).
pub fn moyenne(h: f64, astres: &[Astre], brume: f64) -> DVec3 {
    let mut s = ciel(h, DVec3::Y, astres, brume);
    for k in 0..8 {
        let a = k as f64 * std::f64::consts::TAU / 8.0;
        let y = if k % 2 == 0 { 0.25 } else { 0.65 };
        s += ciel(h, DVec3::new(a.cos(), y, a.sin()).normalize(), astres, brume);
    }
    let haut = s / 9.0;
    let sol = haut * 0.2 + astres.iter().map(|a| traverse(0.0, a.vers.y, brume) * a.force * a.vers.y.max(0.0)).fold(DVec3::ZERO, |a, b| a + b) * 0.2 / std::f64::consts::PI;
    (haut + sol) * 0.5
}

/// Les couleurs dont tout le jeu se sert.
#[derive(Clone, Copy, Debug)]
pub struct Couleurs {
    pub zenith: [f32; 3],
    pub horizon: [f32; 3],
    /// Celle de la lumiere du soleil qui arrive ici, la plus forte ramenee a 1.
    pub soleil: [f32; 3],
    pub expo: f32,
}
pub fn couleurs(h: f64, astres: &[Astre], brume: f64) -> Couleurs {
    let expo = oeil(h, astres, brume);
    // Tout autour, juste au-dessus de l'horizon.
    let tour = (0..6).map(|k| {
        let a = k as f64 * std::f64::consts::TAU / 6.0;
        ciel(h, DVec3::new(a.cos(), 0.05, a.sin()).normalize(), astres, brume)
    });
    let bas = tour.fold(DVec3::ZERO, |a, v| a + v) / 6.0;
    let t = astres.first().map_or(DVec3::ONE, |a| traverse(h, a.vers.y.max(0.0), brume));
    let m = t.max_element().max(1e-9);
    // Le haut du ciel se lit du cote ou l'astre n'eblouit pas.
    let dos = astres.first().map_or(DVec3::Z, |a| -DVec3::new(a.vers.x, 0.0, a.vers.z)).normalize_or(DVec3::Z);
    Couleurs { zenith: ecran(ciel(h, dos * 0.436 + DVec3::Y * 0.9, astres, brume), expo), horizon: ecran(bas, expo), soleil: (t / m).to_array().map(|x| x.powf(1.0 / 2.2) as f32), expo: expo as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn soleil(degres: f64) -> Astre {
        let a = degres.to_radians();
        Astre { vers: DVec3::new(0.0, a.sin(), a.cos()), force: 1.0 }
    }

    /// Hors de l'air, le ciel est noir, et la Terre garde son voile bleu.
    #[test]
    fn de_l_espace_le_ciel_est_noir() {
        for h in [99_999.0, 100_000.0, 100_001.0, 400_000.0, 2_000_000.0] {
            let c = couleurs(h, &[soleil(40.0)], 1.0);
            assert!(c.zenith.iter().chain(&c.horizon).chain(&c.soleil).all(|v| v.is_finite() && (0.0..=1.0).contains(v)), "{h} : {c:?}");
            assert!(c.zenith[2] < 0.01, "{h} : {c:?}");
            let bas = ciel(h, -DVec3::Y, &[soleil(40.0)], 1.0);
            assert!(bas.z > 1.5 * bas.x && bas.z > 0.003, "{h} : {bas:?}");
        }
        // Le voile ne depend pas de la hauteur, une fois l'air traverse.
        let (a, b) = (ciel(100_001.0, -DVec3::Y, &[soleil(40.0)], 1.0), ciel(2_000_000.0, -DVec3::Y, &[soleil(40.0)], 1.0));
        assert!((a - b).length() < 0.02 * a.length(), "{a:?} {b:?}");
    }

    /// La masse d'air : une au zenith, deux a trente degres, trente-huit a l'horizon.
    #[test]
    fn l_air_traverse() {
        let m = |h: f64| chemin(0.0, h.to_radians().sin(), H_AIR) / H_AIR;
        assert!((m(90.0) - 1.0).abs() < 0.01, "{}", m(90.0));
        // (La formule approchee en donne trois pour cent de moins.)
        assert!((m(30.0) - 2.0).abs() < 0.06, "{}", m(30.0));
        assert!((30.0..40.0).contains(&m(0.0)), "{}", m(0.0));
        // Le soleil au zenith garde neuf dixiemes de son rouge, trois quarts de son bleu ; a l'horizon, il n'a plus de bleu.
        let (z, h) = (traverse(0.0, 1.0, 1.0), traverse(0.0, 0.0, 1.0));
        assert!(z.x > 0.9 && (0.7..0.8).contains(&z.z), "{z:?}");
        assert!(h.x > 20.0 * h.y.max(1e-6) * 0.2 && h.z < 0.01 * h.x, "{h:?}");
        assert_eq!(traverse(0.0, -0.05, 1.0), DVec3::ZERO);
        assert!(traverse(10_000.0, -0.05, 1.0).x > 0.0, "de haut, on le voit encore");
    }

    /// Le ciel s'eteint au soir comme les mesures le disent (Explanatory Supplement to the Astronomical Almanac ; la lumiere du soleil hors
    /// de l'air vaut 133 000 lux) : au coucher, 450 lux environ ; a six degres sous l'horizon, 3,4 ; a douze, 0,008.
    #[test]
    fn le_crepuscule_s_eteint_comme_le_vrai() {
        let t = std::time::Instant::now();
        diffus();
        println!("la table : {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
        let lux = |s: f64| {
            let (n, m) = (16, 24);
            let mut e = 0.0;
            for i in 0..n {
                let z = ((i as f64 + 0.5) / n as f64 * 90.0).to_radians();
                for k in 0..m {
                    let a = k as f64 * std::f64::consts::TAU / m as f64;
                    let d = DVec3::new(z.sin() * a.cos(), z.cos(), z.sin() * a.sin());
                    e += ciel(0.0, d, &[soleil(s)], 1.0).dot(DVec3::new(0.2126, 0.7152, 0.0722)) * z.cos() * z.sin();
                }
            }
            e * (std::f64::consts::FRAC_PI_2 / n as f64) * (std::f64::consts::TAU / m as f64) * 133_000.0
        };
        for s in [60.0, 20.0, 10.0, 5.0, 2.0, 0.0, -0.8, -2.0, -3.0, -4.0, -6.0, -8.0, -9.0, -12.0, -15.0, -18.0] {
            println!("soleil {s:>5} : {:.3e} lux de ciel", lux(s));
        }
        for (s, vrai) in [(60.0, 10_000.0), (-0.8, 450.0), (-6.0, 3.4), (-12.0, 0.0083)] {
            let x = lux(s);
            assert!((0.45..2.2).contains(&(x / vrai)), "{s} : {x} lux, et {vrai} mesures");
        }
    }

    #[test]
    fn le_ciel_a_ses_couleurs() {
        for s in [60.0, 20.0, 5.0, 0.0, -4.0, -8.0, -12.0, -18.0] {
            let c = couleurs(0.0, &[soleil(s)], 1.0);
            println!("soleil {s:>5} : zenith {:.2?} horizon {:.2?} lumiere {:.2?} oeil {:.0}", c.zenith, c.horizon, c.soleil, c.expo);
        }
        let midi = couleurs(0.0, &[soleil(60.0)], 1.0);
        assert!(midi.zenith[2] > 1.5 * midi.zenith[0], "le zenith est bleu : {midi:?}");
        assert!(midi.horizon[0] > midi.zenith[0] + 0.1, "l'horizon est plus pale : {midi:?}");
        // Au couchant, l'horizon est orange du cote du soleil, et le zenith encore bleu.
        let couchant = [soleil(1.0)];
        let (e, d) = (oeil(0.0, &couchant, 1.0), DVec3::new(0.0, 0.03, 1.0).normalize());
        let vers = ecran(ciel(0.0, d, &couchant, 1.0), e);
        assert!(vers[0] > vers[2] + 0.15, "{vers:?}");
        let z = couleurs(0.0, &couchant, 1.0).zenith;
        assert!(z[2] > z[0], "{z:?}");
        // La nuit vient : chaque degre compte, et la nuit noire est noire.
        let clair = |s: f64| couleurs(0.0, &[soleil(s)], 1.0).zenith[2];
        assert!(clair(60.0) > clair(0.0) && clair(0.0) > clair(-6.0) && clair(-6.0) > clair(-12.0) && clair(-18.0) < 0.06);
        // De dix-huit kilometres, le ciel de midi est presque noir.
        let haut = ecran(ciel(30_000.0, DVec3::Y, &[soleil(60.0)], 1.0), 1.0);
        assert!(haut[2] < 0.25, "{haut:?}");
    }
}
