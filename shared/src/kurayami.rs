//! La Cité de Kurayami (E7c : la cité ancienne, `ancient_city`, de Minecraft 26.3) :
//! - une capitale oubliée au fond du gouffre de Kurayami, son plancher a la cote 37 (Y −27 dans Minecraft), sous une
//!   voute creusee dans la roche ; seulement la ou la case de depart est du gouffre (le `deep_dark`) ;
//! - au milieu, sur une estrade, le grand Ōmon : un torii colossal d'ardoise scellee (le cadre de
//!   `reinforced_deepslate`), sa traverse ornee d'un masque d'oni sculpte, la sasayaki-goke sous son arche, des
//!   sakebi-goke qui appellent Kuraoni et une haha-goke ;
//! - deux avenues de pierre polie qui se croisent sous l'arche ; seize parcelles autour : maisons d'ardoise a toits
//!   de carreaux en gradins (feux d'onibi a la porte, coffre une fois sur deux), tours de guet crenelees, himuro
//!   (glacieres de glace tassee et leur coffre), maisons en ruine, jardins de sasayaki-goke ; la mousse gagne le sol
//!   par plaques, des mimi-goke et des sakebi-goke y ecoutent ; des bougies eteintes partout ;
//! - l'ardoise scellee : 55 a casser, 1 200 aux explosions, aucun poussoir ne la bouge, elle ne rend rien.
use crate::blocks::*;
use crate::util::{hash, noise2};

/// L'ardoise scellee (reinforced_deepslate), apres le daiza.
pub const FUIN: B = crate::jingu::END;
/// Fin (exclue).
pub const END: B = FUIN + 1;

/// Le cote de la cite (de 0 a 79) et la hauteur de sa voute au-dessus du plancher.
pub const SIZE: i32 = 80;
pub const HEIGHT: i32 = 25;
/// La cote du plancher (Y −27 dans Minecraft).
pub const FLOOR: i32 = 37;

/// Les tables de butin : les coffres de la cite, ceux des himuro.
pub const LOOT_CITY: u8 = 13;
pub const LOOT_ICEBOX: u8 = 14;

/// Ce qui occupe une parcelle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lot {
    House,
    Tower,
    Icebox,
    Ruin,
    Garden,
}

/// La parcelle (`i`, `j`) (de 0 a 4 ; la ligne et la colonne du milieu sont les avenues) : son ouvrage, et s'il
/// garde un coffre.
pub fn lot(i: i32, j: i32, seed: u32) -> Option<(Lot, bool)> {
    if i == 2 || j == 2 || !(0..5).contains(&i) || !(0..5).contains(&j) {
        return None;
    }
    let r = hash(i, 71, j, seed);
    let kind = [Lot::House, Lot::House, Lot::Tower, Lot::Icebox, Lot::Ruin, Lot::Garden][(r % 6) as usize];
    let chest = match kind {
        Lot::House => (r >> 8) % 2 == 0,
        Lot::Ruin => (r >> 8) % 3 == 0,
        Lot::Icebox => true,
        _ => false,
    };
    Some((kind, chest))
}

/// Le cote de la parcelle qui regarde l'avenue : (axe x ?, cote haut ?).
fn door_side(i: i32, j: i32) -> (bool, bool) {
    match (i, j) {
        (_, 1) => (false, true),
        (_, 3) => (false, false),
        (1, _) => (true, true),
        (3, _) => (true, false),
        (_, 0) => (false, true),
        _ => (false, false),
    }
}

/// La hauteur de la voute au-dessus du plancher en (x, z) : haute au milieu, plus basse vers les bords, qui
/// retombent en pente douce.
pub fn vault(x: i32, z: i32) -> i32 {
    let d = ((x as f32 - 39.5).powi(2) + (z as f32 - 39.5).powi(2)).sqrt();
    let edge = x.min(z).min(SIZE - 1 - x).min(SIZE - 1 - z);
    ((25.5 - d * 0.12) as i32).max(18).min(4 + edge * 5).min(HEIGHT)
}

type Cell = Option<(B, u8)>;

