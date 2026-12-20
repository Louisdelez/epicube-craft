//! Le ciel de l'Amerique (lots T12 et T13) : chaque temps a sa region et son heure. Rien ici ne tient d'etat : le serveur
//! et les joueurs calculent la meme chose de la graine, du jour, de l'heure et de la meteo du pays, sans se parler.
use super::contrees as c;
use crate::gen::{Pays, Seed};
use crate::util::{hash, noise2};

/// Le temps qu'il fait en un lieu : chaque force va de 0 (rien) a 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Temps {
    /// L'orage geant des plaines : le ciel noir et vert, les eclairs en nappe.
    pub geant: f32,
    /// La grele, par averses, au coeur de l'orage geant.
    pub grele: f32,
    /// Le blizzard : on ne voit plus a dix blocs ; s'abriter ou geler.
    pub blizzard: f32,
    /// La tempete de poussiere : un mur brun, une lumiere orange.
    pub poussiere: f32,
    /// Le brouillard de mer, le matin.
    pub brume: f32,
    /// L'aurore, la nuit, au nord.
    pub aurore: f32,
    /// L'ouragan : la pluie couchee et le vent ; nul dans l'oeil.
    pub ouragan: f32,
    /// L'oeil de l'ouragan : l'accalmie du milieu.
    pub oeil: f32,
}

/// 1 entre `a` et `b`, 0 dehors, en glissant sur `d`.
fn creneau(v: f64, a: f64, b: f64, d: f64) -> f32 {
    (((v - a) / d).clamp(0.0, 1.0) * ((b - v) / d).clamp(0.0, 1.0)) as f32
}

/// Les contrees des tornades et des orages geants.
pub fn plaine(p: Pays) -> bool {
    matches!(p, c::HERBES_HAUTES | c::HERBES_COURTES | c::DUNES_HERBEUSES | c::BADLANDS | c::SAPINS_NOIRS | c::TEXAS | c::SAVANE)
}

/// Les contrees des ouragans : le golfe, la Floride et leurs marais.
pub fn cyclone(p: Pays) -> bool {
    matches!(p, c::COTE_DU_GOLFE | c::GOLFE | c::EVERGLADES | c::MANGROVE | c::BAYOU)
}

fn seche(p: Pays) -> bool {
    p.fiche().is_some_and(|f| !f.pluie)
}

/// Le temps en une contree. `neige` : ce qui tombe ici est de la neige. `heure` : 0 a l'aube, 0,25 a midi, 0,5 au
/// coucher, 0,75 a minuit.
pub fn temps(p: Pays, neige: bool, pluie: bool, orage: bool, heure: f64, jour: u64) -> Temps {
    let mut t = Temps::default();
    if !matches!(p, Pays::Autre(_)) {
        return t;
    }
    let heure = heure.rem_euclid(1.0);
    let de = |sel: i32| hash(jour as i32, 0x4000 + sel, (jour >> 32) as i32, 0x5EED);
    if pluie {
        let dehors = seche(p);
        if dehors {
            t.poussiere = 1.0;
        } else if orage && plaine(p) {
            t.geant = creneau(heure, 0.2, 0.56, 0.04);
            // Trois averses de grele dans l'apres-midi, jamais a la meme minute.
            let averse = ((heure * 24.0 + (de(1) % 100) as f64 / 100.0) * std::f64::consts::TAU / 2.6).sin();
            t.grele = t.geant * ((averse - 0.45) / 0.2).clamp(0.0, 1.0) as f32;
        } else if orage && cyclone(p) {
            // L'ouragan tourne : le mur, l'oeil, puis le mur de l'autre cote. Un tour fait un quart de jour.
            let k = (heure * 4.0).fract();
            t.oeil = creneau(k, 0.42, 0.58, 0.03);
            t.ouragan = 1.0 - t.oeil;
        }
        if neige && (orage || de(2) % 3 == 0) {
            t.blizzard = 1.0;
        }
        return t;
    }
    match p {
        c::COTE_DES_SEQUOIAS | c::FORET_PLUVIALE | c::COLLINES_DOREES | c::PACIFIQUE | c::VARECH if de(3) % 3 != 0 => {
            // Le matin, a cheval sur l'aube.
            t.brume = creneau((heure + 0.08).rem_euclid(1.0), 0.0, 0.24, 0.05);
        }
        c::TEXAS | c::HERBES_COURTES if de(4) % 7 == 0 => t.poussiere = creneau(heure, 0.14, 0.42, 0.03),
        c::BOIS_DU_NORD | c::MANOOMIN | c::GRAND_LAC | c::BLANCHES | c::MAINE | c::ALPINE | c::SOMMETS if de(5) % 2 == 0 => t.aurore = creneau(heure, 0.57, 0.93, 0.05),
        _ => {}
    }
    t
}

