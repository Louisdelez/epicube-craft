//! Le palais de Ryūgū (D15b) : la pierre de Ryūgū, ses briques et sa pierre sombre (la prismarine, les briques de
//! prismarine et la prismarine sombre de Minecraft 26.3, familles de `ishi`), et la lanterne de Ryūgū (la lanterne
//! marine, SeaLanternBlock) :
//! - quatre éclats de Ryūgū en carré font la pierre, neuf les briques, huit autour d'une teinture noire la pierre
//!   sombre ; quatre éclats aux coins et cinq perles de Ryūgū, la lanterne ;
//! - la lanterne luit (15) ; cassée, elle rend deux ou trois perles (la Fortune en ajoute, cinq au plus), elle-même
//!   au Toucher de soie.
use crate::blocks::B;

/// La lanterne de Ryūgū, apres les pierres de Ryūgū.
pub const TORO: B = crate::ishi::END6;
/// Fin (exclue).
pub const END: B = TORO + 1;

/// Ce que rend la lanterne cassee sans Toucher de soie : deux ou trois perles, plus de zero a `fortune`, cinq au
/// plus (la table `blocks/sea_lantern`).
pub fn lantern_pearls(rng: &mut crate::util::Rng, fortune: i32) -> u8 {
    let n = rng.range(2, 4) as i32 + if fortune > 0 { rng.range(0, fortune + 1) as i32 } else { 0 };
    n.clamp(1, 5) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ishi::{self, RYUGU, RYUGU_BRIQUES, RYUGU_SOMBRE};
    use crate::items::{self as it, Id, Stack};

    /// D15b : les familles de Ryūgū, leurs recettes, la tailleuse, la lanterne qui luit et rend ses perles.
    #[test]
    fn the_ryugu_stones_and_lantern() {
        assert_eq!(ishi::block(RYUGU), crate::sango::END);
        assert_eq!(ishi::id(RYUGU, ishi::WALL).map(|b| b - ishi::START6), Some(3));
        assert_eq!(ishi::id(RYUGU_BRIQUES, ishi::WALL), None);
        assert_eq!(ishi::id(RYUGU_SOMBRE, ishi::STAIRS).map(|b| b - ishi::START6), Some(10));
        assert_eq!(it::name(ishi::block(RYUGU_SOMBRE) as Id), "Pierre de Ryūgū sombre");
        assert_eq!(it::name(TORO as Id), "Lanterne de Ryūgū");
        assert_eq!(crate::blocks::emit(TORO, 0), 15);
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (k, t) = (it::RYUGU_KAKERA, it::RYUGU_TAMA);
        assert_eq!(crate::craft::result(&grid([k, k, 0, k, k, 0, 0, 0, 0])).map(|s| s.id), Some(ishi::block(RYUGU) as Id));
        assert_eq!(crate::craft::result(&grid([k; 9])).map(|s| s.id), Some(ishi::block(RYUGU_BRIQUES) as Id));
        let ink = crate::dyes::dye(crate::dyes::BLACK);
        assert_eq!(crate::craft::result(&grid([k, k, k, k, ink, k, k, k, k])).map(|s| s.id), Some(ishi::block(RYUGU_SOMBRE) as Id));
        assert_eq!(crate::craft::result(&grid([k, t, k, t, t, t, k, t, k])).map(|s| s.id), Some(TORO as Id));
        // La tailleuse : la pierre en demi-blocs, marches et muret ; les briques sans muret.
        assert_eq!(crate::ishikiri::cuts(ishi::block(RYUGU) as Id).len(), 3);
        assert_eq!(crate::ishikiri::cuts(ishi::block(RYUGU_BRIQUES) as Id).len(), 2);
        // La lanterne : deux ou trois perles, cinq au plus a la Fortune, elle-meme au Toucher de soie.
        let mut rng = crate::util::Rng::new(3);
        for _ in 0..50 {
            let n = it::drops_by(TORO, 0, &mut rng, crate::ench::Ench::NONE, None);
            assert!(n.len() == 1 && n[0].id == t && (2..=3).contains(&n[0].n));
            assert!((1..=5).contains(&lantern_pearls(&mut rng, 3)));
        }
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert_eq!(it::drops_by(TORO, 0, &mut rng, silk, None), vec![Stack::new(TORO as Id, 1)]);
    }
}
