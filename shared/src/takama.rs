//! Takamagahara de la generation 2 (l'End de Minecraft 26.3, en nos propres mots) :
//! - la hauteur des iles (EndIslandDensityFunction) : l'ile centrale, qui descend de 8 par case de 8 blocs depuis
//!   son centre ; au-dela de 1024 blocs, des iles semees une case de 16 blocs sur cent, chacune de sa pente ; entre
//!   les deux, le vide ;
//! - la densite : cette hauteur et un leger bruit 3D, aux coins de cellules de 8 x 4 x 8 blocs, interpoles, que deux
//!   glissements ferment vers le haut (des 56) et vers le bas (sous 32) : des iles bombees dessous, plates dessus ;
//! - cinq contrees : le centre (a moins de 1024 blocs), puis selon la hauteur au milieu de la case de 16 blocs, les
//!   hautes terres, les terres moyennes, les terres nues et les ilots ;
//! - le decor : l'arene du Ryujin au centre, les glycines celestes des hautes terres (0 a 3 par chunk), leurs portes
//!   du retour (une sur 700), les ilots flottants (un chunk sur 14).
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::Seed;
use crate::util::{hash, noise3, Rng};

/// La hauteur la plus haute ou peut monter la pierre des iles.
pub const TOP: i32 = 200;

/// Les contrees de Takamagahara.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Takama {
    /// L'ile du Ryujin et le vide qui l'entoure.
    Center,
    /// Hautes terres : la ou poussent les glycines.
    Highlands,
    Midlands,
    Barrens,
    /// Les ilots qui flottent.
    Islets,
}

impl Takama {
    pub fn name(self) -> &'static str {
        match self {
            Takama::Center => "Takamagahara",
            Takama::Highlands => "Hautes terres célestes",
            Takama::Midlands => "Terres célestes",
            Takama::Barrens => "Terres célestes nues",
            Takama::Islets => "Îlots célestes",
        }
    }
}

/// Une case de 16 blocs porte-t-elle une ile lointaine ? (le bruit simplexe sous −0,9 de Minecraft : une sur cent)
fn islet_cell(seed: Seed, o: i32, p: i32) -> bool {
    (o as i64 * o as i64 + p as i64 * p as i64) > 4096 && hash(o, 710, p, seed.wrapping_add(710)) % 100 == 0
}

/// La hauteur des iles a la case de 8 blocs (cx8, cz8) : de −100 a 80 (EndIslandDensityFunction.getHeightValue).
pub fn height(seed: Seed, cx8: i32, cz8: i32) -> f32 {
    let (i, j) = (cx8.div_euclid(2), cz8.div_euclid(2));
    let (k, l) = (cx8.rem_euclid(2), cz8.rem_euclid(2));
    let mut f = (100.0 - ((cx8 as f32).powi(2) + (cz8 as f32).powi(2)).sqrt() * 8.0).clamp(-100.0, 80.0);
    for m in -12..=12 {
        for n in -12..=12 {
            let (o, p) = (i + m, j + n);
            if islet_cell(seed, o, p) {
                let g = ((o.unsigned_abs() as f32 * 3439.0 + p.unsigned_abs() as f32 * 147.0) % 13.0) + 9.0;
                let (h, q) = ((k - m * 2) as f32, (l - n * 2) as f32);
                let r = (100.0 - (h * h + q * q).sqrt() * g).clamp(-100.0, 80.0);
                f = f.max(r);
            }
        }
    }
    f
}

/// La hauteur a un bloc, lissee entre les quatre cases de 8 qui l'entourent.
fn height_at(seed: Seed, x: i32, z: i32) -> f32 {
    let (cx, cz) = (x.div_euclid(8), z.div_euclid(8));
    let (tx, tz) = (x.rem_euclid(8) as f32 / 8.0, z.rem_euclid(8) as f32 / 8.0);
    let a = height(seed, cx, cz) + (height(seed, cx + 1, cz) - height(seed, cx, cz)) * tx;
    let b = height(seed, cx, cz + 1) + (height(seed, cx + 1, cz + 1) - height(seed, cx, cz + 1)) * tx;
    a + (b - a) * tz
}

/// La contree d'une colonne (TheEndBiomeSource).
pub fn biome(seed: Seed, x: i32, z: i32) -> Takama {
    let (cx, cz) = (x.div_euclid(16), z.div_euclid(16));
    if cx as i64 * cx as i64 + cz as i64 * cz as i64 <= 4096 {
        return Takama::Center;
    }
    let e = (height_at(seed, cx * 16 + 8, cz * 16 + 8) - 8.0) / 128.0;
    if e > 0.25 {
        Takama::Highlands
    } else if e >= -0.0625 {
        Takama::Midlands
    } else if e < -0.21875 {
        Takama::Islets
    } else {
        Takama::Barrens
    }
}

