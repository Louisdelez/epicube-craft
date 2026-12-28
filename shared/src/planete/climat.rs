//! Le temps qu'il fait sur la Terre (lot K6 du plan, `docs/plan-terre/06-interieur-ciel.md`, et la fiche 12) : la pluie, la
//! neige, l'orage, les nuages, la temperature et le vent d'un lieu, a une date. Rien ne se retient : tout se calcule du lieu
//! et de l'instant, donc le serveur et les joueurs disent la meme chose.
//!
//! L'ordinaire de chaque lieu et de chaque mois vient des mesures (`air::normales`). De grandes perturbations de quelques
//! centaines de kilometres derivent vers l'est et se deforment d'un jour a l'autre : il pleut dans leurs creux, l'air tourne
//! autour, et chaque lieu en prend sa part. Les vrais cyclones passent par-dessus.
use super::air::{self, Normales, Prise};
use super::astres::Ciel;
use super::globe;
use super::milieu as m;
use crate::util::noise3;
use glam::DVec3;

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

/// Le bruit des perturbations en un point : bas au coeur de la pluie, haut dans l'anticyclone ; et sa grande part seule.
fn houle(d: DVec3, jd: f64) -> (f32, f32) {
    let (a, t) = derive(jd);
    let d = DVec3::new(d.x * a.cos() - d.y * a.sin(), d.x * a.sin() + d.y * a.cos(), d.z);
    let g = d * (globe::RAYON / GRANDES) + DVec3::splat(100.0 + t * 0.42);
    let p = d * (globe::RAYON / PETITES) + DVec3::new(300.0 + t * 1.9, 300.0 - t * 1.3, 300.0 + t);
    let grande = noise3(g.x, g.y, g.z, 0xC1E1) * 0.75;
    (grande + noise3(p.x, p.y, p.z, 0xC1E2) * 0.35, grande)
}

/// Le rang de ce bruit : de 0 (le coeur de la pluie) a 1 (l'anticyclone), toutes les valeurs aussi souvent les unes que les
/// autres.
fn rang(n: f32) -> f32 {
    // Mesure sur 400 000 tirages ; la seconde moitie est le miroir de la premiere.
    const RANGS: [(f32, f32); 9] = [(-1.03, 0.0), (-0.675, 0.01), (-0.568, 0.03), (-0.479, 0.06), (-0.401, 0.1), (-0.303, 0.17), (-0.216, 0.25), (-0.125, 0.35), (0.0, 0.5)];
    let v = -n.abs();
    let k = RANGS.iter().position(|r| v <= r.0).unwrap_or(8).max(1);
    let (a, b) = (RANGS[k - 1], RANGS[k]);
    let r = (a.1 + (b.1 - a.1) * (v - a.0) / (b.0 - a.0)).max(0.0);
    if n < 0.0 { r } else { 1.0 - r }
}

/// Ce que tout le reste demande : l'ordinaire du lieu, la perturbation et le cyclone qui y passent.
struct Fond {
    d: DVec3,
    lat: f64,
    n: Normales,
    houle: (f32, f32),
    u: f32,
    part: f32,
    cyclone: Option<Prise>,
    /// L'heure du soleil, de 0 a 24.
    heure: f32,
}

fn fond(d: DVec3, ciel: &Ciel) -> Fond {
    let (lat, lon) = globe::latlon(d);
    let n = air::normales(lat, lon, air::annee(ciel.jd));
    let houle = houle(d, ciel.jd);
    // Un jour de pluie n'est pas un jour entier de pluie ; et la ou il tombe peu, l'averse est courte.
    let part = n.mouille / 100.0 * 0.36 * (n.pluie / 2.0).clamp(0.0, 1.0).powf(0.3);
    let heure = ((ciel.heure_solaire(lon) * 24.0 + 6.0) % 24.0) as f32;
    Fond { d, lat, n, houle, u: rang(houle.0), part, cyclone: air::cyclone(d, ciel.jd), heure }
}

