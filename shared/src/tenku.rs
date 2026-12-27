//! Les cites celestes de Takamagahara, generation 2 (les cites de l'End de Minecraft 26.3, en nos propres mots) :
//! - une place par region de 20 chunks, a 11 au moins de ses voisines (repartition triangulaire), dans les hautes
//!   terres et les terres celestes, la ou l'ile tient a 60 au moins sous ses cinq coins ;
//! - une tour de depart, puis des ponts qui menent a d'autres tours, jusqu'a trois de profondeur : tours de jade
//!   lilas a piliers, etages de cinq, fenetres, toits de tuiles en pagode coiffes d'un shakujo ; des tours larges
//!   aux deux coffres du tresor celeste ;
//! - une fois sur deux, au bout d'un pont, un navire celeste : sa coque de jade, son mat et sa voile, la tete du
//!   Ryujin a la proue, deux coffres, et dans la tokonoma de la poupe, la robe hagoromo (l'elytre) ;
//! - des sazae-oni veillent dans les tours et sur le pont du navire.
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::Seed;
use crate::items::{self, Id, Slot, Stack};
use crate::util::{hash, Rng};
use std::collections::HashMap;
use std::rc::Rc;

/// La table des coffres des cites (end_city_treasure).
pub const LOOT: u8 = 40;

/// Une cite : ses blocs, ses gardes, ses tokonoma garnies.
#[derive(Default, Debug)]
pub struct City {
    pub origin: [i32; 3],
    pub blocks: HashMap<[i32; 3], (B, u8)>,
    pub guards: Vec<[i32; 3]>,
    pub frames: Vec<([i32; 3], Id)>,
    pub ship: bool,
}

/// La place de la cite dont le depart tombe dans ce chunk, s'il y en a une.
pub fn start(seed: Seed, cx: i32, cz: i32) -> Option<[i32; 3]> {
    let (rx, rz) = (cx.div_euclid(20), cz.div_euclid(20));
    let mut rng = Rng::new((hash(rx, 740, rz, seed.wrapping_add(10387313)) as u64) << 12 | 13);
    let ox = rx * 20 + (rng.range(0, 9) + rng.range(0, 9)) / 2;
    let oz = rz * 20 + (rng.range(0, 9) + rng.range(0, 9)) / 2;
    if (ox, oz) != (cx, cz) {
        return None;
    }
    if !matches!(crate::takama::biome(seed, cx * 16 + 8, cz * 16 + 8), crate::takama::Takama::Highlands | crate::takama::Takama::Midlands) {
        return None;
    }
    let c = crate::takama::chunk(seed, cx, cz);
    let top = |lx: usize, lz: usize| (1..crate::takama::TOP).rev().find(|y| c.get(lx, *y as usize, lz) == ZENITH_STONE).unwrap_or(0);
    let low = [(3, 3), (3, 12), (12, 3), (12, 12), (8, 8)].iter().map(|&(x, z)| top(x, z)).min().unwrap_or(0);
    (low >= 60).then_some([cx * 16 + 8, low + 1, cz * 16 + 8])
}

thread_local! {
    static CACHE: std::cell::RefCell<HashMap<(Seed, i32, i32), Option<Rc<City>>>> = std::cell::RefCell::new(HashMap::new());
}

/// La cite partie de ce chunk, toute dessinee (gardee en memoire).
pub fn city(seed: Seed, cx: i32, cz: i32) -> Option<Rc<City>> {
    if let Some(c) = CACHE.with(|m| m.borrow().get(&(seed, cx, cz)).cloned()) {
        return c;
    }
    let c = start(seed, cx, cz).map(|o| Rc::new(plan(seed, o)));
    CACHE.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 4096 {
            m.clear();
        }
        m.insert((seed, cx, cz), c.clone());
    });
    c
}

/// Les cites dont un bloc peut tomber dans ce chunk (elles tiennent dans 64 blocs autour de leur depart).
pub fn near(seed: Seed, cx: i32, cz: i32) -> Vec<Rc<City>> {
    let mut v = Vec::new();
    for dz in -4..=4 {
        for dx in -4..=4 {
            if let Some(c) = city(seed, cx + dx, cz + dz) {
                v.push(c);
            }
        }
    }
    v
}

