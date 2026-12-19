//! Les bastions de Yomi, l'Onigashima en ruine (le vestige de bastion de Minecraft 26.3 : l'ouvrage `bastion_remnant`).
//!
//! Trois regions de `nether_complexes` sur cinq portent un bastion (voir `toride::complex`), sauf dans les coulees de
//! basalte. Il se pose a 33 de hauteur, enfonce dans la roche, et prend l'une de quatre formes, a chances egales :
//! - la cour des logis (les « housing units ») : quatre logis a etage autour d'une cour, un coffre a chaque etage ;
//! - les etables (les « hoglin stables ») : une rampe en spirale autour d'un donjon, des enclos de yama-inoshishi ;
//! - la salle du tresor : une estrade au milieu d'un fosse de lave, le coffre du tresor sur l'or, deux steles de
//!   yogan-nuppeppo ;
//! - le pont : un long pont jete sur la lave jusqu'a un corps de garde.
//!
//! Tout est de sumi-ishi (la pierre noire) : briques, briques fendues, poli, brut, et ca et la du sumi-ishi dore ; un
//! rempart creneele, des tours d'angle. Ses gardes y sont poses une fois pour toutes quand le chunk nait :
//! inoshishi-bito, inoshishi-musha (ils ne naissent que la) et, aux etables, des yama-inoshishi. Ses coffres ont leurs
//! tables (tresor, bastion, pont, etables) ; le gabarit du tamahagane est dans chaque coffre du tresor et dans un
//! coffre sur dix ailleurs.
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::ench;
use crate::ishi;
use crate::items::{self, Id, Slot, Stack};
use crate::mobs as mk;
use crate::toride::{self, Bb, Complex, Painter, Piece};
use crate::util::{hash, Rng};

/// Les tables de butin des coffres du bastion (meta du coffre).
pub const LOOT_TREASURE: u8 = 7;
pub const LOOT_OTHER: u8 = 8;
pub const LOOT_BRIDGE: u8 = 9;
pub const LOOT_STABLE: u8 = 10;

/// Les quatre formes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    Units,
    Stables,
    Treasure,
    Bridge,
}

/// Un bastion : sa forme, sa boite et son sens (une piece de `toride`, pour le dessin).
#[derive(Clone, Copy, Debug)]
pub struct Bastion {
    pub variant: Variant,
    pub piece: Piece,
}

/// La hauteur de son sol.
pub const BASE: i32 = 33;

fn size(v: Variant) -> (i32, i32, i32) {
    match v {
        Variant::Bridge => (17, 24, 57),
        Variant::Treasure => (41, 30, 41),
        Variant::Stables => (41, 28, 41),
        Variant::Units => (41, 26, 41),
    }
}

/// Le bastion de la region (rx, rz), s'il y en a un.
pub fn bastion(seed: crate::gen::Seed, rx: i32, rz: i32) -> Option<Bastion> {
    let (Complex::Bastion, chunk) = toride::complex(seed, rx, rz)? else { return None };
    let mut rng = Rng::new(hash(chunk[0], 33, chunk[1], seed.wrapping_add(77)) as u64);
    let variant = [Variant::Units, Variant::Stables, Variant::Treasure, Variant::Bridge][rng.range(0, 4) as usize];
    let dir = rng.range(0, 4) as u8;
    let (w, h, l) = size(variant);
    let bb = Bb::orient(chunk[0] * 16, BASE, chunk[1] * 16, 0, 0, 0, w, h, l, dir);
    Some(Bastion { variant, piece: Piece { kind: toride::Kind::BridgeEnd, bb, dir, depth: 0, chest: false, seed: rng.next() } })
}

/// G96 : un bastion de la generation 4 (voir `shiro`) : ses pieces dans l'ordre ou elles se posent, leurs boites, et
/// la boite qui les tient toutes.
#[derive(Debug)]
pub struct Bastion4 {
    pub parts: Vec<crate::kumitate::Part>,
    pub boxes: Vec<([i32; 3], [i32; 3])>,
    pub lo: [i32; 3],
    pub hi: [i32; 3],
}

impl Bastion4 {
    /// Les pieces d'un bastion assemble, leurs boites et la sienne.
    pub fn of(parts: Vec<crate::kumitate::Part>) -> Bastion4 {
        let boxes: Vec<_> = parts.iter().map(|p| p.bb(crate::shiro::TEMPLATES[p.id as usize].size)).collect();
        let lo = std::array::from_fn(|k| boxes.iter().map(|b| b.0[k]).min().unwrap());
        let hi = std::array::from_fn(|k| boxes.iter().map(|b| b.1[k]).max().unwrap());
        Bastion4 { parts, boxes, lo, hi }
    }
}

/// G96 : le tirage du bastion de la generation 4 dans ce chunk, et sa piece de depart.
pub fn start4(seed: crate::gen::Seed, chunk: [i32; 2]) -> (Rng, crate::kumitate::Part) {
    let mut rng = Rng::new(hash(chunk[0], 33, chunk[1], seed.wrapping_add(77)) as u64);
    let s = crate::shiro::start(&mut rng, [chunk[0] * 16, chunk[1] * 16]);
    (rng, s)
}

