//! La kajiba, la forge (la table de forgeron de Minecraft 26.3 : SmithingTableBlock, SmithingMenu,
//! SmithingTransformRecipe et le gabarit d'amelioration en netherite) :
//! - trois cases : le gabarit, la piece a forger, le metal ajoute ;
//! - le gabarit du tamahagane, un lingot de tamahagane et une piece de diamant (outil, arme, hoko, piece d'armure,
//!   bajo) donnent la meme piece en tamahagane : elle garde ses enchantements, sa parure et son usure (la meme
//!   perte de points, sur une resistance plus grande) ; le gabarit, le lingot et la piece s'en vont ;
//! - le gabarit se trouve dans les coffres des forteresses de Yomi ; il se recopie a l'etabli : sept diamants
//!   autour de lui, de la roche de Yomi dessous, deux gabarits.
use crate::items::{self, armor_id, hoko_id, tool_id, Id, Stack, TAMAHAGANE, TAMA_GABARIT};

/// La piece de tamahagane que donne une piece de diamant.
pub fn upgrade(id: Id) -> Option<Id> {
    for kind in 0..5u8 {
        if id == tool_id(kind, 3) {
            return Some(tool_id(kind, 4));
        }
    }
    for slot in 0..4u8 {
        if id == armor_id(slot, 4) {
            return Some(armor_id(slot, 5));
        }
    }
    match id {
        x if x == hoko_id(3) => Some(hoko_id(4)),
        items::BAJO_DIAMOND => Some(items::BAJO_TAMAHAGANE),
        items::OMUGAI_YOROI_DIAMOND => Some(items::OMUGAI_YOROI_TAMAHAGANE),
        _ => None,
    }
}

/// Ce que forge la kajiba avec ce gabarit, cette piece et ce metal.
pub fn result(template: Option<Stack>, base: Option<Stack>, addition: Option<Stack>) -> Option<Stack> {
    let (t, b, a) = (template?, base?, addition?);
    // Un gabarit maki-e laque son motif (voir `makie`).
    if crate::makie::pattern_of(t.id).is_some() {
        return crate::makie::smith(t, b, a);
    }
    if t.id != TAMA_GABARIT || a.id != TAMAHAGANE {
        return None;
    }
    let out = upgrade(b.id)?;
    // La meme perte de points (SmithingTransformRecipe copie les composants, l'usure comprise).
    let lost = items::max_dur(b.id).saturating_sub(b.dur);
    Some(Stack { id: out, n: 1, dur: items::max_dur(out).saturating_sub(lost).max(1), ench: b.ench, art: b.art, name: b.name, rights: b.rights, plus: b.plus })
}

/// La case `k` de la kajiba (0 le gabarit, 1 la piece, 2 le metal) accepte-t-elle cet objet ?
pub fn accepts(k: u8, id: Id) -> bool {
    match k {
        0 => id == TAMA_GABARIT || crate::makie::pattern_of(id).is_some(),
        1 => upgrade(id).is_some() || crate::makie::trimmable(id),
        2 => id == TAMAHAGANE || crate::makie::material_of(id).is_some(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ench::{Ench, SHARPNESS, UNBREAKING};
    use crate::items::{PICK, SWORD};

    #[test]
    fn the_forge_turns_diamond_into_tamahagane_and_keeps_its_story() {
        let sword = Stack { ench: Ench::NONE.with(SHARPNESS, 3).with(UNBREAKING, 2), dur: items::max_dur(tool_id(SWORD, 3)) - 100, ..Stack::new(tool_id(SWORD, 3), 1) };
        let out = result(Some(Stack::new(TAMA_GABARIT, 1)), Some(sword), Some(Stack::new(TAMAHAGANE, 3))).unwrap();
        assert_eq!(out.id, tool_id(SWORD, 4));
        assert_eq!(out.ench, sword.ench);
        assert_eq!(items::max_dur(out.id) - out.dur, 100);
        // Il faut le gabarit et le lingot ; une piece de fer ne s'ameliore pas.
        assert!(result(None, Some(sword), Some(Stack::new(TAMAHAGANE, 1))).is_none());
        assert!(result(Some(Stack::new(TAMA_GABARIT, 1)), Some(sword), Some(Stack::new(items::DIAMOND, 1))).is_none());
        assert!(result(Some(Stack::new(TAMA_GABARIT, 1)), Some(Stack::new(tool_id(PICK, 2), 1)), Some(Stack::new(TAMAHAGANE, 1))).is_none());
        // Les armures, le hoko et le bajo aussi.
        assert_eq!(upgrade(armor_id(1, 4)), Some(armor_id(1, 5)));
        assert_eq!(upgrade(hoko_id(3)), Some(hoko_id(4)));
        assert_eq!(upgrade(items::BAJO_DIAMOND), Some(items::BAJO_TAMAHAGANE));
        assert!(accepts(0, TAMA_GABARIT) && accepts(1, tool_id(PICK, 3)) && accepts(2, TAMAHAGANE) && !accepts(1, TAMAHAGANE));
        // L'etabli ne forge plus le tamahagane ; il recopie le gabarit.
        let mut g = vec![None; 9];
        g[1] = Some(Stack::new(TAMAHAGANE, 1));
        g[4] = Some(Stack::new(tool_id(PICK, 3), 1));
        assert!(crate::craft::result(&g).is_none());
        let d = Some(Stack::new(items::DIAMOND, 1));
        let g = vec![d, Some(Stack::new(TAMA_GABARIT, 1)), d, d, Some(Stack::new(crate::blocks::ABYSS_ROCK as Id, 1)), d, d, d, d];
        assert_eq!(crate::craft::result(&g), Some(Stack::new(TAMA_GABARIT, 2)));
    }
}
