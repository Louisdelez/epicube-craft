//! L'arene du Ryujin a Takamagahara, comme celle du dragon de l'End de Minecraft 26.3 :
//! - dix aiguilles d'obsidienne en cercle a 42 blocs du centre (SpikeFeature, EndSpikes) : rayon 2 + k/3, sommet a
//!   76 + 3k (k tire au hasard de la graine pour chaque place), un socle de roche-mere au sommet ou se pose un cristal
//!   reiseki ; les deux aiguilles k = 1 et k = 2 sont gardees d'une cage de barreaux de fer ;
//! - l'autel du retour au centre (EndPodiumFeature) : une vasque de roche-mere, son pilier de quatre et ses quatre
//!   torches ; il reste vide tant que le Ryujin vit, puis s'emplit du voile qui ramene a la surface ;
//! - vingt portes celestes en cercle a 96 blocs, a 75 de haut (EndGatewayFeature), dont une s'ouvre a chaque
//!   victoire, dans un ordre tire de la graine.
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::util::Rng;

/// Une aiguille : son centre, son rayon, la hauteur de son sommet (le socle), sa cage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spike {
    pub x: i32,
    pub z: i32,
    pub r: i32,
    pub h: i32,
    pub caged: bool,
}

impl Spike {
    /// La ou se pose son cristal : juste au-dessus du socle.
    pub fn crystal(&self) -> [i32; 3] {
        [self.x, self.h + 1, self.z]
    }
}

/// Une permutation de 0..n tiree de la graine (Util.shuffle).
fn shuffled(seed: crate::gen::Seed, salt: u32, n: usize) -> Vec<i32> {
    let mut v: Vec<i32> = (0..n as i32).collect();
    let mut rng = Rng::new(((seed.n as u64) << 16) ^ salt as u64 ^ 0x5EED_0E1D);
    for k in (1..n).rev() {
        v.swap(k, rng.range(0, k as i32 + 1) as usize);
    }
    v
}

/// Les dix aiguilles (SpikeFeature.getSpikesForLevel).
pub fn spikes(seed: crate::gen::Seed) -> Vec<Spike> {
    let ks = shuffled(seed, 1, 10);
    (0..10)
        .map(|i| {
            let a = 2.0 * (-std::f64::consts::PI + std::f64::consts::PI / 10.0 * i as f64);
            let k = ks[i];
            Spike { x: (42.0 * a.cos()).floor() as i32, z: (42.0 * a.sin()).floor() as i32, r: 2 + k / 3, h: 76 + k * 3, caged: k == 1 || k == 2 }
        })
        .collect()
}

/// Ou se posent les cristaux des aiguilles.
pub fn crystal_spots(seed: crate::gen::Seed) -> Vec<[i32; 3]> {
    spikes(seed).iter().map(Spike::crystal).collect()
}

/// Les vingt portes celestes, dans l'ordre ou elles s'ouvrent (EndDragonFight.gateways).
pub fn gateways(seed: crate::gen::Seed) -> Vec<[i32; 3]> {
    shuffled(seed, 2, 20)
        .into_iter()
        .map(|i| {
            let a = 2.0 * (-std::f64::consts::PI + 0.15707963267948966 * i as f64);
            [(96.0 * a.cos()).floor() as i32, 75, (96.0 * a.sin()).floor() as i32]
        })
        .collect()
}

/// Pose dans ce chunk les aiguilles qui y passent : elles descendent jusqu'au fond du monde, comme celles de
/// Minecraft.
pub fn paint_spikes(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for s in spikes(seed) {
        if s.x + s.r + 2 < x0 || s.x - s.r - 2 > x0 + 15 || s.z + s.r + 2 < z0 || s.z - s.r - 2 > z0 + 15 {
            continue;
        }
        for lz in 0..16usize {
            for lx in 0..16usize {
                let (x, z) = (x0 + lx as i32, z0 + lz as i32);
                let (dx, dz) = (x - s.x, z - s.z);
                if dx * dx + dz * dz <= s.r * s.r + 1 {
                    for y in 1..s.h {
                        c.set(lx, y as usize, lz, OBSIDIAN);
                    }
                    for y in s.h..s.h + 10 {
                        c.set(lx, y as usize, lz, AIR);
                    }
                }
                if (dx, dz) == (0, 0) {
                    c.set(lx, s.h as usize, lz, BEDROCK);
                }
                // La cage : quatre murs de barreaux et un toit, autour et au-dessus du cristal.
                if s.caged && dx.abs() <= 2 && dz.abs() <= 2 {
                    for dy in 0..=3 {
                        if dx.abs() == 2 || dz.abs() == 2 || dy == 3 {
                            c.set(lx, (s.h + dy) as usize, lz, IRON_BARS);
                        }
                    }
                }
            }
        }
    }
}

/// La hauteur de l'autel : juste au-dessus du sol de l'ile en son centre.
pub fn podium_y(top: i32) -> i32 {
    top + 1
}

/// G48 : la meta de la porte de lune ouverte (par les douze yeux, ou sur l'autel apres le Ryūjin) : incassable.
pub const OPENED: u8 = 1;