/// G96 : le bastion de la generation 4 de la region (rx, rz), s'il y en a un (garde en memoire : il sert a chaque
/// chunk et a chaque question).
pub fn bastion4(seed: crate::gen::Seed, rx: i32, rz: i32) -> Option<std::sync::Arc<Bastion4>> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    type Memo = HashMap<(crate::gen::Seed, i32, i32), Option<Arc<Bastion4>>>;
    static MEMO: OnceLock<Mutex<Memo>> = OnceLock::new();
    let memo = MEMO.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(b) = memo.lock().unwrap().get(&(seed, rx, rz)) {
        return b.clone();
    }
    let b = (|| {
        let (Complex::Bastion, chunk) = toride::complex(seed, rx, rz)? else { return None };
        let (mut rng, s) = start4(seed, chunk);
        Some(Arc::new(Bastion4::of(crate::shiro::grow(&mut rng, s))))
    })();
    let mut m = memo.lock().unwrap();
    if m.len() > 512 {
        m.clear();
    }
    m.insert((seed, rx, rz), b.clone());
    b
}

/// G96 : les bastions de la generation 4 qui peuvent toucher ce bloc.
fn near4(seed: crate::gen::Seed, x: i32, z: i32) -> Vec<std::sync::Arc<Bastion4>> {
    let r = 16 * toride::REGION;
    let (rx, rz) = (x.div_euclid(r), z.div_euclid(r));
    (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (rx + dx, rz + dz))).filter_map(|(a, b)| bastion4(seed, a, b)).collect()
}

/// G96 : pose les pieces d'un bastion de la generation 4 dans ce chunk, chacune par-dessus les precedentes.
pub fn paint4(c: &mut Chunk, b: &Bastion4, seed: crate::gen::Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for (p, (lo, hi)) in b.parts.iter().zip(&b.boxes) {
        let (xa, xb, za, zb) = (lo[0].max(x0), hi[0].min(x0 + 15), lo[2].max(z0), hi[2].min(z0 + 15));
        if xa > xb || za > zb {
            continue;
        }
        let ps = seed.wrapping_add(p.origin[0] as u32 ^ (p.origin[2] as u32).rotate_left(16) ^ p.id as u32);
        for y in lo[1].max(0)..=hi[1].min(crate::chunk::H as i32 - 1) {
            for z in za..=zb {
                for x in xa..=xb {
                    let w = [x, y, z];
                    if let Some((blk, m)) = crate::shiro::cell4(p.id, crate::shiro::local(p, w), w, BASE - 1, ps) {
                        let i = crate::chunk::idx((x - x0) as usize, y as usize, (z - z0) as usize);
                        c.b[i] = blk;
                        c.m[i] = m;
                    }
                }
            }
        }
    }
}

/// Les bastions qui peuvent toucher ce bloc.
fn near(seed: crate::gen::Seed, x: i32, z: i32) -> Vec<Bastion> {
    let r = 16 * toride::REGION;
    let (rx, rz) = (x.div_euclid(r), z.div_euclid(r));
    (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (rx + dx, rz + dz))).filter_map(|(a, b)| bastion(seed, a, b)).collect()
}

/// Ce bloc est-il dans un bastion ?
pub fn inside(seed: crate::gen::Seed, p: [i32; 3]) -> bool {
    if seed.gen() >= 4 {
        return near4(seed, p[0], p[2]).iter().any(|b| crate::kumitate::inside(p, b.lo, b.hi) && b.boxes.iter().any(|(lo, hi)| crate::kumitate::inside(p, *lo, *hi)));
    }
    near(seed, p[0], p[2]).iter().any(|b| b.piece.bb.inside(p))
}

/// Pose les bastions qui passent par ce chunk de Yomi.
pub fn build(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    if seed.gen() >= 4 {
        for b in near4(seed, x0 + 8, z0 + 8) {
            if b.hi[0] >= x0 && b.lo[0] <= x0 + 15 && b.hi[2] >= z0 && b.lo[2] <= z0 + 15 {
                paint4(c, &b, seed, cx, cz);
            }
        }
        return;
    }
    for b in near(seed, x0 + 8, z0 + 8) {
        let bb = b.piece.bb;
        if bb.x1 < x0 || bb.x0 > x0 + 15 || bb.z1 < z0 || bb.z0 > z0 + 15 {
            continue;
        }
        paint(c, &b, seed, cx, cz);
    }
}

/// Un bastion de cette forme, pose a (x, y, z) vers `dir` (pour les demonstrations).
pub fn at(variant: Variant, x: i32, y: i32, z: i32, dir: u8, seed: u32) -> Bastion {
    let (w, h, l) = size(variant);
    let bb = Bb::orient(x, y, z, 0, 0, 0, w, h, l, dir);
    Bastion { variant, piece: Piece { kind: toride::Kind::BridgeEnd, bb, dir, depth: 0, chest: false, seed } }
}

/// Dessine ce bastion dans ce chunk.
pub fn paint(c: &mut Chunk, b: &Bastion, seed: crate::gen::Seed, cx: i32, cz: i32) {
    let mut p = Painter { c, p: &b.piece, x0: cx * 16, z0: cz * 16 };
    draw(&mut p, b.variant, seed);
}

