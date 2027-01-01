//! Le globe de la carte du monde : la vraie Terre, celle de l'horizon (`horizon.rs`), vue d'une camera qui tourne autour,
//! de l'espace jusqu'au relief. On la fait tourner en la tirant, la molette rapproche de ce qu'on montre, le bouton droit
//! penche et tourne la vue.
use glam::DVec3;
use shared::planete::globe;

/// La camera vise toujours un point du sol : de quatre cents metres a une Terre qui tient au large dans l'ecran.
const LOIN: f64 = 15_000_000.0;
const PRES: f64 = 400.0;
/// De plus loin, la Terre roule avec la souris ; de plus pres, le point qu'on tient reste dessous.
const ROULE: f64 = 1_500_000.0;
/// Son champ de vision, en hauteur (degres).
pub const CHAMP: f32 = 40.0;

/// La camera d'une image, dans l'espace.
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub oeil: DVec3,
    pub droite: DVec3,
    pub haut: DVec3,
    pub avant: DVec3,
    /// Vers le soleil : derriere l'epaule, il fait toujours jour sous les yeux.
    pub soleil: DVec3,
    /// La largeur de l'ecran pour une hauteur de un.
    large: f64,
}

impl Camera {
    /// La direction du regard qui passe par ce point de l'ecran (de 0 a 1, le coin en haut a gauche).
    fn rayon(&self, (u, v): (f64, f64)) -> DVec3 {
        let t = (CHAMP as f64 / 2.0).to_radians().tan();
        (self.avant + self.droite * ((u * 2.0 - 1.0) * t * self.large) + self.haut * ((1.0 - v * 2.0) * t)).normalize()
    }

    /// Ou ce regard touche la boule de rayon `r`.
    fn touche(&self, uv: (f64, f64), r: f64) -> Option<DVec3> {
        let d = self.rayon(uv);
        let b = self.oeil.dot(d);
        let q = b * b - (self.oeil.length_squared() - r * r);
        let t = -b - q.max(0.0).sqrt();
        (q > 0.0 && t > 0.0).then(|| self.oeil + d * t)
    }

    /// Ou se voit ce point de l'espace ; None s'il est derriere la Terre ou hors de l'ecran.
    pub fn a_l_ecran(&self, p: DVec3) -> Option<(f64, f64)> {
        self.projette(p).filter(|(u, v)| (0.0..=1.0).contains(u) && (0.0..=1.0).contains(v))
    }

    /// De meme, mais jusque hors de l'ecran.
    fn projette(&self, p: DVec3) -> Option<(f64, f64)> {
        let v = p - self.oeil;
        let z = v.dot(self.avant);
        if z <= 1.0 || v.dot(p) >= 0.0 {
            return None;
        }
        let t = (CHAMP as f64 / 2.0).to_radians().tan() * z;
        Some((0.5 + v.dot(self.droite) / (t * self.large) * 0.5, 0.5 - v.dot(self.haut) / t * 0.5))
    }

    /// Des frontieres ou des chemins de fer a l'ecran, en segments ; `sol` donne la hauteur du sol, demandee seulement de pres.
    pub fn frontieres(&self, morceaux: &[crate::frontieres::Morceau], distance: f64, sol: impl Fn([f64; 2]) -> Option<f64>) -> Vec<[(f64, f64); 2]> {
        let mut o = Vec::new();
        let r = self.oeil.length();
        // Jusqu'ou l'on voit : l'horizon, et les montagnes derriere lui ; mais de pres, pas plus loin que quarante fois la
        // distance.
        let vu = ((r * r - globe::RAYON * globe::RAYON).max(0.0).sqrt() + 250_000.0).min(distance * 40.0);
        let ty = (CHAMP as f64 / 2.0).to_radians().tan();
        let tx = ty * self.large;
        for m in morceaux {
            // La boule du morceau contre les quatre bords de l'ecran.
            let v = m.centre - self.oeil;
            let z = v.dot(self.avant);
            let hors = |d: f64, t: f64| d.abs() - z * t > m.rayon * (1.0 + t * t).sqrt();
            if z < -m.rayon || v.length() - m.rayon > vu || hors(v.dot(self.droite), tx) || hors(v.dot(self.haut), ty) {
                continue;
            }
            let de_pres = distance < 400_000.0;
            let place = |l: [f64; 2]| self.projette(point([l[1], l[0]], if de_pres { sol([l[1], l[0]]).unwrap_or(0.0).max(0.0) } else { 0.0 }));
            let mut avant = place(m.points[0]);
            for p in m.points.windows(2) {
                // Un long segment suit la rondeur de la Terre, et de pres le relief.
                let d = (p[1][0] - p[0][0]).abs().max((p[1][1] - p[0][1]).abs()) * 111_195.0;
                let n = ((d / (distance / 25.0)).ceil() as usize).clamp(1, 64);
                for k in 1..=n {
                    let f = k as f64 / n as f64;
                    let q = place([p[0][0] + (p[1][0] - p[0][0]) * f, p[0][1] + (p[1][1] - p[0][1]) * f]);
                    if let (Some(a), Some(b)) = (avant, q) {
                        if a.0.max(b.0) > 0.0 && a.0.min(b.0) < 1.0 && a.1.max(b.1) > 0.0 && a.1.min(b.1) < 1.0 {
                            o.push([a, b]);
                        }
                    }
                    avant = q;
                }
            }
        }
        o
    }
}

