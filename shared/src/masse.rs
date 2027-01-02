//! Ce que pese une bete adulte (kg). `donnees/masses.txt` donne celle des betes que le jeu nomme, `science::vivant::bete` celle des betes de
//! la ferme ; les autres especes de l'atlas pesent ce que pese un corps de leur forme et de leur taille ; un etre de legende et un homme, ce
//! que tient leur boite.
use crate::mobs::{self as mk, Espece};
use crate::planete::especes::{self, Forme};
use std::collections::HashMap;
use std::sync::OnceLock;

fn dites() -> &'static HashMap<Espece, f64> {
    static T: OnceLock<HashMap<Espece, f64>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../donnees/masses.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| l.split_once(';'))
            .filter_map(|(mot, kg)| Some((crate::commands::mob_du_jeu(mot)?, kg.trim().parse().ok()?)))
            .collect()
    })
}

/// Un corps de cette forme, `k` fois plus grand que le plus courant. (Les oiseaux vont de la mesange, a 0,65, au pelican, a 2,2 ; les petites
/// betes a poil, de la musaraigne, a 0,55, a la martre, a 1,3 : le poids suit l'espece, pas le dessin, que l'on grossit pour le voir.)
fn de_forme(f: Forme, k: f64) -> f64 {
    use Forme::*;
    let p = |a: f64, b: f64| a * k.powf(b);
    match f {
        Comme(e) => poids(e) * k.powi(3),
        Oiseau { .. } => p(0.13, 5.0),
        Petit { .. } => p(0.83, 6.3),
        ChauveSouris => p(0.02, 3.0),
        Lezard => p(0.03, 3.0),
        Salamandre => p(0.02, 3.0),
        Serpent => p(0.5, 3.0),
        Tortue => p(2.0, 6.4),
        Grenouille => p(0.05, 5.5),
        Poisson(..) => p(0.35, 5.0),
        Requin => p(40.0, 3.0),
        Raie => p(10.0, 3.0),
        Papillon | Libellule => p(0.0004, 3.0),
        Mouche => p(0.00005, 3.0),
        Fourmi => p(0.00001, 3.0),
        Coleoptere => p(0.0005, 3.0),
        Criquet => p(0.001, 3.0),
        Araignee => p(0.002, 6.0),
        Scorpion => p(0.005, 3.0),
        Crabe => p(0.2, 3.0),
        Crevette => p(0.02, 3.0),
        Escargot => p(0.02, 3.0),
        Limace => p(0.01, 3.0),
        Coquille => p(0.05, 3.0),
        Meduse => p(1.0, 3.0),
        Etoile | Oursin => p(0.15, 3.0),
        Ver => p(0.004, 6.0),
        MillePattes => p(0.003, 3.0),
    }
}

fn connu(e: Espece) -> Option<f64> {
    if e >= especes::DEBUT {
        return especes::de(e).map(|s| de_forme(s.famille.forme, s.famille.taille as f64));
    }
    let ferme = || crate::vivant_jeu::bete_de_ferme(e).map(|k| crate::science::vivant::bete::ESPECES[k as usize].adulte);
    dites().get(&e).copied().or_else(ferme)
}

/// Une vraie bete : ni un etre de legende, ni un homme, ni un vehicule.
pub fn vraie(e: Espece) -> bool {
    connu(e).is_some()
}

/// Ce que pese une creature adulte (kg).
pub fn poids(e: Espece) -> f64 {
    connu(e).unwrap_or_else(|| {
        let (demi, haut) = mk::size(e);
        100.0 * (2.0 * demi).powi(2) * haut
    }).max(1e-5)
}

/// Un petit pese le huitieme de sa mere : la moitie de sa taille, dans les trois sens.
pub const PETIT: f64 = 0.125;

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bete que le jeu place sur la Terre a son vrai poids, chaque ligne de la table designe une bete, et une seule fois.
    #[test]
    fn chaque_bete_a_son_vrai_poids() {
        let lignes: Vec<&str> = include_str!("../donnees/masses.txt").lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(dites().len(), lignes.len(), "{:?}", lignes.iter().filter(|l| l.split_once(';').is_none_or(|x| crate::commands::mob_du_jeu(x.0).is_none())).collect::<Vec<_>>());
        for l in include_str!("../donnees/betes.txt").lines().filter(|l| !l.starts_with('#')) {
            let mot = l.split(';').next().unwrap();
            let e = crate::commands::mob_du_jeu(mot).unwrap_or_else(|| panic!("{mot}"));
            assert!(vraie(e), "{mot} n'a pas de poids");
        }
        let kg = |mot: &str| poids(crate::commands::mob_du_jeu(mot).unwrap());
        assert!((4000.0..6000.0).contains(&kg("elephant")) && kg("colibri") < 0.01 && kg("baleine_bleue") > 1e5);
        assert_eq!(poids(crate::usa::betes::VACHE), 650.0, "celles de la ferme ont le leur");
        // Un homme, un oni : ce que tient leur boite.
        assert!(!vraie(mk::VILLAGER) && (60.0..80.0).contains(&poids(mk::VILLAGER)) && !vraie(mk::ZOMBIE));
    }

    /// Les especes de l'atlas que personne n'a pesees restent plausibles : une mesange fait des grammes, une buse un kilo ou deux.
    #[test]
    fn les_autres_pesent_ce_que_pese_leur_corps() {
        let kg = |nom: &str| especes::du_nom(nom).map(poids);
        for (nom, bas, haut) in [
            ("Parus major", 0.008, 0.04), ("Turdus merula", 0.05, 0.25), ("Columba livia", 0.2, 0.6), ("Buteo buteo", 0.8, 4.0), ("Ardea cinerea", 1.0, 4.0),
            ("Sciurus vulgaris", 0.2, 0.5), ("Oryctolagus cuniculus", 1.0, 3.0), ("Bufo bufo", 0.02, 0.5), ("Aglais io", 0.0001, 0.002), ("Gorilla gorilla", 80.0, 180.0),
        ] {
            if let Some(k) = kg(nom) {
                assert!((bas..haut).contains(&k), "{nom} : {k} kg");
            }
        }
    }
}