/// Les gardes du bastion dont la place tombe dans ce chunk : (position, creature).
pub fn guards(seed: crate::gen::Seed, cx: i32, cz: i32) -> Vec<([f64; 3], crate::mobs::Espece)> {
    let (x0, z0) = (cx * 16, cz * 16);
    let mut out = Vec::new();
    if seed.gen() >= 4 {
        for b in near4(seed, x0 + 8, z0 + 8) {
            for (w, kind) in crate::shiro::guards(&b.parts) {
                if w[0].div_euclid(16) == cx && w[2].div_euclid(16) == cz {
                    out.push(([w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], kind));
                }
            }
        }
        return out;
    }
    for b in near(seed, x0 + 8, z0 + 8) {
        let p = &b.piece;
        for (x, y, z, kind) in posts(b.variant) {
            let w = world_of(p, x, y, z);
            if w[0].div_euclid(16) == cx && w[2].div_euclid(16) == cz {
                out.push(([w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], kind));
            }
        }
    }
    out
}

/// La position du monde d'un point du bastion (le meme calcul que `Painter::world`).
fn world_of(p: &Piece, x: i32, y: i32, z: i32) -> [i32; 3] {
    let b = p.bb;
    let (wx, wz) = match p.dir {
        toride::NORTH => (b.x0 + x, b.z1 - z),
        toride::WEST => (b.x1 - z, b.z0 + x),
        toride::EAST => (b.x0 + z, b.z0 + x),
        _ => (b.x0 + x, b.z0 + z),
    };
    [wx, b.y0 + y, wz]
}

/// Les places des gardes de chaque forme, dans le repere du bastion.
fn posts(v: Variant) -> Vec<(i32, i32, i32, crate::mobs::Espece)> {
    let (h, m, b) = (mk::INOSHISHI_BITO, mk::INOSHISHI_MUSHA, mk::YAMA_INOSHISHI);
    match v {
        Variant::Units => {
            let mut v = Vec::new();
            for (cx, cz) in [(12, 12), (28, 12), (12, 28), (28, 28)] {
                v.push((cx, 1, cz, h));
                v.push((cx + 1, 8, cz, h));
            }
            v.extend([(20, 1, 15, m), (20, 1, 25, m)]);
            v
        }
        Variant::Stables => vec![(5, 1, 13, b), (5, 1, 27, b), (35, 1, 13, b), (35, 1, 27, b), (20, 1, 6, b), (10, 1, 20, h), (30, 1, 20, h), (20, 1, 34, h), (12, 1, 34, h), (20, 19, 22, m)],
        Variant::Treasure => vec![(14, 1, 20, m), (26, 1, 20, m), (20, 1, 14, m), (20, 1, 26, m), (20, 5, 18, m), (9, 1, 9, h), (31, 1, 31, h)],
        Variant::Bridge => vec![(8, 1, 10, h), (8, 1, 30, h), (5, 1, 46, h), (11, 1, 46, h), (8, 1, 50, m)],
    }
}

/// Une brique du bastion, usee : fendue, brute, ou doree, au hasard de sa place.
fn brick(p: &Painter, seed: crate::gen::Seed, x: i32, y: i32, z: i32) -> B {
    let w = p.world(x, y, z);
    match hash(w[0], w[1], w[2], seed.wrapping_add(33)) % 100 {
        0..=11 => ishi::block(ishi::SUMI_FENDU),
        12..=17 => ishi::block(ishi::SUMI),
        18 => ishi::block(ishi::SUMI_DORE),
        _ => ishi::block(ishi::SUMI_BRIQUES),
    }
}

/// Une boite de briques usees.
#[allow(clippy::too_many_arguments)]
fn bricks(p: &mut Painter, seed: crate::gen::Seed, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) {
    for y in y0..=y1 {
        for z in z0..=z1 {
            for x in x0..=x1 {
                let b = brick(p, seed, x, y, z);
                p.put(x, y, z, b, 0);
            }
        }
    }
}

/// Le rempart creneele et ses quatre tours d'angle, la porte au milieu de l'avant ; le sol poli, pose sur ses piles.
fn rampart(p: &mut Painter, seed: crate::gen::Seed, w: i32, h: i32, l: i32, wall: i32) {
    let poli = ishi::block(ishi::SUMI_POLI);
    let raw = ishi::block(ishi::SUMI);
    p.fill(0, 1, 0, w - 1, h - 1, l - 1, AIR);
    p.fill(0, 0, 0, w - 1, 0, l - 1, poli);
    for x in 0..w {
        for z in 0..l {
            p.pile_with(x, -1, z, raw);
        }
    }
    for (x0, z0, x1, z1) in [(0, 0, w - 1, 1), (0, l - 2, w - 1, l - 1), (0, 0, 1, l - 1), (w - 2, 0, w - 1, l - 1)] {
        bricks(p, seed, x0, 1, z0, x1, wall, z1);
        for x in x0..=x1 {
            for z in z0..=z1 {
                if (x + z) % 2 == 0 {
                    let b = brick(p, seed, x, wall + 1, z);
                    p.put(x, wall + 1, z, b, 0);
                }
            }
        }
    }
    let mid = w / 2;
    p.fill(mid - 2, 1, 0, mid + 2, 5, 1, AIR);
    for (x0, z0) in [(0, 0), (w - 7, 0), (0, l - 7), (w - 7, l - 7)] {
        bricks(p, seed, x0, 1, z0, x0 + 6, wall + 6, z0 + 6);
        p.fill(x0 + 1, 1, z0 + 1, x0 + 5, wall + 5, z0 + 5, AIR);
        for y in [wall / 2, wall] {
            p.fill(x0 + 1, y, z0 + 1, x0 + 5, y, z0 + 5, poli);
        }
        for k in 0..7 {
            if k % 2 == 0 {
                for (x, z) in [(x0 + k, z0), (x0 + k, z0 + 6), (x0, z0 + k), (x0 + 6, z0 + k)] {
                    let b = brick(p, seed, x, wall + 7, z);
                    p.put(x, wall + 7, z, b, 0);
                }
            }
        }
    }
}

