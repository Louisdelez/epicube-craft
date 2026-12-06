//! Le hachi, le pot de bonsai (D16a : FlowerPotBlock de Minecraft 26.3) : trois tuiles kawara en V font un hachi,
//! qui se pose partout et se casse d'un coup. Vide, il prend la plante qu'on y met (une jeune pousse, une fleur, un
//! champignon, une fougere, un buisson sec, un cactus, du bambou, un satsuki) ; garni, une main sans plante la
//! reprend (elle va dans l'inventaire), une autre plante n'y fait rien. Casse, il rend son pot et sa plante.
//!
//! Meta : 0 vide, sinon le rang de sa plante dans `plants()` plus un.
use crate::blocks::{self, t, Piece, B, BAMBOO, BENITENGU, CACTUS, FLOWER, KAREKI, ONIBI, REISHI, SAPLING, SATSUKI, SATSUKI_HANA, SHIITAKE, WARABI};

/// Le hachi, apres la funki-ishi.
pub const HACHI: B = crate::kanketsu::END;
/// Fin (exclue).
pub const END: B = HACHI + 1;

/// Les plantes qu'il prend, dans l'ordre de leur meta (on n'en ajoute qu'a la fin).
pub fn plants() -> Vec<B> {
    use crate::woods::{self, HINOKI, KAEDE, KEYAKI, KUSU, MATSU, SHIRAKABA, SUGI, YANAGI};
    let mut v = vec![SAPLING];
    v.extend([HINOKI, SUGI, SHIRAKABA, KUSU, MATSU, KEYAKI, woods::HIRUGI, YANAGI, KAEDE].map(woods::sapling));
    v.push(FLOWER);
    v.extend((0..crate::flowers::COUNT).map(|k| crate::flowers::START + k as B));
    v.extend([SHIITAKE, BENITENGU, ONIBI, REISHI, WARABI, KAREKI, CACTUS, BAMBOO, SATSUKI, SATSUKI_HANA]);
    // G8 : les champignons et les racines de Yomi (crimson_fungus, warped_fungus, crimson_roots, warped_roots).
    use crate::yomi;
    v.extend([yomi::KURENAI_TAKE, yomi::ASAGI_TAKE, yomi::KURENAI_NE, yomi::ASAGI_NE]);
    v
}

/// La meta d'un hachi garni de `b`, si `b` y va.
pub fn meta_of(b: B) -> Option<u8> {
    plants().iter().position(|p| *p == b).map(|k| k as u8 + 1)
}

/// La plante d'un hachi.
pub fn plant(m: u8) -> Option<B> {
    (m > 0).then(|| plants().get(m as usize - 1).copied()).flatten()
}

/// Sa boite : le pot (FlowerPotBlock.SHAPE).
pub const POT: [f32; 6] = [5.0 / 16.0, 0.0, 5.0 / 16.0, 11.0 / 16.0, 6.0 / 16.0, 11.0 / 16.0];

/// Ses pieces a dessiner : le pot de terre cuite, sa terre, et sa plante (en croix, sauf le cactus et le bambou).
pub fn parts(m: u8) -> Vec<Piece> {
    let s = |v: [f32; 6]| v.map(|k| k / 16.0);
    let mut v: Vec<Piece> = vec![(POT, [t::HACHI, t::HACHI, t::HACHI + 1, t::HACHI, t::HACHI, t::HACHI], false)];
    match plant(m) {
        None => {}
        Some(CACTUS) => v.push((s([6.0, 5.0, 6.0, 10.0, 13.0, 10.0]), std::array::from_fn(|f| blocks::tile(CACTUS, 0, f)), false)),
        Some(BAMBOO) => {
            v.push((s([7.0, 5.0, 7.0, 9.0, 16.0, 9.0]), [t::TAKE0 + 15; 6], false));
            v.push((s([3.0, 9.0, 8.0, 13.0, 16.0, 8.0]), [t::TAKE0 + 14; 6], true));
        }
        Some(p) => v.push((s([3.0, 5.0, 3.0, 13.0, 16.0, 13.0]), [blocks::tile(p, 0, 0); 6], true)),
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16a : les plantes et leurs metas ; ce qui va au pot ; le pot et sa plante a la casse ; la recette.
    #[test]
    fn the_hachi_holds_a_plant() {
        let all = plants();
        assert!(all.len() < 255);
        let mut seen = all.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), all.len(), "chaque plante une fois");
        for b in all.iter().copied() {
            assert_eq!(plant(meta_of(b).unwrap()), Some(b));
        }
        assert_eq!(meta_of(SAPLING), Some(1));
        assert_eq!(meta_of(blocks::STONE), None);
        assert_eq!(meta_of(crate::flowers::HIMAWARI), None, "les grandes fleurs n'y vont pas");
        assert_eq!(plant(0), None);
        assert_eq!(parts(0).len(), 1);
        assert_eq!(parts(meta_of(CACTUS).unwrap())[1].2, false);
        assert!(parts(meta_of(FLOWER).unwrap())[1].2);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(HACHI as Id), "Hachi");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let k = it::KAWARA_HEN;
        assert_eq!(crate::craft::result(&grid([k, 0, k, 0, k, 0, 0, 0, 0])).map(|s| s.id), Some(HACHI as Id));
        let mut rng = crate::util::Rng::new(2);
        let m = meta_of(SHIITAKE).unwrap();
        assert_eq!(it::drops_by(HACHI, m, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(HACHI as Id, 1), Stack::new(SHIITAKE as Id, 1)]);
        assert_eq!(it::drops_by(HACHI, 0, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(HACHI as Id, 1)]);
    }
}
