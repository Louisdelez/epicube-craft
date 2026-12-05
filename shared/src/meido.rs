//! Le relief de Yomi de la generation 2 (le Nether de Minecraft 26.3, en nos propres mots) :
//! - 128 blocs de haut, roche-mere en degrade au fond (pleine en 0, puis 80, 60, 40, 20 %) et au plafond (pleine en
//!   127, puis 80 a 20 % en descendant) ;
//! - la densite : un bruit 3D lent aux coins de cellules de 4 x 8 x 4 blocs, interpole, que deux glissements rendent
//!   pleine vers le plafond (de 104 a 128) et vers le fond (de −8 a 24) : de grandes cavernes, des piliers, des
//!   ponts ; la mer de lave remplit le vide sous 32 ;
//! - cinq contrees au plus proche de deux bruits climatiques (temperature, vegetation), avec leur ecart : landes de
//!   braise (0, 0), vallee des ames (0, −0,5), bois de higanbana (0,4, 0), bois d'asagi (0, 0,5 ; ecart 0,375),
//!   coulees de basalte (−0,5, 0 ; ecart 0,175) ;
//! - les sols et plafonds de chaque contree (les regles de surface) : mousses et blocs de reishi dans les bois,
//!   sable et terre des ames dans la vallee, basalte et sumi-ishi dans les coulees, sable des ames et gravier au
//!   bord de la lave dans les landes.
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::{Seed, Yomi};
use crate::util::{hash, noise2, noise3};

/// Le haut de Yomi (le dernier bloc, de roche-mere).
pub const TOP: i32 = 127;
/// La mer de lave : le vide sous ce niveau est de lave.
pub const LAVA_SEA: i32 = 32;
const CW: i32 = 4;
const CH: i32 = 8;
const LEVELS: usize = (TOP as usize + 1) / CH as usize + 1;

/// Un bruit climatique : deux octaves lentes (la premiere a 128 blocs), etirees vers la repartition de Minecraft.
fn field(seed: Seed, k: u32, x: f64, z: f64) -> f32 {
    let s = seed.wrapping_add(k);
    let n = noise2(x / 200.0, z / 200.0, s) + 0.5 * noise2(x / 100.0, z / 100.0, s.wrapping_add(7));
    (n * 0.9).clamp(-1.0, 1.0)
}

/// La contree de Yomi a cette colonne : la plus proche des cinq, ecart compris.
pub fn biome(seed: Seed, x: i32, z: i32) -> Yomi {
    let (fx, fz) = (x as f64, z as f64);
    // Le decalage des bruits (shift), pour casser les lignes droites.
    let sx = fx + noise2(fx / 96.0, fz / 96.0, seed.wrapping_add(600)) as f64 * 8.0;
    let sz = fz + noise2(fx / 96.0, fz / 96.0, seed.wrapping_add(601)) as f64 * 8.0;
    let t = field(seed, 610, sx, sz);
    let v = field(seed, 620, sx, sz);
    const POINTS: [(Yomi, f32, f32, f32); 5] = [
        (Yomi::Wastes, 0.0, 0.0, 0.0),
        (Yomi::Souls, 0.0, -0.5, 0.0),
        (Yomi::Crimson, 0.4, 0.0, 0.0),
        (Yomi::Warped, 0.0, 0.5, 0.375),
        (Yomi::Basalt, -0.5, 0.0, 0.175),
    ];
    let d = |p: &(Yomi, f32, f32, f32)| (t - p.1).powi(2) + (v - p.2).powi(2) + p.3 * p.3;
    POINTS.iter().min_by(|a, b| d(a).total_cmp(&d(b))).map_or(Yomi::Wastes, |p| p.0)
}

/// La densite brute en un coin : le bruit 3D en trois octaves, puis les glissements du plafond et du fond.
fn density(seed: Seed, x: i32, y: i32, z: i32) -> f32 {
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let s = seed.wrapping_add(630);
    let mut n = 0.0;
    let mut amp = 1.0f32;
    let mut f = 1.0f64;
    for o in 0..4u32 {
        n += noise3(fx / 64.0 * f, fy / 40.0 * f, fz / 64.0 * f, s.wrapping_add(o * 17)) * amp;
        amp *= 0.5;
        f *= 2.0;
    }
    let mut d = n * 0.85 - 0.3;
    // Le plafond : de 104 a 128, la densite glisse vers 0,9375.
    let top = ((y as f32 - 104.0) / 24.0).clamp(0.0, 1.0);
    d = d + (0.9375 - d) * top;
    // Le fond : de 24 a −8, vers 2,5.
    let bottom = ((24.0 - y as f32) / 32.0).clamp(0.0, 1.0);
    d + (2.5 - d) * bottom
}

/// Roche-mere ? Pleine en 0 et en 127, puis 80, 60, 40, 20 % en s'eloignant.
pub fn bedrock(seed: Seed, x: i32, y: i32, z: i32) -> bool {
    let k = if y <= 4 { y } else if y >= TOP - 4 { TOP - y } else { return false };
    k == 0 || (hash(x, y, z, seed.wrapping_add(640)) % 5) as i32 >= k
}