/// Une case de la cite : coordonnees de 0 a 79, y de 0 (le plancher) a 25 ; au-dela de la voute, la roche reste.
pub fn cell(x: i32, y: i32, z: i32, seed: u32) -> Cell {
    use crate::ishi::{block, ARDOISE_BRIQUES, ARDOISE_BRIQUES_FENDUES, ARDOISE_CARREAUX, ARDOISE_CARREAUX_FENDUS, ARDOISE_MURAILLE, ARDOISE_POLIE};
    use crate::sasayaki::{GOKE, MIMI, SAKEBI, SUMMON};
    if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) || !(0..=HEIGHT).contains(&y) || y > vault(x, z) {
        return None;
    }
    let r = hash(x, y, z, seed);
    if let Some(c) = gate(x, y, z, r) {
        return Some(c);
    }
    let (i, j, u, v) = (x / 16, z / 16, x % 16, z % 16);
    let tiles = Some((block(if r % 5 == 0 { ARDOISE_CARREAUX_FENDUS } else { ARDOISE_CARREAUX }), 0));
    let moss = noise2(x as f64 * 0.13, z as f64 * 0.13, seed) > 0.3;
    // Les avenues, leurs bougies.
    if i == 2 || j == 2 {
        let off = if i == 2 { (x - 39).abs().min((x - 40).abs()) } else { (z - 39).abs().min((z - 40).abs()) };
        let along = if i == 2 { z } else { x };
        return match y {
            0 if off <= 2 => Some((block(ARDOISE_POLIE), 0)),
            0 if moss => Some((GOKE, 0)),
            0 => tiles,
            1 if off == 4 && along % 6 == 0 => Some((ROSOKU, (r % 4) as u8)),
            _ => Some((AIR, 0)),
        };
    }
    let (kind, chest) = lot(i, j, seed).unwrap();
    let (on_x, high) = door_side(i, j);
    // Le cote porte, son milieu.
    let door_at = |lo: i32, hi: i32| {
        let wall = if high { hi } else { lo };
        let (across, along) = if on_x { (u, v) } else { (v, u) };
        across == wall && (7..=8).contains(&along)
    };
    let bricks = Some((block(if r % 4 == 0 { ARDOISE_BRIQUES_FENDUES } else { ARDOISE_BRIQUES }), 0));
    let ground = |c: Cell| if y == 0 { if moss { Some((GOKE, 0)) } else { tiles } } else { c };
    match kind {
        Lot::House | Lot::Ruin => {
            let inside = (3..=12).contains(&u) && (3..=12).contains(&v);
            let edge = u == 3 || u == 12 || v == 3 || v == 12;
            let ruin = kind == Lot::Ruin;
            let wall_h = if ruin { 1 + (hash(u, 3, v, seed) % 5) as i32 } else { 5 };
            // Les feux d'onibi de part et d'autre de la porte, dehors.
            let (out_a, out_b) = (if high { 14 } else { 1 }, [5, 10]);
            let (ua, va) = if on_x { (u, v) } else { (v, u) };
            if !ruin && ua == out_a && out_b.contains(&va) {
                return match y {
                    0 => Some((SOUL_SAND, 0)),
                    1 => Some((ONIBI, 0)),
                    _ => Some((AIR, 0)),
                };
            }
            if inside && y == 0 {
                return Some((if ruin { block(ARDOISE_MURAILLE) } else { crate::dyes::wool(crate::dyes::GRAY) }, 0));
            }
            if edge && y >= 1 && y <= wall_h {
                return if door_at(3, 12) && y <= 3 { Some((AIR, 0)) } else { bricks };
            }
            if !ruin && y >= 6 {
                let inset = y - 6;
                let roof = (2 + inset..=13 - inset).contains(&u) && (2 + inset..=13 - inset).contains(&v);
                return if roof && inset <= 3 { tiles } else { Some((AIR, 0)) };
            }
            if inside && y == 1 {
                let (cu, cv) = if high { (4, 4) } else { (11, 11) };
                if chest && (u, v) == (cu, cv) {
                    return Some((CHEST, LOOT_CITY));
                }
                if (u, v) == (15 - cu, cv) || (u, v) == (cu, 15 - cv) {
                    return Some((ROSOKU, (r % 4) as u8));
                }
                if ruin && r % 6 == 0 {
                    return Some((block(ARDOISE_MURAILLE), 0));
                }
            }
            ground(Some((AIR, 0)))
        }
        Lot::Tower => {
            let inside = (5..=10).contains(&u) && (5..=10).contains(&v);
            let edge = u == 5 || u == 10 || v == 5 || v == 10;
            if inside && edge {
                return match y {
                    1..=3 if door_at(5, 10) => Some((AIR, 0)),
                    1..=16 if y % 5 == 0 => Some((block(crate::ishi::ARDOISE_SCULPTEE), 0)),
                    1..=16 => bricks,
                    17 if (u + v) % 2 == 0 => bricks,
                    _ => Some((AIR, 0)),
                };
            }
            if inside && y == 16 {
                return Some((block(ARDOISE_POLIE), 0));
            }
            if inside && y == 17 && (u, v) == (7, 7) {
                return Some((MIMI, 0));
            }
            ground(Some((AIR, 0)))
        }
        Lot::Icebox => {
            let shell = (4..=11).contains(&u) && (4..=11).contains(&v) && y <= 6;
            if !shell {
                return ground(Some((AIR, 0)));
            }
            let ring = |a: i32, b: i32| (u == a || u == b || v == a || v == b) && (a..=b).contains(&u) && (a..=b).contains(&v);
            if door_at(4, 11) && (1..=3).contains(&y) || (door_at(5, 10) && (1..=3).contains(&y)) {
                return Some((AIR, 0));
            }
            if y == 0 || y == 6 || ring(4, 11) {
                return tiles;
            }
            if y == 5 || ring(5, 10) {
                return Some((crate::kori::ASSHUKU, 0));
            }
            if (u, v, y) == (7, 7, 1) && chest {
                return Some((CHEST, LOOT_ICEBOX));
            }
            Some((AIR, 0))
        }
        Lot::Garden => {
            let bed = (2..=13).contains(&u) && (2..=13).contains(&v);
            match y {
                0 if bed => Some((GOKE, 0)),
                0 if (u, v) == (10, 10) => Some((crate::sasayaki::HAHA, 0)),
                1 if (u, v) == (7, 7) => Some((SAKEBI, SUMMON)),
                1 if bed && r % 23 == 0 => Some((MIMI, 0)),
                1 if (u, v) == (2, 2) || (u, v) == (13, 13) => Some((ROSOKU, 3)),
                _ => ground(Some((AIR, 0))),
            }
        }
    }
    .or(Some((AIR, 0)))
}

