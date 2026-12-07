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
    /// G90 : en generation 4, les graviers a fouiller, comptes piece par piece (`plan4`).
    pub g4: bool,
    pub finds: std::collections::HashMap<[i32; 3], u8>,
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
    Plan { roads, houses, band, g4: false, finds: std::collections::HashMap::new() }
}

/// G90 : le plan de la generation 4, ou le gravier a fouiller est compte comme les processeurs plafonnes
/// (CappedProcessor) des ruines des pistes : dans chaque maison six de la table commune puis trois de la rare, dans
/// chaque chemin deux, en haut de la tour deux, tires parmi le gravier qui reste (deux sur dix sont devenus de la
/// terre, un sur dix de la terre sterile, une brique de doro sur dix de la boue tassee). Garde en memoire.
pub fn plan4(seed: u32) -> std::rc::Rc<Plan> {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u32, std::rc::Rc<Plan>>> = Default::default();
    }
    if let Some(p) = CACHE.with(|c| c.borrow().get(&seed).cloned()) {
        return p;
    }
    let mut p = plan(seed);
    p.g4 = true;
    let mut rng = Rng::new(seed as u64 | 1 << 34);
    let gravel = |p: &Plan, x0: i32, x1: i32, y0: i32, y1: i32, z0: i32, z1: i32| -> Vec<[i32; 3]> {
        (x0..=x1).flat_map(|x| (y0..=y1).flat_map(move |y| (z0..=z1).map(move |z| [x, y, z]))).filter(|&[x, y, z]| cell(p, x, y, z, seed) == Some((GRAVEL, 0))).collect()
    };
    let mut pick = |finds: &mut std::collections::HashMap<[i32; 3], u8>, mut cells: Vec<[i32; 3]>, tables: &[(u8, usize)]| {
        cells.retain(|c| !finds.contains_key(c));
        for &(table, n) in tables {
            for _ in 0..n {
                if cells.is_empty() {
                    return;
                }
                let c = cells.swap_remove(rng.range(0, cells.len() as i32) as usize);
                finds.insert(c, hk::meta(table));
            }
        }
    };
    let mut finds = std::collections::HashMap::new();
    for h in p.houses.clone() {
        let cells = gravel(&p, h.x0, h.x0 + h.w - 1, 0, 5, h.z0, h.z0 + h.d - 1);
        pick(&mut finds, cells, &[(hk::TRAIL, 6), (hk::TRAIL_RARE, 3)]);
    }
    for &(k, len) in &p.roads.clone() {
        let [a, b] = DIRS[k];
        let ends = [[a * 4, b * 4], [a * (3 + len), b * (3 + len)]];
        let (x0, x1) = (ends[0][0].min(ends[1][0]) - 1, ends[0][0].max(ends[1][0]) + 1);
        let (z0, z1) = (ends[0][1].min(ends[1][1]) - 1, ends[0][1].max(ends[1][1]) + 1);
        let cells = gravel(&p, x0, x1, 0, 0, z0, z1);
        pick(&mut finds, cells, &[(hk::TRAIL, 2)]);
    }
    let top = gravel(&p, -3, 3, 8, 15, -3, 3);
    pick(&mut finds, top, &[(hk::TRAIL, 2)]);
    p.finds = finds;
    let p = std::rc::Rc::new(p);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 16 {
            c.clear();
        }
        c.insert(seed, p.clone());
    });
    p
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
    let c = base(plan, x, y, z, seed)?;
    if !plan.g4 {
        return Some(c);
    }
    // G90 : le gravier a fouiller est celui que le plan a compte ; une brique de doro sur dix est de la boue tassee,
    // un gravier sur cinq de la terre, un sur dix de la terre sterile (les regles des ruines des pistes).
    if let Some(&m) = plan.finds.get(&[x, y, z]) {
        return Some((HORI_JARI, m));
    }
    let r = hash(x, y + 4096, z, seed) % 10;
    Some(match c.0 {
        GRAVEL if r < 2 => (DIRT, 0),
        GRAVEL if r == 2 => (crate::blocks::ARETSUCHI, 0),
        b if b == ishi::block(ishi::DORO_BRIQUES) && r == 3 => (crate::blocks::DORO_KATAME, 0),
        _ => c,
    })
}

