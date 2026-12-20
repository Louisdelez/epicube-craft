//! Les vetements d'Amerique : chacun tient la place d'une piece d'armure, protege un peu, et rend un service. Ils ne
//! valent jamais une armure de metal : on choisit entre le service et la protection.
use crate::apport::*;
use crate::items::{Id, Slot, BODY, FEET, HEAD, LEATHER, LEGS};

/// (la case ou il se porte, ses points d'armure).
pub fn habit(id: Id) -> Option<(u8, f64)> {
    Some(match id {
        CHAPEAU => (HEAD, 1.0),
        MANTEAU_BISON => (BODY, 3.0),
        IMPERMEABLE => (BODY, 2.0),
        MANTEAU_PLUIE => (BODY, 2.0),
        SALOPETTE => (LEGS, 2.0),
        SANTIAGS => (FEET, 1.0),
        _ => return None,
    })
}

/// Ce qui le raccommode a l'enclume.
pub fn raccommode(id: Id) -> Option<Id> {
    Some(match id {
        CHAPEAU | SANTIAGS => LEATHER,
        MANTEAU_BISON => CUIR_BISON,
        IMPERMEABLE | MANTEAU_PLUIE => TOILE_CIREE,
        SALOPETTE => crate::dyes::wool(crate::dyes::BLUE) as Id,
        _ => return None,
    })
}

fn porte(tenue: &[Slot], id: Id) -> bool {
    tenue.iter().flatten().any(|s| s.id == id)
}

/// Le manteau de bison tient chaud comme le cuir : qui le porte ne gele pas.
pub fn chaud(tenue: &[Slot]) -> bool {
    porte(tenue, MANTEAU_BISON) || porte(tenue, MANTEAU_PLUIE)
}

/// Le manteau de pluie porte sur la neige poudreuse et n'y ralentit pas.
pub fn pied_leger(tenue: &[Slot]) -> bool {
    porte(tenue, MANTEAU_PLUIE)
}

/// La part de la fatigue qui reste, selon la tenue : le chapeau a large bord de moitie au grand soleil d'un pays chaud,
/// l'impermeable de moitie sous la pluie ou dans l'eau.
pub fn fatigue(tenue: &[Slot], soleil: bool, mouille: bool) -> f64 {
    if (soleil && porte(tenue, CHAPEAU)) || (mouille && (porte(tenue, IMPERMEABLE) || porte(tenue, MANTEAU_PLUIE))) {
        0.5
    } else {
        1.0
    }
}

/// La part de la fatigue du travail (casser un bloc) : la salopette la divise par deux.
pub fn labeur(tenue: &[Slot]) -> f64 {
    if porte(tenue, SALOPETTE) { 0.5 } else { 1.0 }
}

/// Des santiags aux pieds, la monture va plus vite.
pub fn eperons(tenue: &[Slot]) -> f64 {
    if porte(tenue, SANTIAGS) { 1.15 } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items;

    #[test]
    fn chaque_vetement_rend_son_service() {
        let mut mine: [Slot; 4] = [None; 4];
        assert_eq!((fatigue(&mine, true, true), labeur(&mine), eperons(&mine), chaud(&mine)), (1.0, 1.0, 1.0, false));
        for id in [CHAPEAU, MANTEAU_BISON, SALOPETTE, SANTIAGS] {
            let case = items::wear_slot(id).unwrap() as usize;
            assert!(mine[case].is_none(), "un vetement par case");
            assert!(items::max_dur(id) > 0 && items::max_stack(id) == 1 && items::repair_item(id).is_some());
            mine[case] = Some(items::Stack::new(id, 1));
        }
        assert!(crate::kori::warm(&mine));
        assert_eq!((fatigue(&mine, true, false), fatigue(&mine, false, true), labeur(&mine), eperons(&mine)), (0.5, 1.0, 0.5, 1.15));
        mine[items::BODY as usize] = Some(items::Stack::new(IMPERMEABLE, 1));
        assert!(!crate::kori::warm(&mine) && fatigue(&mine, false, true) == 0.5);
        // Jamais mieux qu'une armure de fer.
        let (points, ..) = items::defense(&mine);
        let fer: Vec<Slot> = (0..4).map(|k| Some(items::Stack::new(items::armor_id(k, 2), 1))).collect();
        assert!(points < items::defense(&fer).0 / 2.0);
    }
}
