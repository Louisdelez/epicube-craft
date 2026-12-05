//! Les types de monde (les world presets de Minecraft 26.3, en nos propres mots), choisis a la creation et gardes
//! dans les quatre bits du haut de la version de generation (`Seed::kind`) :
//! - le monde ordinaire ;
//! - le grand archipel (large_biomes) : les bruits du climat quatre fois plus lents, des pays quatre fois plus grands ;
//! - le monde des kami (amplified) : le relief positif double, les pics deux fois plus dentelés ;
//! - le monde tatami (flat) et ses neuf prereglages : des couches, un seul pays ; le vide celeste n'a qu'une
//!   plate-forme de pierre sous le point d'apparition.
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::pays::Pays;

pub const ORDINAIRE: u8 = 0;
pub const ARCHIPEL: u8 = 1;
pub const KAMI: u8 = 2;
/// Les mondes tatami : de 3 a 11.
pub const TATAMI: u8 = 3;
pub const COUNT: u8 = 12;

/// Un prereglage du monde tatami : son nom, ses couches (du bas vers le haut) et son pays.
pub struct Flat {
    pub name: &'static str,
    pub layers: &'static [(B, u16)],
    pub pays: Pays,
}

/// Le sagan (gres) n'a pas de numero constant : on le marque, et on le resout en posant.
const SAGAN: B = B::MAX;

const PRESETS: [Flat; 9] = [
    Flat { name: "Tatami classique", layers: &[(BEDROCK, 1), (DIRT, 2), (GRASS, 1)], pays: Pays::Plains },
    Flat { name: "Rêve du mineur", layers: &[(BEDROCK, 1), (STONE, 230), (DIRT, 5), (GRASS, 1)], pays: Pays::WindsweptHills },
    Flat { name: "Monde des eaux", layers: &[(BEDROCK, 1), (SLATE, 64), (STONE, 5), (DIRT, 5), (SAND, 5), (WATER, 90)], pays: Pays::DeepOcean },
    Flat { name: "Tatami de la surface", layers: &[(BEDROCK, 1), (STONE, 59), (DIRT, 3), (GRASS, 1)], pays: Pays::Plains },
    Flat { name: "Royaume de neige", layers: &[(BEDROCK, 1), (STONE, 59), (DIRT, 3), (GRASS, 1), (SNOW_LAYER, 1)], pays: Pays::SnowyPlains },
    Flat { name: "Puits sans fond", layers: &[(COBBLE, 2), (DIRT, 3), (GRASS, 1)], pays: Pays::Plains },
    Flat { name: "Dunes", layers: &[(BEDROCK, 1), (STONE, 3), (SAGAN, 52), (SAND, 8)], pays: Pays::Desert },
    Flat { name: "Prêt pour les shikake", layers: &[(BEDROCK, 1), (STONE, 3), (SAGAN, 116)], pays: Pays::Desert },
    Flat { name: "Vide céleste", layers: &[], pays: Pays::Plains },
];

/// Le prereglage tatami de ce type de monde, s'il en est un.
pub fn flat(kind: u8) -> Option<&'static Flat> {
    kind.checked_sub(TATAMI).and_then(|k| PRESETS.get(k as usize))
}

/// Le vide celeste (the_void) ?
pub fn void(kind: u8) -> bool {
    kind == TATAMI + 8
}

/// Le nom d'un type de monde.
pub fn name(kind: u8) -> &'static str {
    match kind {
        ARCHIPEL => "Grand archipel",
        KAMI => "Monde des kami",
        k => flat(k).map_or("Ordinaire", |f| f.name),
    }
}

/// Le dessus d'un monde tatami : la hauteur du plus haut bloc plein (0 pour le vide).
pub fn flat_top(f: &Flat) -> i32 {
    let n: i32 = f.layers.iter().map(|l| l.1 as i32).sum();
    let snow = f.layers.last().is_some_and(|l| l.0 == SNOW_LAYER) as i32;
    (n - 1 - snow).max(0)
}