/// La case du relais avant le compte du gravier a fouiller.
fn base(plan: &Plan, x: i32, y: i32, z: i32, seed: u32) -> Option<(B, u8)> {
    let r = hash(x, y, z, seed);
    let fill = |r: u32| if plan.g4 { (GRAVEL, 0) } else { fill(r) };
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

/// G81 : les huit formes des os de dragon de la generation 4, aux tailles et aux nombres d'os des huit gabarits de
/// Minecraft (quatre echines, quatre cranes) : (largeur, hauteur, longueur, os).
pub const FOSSIL_FORMS: [(i32, i32, i32, usize); 8] = [(3, 3, 13, 37), (5, 4, 13, 61), (7, 4, 13, 97), (9, 5, 13, 121), (6, 5, 7, 86), (7, 5, 5, 75), (5, 4, 5, 58), (4, 4, 4, 32)];

/// Les os d'une forme, dans sa boite : une echine (des vertebres en haut, des cotes qui descendent de chaque cote, les
/// plus longues coupees d'abord) ou un crane (une coque arrondie, ses orbites et sa machoire ouverte).
pub fn fossil_form(k: usize) -> Vec<[i32; 3]> {
    let (w, h, d, n) = FOSSIL_FORMS[k];
    let c = (w - 1) / 2;
    let mut v: Vec<([i32; 3], i32)> = Vec::new();
    if k < 4 {
        for z in 0..d {
            v.push(([c, h - 1, z], 0));
        }
        // Les cotes : du dos vers les flancs, puis vers le bas ; celles des z impairs d'abord, puis les autres.
        for (pass, zs) in [(0, (1..d - 1).step_by(2).collect::<Vec<_>>()), (100, (2..d - 2).step_by(2).collect::<Vec<_>>())] {
            for z in zs {
                for side in [-1, 1] {
                    let mut step = 0;
                    for k in 1..=c {
                        step += 1;
                        v.push(([c + side * k, h - 1, z], pass + step));
                    }
                    for y in (0..h - 1).rev() {
                        step += 1;
                        v.push(([c + side * c, y, z], pass + step));
                    }
                }
            }
        }
        // Sous les vertebres, en dernier.
        for z in 0..d {
            v.push(([c, h - 2, z], 1000));
        }
    } else {
        let (rx, ry, rz) = (w as f32 / 2.0, h as f32 / 2.0, d as f32 / 2.0);
        for x in 0..w {
            for y in 0..h {
                for z in 0..d {
                    let e = ((x as f32 + 0.5 - rx) / rx).powi(2) + ((y as f32 + 0.5 - ry) / ry).powi(2) + ((z as f32 + 0.5 - rz) / rz).powi(2);
                    let eye = z == d - 1 && y == h - 2 && (x == c - 1 || x == w - 1 - (c - 1)) && w >= 5;
                    let jaw = y == 0 && z >= d / 2 && x > 0 && x < w - 1;
                    if eye || jaw {
                        continue;
                    }
                    v.push(([x, y, z], ((e - 0.8).abs() * 1000.0) as i32));
                }
            }
        }
    }
    v.sort_by_key(|(p, r)| (*r, p[2], p[0], p[1]));
    let mut seen = std::collections::HashSet::new();
    v.into_iter().filter(|(p, _)| seen.insert(*p)).take(n).map(|(p, _)| p).collect()
}

/// G81 : un os de dragon de la generation 4 ne del'ensemble du chunk (scx, scz), comme FossilFeature : un chunk sur
/// soixante-quatre pour chacun des deux (fossil_upper, fossil_lower), au desert et aux marais seulement ; une forme
/// sur huit, tournee au hasard, centree sur sa case ; enfoui de 15 a 24 blocs sous le plus bas sol de son emprise
/// (ou sous sa cote tiree, si elle est plus basse) ; abandonne si plus de quatre des huit coins de sa boite sont
/// vides. Un os sur dix manque ; le gabarit de minerai, pose par-dessus, en garde un sur dix : du charbon en haut, du
/// diamant d'ardoise en bas. Les cases peuvent deborder sur les chunks voisins.
pub fn fossil_plan(seed: crate::gen::Seed, scx: i32, scz: i32, lower: bool) -> Option<std::rc::Rc<Vec<([i32; 3], (B, u8))>>> {
    type Plan = Option<std::rc::Rc<Vec<([i32; 3], (B, u8))>>>;
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<(u32, u8, i32, i32, bool), Plan>> = std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let key = (seed.n, seed.gen(), scx, scz, lower);
    if let Some(p) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return p;
    }
    let p = fossil_build(seed, scx, scz, lower).map(std::rc::Rc::new);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert(key, p.clone());
    });
    p
}

fn fossil_build(seed: crate::gen::Seed, scx: i32, scz: i32, lower: bool) -> Option<Vec<([i32; 3], (B, u8))>> {
    let salt = if lower { 6403 } else { 6402 };
    let h0 = hash(scx, salt, scz, seed.n.wrapping_add(salt as u32));
    if h0 % 64 != 0 {
        return None;
    }
    let mut rng = Rng::new(h0 as u64 | 1 << 36);
    let (ox, oz) = (scx * 16 + rng.range(0, 16), scz * 16 + rng.range(0, 16));
    // Les cotes de Minecraft : en haut de Y 0 au sommet, en bas du fond a Y -8 (ici 64 de plus).
    let oy = if lower { rng.range(0, 57) } else { rng.range(64, crate::chunk::H as i32) };
    use crate::pays::Pays::*;
    if !matches!(crate::gen::pays_at(seed, ox, oz), Desert | Swamp | MangroveSwamp) {
        return None;
    }
    let turn = rng.range(0, 4);
    let k = rng.range(0, 8) as usize;
    let (w, h, d, _) = FOSSIL_FORMS[k];
    let (sx, sz) = if turn % 2 == 1 { (d, w) } else { (w, d) };
    let (lx, lz) = (ox - sx / 2, oz - sz / 2);
    let mut low = oy;
    for x in lx..lx + sx {
        for z in lz..lz + sz {
            low = low.min(crate::chikei::top_at(seed, x, z) + 1);
        }
    }
    let ty = (low - 15 - rng.range(0, 10)).max(10);
    let empty = [lx, lx + sx - 1].iter().flat_map(|&x| [ty, ty + h - 1].map(move |y| (x, y))).flat_map(|(x, y)| [lz, lz + sz - 1].map(move |z| (x, y, z))).filter(|&(x, y, z)| !crate::chikei::solid_at(seed, x, y, z)).count();
    if empty > 4 {
        return None;
    }
    let ore = if lower { (DIAMOND_ORE, 1) } else { (COAL_ORE, 0) };
    let mut out = Vec::new();
    for b in fossil_form(k) {
        let (x, z) = match turn {
            0 => (b[0], b[2]),
            1 => (sx - 1 - b[2], b[0]),
            2 => (sx - 1 - b[0], sz - 1 - b[2]),
            _ => (b[2], sz - 1 - b[0]),
        };
        let p = [lx + x, ty + b[1], lz + z];
        let r = hash(p[0], p[1], p[2], h0);
        if (r / 10) % 10 == 0 {
            out.push((p, ore));
        } else if r % 10 != 0 {
            out.push((p, (BONE_BLOCK, 0)));
        }
    }
    Some(out)
}