impl Fond {
    /// La part du ciel couverte (`horizon.wgsl` refait le meme calcul).
    fn nuages(&self) -> f32 {
        let k = (1.0 - (self.u - self.part * 0.9).max(0.0) / (0.12 + self.part * 1.6)).clamp(0.0, 1.0);
        match &self.cyclone {
            Some(c) if c.dedans => c.nuages,
            Some(c) => k.max(c.nuages),
            None => k,
        }
    }

    /// La temperature : l'ordinaire du mois, l'altitude, l'heure, les nuages, et la masse d'air qui passe.
    fn degres(&self, y: f64, jd: f64) -> f32 {
        // Dans la roche, `profondeur::degres` prend la suite ; au-dessus de douze kilometres, l'air ne refroidit plus.
        let y = y.clamp(-500.0, 12_000.0) as f32;
        let n = &self.n;
        // Le plus chaud vers 14 h 30 au soleil ; sous les nuages, le jour et la nuit se ressemblent. Haut dans le ciel aussi.
        let libre = (1.0 - (y - n.sol - 500.0).max(0.0) / 2_500.0).clamp(0.15, 1.0);
        let jour = n.ecart * (1.25 - 0.6 * self.nuages()) * libre * libm::cosf((self.heure - 14.5) / 24.0 * std::f32::consts::TAU);
        // L'air du pole et celui des tropiques se poussent l'un l'autre, plus fort loin de la mer et de l'equateur.
        let (a, t) = derive(jd);
        let p = DVec3::new(self.d.x * a.cos() - self.d.y * a.sin(), self.d.x * a.sin() + self.d.y * a.cos(), self.d.z) * (globe::RAYON / 1_600_000.0) + DVec3::splat(500.0 + t * 0.17);
        let force = ((self.lat.abs() as f32 - 12.0) / 30.0).clamp(0.05, 1.0) * (1.6 + (n.ecart * 0.75).min(3.2));
        let masse = noise3(p.x, p.y, p.z, 0xC1E3) / 0.33 * force;
        n.degres - air::GRADIENT * y + jour + masse
    }

    fn pluie(&self, y: f64) -> bool {
        // Au-dessus des nuages, rien ne tombe ; ni dans l'oeil d'un cyclone.
        y < PLAFOND && self.cyclone.as_ref().map_or(self.u < self.part, |c| !c.dedans && (c.pluie || self.u < self.part))
    }

    fn temps(&self, y: f64, jd: f64) -> Temps {
        let degres = self.degres(y, jd);
        let pluie = self.pluie(y);
        Temps { pluie, neige: degres < 1.0, orage: pluie && degres > 14.0 && self.u < self.part * 0.3, nuages: self.nuages(), degres, part: self.part }
    }
}

/// Le temps a cette colonne du monde plat, a l'altitude `y`.
pub fn temps_ici(x: f64, y: f64, z: f64, ciel: &Ciel) -> Temps {
    fond(globe::direction(x, z), ciel).temps(y, ciel.jd)
}

/// L'air d'un lieu a un instant.
#[derive(Clone, Copy, Debug)]
pub struct Air {
    pub temps: Temps,
    /// Le vent, vers l'est et vers le nord, et ses rafales, en metres par seconde.
    pub vent: [f32; 2],
    pub rafale: f32,
    /// La pression ici et au niveau de la mer, en hectopascals ; l'humidite, en pour cent.
    pub pression: f32,
    pub pression_mer: f32,
    pub humide: f32,
    /// Ce que la peau ressent, en degres.
    pub ressenti: f32,
    /// Ce qui tombe, en millimetres par heure.
    pub averse: f32,
    /// La temperature de la mer ici, et la part que la banquise en couvre, en pour cent.
    pub mer: f32,
    pub glace: f32,
    pub cyclone: Option<Prise>,
}

impl Air {
    pub fn force(&self) -> f32 {
        self.vent[0].hypot(self.vent[1])
    }

