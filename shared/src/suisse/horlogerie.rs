//! L'horlogerie de la Suisse (lot M6 de son plan) : les pieces, montees une a une sur l'etabli d'horloger, le mouvement
//! que demandent les recettes croisees, et ce qu'on en fait.
//!
//! - La montre de poche dit l'heure exacte du pays ou l'on est (chaque pays a son avance, `terre::Nation::decalage`).
//! - La montre a lune compte les jours jusqu'a la prochaine pleine lune.
//! - La montre a repetition sonne l'heure dans le noir, et sonne avant la nuit pour qu'on rentre.
//! - L'horloge de clocher ferme son contact a l'heure qu'on lui a choisie.
//! - L'automate a figure refait son geste quand on le remonte ou que le courant lui arrive.
//!
//! Le fabricant signe sa montre : elle porte son nom (`signee`). Le serveur fait le reste (`server::horlogerie`).
use crate::apport::*;
use crate::blocks::B;
use crate::craft::{add, Recipe, ANY_PLANKS, ANY_STONE};
use crate::items::{self, Id};
use crate::terre::{self, Terre};

/// Ce qui ne se monte que sur l'etabli d'horloger : les pieces, le mouvement, les montres, l'horloge, l'automate.
pub fn poste_requis(id: Id) -> Option<B> {
    let piece = (RESSORT..=MONTRE_REPETITION).contains(&id);
    (piece || id == HORLOGE_CLOCHER as Id || id == AUTOMATE_FIGURE as Id).then_some(ETABLI_HORLOGER)
}

/// Les montres : leur fabricant les signe.
pub fn signee(id: Id) -> bool {
    matches!(id, MONTRE_POCHE | MONTRE_LUNE | MONTRE_REPETITION)
}

/// Le nom que porte une montre signee.
pub fn signature(id: Id, fabricant: &str) -> String {
    format!("{} signée {fabricant}", crate::items::name(id))
}

/// L'heure et la minute de l'heure du monde `temps` (0 : le lever du soleil, six heures ; 0,25 : midi).
pub fn heure(temps: f64) -> (u32, u32) {
    let minutes = ((temps.rem_euclid(1.0) * 24.0 + 6.0) * 60.0 + 1e-6).floor() as u32 % (24 * 60);
    (minutes / 60, minutes % 60)
}

/// L'heure qu'il est dans le pays `ici` quand il est `temps` au Japon.
pub fn heure_du_pays(temps_du_japon: f64, ici: Terre) -> (u32, u32) {
    heure(temps_du_japon + terre::decalage(ici))
}

/// Ce que dit la montre de poche.
pub fn dire(h: u32, m: u32) -> String {
    format!("{h} h {m:02}")
}

/// Les nuits de pleine lune : la premiere de chaque cycle de huit jours (comme `server::horaires`).
pub const LUNE: u64 = 8;
/// La nuit de pleine lune tient de ce moment du jour au petit matin.
const NUIT: (f64, f64) = (0.54, 0.95);

/// Combien de jours avant la prochaine pleine lune (0 : c'est cette nuit, ou on y est).
pub fn jours_avant_la_lune(jour: u64, temps: f64) -> u64 {
    let k = jour % LUNE;
    if k == 0 && temps < NUIT.1 {
        0
    } else {
        LUNE - k
    }
}

/// Ce que dit la montre a lune.
pub fn dire_la_lune(jours: u64) -> String {
    match jours {
        0 => "Pleine lune cette nuit".to_string(),
        1 => "Pleine lune demain".to_string(),
        n => format!("Pleine lune dans {n} jours"),
    }
}

/// La montre a repetition sonne pour qu'on rentre une heure avant la nuit (17 h) ; la nuit tombe vers 18 h.
pub const AVANT_LA_NUIT: f64 = 11.0 / 24.0;

/// Combien de coups pour cette heure : de un a douze.
pub fn coups(h: u32) -> u32 {
    match h % 12 {
        0 => 12,
        k => k,
    }
}

// ------------------------------------------------------------------ l'horloge de clocher

/// Sa meta : le sens de son cadran (les deux bits du poste), l'heure choisie (cinq bits), et `SONNE` quand elle ferme
/// son contact.
pub const SONNE: u8 = 0x80;

pub fn heure_choisie(m: u8) -> u32 {
    ((m >> 2) & 31) as u32 % 24
}

pub fn avec_heure(m: u8, h: u32) -> u8 {
    (m & (3 | SONNE)) | (((h % 24) as u8) << 2)
}

/// L'horloge sonne pendant l'heure choisie, de sa premiere minute a sa quatrieme.
pub fn sonne_a(m: u8, h: u32, minute: u32) -> bool {
    h == heure_choisie(m) && minute < 4
}

// ------------------------------------------------------------------ les recettes