/// G81 : pose dans le chunk (cx, cz) la part qui lui revient des os de dragon des chunks d'alentour.
pub fn fossil4(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32) {
    for scx in cx - 1..=cx + 1 {
        for scz in cz - 1..=cz + 1 {
            for lower in [false, true] {
                let Some(plan) = fossil_plan(seed, scx, scz, lower) else { continue };
                for (p, (b, m)) in plan.iter() {
                    let (x, z) = (p[0] - cx * 16, p[2] - cz * 16);
                    if !(0..16).contains(&x) || !(0..16).contains(&z) || !(1..crate::chunk::H as i32 - 1).contains(&p[1]) {
                        continue;
                    }
                    let i = crate::chunk::idx(x as usize, p[1] as usize, z as usize);
                    // Ce que les decors ne remplacent pas (features_cannot_replace).
                    if matches!(c.b[i], crate::blocks::BEDROCK) {
                        continue;
                    }
                    c.b[i] = *b;
                    c.m[i] = *m;
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// G93 : les ruines des pistes de la generation 4, assemblees comme la structure jigsaw trail_ruins de Minecraft 26.3.

mod gabarits;
pub use gabarits::{POOLS, TEMPLATES};

/// Un connecteur (bloc jigsaw) : sa case, sa face et son haut (`FACES`), son nom, le nom qu'il cherche, son reservoir
/// (`NO_POOL` : le reservoir vide), ce qu'il devient (0 air, 1 terre, 2 pierre, 3 brique de doro, 4 gravier, 5 raku
/// rouge) et s'il est aligne (son haut doit tomber sur celui de l'autre).
#[derive(Clone, Copy, Debug)]
pub struct Conn {
    pub at: [i32; 3],
    pub front: u8,
    pub top: u8,
    pub name: u8,
    pub target: u8,
    pub pool: u8,
    pub fin: u8,
    pub aligned: bool,
}

#[allow(clippy::too_many_arguments)]
pub const fn c(at: [i32; 3], front: u8, top: u8, name: u8, target: u8, pool: u8, fin: u8, aligned: bool) -> Conn {
    Conn { at, front, top, name, target, pool, fin, aligned }
}

/// Un gabarit : sa sorte (`K_*`), son numero dans la sorte, ses processeurs (0 maisons, 1 chemins, 2 haut de la tour),
/// sa taille et ses connecteurs.
#[derive(Clone, Copy, Debug)]
pub struct Tpl {
    pub kind: u8,
    pub n: u8,
    pub proc: u8,
    pub size: [i32; 3],
    pub conns: &'static [Conn],
}

pub const K_TOP: u8 = 0;
pub const K_TOWER: u8 = 1;
pub const K_HALL: u8 = 2;
pub const K_LARGE_HALL: u8 = 3;
pub const K_ROOM: u8 = 4;
pub const K_PLATFORM: u8 = 5;
pub const K_STABLE: u8 = 6;
pub const K_GROUP_HALL: u8 = 7;
pub const K_LARGE_ROOM: u8 = 8;
pub const K_ONE_ROOM: u8 = 9;
pub const K_GROUP_FULL: u8 = 10;
pub const K_GROUP_LOWER: u8 = 11;
pub const K_GROUP_ROOM: u8 = 12;
pub const K_GROUP_UPPER: u8 = 13;
pub const K_LONG_END: u8 = 14;
pub const K_ROAD_END: u8 = 15;
pub const K_SECTION: u8 = 16;
pub const K_SPACER: u8 = 17;
pub const K_DECOR: u8 = 18;

/// Les faces : nord, sud, ouest, est, haut, bas.
pub const FACES: [[i32; 3]; 6] = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0], [0, 1, 0], [0, -1, 0]];
pub const NO_POOL: u8 = u8::MAX;
/// La profondeur des pieces (size 7) et la portee autour de la tour (max_distance_from_center 80).
pub const SIZE: u8 = 7;
pub const REACH: i32 = 80;
/// La tour de depart : quinze blocs sous la surface (start_height -15, projetee sur WORLD_SURFACE_WG).
pub const START: i32 = -15;

/// Une piece posee : son gabarit, son origine, son quart de tour et sa profondeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub id: u16,
    pub origin: [i32; 3],
    pub rot: u8,
    pub depth: u8,
}

impl Part {
    pub fn tpl(&self) -> &'static Tpl {
        &TEMPLATES[self.id as usize]
    }

    pub fn world(&self, p: [i32; 3]) -> [i32; 3] {
        let t = crate::hinagata::transform(p, 0, self.rot);
        [self.origin[0] + t[0], self.origin[1] + t[1], self.origin[2] + t[2]]
    }

    /// La boite de la piece dans le monde, bornes comprises.
    pub fn bb(&self) -> ([i32; 3], [i32; 3]) {
        let s = self.tpl().size;
        let (a, b) = (self.world([0, 0, 0]), self.world([s[0] - 1, s[1] - 1, s[2] - 1]));
        (std::array::from_fn(|k| a[k].min(b[k])), std::array::from_fn(|k| a[k].max(b[k])))
    }
}

fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
}