    /// D'ou il vient : « du nord-ouest ».
    pub fn d_ou(&self) -> &'static str {
        const ROSE: [&str; 8] = ["du nord", "du nord-est", "de l'est", "du sud-est", "du sud", "du sud-ouest", "de l'ouest", "du nord-ouest"];
        let a = (-self.vent[0]).atan2(-self.vent[1]).to_degrees().rem_euclid(360.0);
        ROSE[(a / 45.0).round() as usize % 8]
    }

    /// Les trois quarts de l'air de la plaine n'y sont plus a dix kilometres : ce qu'il en reste ici, de 0 a 1.
    pub fn oxygene(&self) -> f32 {
        self.pression / 1013.0
    }
}

/// De combien penche le bruit des grandes perturbations sur un rayon de la Terre, d'ordinaire (mesure).
const PENTE: f32 = 5.0;

/// Le vent a l'altitude `y` : l'ordinaire du mois, ce que les perturbations y ajoutent, puis le cyclone.
fn vent(f: &Fond, y: f64, jd: f64) -> [f32; 2] {
    let n = &f.n;
    // L'air tourne autour des creux : sa vitesse suit la pente de la pression. Le melange des deux souffle, en moyenne,
    // comme les mesures le disent.
    let [est, sud] = globe::est_sud(f.d);
    let pas = 80_000.0 / globe::RAYON;
    let au = |v: DVec3| (houle((f.d + v * pas).normalize(), jd).1 - f.houle.1) / pas as f32 / PENTE;
    let (dx, dy) = (au(est), au(-sud));
    // Pres de l'equateur, la Terre ne fait plus tourner le vent : il va droit vers le creux.
    let tourne = (f.lat as f32 / 12.0).clamp(-1.0, 1.0);
    let droit = 0.36 + 0.5 * (1.0 - tourne.abs());
    let moyen = n.vent[0].hypot(n.vent[1]);
    let reste = (n.force * n.force * 1.27 - moyen * moyen).max(0.3).sqrt();
    let souffle = [-dy * tourne - dx * droit, dx * tourne - dy * droit];
    // Le soleil brasse l'air de la plaine : plus de vent l'apres-midi que la nuit.
    let jour = 1.0 + (n.ecart / 5.0).min(1.0) * 0.35 * libm::cosf((f.heure - 14.5) / 24.0 * std::f32::consts::TAU);
    let bas = [0, 1].map(|k| (n.vent[k] + souffle[k] * reste) * jour);
    // En montant : trois mille metres, puis le courant-jet a dix mille, puis plus rien quand l'air manque.
    let y = y as f32;
    let entre = |a: [f32; 2], b: [f32; 2], k: f32| [0, 1].map(|i| a[i] + (b[i] - a[i]) * k);
    let trois = [0, 1].map(|k| n.trois[k] + souffle[k] * reste * 1.5);
    let dix = [0, 1].map(|k| n.dix[k] + souffle[k] * reste * 2.2);
    let mut v = if n.sol < 2_400.0 {
        let k = ((y - n.sol.max(0.0) - 10.0) / (3_000.0 - n.sol.max(0.0))).clamp(0.0, 1.0);
        entre(entre(bas, trois, k.powf(0.6)), dix, ((y - 3_000.0) / 7_400.0).clamp(0.0, 1.0))
    } else {
        entre(bas, dix, ((y - n.sol - 10.0) / (10_400.0 - n.sol)).clamp(0.0, 1.0))
    };
    let vide = if y < 11_000.0 { 1.0 } else { (-(y - 11_000.0) / 12_000.0).exp() };
    if let Some(c) = &f.cyclone {
        let k = (c.vent[0].hypot(c.vent[1]) / 12.0).min(1.0);
        // Au-dessus de dix kilometres, il n'en reste rien.
        let haut = (1.0 - (y - 6_000.0).max(0.0) / 6_000.0).clamp(0.0, 1.0);
        v = [0, 1].map(|i| v[i] * (1.0 - k * haut) + c.vent[i] * haut);
        if c.dedans {
            v = v.map(|x| x * (c.loin / c.oeil.rayon) as f32);
        }
    }
    v.map(|x| x * vide)
}