/// La densite brute en un point : la hauteur des iles, un leger bruit, les deux glissements.
fn density(seed: Seed, x: i32, y: i32, z: i32, h: f32) -> f32 {
    let n = noise3(x as f64 / 48.0, y as f64 / 24.0, z as f64 / 48.0, seed.wrapping_add(720)) * 0.12 + noise3(x as f64 / 16.0, y as f64 / 8.0, z as f64 / 16.0, seed.wrapping_add(721)) * 0.05;
    let d = (h - 8.0) / 128.0 + n;
    // Vers le haut, des 56 : la densite plonge vers −23,4 (sur 256 blocs).
    let t = ((y as f32 - 56.0) / 256.0).clamp(0.0, 1.0);
    let d = d + (-23.4375 - d) * t;
    // Vers le bas, sous 32 : elle tend vers −0,23 (a 4).
    let b = ((y as f32 - 4.0) / 28.0).clamp(0.0, 1.0);
    -0.234375 + (d + 0.234375) * b
}

/// Le relief d'un chunk : la pierre des iles.
pub fn chunk(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    const CW: i32 = 8;
    const CH: i32 = 4;
    const LEVELS: usize = (TOP / CH) as usize + 1;
    let mut corners = [[[0.0f32; LEVELS]; 3]; 3];
    let mut any = false;
    for (i, row) in corners.iter_mut().enumerate() {
        for (k, col) in row.iter_mut().enumerate() {
            let (x, z) = (cx * 16 + i as i32 * CW, cz * 16 + k as i32 * CW);
            let h = height(seed, x.div_euclid(8), z.div_euclid(8));
            for (l, d) in col.iter_mut().enumerate() {
                *d = density(seed, x, l as i32 * CH, z, h);
                any |= *d > 0.0;
            }
        }
    }
    if !any {
        return c;
    }
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (i, k) = (lx / CW as usize, lz / CW as usize);
            let (tx, tz) = ((lx % CW as usize) as f32 / CW as f32, (lz % CW as usize) as f32 / CW as f32);
            for y in 0..TOP {
                let l = (y / CH) as usize;
                let ty = (y % CH) as f32 / CH as f32;
                let at = |a: usize, b: usize, c: usize| corners[i + a][k + c][l + b];
                let lerp = |a: f32, b: f32, t: f32| a + (b - a) * t;
                let d = lerp(
                    lerp(lerp(at(0, 0, 0), at(1, 0, 0), tx), lerp(at(0, 0, 1), at(1, 0, 1), tx), tz),
                    lerp(lerp(at(0, 1, 0), at(1, 1, 0), tx), lerp(at(0, 1, 1), at(1, 1, 1), tx), tz),
                    ty,
                );
                if d > 0.0 {
                    c.set(lx, y as usize, lz, ZENITH_STONE);
                }
            }
        }
    }
    c
}

/// Le dessus de la pierre a une colonne, s'il y en a (la carte de hauteur des surfaces).
pub fn surface_y(seed: Seed, x: i32, z: i32) -> Option<i32> {
    let c = chunk(seed, x.div_euclid(16), z.div_euclid(16));
    let (lx, lz) = (x.rem_euclid(16) as usize, z.rem_euclid(16) as usize);
    (1..TOP).rev().find(|y| c.get(lx, *y as usize, lz) == ZENITH_STONE)
}

/// Le chunk decore : le relief, le decor de ses voisins qui deborde, celui du chunk.
pub fn generate(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut r = crate::meido::Region::with(cx, cz, TOP + 40, AIR, |x, z| chunk(seed, x, z));
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            decorate(&mut r, seed, ncx, ncz);
        }
    }
    let mut c = r.center();
    crate::tenku::paint(&mut c, seed, cx, cz);
    c
}

/// Le dessus de la pierre dans la region, s'il y en a.
fn top_in(r: &crate::meido::Region, x: i32, z: i32) -> Option<i32> {
    (1..TOP).rev().find(|y| r.get([x, *y, z]) == ZENITH_STONE)
}

