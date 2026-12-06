//! Les torii engloutis (les ruines sous-marines de Minecraft, ocean_ruin_cold et ocean_ruin_warm) : ce qui reste,
//! au fond de la mer, des sanctuaires que les flots ont pris. Dans les mers froides et tempérées, des pierres
//! d'ishigaki (moussues, fendues) ; dans les mers chaudes et tièdes, du sagan. Trois fois sur dix, un grand
//! sanctuaire (le haiden sur son estrade, son torii, ses tōrō), entouré neuf fois sur dix de quatre à huit petites
//! ruines ; sinon une petite ruine seule. Coffres aux tables de Minecraft (underwater_ruin_small et _big, la carte au
//! trésor), gravier ou sable à fouiller, funayurei.
use crate::blocks::{B, CHEST, GRAVEL, SAND};
use crate::hakkutsu::{self as hk, HORI_JARI, HORI_SUNA};
use crate::ishi::{self, block};
use crate::items::{self, Slot};
use crate::nanpa::{pool_with, Entry, TREASURE_MAP};
use crate::util::{hash, Rng};

/// Les tables de butin : la petite ruine, le grand sanctuaire.
pub const LOOT_SMALL: u8 = 21;
pub const LOOT_BIG: u8 = 22;

/// La boîte d'une petite ruine et celle du grand sanctuaire (coordonnées de la pièce, le plancher en y = 0).
pub const SMALL_LO: [i32; 3] = [0, -1, 0];
pub const SMALL_HI: [i32; 3] = [8, 6, 8];
pub const BIG_LO: [i32; 3] = [0, -1, 0];
pub const BIG_HI: [i32; 3] = [15, 9, 15];

/// La parure d'une ruine (la profondeur de sa pièce) : `WARM` pour le sagan des mers chaudes.
pub const WARM: u8 = 1;

/// Les mers des torii engloutis : froides (ishigaki) ou chaudes (sagan) ; rien hors de la mer.
pub fn warm_of(p: crate::pays::Pays) -> Option<bool> {
    use crate::pays::Pays::*;
    match p {
        Ocean | DeepOcean | ColdOcean | DeepColdOcean | FrozenOcean | DeepFrozenOcean => Some(false),
        WarmOcean | LukewarmOcean | DeepLukewarmOcean => Some(true),
        _ => None,
    }
}

/// La pierre d'une case, usée au hasard : l'ishigaki, moussu ou fendu (le processeur des ruines froides), ou le sagan,
/// taillé ou lisse.
fn stone(warm: bool, r: u32) -> B {
    if warm {
        return match r % 10 {
            0..=1 => block(ishi::SAGAN_TAILLE),
            2 => block(ishi::SAGAN_LISSE),
            _ => block(ishi::SAGAN),
        };
    }
    match r % 10 {
        0..=2 => block(ishi::ISHIGAKI_MOUSSU),
        3..=4 => block(ishi::ISHIGAKI_FENDU),
        _ => block(ishi::ISHIGAKI),
    }
}

/// La pierre sculptée (le masque du torii, le chapeau du tōrō).
fn carved(warm: bool) -> B {
    block(if warm { ishi::SAGAN_SCULPTE } else { ishi::ISHIGAKI_SCULPTE })
}

/// Le sol meuble d'une ruine (gravier au froid, sable au chaud), à fouiller une fois sur trois (archéologie des
/// ruines sous-marines).
fn loose(warm: bool, r: u32) -> (B, u8) {
    match (warm, r % 3 == 0) {
        (false, true) => (HORI_JARI, hk::meta(hk::RUIN_COLD)),
        (true, true) => (HORI_SUNA, hk::meta(hk::RUIN_WARM)),
        (false, false) => (GRAVEL, 0),
        (true, false) => (SAND, 0),
    }
}

/// Un tōrō (la lanterne de pierre) : socle, fût, chapeau sculpté et sa lumière de Ryūgū.
fn toro(dy: i32, warm: bool) -> Option<(B, u8)> {
    let wall = ishi::id(if warm { ishi::SAGAN } else { ishi::ISHIGAKI }, ishi::WALL).unwrap_or(block(ishi::ISHIGAKI));
    match dy {
        1 => Some((stone(warm, 5), 0)),
        2 => Some((wall, 0)),
        3 => Some((crate::ryugu::TORO, 0)),
        4 => Some((carved(warm), 0)),
        _ => None,
    }
}

