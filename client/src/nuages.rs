//! Les nuages de la Terre : leur forme (un bruit a trois dimensions, calcule une fois), et ce que le temps qu'il fait en decide. L'air
//! qui monte condense a cent vingt-cinq metres par degre d'ecart entre sa temperature et son point de rosee : c'est la leur base. Le
//! soleil de l'apres-midi en fait des cumulus, la pluie une nappe epaisse, l'orage une tour de onze kilometres. Le vrai vent de leur
//! altitude les pousse. `ciel.wgsl` les dessine ; les constantes d'ici sont aussi les siennes.
use glam::DVec3;
use shared::planete::{
    astres::Ciel,
    atmosphere::{self, Astre},
    climat::{self, Air},
    globe,
};

/// Le cote du bruit, en points, et la taille de sa tuile dans le monde, en metres ; la plus grande forme en couvre huit.
pub const COTE: usize = 96;
pub const TUILE: f64 = 6144.0;
pub const GRANDE: f64 = TUILE * 8.0;

fn hasard(x: u32, y: u32, z: u32, g: u32) -> u32 {
    let mut h = g ^ x.wrapping_mul(0x85EB_CA6B) ^ y.wrapping_mul(0xC2B2_AE35) ^ z.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^ (h >> 15)
}

/// Des cellules (Worley) qui se repetent toutes les `n` : 1 en leur coeur, 0 entre elles.
fn cellules(p: [f32; 3], n: u32, g: u32) -> f32 {
    let q = p.map(|x| x * n as f32);
    let i = q.map(|x| x.floor() as i32);
    let mut pres = 9.0f32;
    for dz in -1..=1 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let c = [i[0] + dx, i[1] + dy, i[2] + dz];
                let h = hasard(c[0].rem_euclid(n as i32) as u32, c[1].rem_euclid(n as i32) as u32, c[2].rem_euclid(n as i32) as u32, g);
                let a = [h & 1023, (h >> 10) & 1023, (h >> 20) & 1023].map(|v| v as f32 / 1023.0);
                let d = [0, 1, 2].map(|k| c[k] as f32 + a[k] - q[k]);
                pres = pres.min(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
            }
        }
    }
    1.0 - pres.sqrt().min(1.0)
}
/// Le bruit de Perlin, qui se repete de meme.
fn perlin(p: [f32; 3], n: u32, g: u32) -> f32 {
    let q = p.map(|x| x * n as f32);
    let i = q.map(|x| x.floor() as i32);
    let f = [0, 1, 2].map(|k| q[k] - i[k] as f32);
    let s = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let mut r = 0.0;
    for k in 0..8 {
        let b = [k & 1, (k >> 1) & 1, k >> 2];
        let c = [0, 1, 2].map(|j| (i[j] + b[j]).rem_euclid(n as i32) as u32);
        let h = hasard(c[0], c[1], c[2], g) % 12;
        let d = [0, 1, 2].map(|j| f[j] - b[j] as f32);
        let (u, v) = match h / 4 {
            0 => (d[0], d[1]),
            1 => (d[0], d[2]),
            _ => (d[1], d[2]),
        };
        let pente = (if h & 1 == 0 { u } else { -u }) + if h & 2 == 0 { v } else { -v };
        r += pente * (0..3).map(|j| if b[j] == 1 { s[j] } else { 1.0 - s[j] }).product::<f32>();
    }
    r
}

