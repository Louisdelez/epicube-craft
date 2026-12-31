//! Le ciel de l'Amerique (lots T12 et T13) : chaque temps a sa region et son heure. Rien ici ne tient d'etat : le serveur
//! et les joueurs calculent la meme chose de la graine, du jour, de l'heure et de la meteo du pays, sans se parler.
use super::contrees as c;
pub use crate::ciel::{creneau, Temps, Teintes, Tornade};
use crate::gen::{Pays, Seed};
use crate::util::{hash, noise2};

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

/// Les couleurs du ciel d'Amerique.
pub static TEINTES: Teintes = Teintes {
    blizzard: [0.66, 0.70, 0.76],
    poussiere: [0.66, 0.42, 0.20],
    brume: [0.78, 0.82, 0.84],
    geant: [0.36, 0.43, 0.37],
    ouragan: [0.36, 0.40, 0.43],
    aurore: [[0.30, 1.0, 0.55], [0.22, 0.88, 0.62], [0.40, 0.50, 0.92], [0.76, 0.32, 0.80]],
    grain: [176, 116, 62],
};

// ---------------------------------------------------------------- les tornades

/// Une tornade au plus par carre de ce cote et par fenetre de temps.
const CARRE: i32 = 896;
/// La duree d'une tornade, en ticks, et ce qu'elle parcourt par tick.
const FENETRE: f64 = 2400.0;
/// Ce qu'elle parcourt en une seconde, et ce qu'elle vit au plus (la plupart ne tiennent que quelques minutes).
const ALLURE: f64 = 5.6;
const VIE: f64 = 300.0;
/// Les tornades a `r` blocs d'un point, a cette heure, sous un orage.
pub fn tornades(seed: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64, echelle: f64) -> Vec<Tornade> {
    let mut out = semees(seed, x, z, r, jour, heure, echelle);
    out.retain(|t| plaine(super::colonne(seed, t.x as i32, t.z as i32).1));
    out
}

/// De meme, sans regarder le pays.
pub fn semees(seed: Seed, x: f64, z: f64, r: f64, jour: u64, heure: f64, echelle: f64) -> Vec<Tornade> {
    let mut out = Vec::new();
    let ticks = heure.rem_euclid(1.0) * 24_000.0;
    let fenetre = (ticks / FENETRE) as i32;
    // De onze heures au coucher.
    if !(2..=5).contains(&fenetre) {
        return out;
    }
    // Elle part a l'heure du monde ; mais elle file et dure a la montre de qui la fuit.
    let secondes = |t: f64| t * 3.6 / echelle.max(1.0);
    let vie = secondes(FENETRE).min(VIE);
    let m = r + vie * ALLURE;
    let quand = (jour as i32).wrapping_mul(10).wrapping_add(fenetre);
    for kx in ((x - m) / CARRE as f64).floor() as i32..=((x + m) / CARRE as f64).floor() as i32 {
        for kz in ((z - m) / CARRE as f64).floor() as i32..=((z + m) / CARRE as f64).floor() as i32 {
            let g = hash(kx, quand, kz, seed.n ^ 0x7017);
            if g % 100 >= 45 {
                continue;
            }
            let (x0, z0) = (kx as f64 * CARRE as f64 + (g >> 8 & 1023) as f64 / 1024.0 * CARRE as f64, kz as f64 * CARRE as f64 + (g >> 18 & 1023) as f64 / 1024.0 * CARRE as f64);
            let t = secondes(ticks - fenetre as f64 * FENETRE) - (secondes(FENETRE) - vie) * (g >> 5 & 63) as f64 / 63.0;
            // Elles filent vers l'est, en zigzaguant.
            let derive = noise2(t / 10.5, 0.5, g) as f64 * 26.0;
            let tor = Tornade { x: x0 + t * ALLURE, z: z0 + derive - t * ALLURE * 0.3, force: creneau(t, 0.025 * vie, 0.975 * vie, 0.108 * vie) as f64, grain: g };
            if tor.force > 0.0 && (tor.x - x).hypot(tor.z - z) <= r {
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
                let l = tornades(seed, x, z, 900.0, jour, h, 144.0);
                vues += l.len();
                assert!(l.is_empty() || (0.19..0.61).contains(&h));
                for t in &l {
                    assert!(plaine(super::super::colonne(seed, t.x as i32, t.z as i32).1));
                }
            }
        }
        assert!(vues > 6, "{vues} tornades");
        assert!((0..6).all(|j| tornades(seed, 100.0, 0.0, 600.0, j, 0.3, 144.0).is_empty()), "une tornade en Nouvelle-Angleterre");
        let t = Tornade { x: 0.0, z: 0.0, force: 1.0, grain: 1 };
        assert!(t.vent(4.0, 0.0, 1.0).unwrap()[1] > 6.0 && t.vent(40.0, 0.0, 1.0).is_none());
        assert!(t.rayon(90.0) > 3.0 * t.rayon(0.0));
    }
}
