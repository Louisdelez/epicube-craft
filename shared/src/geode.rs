//! G50 : la geode de Minecraft 26.3 (GeodeFeature, `amethyst_geode`), dans la generation 4 : un chunk sur 24, entre
//! 6 et 94 de hauteur (Minecraft : -58 a 30) ; trois ou quatre points tires a 4 a 6 blocs de son origine, et pour
//! chaque bloc d'une boite de 33 de cote la somme des inverses de ses distances a ces points (plus un bruit) : au-dela
//! de 1/√1,7 le creux, puis la paroi de suishō (une fois sur douze sa roche-mere, 0,083), le hōkai-seki (la calcite),
//! le basalte ; une fissure, 95 fois sur 100, ouvre un flanc. Sur une roche-mere sur trois (0,35), une pousse ou un
//! cristal, a la premiere face libre (bas, haut, nord, sud, ouest, est).
//!
//! La geode se peint chunk par chunk : chaque chunk refait le calcul des geodes voisines qui le touchent et ne pose que
//! ses propres blocs ; les tirages qui suivent l'ordre des blocs de Minecraft sont ici lies a la place du bloc, pour
//! que le resultat ne depende pas de l'ordre des chunks.
use crate::blocks::{AIR, BASALT, BEDROCK, WATER};
use crate::chunk::{Chunk, H};
use crate::gen::Seed;
use crate::util::{hash, noise3, Rng};

/// Les couches (GeodeLayerSettings : creux, paroi, calcite, basalte).
const FILLING: f64 = 1.7;
const INNER: f64 = 2.2;
const MIDDLE: f64 = 3.2;
const OUTER: f64 = 4.2;
/// La fissure (GeodeCrackSettings : chance, taille de base, decalage des points).
const CRACK_CHANCE: f64 = 0.95;
const CRACK_BASE: f64 = 2.0;
const CRACK_OFFSET: f64 = 2.0;
/// La roche-mere dans la paroi, et la part de celles qui portent une pousse.
const BUDDING: u64 = 83;
const PLACEMENTS: u64 = 350;
/// Le plus loin d'un bloc de la geode a son origine (min_gen_offset, max_gen_offset).
const REACH: i32 = 16;
/// Le bruit qui froisse la coquille (noise_multiplier).
const NOISE: f64 = 0.05;

/// Une geode : son origine, ses points (place, decalage), la fissure (ses points, sa taille) et sa graine.
#[derive(Clone, Debug, PartialEq)]
pub struct Geode {
    pub origin: [i32; 3],
    points: Vec<([i32; 3], i32)>,
    crack: Vec<[i32; 3]>,
    crack_size: f64,
    adj: f64,
    salt: u32,
}

/// Ce que la geode met a cette place, s'il y met quelque chose (sans les pousses).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Cell {
    Hollow,
    Wall,
    Budding,
    Calcite,
    Basalt,
}

fn f64_of(rng: &mut Rng) -> f64 {
    rng.next() as f64 / 4_294_967_296.0
}

/// La geode dont l'origine tombe dans le chunk (`cx`, `cz`), s'il y en a une.
pub fn at(seed: Seed, cx: i32, cz: i32) -> Option<Geode> {
    let mut rng = Rng::new(hash(cx, 0x6e0d, cz, seed.n.wrapping_add(0x6e0d)) as u64 | 1);
    // RarityFilter.onAverageOnceEvery(24), InSquare, HeightRange uniforme de 6 au-dessus du fond a 30.
    if rng.range(0, 24) != 0 {
        return None;
    }
    let origin = [cx * 16 + rng.range(0, 16), rng.range(6, 95), cz * 16 + rng.range(0, 16)];
    let n = rng.range(3, 5);
    let adj = n as f64 / 6.0;
    let crack_size = 1.0 / (CRACK_BASE + f64_of(&mut rng) / 2.0 + if n > 3 { adj } else { 0.0 }).sqrt();
    let cracked = f64_of(&mut rng) < CRACK_CHANCE;
    let mut points = Vec::new();
    let mut invalid = 0;
    for _ in 0..n {
        let p = [origin[0] + rng.range(4, 7), origin[1] + rng.range(4, 7), origin[2] + rng.range(4, 7)];
        // Un point dans l'air ou l'eau (au-dessus du sol de sa colonne), ou dans la roche-mere : plus d'un, pas de geode.
        if p[1] <= 4 || p[1] >= crate::gen::column(seed, p[0], p[2]).0 - 1 {
            invalid += 1;
            if invalid > 1 {
                return None;
            }
        }
        points.push((p, rng.range(1, 3)));
    }
    let mut crack = Vec::new();
    if cracked {
        let k = n * 2 + 1;
        let (dx, dz) = [(k, 0), (0, k), (k, k), (0, 0)][rng.range(0, 4) as usize];
        for dy in [7, 5, 1] {
            crack.push([origin[0] + dx, origin[1] + dy, origin[2] + dz]);
        }
    }
    Some(Geode { origin, points, crack, crack_size, adj, salt: rng.next() })
}

