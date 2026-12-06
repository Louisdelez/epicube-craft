//! L'eau dans les blocs (G5 : l'etat `waterlogged` de Minecraft 26.3, SimpleWaterloggedBlock) : un bloc ajoure ou
//! qui ne remplit pas sa case (marche, demi-bloc, cloture, muret, grille, chaine, tsuri-doro, bougie, ashiba, tana,
//! kanban, echelle, trappe, rail, feuillage, racines, lichen...) garde une source d'eau dans sa case.
//!
//! - Pose dans une source d'eau, il s'en gorge (getStateForPlacement) ; l'eau qui coule ne le remplit jamais.
//! - Le seau d'eau le remplit, le seau vide l'y reprend (BucketPickup, LiquidBlockContainer) ; a Yomi, l'eau du seau
//!   s'evapore avant.
//! - Gorge d'eau, il est une source : l'eau en coule de tous cotes comme d'une source, et ses voisines la comptent
//!   comme telle ; on y nage, on s'y noie, la lave qui le touche fige.
//! - Casse ou detruit, il laisse sa source (Level.removeBlock) ; remplace par un bloc qui ne garde pas l'eau (le
//!   demi-bloc complete en bloc plein), l'eau s'en va.
//! - L'irori et les bougies s'y eteignent et ne s'y rallument pas (CampfireBlock, AbstractCandleBlock).
//! - L'eponge kaimen l'asseche.
//! - Le monde gorge d'eau les blocs de ses ouvrages poses sous la mer (epaves, ruines, Ryugu-jo).
//!
//! L'etat se range dans le bit `WET` de la parure de la case (`Chunk::art`, voir `chunk`) : il voyage avec le
//! chunk, se sauve avec lui, et passe au client par le message de parure.
//!
//! Le corail, les umi-hotaru et le kombu restent de l'eau qui les porte, le kanju garde son propre bit : ils ne
//! passent pas par ici.
use crate::blocks::{self, Shape, B};

/// Le bit de la parure qui dit qu'une case garde son eau.
pub const WET: u64 = 1 << 63;

/// Ce bloc, dans cet etat, peut garder une source d'eau dans sa case (les blocs SimpleWaterloggedBlock de
/// Minecraft). Le demi-bloc double, plein, non.
pub fn holds(b: B, m: u8) -> bool {
    use crate::copper;
    match blocks::shape(b) {
        Shape::Slab => m & 3 < 2,
        Shape::Stairs | Shape::Fence | Shape::Pane | Shape::Wall | Shape::Ladder | Shape::Trapdoor | Shape::Sign | Shape::Shelf | Shape::Candle => true,
        Shape::Model => match blocks::model_kind(b) {
            copper::CHAIN | copper::LANTERN | copper::CHEST | copper::STATUE | copper::JUBAKO | copper::DRIPSTONE | copper::CORE => true,
            k if (copper::BUD..copper::BUD + 4).contains(&k) => true,
            copper::ROD => copper::form(b) == Some(copper::ROD),
            _ => false,
        },
        _ => {
            matches!(
                b,
                blocks::HOTARU | blocks::URUSHI_KAI | crate::goke::SUJI | blocks::HIGENE | blocks::FUKI | blocks::AKITABUKI | blocks::AKITABUKI_E | blocks::HIRUGI_NE | blocks::HIRUGI_TSURI | crate::ashiba::ASHIBA | crate::momen::HOSHI_MOMEN
            ) || crate::tamashii::is_irori(b)
                || blocks::is_chest(b)
                || crate::signal::is_rail(b)
                || crate::woods::is_leaves(b)
                || b == crate::woods::sapling(crate::woods::HIRUGI)
                || copper::form(b) == Some(copper::GRATE)
        }
    }
}

/// La forme du bloc ferme toute sa face `d` (un des six sens unitaires) : l'eau qu'il garde n'en sort pas par la,
/// et celle d'a cote n'y entre pas (canPassThroughWall). Le dessous d'un demi-bloc bas, le dos d'une marche.
pub fn closed(b: B, m: u8, d: [i32; 3]) -> bool {
    let Some(a) = (0..3).find(|&a| d[a] != 0) else { return false };
    let (u, v) = ((a + 1) % 3, (a + 2) % 3);
    let boxes = blocks::boxes_in(b, m, true, |_, _| (blocks::AIR, 0));
    let touching: Vec<_> = boxes.iter().filter(|bx| if d[a] < 0 { bx[a] <= 0.001 } else { bx[a + 3] >= 0.999 }).collect();
    // La face est fermee si chacun de seize points, au milieu de ses seize carres, est couvert.
    (0..16).all(|k| {
        let (su, sv) = ((k % 4) as f32 * 0.25 + 0.125, (k / 4) as f32 * 0.25 + 0.125);
        touching.iter().any(|bx| bx[u] <= su && su <= bx[u + 3] && bx[v] <= sv && sv <= bx[v + 3])
    })
}

/// Ce que l'eau eteint en le gorgeant : l'irori allume (meta 1) et les bougies allumees.
pub fn lit(b: B, m: u8) -> bool {
    (crate::tamashii::is_irori(b) && m & 1 == 1) || (blocks::is_candle(b) && m & blocks::CANDLE_LIT != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_keeps_its_water() {
        let stairs = crate::woods::stairs(0);
        let slab = crate::woods::slab(0);
        let fence = crate::woods::fence(0);
        assert!(holds(stairs, 0) && holds(slab, 0) && holds(slab, 1) && !holds(slab, 2), "demi-bloc simple, pas double");
        assert!(holds(fence, 0) && holds(blocks::LANTERN, 0) && holds(blocks::IRON_CHAIN, 0) && holds(blocks::CHEST, 0));
        assert!(holds(crate::ashiba::ASHIBA, 0) && holds(crate::tamashii::IRORI, 0) && holds(blocks::HIGENE, 0));
        assert!(holds(crate::woods::leaves(0), 0) && holds(blocks::ROPE_LADDER, 0));
        for b in [blocks::STONE, blocks::DIRT, blocks::AIR, blocks::WATER, blocks::TORCH, blocks::TSUTA, blocks::RYU_TAMA, blocks::SAND] {
            assert!(!holds(b, 0), "{b} ne garde pas l'eau");
        }
        assert!(lit(crate::tamashii::IRORI, 1) && !lit(crate::tamashii::IRORI, 0));
        // Le demi-bloc du bas ferme son dessous, pas ses cotes ; celui du haut, son dessus.
        assert!(closed(slab, 0, [0, -1, 0]) && !closed(slab, 0, [0, 1, 0]) && !closed(slab, 0, [1, 0, 0]));
        assert!(closed(slab, 1, [0, 1, 0]) && !closed(slab, 1, [0, -1, 0]));
        assert!(!closed(fence, 0, [1, 0, 0]) && !closed(blocks::LANTERN, 0, [0, -1, 0]));
    }
}
