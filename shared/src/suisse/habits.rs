//! Les vetements de la Suisse (lot M12) : un service chacun, jamais une armure.
//! - la **pelerine de loden** : ni la pluie ni le froid ; - le **bredzon** : le betail suit mieux ; - les **souliers
//! cloutes** : on ne glisse pas dans les pentes et l'on y tombe de moins haut ; - le **bonnet de nez-noir** : l'altitude
//! fatigue moins ; - les **gants de guide**, dans le sac : la corde ne glisse pas.
use crate::apport::*;
use crate::craft::{add, Recipe};
use crate::items::{Id, Slot, BODY, FEET, HEAD, IRON_NUGGET, LEATHER, STRING};

pub fn habit(id: Id) -> Option<(u8, f64)> {
    Some(match id {
        PELERINE_LODEN => (BODY, 2.0),
        BREDZON => (BODY, 1.0),
        SOULIERS_CLOUTES => (FEET, 1.0),
        BONNET_NEZ_NOIR => (HEAD, 1.0),
        _ => return None,
    })
}

pub fn raccommode(id: Id) -> Option<Id> {
    Some(match id {
        PELERINE_LODEN | BREDZON => crate::dyes::wool(13) as Id,
        SOULIERS_CLOUTES => LEATHER,
        BONNET_NEZ_NOIR => LAINE_NEZ_NOIR,
        _ => return None,
    })
}

fn porte(tenue: &[Slot], id: Id) -> bool {
    tenue.iter().flatten().any(|s| s.id == id)
}

/// Le loden et la laine de nez-noir gardent du gel.
pub fn chaud(tenue: &[Slot]) -> bool {
    porte(tenue, PELERINE_LODEN) || porte(tenue, BONNET_NEZ_NOIR)
}

/// La part de la fatigue qui reste : sous la pluie avec le loden, en altitude (a l'alpage et plus haut) avec le bonnet.
pub fn fatigue(tenue: &[Slot], mouille: bool, haut: bool) -> f64 {
    let loden = if mouille && porte(tenue, PELERINE_LODEN) { 0.5 } else { 1.0 };
    let bonnet = if haut && porte(tenue, BONNET_NEZ_NOIR) { 0.6 } else { 1.0 };
    loden * bonnet
}

/// Les clous tiennent dans la pente : on tombe de trois blocs de plus sans mal.
pub fn chute(tenue: &[Slot]) -> f64 {
    if porte(tenue, SOULIERS_CLOUTES) { 3.0 } else { 0.0 }
}

/// Jusqu'ou le betail suit celui qui le mene : de plus loin en bredzon.
pub fn appel(tenue: &[Slot]) -> f64 {
    if porte(tenue, BREDZON) { 2.0 } else { 1.0 }
}

/// Les gants de guide, dans le sac : la corde se tend de plus pres et retient plus tot.
pub fn gants(sac: &[Slot]) -> bool {
    porte(sac, GANTS_GUIDE)
}

pub fn recettes(v: &mut Vec<Recipe>) {
    let laine = |c: u8| crate::dyes::wool(c) as Id;
    add(v, &["L L", "LLL", "LLL"], &[('L', laine(13))], PELERINE_LODEN, 1);
    add(v, &["B B", "BEB", "BBB"], &[('B', laine(11)), ('E', EDELWEISS as Id)], BREDZON, 1);
    add(v, &["C C", "CNC", "NNN"], &[('C', LEATHER), ('N', IRON_NUGGET)], SOULIERS_CLOUTES, 1);
    add(v, &["LLL", "L L"], &[('L', LAINE_NEZ_NOIR)], BONNET_NEZ_NOIR, 1);
    add(v, &["CC", "CS"], &[('C', LEATHER), ('S', STRING)], GANTS_GUIDE, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self, Stack};

    /// M12 : chacun a sa case, s'use, se raccommode et rend son service ; aucun ne vaut une armure.
    #[test]
    fn chaque_vetement_rend_son_service() {
        let nu: [Slot; 4] = [None; 4];
        assert_eq!((fatigue(&nu, true, true), chute(&nu), appel(&nu), chaud(&nu)), (1.0, 0.0, 1.0, false));
        for id in [PELERINE_LODEN, BREDZON, SOULIERS_CLOUTES, BONNET_NEZ_NOIR] {
            assert!(items::wear_slot(id).is_some() && items::max_dur(id) > 0 && items::max_stack(id) == 1 && items::repair_item(id).is_some(), "{}", items::name(id));
        }
        let vetu = |id: Id| {
            let mut t = nu;
            t[items::wear_slot(id).unwrap() as usize] = Some(Stack::new(id, 1));
            t
        };
        assert!(crate::kori::warm(&vetu(PELERINE_LODEN)) && fatigue(&vetu(PELERINE_LODEN), true, false) < 1.0);
        assert!(fatigue(&vetu(BONNET_NEZ_NOIR), false, true) < 1.0 && appel(&vetu(BREDZON)) > 1.0 && chute(&vetu(SOULIERS_CLOUTES)) > 0.0);
        assert!(gants(&[Some(Stack::new(GANTS_GUIDE, 1))]) && !gants(&nu));
    }
}