pub struct Globe {
    /// Le point vise (latitude et longitude GPS), et sa distance ; celle que la molette demande.
    vise: [f64; 2],
    distance: f64,
    voulue: f64,
    /// Le cap (0 : le nord en haut) et la pente du regard (0 : droit vers le bas), en radians ; tant qu'on n'y touche pas,
    /// la pente vient d'elle-meme en approchant du sol.
    cap: f64,
    pente: Option<f64>,
    /// La hauteur du sol sous le point vise.
    pub sol: f64,
    large: f64,
    /// Le point du sol qu'on tient, et ou est la souris : il reste dessous.
    tenu: Option<(DVec3, (f64, f64))>,
    /// Les deux boutons : ou etait la souris, et si elle a bouge depuis.
    gauche: Option<((f64, f64), bool)>,
    droit: Option<(f64, f64)>,
}

/// Une longitude entre -180 et 180.
fn autour(lon: f64) -> f64 {
    (lon + 180.0).rem_euclid(360.0) - 180.0
}

/// Le point de l'espace a cette latitude, cette longitude et cette altitude.
pub fn point([la, lo]: [f64; 2], altitude: f64) -> DVec3 {
    let d = globe::direction_latlon(la, lo);
    d * (globe::mer(d, 0.0) + altitude)
}

impl Globe {
    pub fn ouvrir(vise: [f64; 2]) -> Globe {
        Globe { vise, distance: LOIN, voulue: LOIN, cap: 0.0, pente: None, sol: 0.0, large: 16.0 / 9.0, tenu: None, gauche: None, droit: None }
    }

    pub fn vise(&self) -> [f64; 2] {
        self.vise
    }

    pub fn distance(&self) -> f64 {
        self.distance
    }

    fn penche(&self) -> f64 {
        // Droit vers le bas depuis l'espace ; de plus en plus de cote sous cent kilometres.
        let seul = (1.0 - (self.distance / 3000.0).max(1.0).ln() / (100_000.0f64 / 3000.0).ln()).clamp(0.0, 1.0) * 1.0;
        // Loin, une vue rasante ne montrerait que le vide.
        let borne = 1.35 * (1.0 - (self.distance / 6.0e6).clamp(0.0, 1.0));
        self.pente.unwrap_or(seul).min(borne)
    }

    pub fn camera(&self) -> Camera {
        let n = globe::direction_latlon(self.vise[0], self.vise[1]);
        let est = DVec3::Z.cross(n).normalize_or(DVec3::Y);
        let nord = n.cross(est);
        let devant = nord * self.cap.cos() + est * self.cap.sin();
        let (s, c) = self.penche().sin_cos();
        let cible = n * (globe::mer(n, 0.0) + self.sol);
        let oeil = cible + (n * c - devant * s) * self.distance;
        let avant = (cible - oeil).normalize();
        let haut = devant * c + n * s;
        Camera { oeil, avant, haut, droite: avant.cross(haut), soleil: (n + nord * 0.35 - est * 0.45).normalize(), large: self.large }
    }