impl Temps {
    /// Jusqu'ou l'on voit, en blocs ; None si l'air est clair.
    pub fn vue(&self) -> Option<f32> {
        let mut v = f32::INFINITY;
        for (force, loin) in [(self.blizzard, 10.0), (self.poussiere, 30.0), (self.brume, 46.0), (self.grele, 70.0), (self.ouragan, 56.0)] {
            if force > 0.01 {
                // Le voile arrive de loin : de 400 blocs jusqu'au bout.
                v = v.min(400.0 * (loin / 400.0f32).powf(force));
            }
        }
        v.is_finite().then_some(v)
    }

    /// De quoi la brume est faite : sa couleur, et sa part.
    pub fn voile(&self) -> ([f32; 3], f32) {
        [(self.blizzard, [0.66, 0.70, 0.76]), (self.poussiere, [0.66, 0.42, 0.20]), (self.brume, [0.78, 0.82, 0.84]), (self.geant, [0.36, 0.43, 0.37]), (self.ouragan, [0.36, 0.40, 0.43])]
            .into_iter()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(([0.0; 3], 0.0), |(f, c)| (c, f))
    }

    /// La force du vent : il pousse ce qui est dehors, et couche la pluie.
    pub fn vent(&self) -> f32 {
        (self.ouragan).max(self.blizzard * 0.7).max(self.poussiere * 0.7).max(self.geant * 0.35)
    }

    /// Vers l'autre, de `k` (0 a 1) : un temps ne change pas d'un coup.
    pub fn vers(self, b: Temps, k: f32) -> Temps {
        let m = |a: f32, b: f32| if (a - b).abs() < 0.002 { b } else { a + (b - a) * k };
        Temps {
            geant: m(self.geant, b.geant),
            grele: m(self.grele, b.grele),
            blizzard: m(self.blizzard, b.blizzard),
            poussiere: m(self.poussiere, b.poussiere),
            brume: m(self.brume, b.brume),
            aurore: m(self.aurore, b.aurore),
            ouragan: m(self.ouragan, b.ouragan),
            oeil: m(self.oeil, b.oeil),
        }
    }
}

/// D'ou vient le vent ce jour-la : un vecteur d'un bloc, qui tourne un peu avec l'heure.
pub fn rose(jour: u64, heure: f64) -> [f32; 2] {
    let a = (hash(jour as i32, 0x4010, 0, 0x5EED) % 628) as f32 / 100.0 + (heure * 25.0).sin() as f32 * 0.4;
    [a.cos(), a.sin()]
}

// ---------------------------------------------------------------- les tornades

/// Une tornade au plus par carre de ce cote et par fenetre de temps.
const CARRE: i32 = 896;
/// La duree d'une tornade, en ticks, et ce qu'elle parcourt par tick.
const FENETRE: f64 = 2400.0;
const PAS: f64 = 0.14;
/// Jusqu'ou elle attrape ce qui est au sol.
pub const PRISE: f64 = 13.0;
/// La hauteur de l'entonnoir.
pub const ENTONNOIR: f64 = 96.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tornade {
    /// Le pied de l'entonnoir (x, z).
    pub x: f64,
    pub z: f64,
    /// Sa force, de 0 (elle nait ou meurt) a 1.
    pub force: f64,
    pub grain: u32,
}

impl Tornade {
    /// Le rayon de l'entonnoir a cette hauteur au-dessus du sol.
    pub fn rayon(&self, h: f64) -> f64 {
        (2.2 + 15.0 * (h.max(0.0) / ENTONNOIR).powf(1.35)) * (0.5 + 0.5 * self.force)
    }

    /// Le vent de la tornade en un point, `h` blocs au-dessus de son pied : il tourne, aspire et souleve (blocs par
    /// seconde). None hors de sa prise.
    pub fn vent(&self, x: f64, z: f64, h: f64) -> Option<[f64; 3]> {
        let (dx, dz) = (x - self.x, z - self.z);
        let d = (dx * dx + dz * dz).sqrt().max(0.2);
        if d > PRISE + h.max(0.0) * 0.12 || !(-6.0..34.0).contains(&h) || self.force < 0.25 {
            return None;
        }
        let k = self.force * (1.0 - d / (PRISE + 8.0));
        let (tour, aspire) = (13.0 * k, if d > 3.0 { 7.0 * k } else { -2.0 });
        // Elle souleve pres de l'axe, et relache en haut.
        let leve = 11.0 * k * (1.0 - h / 30.0) * (1.0 - (d / PRISE).powi(2) * 0.8);
        Some([(-dz * tour - dx * aspire) / d, leve, (dx * tour - dz * aspire) / d])
    }
}