/// Une case d'une petite ruine, de forme tirée de `seed` (`warm` : de sagan) ; `None` laisse le fond tel quel.
/// L'intégrité de 0,8 : un bloc sur cinq manque.
pub fn small(x: i32, y: i32, z: i32, warm: bool, seed: u32) -> Option<(B, u8)> {
    let (w, d) = (5 + (seed % 4) as i32, 5 + ((seed >> 2) % 4) as i32);
    if !(0..w).contains(&x) || !(0..d).contains(&z) || y < 0 {
        return None;
    }
    let r = hash(x, y, z, seed);
    let shape = (seed >> 4) % 4;
    let chest = (seed >> 8) % 3 != 0;
    let missing = r % 5 == 0;
    let edge = x == 0 || z == 0 || x == w - 1 || z == d - 1;
    let cell = |b: B| if missing { None } else { Some((b, 0)) };
    if y == 0 {
        if !edge && r % 4 == 1 {
            return Some(loose(warm, r >> 4));
        }
        return cell(stone(warm, r >> 3));
    }
    if chest && (x, y, z) == (1, 1, 1) {
        return Some((CHEST, LOOT_SMALL));
    }
    match shape {
        // Un petit torii au milieu du cote ouvert : deux piliers, la traverse et le kasagi sculpte.
        0 if z == d / 2 && (x == 1 || x == w - 2) && y <= 3 => return cell(stone(warm, r >> 3)),
        0 if z == d / 2 && y == 4 && (0..w).contains(&x) => return cell(if x == 0 || x == w - 1 { stone(warm, r) } else { carved(warm) }),
        // Un tōrō au milieu.
        1 if (x, z) == (w / 2, d / 2) => return toro(y, warm),
        // Deux piliers debout et un bout de toit qui tient encore.
        2 if (x == 1 || x == w - 2) && z == d - 2 && y <= 4 => return cell(stone(warm, r >> 3)),
        2 if y == 5 && z >= d - 3 && (1..w - 1).contains(&x) && r % 3 != 0 => return cell(stone(warm, r >> 3)),
        // L'autel : une estrade au fond.
        3 if y == 1 && z >= d - 3 && (1..w - 1).contains(&x) => return cell(carved(warm)),
        _ => {}
    }
    // Les murs, d'autant plus bas qu'ils sont uses ; une breche par cote.
    if edge {
        let h = (hash(x, 0, z, seed ^ 0x55) % 4) as i32;
        let gap = (x == w / 2 && (z == 0 || z == d - 1)) || (z == d / 2 && (x == 0 || x == w - 1) && shape != 0);
        if y <= h && !gap {
            return cell(stone(warm, r >> 3));
        }
    }
    None
}

/// Une case du grand sanctuaire englouti (16 sur 16) : l'estrade, le haiden et ses piliers, des bouts de toit, le torii
/// devant, deux tōrō, un ou deux coffres. L'intégrité de 0,9 : un bloc sur dix manque.
pub fn big(x: i32, y: i32, z: i32, warm: bool, seed: u32) -> Option<(B, u8)> {
    if !(0..16).contains(&x) || !(0..16).contains(&z) || y < 0 {
        return None;
    }
    let r = hash(x, y, z, seed);
    let missing = r % 10 == 0;
    let cell = |b: B| if missing { None } else { Some((b, 0)) };
    if y == 0 {
        return cell(stone(warm, r >> 3));
    }
    // L'estrade du haiden.
    let dais = (2..=13).contains(&x) && (5..=14).contains(&z);
    if y == 1 && dais {
        if (4..=11).contains(&x) && (7..=12).contains(&z) && r % 5 == 1 {
            return Some(loose(warm, r >> 4));
        }
        return cell(stone(warm, r >> 3));
    }
    // Les coffres, sur l'estrade, au fond du haiden.
    if y == 2 && z == 12 && (x == 7 || (x == 8 && seed % 2 == 0)) {
        return Some((CHEST, LOOT_BIG));
    }
    // Les piliers du haiden, plus ou moins hauts.
    let pillar = matches!(x, 3 | 12) && matches!(z, 6 | 10 | 14) || matches!(x, 7 | 8) && z == 14;
    if pillar && y >= 2 {
        let h = 4 + (hash(x, 0, z, seed) % 4) as i32;
        return if y <= h { cell(stone(warm, r >> 3)) } else { None };
    }
    // Le mur du fond, a mi-hauteur.
    if z == 14 && (3..=12).contains(&x) && y >= 2 && y <= 2 + (hash(x, 1, z, seed) % 3) as i32 {
        return cell(stone(warm, r >> 3));
    }
    // Des bouts du toit, au-dessus des piliers.
    if y == 8 && (2..=13).contains(&x) && (5..=15).contains(&z) && hash(x / 3, 2, z / 3, seed) % 3 == 0 {
        return cell(if (x + z) % 4 == 0 { carved(warm) } else { stone(warm, r >> 3) });
    }
    // Le torii devant l'estrade : deux piliers, la traverse (nuki) et le kasagi, l'un des piliers casse.
    if z == 2 {
        let broken = 2 + (seed >> 3) % 3;
        match (x, y) {
            (5, 1..=5) => return cell(stone(warm, r >> 3)),
            (10, _) if y as u32 <= broken => return cell(stone(warm, r >> 3)),
            (5..=10, 4) => return cell(stone(warm, r >> 3)),
            (4..=11, 6) if x < 9 || broken >= 4 => return cell(carved(warm)),
            _ => {}
        }
    }
    // Deux tōrō de part et d'autre de l'allee.
    if (x == 2 || x == 13) && z == 3 {
        return toro(y, warm);
    }
    None
}