fn turn(d: u8, rot: u8) -> [i32; 3] {
    crate::hinagata::transform(FACES[d as usize], 0, rot)
}

fn inside(p: [i32; 3], lo: [i32; 3], hi: [i32; 3]) -> bool {
    (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k])
}

fn overlaps(a: ([i32; 3], [i32; 3]), b: ([i32; 3], [i32; 3])) -> bool {
    (0..3).all(|k| a.0[k] <= b.1[k] && b.0[k] <= a.1[k])
}

/// JigsawBlock.canAttach : les faces opposees, le meme haut si le joint est aligne, le nom cherche.
fn attach(c: &Conn, crot: u8, k: &Conn, krot: u8) -> bool {
    let (a, b) = (turn(c.front, crot), turn(k.front, krot));
    a == [-b[0], -b[1], -b[2]] && (!c.aligned || turn(c.top, crot) == turn(k.top, krot)) && c.target == k.name
}

/// Assemble des ruines depuis le coin `at` d'un chunk (JigsawPlacement.addPieces) : la tour, tiree au sort et tournee
/// au hasard, son pied quinze blocs sous la surface au milieu de sa boite ; puis, piece apres piece dans l'ordre ou
/// elles se posent, chaque connecteur (dans un ordre tire au sort) essaie les gabarits de son reservoir melanges,
/// leurs quatre quarts de tour melanges et leurs connecteurs melanges ; une piece accrochee a l'interieur de la boite
/// de sa mere doit y tenir sans toucher ses autres filles, les autres tenir a 80 blocs de la tour sans toucher aucune
/// piece. Passe la profondeur 7, le repli (vide) ne pose plus rien.
pub fn assemble(rng: &mut Rng, at: [i32; 2], ground: &dyn Fn(i32, i32) -> i32) -> Vec<Part> {
    let rot = rng.range(0, 4) as u8;
    let id = POOLS[0][rng.range(0, POOLS[0].len() as i32) as usize];
    let mut start = Part { id, origin: [at[0], 0, at[1]], rot, depth: 0 };
    let (lo, hi) = start.bb();
    let mid = [(lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2];
    start.origin[1] = ground(mid[0], mid[1]) + 1 + START - 1;
    let y = start.origin[1] + 1;
    let (glo, ghi) = ([mid[0] - REACH, (y - REACH).max(1), mid[1] - REACH], [mid[0] + REACH, (y + REACH).min(crate::chunk::H as i32 - 2), mid[1] + REACH]);
    let mut parts = vec![start];
    let mut inner: Vec<Vec<([i32; 3], [i32; 3])>> = vec![Vec::new()];
    let mut queue = std::collections::VecDeque::from([0usize]);
    while let Some(i) = queue.pop_front() {
        let parent = parts[i];
        let (plo, phi) = parent.bb();
        let mut conns: Vec<&Conn> = parent.tpl().conns.iter().collect();
        shuffle(&mut conns, rng);
        'conn: for c in conns {
            if c.pool == NO_POOL {
                continue;
            }
            let (wc, wd) = (parent.world(c.at), turn(c.front, parent.rot));
            let tc = [wc[0] + wd[0], wc[1] + wd[1], wc[2] + wd[2]];
            let interior = inside(tc, plo, phi);
            if parent.depth == SIZE {
                continue;
            }
            let mut list = POOLS[c.pool as usize].to_vec();
            shuffle(&mut list, rng);
            for t in list {
                let mut rots = [0u8, 1, 2, 3];
                shuffle(&mut rots, rng);
                for r in rots {
                    let mut ks: Vec<&Conn> = TEMPLATES[t as usize].conns.iter().collect();
                    shuffle(&mut ks, rng);
                    for k in ks {
                        if !attach(c, parent.rot, k, r) {
                            continue;
                        }
                        let ka = crate::hinagata::transform(k.at, 0, r);
                        let child = Part { id: t, origin: [tc[0] - ka[0], tc[1] - ka[1], tc[2] - ka[2]], rot: r, depth: parent.depth + 1 };
                        let b = child.bb();
                        let fits = if interior {
                            inside(b.0, plo, phi) && inside(b.1, plo, phi) && !inner[i].iter().any(|o| overlaps(*o, b))
                        } else {
                            inside(b.0, glo, ghi) && inside(b.1, glo, ghi) && !parts.iter().any(|o| overlaps(o.bb(), b))
                        };
                        if !fits {
                            continue;
                        }
                        if interior {
                            inner[i].push(b);
                        }
                        parts.push(child);
                        inner.push(Vec::new());
                        if child.depth <= SIZE {
                            queue.push_back(parts.len() - 1);
                        }
                        continue 'conn;
                    }
                }
            }
        }
    }
    parts
}

/// Le coeur d'une piece : sa boite, moins ce qui est au-dela de ses connecteurs interieurs (la grande salle des maisons
/// groupees garde ses cotes pour ses chambres).
fn core(t: &Tpl) -> ([i32; 3], [i32; 3]) {
    let mut lo = [0, 0, 0];
    let mut hi = [t.size[0] - 1, t.size[1] - 1, t.size[2] - 1];
    for c in t.conns {
        match c.front {
            0 => lo[2] = lo[2].max(c.at[2]),
            1 => hi[2] = hi[2].min(c.at[2]),
            2 => lo[0] = lo[0].max(c.at[0]),
            3 => hi[0] = hi[0].min(c.at[0]),
            _ => {}
        }
    }
    (lo, hi)
}

