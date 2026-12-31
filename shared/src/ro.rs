//! Les machines a fenetre (la friteuse, le fumoir, la presse), et ce qui reste des fours d'avant : le sens de leur facade. Un kamado, un
//! gril shichirin ne cuisent plus rien par eux-memes : des qu'on les pose ou qu'on les touche, ils deviennent de vrais fours, faits de
//! pieces (docs/plan-fabrication.md).
use crate::blocks::{B, FURNACE, SMOKER};
use crate::items::Id;

/// Meta : bit 0, allume ; bits 1-2, le sens (l'indice de `signal::DIRS4` vers lequel il regarde), compte a partir
/// du sud (+z) pour que les fours d'avant, a la meta 0, gardent leur facade.
pub const LIT: u8 = 1;

pub fn is_oven(b: B) -> bool {
    matches!(b, FURNACE | SMOKER) || crate::apport::machine_de(b)
}

/// Ce que la machine `b` fait de `id` : l'objet, combien, et en combien de secondes du monde.
pub fn donne(b: B, id: Id) -> Option<(Id, u8, f64)> {
    crate::usa::machines::recette(b, id).filter(|_| crate::apport::machine_de(b)).map(|r| (r.sort, r.n, r.temps))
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

/// Un four, un gril : rien qu'une piece de l'atelier que la generation pose sans l'avoir batie (voir `plan_du_four`).
pub fn bati(b: B) -> bool {
    matches!(b, FURNACE | SMOKER)
}
/// Le vrai plan d'un four ou d'un gril : c'est lui que l'on voit et que l'on tient, et ce qu'il devient des qu'on le touche.
pub fn plan_du_four(b: B) -> Option<&'static crate::science::Plan> {
    static PLANS: [std::sync::OnceLock<Option<crate::science::Plan>>; 2] = [const { std::sync::OnceLock::new() }; 2];
    let k = [FURNACE, SMOKER].iter().position(|x| *x == b)?;
    PLANS[k].get_or_init(|| crate::modeles::de(b as Id)?.ouvrage().en_blocs().ok()?.into_iter().next().map(|x| x.1)).as_ref()
}
/// De combien de quarts il est tourne pour que sa facade (le sud de son plan) regarde ou regarde la meta de son bloc.
pub fn tour_du_four(m: u8) -> u8 {
    use crate::science::geometrie::{tour, tourne_i};
    let vers = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]][front(m)];
    (0..4).find(|k| tourne_i(&tour(*k), [0, 0, 1]) == vers).unwrap_or(0)
}

/// Les secondes que prend ce qu'il travaille.
pub fn duree(b: B, entre: Option<Id>) -> f64 {
    if b == crate::apport::DERRICK {
        return crate::usa::machines::POMPE_TEMPS;
    }
    entre.and_then(|i| donne(b, i)).map_or(crate::temps::HEURE, |r| r.2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::RAW_MEAT;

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
        // Ils ne cuisent plus rien par magie.
        assert!(donne(FURNACE, RAW_MEAT).is_none() && donne(SMOKER, RAW_MEAT).is_none());
    }
}