/// Les tornades a `r` blocs d'un point, a cette heure, sous un orage.
pub fn tornades(seed: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64) -> Vec<Tornade> {
    let mut out = Vec::new();
    let ticks = heure.rem_euclid(1.0) * 24_000.0;
    let fenetre = (ticks / FENETRE) as i32;
    // De onze heures au coucher.
    if !(2..=5).contains(&fenetre) {
        return out;
    }
    let t = ticks - fenetre as f64 * FENETRE;
    let m = r + FENETRE * PAS;
    let quand = (jour as i32).wrapping_mul(10).wrapping_add(fenetre);
    for kx in ((x - m) / CARRE as f64).floor() as i32..=((x + m) / CARRE as f64).floor() as i32 {
        for kz in ((z - m) / CARRE as f64).floor() as i32..=((z + m) / CARRE as f64).floor() as i32 {
            let g = hash(kx, quand, kz, seed.n ^ 0x7017);
            if g % 100 >= 45 {
                continue;
            }
            let (x0, z0) = (kx as f64 * CARRE as f64 + (g >> 8 & 1023) as f64 / 1024.0 * CARRE as f64, kz as f64 * CARRE as f64 + (g >> 18 & 1023) as f64 / 1024.0 * CARRE as f64);
            // Elles filent vers l'est, en zigzaguant.
            let derive = noise2(t / 420.0, 0.5, g) as f64 * 26.0;
            let tor = Tornade { x: x0 + t * PAS, z: z0 + derive - t * PAS * 0.3, force: creneau(t, 60.0, FENETRE - 60.0, 260.0) as f64, grain: g };
            if tor.force > 0.0 && (tor.x - x).hypot(tor.z - z) <= r && plaine(super::colonne(seed, tor.x as i32, tor.z as i32).1) {
                out.push(tor);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, USA};

    /// T12 : chaque temps a sa region et son heure, et aucun ne vient au Japon.
    #[test]
    fn chaque_temps_a_sa_region() {
        let jours = || 0..60u64;
        let heures = || (0..96).map(|k| k as f64 / 96.0);
        let fort = |p: Pays, neige: bool, pluie: bool, orage: bool, f: fn(&Temps) -> f32| jours().any(|j| heures().any(|h| f(&temps(p, neige, pluie, orage, h, j)) > 0.9));
        assert!(fort(c::HERBES_HAUTES, false, true, true, |t| t.geant) && fort(c::HERBES_HAUTES, false, true, true, |t| t.grele));
        assert!(!fort(c::NOUVELLE_ANGLETERRE, false, true, true, |t| t.geant));
        assert!(fort(c::SOMMETS, true, true, true, |t| t.blizzard) && !fort(c::SOMMETS, false, true, true, |t| t.blizzard));
        assert!(fort(c::SONORA, false, true, false, |t| t.poussiere) && fort(c::TEXAS, false, false, false, |t| t.poussiere));
        assert!(fort(c::COTE_DES_SEQUOIAS, false, false, false, |t| t.brume) && !fort(c::CHENES, false, false, false, |t| t.brume));
        assert!(fort(c::BOIS_DU_NORD, false, false, false, |t| t.aurore) && !fort(c::SONORA, false, false, false, |t| t.aurore));
        assert!(fort(c::EVERGLADES, false, true, true, |t| t.ouragan) && fort(c::EVERGLADES, false, true, true, |t| t.oeil));
        for p in crate::pays::ALL {
            assert_eq!(temps(p, true, true, true, 0.3, 4), Temps::default());
        }
        // Le blizzard cache ce qui est a plus de dix blocs ; un ciel clair ne cache rien.
        assert!(temps(c::SOMMETS, true, true, true, 0.3, 1).vue().unwrap() <= 10.5 && Temps::default().vue().is_none());
        // Jamais d'aurore le jour, ni de brume l'apres-midi.
        assert!(jours().all(|j| temps(c::BOIS_DU_NORD, false, false, false, 0.25, j).aurore == 0.0 && temps(c::COTE_DES_SEQUOIAS, false, false, false, 0.4, j).brume == 0.0));
    }

    /// T13 : des tornades l'apres-midi dans les plaines seulement ; elles avancent, et elles soulevent.
    #[test]
    fn les_tornades_traversent_les_plaines() {
        let seed = graine(Seed::current(7), USA);
        let (x, z) = (-4600.0, 0.0);
        let mut vues = 0;
        for jour in 0..6 {
            for k in 0..24 {
                let h = k as f64 / 24.0;
                let l = tornades(seed, x, z, 900.0, jour, h);
                vues += l.len();
                assert!(l.is_empty() || (0.19..0.61).contains(&h));
                for t in &l {
                    assert!(plaine(super::super::colonne(seed, t.x as i32, t.z as i32).1));
                }
            }
        }
        assert!(vues > 6, "{vues} tornades");
        assert!((0..6).all(|j| tornades(seed, 100.0, 0.0, 600.0, j, 0.3).is_empty()), "une tornade en Nouvelle-Angleterre");
        let t = Tornade { x: 0.0, z: 0.0, force: 1.0, grain: 1 };
        assert!(t.vent(4.0, 0.0, 1.0).unwrap()[1] > 6.0 && t.vent(40.0, 0.0, 1.0).is_none());
        assert!(t.rayon(90.0) > 3.0 * t.rayon(0.0));
    }
}