/// Le plancher d'une piece : sous ses connecteurs de cote les plus bas.
fn floor_of(t: &Tpl) -> i32 {
    t.conns.iter().filter(|c| c.front < 4).map(|c| c.at[1] - 1).min().unwrap_or(0).max(0)
}

/// Ce que devient un connecteur.
fn fin(f: u8) -> (B, u8) {
    match f {
        1 => (DIRT, 0),
        2 => (crate::blocks::COBBLE, 0),
        3 => (ishi::block(ishi::DORO_BRIQUES), 0),
        4 => (GRAVEL, 0),
        5 => (crate::dyes::terracotta(14), 0),
        _ => (crate::blocks::AIR, 0),
    }
}

/// Le dessin d'une piece (a nous), en coordonnees du gabarit, avant ses processeurs : des ruines de briques de doro
/// ceintes de raku, comblees de gravier puis de terre ; `None` laisse la terre.
fn draw(t: &Tpl, x: i32, y: i32, z: i32, seed: u32, band: B) -> Option<(B, u8)> {
    let [sx, sy, sz] = t.size;
    if !(0..sx).contains(&x) || !(0..sy).contains(&y) || !(0..sz).contains(&z) {
        return None;
    }
    if let Some(c) = t.conns.iter().find(|c| c.at == [x, y, z]) {
        return Some(fin(c.fin));
    }
    let mud = (ishi::block(ishi::DORO_BRIQUES), 0);
    let raku = (band, 0);
    let r = hash(x, y, z, seed);
    match t.kind {
        K_TOWER => {
            let edge = x == 0 || z == 0 || x == sx - 1 || z == sz - 1;
            if y == 0 {
                return Some(mud);
            }
            if edge {
                // Le passage au-dessus de chaque porte, comble de gravier ; les fenetres du milieu aussi.
                let door = t.conns.iter().any(|c| c.front < 4 && c.at[0] == x && c.at[2] == z && (c.at[1] + 1..=c.at[1] + 2).contains(&y));
                if door || ((6..=7).contains(&y) && (x == sx / 2 || z == sz / 2)) {
                    return Some((GRAVEL, 0));
                }
                return Some(if y % 4 == 0 { raku } else { mud });
            }
            Some(if y >= sy - 2 { (DIRT, 0) } else { (GRAVEL, 0) })
        }
        K_TOP => {
            let edge = x == 0 || z == 0 || x == sx - 1 || z == sz - 1;
            let corner = (x == 0 || x == sx - 1) && (z == 0 || z == sz - 1);
            match y {
                0 => Some(if edge { mud } else { (GRAVEL, 0) }),
                1 if edge => (r % 3 != 0).then_some(mud),
                1 => Some((DIRT, 0)),
                2 if edge => ((x + z) % 2 == 0 && r % 4 != 0).then_some(raku),
                3 if corner => (r % 2 == 0).then_some(mud),
                _ => None,
            }
        }
        K_LONG_END | K_ROAD_END | K_SECTION | K_SPACER => {
            // Le chemin court d'ouest en est, au milieu de sa largeur ; son niveau est celui de ses bouts.
            let side = |f: u8| t.conns.iter().find(|c| c.front == f && c.at[2] == 2).map(|c| c.at[1] - (c.fin == 0) as i32);
            let east = side(3).unwrap_or(1);
            let west = side(2).unwrap_or(east);
            let s = if x < sx / 2 { west } else { east };
            if y > s + 1 || (y == s + 1 && !(t.kind == K_ROAD_END && x == 0 && z == 2)) {
                return None;
            }
            if y == s + 1 {
                return Some((crate::blocks::COBBLE, 0));
            }
            if y < s {
                return Some((DIRT, 0));
            }
            if t.kind == K_LONG_END && x < 3 && r % 2 == 0 {
                return None;
            }
            Some(match (z - 2).abs() {
                0 => (GRAVEL, 0),
                1 if r % 5 == 0 => (GRAVEL, 0),
                1 => mud,
                2 => (crate::blocks::COBBLE, 0),
                _ => (DIRT, 0),
            })
        }
        K_DECOR => decor(t.n, x, y, z, r, band),
        _ => house(t, x, y, z, band),
    }
}

