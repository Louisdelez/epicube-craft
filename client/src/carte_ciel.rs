//! Le climat sur la carte du monde et sur le globe (fiche 12 du plan de la Terre) : temperatures, vents, courants marins,
//! pluie, nuages, pression, humidite, cyclones et fuseaux horaires, tels qu'ils sont a cet instant de la partie. Tout se
//! calcule du lieu et de l'instant, comme le temps du jeu. Les vents et les courants se voient couler.
use crate::menu::{W, WHITE};
use crate::ui::Ui;
use shared::planete::air::{self, beaufort};
use shared::planete::astres::Ciel;
use shared::planete::climat::{self, Air};
use shared::planete::{courants, fuseaux, globe};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Ce que le bouton montre tour a tour.
pub const COUCHES: [&str; 10] = ["Climat", "Températures", "Vents", "Courants marins", "Pluie et neige", "Nuages", "Pression", "Humidité", "Cyclones", "Fuseaux horaires"];
const TEMPERATURES: usize = 1;
const VENTS: usize = 2;
const COURANTS: usize = 3;
const PLUIE: usize = 4;
const NUAGES: usize = 5;
const PRESSION: usize = 6;
const HUMIDITE: usize = 7;
const CYCLONES: usize = 8;
const FUSEAUX: usize = 9;

/// Une couleur par valeur ; entre deux, on melange.
type Rampe = &'static [(f32, u32)];
const CHAUD_FROID: Rampe = &[(-60.0, 0x5A2A8C), (-35.0, 0x7C4AC8), (-15.0, 0x3A6AE0), (0.0, 0x8AD8F0), (10.0, 0x58C070), (20.0, 0xF0E050), (30.0, 0xF08A30), (40.0, 0xD03028), (50.0, 0x701020)];
const SOUFFLES: Rampe = &[(0.0, 0x24406C), (5.0, 0x2E8AA0), (10.0, 0x6CC86A), (16.0, 0xF0D848), (25.0, 0xE85A30), (45.0, 0xB02A90)];
const FLOTS: Rampe = &[(0.0, 0x142850), (0.15, 0x1E5A98), (0.4, 0x2EB0C0), (0.8, 0xF0E070), (1.5, 0xF06030)];
const AVERSES: Rampe = &[(0.1, 0x9AC8F0), (2.0, 0x3A8AE8), (6.0, 0x2A4AC8), (15.0, 0xA040C0), (40.0, 0xF05080)];
const POIDS: Rampe = &[(960.0, 0x7A2AA0), (990.0, 0x3A6AD8), (1005.0, 0x7AC8E0), (1013.0, 0xE8E8D0), (1025.0, 0xF0B050), (1045.0, 0xC84A20)];
const VAPEUR: Rampe = &[(5.0, 0xA8682A), (35.0, 0xE8D090), (60.0, 0xB0E0B8), (80.0, 0x38A8A0), (100.0, 0x1A4A8A)];