/// Une chaine qui pend de `top` a `bottom`.
fn chain(p: &mut Painter, x: i32, top: i32, bottom: i32, z: i32) {
    for y in bottom..=top {
        p.put(x, y, z, IRON_CHAIN, 0);
    }
}

fn draw(p: &mut Painter, v: Variant, seed: crate::gen::Seed) {
    let (w, h, l) = size(v);
    let poli = ishi::block(ishi::SUMI_POLI);
    let dore = ishi::block(ishi::SUMI_DORE);
    let raw = ishi::block(ishi::SUMI);
    let stairs = ishi::id(ishi::SUMI_BRIQUES, ishi::STAIRS).unwrap_or(0);
    match v {
        Variant::Units => {
            rampart(p, seed, w, h, l, 14);
            // Les quatre logis : deux etages, une echelle, un coffre a chaque etage, l'or au linteau.
            for (x0, z0) in [(7, 7), (23, 7), (7, 23), (23, 23)] {
                let left = x0 < 20;
                bricks(p, seed, x0, 1, z0, x0 + 10, 12, z0 + 10);
                p.fill(x0 + 1, 1, z0 + 1, x0 + 9, 11, z0 + 9, AIR);
                p.fill(x0 + 1, 7, z0 + 1, x0 + 9, 7, z0 + 9, poli);
                p.fill(x0 + 1, 13, z0 + 1, x0 + 9, 13, z0 + 9, poli);
                // La porte, tournee vers l'allee du milieu.
                let dx = if left { x0 + 10 } else { x0 };
                p.fill(dx, 1, z0 + 4, dx, 3, z0 + 6, AIR);
                p.put(dx, 4, z0 + 5, GOLD_BLOCK, 0);
                // Les fenetres de l'etage.
                for wx in [x0 + 3, x0 + 7] {
                    p.fill(wx, 9, z0, wx, 10, z0, AIR);
                    p.fill(wx, 9, z0 + 10, wx, 10, z0 + 10, AIR);
                }
                // L'echelle de corde et sa tremie, contre le mur du fond.
                let (lx, wall) = if left { (x0 + 1, -1) } else { (x0 + 9, 1) };
                let m = ladder_meta(p, wall);
                for y in 1..=8 {
                    p.put(lx, y, z0 + 1, ROPE_LADDER, m);
                }
                p.put(x0 + 5, 1, z0 + 9, CHEST, LOOT_OTHER);
                p.put(x0 + 5, 8, z0 + 9, CHEST, LOOT_OTHER);
            }
            // La cour : une vasque de lave et son socle dore ; des chaines aux tours.
            p.fill(18, 0, 18, 22, 1, 22, poli);
            p.fill(19, 1, 19, 21, 1, 21, LAVA);
            p.put(20, 2, 18, dore, 0);
            p.put(20, 2, 22, dore, 0);
            for (x, z) in [(3, 3), (37, 3), (3, 37), (37, 37)] {
                chain(p, x, 19, 15, z);
            }
        }
        Variant::Stables => {
            rampart(p, seed, w, h, l, 14);
            // Le donjon : un noyau, et la rampe de trois de large qui tourne autour en montant d'un bloc tous les
            // trois, jusqu'a son plateau.
            bricks(p, seed, 17, 1, 17, 23, 17, 23);
            p.fill(17, 18, 17, 23, 18, 23, poli);
            for z in 14..=26 {
                for x in 14..=26 {
                    let (dx, dz): (i32, i32) = (x - 20, z - 20);
                    if dx.abs().max(dz.abs()) < 4 {
                        continue;
                    }
                    let a = (dz as f64).atan2(dx as f64) + std::f64::consts::PI;
                    let t = ((a / std::f64::consts::TAU * 40.0) as i32).min(39);
                    let (tx, tz) = if dx.abs() > dz.abs() { (0, dx.signum()) } else { (-dz.signum(), 0) };
                    for lap in 0..2 {
                        let n = lap * 40 + t;
                        let y = 1 + n / 3;
                        if y > 18 {
                            continue;
                        }
                        if n % 3 == 0 && n > 0 {
                            p.step_of(stairs, x, y, z, tx, tz);
                        } else {
                            p.put(x, y, z, poli, 0);
                        }
                    }
                }
            }
            // Le plateau : un coffre et l'or.
            p.put(20, 19, 20, CHEST, LOOT_STABLE);
            for (x, z) in [(18, 18), (22, 22)] {
                p.put(x, 19, z, GOLD_BLOCK, 0);
            }
            // Les enclos le long des remparts : leur sol de mousse pourpre, leurs murets, une breche vers la cour.
            for (x0, x1) in [(2, 8), (32, 38)] {
                for (z0, z1) in [(9, 17), (23, 31)] {
                    p.fill(x0, 0, z0, x1, 0, z1, CRIMSON_MOSS);
                    bricks(p, seed, x0, 1, z0, x1, 2, z0);
                    bricks(p, seed, x0, 1, z1, x1, 2, z1);
                    let gx = if x0 < 20 { x1 } else { x0 };
                    bricks(p, seed, gx, 1, z0, gx, 2, z1);
                    p.fill(gx, 1, (z0 + z1) / 2, gx, 2, (z0 + z1) / 2, AIR);
                }
            }
            p.put(4, 1, 20, CHEST, LOOT_STABLE);
            p.put(36, 1, 20, CHEST, LOOT_STABLE);
        }
        Variant::Treasure => {
            rampart(p, seed, w, h, l, 16);
            // La grande salle, son fosse de lave, ses quatre passerelles et l'estrade.
            bricks(p, seed, 7, 1, 7, 33, 22, 33);
            p.fill(8, 1, 8, 32, 21, 32, AIR);
            p.fill(8, 22, 8, 32, 22, 32, poli);
            p.fill(19, 1, 7, 21, 4, 7, AIR);
            p.fill(11, -1, 11, 29, -1, 29, raw);
            p.fill(11, 0, 11, 29, 0, 29, LAVA);
            for (x0, z0, x1, z1) in [(19, 8, 21, 15), (19, 25, 21, 32), (8, 19, 15, 21), (25, 19, 32, 21)] {
                p.fill(x0, 0, z0, x1, 0, z1, poli);
            }
            p.fill(16, 0, 16, 24, 4, 24, poli);
            // Les marches : quatre de chaque cote, qui montent vers l'estrade.
            for (ex, ez, dx, dz) in [(20, 16, 0, 1), (20, 24, 0, -1), (16, 20, 1, 0), (24, 20, -1, 0)] {
                for k in 1..=4 {
                    let (sx, sz) = (ex - dx * (5 - k), ez - dz * (5 - k));
                    for t in -1..=1 {
                        let (ax, az) = if dx == 0 { (sx + t, sz) } else { (sx, sz + t) };
                        if k > 1 {
                            p.fill(ax, 1, az, ax, k - 1, az, poli);
                        }
                        p.step_of(stairs, ax, k, az, dx, dz);
                    }
                }
            }
            // Le tresor : son coffre, l'or et le sumi-ishi dore autour ; les chaines qui pendent du plafond.
            p.put(20, 5, 20, CHEST, LOOT_TREASURE);
            for (x, z) in [(19, 19), (21, 19), (19, 21), (21, 21)] {
                p.put(x, 5, z, GOLD_BLOCK, 0);
            }
            for (x, z) in [(17, 17), (23, 17), (17, 23), (23, 23)] {
                p.put(x, 5, z, dore, 0);
                chain(p, x, 21, 6, z);
            }
            // Les deux steles de yogan-nuppeppo, dans les coins du fosse.
            for (x, z) in [(12, 12), (28, 28)] {
                p.put(x, 0, z, poli, 0);
                p.put(x, 1, z, SPAWNER, mk::YOGAN_NUPPE as u8);
            }
            p.put(9, 1, 31, CHEST, LOOT_OTHER);
            p.put(31, 1, 9, CHEST, LOOT_OTHER);
        }
        Variant::Bridge => {
            p.fill(0, 0, 0, w - 1, h - 1, l - 1, AIR);
            // Le pont : son tablier, ses parapets ebreches, ses piles et leurs lanternes.
            p.fill(5, 0, 0, 11, 0, 40, poli);
            for x in [5, 11] {
                for z in 0..=40 {
                    if hash(z, x, 1, p.p.seed) % 7 != 0 {
                        let b = brick(p, seed, x, 1, z);
                        p.put(x, 1, z, b, 0);
                    }
                }
            }
            for z in [6, 18, 30] {
                for x in 5..=11 {
                    for dz in 0..2 {
                        p.pile_with(x, -1, z + dz, raw);
                    }
                }
                for x in [5, 11] {
                    bricks(p, seed, x, 2, z, x, 4, z);
                    p.put(x, 5, z, LANTERN, 0);
                }
            }
            // Le corps de garde : murs, porte vers le pont, etage creneele, coffres et or.
            bricks(p, seed, 0, 0, 41, w - 1, 16, l - 1);
            p.fill(1, 1, 42, w - 2, 15, l - 2, AIR);
            p.fill(1, 8, 42, w - 2, 8, l - 2, poli);
            p.fill(6, 1, 41, 10, 6, 41, AIR);
            for x in (0..w).step_by(2) {
                for z in [41, l - 1] {
                    let b = brick(p, seed, x, 17, z);
                    p.put(x, 17, z, b, 0);
                }
            }
            for x in 0..w {
                for z in 41..l {
                    p.pile_with(x, -1, z, raw);
                }
            }
            p.put(2, 1, 54, CHEST, LOOT_BRIDGE);
            p.put(14, 1, 54, CHEST, LOOT_BRIDGE);
            p.put(8, 1, 55, GOLD_BLOCK, 0);
            p.put(8, 9, 55, GOLD_BLOCK, 0);
            p.put(7, 9, 55, dore, 0);
            let m = ladder_meta(p, -1);
            for y in 1..=9 {
                p.put(1, y, 43, ROPE_LADDER, m);
            }
        }
    }
}

