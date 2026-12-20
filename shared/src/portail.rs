//! Les portails entre pays (lot P3 du plan) : la pierre de passage dont on dresse leur cadre, le voile de chaque pays et
//! le sceau qui l'ouvre. Un cadre fait comme celui d'un torii, touche du sceau d'un pays, se remplit du voile de ce
//! pays ; quatre secondes dedans, et l'on y est. La paire de chaque portail vit au serveur (`server::portail`).
//!
//! Chaque sceau ne demande que des matieres de tous les pays (une boussole, de l'akagane, et une poignee de plumes, de
//! poudre ou de fil) : sans quoi on ne pourrait ni y aller la premiere fois, ni en revenir.
use crate::blocks::{Tile, B};
use crate::items::Id;
use crate::terre::{Terre, NATIONS};

/// La pierre de passage, apres le kaseki-ita.
pub const PASSAGE: B = crate::kaseki::END;
/// Le voile vers chaque pays : sa fiche (`terre::Nation`) dit lequel. Meta : bit 0 son axe (0 = X, 1 = Z), bit 1
/// toujours mis, comme le voile d'un torii.
pub const VOILE_JAPON: B = PASSAGE + 1;
pub const VOILE_USA: B = PASSAGE + 2;
pub const VOILE_SUISSE: B = PASSAGE + 3;
/// Fin (exclue) des blocs.
pub const END: B = PASSAGE + 4;

/// Le sceau de chaque pays, apres la poudre de braise.
pub const SCEAU_JAPON: Id = crate::kaseki::ITEMS_END;
pub const SCEAU_USA: Id = SCEAU_JAPON + 1;
pub const SCEAU_SUISSE: Id = SCEAU_JAPON + 2;
/// Fin (exclue) des objets.
pub const ITEMS_END: Id = SCEAU_JAPON + 3;

/// Les textures des pays, chargees a la demande (voir `client::pages`) : la pierre, puis les voiles et les sceaux. Un
/// pays de plus les decale : aucun monde ne les enregistre.
pub const TUILE_PASSAGE: Tile = crate::registre::PAYS;
pub const TUILE_VOILES: Tile = TUILE_PASSAGE + 1;
pub const TUILE_SCEAUX: Tile = TUILE_VOILES + (END - VOILE_JAPON);
/// Fin (exclue) des textures.
pub const TUILES_END: Tile = TUILE_SCEAUX + (ITEMS_END - SCEAU_JAPON);

/// Le bit de metadonnee d'un voile leve.
pub const LEVE: u8 = 2;

/// Le pays ou mene ce voile, si c'en est un.
#[inline]
pub fn mene(b: B) -> Option<Terre> {
    if b <= PASSAGE {
        return None;
    }
    NATIONS.iter().find(|n| n.voile == b).map(|n| n.terre)
}

/// Le pays qu'ouvre ce sceau, si c'en est un.
pub fn ouvre(id: Id) -> Option<Terre> {
    NATIONS.iter().find(|n| n.sceau == id).map(|n| n.terre)
}

/// Un voile que l'on traverse : celui d'un torii allume ou celui d'un portail.
#[inline]
pub fn voile(b: B, m: u8) -> bool {
    (b == crate::blocks::ABYSS_PORTAL && m & LEVE != 0) || mene(b).is_some()
}

/// La texture d'un bloc des portails.
pub fn tile(b: B) -> Option<Tile> {
    (PASSAGE..END).contains(&b).then(|| TUILE_PASSAGE + (b - PASSAGE))
}

/// L'image d'un sceau.
pub fn icon(id: Id) -> Option<Tile> {
    (SCEAU_JAPON..ITEMS_END).contains(&id).then(|| TUILE_SCEAUX + (id - SCEAU_JAPON))
}

pub fn name(id: Id) -> Option<&'static str> {
    Some(match id {
        x if x == PASSAGE as Id => "Pierre de passage",
        x if x == VOILE_JAPON as Id => "Voile du Japon",
        x if x == VOILE_USA as Id => "Voile des USA",
        x if x == VOILE_SUISSE as Id => "Voile de la Suisse",
        SCEAU_JAPON => "Sceau japonais",
        SCEAU_USA => "Sceau américain",
        SCEAU_SUISSE => "Sceau suisse",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self as it, Stack};

    #[test]
    fn chaque_pays_a_son_sceau_et_son_voile() {
        let mut vus = std::collections::BTreeSet::new();
        for n in NATIONS {
            assert_eq!((mene(n.voile), ouvre(n.sceau)), (Some(n.terre), Some(n.terre)));
            assert!(vus.insert(n.voile) && vus.insert(n.sceau), "un voile et un sceau a lui");
            // Le voile se traverse, luit, ne se mine pas, ne se pousse pas et ne se tient pas.
            let p = crate::props::props(n.voile).expect("sa fiche");
            assert!(!crate::blocks::solid(n.voile, LEVE) && !crate::blocks::opaque(n.voile) && crate::blocks::emit(n.voile, LEVE) == 11);
            assert!(p.hardness < 0.0 && it::place_block(n.voile).is_none());
            assert!(!matches!(crate::signal::push_kind(n.voile, LEVE), crate::signal::Push::Move));
            assert_eq!(it::max_stack(n.sceau), 1);
            assert!(crate::commands::all_items().contains(&n.sceau));
        }
        assert!(voile(crate::blocks::ABYSS_PORTAL, 2) && !voile(crate::blocks::ABYSS_PORTAL, 0) && !voile(PASSAGE, 2));
        assert!(crate::blocks::opaque(PASSAGE) && it::place_block(PASSAGE) == Some(PASSAGE));
    }

    #[test]
    fn leurs_recettes() {
        let g = |c: [it::Id; 9]| crate::craft::result(&c.map(|id| (id != 0).then(|| Stack::new(id, 1)))).map(|s| (s.id, s.n));
        let (p, a, r) = (crate::ishi::block(crate::ishi::LISSE) as Id, it::COPPER_INGOT, it::VOLT_DUST);
        assert_eq!(g([a, p, a, p, r, p, a, p, a]), Some((PASSAGE as Id, 4)));
        let (b, f) = (it::HOIBAN, it::FEATHER);
        assert_eq!(g([f, a, f, a, b, a, f, a, f]), Some((SCEAU_USA, 1)));
        assert_eq!(g([r, a, r, a, b, a, r, a, r]), Some((SCEAU_JAPON, 1)));
        let s = it::STRING;
        assert_eq!(g([s, a, s, a, b, a, s, a, s]), Some((SCEAU_SUISSE, 1)));
    }
}
