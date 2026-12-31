//! Le ciel de la Suisse (lot A12) : la mer de brouillard du Plateau, le foehn des vallees alpines, la bise des lacs,
//! l'orage de montagne sur les aretes et l'embrasement des cimes. Chaque temps a sa region et son heure. Rien ici ne
//! tient d'etat : le serveur et les joueurs calculent la meme chose de la graine, du jour, de l'heure et de la meteo du
//! pays, sans se parler.
use super::contrees as c;
use crate::ciel::{creneau, Temps, Teintes, Tornade};
use crate::gen::{Pays, Seed};
use crate::util::hash;

/// Le Plateau et ses lacs : la mer de brouillard et la bise.
pub fn plateau(p: Pays) -> bool {
    matches!(p, c::COLLINES_CULTIVEES | c::VERGERS | c::HETRAIE | c::RIVE_ROSEAUX | c::GRAND_LAC | c::COTEAU_VIGNES | c::PLAINE_NOIRE | c::EMMENTAL)
}

/// Les vallees des Alpes ou descend le foehn : les Hautes Alpes et les Grandes vallees.
pub fn vallee_a_foehn(p: Pays) -> bool {
    matches!(
        p,
        c::VALLEE_GLACIAIRE | c::PESSIERE | c::ALPAGE | c::LANDE_RHODODENDRONS | c::PLAINE_FLEUVE | c::STEPPE_ROCHEUSE | c::VIGNES_MURS | c::PINEDE_CLAIRE | c::ABRICOTIERS
    )
}

/// Les aretes, ou eclate l'orage de montagne.
pub fn arete(p: Pays) -> bool {
    matches!(p, c::ALPAGE | c::LANDE_RHODODENDRONS | c::EBOULIS | c::GRAND_GLACIER | c::CIMES | c::CRETES_CALCAIRES | c::AROLES | c::VALLEE_GRANIT | c::HAUTE_VALLEE_LACS)
}

/// Les cimes qui rosissent au coucher.
pub fn cime(p: Pays) -> bool {
    matches!(p, c::GRAND_GLACIER | c::CIMES | c::EBOULIS | c::CRETES_CALCAIRES | c::VALLEE_GRANIT)
}

/// Le temps en une contree. `neige` : ce qui tombe ici est de la neige. `heure` : 0 a l'aube, 0,25 a midi, 0,5 au
/// coucher, 0,75 a minuit.
pub fn temps(p: Pays, neige: bool, pluie: bool, orage: bool, heure: f64, jour: u64) -> Temps {
    let mut t = Temps::default();
    let heure = heure.rem_euclid(1.0);
    let de = |sel: i32| hash(jour as i32, 0x5100 + sel, (jour >> 32) as i32, 0x5EED);
    if pluie {
        if neige && (orage || de(1) % 3 == 0) {
            t.blizzard = 1.0;
        }
        return t;
    }
    // Un jour de foehn, il souffle sur toutes les vallees ; il n'y a alors ni brouillard ni bise sur le Plateau.
    let foehn = de(2) % 6 == 0;
    if foehn && vallee_a_foehn(p) {
        t.foehn = 1.0;
    }
    if plateau(p) && !foehn {
        // Un matin sur deux, de l'aube a la fin de la matinee.
        if de(3) % 2 == 0 {
            t.mer = creneau((heure + 0.08).rem_euclid(1.0), 0.0, 0.26, 0.04);
        }
        // La bise, un jour sur cinq, du matin au soir.
        if de(4) % 5 == 0 {
            t.bise = creneau(heure, 0.02, 0.52, 0.04);
        }
    }
    // L'orage de montagne : un jour sur trois, en fin d'apres-midi, vite venu et vite parti.
    if arete(p) && !foehn && de(5) % 3 == 0 {
        t.orage = creneau(heure, 0.36, 0.47, 0.015);
    }
    // L'embrasement : quelques minutes autour du coucher, par ciel clair. Des vallees et des aretes aussi, d'ou l'on
    // regarde les cimes.
    if (cime(p) || arete(p) || vallee_a_foehn(p)) && t.orage == 0.0 {
        t.embrase = creneau(heure, 0.47, 0.53, 0.015);
    }
    t
}