/// La meta d'une echelle collee au mur de gauche (`wall` -1) ou de droite (1) de la piece.
fn ladder_meta(p: &Painter, wall: i32) -> u8 {
    let d = crate::signal::DIRS4[p.turn(wall, 0) as usize];
    crate::signal::attach_index(d) << 1
}

/// Le contenu d'un coffre du bastion.
pub fn loot(table: u8, rng: &mut Rng) -> Vec<Slot> {
    let mut slots: Vec<Slot> = vec![None; 27];
    let gold_gear = |rng: &mut Rng, id: Id| Stack { ench: ench::with_levels(id, rng.range(5, 31) as u32, rng.next() as u64), ..Stack::new(id, 1) };
    let sword = items::tool_id(items::SWORD, 6);
    let axe = items::tool_id(items::AXE, 6);
    let armor = |s: u8| items::armor_id(s, 3);
    let dia = |s: u8| items::armor_id(s, 4);
    let gilded = ishi::block(ishi::SUMI_DORE) as Id;
    // Un lot : (objet, minimum, maximum, poids) ; `enchant` : l'enchanter.
    type Entry = (Id, i32, i32, i32, bool);
    let mut pools: Vec<(i32, i32, Vec<Entry>)> = Vec::new();
    match table {
        LOOT_TREASURE => {
            pools.push((
                3,
                3,
                vec![
                    (items::TAMAHAGANE, 1, 1, 15, false),
                    (SATETSU as Id, 1, 1, 10, false),
                    (items::TAMA_SHARD, 1, 1, 8, false),
                    (SATETSU as Id, 2, 2, 4, false),
                    (items::tool_id(items::SWORD, 3), 1, 1, 6, true),
                    (dia(1), 1, 1, 6, true),
                    (dia(0), 1, 1, 6, true),
                    (dia(2), 1, 1, 6, true),
                    (dia(3), 1, 1, 6, true),
                    (items::DIAMOND, 2, 6, 6, false),
                    (items::KIN_RINGO_KAMI, 1, 1, 2, false),
                ],
            ));
            pools.push((1, 1, vec![(items::TAMA_GABARIT, 1, 1, 1, false)]));
            pools.push((
                3,
                4,
                vec![
                    (items::ARROW, 12, 25, 1, false),
                    (GOLD_BLOCK as Id, 2, 5, 1, false),
                    (items::GOLD_INGOT, 3, 9, 1, false),
                    (items::IRON_INGOT, 3, 9, 1, false),
                    (OBSIDIAN as Id, 3, 5, 1, false),
                    (items::EMBER_CRYSTAL, 8, 23, 1, false),
                    (gilded, 5, 15, 1, false),
                    (items::EMBER_CREAM, 3, 8, 1, false),
                ],
            ));
        }
        LOOT_BRIDGE => {
            pools.push((
                1,
                1,
                vec![
                    (items::DOKYU, 1, 1, 1, false),
                    (items::ARROW, 10, 28, 1, false),
                    (gilded, 8, 12, 1, false),
                    (OBSIDIAN as Id, 3, 8, 1, false),
                    (GOLD_BLOCK as Id, 1, 1, 1, false),
                    (items::GOLD_INGOT, 4, 9, 1, false),
                    (items::IRON_INGOT, 4, 9, 1, false),
                    (sword, 1, 1, 1, true),
                    (armor(1), 1, 1, 1, true),
                    (armor(0), 1, 1, 1, true),
                    (armor(2), 1, 1, 1, true),
                    (armor(3), 1, 1, 1, true),
                    (axe, 1, 1, 1, true),
                ],
            ));
            pools.push((
                2,
                2,
                vec![
                    (items::STRING, 1, 6, 1, false),
                    (items::LEATHER, 1, 3, 1, false),
                    (items::ARROW, 5, 17, 1, false),
                    (items::IRON_NUGGET, 2, 6, 1, false),
                    (items::GOLD_NUGGET, 2, 6, 1, false),
                ],
            ));
        }
        LOOT_STABLE => {
            pools.push((
                1,
                1,
                vec![
                    (items::tool_id(items::SHOVEL, 3), 1, 1, 15, true),
                    (items::tool_id(items::PICK, 3), 1, 1, 12, true),
                    (items::TAMA_SHARD, 1, 1, 8, false),
                    (SATETSU as Id, 1, 1, 12, false),
                    (SATETSU as Id, 2, 2, 5, false),
                    (items::SADDLE, 1, 1, 12, false),
                    (GOLD_BLOCK as Id, 2, 4, 16, false),
                    (items::GOLDEN_DAIKON, 8, 17, 10, false),
                    (items::KIN_RINGO, 1, 1, 10, false),
                ],
            ));
            pools.push((
                3,
                4,
                vec![
                    (axe, 1, 1, 1, false),
                    (OBSIDIAN as Id, 1, 5, 1, false),
                    (EMBER as Id, 3, 6, 1, false),
                    (gilded, 2, 4, 1, false),
                    (SOUL_SAND as Id, 2, 7, 1, false),
                    (CRIMSON_MOSS as Id, 2, 7, 1, false),
                    (items::GOLD_NUGGET, 2, 8, 1, false),
                    (items::LEATHER, 1, 3, 1, false),
                    (items::ARROW, 5, 17, 1, false),
                    (items::STRING, 3, 8, 1, false),
                    (items::RAW_MEAT, 2, 5, 1, false),
                    (items::COOKED_MEAT, 2, 5, 1, false),
                    (REISHI as Id, 2, 7, 1, false),
                ],
            ));
        }
        _ => {
            pools.push((
                1,
                1,
                vec![
                    (items::tool_id(items::PICK, 3), 1, 1, 6, true),
                    (items::tool_id(items::SHOVEL, 2), 1, 1, 6, false),
                    (items::DOKYU, 1, 1, 6, true),
                    (SATETSU as Id, 1, 1, 12, false),
                    (items::TAMA_SHARD, 1, 1, 4, false),
                    (items::ARROW, 10, 22, 10, false),
                    (items::GOLDEN_DAIKON, 6, 17, 12, false),
                    (items::KIN_RINGO, 1, 1, 9, false),
                    (items::MAKIMONO, 1, 1, 10, false),
                    (crate::nobori::katagami_of(crate::nobori::INOSHISHI).unwrap_or(items::STRING), 1, 1, 9, false),
                ],
            ));
            pools.push((
                2,
                2,
                vec![
                    (items::tool_id(items::SWORD, 2), 1, 1, 2, false),
                    (IRON_BLOCK as Id, 1, 1, 2, false),
                    (armor(3), 1, 1, 1, true),
                    (axe, 1, 1, 1, true),
                    (GOLD_BLOCK as Id, 1, 1, 2, false),
                    (items::DOKYU, 1, 1, 1, false),
                    (items::GOLD_INGOT, 1, 6, 2, false),
                    (items::IRON_INGOT, 1, 6, 2, false),
                    (sword, 1, 1, 2, false),
                    (armor(1), 1, 1, 2, false),
                    (armor(0), 1, 1, 2, false),
                    (armor(2), 1, 1, 2, false),
                    (armor(3), 1, 1, 2, false),
                ],
            ));
            pools.push((
                3,
                4,
                vec![
                    (OBSIDIAN as Id, 1, 5, 3, false),
                    (gilded, 1, 5, 2, false),
                    (IRON_CHAIN as Id, 2, 10, 2, false),
                    (items::EMBER_CREAM, 2, 6, 2, false),
                    (BONE_BLOCK as Id, 3, 6, 2, false),
                    (items::IRON_NUGGET, 2, 8, 2, false),
                    (OBSIDIAN as Id, 4, 6, 2, false),
                    (items::GOLD_NUGGET, 2, 8, 2, false),
                    (items::STRING, 4, 6, 2, false),
                    (items::ARROW, 5, 17, 2, false),
                    (items::COOKED_MEAT, 1, 1, 1, false),
                ],
            ));
        }
    }
    // Hors du tresor, le gabarit du tamahagane une fois sur dix.
    if table != LOOT_TREASURE && rng.range(0, 10) == 0 {
        pools.push((1, 1, vec![(items::TAMA_GABARIT, 1, 1, 1, false)]));
    }
    for (lo, hi, entries) in pools {
        let total: i32 = entries.iter().map(|e| e.3).sum();
        for _ in 0..rng.range(lo, hi + 1) {
            let mut k = rng.range(0, total);
            let Some(&(id, a, b, _, enchant)) = entries.iter().find(|e| {
                k -= e.3;
                k < 0
            }) else {
                continue;
            };
            let n = rng.range(a, b + 1).min(items::max_stack(id) as i32).max(1) as u8;
            let mut st = if enchant { gold_gear(rng, id) } else { Stack::new(id, n) };
            if id == items::MAKIMONO {
                // Le livre de Vitesse des ames.
                st.ench = ench::Ench::NONE.with(ench::SOUL_SPEED, rng.range(1, 4) as u8);
            }
            let at = (0..8).map(|_| rng.range(0, 27) as usize).find(|i| slots[*i].is_none()).unwrap_or(13);
            slots[at] = Some(st);
        }
    }
    // Le gabarit maki-e du groin, une fois sur douze (tire en dernier : le reste du butin ne change pas).
    if rng.range(0, 12) == 0 {
        let at = (0..8).map(|_| rng.range(0, 27) as usize).find(|i| slots[*i].is_none()).unwrap_or(13);
        slots[at] = Some(Stack::new(crate::makie::template(crate::makie::SNOUT), 1));
    }
    slots
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: crate::gen::Seed = crate::gen::Seed::v1(12345);

    /// D12i : trois ouvrages sur cinq sont des bastions, de quatre formes, a 33 de hauteur, jamais dans les coulees
    /// de basalte ; ils se posent en sumi-ishi, avec leurs coffres et leurs gardes.
    #[test]
    fn bastions_stand_in_yomi() {
        let mut seen = std::collections::HashMap::new();
        let mut all = Vec::new();
        for rx in -6..6 {
            for rz in -6..6 {
                if let Some(b) = bastion(SEED, rx, rz) {
                    *seen.entry(format!("{:?}", b.variant)).or_insert(0) += 1;
                    assert_eq!(b.piece.bb.y0, BASE);
                    assert!(toride::fortress(SEED, rx, rz).is_none());
                    all.push(b);
                }
            }
        }
        assert!((60..110).contains(&all.len()), "{}", all.len());
        assert_eq!(seen.len(), 4, "{seen:?}");
        // Chaque forme : ses coffres et ses gardes, poses dans ses chunks.
        let mut done = std::collections::HashSet::new();
        for b in &all {
            if !done.insert(format!("{:?}", b.variant)) {
                continue;
            }
            let bb = b.piece.bb;
            let (mut chests, mut sumi, mut guards_n, mut musha) = (0, 0, 0, 0);
            for cz in bb.z0.div_euclid(16)..=bb.z1.div_euclid(16) {
                for cx in bb.x0.div_euclid(16)..=bb.x1.div_euclid(16) {
                    let c = crate::gen::generate(1, SEED, cx, cz);
                    for i in 0..c.b.len() {
                        if c.b[i] == CHEST && (LOOT_TREASURE..=LOOT_STABLE).contains(&c.m[i]) {
                            chests += 1;
                        }
                        if ishi::of(c.b[i]).is_some_and(|(f, _)| (ishi::SUMI..=ishi::SUMI_DORE).contains(&f)) {
                            sumi += 1;
                        }
                    }
                    for g in guards(SEED, cx, cz) {
                        guards_n += 1;
                        musha += (g.1 == mk::INOSHISHI_MUSHA) as i32;
                        assert!(bb.inside([g.0[0].floor() as i32, g.0[1] as i32, g.0[2].floor() as i32]));
                    }
                }
            }
            assert!(chests >= 2 && sumi > 2000 && guards_n >= 5 && musha >= 1, "{:?} : {chests} coffres, {sumi} sumi, {guards_n} gardes", b.variant);
        }
    }

    /// G96 : en generation 4, le bastion est la structure jigsaw de Minecraft (`shiro`) : ses quatre departs, jamais
    /// dans le basalte (le pays au milieu du depart) ; dans ses chunks, son sumi-ishi, ses coffres a leurs tables, la
    /// stele du tresor, et ses gardes dans ses pieces.
    #[test]
    fn the_minecraft_bastion_in_yomi() {
        let seed = crate::gen::Seed::new(20251, 4);
        let mut starts = std::collections::HashSet::new();
        let mut all = Vec::new();
        for rx in -5..5 {
            for rz in -5..5 {
                if let Some(b) = bastion4(seed, rx, rz) {
                    let s = b.parts[0];
                    assert_eq!(s.origin[1], BASE - 1);
                    let c = crate::shiro::center(&s);
                    assert_ne!(crate::gen::yomi_biome(seed, c[0], c[2]), crate::gen::Yomi::Basalt);
                    assert!(toride::fortress(seed, rx, rz).is_none());
                    starts.insert(s.id);
                    all.push(b);
                }
            }
        }
        assert!(all.len() >= 30, "{}", all.len());
        assert_eq!(starts.len(), 4, "{starts:?}");
        let (mut chests, mut sumi, mut spawners, mut guards_n, mut musha, mut done) = (0, 0, 0, 0, 0, 0);
        for b in all.iter().filter(|b| b.parts.len() > 20).take(3) {
            done += 1;
            for cz in b.lo[2].div_euclid(16)..=b.hi[2].div_euclid(16) {
                for cx in b.lo[0].div_euclid(16)..=b.hi[0].div_euclid(16) {
                    let c = crate::gen::generate(1, seed, cx, cz);
                    for i in 0..c.b.len() {
                        if c.b[i] == CHEST && (LOOT_TREASURE..=LOOT_STABLE).contains(&c.m[i]) {
                            chests += 1;
                        }
                        spawners += (c.b[i] == SPAWNER && c.m[i] as mk::Espece == mk::YOGAN_NUPPE) as i32;
                        if ishi::of(c.b[i]).is_some_and(|(f, _)| (ishi::SUMI..=ishi::SUMI_DORE).contains(&f)) {
                            sumi += 1;
                        }
                    }
                    for g in guards(seed, cx, cz) {
                        guards_n += 1;
                        musha += (g.1 == mk::INOSHISHI_MUSHA) as i32;
                        assert!(inside(seed, [g.0[0].floor() as i32, g.0[1] as i32, g.0[2].floor() as i32]));
                    }
                }
            }
        }
        assert_eq!(done, 3);
        assert!(chests >= 6 && sumi > 6000 && guards_n >= 15 && musha >= 1, "{chests} coffres, {sumi} sumi, {guards_n} gardes, {musha} musha");
        let treasure = all.iter().find(|b| b.parts[0].id == 75).expect("un tresor");
        let mut found = 0;
        for cz in treasure.lo[2].div_euclid(16)..=treasure.hi[2].div_euclid(16) {
            for cx in treasure.lo[0].div_euclid(16)..=treasure.hi[0].div_euclid(16) {
                let c = crate::gen::generate(1, seed, cx, cz);
                found += c.b.iter().zip(&c.m).filter(|(b, m)| **b == SPAWNER && **m as mk::Espece == mk::YOGAN_NUPPE).count();
            }
        }
        assert!(found >= 1 && spawners >= 0, "{found}");
    }

    /// D12i : les coffres du bastion ; le tresor a toujours son gabarit du tamahagane, les autres une fois sur dix.
    #[test]
    fn bastion_chests_follow_their_tables() {
        let mut rng = Rng::new(9);
        let (mut gabarits, mut snouts) = (0, 0);
        let snout = crate::makie::template(crate::makie::SNOUT);
        for _ in 0..2000 {
            let t = loot(LOOT_TREASURE, &mut rng);
            assert!(t.iter().flatten().any(|s| s.id == items::TAMA_GABARIT));
            snouts += t.iter().flatten().filter(|s| s.id == snout).count();
            let n = t.iter().flatten().filter(|s| s.id != snout).count();
            assert!((5..=8).contains(&n), "{n}");
            let o = loot(LOOT_OTHER, &mut rng);
            gabarits += o.iter().flatten().filter(|s| s.id == items::TAMA_GABARIT).count();
            assert!(loot(LOOT_BRIDGE, &mut rng).iter().flatten().count() >= 2);
            assert!(loot(LOOT_STABLE, &mut rng).iter().flatten().count() >= 4);
        }
        assert!((140..260).contains(&gabarits), "{gabarits}");
        // D16m : le gabarit maki-e du groin, une fois sur douze.
        assert!((110..230).contains(&snouts), "{snouts}");
    }
}