/// Les recettes de l'horlogerie. L'etabli se fait partout ; le reste, sur l'etabli d'horloger.
pub fn recettes(v: &mut Vec<Recipe>) {
    // Les rouages sont de laiton, les boitiers d'un cuivre dore a la feuille ; l'or fin ne fait que la lune.
    use items::{COPPER_NUGGET as O, IRON_NUGGET as N};
    add(v, &["GN", "PP"], &[('G', crate::blocks::GLASS as Id), ('N', N), ('P', ANY_PLANKS)], ETABLI_HORLOGER as Id, 1);
    // Les pieces.
    add(v, &[" N ", "N N", " N "], &[('N', N)], RESSORT, 2);
    add(v, &[" O ", "ONO", " O "], &[('O', O), ('N', N)], ROUAGE, 2);
    add(v, &["R", "K"], &[('R', ROUAGE), ('K', CRISTAL_ROCHE)], ECHAPPEMENT, 1);
    add(v, &["NBN"], &[('N', N), ('B', items::BONE)], CADRAN, 1);
    add(v, &["O O", "OOO"], &[('O', O)], BOITIER, 1);
    add(v, &["K"], &[('K', CRISTAL_ROCHE)], VERRE_CRISTAL, 2);
    // Le mouvement : l'echappement sur le rouage, sur le ressort.
    add(v, &["E", "R", "S"], &[('E', ECHAPPEMENT), ('R', ROUAGE), ('S', RESSORT)], MOUVEMENT, 1);
    // Les montres : le verre et le cadran sur le mouvement et le boitier, et ce qui fait chacune.
    add(v, &["VC", "MB"], &[('V', VERRE_CRISTAL), ('C', CADRAN), ('M', MOUVEMENT), ('B', BOITIER)], MONTRE_POCHE, 1);
    add(v, &["VC", "MB", "RO"], &[('V', VERRE_CRISTAL), ('C', CADRAN), ('M', MOUVEMENT), ('B', BOITIER), ('R', ROUAGE), ('O', items::GOLD_NUGGET)], MONTRE_LUNE, 1);
    add(v, &["VC", "MB", "SU"], &[('V', VERRE_CRISTAL), ('C', CADRAN), ('M', MOUVEMENT), ('B', BOITIER), ('S', RESSORT), ('U', items::GOLD_NUGGET)], MONTRE_REPETITION, 1);
    // L'horloge de clocher et l'automate.
    add(v, &["SCS", "SMS", "SSS"], &[('S', ANY_STONE), ('C', CADRAN), ('M', MOUVEMENT)], HORLOGE_CLOCHER as Id, 1);
    add(v, &[" P ", "RMR", " P "], &[('P', ANY_PLANKS), ('R', ROUAGE), ('M', MOUVEMENT)], AUTOMATE_FIGURE as Id, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{JAPON, SUISSE, USA};

    /// M6 : la montre est juste dans les trois pays. Chacun a son avance sur le Japon ; la montre lit celle du pays ou
    /// l'on est, a la minute.
    #[test]
    fn la_montre_est_juste_dans_les_trois_pays() {
        // Le lever du soleil au Japon : six heures.
        assert_eq!(heure(0.0), (6, 0));
        assert_eq!(heure(0.25), (12, 0));
        assert_eq!(heure(0.75), (0, 0));
        for (t, japon) in [(0.0, (6, 0)), (0.25, (12, 0)), (0.6, (20, 24)), (0.99, (5, 45))] {
            assert_eq!(heure_du_pays(t, JAPON), japon);
            // Les USA ont douze heures d'avance, la Suisse seize.
            let usa = (japon.0 + 12) % 24;
            let suisse = (japon.0 + 16) % 24;
            assert_eq!(heure_du_pays(t, USA), (usa, japon.1), "aux USA a {t}");
            assert_eq!(heure_du_pays(t, SUISSE), (suisse, japon.1), "en Suisse a {t}");
        }
        assert_eq!(dire(7, 5), "7 h 05");
    }

    #[test]
    fn la_lune_et_les_coups() {
        assert_eq!(jours_avant_la_lune(8, 0.6), 0);
        assert_eq!(jours_avant_la_lune(8, 0.97), 8);
        assert_eq!(jours_avant_la_lune(9, 0.1), 7);
        assert_eq!(jours_avant_la_lune(15, 0.5), 1);
        assert_eq!((coups(0), coups(13), coups(12)), (12, 1, 12));
        let m = avec_heure(2 | SONNE, 21);
        assert_eq!((heure_choisie(m), m & 3, m & SONNE), (21, 2, SONNE));
        assert!(sonne_a(m, 21, 0) && !sonne_a(m, 21, 10) && !sonne_a(m, 20, 0));
    }

    /// Les pieces et les montres ne se font que sur l'etabli d'horloger ; l'etabli, partout.
    #[test]
    fn l_etabli_d_horloger() {
        assert_eq!(poste_requis(MONTRE_POCHE), Some(ETABLI_HORLOGER));
        assert_eq!(poste_requis(MOUVEMENT), Some(ETABLI_HORLOGER));
        assert_eq!(poste_requis(ETABLI_HORLOGER as Id), None);
        assert_eq!(poste_requis(PIOLET), None);
        let r = crate::craft::recipes();
        for id in [RESSORT, ROUAGE, ECHAPPEMENT, CADRAN, BOITIER, VERRE_CRISTAL, MOUVEMENT, MONTRE_POCHE, MONTRE_LUNE, MONTRE_REPETITION, HORLOGE_CLOCHER as Id, AUTOMATE_FIGURE as Id, ETABLI_HORLOGER as Id] {
            assert!(r.iter().any(|x| x.out == id), "{} : pas de recette", crate::items::name(id));
        }
        assert!(signee(MONTRE_LUNE) && !signee(MOUVEMENT));
        assert_eq!(signature(MONTRE_POCHE, "Anna"), "Montre de poche signée Anna");
    }
}