/// Une maison ecroulee : son soubassement, son sol de raku en damier, ses murs de doro ecornes aux bandes de raku et
/// leurs fenetres de verre teinte, comblee de gravier puis de terre ; les grandes ont des etages.
fn house(t: &Tpl, x: i32, y: i32, z: i32, band: B) -> Option<(B, u8)> {
    let (lo, hi) = core(t);
    if !(lo[0]..=hi[0]).contains(&x) || !(lo[2]..=hi[2]).contains(&z) {
        return None;
    }
    let f = floor_of(t);
    let sy = t.size[1];
    let mud = (ishi::block(ishi::DORO_BRIQUES), 0);
    let raku = (band, 0);
    let edge = x == lo[0] || x == hi[0] || z == lo[2] || z == hi[2];
    let corner = (x == lo[0] || x == hi[0]) && (z == lo[2] || z == hi[2]);
    let wall_top = |x: i32, z: i32| -> i32 {
        let h = hash(x, 7, z, t.size[0] as u32 * 31 + t.n as u32);
        if corner { sy - 1 } else { (f + 2 + (h % (sy - f - 1).max(1) as u32) as i32).min(sy - 1) }
    };
    if y < f {
        return Some(if edge { mud } else { (DIRT, 0) });
    }
    // Les etages : un plancher tous les cinq blocs.
    if y == f || (y > f && (y - f) % 5 == 0 && sy - f > 8 && !edge) {
        return Some(match t.kind {
            K_STABLE => (DIRT, 0),
            K_PLATFORM => mud,
            _ if (x + z).rem_euclid(2) == 0 => raku,
            _ => (SUYAKI, 0),
        });
    }
    if edge {
        if y > wall_top(x, z) {
            return None;
        }
        let door = t.conns.iter().any(|c| c.front < 4 && c.at[0] == x && c.at[2] == z && (c.at[1] + 1..=c.at[1] + 2).contains(&y));
        if door {
            return Some((GRAVEL, 0));
        }
        let mid = (x == (lo[0] + hi[0]) / 2) || (z == (lo[2] + hi[2]) / 2);
        if mid && (y - f) % 5 == 2 && t.n % 2 == 1 && !corner {
            return Some((crate::dyes::glass([1, 4, 11, 14, 12][t.n as usize % 5]), 0));
        }
        return Some(if (y - f) % 4 == 0 || corner && (y - f) % 2 == 0 { raku } else { mud });
    }
    let fill = (sy - f) * 2 / 3 + f;
    if y > fill.max(f + 3) {
        return None;
    }
    // Ce qui reste dedans : les piliers de la grande salle, l'estrade, la botte de paille de l'ecurie.
    match t.kind {
        K_LARGE_HALL if (x - lo[0]) % 4 == 2 && (z - lo[2]) % 3 == 1 => return Some(raku),
        K_PLATFORM if y == f + 1 => return Some(mud),
        K_STABLE if y == f + 1 && x == lo[0] + 1 && z == lo[2] + 1 => return Some((crate::blocks::WARA, 0)),
        _ => {}
    }
    Some(if (y - f) % 5 <= 2 { (GRAVEL, 0) } else { (DIRT, 0) })
}

/// Le decor au bord du chemin (sept dessins a nous) : un mur et sa niche, une lanterne de pierre, des jarres, une
/// colonne couchee, un portique, un puits comble.
fn decor(n: u8, x: i32, y: i32, z: i32, r: u32, band: B) -> Option<(B, u8)> {
    use crate::blocks::{COBBLE, LANTERN, STONE, STONE_SLAB};
    let mud = (ishi::block(ishi::DORO_BRIQUES), 0);
    let raku = (band, 0);
    let g = (GRAVEL, 0);
    match n {
        1 | 5 => match (y, z) {
            (1, 1) => Some(mud),
            (1, 0) | (2, 0) => Some(g),
            (2, 1) if x == 0 || x == 6 => Some(raku),
            (2, 1) if x == 3 => Some((crate::dyes::candle(0), 1)),
            (2, 1) => Some(mud),
            (3, 1) if (1..=5).contains(&x) && r % 3 != 0 => Some(mud),
            (4, 1) if x == 3 => Some(raku),
            _ => None,
        },
        2 => match (x, y, z) {
            (2, 1, 1) => Some((COBBLE, 0)),
            (2, 2, 1) | (2, 3, 1) => Some((STONE, 0)),
            (2, 4, 1) => Some((LANTERN, 0)),
            (2, 5, 1) => Some((STONE_SLAB, 0)),
            (1..=3, 1, 0..=1) => Some(g),
            _ => None,
        },
        3 => match (x, y, z) {
            (1..=3, 1, 1..=2) => Some(raku),
            (2, 2, 1..=2) => Some(raku),
            (2, 3, 2) => Some(raku),
            (0 | 4, 1, _) => Some(g),
            _ => None,
        },
        4 => match (y, z) {
            (1, 1) => Some(if x % 2 == 0 { raku } else { mud }),
            (1, 2) => Some(g),
            _ => None,
        },
        6 => match (x, y, z) {
            (0 | 4, 1..=3, 1) => Some(raku),
            (_, 4, 1) => Some(mud),
            (1..=3, 1, 1) => Some(g),
            _ => None,
        },
        _ => match (x, y, z) {
            (2, 0..=2, 2) => Some(g),
            (1..=3, 1..=2, 1..=3) => Some((COBBLE, 0)),
            (1..=3, 0, 1..=3) => Some(g),
            _ => None,
        },
    }
}

/// Les processeurs de la piece (trail_ruins_*_archaeology), avant le compte : deux graviers sur dix deviennent de la
/// terre, un sur dix du reste de la terre sterile, une brique de doro sur dix de la boue tassee (pas en haut de la tour).
fn rules(t: &Tpl, b: (B, u8), x: i32, y: i32, z: i32, seed: u32) -> (B, u8) {
    if t.proc == 2 {
        return b;
    }
    let r = hash(x, y + 4096, z, seed);
    match b.0 {
        GRAVEL if r % 100 < 20 => (DIRT, 0),
        GRAVEL if (r / 100) % 10 == 0 => (crate::blocks::ARETSUCHI, 0),
        m if m == ishi::block(ishi::DORO_BRIQUES) && (r / 1000) % 10 == 0 => (crate::blocks::DORO_KATAME, 0),
        _ => b,
    }
}