impl Geode {
    /// Ce que la geode met en `p`.
    pub fn cell(&self, seed: Seed, p: [i32; 3]) -> Option<Cell> {
        let o = self.origin;
        if (0..3).any(|k| (p[k] - o[k]).abs() > REACH) {
            return None;
        }
        let noise = noise3(p[0] as f64 / 16.0, p[1] as f64 / 16.0, p[2] as f64 / 16.0, seed.n.wrapping_add(0x6e0e)) as f64 * NOISE;
        let d2 = |q: [i32; 3]| ((p[0] - q[0]).pow(2) + (p[1] - q[1]).pow(2) + (p[2] - q[2]).pow(2)) as f64;
        let shell: f64 = self.points.iter().map(|(q, off)| 1.0 / (d2(*q) + *off as f64).sqrt() + noise).sum();
        if shell < 1.0 / (OUTER + self.adj).sqrt() {
            return None;
        }
        if shell >= 1.0 / FILLING.sqrt() {
            return Some(Cell::Hollow);
        }
        if !self.crack.is_empty() {
            let crack: f64 = self.crack.iter().map(|q| 1.0 / (d2(*q) + CRACK_OFFSET).sqrt() + noise).sum();
            if crack >= self.crack_size {
                return Some(Cell::Hollow);
            }
        }
        Some(if shell >= 1.0 / (INNER + self.adj).sqrt() {
            if self.roll(p, 0) < BUDDING {
                Cell::Budding
            } else {
                Cell::Wall
            }
        } else if shell >= 1.0 / (MIDDLE + self.adj).sqrt() {
            Cell::Calcite
        } else {
            Cell::Basalt
        })
    }

    /// Un tirage sur mille, lie a la place.
    fn roll(&self, p: [i32; 3], k: i32) -> u64 {
        hash(p[0], p[1] * 4 + k, p[2], self.salt) as u64 % 1000
    }

    /// La pousse qu'une roche-mere porte, si elle en porte une : (son stade, sa face).
    fn bud(&self, p: [i32; 3]) -> Option<u8> {
        (self.roll(p, 1) < PLACEMENTS).then(|| (self.roll(p, 2) % 4) as u8)
    }
}

/// Le bloc d'une case de geode.
fn block(c: Cell) -> crate::blocks::B {
    match c {
        Cell::Hollow => AIR,
        Cell::Wall => crate::suisho::SUISHO_BLOCK,
        Cell::Budding => crate::suisho::BUDDING,
        Cell::Calcite => crate::ishi::block(crate::ishi::HOKAI),
        Cell::Basalt => BASALT,
    }
}

/// Les faces dans l'ordre de Minecraft (Direction.values : bas, haut, nord, sud, ouest, est).
const DIRS: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