/// Le bruit : en rouge, la masse des nuages (chaque valeur aussi frequente que les autres : un seuil de 0,7 en garde trois dixiemes) ; en
/// vert, bleu et alpha, des choux-fleurs de plus en plus fins.
pub struct Bruit {
    pub niveaux: Vec<(usize, Vec<u8>)>,
}
impl Bruit {
    pub fn nouveau() -> Bruit {
        let n = COTE;
        let mut masse = vec![0.0f32; n * n * n];
        let mut fins = vec![[0u8; 3]; n * n * n];
        std::thread::scope(|s| {
            for (k, (m, f)) in masse.chunks_mut(n * n * n / 8).zip(fins.chunks_mut(n * n * n / 8)).enumerate() {
                s.spawn(move || {
                    for (i, (m, f)) in m.iter_mut().zip(f.iter_mut()).enumerate() {
                        let i = i + k * n * n * n / 8;
                        let p = [i % n, i / n % n, i / n / n].map(|v| (v as f32 + 0.5) / n as f32);
                        let (a, b, c) = (cellules(p, 6, 1), cellules(p, 12, 2), cellules(p, 24, 3));
                        let doux = perlin(p, 4, 4) + 0.5 * perlin(p, 8, 5) + 0.25 * perlin(p, 16, 6);
                        let rond = 0.6 * cellules(p, 4, 7) + 0.28 * cellules(p, 9, 8) + 0.12 * b;
                        *m = 0.55 * doux + rond;
                        *f = [a, b, c].map(|v| (v * 255.0) as u8);
                    }
                });
            }
        });
        // Chaque valeur prend son rang.
        let mut l = masse.clone();
        l.sort_unstable_by(f32::total_cmp);
        let rangs: Vec<f32> = (0..=255).map(|k| l[(k * (l.len() - 1)) / 255]).collect();
        let base: Vec<u8> = masse.iter().zip(&fins).flat_map(|(m, f)| [rangs.partition_point(|r| r < m).min(255) as u8, f[0], f[1], f[2]]).collect();
        let mut niveaux = vec![(n, base)];
        // De loin, des versions plus petites.
        while niveaux.last().unwrap().0 > 12 {
            let (n, v) = niveaux.last().unwrap();
            let (n, m) = (*n, n / 2);
            let mut w = Vec::with_capacity(m * m * m * 4);
            for z in 0..m {
                for y in 0..m {
                    for x in 0..m {
                        for c in 0..4 {
                            let s: u32 = (0..8).map(|k| v[(((2 * z + (k >> 2)) * n + 2 * y + (k >> 1 & 1)) * n + 2 * x + (k & 1)) * 4 + c] as u32).sum();
                            w.push((s / 8) as u8);
                        }
                    }
                }
            }
            niveaux.push((m, w));
        }
        Bruit { niveaux }
    }

    /// La masse en ce point de la tuile (0 a 1 de cote, et elle se repete), entre les points.
    fn masse(&self, q: DVec3) -> f64 {
        let (n, v) = &self.niveaux[0];
        let p = q.to_array().map(|x| x.rem_euclid(1.0) * *n as f64 - 0.5);
        let i = p.map(|x| x.floor());
        let f = [0, 1, 2].map(|k| p[k] - i[k]);
        let at = |d: [usize; 3]| {
            let c = [0, 1, 2].map(|k| (i[k] as i64 + d[k] as i64).rem_euclid(*n as i64) as usize);
            v[((c[2] * n + c[1]) * n + c[0]) * 4] as f64 / 255.0
        };
        (0..8).map(|k| [k & 1, k >> 1 & 1, k >> 2]).map(|d| at(d) * (0..3).map(|j| if d[j] == 1 { f[j] } else { 1.0 - f[j] }).product::<f64>()).sum()
    }
}

/// Ce que le temps fait des nuages d'ici.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Couche {
    /// Leur base et leur sommet, en metres au-dessus de la mer.
    pub bas: f32,
    pub haut: f32,
    /// 0 : une nappe (stratus) ; 1 : des tas (cumulus).
    pub tas: f32,
    /// La part du ciel qu'ils couvrent.
    pub couvert: f32,
    /// Les voiles de glace, tout en haut (cirrus).
    pub voile: f32,
    /// Combien de fois les poussieres et les gouttes d'un beau jour il y a dans l'air.
    pub brume: f32,
}