    /// Tourne la Terre pour que le point tenu soit sous la souris.
    fn tenir(&mut self, p: DVec3, uv: (f64, f64)) {
        let a = globe::latlon(p / p.length());
        for _ in 0..4 {
            let Some(q) = self.camera().touche(uv, p.length()) else { return };
            let b = globe::latlon(q / q.length());
            // Pres du bord, un rien sur l'ecran est un long chemin : on n'y va pas d'un coup.
            self.vise[0] = (self.vise[0] + (a.0 - b.0).clamp(-15.0, 15.0)).clamp(-89.9, 89.9);
            self.vise[1] = autour(self.vise[1] + autour(a.1 - b.1).clamp(-15.0, 15.0));
        }
    }

    fn sous(&self, uv: (f64, f64)) -> Option<DVec3> {
        let n = globe::direction_latlon(self.vise[0], self.vise[1]);
        self.camera().touche(uv, globe::mer(n, 0.0) + self.sol)
    }

    /// Le lieu sous la souris.
    pub fn lieu(&self, uv: (f64, f64)) -> Option<[f64; 2]> {
        self.sous(uv).map(|p| {
            let (a, b) = globe::latlon(p / p.length());
            [a, b]
        })
    }

    pub fn zoomer(&mut self, uv: (f64, f64), k: f64) {
        self.voulue = (self.voulue * k).clamp(PRES, LOIN);
        self.tenu = self.sous(uv).map(|p| (p, uv));
    }

