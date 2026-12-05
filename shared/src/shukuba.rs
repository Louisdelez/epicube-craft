//! Les relais de poste ensevelis (les ruines des pistes de Minecraft, trail_ruins) : un shukuba, un relais de la
//! route du Nakasendō, que la terre a recouvert. Sa tour de guet de briques de doro, ceinte de bandes de raku, monte
//! jusqu'au sol ; de là partent deux à quatre chemins de gravier vers des maisons écroulées, pleines de terre et de
//! gravier à fouiller au pinceau (les tables des ruines des pistes, la rare une fois sur vingt-trois). Le tout est posé
//! quinze blocs sous la surface des taïgas, des vieilles forêts de shirakaba et des jungles. Et les os de dragon
//! (ryūkotsu, les fossiles) enfouis dans la roche.
use crate::blocks::{B, BONE_BLOCK, COAL_ORE, DIAMOND_ORE, DIRT, GRAVEL, SUYAKI};
use crate::chunk::Chunk;
use crate::hakkutsu::{self as hk, HORI_JARI};
use crate::ishi;
use crate::util::{hash, Rng};

/// La boîte du relais (coordonnées de la pièce, la tour au milieu, son pied en y = 0).
pub const LO: [i32; 3] = [-32, 0, -32];
pub const HI: [i32; 3] = [32, 16, 32];
/// La profondeur du pied de la tour sous la surface (start_height -15).
pub const DEPTH: i32 = 15;

/// Les pays du relais (has_structure/trail_ruins).
pub fn land(p: crate::pays::Pays) -> bool {
    use crate::pays::Pays::*;
    matches!(p, Taiga | SnowyTaiga | OldGrowthPineTaiga | OldGrowthSpruceTaiga | OldGrowthBirchForest | Jungle)
}

/// Une maison au bout d'un chemin : son coin, sa taille, sa porte (vers le chemin).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct House {
    pub x0: i32,
    pub z0: i32,
    pub w: i32,
    pub d: i32,
}

/// Le plan d'un relais : ses chemins (direction, longueur) et ses maisons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub roads: Vec<(usize, i32)>,
    pub houses: Vec<House>,
    pub band: u8,
}

const DIRS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];

/// Le plan tiré de la graine : deux à quatre chemins de 8 à 16, chacun mène à une maison de 7 à 9 de côté.
pub fn plan(seed: u32) -> Plan {
    let mut rng = Rng::new(seed as u64 | 1 << 33);
    let mut dirs: Vec<usize> = (0..4).collect();
    let n = rng.range(2, 5) as usize;
    let mut roads = Vec::new();
    let mut houses = Vec::new();
    while roads.len() < n {
        let k = dirs.swap_remove(rng.range(0, dirs.len() as i32) as usize);
        let len = rng.range(8, 17);
        let (w, d) = (rng.range(7, 10), rng.range(7, 10));
        let [a, b] = DIRS[k];
        // Le milieu de la maison, au bout du chemin ; son cote touche le chemin.
        let reach = 4 + len + if a != 0 { w / 2 } else { d / 2 };
        let (cx, cz) = (a * reach, b * reach);
        houses.push(House { x0: cx - w / 2, z0: cz - d / 2, w, d });
        roads.push((k, len));
    }
    // Les bandes de raku de la tour : orange, rouge, brun, jaune ou blanc.
    let band = [1u8, 14, 12, 4, 0][rng.range(0, 5) as usize];
    Plan { roads, houses, band }
}

/// Le gravier qui comble le relais : un sur quatre a fouiller, de la table rare une fois sur vingt-trois.
fn fill(r: u32) -> (B, u8) {
    if r % 4 == 1 {
        let table = if r % 23 == 2 { hk::TRAIL_RARE } else { hk::TRAIL };
        (HORI_JARI, hk::meta(table))
    } else {
        (GRAVEL, 0)
    }
}