/// Le point de rosee (Magnus), en degres.
pub fn rosee(degres: f32, humide: f32) -> f32 {
    let g = (humide.clamp(1.0, 100.0) / 100.0).ln() + 17.62 * degres / (243.12 + degres);
    243.12 * g / (17.62 - g)
}

/// `sol` : l'altitude du sol ; `soleil` : le sinus de la hauteur du soleil.
pub fn couche(a: &Air, sol: f32, soleil: f32) -> Couche {
    let t = &a.temps;
    let base = (125.0 * (t.degres - rosee(t.degres, a.humide))).clamp(180.0, 3800.0);
    // Le soleil chauffe le sol, l'air monte en bulles.
    let bulles = (soleil * 1.6).clamp(0.0, 1.0) * ((t.degres - 2.0) / 16.0).clamp(0.15, 1.0);
    let voile = (t.nuages * 1.1 + 0.15).min(1.0);
    let brume = 1.0 + ((a.humide - 55.0) / 45.0).clamp(0.0, 1.0).powi(2) * 3.0 + a.averse.min(8.0) * 1.2;
    let (bas, epais, tas) = if t.orage {
        (base.min(1400.0), 10_000.0, 1.0)
    } else if t.pluie {
        // La nappe de la pluie traine bas, et monte haut.
        (base.min(900.0), 3200.0, 0.15 + 0.4 * bulles)
    } else {
        (base + 150.0, 350.0 + 1500.0 * bulles * (0.35 + 0.65 * t.nuages), (0.25 + 0.9 * bulles).min(1.0))
    };
    Couche { bas: sol + bas, haut: sol + bas + epais, tas, couvert: t.nuages.max(t.pluie as u8 as f32), voile, brume }
}

/// L'etat des nuages d'un joueur : il suit le temps peu a peu, et le vent les pousse.
#[derive(Clone, Copy)]
pub struct Nuages {
    pub couche: Couche,
    cible: Couche,
    /// Ce que le vent a parcouru, en bas et en haut, dans l'espace (m).
    pub chemin: [DVec3; 2],
    vents: [DVec3; 2],
    jd: f64,
    relu: f32,
    pub expo: f32,
}
impl Default for Nuages {
    fn default() -> Nuages {
        let c = Couche { bas: 1200.0, haut: 2000.0, tas: 1.0, couvert: 0.0, voile: 0.0, brume: 1.0 };
        Nuages { couche: c, cible: c, chemin: [DVec3::ZERO; 2], vents: [DVec3::ZERO; 2], jd: 0.0, relu: -1.0, expo: 1.0 }
    }
}
impl Nuages {
    /// Une image de plus, `dt` secondes apres la precedente ; `d` : la verticale du lieu ; `force` : le temps qu'on impose (`/meteo`).
    pub fn suivre(&mut self, dt: f32, d: DVec3, sol: f32, ciel: &Ciel, soleil: f32, force: Option<(bool, bool)>) {
        self.relu -= dt;
        let saut = (ciel.jd - self.jd).abs() > 0.02;
        if self.relu <= 0.0 || saut {
            self.relu = 1.0;
            let mut a = climat::air_en(d, sol as f64 + 2.0, ciel);
            if let Some((pluie, orage)) = force {
                if a.temps.pluie && !pluie {
                    (a.temps.nuages, a.averse) = (a.temps.nuages.min(0.35), 0.0);
                    a.humide = a.humide.min(60.0);
                }
                (a.temps.pluie, a.temps.orage) = (pluie, orage);
            }
            self.cible = couche(&a, sol, soleil);
            let [est, sud] = globe::est_sud(d);
            self.vents = [self.cible.bas as f64 + 300.0, 9500.0].map(|y| {
                let v = climat::air_en(d, y, ciel).vent;
                est * v[0] as f64 - sud * v[1] as f64
            });
        }
        // Le temps du monde, sans courir plus d'une minute par seconde : on ne verrait plus rien.
        let monde = ((ciel.jd - self.jd) * 86_400.0).clamp(0.0, dt as f64 * 60.0);
        self.jd = ciel.jd;
        for (c, v) in self.chemin.iter_mut().zip(self.vents) {
            *c = (*c + v * monde) % GRANDE;
        }
        let k = if saut { 1.0 } else { 1.0 - (-(dt as f64).max(monde * 0.2) as f32 / 12.0).exp() };
        let (a, b) = (&mut self.couche, &self.cible);
        for (x, y) in [(&mut a.bas, b.bas), (&mut a.haut, b.haut), (&mut a.tas, b.tas), (&mut a.couvert, b.couvert), (&mut a.voile, b.voile), (&mut a.brume, b.brume)] {
            *x += (y - *x) * k;
        }
    }