fn couleur(r: Rampe, v: f32) -> [f32; 3] {
    let k = r.iter().position(|p| v <= p.0).unwrap_or(r.len() - 1).max(1);
    let (a, b) = (r[k - 1], r[k]);
    let t = ((v - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    [16, 8, 0].map(|d| ((a.1 >> d & 255) as f32 * (1.0 - t) + (b.1 >> d & 255) as f32 * t) / 255.0)
}

/// La couleur d'un fuseau : l'heure pleine change de teinte, la demie est plus sombre.
fn du_fuseau(avance: i32) -> [f32; 3] {
    const T: [u32; 6] = [0x4A90D8, 0x58B868, 0xE8C848, 0xE08040, 0xC85A8A, 0x8A6AC8];
    let c = T[avance.div_euclid(60).rem_euclid(6) as usize];
    let k = if avance.rem_euclid(60) == 0 { 255.0 } else { 390.0 };
    [16, 8, 0].map(|d| (c >> d & 255) as f32 / k)
}

/// Les villes dont on montre l'heure.
const VILLES: [(&str, f64, f64); 18] = [
    ("Honolulu", 21.3, -157.9), ("Anchorage", 61.2, -149.9), ("Los Angeles", 34.0, -118.2), ("Mexico", 19.4, -99.1), ("New York", 40.7, -74.0), ("Sao Paulo", -23.5, -46.6),
    ("Reykjavik", 64.1, -21.9), ("Dakar", 14.7, -17.4), ("Genève", 46.2, 6.1), ("Le Caire", 30.0, 31.2), ("Johannesburg", -26.2, 28.0), ("Moscou", 55.8, 37.6),
    ("Delhi", 28.6, 77.2), ("Bangkok", 13.8, 100.5), ("Pékin", 39.9, 116.4), ("Tokyo", 35.7, 139.7), ("Sydney", -33.9, 151.2), ("Auckland", -36.8, 174.8),
];

/// La grille de l'air : un point par degre.
const L: usize = 361;
const H: usize = 181;

/// L'air de toute la Terre a un instant.
struct Grille {
    jd: f64,
    /// La temperature, la pluie (negative : de la neige), les nuages, la pression, l'humidite, le vent.
    points: Vec<[f32; 7]>,
}

impl Grille {
    fn faire(jd: f64) -> Grille {
        let ciel = Ciel::du(jd);
        let points = (0..L * H)
            .map(|k| {
                let a = au_sol([90.0 - (k / L) as f64, (k % L) as f64 - 180.0], &ciel);
                [a.temps.degres, if a.temps.neige { -a.averse } else { a.averse }, a.temps.nuages, a.pression_mer, a.humide, a.vent[0], a.vent[1]]
            })
            .collect();
        Grille { jd, points }
    }

    fn en([la, lo]: [f64; 2]) -> [(usize, f32); 4] {
        let (y, x) = ((90.0 - la).clamp(0.0, H as f64 - 1.001), (lo + 180.0).clamp(0.0, L as f64 - 1.001));
        let (k, fy, fx) = (y as usize * L + x as usize, y.fract() as f32, x.fract() as f32);
        [(k, (1.0 - fx) * (1.0 - fy)), (k + 1, fx * (1.0 - fy)), (k + L, (1.0 - fx) * fy), (k + L + 1, fx * fy)]
    }

    fn lire(&self, l: [f64; 2], quoi: usize) -> f32 {
        Self::en(l).iter().map(|(k, a)| self.points[*k][quoi] * a).sum()
    }
}

/// L'air au ras du sol de ce lieu.
fn au_sol(l: [f64; 2], ciel: &Ciel) -> Air {
    let sol = air::normales(l[0], l[1], air::annee(ciel.jd)).sol.max(0.0) as f64;
    climat::air_en(globe::direction_latlon(l[0], l[1]), sol, ciel)
}

/// Un grain que le vent ou le courant emporte : ou il est passe, et ce qu'il lui reste a vivre.
struct Grain {
    trace: Vec<[f64; 2]>,
    vie: f32,
}

const GRAINS: usize = 900;
/// Une trace garde ses derniers points, un tous les vingtiemes de seconde.
const TRACE: usize = 9;

pub struct Voile {
    pub couche: usize,
    grille: Option<Arc<Grille>>,
    faites: (Sender<Arc<Grille>>, Receiver<Arc<Grille>>),
    en_cours: bool,
    grains: Vec<Grain>,
    /// Le dernier pas des grains.
    tic: std::time::Instant,
    hasard: u32,
    /// Les cyclones du moment, et leur chemin des cinq derniers jours.
    chemins: (f64, Vec<(air::Oeil, Vec<[f64; 2]>)>),
    /// Les bandes des fuseaux a l'ecran, et la vue pour laquelle elles sont faites.
    bandes: (Vec<u64>, Vec<([f32; 4], [f32; 3])>),
}

impl Voile {
    pub fn new() -> Voile {
        Voile { couche: 0, grille: None, faites: channel(), en_cours: false, grains: Vec::new(), tic: std::time::Instant::now(), hasard: 0x9E37_79B9, chemins: (f64::NAN, Vec::new()), bandes: (Vec::new(), Vec::new()) }
    }

    pub fn suivant(&mut self) {
        self.couche = (self.couche + 1) % COUCHES.len();
        self.grains.clear();
    }

    fn tirer(&mut self) -> f32 {
        self.hasard ^= self.hasard << 13;
        self.hasard ^= self.hasard >> 17;
        self.hasard ^= self.hasard << 5;
        (self.hasard >> 8) as f32 / (1u32 << 24) as f32
    }

    /// Demande l'air de la Terre a un autre fil quand celui qu'on a date de plus d'un quart d'heure.
    fn rafraichir(&mut self, jd: f64) {
        while let Ok(g) = self.faites.1.try_recv() {
            (self.grille, self.en_cours) = (Some(g), false);
        }
        if self.en_cours || matches!(self.couche, 0 | COURANTS | FUSEAUX) || self.grille.as_ref().is_some_and(|g| (g.jd - jd).abs() < 0.0104) {
            return;
        }
        let envoi = self.faites.0.clone();
        let faire = move || {
            let _ = envoi.send(Arc::new(Grille::faire(jd)));
        };
        self.en_cours = shared::fils::confier(shared::fils::Urgence::Lointain, faire);
    }

    /// La vitesse de ce qui coule ici, vers l'est et vers le nord, en metres par seconde.
    fn flot(&self, l: [f64; 2], annee: f64) -> [f32; 2] {
        if self.couche == COURANTS {
            return courants::courant(l[0], l[1], annee).map(|v| v as f32);
        }
        self.grille.as_ref().map_or([0.0; 2], |g| [g.lire(l, 5), g.lire(l, 6)])
    }

    fn teinte(&self, l: [f64; 2], annee: f64) -> [f32; 4] {
        let de = |c: [f32; 3], a: f32| [c[0], c[1], c[2], a];
        if self.couche == COURANTS {
            let v = courants::courant(l[0], l[1], annee);
            let n = v[0].hypot(v[1]) as f32;
            return de(couleur(FLOTS, n), if n > 0.0 { 0.72 } else { 0.0 });
        }
        let Some(g) = &self.grille else { return [0.0; 4] };
        match self.couche {
            TEMPERATURES => de(couleur(CHAUD_FROID, g.lire(l, 0)), 0.68),
            VENTS => de(couleur(SOUFFLES, g.lire(l, 5).hypot(g.lire(l, 6))), 0.62),
            CYCLONES => de(couleur(SOUFFLES, g.lire(l, 5).hypot(g.lire(l, 6))), 0.45),
            PLUIE => {
                let v = g.lire(l, 1);
                de(if v < 0.0 { [0.96, 0.97, 1.0] } else { couleur(AVERSES, v) }, (v.abs() * 3.0).min(0.8))
            }
            NUAGES => de([0.97; 3], g.lire(l, 2) * 0.85),
            PRESSION => de(couleur(POIDS, g.lire(l, 3)), 0.62),
            HUMIDITE => de(couleur(VAPEUR, g.lire(l, 4)), 0.62),
            _ => [0.0; 4],
        }
    }

    /// Peint la couche dans `cadre` : `ou` donne le lieu sous un point de l'ecran, `vers` l'inverse ; `metre`, ce que vaut un
    /// metre en pixels.
    pub fn peindre(&mut self, wd: &mut W, cadre: [f32; 4], ciel: &Ciel, metre: f32, ou: impl Fn(f32, f32) -> Option<[f64; 2]>, vers: impl Fn([f64; 2]) -> Option<(f32, f32)>) {
        self.rafraichir(ciel.jd);
        if self.couche == 0 {
            return;
        }
        let s = wd.s.max(1.0);
        let annee = air::annee(ciel.jd);
        let pas = if self.couche == FUSEAUX { 2.5 * s } else { 5.0 * s }.max((cadre[2] - cadre[0]) / if self.couche == FUSEAUX { 420.0 } else { 170.0 });
        let (nx, ny) = (((cadre[2] - cadre[0]) / pas).ceil() as usize, ((cadre[3] - cadre[1]) / pas).ceil() as usize);
        let x = |i: usize| (cadre[0] + i as f32 * pas).min(cadre[2]);
        let y = |j: usize| (cadre[1] + j as f32 * pas).min(cadre[3]);
        if self.couche == FUSEAUX {
            // Des bandes d'une seule couleur, ligne par ligne : les limites restent nettes.
            // Elles ne se refont que si la vue bouge, ou au quart d'heure (l'heure d'ete commence a l'un d'eux).
            let coins = [(0.5, 0.5), (0.3, 0.4), (0.7, 0.6)].map(|(a, b)| ou(cadre[0] + a * (cadre[2] - cadre[0]), cadre[1] + b * (cadre[3] - cadre[1])).unwrap_or([999.0; 2]));
            let cle: Vec<u64> = coins.iter().flatten().map(|v| v.to_bits()).chain(cadre.map(|v| v.to_bits() as u64)).chain([(ciel.jd * 96.0) as u64]).collect();
            let refaire = cle != self.bandes.0;
            if refaire {
                self.bandes = (cle, Vec::new());
            }
            for j in 0..if refaire { ny } else { 0 } {
                let mut de: Option<(usize, i32)> = None;
                for i in 0..=nx {
                    let a = (i < nx).then(|| ou(x(i) + pas / 2.0, y(j) + pas / 2.0)).flatten().map(|l| fuseaux::fuseau(l[0], l[1]).avance(ciel.jd).0);
                    if let Some((d, v)) = de.filter(|d| a != Some(d.1)) {
                        self.bandes.1.push(([x(d), y(j), x(i) - x(d), y(j + 1) - y(j)], du_fuseau(v)));
                        de = None;
                    }
                    de = de.or(a.map(|a| (i, a)));
                }
            }
            for (r, c) in &self.bandes.1 {
                wd.ui.rect(r[0], r[1], r[2], r[3], [c[0], c[1], c[2], 0.55]);
            }
            self.horloges(wd, cadre, ciel, vers);
            return;
        }
        let noeuds: Vec<Option<[f32; 4]>> = (0..(nx + 1) * (ny + 1)).map(|k| ou(x(k % (nx + 1)), y(k / (nx + 1))).map(|l| self.teinte(l, annee))).collect();
        for j in 0..ny {
            for i in 0..nx {
                let k = j * (nx + 1) + i;
                if let (Some(a), Some(b), Some(c), Some(d)) = (noeuds[k], noeuds[k + 1], noeuds[k + nx + 2], noeuds[k + nx + 1]) {
                    if a[3] + b[3] + c[3] + d[3] > 0.02 {
                        wd.ui.gradient(x(i), y(j), x(i + 1) - x(i), y(j + 1) - y(j), [a, b, c, d]);
                    }
                }
            }
        }
        if matches!(self.couche, VENTS | COURANTS | CYCLONES) {
            self.couler(wd, cadre, annee, metre, &ou, &vers);
        }
        if matches!(self.couche, CYCLONES | VENTS | PRESSION | PLUIE) {
            self.suivre(wd, cadre, ciel, &vers);
        }
    }

    /// Fait avancer les grains et dessine leurs traces.
    fn couler(&mut self, wd: &mut W, cadre: [f32; 4], annee: f64, metre: f32, ou: &impl Fn(f32, f32) -> Option<[f64; 2]>, vers: &impl Fn([f64; 2]) -> Option<(f32, f32)>) {
        let s = wd.s.max(1.0);
        // Dix metres par seconde de vent, ou un demi de courant, font la meme allure a l'ecran.
        let allure = if self.couche == COURANTS { 90.0 } else { 4.5 } * s / metre.max(1e-9);
        if self.tic.elapsed().as_secs_f32() >= 0.05 {
            self.tic = std::time::Instant::now();
            let mut grains = std::mem::take(&mut self.grains);
            for g in &mut grains {
                let l = *g.trace.last().unwrap();
                let v = self.flot(l, annee);
                g.vie -= 0.05;
                let k = allure as f64 * 0.05 / 111_195.0;
                let n = [l[0] + v[1] as f64 * k, l[1] + v[0] as f64 * k / l[0].to_radians().cos().max(0.05)];
                let perdu = self.couche == COURANTS && v[0].hypot(v[1]) < 0.03;
                if perdu || n[0].abs() > 89.0 || n[1].abs() > 180.0 || vers(n).is_none() {
                    g.vie = 0.0;
                }
                g.trace.push(n);
                if g.trace.len() > TRACE {
                    g.trace.remove(0);
                }
            }
            grains.retain(|g| g.vie > 0.0);
            for _ in 0..60 {
                if grains.len() >= GRAINS {
                    break;
                }
                let (a, b, c) = (self.tirer(), self.tirer(), self.tirer());
                if let Some(l) = ou(cadre[0] + a * (cadre[2] - cadre[0]), cadre[1] + b * (cadre[3] - cadre[1])) {
                    let v = self.flot(l, annee);
                    if v[0].hypot(v[1]) > if self.couche == COURANTS { 0.05 } else { 0.5 } {
                        grains.push(Grain { trace: vec![l], vie: 1.0 + c * 2.5 });
                    }
                }
            }
            self.grains = grains;
        }
        let dedans = |p: (f32, f32)| p.0 >= cadre[0] && p.0 <= cadre[2] && p.1 >= cadre[1] && p.1 <= cadre[3];
        for g in &self.grains {
            let e: Vec<_> = g.trace.iter().map(|l| vers(*l).filter(|p| dedans(*p))).collect();
            for (k, q) in e.windows(2).enumerate() {
                if let [Some(a), Some(b)] = q {
                    let t = (k + TRACE - g.trace.len() + 1) as f32 / TRACE as f32;
                    trait_(wd.ui, *a, *b, s, [1.0, 1.0, 1.0, 0.85 * t * g.vie.min(1.0)]);
                }
            }
        }
    }

    /// Les cyclones du moment : leur oeil, leur nom, et d'ou ils viennent.
    fn suivre(&mut self, wd: &mut W, cadre: [f32; 4], ciel: &Ciel, vers: &impl Fn([f64; 2]) -> Option<(f32, f32)>) {
        let s = wd.s.max(1.0);
        if (self.chemins.0 - ciel.jd).abs() > 0.01 || self.chemins.0.is_nan() {
            let la = air::cyclones(ciel.jd);
            let avant: Vec<_> = (1..=20).map(|k| air::cyclones(ciel.jd - k as f64 * 0.25)).collect();
            let chemin = |o: &air::Oeil| {
                let mut c = vec![[o.lat, o.lon]];
                for a in &avant {
                    let Some(p) = a.iter().find(|p| p.nom == o.nom && (p.lat - c[c.len() - 1][0]).abs() < 6.0 && (p.lon - c[c.len() - 1][1]).abs() < 8.0) else { break };
                    c.push([p.lat, p.lon]);
                }
                c
            };
            self.chemins = (ciel.jd, la.iter().map(|o| (*o, chemin(o))).collect());
        }
        let dedans = |p: &(f32, f32)| p.0 >= cadre[0] + 4.0 * s && p.0 <= cadre[2] - 4.0 * s && p.1 >= cadre[1] + 4.0 * s && p.1 <= cadre[3] - 4.0 * s;
        for (o, c) in &self.chemins.1 {
            let e: Vec<_> = c.iter().map(|l| vers(*l).filter(dedans)).collect();
            for q in e.windows(2) {
                if let [Some(a), Some(b)] = q {
                    trait_(wd.ui, *a, *b, 1.5 * s, [1.0, 0.3, 0.2, 0.9]);
                }
            }
            let Some(p) = e[0] else { continue };
            wd.ui.rect(p.0 - 3.0 * s, p.1 - 3.0 * s, 6.0 * s, 6.0 * s, [0.6, 0.05, 0.05, 1.0]);
            wd.ui.rect(p.0 - 1.5 * s, p.1 - 1.5 * s, 3.0 * s, 3.0 * s, [1.0, 0.9, 0.8, 1.0]);
            etiquette(wd, p, cadre, &air::titre(o));
        }
        if self.couche == CYCLONES && self.chemins.1.is_empty() {
            wd.ui.text(cadre[0] + 6.0 * s, cadre[1] + 18.0 * s, wd.s, "Aucun cyclone en ce moment", WHITE);
        }
    }

    /// L'heure qu'il est dans quelques grandes villes.
    fn horloges(&self, wd: &mut W, cadre: [f32; 4], ciel: &Ciel, vers: impl Fn([f64; 2]) -> Option<(f32, f32)>) {
        let s = wd.s.max(1.0);
        let mut mises: Vec<[f32; 4]> = Vec::new();
        for (n, la, lo) in VILLES {
            let Some(p) = vers([la, lo]).filter(|p| p.0 > cadre[0] && p.0 < cadre[2] && p.1 > cadre[1] + 6.0 * s && p.1 < cadre[3] - 6.0 * s) else { continue };
            let h = fuseaux::fuseau(la, lo).heure(ciel.jd);
            wd.ui.rect(p.0 - s, p.1 - s, 2.0 * s, 2.0 * s, [0.05, 0.03, 0.03, 1.0]);
            // Deux etiquettes ne se couvrent pas : la seconde passe de l'autre cote du point, ou s'efface.
            let t = format!("{n} {}h{:02}", h.h, h.min);
            let l = Ui::text_width(&t, wd.s) + 4.0 * wd.s;
            let libre = |x: f32| x >= cadre[0] && x + l <= cadre[2] && mises.iter().all(|m| x > m[2] || x + l < m[0] || p.1 - 6.0 * s > m[3] || p.1 + 5.0 * s < m[1]);
            let Some(x) = [p.0 + 5.0 * s, p.0 - 5.0 * s - l].into_iter().find(|x| libre(*x)) else { continue };
            mises.push([x, p.1 - 6.0 * s, x + l, p.1 + 5.0 * s]);
            wd.ui.rect(x, p.1 - 6.0 * s, l, 11.0 * s, crate::theme::voile(crate::theme::NUIT, 0.65));
            wd.ui.text(x + 2.0 * s, p.1 - 4.0 * s, wd.s, &t, WHITE);
        }
    }

    /// L'echelle des couleurs, en bas a gauche.
    pub fn legende(&self, wd: &mut W, x: f32, bas: f32) {
        let (r, unite, dit): (Rampe, &str, fn(f32) -> f32) = match self.couche {
            TEMPERATURES => (CHAUD_FROID, "°C", |v| v),
            VENTS | CYCLONES => (SOUFFLES, "km/h", |v| v * 3.6),
            COURANTS => (FLOTS, "km/h", |v| v * 3.6),
            PLUIE => (AVERSES, "mm/h", |v| v),
            PRESSION => (POIDS, "hPa", |v| v),
            HUMIDITE => (VAPEUR, "%", |v| v),
            _ => return,
        };
        let s = wd.s;
        let large = 26.0 * s;
        let l = large * (r.len() - 1) as f32;
        let y = bas - 22.0 * s;
        wd.ui.rect(x, y, l + 44.0 * s, 22.0 * s, crate::theme::voile(crate::theme::NUIT, 0.65));
        for (k, q) in r.windows(2).enumerate() {
            let c = [q[0], q[1]].map(|p| { let c = couleur(r, p.0); [c[0], c[1], c[2], 1.0] });
            wd.ui.gradient(x + 6.0 * s + k as f32 * large, y + 3.0 * s, large, 6.0 * s, [c[0], c[1], c[1], c[0]]);
        }
        for (k, p) in r.iter().enumerate() {
            let v = dit(p.0);
            let t = if v.fract().abs() > 0.05 && v.abs() < 10.0 { format!("{v:.1}").replace('.', ",") } else { format!("{v:.0}") };
            wd.ui.text((x + 6.0 * s + k as f32 * large - Ui::text_width(&t, s * 0.75) / 2.0).max(x + s), y + 12.0 * s, s * 0.75, &t, WHITE);
        }
        wd.ui.text(x + l + 16.0 * s, y + 3.0 * s, s, unite, WHITE);
    }

    /// Ce que la couche dit de ce lieu, a lire a la suite de son nom.
    pub fn dire(&self, l: [f64; 2], ciel: &Ciel) -> String {
        if self.couche == 0 {
            return String::new();
        }
        if self.couche == FUSEAUX {
            return format!("  -  {}", l_heure(l, ciel.jd));
        }
        if self.couche == COURANTS {
            return format!("  -  {}", le_courant(l, ciel.jd).unwrap_or("pas de mer mesurée ici".into()));
        }
        let a = au_sol(l, ciel);
        let quoi = match self.couche {
            TEMPERATURES => format!("{:.0} °C, ressenti {:.0} °C", a.temps.degres, a.ressenti),
            VENTS => le_vent(&a),
            PLUIE if a.averse > 0.0 => format!("{} : {:.1} mm par heure", if a.temps.orage { "orage" } else if a.temps.neige { "neige" } else { "pluie" }, a.averse).replace('.', ","),
            PLUIE => "rien ne tombe".into(),
            NUAGES => format!("ciel couvert à {:.0} %", a.temps.nuages * 100.0),
            PRESSION => format!("{:.0} hPa au niveau de la mer", a.pression_mer),
            HUMIDITE => format!("humidité {:.0} %", a.humide),
            _ => a.cyclone.map_or(le_vent(&a), |c| format!("{}, à {} de l'oeil, {}", air::titre(&c.oeil), crate::carte::loin(c.loin), le_vent(&a))),
        };
        format!("  -  {quoi}")
    }
}

/// « vent du nord-ouest, 34 km/h (bonne brise) ».
pub fn le_vent(a: &Air) -> String {
    let v = a.force();
    let (b, nom) = beaufort(v);
    if b == 0 { "pas de vent".into() } else { format!("vent {}, {:.0} km/h ({nom})", a.d_ou(), v * 3.6) }
}

/// « 14h32 (Europe/Paris, UTC+2, heure d'été) ».
pub fn l_heure(l: [f64; 2], jd: f64) -> String {
    let f = fuseaux::fuseau(l[0], l[1]);
    let h = f.heure(jd);
    let lieu = if f.en_mer() { "en mer" } else { f.nom() };
    format!("{}h{:02} ({lieu}, {}{})", h.h, h.min, fuseaux::ecart(h.avance), if h.ete { ", heure d'été" } else { "" })
}

/// « Gulf Stream, 5,2 km/h vers le nord-est, eau à 24 °C » ; rien hors de la mer.
pub fn le_courant(l: [f64; 2], jd: f64) -> Option<String> {
    let annee = air::annee(jd);
    let v = courants::courant(l[0], l[1], annee);
    let n = v[0].hypot(v[1]);
    if n == 0.0 {
        return None;
    }
    const VERS: [&str; 8] = ["le nord", "le nord-est", "l'est", "le sud-est", "le sud", "le sud-ouest", "l'ouest", "le nord-ouest"];
    let cap = VERS[(v[0].atan2(v[1]).to_degrees().rem_euclid(360.0) / 45.0).round() as usize % 8];
    let nom = courants::nom(l[0], l[1]).filter(|_| n > 0.08).map_or("courant".to_string(), |n| n.to_string());
    let eau = air::normales(l[0], l[1], annee).mer;
    Some(format!("{nom}, {:.1} km/h vers {cap}, eau à {eau:.0} °C", n * 3.6).replacen('.', ",", 1))
}

fn trait_(ui: &mut Ui, a: (f32, f32), b: (f32, f32), large: f32, c: [f32; 4]) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = large / 2.0 / dx.hypot(dy).max(1e-3);
    let (x, y) = (dx * k, dy * k);
    ui.quad4([[a.0 - y, a.1 + x], [b.0 - y, b.1 + x], [b.0 + y, b.1 - x], [a.0 + y, a.1 - x]], [Ui::white(); 4], [c; 4]);
}

/// Un mot sur fond sombre, a cote d'un point.
fn etiquette(wd: &mut W, p: (f32, f32), cadre: [f32; 4], t: &str) {
    let s = wd.s;
    let l = Ui::text_width(t, s) + 4.0 * s;
    let x = if p.0 + 5.0 * s + l > cadre[2] { p.0 - 5.0 * s - l } else { p.0 + 5.0 * s };
    wd.ui.rect(x, p.1 - 6.0 * s, l, 11.0 * s, crate::theme::voile(crate::theme::NUIT, 0.65));
    wd.ui.text(x + 2.0 * s, p.1 - 4.0 * s, s, t, WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::planete::astres::julien;

    /// La carte dit la meme chose que le jeu, dans des lettres que la police a.
    #[test]
    fn la_carte_du_climat_dit_vrai() {
        let ciel = Ciel::du(julien(2027, 1, 15, 12.0));
        let g = Grille::faire(ciel.jd);
        for l in [[46.0, 6.0], [-30.0, 25.0], [70.0, -40.0]] {
            let a = au_sol(l, &ciel);
            assert!((g.lire(l, 0) - a.temps.degres).abs() < 0.1 && (g.lire(l, 3) - a.pression_mer).abs() < 0.1);
        }
        assert!(g.points.iter().flatten().all(|v| v.is_finite()));
        let chaud = |l| g.lire(l, 0);
        assert!(chaud([25.0, 5.0]) > chaud([60.0, 100.0]) + 25.0);
        assert_eq!(l_heure([46.2, 6.1], ciel.jd), "13h00 (Europe/Zurich, UTC+1)");
        let c = le_courant([37.0, -71.0], ciel.jd).unwrap();
        assert!(c.starts_with("Gulf Stream, ") && c.contains(" km/h vers l"), "{c}");
        assert!(le_courant([46.2, 6.1], ciel.jd).is_none());
        for c in VILLES.iter().flat_map(|v| v.0.chars()).filter(|c| *c != ' ') {
            assert!(crate::font::shape(c).is_some(), "la police n'a pas {c:?}");
        }
        let mut v = Voile::new();
        for k in 0..COUCHES.len() {
            v.couche = k;
            for c in v.dire([40.0, -40.0], &ciel).chars().chain(COUCHES[k].chars()).filter(|c| *c != ' ') {
                assert!(crate::font::shape(c).is_some(), "la police n'a pas {c:?}");
            }
        }
        assert!(couleur(CHAUD_FROID, 40.0)[0] > 0.8 && couleur(CHAUD_FROID, -100.0) == couleur(CHAUD_FROID, -60.0));
    }
}