/// Les places des petites ruines autour du grand sanctuaire (OceanRuinPieces.allPositions et addClusterRuins) : les
/// huit cases voisines d'une grille de 16, decalees au hasard, dont on en garde de quatre a huit.
pub fn cluster(rng: &mut Rng) -> Vec<[i32; 2]> {
    let mut all: Vec<[i32; 2]> = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).filter(|p| *p != (0, 0)).map(|(i, j)| [i * 20 + rng.range(-3, 4), j * 20 + rng.range(-3, 4)]).collect();
    let n = rng.range(4, 9) as usize;
    let mut out = Vec::new();
    while out.len() < n && !all.is_empty() {
        let k = rng.range(0, all.len() as i32) as usize;
        out.push(all.swap_remove(k));
    }
    out
}

/// Le butin des ruines (underwater_ruin_small, underwater_ruin_big) ; rien pour une autre table.
pub fn loot(table: u8, rng: &mut Rng) -> Option<Vec<Slot>> {
    let mut slots: Vec<Slot> = vec![None; 27];
    let s = &mut slots;
    let rod = items::FISHING_ROD;
    let common: [Entry; 4] = match table {
        LOOT_SMALL => [(items::COAL, 1, 4, 10), (items::tool_id(items::AXE, 1), 1, 1, 2), (items::ROTTEN, 1, 1, 5), (items::WHEAT_ITEM, 2, 3, 10)],
        LOOT_BIG => [(items::COAL, 1, 4, 10), (items::GOLD_NUGGET, 1, 3, 10), (items::WHEAT_ITEM, 2, 3, 10), (0, 0, 0, 0)],
        _ => return None,
    };
    let n = rng.range(2, 9);
    let mut first: Vec<Entry> = common.iter().copied().filter(|e| e.3 > 0).collect();
    first.push((items::KOBAN, 1, 1, 1));
    pool_with(s, rng, n, &first, &[]);
    let mut second: Vec<Entry> = vec![(items::armor_id(1, 0), 1, 1, 1), (items::armor_id(0, 3), 1, 1, 1), (rod, 1, 1, 5), (TREASURE_MAP.0, TREASURE_MAP.1, TREASURE_MAP.2, 10)];
    if table == LOOT_BIG {
        second.push((items::KIN_RINGO, 1, 1, 1));
        second.push((items::MAKIMONO, 1, 1, 5));
    }
    pool_with(s, rng, 1, &second, &[rod, items::MAKIMONO]);
    crate::nanpa::omugai_yoroi(s, rng);
    Some(slots)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E7f : les petites ruines et le grand sanctuaire (pierres usees, sol a fouiller, coffres), la grappe, les tables.
    #[test]
    fn the_sunken_shrines() {
        let count = |f: &dyn Fn(i32, i32, i32) -> Option<(B, u8)>, hi: [i32; 3], want: &dyn Fn(B) -> bool| (0..=hi[0]).flat_map(|x| (0..=hi[1]).flat_map(move |y| (0..=hi[2]).map(move |z| (x, y, z)))).filter(|&(x, y, z)| f(x, y, z).is_some_and(|c| want(c.0))).count();
        let cold = |x, y, z| big(x, y, z, false, 4);
        let warm = |x, y, z| big(x, y, z, true, 4);
        assert_eq!(count(&cold, BIG_HI, &|b| b == CHEST), 2);
        assert!(count(&cold, BIG_HI, &|b| b == block(ishi::ISHIGAKI_MOUSSU)) > 10);
        assert!(count(&warm, BIG_HI, &|b| b == block(ishi::SAGAN)) > 40);
        assert_eq!(count(&warm, BIG_HI, &|b| b == block(ishi::ISHIGAKI)), 0);
        assert!(count(&cold, BIG_HI, &|b| b == HORI_JARI) >= 1);
        assert_eq!(count(&cold, BIG_HI, &|b| b == crate::ryugu::TORO), 2);
        // Les seize petites ruines : de 5 a 8 de cote, deux sur trois ont un coffre.
        let chests: usize = (0..48u32).map(|s| count(&|x, y, z| small(x, y, z, s % 2 == 1, s.wrapping_mul(2_654_435_761)), SMALL_HI, &|b| b == CHEST)).sum();
        assert!((24..=40).contains(&chests), "{chests}");
        for s in 0..16 {
            assert!(count(&|x, y, z| small(x, y, z, false, s), SMALL_HI, &|_| true) > 15);
        }
        // La grappe : de quatre a huit places, sur les huit voisines.
        let mut rng = Rng::new(9);
        for _ in 0..20 {
            let c = cluster(&mut rng);
            assert!((4..=8).contains(&c.len()));
            assert!(c.iter().all(|p| p[0].abs() >= 17 || p[1].abs() >= 17));
        }
        // Les tables : la carte au tresor revient souvent.
        let maps = (0..200).filter(|_| loot(LOOT_SMALL, &mut rng).unwrap().iter().flatten().any(|s| s.art == crate::ezu::TREASURE)).count();
        assert!((40..=120).contains(&maps), "{maps}");
        assert!((0..200).any(|_| loot(LOOT_BIG, &mut rng).unwrap().iter().flatten().any(|s| s.id == items::MAKIMONO && !s.ench.is_empty())));
        assert!(loot(LOOT_SMALL - 1, &mut rng).is_none());
    }
}
