//! G83 : les sources d'iō enracinees (rooted_sulfur_spring de Minecraft, sulfur_caves de la 26.3), en generation 4.
//!
//! Les regles et les chiffres de Minecraft : une ou deux fois par chunk, une case tiree de la cote 0 a 320 (de −64 a
//! 256) ; si elle est d'air, on monte (12 cases au plus, dans l'air) jusqu'a un plafond plein, et la case d'air
//! dessous doit etre dans les grottes d'iō. De la, la racine (RootSystemFeature) monte de 184 cases au plus : la
//! premiere case d'air sous le ciel, cinq cases d'air au-dessus, et dont les quatre coins a huit cases ont du plein
//! deux cases plus bas et de l'air deux cases plus haut, recoit la source si elle est posee sur du plein qui n'est pas
//! de la lave. La source (sulfur_spring) : petite (200), moyenne (90), grande (20) ou tres grande (5) ; d'abord 64,
//! 80, 96 ou 128 cases de tuf (oya-ishi) jetees a 7, 8, 9 ou 10 cases (et 3 en hauteur) sur le plein a 4 cases au
//! plus dessous ; puis la vasque, de sept couches sous le sol et quatre dessus. Enfin la colonne de soufre sous la
//! source, du depart jusqu'a deux cases sous elle, vingt essais par etage a deux cases au plus de l'axe, sur la roche
//! et la terre ; et un bloc de soufre pendu au plafond du depart.
//!
//! Les vasques sont dessinees ici (Minecraft en a dix gabarits) a leurs tailles et dans leurs proportions : une
//! cuvette de tuf, de pierre, de granite (mikage) et de cinabre, au coeur de soufre ; une mare dont l'eau affleure
//! au sol, de une a trois cases de fond ; sous la mare, une funki-ishi (le soufre actif) sur la roche ardente, qui
//! jaillit ; autour, un rebord de soufre, des buttes de soufre et des iō-toge (pointes de soufre).

use crate::blocks::{solid, B, AIR, BEDROCK, DIRT, GRASS, GRAVEL, LAVA, MOSS, SAND, SLATE, SNOW_BLOCK, STONE, WATER};
use crate::chunk::{idx, Chunk, H};
use crate::gen::{Relief, Seed};
use crate::util::{hash, Rng};

/// Comment une case du plan se pose : par-dessus tout (sauf la roche-mere), sur du plein seulement, ou sur la roche
/// et la terre seulement (azalea_root_replaceable).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lay {
    Over,
    OnSolid,
    OnGround,
    /// Le soufre pendu : sur une case d'air sous un plafond plein.
    Hang,
}

pub type Plan = Vec<([i32; 3], B, u8, Lay)>;

/// Les tailles de source : poids, rayon de la vasque, rayon et fond de la mare, iō-toge, buttes par etage au-dessus du
/// sol, nombre de bouches, tuf jete et sa portee.
struct Size {
    weight: i32,
    radius: f64,
    pool: f64,
    depth: i32,
    spikes: i32,
    mounds: [i32; 3],
    vents: i32,
    tuff: i32,
    spread: i32,
}

const SIZES: [Size; 4] = [
    Size { weight: 200, radius: 4.3, pool: 1.5, depth: 1, spikes: 8, mounds: [6, 2, 1], vents: 1, tuff: 64, spread: 7 },
    Size { weight: 90, radius: 5.6, pool: 2.4, depth: 2, spikes: 16, mounds: [9, 4, 0], vents: 1, tuff: 80, spread: 8 },
    Size { weight: 20, radius: 6.3, pool: 2.9, depth: 2, spikes: 17, mounds: [11, 4, 2], vents: 1, tuff: 96, spread: 9 },
    Size { weight: 5, radius: 8.0, pool: 4.4, depth: 3, spikes: 38, mounds: [14, 5, 1], vents: 2, tuff: 128, spread: 10 },
];

/// Le soufre (iō-ishi).
fn io() -> B {
    crate::ishi::block(crate::ishi::IO)
}

/// La roche et la terre que la racine remplace (azalea_root_replaceable).
pub fn root_replaceable(b: B) -> bool {
    matches!(b, STONE | SLATE | DIRT | GRASS | GRAVEL | SAND | MOSS | SNOW_BLOCK) || crate::ishi::natural(b)
}