/// Le chunk de Yomi de la generation 2 : la roche, la lave, la roche-mere, puis les sols et plafonds.
pub fn chunk(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    // Les coins des cellules : 5 x 5 colonnes de 17 niveaux.
    let mut corners = [[[0.0f32; LEVELS]; 5]; 5];
    for (i, row) in corners.iter_mut().enumerate() {
        for (k, col) in row.iter_mut().enumerate() {
            for (l, d) in col.iter_mut().enumerate() {
                *d = density(seed, cx * 16 + i as i32 * CW, l as i32 * CH, cz * 16 + k as i32 * CW);
            }
        }
    }
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
            let (i, k) = (lx / CW as usize, lz / CW as usize);
            let (tx, tz) = ((lx % CW as usize) as f32 / CW as f32, (lz % CW as usize) as f32 / CW as f32);
            for y in 0..=TOP {
                let l = (y / CH) as usize;
                let ty = (y % CH) as f32 / CH as f32;
                let at = |a: usize, b: usize, c: usize| corners[i + a][k + c][l + b];
                let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let d = lerp(
                    lerp(lerp(at(0, 0, 0), at(1, 0, 0), tx), lerp(at(0, 0, 1), at(1, 0, 1), tx), tz),
                    lerp(lerp(at(0, 1, 0), at(1, 1, 0), tx), lerp(at(0, 1, 1), at(1, 1, 1), tx), tz),
                    ty,
                );
                let b = if bedrock(seed, x, y, z) {
                    BEDROCK
                } else if d > 0.0 {
                    ABYSS_ROCK
                } else if y < LAVA_SEA {
                    LAVA
                } else {
                    AIR
                };
                if b != AIR {
                    c.set(lx, y as usize, lz, b);
                }
            }
            surface(&mut c, seed, lx, lz, x, z, biome(seed, x, z));
        }
    }
    c
}

