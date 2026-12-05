//! Le maizōkin, les koban enfouis des montagnes (E4 : le minerai d'emeraude de Minecraft 26.3, `ore_emerald`) :
//! - la legende veut que des seigneurs aient cache leur or dans la roche des monts ; on y trouve des koban, la
//!   monnaie des villages : le maizōkin en rend un (la Fortune en donne davantage), et 3 a 7 points d'experience ;
//! - il veut une pioche de fer (3 de durete, 4,5 dans l'ardoise, dont il garde alors la teinte : meta bit 0) ; au
//!   Toucher de soie, il se rend lui-meme ; au four, il donne un koban ;
//! - on ne le trouve que dans les montagnes : cent essais par chunk de filons de trois, en trapeze de 48 a 544 (de
//!   −16 a 480 dans Minecraft), la ou est la pierre.
use crate::blocks::B;

/// Le maizōkin, apres les glaces.
pub const MAIZOKIN: B = crate::kori::END;
/// Fin (exclue).
pub const END: B = MAIZOKIN + 1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self, Stack, KOBAN};
    use crate::util::Rng;

    /// E4 : le maizōkin rend un koban, se garde au Toucher de soie, veut une pioche de fer, se fond.
    #[test]
    fn buried_koban() {
        let mut rng = Rng::new(3);
        assert_eq!(items::drops(MAIZOKIN, 0, &mut rng), vec![Stack::new(KOBAN, 1)]);
        assert_eq!(items::drops_with(MAIZOKIN, 1, &mut rng, crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1)), vec![Stack::new(MAIZOKIN as items::Id, 1)]);
        assert!((0..50).all(|_| (3..=7).contains(&items::block_xp(MAIZOKIN, 0, &mut rng))));
        let (stone, iron) = (Some(items::tool_id(items::PICK, 1)), Some(items::tool_id(items::PICK, 2)));
        assert!(!items::can_harvest(MAIZOKIN, stone) && items::can_harvest(MAIZOKIN, iron));
        assert_eq!(crate::craft::smelt(MAIZOKIN as items::Id), Some(KOBAN));
        assert_eq!(items::name(MAIZOKIN as items::Id), "Maizōkin");
        assert!(crate::blocks::tile(MAIZOKIN, 0, 0) != crate::blocks::tile(MAIZOKIN, 1, 0));
    }
}