/// Une case du relais (coordonnées de la pièce) ; `None` laisse la terre en place.
pub fn cell(plan: &Plan, x: i32, y: i32, z: i32, seed: u32) -> Option<(B, u8)> {
    let r = hash(x, y, z, seed);
    let mud = (ishi::block(ishi::DORO_BRIQUES), 0);
    let band = (crate::dyes::terracotta(plan.band), 0);
    // La tour de guet : sept de cote, seize de haut, comblee de gravier, sa tete hors de terre.
    if x.abs() <= 3 && z.abs() <= 3 && y <= 15 {
        let wall = x.abs() == 3 || z.abs() == 3;
        if y == 0 {
            return Some(mud);
        }
        if wall {
            if y == 15 && (x + z).rem_euclid(2) == 1 {
                return None;
            }
            if (6..=7).contains(&y) && (x == 0 || z == 0) {
                return Some(fill(r));
            }
            return Some(if y % 4 == 0 { band } else { mud });
        }
        return Some(if y >= 13 { (DIRT, 0) } else { fill(r) });
    }
    // Les chemins : trois de large, du gravier bordé de briques.
    for &(k, len) in &plan.roads {
        let [a, b] = DIRS[k];
        let along = x * a + z * b;
        let across = if a != 0 { z } else { x };
        if (4..4 + len).contains(&along) && across.abs() <= 1 && y == 0 {
            return Some(if across == 0 { fill(r) } else if r % 5 == 0 { (GRAVEL, 0) } else { mud });
        }
    }
    // Les maisons ecroulees : un sol de raku en damier, des murs de doro de quatre a cinq de haut, ecornes, et dedans
    // la terre et le gravier.
    for h in &plan.houses {
        if !(h.x0..h.x0 + h.w).contains(&x) || !(h.z0..h.z0 + h.d).contains(&z) || y > 5 {
            continue;
        }
        if y == 0 {
            return Some(if (x + z).rem_euclid(2) == 0 { band } else { (SUYAKI, 0) });
        }
        let wall = x == h.x0 || z == h.z0 || x == h.x0 + h.w - 1 || z == h.z0 + h.d - 1;
        if wall {
            let top = 4 + (hash(x, 0, z, seed) % 2) as i32;
            let corner = (x == h.x0 || x == h.x0 + h.w - 1) && (z == h.z0 || z == h.z0 + h.d - 1);
            return if y <= top { Some(if corner { band } else { mud }) } else { None };
        }
        return Some(if y >= 4 { (DIRT, 0) } else { fill(r) });
    }
    None
}

