//! Les eaux de l'Amerique (lot T10) : le grand fleuve, du Grand Lac au golfe du Mexique, et les chenaux des bayous. Il
//! est toujours au niveau de la mer, et sa vallee est large : une barque le descend d'un bout a l'autre.
use super::regions::{Lieu, Region};
use crate::gen::Seed;
use crate::util::fbm2;

/// Le fond du fleuve et d'un chenal, sous la mer.
pub(super) const FOND: f64 = -6.0;
const FOND_CHENAL: f64 = -3.0;
/// La largeur de la vallee, de la rive au pied des collines.
const VALLEE: f64 = 84.0;
/// Le milieu de l'Interieur, en distance au rivage atlantique.
const MILIEU: f64 = 2048.0 + 1024.0;

fn lisse(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Le lit du fleuve a cette latitude : sa distance au rivage atlantique.
pub fn axe(seed: Seed, z: f64) -> f64 {
    let n = |sel: u32, e: f64, oct: u32| fbm2(z / e, 0.5, seed.wrapping_add(0x1D00 + sel), oct) as f64;
    MILIEU + n(0, 1100.0, 2) * 260.0 + n(1, 210.0, 2) * 62.0
}

/// La demi-largeur du fleuve : un ruisseau au nord, un geant au sud.
pub fn demi_largeur(chaleur: f64) -> f64 {
    7.5 + 7.0 * lisse(chaleur / 0.85)
}

/// Est-ce le milieu du fleuve ?
pub(super) fn dans_le_lit(seed: Seed, z: i32, l: &Lieu) -> bool {
    l.region == Region::Interieur && (l.u - axe(seed, z as f64)).abs() < demi_largeur(l.chaleur) - 2.0
}

/// Est-ce le fleuve, de rive a rive ?
pub(super) fn au_fleuve(seed: Seed, z: i32, l: &Lieu) -> bool {
    (l.u - axe(seed, z as f64)).abs() < demi_largeur(l.chaleur) + 1.0
}

/// Creuse le fleuve et les chenaux dans la hauteur `h` (comptee depuis la mer) : la hauteur, et s'il y a un lit.
pub fn creuser(seed: Seed, x: i32, z: i32, l: &Lieu, h: f64) -> (f64, bool) {
    if l.region != Region::Interieur {
        return (h, false);
    }
    let (mut h, mut lit) = (h, false);
    // Les chenaux du bayou : un filet d'eau libre entre les cypres, qui rejoint le fleuve.
    if (0.75..0.95).contains(&l.chaleur) && h < 6.0 {
        let n = fbm2(x as f64 / 150.0, z as f64 / 150.0, seed.wrapping_add(0x1D05), 2).abs() as f64;
        if n < 0.07 {
            h = h.min(FOND_CHENAL + lisse((n - 0.025) / 0.045) * 5.0);
            lit = n < 0.03;
        }
    }
    let d = (l.u - axe(seed, z as f64)).abs() - demi_largeur(l.chaleur);
    if d < VALLEE {
        // Le talus de la rive, puis la plaine du fleuve qui remonte doucement.
        let vallee = if d < 0.0 { FOND * lisse(-d / 4.0).max(0.35) } else { 1.0 + (d / 12.0).min(2.0) };
        h = if d < 0.0 { h.min(vallee) } else { vallee + (h - vallee) * lisse((d - 10.0) / (VALLEE - 10.0)) };
        lit |= d < 0.0;
    }
    (h, lit)
}

#[cfg(test)]
mod tests {
    use super::super::relief::{colonne, Trait};
    use super::*;
    use crate::usa::regions::{CLIMAT, CYCLE};

    /// Une colonne du fleuve a cette latitude.
    fn sur_le_fleuve(seed: Seed, z: i32) -> i32 {
        (-3600..-1800).min_by_key(|x| ((super::super::regions::lieu(seed, *x, z).u - axe(seed, z as f64)).abs() * 100.0) as i64).unwrap()
    }

    /// T10 : on met la barque a l'eau pres du Grand Lac, et l'on arrive a la mer sans jamais la porter.
    #[test]
    fn on_descend_le_fleuve_jusqu_a_la_mer() {
        let graines: Vec<u32> = (0..8).map(|g| g * 7919 + 3).collect();
        crate::util::en_parallele(&graines, |&g| {
            let seed = crate::terre::graine(Seed::current(g), crate::terre::USA);
            let z0 = (-CLIMAT / 2.0 + 0.28 * CLIMAT) as i32;
            let depart = [sur_le_fleuve(seed, z0), z0];
            let eau = |x: i32, z: i32| colonne(seed, x, z).h < seed.sea() - 1;
            assert!(eau(depart[0], depart[1]), "graine {g} : a sec au depart");
            let mut vus = std::collections::HashSet::from([depart]);
            let mut file = std::collections::BinaryHeap::from([(depart[1], depart)]);
            let mut arrive = false;
            while let Some((_, [x, z])) = file.pop() {
                if colonne(seed, x, z).trait_ == Trait::Golfe {
                    arrive = true;
                    break;
                }
                for [dx, dz] in [[2, 0], [-2, 0], [0, 2], [0, -2]] {
                    let q = [x + dx, z + dz];
                    // Une barque fait un bloc et demi de large : la case d'a cote aussi est de l'eau.
                    if !vus.contains(&q) && eau(q[0], q[1]) && eau(x + dx / 2, z + dz / 2) && eau(q[0] + 1, q[1]) {
                        vus.insert(q);
                        file.push((q[1], q));
                    }
                }
                assert!(vus.len() < 120_000, "graine {g} : perdu en {x}, {z}");
            }
            assert!(arrive, "graine {g} : le fleuve s'arrete en {:?}", vus.iter().map(|p| p[1]).max());
        });
    }

    /// Le fleuve n'est nulle part ailleurs que dans l'Interieur, et il a la taille du plan.
    #[test]
    fn le_fleuve_a_sa_largeur() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::USA);
        for z in [-600, 0, 700, 1400] {
            let x = sur_le_fleuve(seed, z);
            let eau = |k: &i32| super::super::relief::colonne(seed, *k, z).h < seed.sea();
            let large = (x..x + 120).take_while(eau).count() + (x - 120..x).rev().take_while(eau).count();
            assert!((10..=80).contains(&large), "{large} en z = {z}");
            let dehors = super::super::regions::lieu(seed, x - CYCLE / 2, z);
            assert!(!creuser(seed, x - CYCLE / 2, z, &dehors, 40.0).1);
        }
    }
}
