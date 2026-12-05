//! Les glaces des pays froids (E2d : les blocs de glace tassee et de glace bleue de Minecraft 26.3) :
//! - la glace tassee : neuf glaces la font ; elle ne fond pas, glisse comme la glace, ne se prend qu'au Toucher de
//!   soie ; elle dresse les colonnes de la foret de juhyo, couvre les sommets geles et les icebergs ;
//! - la glace bleue (aogori) : neuf glaces tassees la font ; plus dure, elle glisse plus encore (0,989) ; on la trouve
//!   au coeur des icebergs.
//! La calcite des pics de pierre est le hokai-seki des geodes (`ishi::HOKAI`).
use crate::blocks::B;

/// La glace tassee, apres le kensa et le shiken ; la glace bleue.
pub const ASSHUKU: B = crate::kensa::END;
pub const AOGORI: B = ASSHUKU + 1;
/// Fin (exclue).
pub const END: B = ASSHUKU + 2;

pub fn is_ice(b: B) -> bool {
    b == ASSHUKU || b == AOGORI
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{self, ICE};
    use crate::items::{self as it, Stack};

    /// E2d : la glace tassee de neuf glaces, la bleue de neuf tassees ; elles glissent, ne se prennent qu'au Toucher
    /// de soie.
    #[test]
    fn packed_ice_and_blue_ice() {
        let grid = |b: B| vec![Some(Stack::new(b as it::Id, 1)); 9];
        assert_eq!(crate::craft::result(&grid(ICE)).map(|s| (s.id, s.n)), Some((ASSHUKU as it::Id, 1)));
        assert_eq!(crate::craft::result(&grid(ASSHUKU)).map(|s| (s.id, s.n)), Some((AOGORI as it::Id, 1)));
        assert_eq!((blocks::friction(ASSHUKU), blocks::friction(AOGORI), blocks::friction(blocks::STONE)), (0.98, 0.989, 0.6));
        let mut rng = crate::util::Rng::new(3);
        assert!(it::drops(ASSHUKU, 0, &mut rng).is_empty() && it::drops(AOGORI, 0, &mut rng).is_empty());
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert_eq!(it::drops_with(AOGORI, 0, &mut rng, silk).first().map(|s| s.id), Some(AOGORI as it::Id));
        assert_eq!((it::name(ASSHUKU as it::Id), it::name(AOGORI as it::Id)), ("Glace tassée".to_string(), "Glace bleue aogōri".to_string()));
        assert!(blocks::opaque(ASSHUKU) && blocks::opaque(AOGORI));
    }
}