/// Les os de dragon (fossil_upper et fossil_lower) : un chunk sur soixante-quatre, une échine et ses côtes ou un
/// crâne, de blocs d'ossements (un sur dix manque), tournés au hasard, pris dans la roche ; dans la roche du haut, un
/// bloc d'à côté sur dix devient du charbon, dans celle du bas, du diamant. Rien qui touche l'air (pas plus de
/// quatre coins à l'air) : ils ne se montrent qu'à qui creuse.
pub fn fossil(c: &mut Chunk, seed: u32, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let r0 = hash(cx, 6401, cz, seed.wrapping_add(6401));
    if r0 % 64 != 0 {
        return;
    }
    let mut rng = Rng::new(r0 as u64 | 1 << 35);
    let lower = rng.range(0, 2) == 1;
    // Le haut : de la cote 64 a 127 (Y 0 a 63) ; le bas : de 0 a 56 (Y -64 a -8).
    let y0 = if lower { rng.range(6, 50) } else { rng.range(64, 120) };
    let skull = rng.range(0, 2) == 1;
    let turn = rng.range(0, 4);
    let mut bones: Vec<[i32; 3]> = Vec::new();
    if skull {
        // Le crane : cinq de large, cinq de haut, six de long ; les orbites, le creux, la machoire.
        for x in 0..5 {
            for y in 0..5 {
                for z in 0..6 {
                    let shell = x == 0 || x == 4 || y == 0 || y == 4 || z == 0 || z == 5;
                    let eye = (x == 1 || x == 3) && y == 3 && z == 5;
                    let jaw = y == 0 && z >= 3 && (1..=3).contains(&x);
                    if shell && !eye && !jaw {
                        bones.push([x, y, z]);
                    }
                }
            }
        }
    } else {
        // L'echine : des vertebres sur 9 a 13, une cote de chaque cote toutes les deux.
        let len = rng.range(9, 14);
        for z in 0..len {
            bones.push([3, 1, z]);
            if z % 2 == 0 && z > 0 && z < len - 1 {
                for (dx, dy) in [(1, 2), (2, 1), (3, 0), (3, -1)] {
                    bones.push([3 + dx, 1 + dy, z]);
                    bones.push([3 - dx, 1 + dy, z]);
                }
            }
        }
    }
    let span = bones.iter().map(|b| b[0].max(b[2])).max().unwrap_or(0);
    let (ox, oz) = (rng.range(0, (16 - span).max(1)), rng.range(0, (16 - span).max(1)));
    let place = |b: [i32; 3]| {
        let (x, z) = match turn {
            0 => (b[0], b[2]),
            1 => (span - b[2], b[0]),
            2 => (span - b[0], span - b[2]),
            _ => (b[2], span - b[0]),
        };
        [ox + x, y0 + b[1], oz + z]
    };
    let cells: Vec<[i32; 3]> = bones.iter().map(|b| place(*b)).filter(|p| (0..16).contains(&p[0]) && (0..16).contains(&p[2]) && (1..crate::chunk::H as i32 - 1).contains(&p[1])).collect();
    // Assez profond, et pas a l'air.
    if cells.iter().any(|p| p[1] + 2 >= hs[p[2] as usize][p[0] as usize]) {
        return;
    }
    let air = cells.iter().filter(|p| !crate::blocks::solid(c.get(p[0] as usize, p[1] as usize, p[2] as usize), 0)).count();
    if air > 4 {
        return;
    }
    let ore = if lower { DIAMOND_ORE } else { COAL_ORE };
    for p in &cells {
        let r = hash(p[0], p[1], p[2], r0);
        let (x, y, z) = (p[0] as usize, p[1] as usize, p[2] as usize);
        if r % 10 != 0 {
            c.set(x, y, z, BONE_BLOCK);
        }
        // Le minerai pris contre l'os, un sur dix.
        let up = (y + 1).min(crate::chunk::H - 1);
        if r % 10 == 3 && crate::blocks::solid(c.get(x, up, z), 0) && c.get(x, up, z) != BONE_BLOCK {
            c.set(x, up, z, ore);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E7g : le plan du relais (chemins, maisons), sa tour et ses maisons comblees de gravier a fouiller.
    #[test]
    fn the_buried_relay() {
        for s in 0..40u32 {
            let p = plan(s.wrapping_mul(2_654_435_761));
            assert!((2..=4).contains(&p.roads.len()));
            assert_eq!(p.roads.len(), p.houses.len());
            for h in &p.houses {
                assert!(h.x0 >= LO[0] && h.x0 + h.w - 1 <= HI[0] && h.z0 >= LO[2] && h.z0 + h.d - 1 <= HI[2], "{h:?}");
            }
        }
        let seed = 77;
        let p = plan(seed);
        let all: Vec<(B, u8)> = (LO[0]..=HI[0]).flat_map(|x| (LO[1]..=HI[1]).flat_map(move |y| (LO[2]..=HI[2]).map(move |z| (x, y, z)))).filter_map(|(x, y, z)| cell(&p, x, y, z, seed)).collect();
        let dig = all.iter().filter(|c| c.0 == HORI_JARI).count();
        assert!(dig > 60, "{dig} a fouiller");
        assert!(all.iter().any(|c| c.0 == HORI_JARI && hk::table(c.1) == hk::TRAIL_RARE));
        assert!(all.iter().filter(|c| c.0 == ishi::block(ishi::DORO_BRIQUES)).count() > 100);
        assert_eq!(cell(&p, 3, 4, 0, seed), Some((crate::dyes::terracotta(p.band), 0)), "les bandes de raku");
    }
}
