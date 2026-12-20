//! La grande traversee (lot T2 du plan) : d'est en ouest, les USA se suivent en neuf bandes, de l'Atlantique au
//! Pacifique ; puis l'ocean, et le pays recommence. Le pays n'a pas de bord. Du nord au sud, il fait de plus en plus
//! chaud, puis de plus en plus froid.
use crate::gen::Seed;
use crate::util::fbm2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Region {
    Atlantique,
    Appalaches,
    Interieur,
    Plaines,
    Rocheuses,
    Deserts,
    Sierra,
    Pacifique,
    Ocean,
}

/// Les bandes, d'est en ouest, et leur largeur en blocs.
pub const BANDES: [(Region, i32); 9] = [
    (Region::Atlantique, 1024),
    (Region::Appalaches, 1024),
    (Region::Interieur, 2048),
    (Region::Plaines, 2048),
    (Region::Rocheuses, 1280),
    (Region::Deserts, 1536),
    (Region::Sierra, 640),
    (Region::Pacifique, 640),
    (Region::Ocean, 2048),
];

/// La longueur d'une traversee complete.
pub const CYCLE: i32 = 12_288;
/// Le rivage de l'Atlantique passe a cette distance a l'est du point de depart.
pub(super) const RIVAGE: f64 = 420.0;
/// Du nord le plus froid au sud le plus chaud.
pub const CLIMAT: f64 = 4096.0;
/// Sur quelle largeur deux regions voisines se fondent.
const FONDU: f64 = 190.0;

/// Ou se trouve une colonne dans la traversee.
#[derive(Clone, Copy, Debug)]
pub struct Lieu {
    pub region: Region,
    /// Sa place dans la region : 0 a son bord est, 1 a son bord ouest.
    pub part: f64,
    /// La region voisine et son poids dans le relief (0 loin du bord, 0,5 dessus), vue de son propre bord.
    pub voisine: (Region, f64, f64),
    /// 0 au nord le plus froid, 1 au sud le plus chaud.
    pub chaleur: f64,
    /// La distance au rivage atlantique, vers l'ouest.
    pub u: f64,
}

/// La bande qui contient `u` (0..CYCLE) : son rang et son debut.
fn bande(u: f64) -> (usize, f64) {
    let mut debut = 0.0;
    for (k, (_, l)) in BANDES.iter().enumerate() {
        if u < debut + *l as f64 {
            return (k, debut);
        }
        debut += *l as f64;
    }
    (0, 0.0)
}

pub fn lieu(seed: Seed, x: i32, z: i32) -> Lieu {
    let (fx, fz) = (x as f64, z as f64);
    // Les bords ondulent : de grandes boucles, et un feston.
    let tordu = fbm2(fx * 0.0016, fz * 0.0016, seed.wrapping_add(0x1A01), 2) as f64 * 210.0 + fbm2(fx * 0.011, fz * 0.011, seed.wrapping_add(0x1A02), 3) as f64 * 42.0;
    let u = (RIVAGE - fx + tordu).rem_euclid(CYCLE as f64);
    let (k, debut) = bande(u);
    let large = BANDES[k].1 as f64;
    let (est, ouest) = (u - debut, debut + large - u);
    let n = BANDES.len();
    let (voisin, bord) = if est < ouest { ((k + n - 1) % n, est) } else { ((k + 1) % n, ouest) };
    let poids = if bord >= FONDU { 0.0 } else { let t = bord / FONDU; 0.5 * (1.0 - t * t * (3.0 - 2.0 * t)) };
    let chaud = (fz + CLIMAT / 2.0).rem_euclid(2.0 * CLIMAT) / CLIMAT;
    let chaud = if chaud > 1.0 { 2.0 - chaud } else { chaud };
    Lieu {
        region: BANDES[k].0,
        part: est / large,
        voisine: (BANDES[voisin].0, poids, if est < ouest { 1.0 } else { 0.0 }),
        chaleur: (chaud + fbm2(fx * 0.003, fz * 0.003, seed.wrapping_add(0x1A03), 3) as f64 * 0.1).clamp(0.0, 1.0),
        u,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// T2 : sur 24 576 blocs, d'est en ouest, les regions se suivent dans l'ordre du plan, deux fois de suite, pour
    /// cent graines ; et l'on nait pres de l'Atlantique.
    #[test]
    fn les_regions_se_suivent() {
        for g in 0..100 {
            let seed = crate::terre::graine(Seed::current(g * 7919 + 3), crate::terre::USA);
            assert_eq!(lieu(seed, 0, 0).region, Region::Atlantique, "graine {g}");
            let mut suite: Vec<(Region, i32)> = Vec::new();
            for k in 0..24_576 / 16 {
                let r = lieu(seed, -k * 16, g as i32 * 37).region;
                match suite.last_mut() {
                    Some((d, n)) if *d == r => *n += 16,
                    _ => suite.push((r, 16)),
                }
            }
            // Un feston du bord peut repasser une fois dans la region voisine.
            suite.retain(|s| s.1 > 160);
            suite.dedup_by_key(|s| s.0);
            for w in suite.windows(2) {
                assert_eq!((w[0].0 as usize + 1) % BANDES.len(), w[1].0 as usize, "graine {g} : {suite:?}");
            }
            assert!(suite.len() >= 2 * BANDES.len(), "graine {g} : {suite:?}");
        }
    }

    #[test]
    fn le_nord_est_froid_et_le_sud_chaud() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::USA);
        let c = |z: i32| (0..20).map(|x| lieu(seed, -x * 500, z).chaleur).sum::<f64>() / 20.0;
        assert!(c(-2048) < 0.12 && c(2048) > 0.88 && (c(0) - 0.5).abs() < 0.1 && c(6144) < 0.12);
        assert_eq!(BANDES.iter().map(|b| b.1).sum::<i32>(), CYCLE);
    }
}