    /// D'ou souffle le vent d'altitude.
    pub fn jet(&self) -> DVec3 {
        self.vents[1].try_normalize().unwrap_or(DVec3::X)
    }
    /// Ce qui eclaire l'air, dans le repere du joueur : le soleil, puis la lune. `eclipse` : la part cachee de chacun.
    pub fn astres(&self, l: &crate::horizon::Lieu, ciel: &Ciel, eclipse: [f32; 2]) -> [Astre; 2] {
        let moi = l.axes.transpose();
        // L'angle du soleil a la Terre, vu de la lune.
        let a = (-(ciel.lune - l.oeil)).angle_between(ciel.soleil - ciel.lune).to_degrees();
        [
            Astre { vers: moi * ciel.vers_le_soleil(), force: (1.0 - eclipse[0] as f64 * 0.999_99).max(1e-5) },
            Astre { vers: moi * ciel.vers_la_lune(l.oeil), force: atmosphere::lune(a) * (1.0 - 0.9995 * eclipse[1] as f64) },
        ]
    }

    /// La lumiere des nuages vus d'en dessous : tout ce que le soleil et le ciel y versent, et ce qui en descend ; puis de combien l'oeil
    /// s'ouvre en plus a leur ombre. (En plein jour, pas du tout : un orage doit rester sombre.) La loi de `sous_la_nappe`, dans `ciel.wgsl`.
    pub fn dessous(&self, altitude: f64, astres: &[Astre], expo: f32) -> (DVec3, f32) {
        let (c, h) = (&self.couche, altitude.clamp(0.0, 6000.0));
        let clarte = |l: DVec3| l.dot(DVec3::new(0.2126, 0.7152, 0.0722));
        let ciel = atmosphere::moyenne(h, astres, c.brume as f64);
        let droit: DVec3 = astres.iter().map(|a| atmosphere::traverse(h, a.vers.y, c.brume as f64) * a.force * a.vers.y.max(0.0)).sum();
        let tau = (c.haut - c.bas) as f64 * 0.6 * EXTINCTION;
        let l = (droit * 0.318 + DVec3::splat(clarte(ciel)).lerp(ciel, 0.6)) * (1.0 - 0.5 * c.tas as f64) / (1.0 + 0.11 * tau);
        let perdu = (clarte(ciel).max(1e-12) / clarte(l).max(1e-12)).max(1.0).powf(0.7) as f32;
        (l, 1.0 + (perdu - 1.0) * (1.0 - 1.0 / expo.max(1.0)))
    }

    /// Ou lire le bruit pour l'oeil, en bas et en haut.
    pub fn origine(&self, oeil: DVec3) -> [DVec3; 2] {
        self.chemin.map(|c| (oeil - c).rem_euclid(DVec3::splat(GRANDE)))
    }