/// Les sols et plafonds d'une colonne (les regles de surface du Nether) : sous chaque sol (la roche qui a de l'air
/// ou de la lave au-dessus) et au-dessus de chaque plafond, une couche d'environ trois blocs (de 0 a 6, selon un
/// bruit) prend la matiere de sa contree. Les bruits de surface se lisent a plat, comme dans Minecraft.
fn surface(c: &mut Chunk, seed: Seed, lx: usize, lz: usize, x: i32, z: i32, biome: Yomi) {
    let flat = |k: u32, scale: f64| noise2(x as f64 / scale, z as f64 / scale, seed.wrapping_add(k));
    let depth = (3.0 + flat(650, 16.0) * 2.75 + (hash(x, 0, z, seed.wrapping_add(651)) % 4) as f32 * 0.0625) as i32;
    // Le selecteur (basalte ou sumi-ishi, sable ou terre des ames), les taches de gravier, la couche de sable des
    // ames au bord de la lave, les trous nus des bois et leurs taches de reishi.
    let selector = flat(652, 16.0) > 0.0;
    let gravel = flat(653, 32.0) > 0.0;
    let soul_layer = flat(654, 64.0) > 0.0;
    let gravel_layer = flat(655, 32.0) > 0.05;
    let bare = flat(656, 8.0) > 0.4;
    let wart = flat(657, 8.0) > 0.62;
    let solid = |b: B| b == ABYSS_ROCK || b == BEDROCK;
    let mut y = 0;
    while y <= TOP {
        if !solid(c.get(lx, y as usize, lz)) {
            y += 1;
            continue;
        }
        let lo = y;
        while y < TOP && solid(c.get(lx, y as usize + 1, lz)) {
            y += 1;
        }
        let hi = y;
        y += 1;
        let (open_above, open_below) = (hi < TOP, lo > 0);
        for v in lo..=hi {
            if c.get(lx, v as usize, lz) != ABYSS_ROCK {
                continue;
            }
            let above = hi - v;
            let below = v - lo;
            let floor = open_above && above <= depth;
            let on_floor = open_above && above == 0;
            let ceil = open_below && below <= depth;
            let near_lava = (30..=35).contains(&v);
            let to = match biome {
                Yomi::Basalt if ceil => BASALT,
                Yomi::Basalt if floor => {
                    if gravel && near_lava {
                        GRAVEL
                    } else if selector {
                        BASALT
                    } else {
                        crate::ishi::block(crate::ishi::SUMI)
                    }
                }
                Yomi::Souls if ceil || floor => {
                    if floor && gravel && near_lava {
                        GRAVEL
                    } else if selector {
                        SOUL_SAND
                    } else {
                        crate::yomi::TAMA_TSUCHI
                    }
                }
                Yomi::Crimson | Yomi::Warped if on_floor && v >= 31 && !bare => {
                    let warped = biome == Yomi::Warped;
                    match (wart, warped) {
                        (true, false) => crate::yomi::KOBU,
                        (true, true) => crate::yomi::KOBU_ASAGI,
                        (false, false) => CRIMSON_MOSS,
                        (false, true) => crate::yomi::ASAGI_KOKE,
                    }
                }
                Yomi::Wastes if floor && soul_layer && near_lava && !on_floor => SOUL_SAND,
                Yomi::Wastes if on_floor && gravel_layer && (31..=35).contains(&v) => GRAVEL,
                Yomi::Wastes if on_floor && soul_layer && near_lava => SOUL_SAND,
                _ => continue,
            };
            c.set(lx, v as usize, lz, to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: Seed = Seed::new(12345, 2);

    /// E8b : roche-mere en degrade en haut et en bas, mer de lave sous 32, de grandes cavernes, les cinq contrees
    /// en parts raisonnables, et leurs sols.
    #[test]
    fn yomi_of_the_second_generation() {
        let mut counts = std::collections::HashMap::new();
        for i in 0..80 {
            for k in 0..80 {
                *counts.entry(biome(SEED, i * 40 - 1600, k * 40 - 1600)).or_insert(0) += 1;
            }
        }
        for y in [Yomi::Wastes, Yomi::Souls, Yomi::Crimson, Yomi::Warped, Yomi::Basalt] {
            let n = counts.get(&y).copied().unwrap_or(0);
            println!("{y:?} : {n} sur 6400");
            assert!((500..2600).contains(&n), "{y:?} : {n} sur 6400");
        }
        let (mut air, mut lava, mut total) = (0, 0, 0);
        let mut found = std::collections::HashSet::new();
        for cx in -6..6 {
            for cz in -6..6 {
                let c = chunk(SEED, cx * 9, cz * 9);
                for lz in 0..16 {
                    for lx in 0..16 {
                        assert_eq!(c.get(lx, 0, lz), BEDROCK);
                        assert_eq!(c.get(lx, TOP as usize, lz), BEDROCK);
                        assert_ne!(c.get(lx, 5, lz), BEDROCK);
                        assert_ne!(c.get(lx, TOP as usize - 5, lz), BEDROCK);
                        for y in 1..TOP as usize {
                            let b = c.get(lx, y, lz);
                            total += 1;
                            if b == AIR {
                                air += 1;
                                assert!(y >= LAVA_SEA as usize);
                            }
                            if b == LAVA {
                                lava += 1;
                            }
                            found.insert(b);
                        }
                        assert_eq!(c.get(lx, 128, lz), AIR);
                    }
                }
            }
        }
        let open = (air + lava) as f32 / total as f32;
        assert!((0.2..0.6).contains(&open), "vide {open}");
        for b in [CRIMSON_MOSS, crate::yomi::ASAGI_KOKE, SOUL_SAND, crate::yomi::TAMA_TSUCHI, BASALT, GRAVEL] {
            assert!(found.contains(&b), "{:?} manque", crate::props::key(b));
        }
    }

    /// Une coupe de Yomi et la carte de ses contrees, pour les regarder : SORTIE=dossier
    /// cargo test -p shared --lib coupe_de_yomi -- --ignored
    #[test]
    #[ignore]
    fn coupe_de_yomi() {
        let dir = std::env::var("SORTIE").unwrap();
        let color = |b: B| -> [u8; 3] {
            match b {
                AIR => [20, 12, 14],
                LAVA => [240, 110, 20],
                BEDROCK => [60, 60, 60],
                ABYSS_ROCK => [110, 40, 40],
                CRIMSON_MOSS => [180, 30, 40],
                SOUL_SAND => [90, 70, 55],
                BASALT => [80, 80, 90],
                GRAVEL => [140, 130, 125],
                _ if b == crate::yomi::ASAGI_KOKE => [30, 150, 140],
                _ if b == crate::yomi::TAMA_TSUCHI => [70, 55, 45],
                _ if b == crate::yomi::KOBU => [130, 10, 20],
                _ if b == crate::yomi::KOBU_ASAGI => [20, 110, 100],
                _ => [40, 40, 45],
            }
        };
        let (w, h) = (768usize, 128usize);
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        let chunks: Vec<Chunk> = (0..w as i32 / 16).map(|cx| chunk(SEED, cx, 0)).collect();
        for y in (0..h).rev() {
            for x in 0..w {
                out.extend(color(chunks[x / 16].get(x % 16, y, 5)));
            }
        }
        std::fs::write(format!("{dir}/coupe.ppm"), out).unwrap();
        let n = 512usize;
        let mut out = format!("P6 {n} {n} 255\n").into_bytes();
        for z in 0..n {
            for x in 0..n {
                out.extend(match biome(SEED, x as i32 * 4, z as i32 * 4) {
                    Yomi::Wastes => [150, 50, 40],
                    Yomi::Souls => [100, 80, 60],
                    Yomi::Crimson => [200, 20, 40],
                    Yomi::Warped => [30, 160, 150],
                    Yomi::Basalt => [90, 90, 100],
                });
            }
        }
        std::fs::write(format!("{dir}/contrees.ppm"), out).unwrap();
    }
}
