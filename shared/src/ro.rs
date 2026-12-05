//! Les fours (le ro, « foyer ») de Minecraft 26.3 : FurnaceBlock, SmokerBlock, BlastFurnaceBlock :
//! - le **kamado** (le four) cuit tout ce qui se cuit ;
//! - le **shichirin** (le fumoir) ne cuit que la cuisine, deux fois plus vite, et brule d'autant ;
//! - le **tatara** (le haut fourneau, le four a fer japonais) ne fond que les minerais, les metaux bruts et les
//!   outils, armes et armures de metal, deux fois plus vite, et brule d'autant ;
//! - tous trois regardent qui les pose ; allumes, ils eclairent (13).
use crate::blocks::{B, FURNACE, SMOKER, TATARA};
use crate::items::Id;

/// Meta : bit 0, allume ; bits 1-2, le sens (l'indice de `signal::DIRS4` vers lequel il regarde), compte a partir
/// du sud (+z) pour que les fours d'avant, a la meta 0, gardent leur facade.
pub const LIT: u8 = 1;

pub fn is_oven(b: B) -> bool {
    matches!(b, FURNACE | SMOKER | TATARA)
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

/// Ce que le tatara fond (les recettes `blasting` de Minecraft) : les minerais et les metaux bruts, les debris de
/// satetsu, et les outils, armes et armures de fer, d'or et d'akagane.
pub fn blasts(id: Id) -> bool {
    use crate::blocks::{COAL_ORE, COPPER_ORE, DIAMOND_ORE, GOLD_ORE, GUNJO_ORE, IRON_ORE, SATETSU, VOLT_ORE};
    use crate::items::{RAW_COPPER, RAW_GOLD, RAW_IRON};
    let ores = [IRON_ORE, GOLD_ORE, COPPER_ORE, COAL_ORE, DIAMOND_ORE, VOLT_ORE, GUNJO_ORE, SATETSU, crate::maizokin::MAIZOKIN];
    ores.iter().any(|o| *o as Id == id) || matches!(id, RAW_IRON | RAW_GOLD | RAW_COPPER) || crate::craft::nugget_of(id).is_some()
}

/// Ce que le four `b` accepte de cuire.
pub fn cooks(b: B, id: Id) -> bool {
    crate::craft::smelt(id).is_some()
        && match b {
            SMOKER => crate::craft::grills(id),
            TATARA => blasts(id),
            _ => true,
        }
}

/// Sa vitesse : le shichirin et le tatara cuisent (et brulent) deux fois plus vite.
pub fn speed(b: B) -> f64 {
    if b == FURNACE {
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
        // Le tatara fond le fer brut et les outils de fer, pas la viande ; le shichirin, l'inverse ; le kamado, tout.
        assert!(cooks(TATARA, RAW_IRON) && cooks(TATARA, crate::blocks::IRON_ORE as Id) && !cooks(TATARA, items::RAW_MEAT));
        assert!(cooks(TATARA, items::TOOL_BASE + items::PICK as Id * 4 + 2));
        assert!(!cooks(TATARA, crate::blocks::SAND as Id) && cooks(FURNACE, crate::blocks::SAND as Id));
        assert!(cooks(SMOKER, items::RAW_MEAT) && !cooks(SMOKER, RAW_IRON));
        assert!(cooks(FURNACE, items::RAW_MEAT) && cooks(FURNACE, RAW_IRON));
        assert_eq!((speed(FURNACE), speed(SMOKER), speed(TATARA)), (1.0, 2.0, 2.0));
    }
}