/// Le gravier a fouiller d'une piece (CappedProcessor) : parmi le gravier qui reste, melange, six de la table commune
/// puis trois de la rare dans les maisons, deux de la commune dans les chemins et en haut de la tour. Garde en memoire.
pub fn finds(id: u16, seed: u32) -> std::rc::Rc<std::collections::HashMap<[i32; 3], u8>> {
    type Cache = std::collections::HashMap<(u16, u32), std::rc::Rc<std::collections::HashMap<[i32; 3], u8>>>;
    thread_local! {
        static CACHE: std::cell::RefCell<Cache> = Default::default();
    }
    if let Some(f) = CACHE.with(|c| c.borrow().get(&(id, seed)).cloned()) {
        return f;
    }
    let t = &TEMPLATES[id as usize];
    let [sx, sy, sz] = t.size;
    let mut cells: Vec<[i32; 3]> = Vec::new();
    for y in 0..sy {
        for z in 0..sz {
            for x in 0..sx {
                if let Some(b) = draw(t, x, y, z, seed, 1) {
                    if rules(t, b, x, y, z, seed).0 == GRAVEL {
                        cells.push([x, y, z]);
                    }
                }
            }
        }
    }
    let mut rng = Rng::new(seed as u64 | 1 << 35);
    shuffle(&mut cells, &mut rng);
    let caps: &[(u8, usize)] = match t.proc {
        0 => &[(hk::TRAIL, 6), (hk::TRAIL_RARE, 3)],
        _ => &[(hk::TRAIL, 2)],
    };
    let mut out = std::collections::HashMap::new();
    let mut it = cells.into_iter();
    for &(table, n) in caps {
        for c in it.by_ref().take(n) {
            out.insert(c, hk::meta(table));
        }
    }
    let f = std::rc::Rc::new(out);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 4096 {
            c.clear();
        }
        c.insert((id, seed), f.clone());
    });
    f
}