/// Pas de tornade dans les Alpes.
pub fn tornades(_: Seed, _: f64, _: f64, _: f64, _: u64, _: f64, _: f64) -> Vec<Tornade> {
    Vec::new()
}

/// Ni de geyser.
pub fn geyser(_: Seed, _: i32, _: i32, _: i32) -> Option<[i32; 3]> {
    None
}

/// La brume grise du Plateau, l'orage d'ardoise, la neige qui vole.
pub static TEINTES: Teintes = Teintes {
    blizzard: [0.72, 0.76, 0.82],
    poussiere: [0.66, 0.42, 0.20],
    brume: [0.74, 0.76, 0.78],
    geant: [0.30, 0.33, 0.38],
    ouragan: [0.36, 0.40, 0.43],
    aurore: [[0.30, 1.0, 0.55], [0.22, 0.88, 0.62], [0.40, 0.50, 0.92], [0.76, 0.32, 0.80]],
    grain: [180, 180, 186],
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{SUISSE, USA};

    /// A12 : chaque temps a sa region et son heure.
    #[test]
    fn chaque_temps_a_sa_region() {
        let jours = || 0..90u64;
        let heures = || (0..192).map(|k| k as f64 / 192.0);
        let fort = |p: Pays, f: fn(&Temps) -> f32| jours().any(|j| heures().any(|h| f(&temps(p, false, false, false, h, j)) > 0.9));
        assert!(fort(c::COLLINES_CULTIVEES, |t| t.mer) && fort(c::GRAND_LAC, |t| t.bise));
        assert!(!fort(c::ALPAGE, |t| t.mer) && !fort(c::CHATAIGNERAIE, |t| t.bise));
        assert!(fort(c::STEPPE_ROCHEUSE, |t| t.foehn) && !fort(c::COLLINES_CULTIVEES, |t| t.foehn));
        assert!(fort(c::CIMES, |t| t.orage) && !fort(c::GRAND_LAC, |t| t.orage));
        assert!(fort(c::CIMES, |t| t.embrase) && !fort(c::VERGERS, |t| t.embrase));
        // Le brouillard le matin seulement, l'embrasement au coucher seulement, l'orage l'apres-midi.
        assert!(jours().all(|j| temps(c::GRAND_LAC, false, false, false, 0.35, j).mer == 0.0));
        assert!(jours().all(|j| temps(c::CIMES, false, false, false, 0.25, j).embrase == 0.0 && temps(c::CIMES, false, false, false, 0.1, j).orage == 0.0));
        // Sous la pluie, rien de tout cela ; la neige qui tombe fort fait le blizzard.
        assert!(jours().all(|j| temps(c::CIMES, true, true, true, 0.4, j).blizzard == 1.0 && temps(c::GRAND_LAC, false, true, false, 0.05, j) == Temps::default()));
        // Le ciel de la Suisse est le sien : le Japon n'a rien de tout cela, les USA non plus.
        let du = |d, j| crate::ciel::temps(d, c::COLLINES_CULTIVEES, false, false, false, 0.05, j).mer;
        assert!(jours().any(|j| du(SUISSE, j) > 0.9) && jours().all(|j| du(USA, j) == 0.0));
    }

    /// A12 : sortir du brouillard est net : deux blocs plus haut, on y voit de nouveau.
    #[test]
    fn on_sort_de_la_mer_de_brouillard() {
        let t = Temps { mer: 1.0, ..Temps::default() };
        assert!(t.dans_la_mer(30.0).unwrap() < 20.0);
        assert!(t.dans_la_mer(crate::ciel::MER - 1.0).unwrap() < 60.0);
        assert!(t.dans_la_mer(crate::ciel::MER + 0.5).is_none() && Temps::default().dans_la_mer(0.0).is_none());
    }
}