/// Dessine dans le chunk les cites qui y passent ; les tokonoma garnies gardent leur objet dans la parure.
pub fn paint(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    for city in near(seed, cx, cz) {
        for (p, (b, m)) in &city.blocks {
            if p[0].div_euclid(16) == cx && p[2].div_euclid(16) == cz && (1..crate::chunk::H as i32).contains(&p[1]) {
                let i = crate::chunk::idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
                c.b[i] = *b;
                c.m[i] = *m;
            }
        }
        for (p, id) in &city.frames {
            if p[0].div_euclid(16) == cx && p[2].div_euclid(16) == cz {
                let i = crate::chunk::idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
                c.art.insert(i as u32, *id as u64);
            }
        }
    }
}

/// Les sazae-oni des cites qui tombent dans ce chunk.
pub fn guards(seed: Seed, cx: i32, cz: i32) -> Vec<([f64; 3], crate::mobs::Espece)> {
    near(seed, cx, cz)
        .iter()
        .flat_map(|c| c.guards.clone())
        .filter(|p| p[0].div_euclid(16) == cx && p[2].div_euclid(16) == cz)
        .map(|p| ([p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5], crate::mobs::SAZAE_ONI))
        .collect()
}

/// Le chantier d'une cite.
struct Plan {
    city: City,
    rng: Rng,
    towers: Vec<([i32; 2], i32)>,
    fat: u32,
}

impl Plan {
    fn put(&mut self, p: [i32; 3], b: B, m: u8) {
        self.city.blocks.insert(p, (b, m));
    }
    fn free(&self, p: [i32; 3]) -> bool {
        !self.city.blocks.contains_key(&p)
    }
    /// La place d'une tour (centre, demi-cote) est-elle libre et a portee du depart ?
    fn room(&self, c: [i32; 2], half: i32) -> bool {
        let o = self.city.origin;
        (c[0] - o[0]).abs() + half <= 60 && (c[1] - o[2]).abs() + half <= 60 && self.towers.iter().all(|(t, h)| (t[0] - c[0]).abs() > h + half + 1 || (t[1] - c[1]).abs() > h + half + 1)
    }
}

const DIRS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

pub(crate) fn plan(seed: Seed, origin: [i32; 3]) -> City {
    let mut p = Plan { city: City { origin, ..Default::default() }, rng: Rng::new((hash(origin[0], origin[1], origin[2], seed.wrapping_add(741)) as u64) << 8 | 3), towers: Vec::new(), fat: 0 };
    // Le socle : une dalle de briques celestes sous la premiere tour, qui descend jusqu'a la pierre.
    for dz in -5..=5 {
        for dx in -5..=5 {
            for dy in 1..=3 {
                p.put([origin[0] + dx, origin[1] - dy, origin[2] + dz], ishi_block(crate::ishi::CELESTE), 0);
            }
        }
    }
    let storeys = 2 + p.rng.range(0, 3);
    tower(&mut p, [origin[0], origin[2]], origin[1], 3, storeys, 0, None);
    p.city
}

fn ishi_block(f: usize) -> B {
    crate::ishi::block(f)
}