/// Une case d'une piece des ruines de la generation 4 (coordonnees du gabarit) : son dessin, ses processeurs, son
/// gravier a fouiller. `site` : la graine des ruines (la couleur des bandes de raku).
pub fn cell4(id: u16, x: i32, y: i32, z: i32, seed: u32, site: u32) -> Option<(B, u8)> {
    let t = &TEMPLATES[id as usize];
    let band = crate::dyes::terracotta([1u8, 14, 12, 4, 0][(site % 5) as usize]);
    let b = draw(t, x, y, z, seed, band)?;
    let b = rules(t, b, x, y, z, seed);
    if b.0 == GRAVEL {
        if let Some(&m) = finds(id, seed).get(&[x, y, z]) {
            return Some((HORI_JARI, m));
        }
    }
    Some(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G81 : les huit formes ont la taille et le nombre d'os des gabarits de Minecraft ; en generation 4, les os ne
    /// sont qu'au desert et aux marais, enfouis, et debordent sur les chunks voisins.
    #[test]
    fn dragon_bones_like_minecraft() {
        for (k, (w, h, d, n)) in FOSSIL_FORMS.iter().enumerate() {
            let f = fossil_form(k);
            assert_eq!(f.len(), *n, "forme {k}");
            assert!(f.iter().all(|p| (0..*w).contains(&p[0]) && (0..*h).contains(&p[1]) && (0..*d).contains(&p[2])));
            let distinct: std::collections::HashSet<_> = f.iter().collect();
            assert_eq!(distinct.len(), *n);
            // La boite est remplie dans ses trois sens.
            assert_eq!((f.iter().map(|p| p[0]).max(), f.iter().map(|p| p[2]).max()), (Some(w - 1), Some(d - 1)), "forme {k}");
        }
        let seed = crate::gen::Seed::new(20251, 4);
        let (mut plans, mut wide, mut lows) = (0, 0, 0);
        // Autour d'une tombe du desert et d'une cabane du marais.
        let near: Vec<(i32, i32)> = [crate::haichi::PYRAMIDS, crate::haichi::SWAMP_HUTS]
            .iter()
            .filter_map(|set| crate::structures::sites_in(seed, &[*set], 0, 0, 20000).into_iter().next())
            .map(|l| (l.site.x.div_euclid(16), l.site.z.div_euclid(16)))
            .collect();
        assert_eq!(near.len(), 2);
        for (scx, scz) in near.iter().flat_map(|&(x, z)| (x - 40..x + 40).flat_map(move |a| (z - 40..z + 40).map(move |b| (a, b)))) {
            {
                for lower in [false, true] {
                    let Some(p) = fossil_plan(seed, scx, scz, lower) else { continue };
                    plans += 1;
                    lows += lower as usize;
                    let ores = p.iter().filter(|(_, b)| b.0 != BONE_BLOCK).count();
                    assert!(ores * 4 < p.len(), "{ores} / {}", p.len());
                    for (q, (b, m)) in p.iter() {
                        assert!(*b == BONE_BLOCK || (*b, *m) == if lower { (DIAMOND_ORE, 1) } else { (COAL_ORE, 0) });
                        assert!(q[1] + 15 <= crate::chikei::top_at(seed, q[0], q[2]) + 1 + 5, "enfoui");
                        if lower {
                            assert!(q[1] < 64 - 8 + 5);
                        }
                    }
                    let first = p[0].0;
                    use crate::pays::Pays::*;
                    let cx = first[0].div_euclid(16);
                    assert!((cx - scx).abs() <= 1);
                    if p.iter().any(|(q, _)| q[0].div_euclid(16) != scx || q[2].div_euclid(16) != scz) {
                        wide += 1;
                        // Dans les chunks generes, de part et d'autre du bord.
                        if wide == 1 {
                            let mut chunks = std::collections::HashMap::new();
                            let mut same = 0;
                            for (q, blk) in p.iter() {
                                let key = (q[0].div_euclid(16), q[2].div_euclid(16));
                                let c = chunks.entry(key).or_insert_with(|| crate::gen::generate(0, seed, key.0, key.1));
                                let i = crate::chunk::idx(q[0].rem_euclid(16) as usize, q[1] as usize, q[2].rem_euclid(16) as usize);
                                same += ((c.b[i], c.m[i]) == *blk) as usize;
                            }
                            assert!(chunks.len() >= 2 && same * 10 >= p.len() * 9, "{same} / {} dans {} chunks", p.len(), chunks.len());
                        }
                    }
                    let _ = (Desert, Swamp, MangroveSwamp);
                }
            }
        }
        assert!(plans >= 3 && wide >= 1 && lows >= 1, "{plans} os, {wide} a cheval, {lows} en bas");
    }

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

        // G90 : en generation 4, le gravier a fouiller est plafonne piece par piece : six de la table commune et
        // trois de la rare par maison, deux par chemin, deux en haut de la tour.
        for seed in [77u32, 1234, 99_999] {
            let p = plan4(seed);
            let all: Vec<([i32; 3], (B, u8))> = (LO[0]..=HI[0]).flat_map(|x| (LO[1]..=HI[1]).flat_map(move |y| (LO[2]..=HI[2]).map(move |z| (x, y, z)))).filter_map(|(x, y, z)| cell(&p, x, y, z, seed).map(|c| ([x, y, z], c))).collect();
            let dig: Vec<_> = all.iter().filter(|c| c.1 .0 == HORI_JARI).collect();
            let rare = dig.iter().filter(|c| hk::table(c.1 .1) == hk::TRAIL_RARE).count();
            assert_eq!(dig.len(), 9 * p.houses.len() + 2 * p.roads.len() + 2, "graine {seed}");
            assert_eq!(rare, 3 * p.houses.len());
            for h in &p.houses {
                let inside = dig.iter().filter(|c| (h.x0..h.x0 + h.w).contains(&c.0[0]) && (h.z0..h.z0 + h.d).contains(&c.0[2])).count();
                assert_eq!(inside, 9, "{h:?}");
            }
            assert!(all.iter().any(|c| c.1 .0 == crate::blocks::ARETSUCHI) && all.iter().any(|c| c.1 .0 == crate::blocks::DORO_KATAME));
            assert!(all.iter().filter(|c| c.1 .0 == GRAVEL).count() > 200);
        }
    }

    /// G93 : l'assemblage des ruines des pistes de la generation 4 : les 84 gabarits dans leurs sept reservoirs, la
    /// tour de depart, toutes les sortes de pieces (mais jamais la chambre haute ni le bout de chemin, que rien n'appelle), les chambres
    /// dans la boite de leur grande salle, la profondeur 7 et la portee 80 ; le gravier a fouiller plafonne.
    #[test]
    fn the_trail_ruins_are_minecraft_s() {
        assert_eq!(TEMPLATES.len(), 84);
        assert_eq!(POOLS.map(|p| p.len()), [5, 5, 25, 7, 15, 20, 7]);
        let mut kinds = std::collections::HashSet::new();
        let mut rooms = 0;
        for s in 0..120u64 {
            let mut rng = Rng::new(s);
            let parts = assemble(&mut rng, [0, 0], &|_, _| 100);
            assert_eq!(parts[0].tpl().kind, K_TOWER);
            assert_eq!(parts[0].origin[1], 85);
            assert_eq!(parts, assemble(&mut Rng::new(s), [0, 0], &|_, _| 100));
            let (lo, hi) = parts[0].bb();
            let mid = [(lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2];
            for (i, a) in parts.iter().enumerate() {
                kinds.insert(a.tpl().kind);
                assert!(a.depth <= SIZE);
                let (alo, ahi) = a.bb();
                assert!(alo[0] >= mid[0] - REACH && ahi[0] <= mid[0] + REACH && alo[2] >= mid[1] - REACH && ahi[2] <= mid[1] + REACH);
                for b in &parts[i + 1..] {
                    let (blo, bhi) = b.bb();
                    if overlaps((alo, ahi), (blo, bhi)) {
                        assert!(a.tpl().kind == K_GROUP_HALL && inside(blo, alo, ahi) && inside(bhi, alo, ahi), "{a:?} {b:?}");
                        rooms += 1;
                    }
                }
            }
        }
        for k in [K_TOP, K_HALL, K_LARGE_HALL, K_ROOM, K_PLATFORM, K_STABLE, K_GROUP_HALL, K_LARGE_ROOM, K_ONE_ROOM, K_GROUP_FULL, K_GROUP_LOWER, K_GROUP_ROOM, K_LONG_END, K_SECTION, K_SPACER, K_DECOR] {
            assert!(kinds.contains(&k), "sorte {k}");
        }
        // La chambre haute et le bout de chemin : leur seul connecteur est celui qui les accrocherait, et rien ne le
        // cherche (comme dans Minecraft).
        assert!(!kinds.contains(&K_GROUP_UPPER) && !kinds.contains(&K_ROAD_END));
        assert!(rooms > 0);
        for id in 0..84u16 {
            let t = &TEMPLATES[id as usize];
            let f = finds(id, 77);
            assert!(f.len() <= if t.proc == 0 { 9 } else { 2 });
            assert_eq!(f.values().filter(|m| hk::table(**m) == hk::TRAIL_RARE).count() > 0, t.proc == 0 && f.len() > 6);
            for c in t.conns {
                assert!(draw(t, c.at[0], c.at[1], c.at[2], 77, 1).is_some());
            }
        }
        assert_eq!(finds(0, 77).len(), 9);
    }
}