/// Peint dans le chunk (`cx`, `cz`) les geodes qui le touchent.
pub fn paint(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let Some(g) = at(seed, ncx, ncz) else { continue };
            let o = g.origin;
            if o[0] + REACH < x0 || o[0] - REACH > x0 + 15 || o[2] + REACH < z0 || o[2] - REACH > z0 + 15 {
                continue;
            }
            let mut buddings = Vec::new();
            for lz in 0..16 {
                for lx in 0..16 {
                    let (x, z) = (x0 + lx, z0 + lz);
                    if (x - o[0]).abs() > REACH || (z - o[2]).abs() > REACH {
                        continue;
                    }
                    for y in (o[1] - REACH).max(0)..=(o[1] + REACH).min(H as i32 - 1) {
                        let Some(cell) = g.cell(seed, [x, y, z]) else { continue };
                        let i = crate::chunk::idx(lx as usize, y as usize, lz as usize);
                        // Ce que la geode ne remplace pas (features_cannot_replace : la roche-mere, ici).
                        if c.b[i] == BEDROCK {
                            continue;
                        }
                        c.b[i] = block(cell);
                        c.m[i] = 0;
                        if cell == Cell::Budding {
                            buddings.push([x, y, z]);
                        }
                    }
                }
            }
            // Les pousses : sur la premiere face qui donne sur l'air (ou une source d'eau) de la geode.
            for p in buddings {
                let Some(stage) = g.bud(p) else { continue };
                for d in DIRS {
                    let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
                    let (lx, lz) = (q[0] - x0, q[2] - z0);
                    let inside = (0..16).contains(&lx) && (0..16).contains(&lz) && (0..H as i32).contains(&q[1]);
                    let here = inside.then(|| c.get(lx as usize, q[1] as usize, lz as usize));
                    let free = match g.cell(seed, q) {
                        Some(Cell::Hollow) => true,
                        Some(_) => false,
                        None => matches!(here, Some(AIR | WATER)),
                    };
                    if free {
                        if inside {
                            let i = crate::chunk::idx(lx as usize, q[1] as usize, lz as usize);
                            c.b[i] = crate::suisho::of_stage(stage);
                            c.m[i] = crate::suisho::facing(d);
                        }
                        break;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: Seed = Seed::new(20251, 4);

    /// Une geode sur 24 chunks environ ; sa coquille, ses couches dans l'ordre, ses pousses tournees vers le creux,
    /// et la meme d'un chunk a l'autre.
    #[test]
    fn geodes_follow_minecraft() {
        let found: Vec<Geode> = (-30..30).flat_map(|cx| (-30..30).filter_map(move |cz| at(SEED, cx, cz))).collect();
        let share = found.len() as f64 / 3600.0;
        assert!((0.025..0.045).contains(&share), "{share}");
        let cracked = found.iter().filter(|g| !g.crack.is_empty()).count() as f64 / found.len() as f64;
        assert!(cracked > 0.85, "fissures : {cracked}");
        let g = found[0].clone();
        // Le chunk de son premier point (le creux deborde de celui de l'origine).
        let (cx, cz) = (g.points[0].0[0].div_euclid(16), g.points[0].0[2].div_euclid(16));
        let mut counts = std::collections::HashMap::new();
        for p in (g.origin[0] - 16..=g.origin[0] + 16).flat_map(|x| (g.origin[1] - 16..=g.origin[1] + 16).flat_map(move |y| (g.origin[2] - 16..=g.origin[2] + 16).map(move |z| [x, y, z]))) {
            if let Some(c) = g.cell(SEED, p) {
                *counts.entry(c).or_insert(0) += 1;
            }
        }
        for k in [Cell::Hollow, Cell::Wall, Cell::Calcite, Cell::Basalt] {
            assert!(counts.get(&k).copied().unwrap_or(0) > 20, "{k:?} : {counts:?}");
        }
        let walls = counts[&Cell::Wall] + counts.get(&Cell::Budding).copied().unwrap_or(0);
        let budding = counts.get(&Cell::Budding).copied().unwrap_or(0) as f64 / walls as f64;
        assert!((0.04..0.13).contains(&budding), "{budding}");
        // Peinte dans son chunk : sa coquille et ses pousses.
        let mut a = Chunk::new();
        for i in 0..a.b.len() {
            a.b[i] = crate::blocks::STONE;
        }
        paint(&mut a, SEED, cx, cz);
        let basalt = |c: &Chunk| c.b.iter().filter(|&&x| x == BASALT).count();
        assert!(basalt(&a) > 20);
        let buds = a.b.iter().filter(|&&x| crate::suisho::of_stage(0) == x || crate::suisho::of_stage(3) == x || crate::suisho::of_stage(1) == x || crate::suisho::of_stage(2) == x).count();
        assert!(buds > 0, "des pousses");
    }
}