/// Tout l'air d'un lieu : a cette colonne du monde plat, a l'altitude `y`.
pub fn air_ici(x: f64, y: f64, z: f64, ciel: &Ciel) -> Air {
    air_en(globe::direction(x, z), y, ciel)
}

/// De meme, sur la verticale de cette direction.
pub fn air_en(d: DVec3, y: f64, ciel: &Ciel) -> Air {
    let f = fond(d, ciel);
    let n = f.n;
    let temps = f.temps(y, ciel.jd);
    let v = vent(&f, y, ciel.jd);
    let force = v[0].hypot(v[1]);
    let creux = f.cyclone.as_ref().map_or(0.0, |c| c.creux);
    // La houle de pression est faible sous les tropiques, forte vers cinquante degres.
    let ampleur = 1.2 + 9.0 * ((f.lat.abs() as f32 - 15.0) / 35.0).clamp(0.0, 1.0);
    let pression_mer = n.pression + f.houle.0 / 0.305 * ampleur - creux;
    // La meme vapeur dans un air plus chaud le remplit moins.
    let moyenne = n.degres - air::GRADIENT * (y as f32).clamp(-500.0, 12_000.0);
    let mut humide = (n.humide * air::sature(moyenne) / air::sature(temps.degres) + (0.5 - f.u) * 16.0).clamp(4.0, 100.0);
    if temps.pluie {
        humide = humide.max(88.0);
    }
    let averse = if !temps.pluie {
        0.0
    } else if let Some(c) = f.cyclone.as_ref().filter(|c| c.pluie) {
        (45.0 * (c.oeil.rayon / c.loin.max(c.oeil.rayon)) as f32 * (c.oeil.vent / 50.0)).clamp(2.0, 60.0)
    } else {
        // Au coeur d'un orage, il tombe des cordes.
        let coeur = if temps.orage { 35.0 * (1.0 - f.u / (f.part * 0.3)).clamp(0.0, 1.0).powi(2) } else { 0.0 };
        (n.pluie / 24.0 / f.part.max(0.004) * 2.0 * (1.0 - f.u / f.part.max(1e-4)) + coeur).clamp(0.1, 60.0)
    };
    Air {
        temps,
        vent: v,
        rafale: force * 1.35 + if temps.orage { 9.0 } else if temps.pluie { 2.0 } else { 0.0 },
        pression: air::pression(pression_mer, temps.degres + air::GRADIENT * (y as f32).clamp(0.0, 11_000.0), y as f32),
        pression_mer,
        humide,
        ressenti: air::ressenti(temps.degres, force, humide),
        averse,
        mer: n.mer,
        glace: n.glace,
        cyclone: f.cyclone,
    }
}