/// Le grand Ōmon et son estrade, sur l'avenue d'est en ouest (x de 20 a 59, z de 32 a 47), ou rien.
fn gate(x: i32, y: i32, z: i32, r: u32) -> Option<(B, u8)> {
    use crate::ishi::{block, ARDOISE_CARREAUX, ARDOISE_POLIE, ARDOISE_SCULPTEE};
    use crate::sasayaki::{GOKE, HAHA, MIMI, SAKEBI, SUMMON};
    if !(20..=59).contains(&x) || !(32..=47).contains(&z) {
        return None;
    }
    let polished = (block(ARDOISE_POLIE), 0);
    let frame = (38..=41).contains(&z);
    let pillar = (27..=31).contains(&x) || (48..=52).contains(&x);
    let opening = (32..=47).contains(&x);
    Some(match y {
        0 => polished,
        1 if (22..=57).contains(&x) => (block(ARDOISE_CARREAUX), 0),
        2 if frame && opening => (GOKE, 0),
        2 if (x, z) == (39, 36) => (HAHA, 0),
        2 if (24..=55).contains(&x) && (34..=45).contains(&z) => polished,
        2 if (z == 33 || z == 46) && (x - 25) % 5 == 0 && (25..=55).contains(&x) => (crate::blocks::ROSOKU, (r % 4) as u8),
        3..=19 if frame && pillar => (FUIN, 0),
        14..=15 if frame && (37..=42).contains(&x) => (block(ARDOISE_SCULPTEE), 0),
        14..=15 if frame && (27..=52).contains(&x) => (FUIN, 0),
        19 if frame && (25..=54).contains(&x) => (FUIN, 0),
        20..=21 if frame && (23..=56).contains(&x) => (FUIN, 0),
        22..=23 if frame && ((23..=24).contains(&x) || (55..=56).contains(&x)) => (FUIN, 0),
        3 if frame && [34, 45].contains(&x) && z == 39 => (SAKEBI, SUMMON),
        3 if (z == 35 || z == 44) && (x == 33 || x == 46) => (MIMI, 0),
        _ => (AIR, 0),
    })
}

/// La cite se bati-t-elle ici ? La case de depart, a la cote du plancher, est du gouffre de Kurayami, et la roche
/// couvre largement la voute tout autour.
pub fn land(seed: crate::gen::Seed, x: i32, z: i32) -> bool {
    let h = crate::chikei::top_at(seed.n, x, z);
    crate::gen::cavern_at(seed, x, FLOOR, z, h) == crate::gen::Cavern::Kurayami
        && (-40..=40).step_by(40).all(|a| (-40..=40).step_by(40).all(|b| crate::chikei::top_at(seed.n, x + a, z + b) > FLOOR + HEIGHT + 12))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E7c : l'Ōmon d'ardoise scellee au milieu, ses deux piliers et sa traverse ; les avenues sous l'arche ; seize
    /// parcelles, des coffres ; des sakebi-goke qui appellent Kuraoni ; la voute plus basse aux bords.
    #[test]
    fn the_city_of_kurayami() {
        let seed = 77;
        let at = |x, y, z| cell(x, y, z, seed).map(|c| c.0);
        assert_eq!(at(29, 10, 39), Some(FUIN), "un pilier");
        assert_eq!(at(50, 10, 39), Some(FUIN), "l'autre");
        assert_eq!(at(40, 20, 40), Some(FUIN), "la traverse");
        assert_eq!(at(40, 8, 39), Some(AIR), "l'arche");
        assert_eq!(at(39, 1, 10), Some(AIR), "l'avenue");
        let mut summon = 0;
        let mut chests = 0;
        for x in 0..SIZE {
            for z in 0..SIZE {
                for y in 0..=HEIGHT {
                    match cell(x, y, z, seed) {
                        Some((crate::sasayaki::SAKEBI, m)) if m & crate::sasayaki::SUMMON != 0 => summon += 1,
                        Some((CHEST, _)) => chests += 1,
                        _ => {}
                    }
                }
            }
        }
        assert!(summon >= 2 && chests >= 2, "{summon} sakebi-goke, {chests} coffres");
        assert!(vault(0, 40) < vault(40, 40) && vault(40, 40) == HEIGHT);
        assert_eq!(cell(40, HEIGHT, 0, seed), None, "la roche aux bords");
        let lots: Vec<_> = (0..5).flat_map(|i| (0..5).map(move |j| (i, j))).filter_map(|(i, j)| lot(i, j, seed)).collect();
        assert_eq!(lots.len(), 16);
    }
}