    /// Ce qui arrive du soleil jusqu'a l'oeil a travers les nuages : ses rayons droits (ceux qui font les ombres), et toute sa lumiere, rebonds
    /// compris. Le meme calcul que `densite` de `ciel.wgsl`, sans les details.
    pub fn passe(&self, b: &Bruit, oeil: DVec3, altitude: f64, haut: DVec3, soleil: DVec3) -> [f32; 2] {
        let c = &self.couche;
        let monte = haut.dot(soleil);
        if altitude > c.haut as f64 || monte < 0.03 || c.couvert < 0.01 {
            return [1.0; 2];
        }
        let o = self.origine(oeil)[0];
        let (a, z) = ((c.bas as f64 - altitude).max(0.0) / monte, (c.haut as f64 - altitude) / monte);
        const N: usize = 12;
        let pas = (z - a) / N as f64;
        let mut t = 0.0;
        for k in 0..N {
            let l = a + pas * (k as f64 + 0.5);
            let q = o + soleil * l;
            let h = (altitude + l * monte - c.bas as f64) / (c.haut - c.bas) as f64;
            t += densite(b.masse(q / TUILE), b.masse(q / GRANDE), h, c.couvert as f64, c.tas as f64) * pas * EXTINCTION;
        }
        [(-t).exp() as f32, (1.0 / (1.0 + 0.11 * t)) as f32]
    }
}