/// La forme triangulaire de Minecraft (trapezoid sans plateau) de −k a k.
fn tri(rng: &mut Rng, k: i32) -> i32 {
    rng.range(0, k + 1) - rng.range(0, k + 1)
}

/// Le plan des sources dont le depart est dans le chunk (scx, scz) : il deborde sur les chunks voisins (dix cases au
/// plus), et chaque chunk en tire les memes cases.
pub fn plan(seed: Seed, scx: i32, scz: i32) -> std::rc::Rc<Plan> {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<(u32, u8, i32, i32), std::rc::Rc<Plan>>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let key = (seed.n, seed.gen(), scx, scz);
    if let Some(p) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return p;
    }
    let p = std::rc::Rc::new(build(seed, scx, scz));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert(key, p.clone());
    });
    p
}

fn build(seed: Seed, scx: i32, scz: i32) -> Plan {
    let mut out = Plan::new();
    if seed.gen() < 4 || crate::sekai::flat_of(seed).is_some() {
        return out;
    }
    let mut rng = Rng::new((hash(scx, 8301, scz, seed.wrapping_add(8301)) as u64) << 32 | hash(scz, 8302, scx, seed.n) as u64);
    let mut relief = Relief::new(seed);
    for _ in 0..rng.range(1, 3) {
        let (x, z) = (scx * 16 + rng.range(0, 16), scz * 16 + rng.range(0, 16));
        let y = rng.range(0, 321);
        let sub = rng.next() as u64;
        // Les grottes d'iō d'abord (le test du biome, qui ne depend que de la case) : rien a lire sinon.
        let Some((lo, hi)) = crate::gen::io_band(seed, x, z) else { continue };
        if y > hi || y + 12 < lo {
            continue;
        }
        // La montee dans l'air jusqu'au plafond (environment_scan), puis la case d'air dessous.
        let mut q = y;
        let mut ceiling = None;
        for _ in 0..=12 {
            if q >= H as i32 {
                break;
            }
            let b = relief.get(x, q, z);
            if solid(b, 0) {
                ceiling = Some(q);
                break;
            }
            if b != AIR {
                break;
            }
            q += 1;
        }
        let Some(top) = ceiling else { continue };
        let o = top - 1;
        if o < y || !(lo..=hi).contains(&o) || relief.get(x, o, z) != AIR {
            continue;
        }
        rooted(&mut out, &mut relief, &mut Rng::new(sub | 1), seed, [x, o, z]);
    }
    out
}

/// La racine : de `o`, la place de la source, puis la source, la colonne de soufre et le soufre pendu.
fn rooted(out: &mut Plan, relief: &mut Relief, rng: &mut Rng, seed: Seed, o: [i32; 3]) {
    let [x, oy, z] = o;
    let surface = relief.top(x, z).max(seed.sea()) + 1;
    let mut spot = None;
    for i in 0..184 {
        let wy = oy + i + 1;
        if wy > surface || wy + 5 >= H as i32 {
            break;
        }
        if relief.get(x, wy, z) != AIR || !(1..=5).all(|k| relief.get(x, wy + k, z) == AIR) {
            continue;
        }
        let level = [[0, 1], [-1, 0], [0, -1], [1, 0]].iter().all(|d| {
            let (cx, cz) = (x + 8 * d[0], z + 8 * d[1]);
            relief.get(cx, wy - 2, cz) != AIR && relief.get(cx, wy + 2, cz) == AIR
        });
        if !level {
            continue;
        }
        let below = relief.get(x, wy - 1, z);
        if below == LAVA || !solid(below, 0) {
            return;
        }
        spot = Some(wy);
        break;
    }
    let Some(sy) = spot else { return };
    spring(out, relief, rng, [x, sy, z]);
    // La colonne de soufre, du depart a deux cases sous la source.
    for y in oy..sy - 1 {
        for _ in 0..20 {
            let (dx, dz) = (rng.range(0, 3) - rng.range(0, 3), rng.range(0, 3) - rng.range(0, 3));
            out.push(([x + dx, y, z + dz], io(), 0, Lay::OnGround));
        }
    }
    out.push((o, io(), 0, Lay::Hang));
}

