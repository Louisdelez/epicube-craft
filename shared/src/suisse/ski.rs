//! Les raquettes, les skis et la luge de la Suisse (lot M9). La neige profonde des montagnes retient le pas (A11) ; les
//! raquettes portent dessus ; les skis y glissent comme sur la glace et filent dans la pente ; la luge est une barque
//! des neiges, a deux places, qui avance aussi sur la glace.
//!
//! Le joueur porte lui-meme son corps : ces regles se calculent chez lui, et la descente reste fluide quel que soit le
//! retard du reseau.
use crate::apport::{LUGE, RAQUETTES, SKIS, SKIS_LAQUES};
use crate::blocks::{B, SNOW_BLOCK, SNOW_LAYER};
use crate::items::{Id, Slot, FEET};

/// Ce qu'on a aux pieds.
pub fn aux_pieds(tenue: &[Slot]) -> Option<Id> {
    tenue.get(FEET as usize).copied().flatten().map(|s| s.id)
}

/// De la neige sous les pieds : la couche (`m` : son epaisseur moins un) ou le bloc.
pub fn neige(b: B) -> bool {
    matches!(b, SNOW_LAYER | SNOW_BLOCK)
}

/// La neige profonde : un bloc de neige, ou une couche de quatre epaisseurs et plus.
pub fn profonde(b: B, m: u8) -> bool {
    b == SNOW_BLOCK || b == SNOW_LAYER && m >= 3
}

/// Ce que le sol retient du pas, de 0 a 1, sur la neige d'un monde de montagne. Sans rien aux pieds, la neige
/// profonde ralentit ; les raquettes portent ; les skis, qui filent sur la neige, sont lourds hors d'elle.
pub fn pas(tenue: &[Slot], sous: B, m: u8) -> f32 {
    match aux_pieds(tenue) {
        Some(SKIS) if neige(sous) || crate::suisse::montagne::glace(sous) => 1.7,
        // Laques d'urushi, ils sont les plus rapides (X36).
        Some(SKIS_LAQUES) if neige(sous) || crate::suisse::montagne::glace(sous) => 2.1,
        Some(SKIS | SKIS_LAQUES) => 0.45,
        Some(RAQUETTES) if profonde(sous, m) => 1.0,
        Some(RAQUETTES) => 0.9,
        _ if profonde(sous, m) => 0.6,
        _ => 1.0,
    }
}

/// La glissance du sol : les skis glissent sur la neige comme sur la glace. Les crampons tiennent sur la glace.
pub fn friction(sous: B, tenue: &[Slot]) -> f32 {
    let skis = aux_pieds(tenue).filter(|x| matches!(*x, SKIS | SKIS_LAQUES));
    if skis.is_some() && (neige(sous) || crate::suisse::montagne::glace(sous)) {
        if skis == Some(SKIS_LAQUES) { 0.988 } else { 0.985 }
    } else {
        crate::suisse::montagne::friction(sous, tenue)
    }
}

/// La glissance de la luge : elle file sur la neige et la glace, frotte sur le reste. None : le frottement des barques.
pub fn luge(sous: B) -> Option<f64> {
    if neige(sous) {
        Some(0.985)
    } else if crate::suisse::montagne::glace(sous) {
        Some(0.99)
    } else {
        None
    }
}

/// Ce qui se porte aux pieds.
pub fn habit(id: Id) -> Option<(u8, f64)> {
    matches!(id, RAQUETTES | SKIS | SKIS_LAQUES).then_some((FEET, 1.0))
}

pub fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::craft::add;
    use crate::items::{IRON_INGOT as I, STICK as S, STRING as F};
    use crate::woods as w;
    // Le frene fait les skis et la luge ; les raquettes sont tressees de ficelle sur un cadre de bois.
    let frene = w::planks(w::FRENE) as Id;
    add(v, &["SFS", "FSF", "SFS"], &[('S', S), ('F', F)], RAQUETTES, 1);
    add(v, &["P P", "P P", "P P"], &[('P', frene)], SKIS, 1);
    add(v, &["P P", "PPP", "I I"], &[('P', frene), ('I', I)], LUGE, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::items::Stack;

    fn chausse(id: Id) -> [Slot; 4] {
        let mut t: [Slot; 4] = [None; 4];
        t[FEET as usize] = Some(Stack::new(id, 1));
        t
    }

    /// M9 : la neige profonde retient, les raquettes portent, les skis filent sur la neige et peinent ailleurs.
    #[test]
    fn la_neige_les_raquettes_et_les_skis() {
        let nu: [Slot; 4] = [None; 4];
        assert!(pas(&nu, SNOW_BLOCK, 0) < 0.7 && pas(&nu, SNOW_LAYER, 0) == 1.0 && pas(&nu, blocks::STONE, 0) == 1.0);
        assert_eq!(pas(&chausse(RAQUETTES), SNOW_BLOCK, 0), 1.0);
        assert!(pas(&chausse(SKIS), SNOW_LAYER, 0) > 1.5 && pas(&chausse(SKIS), blocks::GRASS, 0) < 0.5);
        assert!(friction(SNOW_BLOCK, &chausse(SKIS)) > 0.98 && friction(SNOW_BLOCK, &nu) == 0.6);
        assert_eq!(friction(blocks::ICE, &chausse(crate::apport::CRAMPONS)), 0.6);
        assert!(luge(SNOW_LAYER).is_some() && luge(blocks::ICE) > luge(SNOW_LAYER) && luge(blocks::GRASS).is_none());
        assert_eq!(crate::items::wear_slot(SKIS), Some(FEET));
        // M15 : laques, ils filent encore plus.
        assert!(pas(&chausse(SKIS_LAQUES), SNOW_LAYER, 0) > pas(&chausse(SKIS), SNOW_LAYER, 0) && friction(SNOW_BLOCK, &chausse(SKIS_LAQUES)) > friction(SNOW_BLOCK, &chausse(SKIS)));
    }
}