fn decorate(r: &mut crate::meido::Region, seed: Seed, cx: i32, cz: i32) {
    let mut rng = Rng::new((hash(cx, 730, cz, seed.wrapping_add(730)) as u64) << 16 | 11);
    let (x0, z0) = (cx * 16, cz * 16);
    match biome(seed, x0 + 8, z0 + 8) {
        Takama::Highlands => {
            // Les glycines celestes : de 0 a 3 par chunk, sur la pierre des iles.
            for _ in 0..rng.range(0, 4) {
                let (x, z) = (x0 + rng.range(0, 16), z0 + rng.range(0, 16));
                let Some(y) = top_in(r, x, z) else { continue };
                let mut s = rng.next() as u64 | 1;
                let mut roll = |n: u32| {
                    s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    ((s >> 33) as u32) % n.max(1)
                };
                let plan = {
                    let get = |p: [i32; 3]| r.get(p);
                    crate::glycine::tree(get, [x, y + 1, z], crate::glycine::SPREAD, TOP + 30, &mut roll)
                };
                for (p, b, m) in plan {
                    r.set(p, b, m);
                }
            }
            // La porte du retour (end_gateway_return), une fois sur 700 : un voile dans son cadre de roche-mere, de 3
            // a 9 blocs au-dessus du sol.
            if rng.range(0, 700) == 0 {
                let (x, z) = (x0 + rng.range(0, 16), z0 + rng.range(0, 16));
                if let Some(y) = top_in(r, x, z) {
                    gateway(r, [x, y + rng.range(3, 10), z]);
                }
            }
        }
        Takama::Islets => {
            // Un ilot flottant, un chunk sur quatorze, de 55 a 70 (EndIslandFeature).
            if rng.range(0, 14) == 0 {
                let p = [x0 + rng.range(0, 16), rng.range(55, 71), z0 + rng.range(0, 16)];
                islet(r, &mut rng, p);
            }
        }
        _ => {}
    }
}

/// Un ilot qui flotte (EndIslandFeature) : un disque de 4 a 6 de rayon qui retrecit en descendant.
pub(crate) fn islet(r: &mut crate::meido::Region, rng: &mut Rng, p: [i32; 3]) {
    let mut f = rng.range(0, 3) as f32 + 4.0;
    let mut i = 0;
    while f > 0.5 {
        let n = f.ceil() as i32;
        for dz in -n..=n {
            for dx in -n..=n {
                if (dx * dx + dz * dz) as f32 <= (f + 1.0).powi(2) {
                    r.set([p[0] + dx, p[1] - i, p[2] + dz], ZENITH_STONE, 0);
                }
            }
        }
        f -= rng.range(0, 2) as f32 + 0.5;
        i += 1;
    }
}

/// Une porte celeste dans son cadre de roche-mere (EndGatewayFeature), le voile en `p`.
pub(crate) fn gateway(r: &mut crate::meido::Region, p: [i32; 3]) {
    for dy in -2..=2 {
        for dz in -1..=1 {
            for dx in -1..=1 {
                let (fx, fy, fz, far) = (dx == 0, dy == 0, dz == 0, i32::abs(dy) == 2);
                let b = if fx && fy && fz {
                    GATEWAY
                } else if (far && fx && fz) || ((fx || fz) && !far && !fy) {
                    BEDROCK
                } else {
                    AIR
                };
                r.set([p[0] + dx, p[1] + dy, p[2] + dz], b, 0);
            }
        }
    }
}

/// Ou mene une porte celeste du cercle (EndGatewayBlockEntity.findExitPortalXZPosTentative) : a 1024 blocs dans sa
/// direction, en revenant vers le centre par pas de 16 tant que la terre est la, puis en repartant jusqu'a 16 pas
/// pour en trouver ; None : rien trouve (on y fera un ilot).
pub fn exit_target(seed: Seed, gate: [i32; 3]) -> ([i32; 2], Option<i32>) {
    let (gx, gz) = (gate[0] as f64, gate[2] as f64);
    let len = (gx * gx + gz * gz).sqrt().max(1.0);
    let (ux, uz) = (gx / len, gz / len);
    let at = |k: f64| [(ux * k).floor() as i32, (uz * k).floor() as i32];
    let land = |p: [i32; 2]| {
        let c = chunk(seed, p[0].div_euclid(16), p[1].div_euclid(16));
        c.b.iter().any(|b| *b == ZENITH_STONE)
    };
    let mut k = 1024.0;
    for _ in 0..16 {
        if !land(at(k - 16.0)) {
            break;
        }
        k -= 16.0;
    }
    for _ in 0..16 {
        if land(at(k)) {
            break;
        }
        k += 16.0;
    }
    // Le plus haut sol du chunk trouve.
    let p = at(k);
    let (cx, cz) = (p[0].div_euclid(16), p[1].div_euclid(16));
    let c = chunk(seed, cx, cz);
    let mut best: Option<([i32; 2], i32)> = None;
    for lz in 0..16 {
        for lx in 0..16 {
            if let Some(y) = (1..TOP).rev().find(|y| c.get(lx, *y as usize, lz) == ZENITH_STONE) {
                if best.is_none_or(|b| y > b.1) {
                    best = Some(([cx * 16 + lx as i32, cz * 16 + lz as i32], y));
                }
            }
        }
    }
    match best {
        Some((xz, y)) => (xz, Some(y)),
        None => (p, None),
    }
}