/// Les tempetes de ce lieu, telles que le ciel des pays les montre (`crate::ciel`). `pluie` et `orage` : ceux d'ici, qu'une
/// commande peut forcer. `milieu` : le sol d'ici.
pub fn tempete(a: &Air, d: DVec3, milieu: m::Milieu, pluie: bool, orage: bool, ciel: &Ciel) -> crate::ciel::Temps {
    let v = a.force();
    let monte = |v: f32, de: f32, a: f32| ((v - de) / (a - de)).clamp(0.0, 1.0);
    let sec = matches!(milieu, m::SAHARA | m::KALAHARI | m::OUTBACK | m::SONORA | m::GRAND_BASSIN | m::PLATEAU_ROUGE | m::ATACAMA | m::GOBI | m::SAHEL);
    let mut t = crate::ciel::Temps::default();
    if pluie && a.temps.neige {
        t.blizzard = monte(v, 10.0, 16.0);
    } else if pluie {
        t.ouragan = monte(v, 20.0, 34.0);
        // Les gros orages de l'air chaud, et la grele en leur coeur.
        if orage && a.temps.degres > 21.0 && a.cyclone.is_none() {
            t.geant = monte(a.averse, 12.0, 26.0);
            t.grele = if a.temps.degres < 30.0 { monte(a.averse, 22.0, 32.0) } else { 0.0 };
        }
    }
    if sec && !pluie && a.humide < 50.0 {
        t.poussiere = monte(v, 9.5, 15.0);
    }
    // Le brouillard : l'air plein d'eau, sans vent.
    if !pluie && !a.temps.neige {
        t.brume = monte(a.humide, 97.0, 100.0) * (1.0 - monte(v, 2.0, 4.0));
    }
    t.oeil = a.cyclone.as_ref().is_some_and(|c| c.dedans) as u8 as f32;
    // L'aurore, en anneau autour du pole magnetique, quand le soleil est couche et souffle fort.
    if ciel.hauteur(d) < -0.12 {
        let pole = globe::direction_latlon(80.7, -72.7);
        let l = libm::asin(d.dot(pole).abs()).to_degrees() as f32;
        let jour = noise3(ciel.jd * 1.3, 0.5, 0.5, 0xA0E0) * 0.5 + 0.5;
        t.aurore = (1.0 - ((l - (68.0 - jour * 9.0)) / (5.0 + jour * 5.0)).abs()).clamp(0.0, 1.0) * (0.35 + jour * 0.65) * (1.0 - a.temps.nuages);
    }
    t
}

/// Un vent ou un courant (vers l'est, vers le nord) dans la grille du monde plat, en ce point : ses x et z.
pub fn dans_la_grille(x: f64, z: f64, v: [f32; 2]) -> [f32; 2] {
    let (s, c) = (globe::nord(x, z) as f32).sin_cos();
    [s * v[1] - c * v[0], c * v[1] + s * v[0]]
}

/// Plus haut, on est au-dessus de la pluie, en metres.
pub const PLAFOND: f64 = 9_500.0;

#[cfg(test)]
mod tests {
    use super::*;