/// La source posee en `p` (la case d'air au-dessus du sol).
fn spring(out: &mut Plan, relief: &mut Relief, rng: &mut Rng, p: [i32; 3]) {
    let total: i32 = SIZES.iter().map(|s| s.weight).sum();
    let mut roll = rng.range(0, total);
    let size = SIZES.iter().find(|s| {
        roll -= s.weight;
        roll < 0
    });
    let size = size.unwrap_or(&SIZES[0]);
    // Le tuf jete autour, sur le plein a quatre cases au plus dessous.
    for _ in 0..size.tuff {
        let (tx, ty, tz) = (p[0] + tri(rng, size.spread), p[1] + tri(rng, 3), p[2] + tri(rng, size.spread));
        if let Some(fy) = (0..=4).map(|k| ty - k).find(|y| solid(relief.get(tx, *y, tz), 0)) {
            out.push(([tx, fy, tz], crate::ishi::block(crate::ishi::OYA), 0, Lay::OnSolid));
        }
    }
    let r = size.radius;
    // Le bord de la vasque ondule (huit rayons tires, lisses entre eux).
    let wob: Vec<f64> = (0..8).map(|_| 0.85 + rng.d() * 0.3).collect();
    let reach = |dx: i32, dz: i32| {
        let a = (dz as f64).atan2(dx as f64) / std::f64::consts::TAU * 8.0;
        let a = a.rem_euclid(8.0);
        let (i, t) = (a.floor() as usize % 8, a.fract());
        r * (wob[i] * (1.0 - t) + wob[(i + 1) % 8] * t)
    };
    let pc = [rng.range(-1, 2), rng.range(-1, 2)];
    let pool_wob = 0.85 + rng.d() * 0.3;
    // La mare : l'eau affleure a la cote du sol (p.y − 1), plus etroite a chaque case de fond.
    let water = |dx: i32, dz: i32, k: i32| {
        let d = (((dx - pc[0]) * (dx - pc[0]) + (dz - pc[1]) * (dz - pc[1])) as f64).sqrt();
        k < size.depth && d <= size.pool * pool_wob * (1.0 - 0.3 * k as f64)
    };
    let ri = r.ceil() as i32 + 1;
    let mut cells: std::collections::HashMap<[i32; 3], B> = std::collections::HashMap::new();
    let mixed = |rng: &mut Rng| match rng.range(0, 100) {
        0..40 => crate::ishi::block(crate::ishi::OYA),
        40..60 => STONE,
        60..80 => crate::ishi::block(crate::ishi::MIKAGE),
        80..94 => crate::ishi::block(crate::ishi::SHINSHA),
        _ => io(),
    };
    for dz in -ri..=ri {
        for dx in -ri..=ri {
            let d = ((dx * dx + dz * dz) as f64).sqrt();
            let edge = reach(dx, dz);
            for dy in -7..=-1 {
                // La cuvette : pleine sur six couches, plus etroite sur la plus basse.
                if d > edge * if dy == -7 { 0.75 } else { 1.0 } {
                    continue;
                }
                let n = d / edge;
                let b = if water(dx, dz, -1 - dy) {
                    WATER
                } else if dy >= -2 && n < 0.6 {
                    io()
                } else if dy >= -2 && n < 0.8 {
                    if rng.range(0, 2) == 0 {
                        crate::ishi::block(crate::ishi::SHINSHA)
                    } else {
                        crate::ishi::block(crate::ishi::MIKAGE)
                    }
                } else if dy >= -2 {
                    if rng.range(0, 5) == 0 {
                        STONE
                    } else {
                        crate::ishi::block(crate::ishi::OYA)
                    }
                } else {
                    mixed(rng)
                };
                cells.insert([dx, dy, dz], b);
            }
            // Au-dessus du sol : l'air, sur la vasque.
            if d <= edge {
                for dy in 0..=3 {
                    cells.insert([dx, dy, dz], AIR);
                }
            }
        }
    }
    // Le fond de la mare est de soufre.
    let wet: Vec<[i32; 3]> = cells.iter().filter(|(_, b)| **b == WATER).map(|(k, _)| *k).collect();
    for w in &wet {
        let under = [w[0], w[1] - 1, w[2]];
        if cells.get(&under).is_some_and(|b| *b != WATER) {
            cells.insert(under, io());
        }
    }
    // Les bouches : sous l'eau la plus profonde, une funki-ishi sur la roche ardente.
    let mut deep: Vec<[i32; 3]> = wet.clone();
    deep.sort_by_key(|w| (w[1], (w[0] - pc[0]).abs() + (w[2] - pc[1]).abs(), w[0], w[2]));
    let mut vents: Vec<[i32; 3]> = Vec::new();
    for w in deep {
        if vents.len() as i32 >= size.vents {
            break;
        }
        if vents.iter().any(|v| (v[0] - w[0]).abs() + (v[2] - w[2]).abs() < 3) || cells.get(&[w[0], w[1] - 1, w[2]]).is_none() {
            continue;
        }
        cells.insert([w[0], w[1] - 1, w[2]], crate::kanketsu::FUNKI);
        cells.insert([w[0], w[1] - 2, w[2]], crate::awa::ARDENT);
        vents.push(w);
    }
    // Le rebord de soufre au ras du sol, autour de l'eau.
    let surface_water: std::collections::HashSet<[i32; 2]> = wet.iter().filter(|w| w[1] == -1).map(|w| [w[0], w[2]]).collect();
    for dz in -ri..=ri {
        for dx in -ri..=ri {
            if surface_water.contains(&[dx, dz]) || cells.get(&[dx, 0, dz]) != Some(&AIR) {
                continue;
            }
            let near = (-1..=1).any(|a| (-1..=1).any(|b| surface_water.contains(&[dx + a, dz + b])));
            if near && rng.range(0, 5) != 0 {
                cells.insert([dx, 0, dz], io());
            }
        }
    }
    // Les buttes de soufre, etage par etage, sur du soufre.
    for (k, n) in size.mounds.iter().enumerate() {
        let dy = k as i32;
        let mut spots: Vec<[i32; 3]> = cells.iter().filter(|(c, b)| c[1] == dy && **b == AIR && cells.get(&[c[0], dy - 1, c[2]]).is_some_and(|u| *u == io())).map(|(c, _)| *c).collect();
        spots.sort();
        for _ in 0..*n {
            if spots.is_empty() {
                break;
            }
            let i = rng.range(0, spots.len() as i32) as usize;
            cells.insert(spots.swap_remove(i), io());
        }
    }
    // Les iō-toge, dressees sur le soufre a l'air libre.
    let mut tops: Vec<[i32; 3]> = cells.iter().filter(|(c, b)| c[1] >= 0 && c[1] < 3 && **b == AIR && cells.get(&[c[0], c[1] - 1, c[2]]).is_some_and(|u| *u == io())).map(|(c, _)| *c).collect();
    tops.sort();
    let mut spikes = Vec::new();
    for _ in 0..size.spikes {
        if tops.is_empty() {
            break;
        }
        let i = rng.range(0, tops.len() as i32) as usize;
        spikes.push(tops.swap_remove(i));
    }
    let mut keys: Vec<&[i32; 3]> = cells.keys().collect();
    keys.sort_by_key(|k| (k[1], k[2], k[0]));
    for k in keys {
        out.push(([p[0] + k[0], p[1] + k[1], p[2] + k[2]], cells[k], 0, Lay::Over));
    }
    for s in spikes {
        out.push(([p[0] + s[0], p[1] + s[1], p[2] + s[2]], crate::kanketsu::TOGE, crate::shonyu::meta(false, crate::shonyu::TIP), Lay::Over));
    }
}