/// Ce qu'un metre de nuage plein ote a la lumiere.
pub const EXTINCTION: f64 = 0.04;
/// Combien de nuage il y a (0 a 1), d'apres la masse du bruit et la grande forme, a la hauteur `h` de la couche (0 a 1).
pub fn densite(masse: f64, grande: f64, h: f64, couvert: f64, tas: f64) -> f64 {
    if !(0.0..1.0).contains(&h) {
        return 0.0;
    }
    let m = masse + (grande - 0.5) * 0.5;
    // Le fond est plat ; une nappe garde sa largeur, un tas se resserre en montant.
    let pied = (h / 0.06).min(1.0);
    let nappe = 1.0 - ((h - 0.6) / 0.4).clamp(0.0, 1.0).powi(2);
    let dome = (1.0 - h * h).max(0.0).sqrt() * (1.0 - 0.25 * h);
    let forme = pied * (nappe + (dome - nappe) * tas);
    // Ce qu'on voit couvert du sol est plus que ce qu'une tranche en contient.
    let c = (0.918 * couvert.powf(0.667) + 0.25 * couvert.powf(6.7)) * (1.0 + 0.12 * tas) - 0.25 * (1.0 - 12.0 * couvert).max(0.0);
    // Le bord se dilue dans l'air sec ; et plus on monte, plus il y a d'eau.
    let x = ((m - 1.0 + c * forme) * (2.5 + 3.5 * tas)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x) * (1.0 - (0.55 - 0.55 * (h * 2.5).min(1.0)) * tas)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le bruit se repete sans couture, et sa masse prend toutes les valeurs aussi souvent.
    #[test]
    fn le_bruit_est_egal() {
        let t = std::time::Instant::now();
        let b = Bruit::nouveau();
        println!("le bruit : {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
        let (n, v) = &b.niveaux[0];
        assert_eq!((v.len(), b.niveaux.iter().map(|x| x.0).collect::<Vec<_>>()), (n * n * n * 4, vec![96, 48, 24, 12]));
        for s in [64, 128, 192] {
            let part = v.chunks(4).filter(|c| c[0] < s).count() as f64 / (v.len() / 4) as f64;
            assert!((part - s as f64 / 255.0).abs() < 0.02, "{s} : {part}");
        }
        let bord: f64 = (0..n * n).map(|i| (v[(i * n) * 4] as f64 - v[(i * n + n - 1) * 4] as f64).abs()).sum::<f64>() / (n * n) as f64;
        let dedans: f64 = (0..n * n).map(|i| (v[(i * n + 40) * 4] as f64 - v[(i * n + 41) * 4] as f64).abs()).sum::<f64>() / (n * n) as f64;
        assert!(bord < 1.5 * dedans, "{bord} {dedans}");
    }

    /// Le ciel est couvert comme le temps le dit : vu du sol, autant de trous que la part de bleu.
    #[test]
    fn la_part_couverte() {
        let b = Bruit::nouveau();
        for tas in [0.0, 1.0] {
            for c in [0.0, 0.25, 0.5, 0.8, 1.0] {
                let n = (0..3000)
                    .filter(|k| {
                        let (x, z) = ((k * 7919 % 48_611) as f64, (k * 104_729 % 47_533) as f64);
                        let t: f64 = (0..10).map(|j| (j as f64 + 0.5) / 10.0).map(|h| densite(b.masse(DVec3::new(x, h * 800.0, z) / TUILE), b.masse(DVec3::new(x, h * 800.0, z) / GRANDE), h, c, tas)).sum();
                        t * 80.0 * EXTINCTION > 0.7
                    })
                    .count() as f64
                    / 3000.0;
                println!("tas {tas} : {c} demande, {n:.2} couvert");
                assert!((n - c).abs() < 0.2, "tas {tas}, {c} : {n}");
            }
        }
    }

    /// Plus les nuages sont epais, moins il en descend de jour, et il est gris ; l'oeil n'y remedie qu'une fois le soir venu.
    #[test]
    fn l_orage_est_sombre() {
        let sous = |haut: f32, tas: f32, soleil: f64, expo: f32| {
            let n = Nuages { couche: Couche { bas: 1000.0, haut, tas, couvert: 1.0, voile: 1.0, brume: 2.0 }, ..Default::default() };
            let a = soleil.to_radians();
            n.dessous(400.0, &[Astre { vers: DVec3::new(0.0, a.sin(), a.cos()), force: 1.0 }], expo)
        };
        let [nappe, pluie, orage] = [(1500.0, 0.2), (4200.0, 0.4), (11_000.0, 1.0)].map(|(h, t)| sous(h, t, 60.0, 1.0));
        assert!(nappe.0.y > 2.5 * pluie.0.y && pluie.0.y > 2.5 * orage.0.y, "{nappe:?} {pluie:?} {orage:?}");
        assert!([nappe, pluie, orage].iter().all(|l| l.1 == 1.0 && (l.0.x / l.0.z - 1.0).abs() < 0.25), "{nappe:?} {pluie:?} {orage:?}");
        let soir = sous(4200.0, 0.4, -6.0, 40.0);
        assert!(soir.0.y < 0.2 * pluie.0.y && (3.0..10.0).contains(&soir.1), "{soir:?}");
        // Sans lune ni soleil, rien a voir, et rien a ouvrir de plus.
        let nuit = sous(4200.0, 0.4, -50.0, 9000.0);
        assert!(nuit.0.is_finite() && nuit.1.is_finite(), "{nuit:?}");
    }

    /// Le temps fait les nuages : la base des cumulus suit l'humidite, la pluie les abaisse, l'orage les dresse.
    #[test]
    fn le_temps_fait_les_nuages() {
        assert!((rosee(20.0, 50.0) - 9.3).abs() < 0.2, "{}", rosee(20.0, 50.0));
        let ciel = Ciel::new(100, 0.25);
        let mut a = climat::air_en(globe::direction_latlon(47.0, 2.0), 100.0, &ciel);
        (a.temps.degres, a.humide, a.averse) = (24.0, 45.0, 0.0);
        (a.temps.pluie, a.temps.orage, a.temps.nuages) = (false, false, 0.4);
        let beau = couche(&a, 100.0, 0.9);
        assert!((1500.0..2000.0).contains(&beau.bas) && beau.tas > 0.8, "{beau:?}");
        (a.temps.pluie, a.humide, a.averse) = (true, 92.0, 3.0);
        let pluie = couche(&a, 100.0, 0.5);
        assert!(pluie.bas < 400.0 && pluie.couvert == 1.0 && pluie.haut - pluie.bas > 3000.0, "{pluie:?}");
        a.temps.orage = true;
        let orage = couche(&a, 100.0, 0.5);
        assert!(orage.haut > 9000.0, "{orage:?}");
    }
}