/// Pose l'autel du retour (EndPodiumFeature) dont le pied est en (0, `y`, 0) ; `active` : empli du voile.
pub fn paint_podium(c: &mut Chunk, cx: i32, cz: i32, y: i32, active: bool) {
    let (x0, z0) = (cx * 16, cz * 16);
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (x0 + lx as i32, z0 + lz as i32);
            for dy in -1..=3 {
                if let Some(b) = podium_block(x, dy, z, active) {
                    c.set(lx, (y + dy) as usize, lz, b);
                    if b == ZENITH_PORTAL {
                        c.m[crate::chunk::idx(lx, (y + dy) as usize, lz)] = OPENED;
                    }
                }
            }
        }
    }
}

/// Le bloc de l'autel en (x, pied + dy, z), s'il y en a un : a moins de 2,5 du pied, la vasque de roche-mere
/// (dessous) et le voile (au pied) ; jusqu'a 3,5, son rebord de roche-mere, la pierre de l'ile dessous, l'air dessus.
pub fn podium_block(x: i32, dy: i32, z: i32, active: bool) -> Option<B> {
    if x == 0 && z == 0 && (0..4).contains(&dy) {
        return Some(BEDROCK);
    }
    if dy == 2 && x.abs() + z.abs() == 1 {
        return Some(TORCH);
    }
    let d2 = x * x + dy * dy + z * z;
    let (inner, ring) = (d2 * 4 < 25, d2 * 4 < 49);
    if !ring || dy < -1 {
        return None;
    }
    Some(if dy < 0 {
        if inner {
            BEDROCK
        } else {
            ZENITH_STONE
        }
    } else if dy > 0 {
        AIR
    } else if !inner {
        BEDROCK
    } else if active {
        ZENITH_PORTAL
    } else {
        AIR
    })
}

/// Pose la porte celeste `g` (EndGatewayFeature) si elle passe par ce chunk.
pub fn paint_gateway(c: &mut Chunk, cx: i32, cz: i32, g: [i32; 3]) {
    for dy in -2..=2i32 {
        for dz in -1..=1i32 {
            for dx in -1..=1i32 {
                let (x, z) = (g[0] + dx, g[2] + dz);
                if x.div_euclid(16) != cx || z.div_euclid(16) != cz {
                    continue;
                }
                let (fx, fy, fz, far) = (dx == 0, dy == 0, dz == 0, dy.abs() == 2);
                let b = if fx && fy && fz {
                    GATEWAY
                } else if fy {
                    AIR
                } else if far && fx && fz {
                    BEDROCK
                } else if (fx || fz) && !far {
                    BEDROCK
                } else {
                    AIR
                };
                c.set(x.rem_euclid(16) as usize, (g[1] + dy) as usize, z.rem_euclid(16) as usize, b);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D13b : dix aiguilles de hauteurs 76 a 103, deux en cage, a 42 blocs du centre ; vingt portes a 96.
    #[test]
    fn the_arena_has_ten_spikes_and_twenty_gates() {
        let s = spikes(crate::gen::Seed::v1(7));
        assert_eq!(s.len(), 10);
        let mut hs: Vec<i32> = s.iter().map(|s| s.h).collect();
        hs.sort();
        assert_eq!(hs, (0..10).map(|k| 76 + 3 * k).collect::<Vec<_>>());
        assert_eq!(s.iter().filter(|s| s.caged).count(), 2);
        for p in &s {
            let d = ((p.x * p.x + p.z * p.z) as f64).sqrt();
            assert!((40.0..43.0).contains(&d), "{d}");
            assert_eq!(p.r, 2 + (p.h - 76) / 3 / 3);
        }
        assert_ne!(spikes(crate::gen::Seed::v1(7)), spikes(crate::gen::Seed::v1(8)));
        let g = gateways(crate::gen::Seed::v1(7));
        assert_eq!(g.len(), 20);
        let mut set = std::collections::HashSet::new();
        for p in &g {
            assert!(set.insert(*p));
            let d = ((p[0] * p[0] + p[2] * p[2]) as f64).sqrt();
            assert!((94.0..97.0).contains(&d) && p[1] == 75, "{d}");
        }
        // L'autel : le pilier de quatre, ses torches, la vasque ; le voile seulement une fois le Ryujin vaincu.
        assert_eq!(podium_block(0, 3, 0, false), Some(BEDROCK));
        assert_eq!(podium_block(1, 2, 0, false), Some(TORCH));
        assert_eq!(podium_block(2, 0, 0, false), Some(AIR));
        assert_eq!(podium_block(2, 0, 0, true), Some(ZENITH_PORTAL));
        assert_eq!(podium_block(3, 0, 0, true), Some(BEDROCK));
        assert_eq!(podium_block(1, -1, 1, true), Some(BEDROCK));
        assert_eq!(podium_block(3, -1, 0, true), Some(ZENITH_STONE));
        let inside = (-4..=4).flat_map(|x| (-4..=4).map(move |z| (x, z))).filter(|(x, z)| podium_block(*x, 0, *z, true) == Some(ZENITH_PORTAL)).count();
        assert_eq!(inside, 20);
    }
}