/// Une tour de `storeys` etages de cinq blocs, de demi-cote `half` (3, ou 5 pour une tour large), son plancher en
/// `y0` ; `from` : le sens du pont par ou l'on arrive (sa porte).
fn tower(p: &mut Plan, c: [i32; 2], y0: i32, half: i32, storeys: i32, depth: u32, from: Option<usize>) {
    p.towers.push((c, half + 1));
    let jade = ishi_block(crate::ishi::JADE);
    let pillar = ishi_block(crate::ishi::JADE_PILIER);
    let bricks = ishi_block(crate::ishi::CELESTE);
    let fat = half > 3;
    for s in 0..storeys {
        let y = y0 + s * 5;
        for dz in -half..=half {
            for dx in -half..=half {
                let edge = dx.abs() == half || dz.abs() == half;
                let corner = dx.abs() == half && dz.abs() == half;
                p.put([c[0] + dx, y, c[1] + dz], if edge { bricks } else { jade }, 0);
                for dy in 1..5 {
                    let q = [c[0] + dx, y + dy, c[1] + dz];
                    let window = (dx == 0 || dz == 0) && (dy == 2 || dy == 3);
                    let b = if corner {
                        pillar
                    } else if edge && !window {
                        jade
                    } else {
                        AIR
                    };
                    p.put(q, b, 0);
                }
            }
        }
        // Le garde de l'etage, dans un coin.
        let k = p.rng.range(0, 4) as usize;
        let d = [[1, 1], [1, -1], [-1, 1], [-1, -1]][k];
        p.city.guards.push([c[0] + d[0] * (half - 1), y + 1, c[1] + d[1] * (half - 1)]);
    }
    // La porte, au pied, du cote du pont d'arrivee (ou au sud pour la premiere tour).
    let door = DIRS[from.map_or(1, |f| (f + 2) % 4)];
    for dy in 1..=3 {
        p.put([c[0] + door[0] * half, y0 + dy, c[1] + door[1] * half], AIR, 0);
    }
    // Les coffres du tresor, au dernier etage d'une tour large.
    if fat {
        let y = y0 + (storeys - 1) * 5 + 1;
        p.put([c[0] + half - 1, y, c[1]], CHEST, LOOT);
        p.put([c[0] - half + 1, y, c[1]], CHEST, LOOT);
    }
    // Le toit en pagode : des anneaux de tuiles qui retrecissent, un shakujo au faite et aux quatre coins.
    let top = y0 + storeys * 5;
    for dz in -half..=half {
        for dx in -half..=half {
            p.put([c[0] + dx, top, c[1] + dz], jade, 0);
        }
    }
    for k in 0..=half + 1 {
        let r = half + 1 - k;
        for dz in -r..=r {
            for dx in -r..=r {
                if dx.abs() == r || dz.abs() == r || k == half + 1 {
                    p.put([c[0] + dx, top + 1 + k, c[1] + dz], BRICK, 0);
                }
            }
        }
    }
    p.put([c[0], top + half + 3, c[1]], crate::shakujo::SHAKUJO, 0);
    for (sx, sz) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
        p.put([c[0] + sx * (half + 1), top + 2, c[1] + sz * (half + 1)], crate::shakujo::SHAKUJO, 0);
    }
    if depth >= 3 {
        return;
    }
    // Les ponts : un ou deux, depuis un etage, vers d'autres tours ; parfois le navire au bout.
    let n = 1 + p.rng.range(0, 3);
    let back = from.map(|f| (f + 2) % 4);
    let first = p.rng.range(0, 4) as usize;
    for i in 0..n {
        let dir = (first + i as usize) % 4;
        if Some(dir) == back {
            continue;
        }
        let s = p.rng.range(1, storeys.max(2));
        let y = y0 + s * 5;
        let len = 7 + p.rng.range(0, 6);
        let d = DIRS[dir];
        let ship = !p.city.ship && depth >= 1 && p.rng.range(0, 3) == 0;
        // Les ponts montent souvent : une marche tous les deux blocs.
        let rise = if p.rng.range(0, 3) == 0 { 0 } else { len / 2 };
        let next_half = if !ship && p.fat < 2 && p.rng.range(0, 2) == 0 { 5 } else { 3 };
        let far = half + len + if ship { 0 } else { next_half + 1 };
        let nc = [c[0] + d[0] * far, c[1] + d[1] * far];
        if !ship && !p.room(nc, next_half) {
            continue;
        }
        if ship && !p.room([c[0] + d[0] * (half + len + 12), c[1] + d[1] * (half + len + 12)], 6) {
            continue;
        }
        bridge(p, c, half, y, d, len, rise);
        let y_end = y + rise;
        if ship {
            p.city.ship = true;
            let at = [c[0] + d[0] * (half + len + 1), y_end - 3, c[1] + d[1] * (half + len + 1)];
            ship_at(p, at, d);
        } else {
            if next_half == 5 {
                p.fat += 1;
            }
            // La tour suivante : son etage s'aligne sur le pont.
            let storeys = 2 + p.rng.range(0, 3);
            let k = p.rng.range(0, 2).min(storeys - 1);
            tower(p, nc, y_end - k * 5, next_half, storeys, depth + 1, Some(dir));
            for dy in 1..=3 {
                p.put([nc[0] - d[0] * next_half, y_end + dy, nc[1] - d[1] * next_half], AIR, 0);
            }
        }
        // Le passage dans le mur de la tour de depart.
        for dy in 1..=3 {
            p.put([c[0] + d[0] * half, y + dy, c[1] + d[1] * half], AIR, 0);
        }
    }
}