/// Un chunk du monde tatami : ses couches ; au vide celeste, la plate-forme de 33 sur 33 sous l'apparition.
pub fn flat_chunk(kind: u8, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    let Some(f) = flat(kind) else { return c };
    let mut y = 0usize;
    for &(b, n) in f.layers {
        let b = if b == SAGAN { crate::ishi::block(crate::ishi::SAGAN) } else { b };
        for _ in 0..n {
            if y >= H {
                break;
            }
            for z in 0..16 {
                for x in 0..16 {
                    c.set(x, y, z, b);
                }
            }
            y += 1;
        }
    }
    if void(kind) {
        for z in 0..16 {
            for x in 0..16 {
                let (wx, wz) = (cx * 16 + x as i32, cz * 16 + z as i32);
                if (wx - 8).abs() <= 16 && (wz - 8).abs() <= 16 {
                    c.set(x, VOID_FLOOR as usize, z, if (wx, wz) == (8, 8) { COBBLE } else { STONE });
                }
            }
        }
    }
    c
}

/// La hauteur de la plate-forme du vide celeste (3 dans Minecraft, decale de 64).
pub const VOID_FLOOR: i32 = 67;

/// Le sol ou l'on apparait dans un monde tatami.
pub fn flat_spawn(kind: u8) -> Option<i32> {
    let f = flat(kind)?;
    Some(if void(kind) { VOID_FLOOR } else { flat_top(f) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E10 : les neuf prereglages, leurs couches, leur dessus, la plate-forme du vide.
    #[test]
    fn the_flat_presets() {
        assert_eq!((0..COUNT).filter(|k| flat(*k).is_some()).count(), 9);
        let classic = flat_chunk(TATAMI, 0, 0);
        assert_eq!((classic.get(0, 0, 0), classic.get(3, 1, 3), classic.get(3, 3, 3), classic.get(3, 4, 3)), (BEDROCK, DIRT, GRASS, AIR));
        assert_eq!(flat_spawn(TATAMI), Some(3));
        assert_eq!(flat_spawn(TATAMI + 4), Some(63), "la neige ne compte pas");
        let water = flat_chunk(TATAMI + 2, 5, 5);
        assert_eq!(water.get(0, 169, 0), WATER);
        let void = flat_chunk(TATAMI + 8, 0, 0);
        assert_eq!((void.get(8, VOID_FLOOR as usize, 8), void.get(0, VOID_FLOOR as usize, 15)), (COBBLE, STONE));
        assert_eq!(flat_chunk(TATAMI + 8, 3, 0).b.iter().filter(|b| **b != AIR).count(), 0);
        assert_eq!(name(ARCHIPEL), "Grand archipel");
    }

    /// E10 : le grand archipel a des pays quatre fois plus grands ; le monde des kami, des montagnes plus hautes.
    #[test]
    fn archipelago_and_kami() {
        use crate::gen::{pays_at, Seed};
        let base = Seed::current(7);
        let changes = |s: Seed| (0..2000).filter(|i| pays_at(s, i * 16, 300) != pays_at(s, (i + 1) * 16, 300)).count();
        let (a, b) = (changes(base), changes(base.with_kind(ARCHIPEL)));
        assert!(b * 4 < a * 3, "frontieres : ordinaire {a}, archipel {b}");
        let tops = |s: Seed| (0..400).map(|i| crate::chikei::top_at(s, (i % 20) * 157, (i / 20) * 157)).collect::<Vec<_>>();
        let (n, k) = (tops(base), tops(base.with_kind(KAMI)));
        let high = |v: &[i32]| v.iter().filter(|h| **h > 230).count();
        assert!(high(&k) > high(&n) * 2 + 5, "sommets : ordinaire {}, kami {}", high(&n), high(&k));
        assert_eq!(base.with_kind(KAMI).gen(), base.gen());
        assert!(base.with_kind(TATAMI).flat() && !base.flat());
    }
}