    /// La part du temps ou il pleut, neige, tonne, dans un mois (a partir du jour 0 : le 20 mars).
    fn mois(lat: f64, lon: f64, y: f64, jours: std::ops::Range<u64>) -> (f64, f64, f64, f64) {
        let (x, z) = globe::colonne_de(lat, lon);
        let (mut n, mut p, mut s, mut o, mut t) = (0.0, 0.0, 0.0, 0.0, 0.0);
        // Dix annees de suite : une seule serait une affaire de chance.
        for an in 0..10 {
            for j in jours.clone() {
                for h in 0..8 {
                    let r = temps_ici(x, y, z, &Ciel::new(j + an * 365, h as f64 / 8.0));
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
        let a = mois(-3.1, -60.0, 60.0, hiver.clone());
        assert!(a.0 > 0.2 && a.1 == 0.0 && a.2 > 0.03 && a.3 > 22.0, "Amazonie {a:?}");
        let s = mois(62.0, 100.0, 300.0, hiver.clone());
        assert!((0.04..0.28).contains(&s.0) && s.0 == s.1 && s.2 == 0.0 && s.3 < -20.0, "Siberie en hiver {s:?}");
        let s = mois(62.0, 100.0, 300.0, ete.clone());
        assert!(s.0 > 0.08 && s.1 < 0.01 && s.3 > 10.0, "Siberie en ete {s:?}");
        let s = mois(25.5, 9.0, 1100.0, 0..365);
        assert!(s.0 < 0.02, "Sahara {s:?}");
        let (sec, mouille) = (mois(20.0, 79.0, 300.0, hiver.clone()), mois(20.0, 79.0, 300.0, ete.clone()));
        assert!(sec.0 < 0.08 && mouille.0 > 0.25, "mousson {sec:?} {mouille:?}");
        // Au sud, l'ete est en janvier.
        let (janvier, juillet) = (mois(-35.0, -60.0, 50.0, hiver), mois(-35.0, -60.0, 50.0, ete));
        assert!(janvier.3 > juillet.3 + 8.0, "pampa {janvier:?} {juillet:?}");
        // La neige des sommets, l'ete aussi ; et rien au-dessus des nuages.
        assert!(mois(46.0, 7.7, 4400.0, 95..155).1 > 0.1);
        assert_eq!(mois(46.0, 7.7, 11_000.0, 95..155).0, 0.0);
    }

    /// Le ciel de quelques lieux, a une date (a lire).
    #[test]
    #[ignore]
    fn voir_le_temps() {
        let c = Ciel::du(super::super::astres::julien(2026, 10, 10, 12.0));
        for (n, lat, lon) in [("Geneve", 46.4, 6.6), ("Brest", 48.4, -4.5), ("Paris", 48.8, 2.3), ("Dublin", 53.3, -6.2), ("Bordeaux", 44.8, -0.6), ("Berlin", 52.5, 13.4), ("Oslo", 59.9, 10.7), ("Manaus", -3.1, -60.0), ("Kisangani", 0.5, 25.2), ("Singapour", 1.4, 103.8), ("Seattle", 47.6, -122.0), ("Reykjavik", 64.1, -21.9)] {
            let (x, z) = globe::colonne_de(lat, lon);
            let a = air_ici(x, 100.0, z, &c);
            println!("{n} {:?} vent {} {:.0} m/s, {:.0} hPa, {:.0} %, ressenti {:.0}", a.temps, a.d_ou(), a.force(), a.pression_mer, a.humide, a.ressenti);
        }
    }

    /// Le bruit des perturbations donne toutes les valeurs aussi souvent, et ne change pas d'un coup.
    #[test]
    fn les_perturbations_sont_bien_reparties() {
        let mut rng = crate::util::Rng::new(5);
        let mut v: Vec<f32> = (0..40_000)
            .map(|_| {
                let d = globe::direction_latlon(libm::asin(rng.d() * 2.0 - 1.0).to_degrees(), rng.d() * 360.0);
                rang(houle(d, super::super::astres::EPOQUE + rng.d() * 5000.0).0)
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
            assert!((rang(houle(d, t).0) - rang(houle(d, t + 0.005).0)).abs() < 0.06);
        }
    }

    /// Le vent souffle aussi fort que les mesures le disent, et tourne autour des creux dans le bon sens.
    #[test]
    fn le_vent_suit_la_pression() {
        let mut rng = crate::util::Rng::new(9);
        for (n, lat, lon) in [("Atlantique", 50.0, -30.0), ("Kerguelen", -50.0, 75.0), ("alizes", 15.0, -40.0), ("Paris", 48.8, 2.3), ("Sahara", 25.0, 5.0)] {
            let d = globe::direction_latlon(lat, lon);
            let (mut v, mut est, mut vrai, mut pente) = (0.0, 0.0, 0.0, 0.0);
            for _ in 0..2000 {
                let c = Ciel::du(super::super::astres::EPOQUE + rng.d() * 3650.0);
                let f = fond(d, &c);
                let w = vent(&f, f.n.sol as f64 + 10.0, c.jd);
                let pas = 80_000.0 / globe::RAYON;
                let [e, s] = globe::est_sud(d);
                let g = |x: DVec3| (houle((d + x * pas).normalize(), c.jd).1 - f.houle.1) / pas as f32;
                pente += g(e).powi(2) + g(s).powi(2);
                v += w[0].hypot(w[1]);
                est += w[0];
                vrai += f.n.force;
            }
            println!("{n} : {:.1} m/s (vrai {:.1}), vers l'est {:.1}, pente {:.2}", v / 2000.0, vrai / 2000.0, est / 2000.0, (pente / 2000.0f32).sqrt());
            assert!((v / vrai - 1.0).abs() < 0.2, "{n}");
        }
        // Au nord, le creux a gauche de qui a le vent dans le dos ; au sud, a droite.
        for (lat, s) in [(50.0, 1.0), (-50.0, -1.0)] {
            let mut bon = 0;
            for _ in 0..400 {
                let d = globe::direction_latlon(lat, rng.d() * 360.0);
                let c = Ciel::du(super::super::astres::EPOQUE + rng.d() * 3650.0);
                let mut f = fond(d, &c);
                (f.n.vent, f.cyclone) = ([0.0; 2], None);
                let w = vent(&f, 0.0, c.jd);
                let [e, sud] = globe::est_sud(d);
                let gauche = (e * -w[1] as f64 - sud * w[0] as f64).normalize_or_zero();
                bon += ((houle((d + gauche * 0.012).normalize(), c.jd).1 < f.houle.1) == (s > 0.0)) as i32;
            }
            assert!(bon > 370, "{lat} {bon}");
        }
    }

    /// Le jour est plus chaud que la nuit, le sommet plus froid que la vallee, et l'air plus rare ; l'Everest, l'hiver, tue.
    #[test]
    fn l_air_change_avec_l_heure_et_l_altitude() {
        let ete = Ciel::du(super::super::astres::julien(2027, 7, 15, 12.0));
        let en = |lat: f64, lon: f64, y: f64, c: &Ciel| air_en(globe::direction_latlon(lat, lon), y, c);
        let moy = |lat: f64, lon: f64, y: f64, h: f64| (0..60).map(|j| en(lat, lon, y, &Ciel::du(super::super::astres::julien(2027, 7, 1, h) + j as f64)).temps.degres).sum::<f32>() / 60.0;
        assert!(moy(24.0, 5.0, 500.0, 14.0) > moy(24.0, 5.0, 500.0, 4.0) + 8.0);
        assert!(moy(24.0, 5.0, 500.0, 14.0) > 36.0);
        let (bas, haut) = (en(28.0, 87.0, 3000.0, &ete), en(28.0, 87.0, 8849.0, &ete));
        assert!(haut.temps.degres < bas.temps.degres - 30.0 && haut.oxygene() < 0.36 && bas.oxygene() > 0.65);
        let hiver = Ciel::du(super::super::astres::julien(2027, 1, 15, 6.0));
        let e = en(28.0, 87.0, 8849.0, &hiver);
        assert!(e.ressenti < -45.0 && e.force() > 10.0, "{e:?}");
        // La grille du monde plat : le vent du sud pousse vers le vrai nord.
        let (x, z) = globe::colonne_de(46.2, 6.1);
        let v = dans_la_grille(x, z, [0.0, 10.0]);
        let (a, b) = (globe::latlon_de(x, z), globe::latlon_de(x + v[0] as f64 * 100.0, z + v[1] as f64 * 100.0));
        assert!((b.0 - a.0) * 111_195.0 > 850.0 && ((b.1 - a.1) * 111_195.0 * 0.69).abs() < 250.0, "{a:?} {b:?}");
    }

    /// Les tempetes : le blizzard dans le vent et la neige, le mur de l'ouragan, la poussiere du desert, l'aurore au nord.
    #[test]
    fn les_tempetes_ont_leur_lieu() {
        let mut vus = [0.0f32; 5];
        for j in 0..700 {
            let c = Ciel::du(super::super::astres::julien(2027, 1, 1, 0.0) + j as f64 * 0.52);
            for (k, lat, lon, y, mi) in [(0, 68.0, -45.0, 2500.0, m::GLACES), (1, 24.0, 5.0, 400.0, m::SAHARA), (2, 69.0, 19.0, 10.0, m::TAIGA_EUROPE), (3, 0.0, 25.0, 400.0, m::CONGO), (4, 51.0, -1.0, 50.0, m::EUROPE_OUEST)] {
                let d = globe::direction_latlon(lat, lon);
                let a = air_en(d, y, &c);
                let t = tempete(&a, d, mi, a.temps.pluie, a.temps.orage, &c);
                vus[k] = vus[k].max([t.blizzard, t.poussiere, t.aurore, t.geant, t.brume][k]);
                assert!(k != 3 || t.aurore == 0.0 && t.blizzard == 0.0);
            }
        }
        println!("{vus:?}");
        assert!(vus.iter().all(|v| *v > 0.25), "{vus:?}");
    }
}