/// Un pont de jade borde de briques celestes, de `len` blocs, du mur de la tour vers `d`, qui monte de `rise`.
fn bridge(p: &mut Plan, c: [i32; 2], half: i32, y0: i32, d: [i32; 2], len: i32, rise: i32) {
    let side = [-d[1], d[0]];
    let jade = ishi_block(crate::ishi::JADE);
    let bricks = ishi_block(crate::ishi::CELESTE);
    for k in 1..=len {
        let (x, z) = (c[0] + d[0] * (half + k), c[1] + d[1] * (half + k));
        let y = y0 + (k * rise / len).min(rise);
        for w in -1..=1 {
            if y > y0 {
                p.put([x + side[0] * w, y - 1, z + side[1] * w], bricks, 0);
            }
            p.put([x + side[0] * w, y, z + side[1] * w], jade, 0);
            for dy in 1..=3 {
                if p.free([x + side[0] * w, y + dy, z + side[1] * w]) {
                    p.put([x + side[0] * w, y + dy, z + side[1] * w], AIR, 0);
                }
            }
        }
        for w in [-2, 2] {
            p.put([x + side[0] * w, y, z + side[1] * w], bricks, 0);
            p.put([x + side[0] * w, y + 1, z + side[1] * w], bricks, 0);
        }
        if k % 4 == 0 {
            p.put([x + side[0] * 2, y + 2, z + side[1] * 2], crate::shakujo::SHAKUJO, 0);
            p.put([x - side[0] * 2, y + 2, z - side[1] * 2], crate::shakujo::SHAKUJO, 0);
        }
    }
}

/// Le navire celeste, sa poupe en `at` (la quille), sa proue vers `d` : 21 de long.
fn ship_at(p: &mut Plan, at: [i32; 3], d: [i32; 2]) {
    let side = [-d[1], d[0]];
    let jade = ishi_block(crate::ishi::JADE);
    let pillar = ishi_block(crate::ishi::JADE_PILIER);
    let w = |u: i32, v: i32, y: i32| [at[0] + d[0] * u + side[0] * v, at[1] + y, at[2] + d[1] * u + side[1] * v];
    const LEN: i32 = 21;
    let half = |u: i32| match u {
        0 | 20 => 1,
        1 | 19 => 2,
        _ if u >= 17 => 3 - (u - 16) / 2,
        _ => 3,
    };
    for u in 0..LEN {
        let h = half(u);
        for v in -h..=h {
            // La quille, le plancher, le bastingage ; l'air de l'entrepont et du pont.
            if v.abs() < h {
                p.put(w(u, v, 0), jade, 0);
            }
            p.put(w(u, v, 1), jade, 0);
            for y in 2..=4 {
                let b = if v.abs() == h && y <= 3 { jade } else { AIR };
                p.put(w(u, v, y), b, 0);
            }
        }
    }
    // La poupe fermee, ou s'accroche la tokonoma de la robe de plumes ; deux coffres ; le mat et sa voile.
    for v in -2..=2 {
        for y in 2..=4 {
            p.put(w(0, v, y), jade, 0);
            p.put(w(1, v, y), if v.abs() == 2 { jade } else { AIR }, 0);
        }
    }
    let frame = w(1, 0, 3);
    let face = crate::tokonoma::meta([d[0], 0, d[1]], 0);
    p.put(frame, crate::tokonoma::TOKONOMA, face);
    p.city.frames.push((frame, items::HAGOROMO));
    p.put(w(3, 2, 2), CHEST, LOOT);
    p.put(w(3, -2, 2), CHEST, LOOT);
    for y in 2..=13 {
        p.put(w(10, 0, y), pillar, 0);
    }
    for y in 6..=12 {
        for v in -3..=3 {
            if v != 0 {
                p.put(w(10, v, y), WOOL, 0);
            }
        }
    }
    // La tete du Ryujin a la proue, des shakujo aux quatre coins du pont.
    p.put(w(LEN - 1, 0, 2), crate::dokuro::RYUJIN, 0);
    for (u, v) in [(2, 2), (2, -2), (18, 1), (18, -1)] {
        p.put(w(u, v, 4), crate::shakujo::SHAKUJO, 0);
    }
    for u in [6, 13, 16] {
        p.city.guards.push(w(u, 0, 2));
    }
}