/// Les sazae-oni des cites celestes qui tombent dans ce chunk.
pub fn city_guards(seed: Seed, cx: i32, cz: i32) -> Vec<([f64; 3], crate::mobs::Espece)> {
    crate::tenku::guards(seed, cx, cz)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: Seed = Seed::new(12345, 2);

    /// E9a : l'ile centrale, le vide, les iles lointaines au-dela de 1024 blocs, les contrees.
    #[test]
    fn the_islands_of_the_second_generation() {
        // L'ile centrale : de la pierre au centre, sa surface vers 60, du vide a 300 blocs.
        let s = surface_y(SEED, 0, 0).expect("ile centrale");
        assert!((55..=70).contains(&s), "{s}");
        let c = chunk(SEED, 0, 0);
        let bottom = (0..TOP).find(|y| c.get(0, *y as usize, 0) == ZENITH_STONE).unwrap();
        assert!(bottom < 30, "dessous {bottom}");
        for (x, z) in [(300, 0), (0, -500), (700, 700)] {
            assert!(surface_y(SEED, x, z).is_none(), "vide en {x} {z}");
        }
        // Au-dela de 1024 blocs : des iles, pas partout.
        let (mut land, mut total) = (0, 0);
        let mut kinds = std::collections::HashSet::new();
        for i in 0..40 {
            for k in 0..40 {
                let (x, z) = (1400 + i * 24, -600 + k * 24);
                total += 1;
                land += surface_y(SEED, x, z).is_some() as i32;
                kinds.insert(biome(SEED, x, z));
            }
        }
        assert!(land > total / 10 && land < total * 8 / 10, "terre {land} sur {total}");
        for k in [Takama::Highlands, Takama::Midlands, Takama::Barrens, Takama::Islets] {
            assert!(kinds.contains(&k), "{k:?}");
        }
        assert_eq!(biome(SEED, 0, 0), Takama::Center);
        // Une porte du cercle mene sur une ile lointaine.
        let (xz, y) = exit_target(SEED, [96, 75, 0]);
        assert!(xz[0] > 900, "{xz:?}");
        assert!(y.is_some());
    }

    /// E9a : les glycines des hautes terres, les ilots.
    #[test]
    fn the_far_islands_are_decorated() {
        let mut glycine = 0;
        let mut checked = 0;
        for i in 0..60 {
            let (cx, cz) = (90 + i, 3);
            if biome(SEED, cx * 16 + 8, cz * 16 + 8) != Takama::Highlands {
                continue;
            }
            checked += 1;
            let c = generate(SEED, cx, cz);
            glycine += c.b.iter().filter(|b| crate::glycine::is(**b)).count();
            if checked > 12 {
                break;
            }
        }
        assert!(checked > 0 && glycine > 10, "{checked} {glycine}");
    }

    /// La carte des iles vue d'en haut (le dessus de la pierre) et une coupe : SORTIE=dossier
    /// cargo test -p shared --lib carte_du_zenith -- --ignored
    #[test]
    #[ignore]
    fn carte_du_zenith() {
        let dir = std::env::var("SORTIE").unwrap();
        let n = 160usize;
        let (ox, oz) = (-1280i32, -1280i32);
        let mut out = format!("P6 {} {} 255\n", n * 16 / 2, n * 16 / 2).into_bytes();
        let mut tops = vec![0u8; n * 16 * n * 16];
        for cz in 0..n {
            for cx in 0..n {
                let c = chunk(SEED, ox / 16 + cx as i32, oz / 16 + cz as i32);
                for lz in 0..16 {
                    for lx in 0..16 {
                        let y = (1..TOP).rev().find(|y| c.get(lx, *y as usize, lz) == ZENITH_STONE).unwrap_or(0);
                        tops[(cz * 16 + lz) * n * 16 + cx * 16 + lx] = y as u8;
                    }
                }
            }
        }
        for z in (0..n * 16).step_by(2) {
            for x in (0..n * 16).step_by(2) {
                let y = tops[z * n * 16 + x];
                out.extend(if y == 0 { [10, 10, 30] } else { [y * 3, y * 3, (y as u16 * 2).min(255) as u8] });
            }
        }
        std::fs::write(format!("{dir}/zenith.ppm"), out).unwrap();
        let (w, h) = (512usize, 128usize);
        let mut out = format!("P6 {w} {h} 255\n").into_bytes();
        let chunks: Vec<Chunk> = (0..w as i32 / 16).map(|cx| generate(SEED, 1100 / 16 + cx, 0)).collect();
        for y in (0..h).rev() {
            for x in 0..w {
                let b = chunks[x / 16].get(x % 16, y, 8);
                out.extend(match b {
                    AIR => [10, 10, 30],
                    ZENITH_STONE => [220, 220, 160],
                    _ if crate::glycine::is(b) => [180, 100, 220],
                    _ => [255, 0, 0],
                });
            }
        }
        std::fs::write(format!("{dir}/zenith-coupe.ppm"), out).unwrap();
    }
}