/// Les sources des chunks voisins, dans ce chunk.
pub fn springs(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    if seed.gen() < 4 {
        return;
    }
    for scx in cx - 1..=cx + 1 {
        for scz in cz - 1..=cz + 1 {
            let plan = plan(seed, scx, scz);
            for (p, b, m, lay) in plan.iter() {
                let (x, z) = (p[0] - cx * 16, p[2] - cz * 16);
                if !(0..16).contains(&x) || !(0..16).contains(&z) || !(1..H as i32 - 1).contains(&p[1]) {
                    continue;
                }
                let (x, y, z) = (x as usize, p[1] as usize, z as usize);
                let i = idx(x, y, z);
                let here = c.b[i];
                let ok = here != BEDROCK
                    && match lay {
                        Lay::Over => true,
                        Lay::OnSolid => solid(here, c.m[i]),
                        Lay::OnGround => root_replaceable(here),
                        Lay::Hang => here == AIR && solid(c.get(x, y + 1, z), 0),
                    };
                if ok {
                    c.b[i] = *b;
                    c.m[i] = *m;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G83 : les sources d'iō de Minecraft : au-dessus des grottes d'iō seulement, une vasque dont la mare a sa bouche
    /// (funki-ishi sur roche ardente) et une colonne de soufre qui descend jusqu'a la grotte ; les chunks voisins en
    /// tirent les memes cases.
    #[test]
    fn rooted_sulfur_springs_like_minecraft() {
        let seed = Seed::new(20251, 4);
        let (mut found, mut tried) = (Vec::new(), 0);
        'search: for r in 0..400i32 {
            for scx in -r..=r {
                for scz in [-r, r] {
                    tried += 1;
                    let p = plan(seed, scx, scz);
                    if !p.is_empty() {
                        found.push((scx, scz));
                        if found.len() >= 3 {
                            break 'search;
                        }
                    }
                }
            }
        }
        assert!(!found.is_empty(), "aucune source sur {tried} chunks");
        let io = io();
        for (scx, scz) in found {
            let p = plan(seed, scx, scz);
            let over: std::collections::HashMap<[i32; 3], B> = p.iter().filter(|e| e.3 == Lay::Over).map(|e| (e.0, e.1)).collect();
            let water = over.values().filter(|b| **b == WATER).count();
            assert!(water >= 3, "la mare : {water}");
            let vent = over.iter().find(|(_, b)| **b == crate::kanketsu::FUNKI).map(|(k, _)| *k).expect("la bouche");
            assert_eq!(over.get(&[vent[0], vent[1] - 1, vent[2]]), Some(&crate::awa::ARDENT), "sur la roche ardente");
            assert_eq!(over.get(&[vent[0], vent[1] + 1, vent[2]]), Some(&WATER), "sous l'eau");
            assert!(over.values().filter(|b| **b == crate::ishi::block(crate::ishi::OYA)).count() > 20, "la cuvette de tuf");
            assert!(over.values().any(|b| *b == crate::kanketsu::TOGE), "les iō-toge");
            // La colonne de soufre descend de la source jusqu'au plafond de la grotte d'iō, ou pend un bloc de soufre.
            let hang = p.iter().find(|e| e.3 == Lay::Hang).expect("le soufre pendu").0;
            assert_eq!(crate::gen::cavern_here(seed, hang[0], hang[1], hang[2]), crate::gen::Cavern::Io);
            let roots: Vec<i32> = p.iter().filter(|e| e.3 == Lay::OnGround).map(|e| e.0[1]).collect();
            assert!(roots.iter().all(|y| *y >= hang[1] && *y < vent[1] + 8) && roots.contains(&hang[1]));
            assert!(p.iter().all(|e| e.1 != io || (e.0[0] - hang[0]).abs() <= 10 && (e.0[2] - hang[2]).abs() <= 10));
            // Dans le monde : les chunks de la source en ont les memes cases, a cheval sur leurs bords.
            let wet: Vec<[i32; 3]> = over.iter().filter(|(_, b)| **b == WATER).map(|(k, _)| *k).collect();
            let mut chunks = std::collections::HashMap::new();
            for w in wet.iter().chain([&vent]) {
                let key = (w[0].div_euclid(16), w[2].div_euclid(16));
                let c = chunks.entry(key).or_insert_with(|| crate::gen::generate(0, seed, key.0, key.1));
                let got = c.get(w[0].rem_euclid(16) as usize, w[1] as usize, w[2].rem_euclid(16) as usize);
                assert_eq!(got, over[w], "{w:?} dans le chunk {key:?}");
            }
        }
    }
}