/// Le contenu d'un coffre de cite (end_city_treasure) : deux a six tirages ; diamants, fer, or, koban, graines de
/// kabu, selle, bajo, armes et armures de fer et de diamant enchantees (20 a 39).
pub fn loot(rng: &mut Rng) -> Vec<Slot> {
    let mut slots: Vec<Slot> = vec![None; 27];
    type Entry = (Id, i32, i32, i32, bool);
    let mut table: Vec<Entry> = vec![
        (items::DIAMOND, 2, 7, 5, false),
        (items::IRON_INGOT, 4, 8, 10, false),
        (items::GOLD_INGOT, 2, 7, 15, false),
        (items::KOBAN, 2, 6, 2, false),
        (items::KABU_SEEDS, 1, 10, 5, false),
        (items::SADDLE, 1, 1, 3, false),
        (items::BAJO_IRON, 1, 1, 1, false),
        (items::BAJO_GOLD, 1, 1, 1, false),
        (items::BAJO_DIAMOND, 1, 1, 1, false),
    ];
    for tier in [3u8, 2] {
        let armor = if tier == 3 { 4 } else { 2 };
        table.push((items::tool_id(items::SWORD, tier), 1, 1, 3, true));
        table.push((items::tool_id(items::PICK, tier), 1, 1, 3, true));
        table.push((items::tool_id(items::SHOVEL, tier), 1, 1, 3, true));
        for s in 0..4 {
            table.push((items::armor_id(s, armor), 1, 1, 3, true));
        }
    }
    let total: i32 = table.iter().map(|e| e.3).sum();
    for _ in 0..rng.range(2, 7) {
        let mut k = rng.range(0, total);
        let Some((id, lo, hi, _, ench)) = table.iter().copied().find(|e| {
            k -= e.3;
            k < 0
        }) else {
            continue;
        };
        let mut st = Stack::new(id, rng.range(lo, hi + 1) as u8);
        if ench {
            st.ench = crate::ench::with_levels(id, rng.range(20, 40) as u32, rng.next() as u64);
        }
        slots[rng.range(0, 27) as usize] = Some(st);
    }
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: Seed = Seed::new(12345, 2);

    /// E9b : des cites dans les terres lointaines, leurs tours, ponts, coffres et gardes ; un navire et sa robe.
    #[test]
    fn sky_cities_and_their_ships() {
        let mut cities = Vec::new();
        for rx in -6..6 {
            for rz in -6..6 {
                for i in 0..20 {
                    for k in 0..20 {
                        if let Some(c) = city(SEED, rx * 20 + i, rz * 20 + k) {
                            cities.push(c);
                        }
                    }
                }
            }
        }
        assert!(cities.len() >= 3, "{} cites", cities.len());
        eprintln!("{} cites, {} navires, blocs {:?}", cities.len(), cities.iter().filter(|c| c.ship).count(), cities.iter().map(|c| c.blocks.len()).collect::<Vec<_>>());
        for c in &cities {
            assert!(c.origin[1] > 60);
            let jade = c.blocks.values().filter(|b| b.0 == crate::ishi::block(crate::ishi::JADE)).count();
            assert!(jade > 100, "jade {jade}");
            assert!(!c.guards.is_empty());
        }
        let ship = cities.iter().find(|c| c.ship).expect("un navire");
        assert_eq!(ship.frames.len(), 1);
        assert_eq!(ship.frames[0].1, items::HAGOROMO);
        assert!(ship.blocks.values().any(|b| b.0 == crate::dokuro::RYUJIN));
        assert!(cities.iter().map(|c| c.blocks.values().filter(|b| b.0 == CHEST).count()).sum::<usize>() >= 2);
        // Le chunk de depart d'une cite la porte, et sa robe dans la parure de la tokonoma.
        let s = ship.frames[0].0;
        let ch = crate::gen::generate(crate::gen::ZENITH, SEED, s[0].div_euclid(16), s[2].div_euclid(16));
        let i = crate::chunk::idx(s[0].rem_euclid(16) as usize, s[1] as usize, s[2].rem_euclid(16) as usize);
        assert_eq!(ch.b[i], crate::tokonoma::TOKONOMA);
        assert_eq!(ch.art.get(&(i as u32)).copied(), Some(items::HAGOROMO as u64));
        let mut rng = Rng::new(5);
        assert!(loot(&mut rng).iter().flatten().count() >= 1);
    }

    /// Vue : une cite vue de dessus (couleur du bloc le plus haut) et de cote, en PPM dans SORTIE.
    #[test]
    #[ignore]
    fn vue_de_cite() {
        let dir = std::env::var("SORTIE").unwrap_or("/Volumes/Dev/atelier-epicube".into());
        let mut found = None;
        'a: for cz in -200..200 {
            for cx in -200..200 {
                if let Some(c) = city(SEED, cx, cz) {
                    if c.ship {
                        found = Some(c);
                        break 'a;
                    }
                }
            }
        }
        let c = found.expect("une cite a navire");
        let o = c.origin;
        let color = |b: B| -> [u8; 3] {
            if b == crate::ishi::block(crate::ishi::JADE) {
                [170, 120, 200]
            } else if b == crate::ishi::block(crate::ishi::JADE_PILIER) {
                [130, 90, 170]
            } else if b == crate::ishi::block(crate::ishi::CELESTE) {
                [225, 225, 180]
            } else if b == BRICK {
                [160, 50, 40]
            } else if b == CHEST {
                [220, 160, 40]
            } else if b == WOOL {
                [250, 250, 250]
            } else if b == crate::shakujo::SHAKUJO {
                [255, 255, 120]
            } else if b == crate::dokuro::RYUJIN {
                [40, 40, 40]
            } else if b == crate::tokonoma::TOKONOMA {
                [0, 200, 0]
            } else if b == ZENITH_STONE {
                [200, 200, 150]
            } else {
                [20, 20, 40]
            }
        };
        let n = 160i32;
        let mut top = vec![0u8; (n * n * 3) as usize];
        let mut side = vec![0u8; (n * n * 3) as usize];
        let mut cache: HashMap<(i32, i32), Chunk> = HashMap::new();
        for z in 0..n {
            for x in 0..n {
                let (wx, wz) = (o[0] - n / 2 + x, o[2] - n / 2 + z);
                let ch = cache.entry((wx.div_euclid(16), wz.div_euclid(16))).or_insert_with(|| crate::gen::generate(crate::gen::ZENITH, SEED, wx.div_euclid(16), wz.div_euclid(16)));
                for y in (1..250).rev() {
                    let b = ch.get(wx.rem_euclid(16) as usize, y, wz.rem_euclid(16) as usize);
                    if b != AIR {
                        let k = color(b);
                        let shade = (y as f32 / 160.0).clamp(0.4, 1.2);
                        let i = ((z * n + x) * 3) as usize;
                        for j in 0..3 {
                            top[i + j] = (k[j] as f32 * shade).min(255.0) as u8;
                        }
                        break;
                    }
                }
            }
        }
        // De cote : la premiere chose rencontree en regardant vers +z, sur toute la largeur.
        for x in 0..n {
            for yy in 0..n {
                let y = 40 + (n - 1 - yy);
                let wx = o[0] - n / 2 + x;
                for z in 0..n {
                    let wz = o[2] - n / 2 + z;
                    let ch = cache.entry((wx.div_euclid(16), wz.div_euclid(16))).or_insert_with(|| crate::gen::generate(crate::gen::ZENITH, SEED, wx.div_euclid(16), wz.div_euclid(16)));
                    let b = ch.get(wx.rem_euclid(16) as usize, y as usize, wz.rem_euclid(16) as usize);
                    if b != AIR {
                        let k = color(b);
                        let i = ((yy * n + x) * 3) as usize;
                        side[i..i + 3].copy_from_slice(&k);
                        break;
                    }
                }
            }
        }
        for (name, img) in [("cite_dessus", &top), ("cite_cote", &side)] {
            let mut f = format!("P6 {n} {n} 255\n").into_bytes();
            f.extend_from_slice(img);
            std::fs::write(format!("{dir}/{name}.ppm"), f).unwrap();
        }
        eprintln!("cite a {:?}", o);
    }
}
