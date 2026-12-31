//! Les fours (le ro, « foyer ») de Minecraft 26.3 : FurnaceBlock, SmokerBlock, BlastFurnaceBlock :
//! - le **kamado** (le four) cuit tout ce qui se cuit ;
//! - le **shichirin** (le fumoir) ne cuit que la cuisine, deux fois plus vite, et brule d'autant ;
//! - tous deux regardent qui les pose ; allumes, ils eclairent (13).
//!
//! Aucun ne fond le metal ni le verre : c'est l'affaire des vrais fours, faits de pieces (docs/plan-science/03-chimie.md).
use crate::blocks::{B, FURNACE, SMOKER};
use crate::items::Id;

/// Meta : bit 0, allume ; bits 1-2, le sens (l'indice de `signal::DIRS4` vers lequel il regarde), compte a partir
/// du sud (+z) pour que les fours d'avant, a la meta 0, gardent leur facade.
pub const LIT: u8 = 1;

pub fn is_oven(b: B) -> bool {
    matches!(b, FURNACE | SMOKER) || crate::apport::machine_de(b)
}

/// Ce que le four ou la machine `b` fait de `id` : l'objet, combien, et en combien de secondes du monde (avant `speed`).
pub fn donne(b: B, id: Id) -> Option<(Id, u8, f64)> {
    if crate::apport::machine_de(b) {
        return crate::usa::machines::recette(b, id).map(|r| (r.sort, r.n, r.temps));
    }
    if !cooks(b, id) {
        return None;
    }
    crate::craft::smelt(id).map(|x| (x, 1, crate::temps::cuisson(id)))
}

pub fn facing(m: u8) -> usize {
    (((m >> 1) & 3) ^ 2) as usize
}

pub fn meta(facing: usize, lit: bool) -> u8 {
    (((facing as u8) ^ 2) & 3) << 1 | lit as u8
}

/// La face (dans l'ordre des cubes : +X, -X, +Y, -Y, +Z, -Z) de sa facade.
pub fn front(m: u8) -> usize {
    [0, 1, 4, 5][facing(m)]
}

/// Ce qu'un clic rapide y range : les fours prennent tout ce qui se cuit, une machine ce qu'elle travaille.
pub fn accepte(b: B, id: Id) -> bool {
    if crate::apport::machine_de(b) { cooks(b, id) } else { crate::craft::smelt(id).is_some() }
}

/// Les secondes que prend ce qu'il travaille.
pub fn duree(b: B, entre: Option<Id>) -> f64 {
    if b == crate::apport::DERRICK {
        return crate::usa::machines::POMPE_TEMPS;
    }
    entre.and_then(|i| donne(b, i)).map_or(crate::temps::HEURE, |r| r.2)
}

/// Ce que le four `b` accepte de cuire.
pub fn cooks(b: B, id: Id) -> bool {
    if crate::apport::machine_de(b) {
        return crate::usa::machines::recette(b, id).is_some();
    }
    crate::craft::smelt(id).is_some()
        && match b {
            SMOKER => crate::craft::grills(id),
            _ => true,
        }
}

/// Sa vitesse : le shichirin cuit (et brule) deux fois plus vite.
pub fn speed(b: B) -> f64 {
    if b == FURNACE || crate::apport::machine_de(b) {
        1.0
    } else {
        2.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self, RAW_IRON};

    #[test]
    fn ovens_face_their_maker_and_pick_their_fare() {
        // Les fours d'avant (meta 0, eteints ou allumes) gardent leur facade au sud (+Z, face 4).
        assert_eq!((front(0), front(LIT)), (4, 4));
        for d in 0..4 {
            for lit in [false, true] {
                let m = meta(d, lit);
                assert_eq!((facing(m), m & LIT == LIT), (d, lit));
            }
        }
        assert_eq!(front(meta(0, false)), 0);
        assert_eq!(front(meta(3, true)), 5);
        // Le kamado cuit la viande et l'argile, le shichirin la viande seule ; ni l'un ni l'autre ne fond le fer ou le sable.
        assert!(cooks(FURNACE, items::RAW_MEAT) && cooks(FURNACE, items::NENDO_BALL));
        assert!(cooks(SMOKER, items::RAW_MEAT) && !cooks(SMOKER, items::NENDO_BALL));
        for id in [RAW_IRON, crate::blocks::IRON_ORE as Id, crate::blocks::SAND as Id, items::TOOL_BASE + items::PICK as Id * 4 + 2] {
            assert!(!cooks(FURNACE, id) && !cooks(SMOKER, id), "{}", items::name(id));
        }
        assert_eq!((speed(FURNACE), speed(SMOKER)), (1.0, 2.0));
    }
}
