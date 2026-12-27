//! Le pays d'un lieu de la vraie Terre (lot G1 de `docs/plan-terre/09-pays-et-astral.md`) : les frontieres (`nations`),
//! lues une fois pour le jeu et pour le serveur, et la fiche de ceux que le jeu connait.
use super::nations::Nations;
use crate::terre::{Nation, NATIONS};
use std::sync::OnceLock;

const FICHIER: &[u8] = include_bytes!("../../../client/carte/pays.bin");
static LUS: OnceLock<Option<(Nations, Vec<Option<&'static Nation>>)>> = OnceLock::new();

fn lire() -> &'static Option<(Nations, Vec<Option<&'static Nation>>)> {
    LUS.get_or_init(|| {
        let brut = miniz_oxide::inflate::decompress_to_vec(FICHIER).ok()?;
        let n = Nations::lire(&brut)?;
        let fiches = n.noms.iter().map(|nom| NATIONS.iter().find(|f| f.frontiere == nom)).collect();
        Some((n, fiches))
    })
}

/// Les frontieres ; le premier appel les lit (un dixieme de seconde).
pub fn frontieres() -> Option<&'static Nations> {
    lire().as_ref().map(|v| &v.0)
}

/// La fiche du pays de ce lieu, si le jeu en a une.
pub fn nation(lat: f64, lon: f64) -> Option<&'static Nation> {
    let (n, fiches) = lire().as_ref()?;
    *fiches.get(n.numero(lat, lon) as usize)?
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre;

    #[test]
    fn chaque_pays_du_jeu_a_ses_vraies_frontieres() {
        let n = frontieres().expect("les frontieres se lisent");
        for f in NATIONS {
            assert!(n.noms.iter().any(|x| x == f.frontiere), "{}", f.nom);
            assert_eq!(nation(f.foyer.0, f.foyer.1).map(|x| x.terre), Some(f.terre), "{}", f.nom);
        }
        for (la, lo, t) in [(46.0207, 7.7491, terre::SUISSE), (35.68, 139.69, terre::JAPON), (61.2, -149.9, terre::USA), (21.3, -157.85, terre::USA)] {
            assert_eq!(nation(la, lo).map(|x| x.terre), Some(t));
        }
        for (la, lo) in [(48.85, 2.35), (43.65, -79.38), (0.0, -30.0)] {
            assert!(nation(la, lo).is_none());
        }
    }
}