    /// Une image de plus : la souris (de 0 a 1 dans l'ecran), si elle est sur la Terre et non sur un bouton, et ce que font
    /// ses deux boutons. Rend le lieu clique.
    pub fn bouger(&mut self, dt: f64, large: f64, uv: (f64, f64), dessus: bool, clic: bool, gauche: bool, clic_droit: bool, droit: bool) -> Option<[f64; 2]> {
        self.large = large;
        let mut choisi = None;
        if clic && dessus {
            self.gauche = Some((uv, false));
            self.tenu = self.sous(uv).map(|p| (p, uv));
            self.voulue = self.distance;
        }
        if let Some((de, bouge)) = self.gauche {
            let (dx, dy) = ((uv.0 - de.0) * large, uv.1 - de.1);
            if !gauche {
                if !bouge {
                    choisi = self.lieu(de);
                }
                (self.gauche, self.tenu) = (None, None);
            } else if bouge || dx.hypot(dy) > 0.008 {
                self.gauche = Some((uv, true));
                match self.tenu {
                    Some((p, _)) if self.distance < ROULE && self.sous(uv).is_some() => {
                        self.tenu = Some((p, uv));
                        self.tenir(p, uv);
                    }
                    _ => {
                        // Le nord reste en haut : le milieu de l'ecran suit la souris, les bords a peu pres.
                        let k = (2.0 * (CHAMP as f64 / 2.0).to_radians().tan() * self.distance / globe::RAYON).to_degrees().min(100.0);
                        let (s, c) = self.cap.sin_cos();
                        let serre = self.vise[0].to_radians().cos().max(0.35);
                        self.vise[0] = (self.vise[0] + (dy * c + dx * s) * k).clamp(-89.9, 89.9);
                        self.vise[1] = autour(self.vise[1] - (dx * c - dy * s) * k / serre);
                    }
                }
            }
        }
        if clic_droit && dessus {
            self.droit = Some(uv);
        }
        if let Some(de) = self.droit {
            if droit {
                self.cap -= (uv.0 - de.0) * large * 2.5;
                self.pente = Some((self.penche() - (uv.1 - de.1) * 2.0).clamp(0.0, 1.35));
                self.droit = Some(uv);
            } else {
                self.droit = None;
            }
        }
        // La distance glisse vers celle qu'on a demandee, et ce qu'on montrait reste sous la souris.
        if (self.distance / self.voulue).ln().abs() > 1e-3 {
            let k = (self.voulue / self.distance).powf(1.0 - (-dt * 9.0).exp());
            self.distance *= k;
            if let Some((p, a)) = self.tenu {
                if self.distance < ROULE {
                    self.tenir(p, a);
                } else if k < 1.0 {
                    // De loin, on s'approche d'autant du point montre.
                    let n = globe::direction_latlon(self.vise[0], self.vise[1]);
                    let (la, lo) = globe::latlon(n.lerp(p / p.length(), 1.0 - k).normalize());
                    self.vise = [la.clamp(-89.9, 89.9), lo];
                }
            }
        } else if self.gauche.is_none() {
            self.tenu = None;
        }
        choisi
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pres(a: [f64; 2], b: [f64; 2], tout: f64) -> bool {
        (a[0] - b[0]).abs() < tout && autour(a[1] - b[1]).abs() < tout
    }

    /// Le milieu de l'ecran montre le lieu vise, et ce qu'on montre est ou on le voit, de l'espace jusqu'au sol, de cote et
    /// tourne.
    #[test]
    fn on_montre_ce_qu_on_voit() {
        for vise in [[45.9763, 7.6586], [-33.86, 151.2], [0.0, 180.0], [89.0, 20.0], [-75.0, -100.0]] {
            for (distance, cap, pente) in [(LOIN, 0.0, None), (2.0e6, 1.0, Some(0.5)), (60_000.0, -2.0, None), (PRES, 0.3, Some(1.2))] {
                let mut g = Globe::ouvrir(vise);
                (g.distance, g.voulue, g.cap, g.pente, g.sol) = (distance, distance, cap, pente, 2000.0);
                assert!(pres(g.lieu((0.5, 0.5)).unwrap(), vise, 1e-4), "{vise:?} {distance}");
                let c = g.camera();
                assert!((c.droite.length() - 1.0).abs() < 1e-9 && c.droite.dot(c.haut).abs() < 1e-9 && c.avant.dot(c.haut).abs() < 1e-9);
                for uv in [(0.45, 0.55), (0.53, 0.48)] {
                    let l = g.lieu(uv).unwrap();
                    let v = c.a_l_ecran(point(l, 2000.0)).unwrap();
                    assert!((v.0 - uv.0).abs() < 2e-3 && (v.1 - uv.1).abs() < 2e-3, "{vise:?} {distance} {uv:?} {v:?}");
                }
            }
        }
        // Le nord en haut, l'est a droite ; l'autre cote de la Terre ne se voit pas.
        let c = Globe::ouvrir([20.0, 10.0]).camera();
        assert!(c.a_l_ecran(point([30.0, 10.0], 0.0)).unwrap().1 < 0.5 && c.a_l_ecran(point([20.0, 20.0], 0.0)).unwrap().0 > 0.5);
        assert!(c.a_l_ecran(point([-20.0, -170.0], 0.0)).is_none());
        // D'en haut, elle tient tout entiere dans l'ecran.
        assert!(Globe::ouvrir([0.0, 0.0]).lieu((0.5, 0.03)).is_none());
    }

    /// La plus rapide de dix images (ms), et ce qu'elle rend : une machine chargee s'interrompt quand elle veut, et la moyenne le compterait.
    fn chrono<T>(mut f: impl FnMut() -> T) -> (T, f64) {
        (0..10).map(|_| {
            let t = std::time::Instant::now();
            let x = f();
            (x, t.elapsed().as_secs_f64() * 1e3)
        }).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    }

    /// Les chemins de fer se voient de pres, pas de loin, et ne ralentissent pas l'image, meme au-dessus de Tokyo.
    #[test]
    fn les_chemins_de_fer_se_voient_et_coutent_peu() {
        while crate::frontieres::rails(100.0).is_empty() {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(crate::frontieres::rails(LOIN / 800.0).is_empty());
        let mut g = Globe::ouvrir([35.68, 139.76]);
        g.sol = 10.0;
        for distance in [1.5e6, 390_000.0, 100_000.0, 30_000.0, 5_000.0] {
            (g.distance, g.voulue) = (distance, distance);
            let c = g.camera();
            let (n, ms) = chrono(|| c.frontieres(crate::frontieres::rails(distance / 800.0), distance, |_| Some(10.0)).len());
            println!("{distance} m : {n} segments, {ms:.2} ms");
            assert!(n > 10 && n < 30_000 && ms < 8.0, "{distance} : {n} segments, {ms} ms");
        }
    }

    /// Les frontieres a l'ecran : autour du Mont-Blanc il y en a a toutes les distances, elles sont ou l'on pointe, et une
    /// image ne coute presque rien.
    #[test]
    fn les_frontieres_se_voient_et_coutent_peu() {
        let p = loop {
            if let Some(p) = crate::frontieres::pays() {
                break p;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let mut g = Globe::ouvrir([45.92, 7.04]);
        g.sol = 2500.0;
        for distance in [LOIN, 5.0e6, 1.0e6, 390_000.0, 100_000.0, 30_000.0, 5_000.0] {
            (g.distance, g.voulue) = (distance, distance);
            let c = g.camera();
            let (n, ms) = chrono(|| c.frontieres(p.morceaux(distance / 1500.0), distance, |_| Some(2500.0)).len());
            println!("{distance} m : {n} segments, {ms:.2} ms");
            assert!(n > 10 && n < 20_000 && ms < 8.0, "{distance} : {n} segments, {ms} ms");
            // Le milieu de chaque segment, pointe a l'ecran, est a deux pas d'une frontiere.
            for s in c.frontieres(p.morceaux(distance / 1500.0), distance, |_| Some(2500.0)).iter().step_by(n / 10 + 1) {
                let uv = ((s[0].0 + s[1].0) / 2.0, (s[0].1 + s[1].1) / 2.0);
                if distance <= 1.0e6 && (0.1..0.9).contains(&uv.0) && (0.1..0.9).contains(&uv.1) {
                    let l = g.lieu(uv).unwrap();
                    assert!(p.nations.reseau.cote(l[0], l[1], distance / 50.0 + 100.0).is_some(), "{distance} {l:?}");
                }
            }
        }
    }

    /// Ce qu'on attrape reste sous la souris, et la molette rapproche de ce qu'elle montre, jusqu'au sol.
    #[test]
    fn on_attrape_la_terre() {
        // De loin, elle roule : vers la droite et vers le bas, on va vers l'ouest et vers le nord ; jamais par-dessus le pole.
        let mut g = Globe::ouvrir([46.0, 7.0]);
        g.bouger(0.016, 1.78, (0.5, 0.5), true, true, true, false, false);
        g.bouger(0.016, 1.78, (0.6, 0.6), true, false, true, false, false);
        assert!((50.0..70.0).contains(&g.vise[0]) && (-40.0..-10.0).contains(&g.vise[1]), "{:?}", g.vise);
        g.bouger(0.016, 1.78, (0.6, 1.6), true, false, true, false, false);
        assert_eq!(g.vise[0], 89.9);
        let mut g = Globe::ouvrir([20.0, 10.0]);
        (g.distance, g.voulue) = (1.0e6, 1.0e6);
        let (a, b) = ((0.5, 0.5), (0.58, 0.60));
        let tenu = g.lieu(a).unwrap();
        assert!(g.bouger(0.016, 1.78, a, true, true, true, false, false).is_none());
        for k in 1..=8 {
            let t = k as f64 / 8.0;
            g.bouger(0.016, 1.78, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), true, false, true, false, false);
        }
        assert!(pres(g.lieu(b).unwrap(), tenu, 0.05), "{:?} {tenu:?}", g.lieu(b));
        assert!(g.bouger(0.016, 1.78, b, true, false, false, false, false).is_none(), "glisser n'est pas cliquer");
        (g.distance, g.voulue) = (LOIN, LOIN);
        let vise = g.lieu((0.55, 0.45)).unwrap();
        for _ in 0..60 {
            g.zoomer((0.55, 0.45), 0.7);
            for _ in 0..10 {
                g.bouger(0.016, 1.78, (0.55, 0.45), true, false, false, false, false);
            }
        }
        assert!((g.distance() / PRES - 1.0).abs() < 0.01, "{}", g.distance());
        assert!(pres(g.lieu((0.55, 0.45)).unwrap(), vise, 0.5), "{:?} {vise:?}", g.lieu((0.55, 0.45)));
        // Un clic sans bouger choisit le lieu.
        g.bouger(0.016, 1.78, (0.5, 0.5), true, true, true, false, false);
        assert!(pres(g.bouger(0.016, 1.78, (0.5, 0.5), true, false, false, false, false).unwrap(), g.vise(), 1e-4));
    }
}
