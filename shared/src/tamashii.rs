//! Les blocs des âmes (G4 : la lumière bleue de Minecraft 26.3 qui manquait) :
//! - la lanterne d'onibi (soul_torch), le bonbori à flamme bleue : lumière 10, posée au sol ou au mur ;
//! - le tsuri-dōrō d'onibi (soul_lantern) : lumière 10, suspendu ou posé ;
//! - l'irori d'onibi (soul_campfire) : le foyer à flamme bleue, lumière 10 allumé, qui brûle deux fois plus fort ;
//! - l'obsidienne en larmes (crying_obsidian) : lumière 10, des larmes violettes qui coulent ;
//! - le tōrō de rappel (respawn_anchor) : chargé de cristaux de braise (quatre charges au plus, sa meta), il garde
//!   le point de réapparition dans Yomi ; ailleurs, il explose. Lumière 0, 3, 7, 11 ou 15 selon sa charge.
use crate::blocks::B;

/// La lanterne d'onibi, apres les familles de pierre.
pub const TORCH: B = crate::ishi::END7;
/// Le tsuri-dōrō d'onibi.
pub const TORO: B = TORCH + 1;
/// L'irori d'onibi (meta : bit 1 allumé).
pub const IRORI: B = TORCH + 2;
/// L'obsidienne en larmes.
pub const NAMIDA: B = TORCH + 3;
/// Le tōrō de rappel (meta : sa charge, 0 à 4).
pub const ANCHOR: B = TORCH + 4;
/// Fin (exclue).
pub const END: B = TORCH + 5;

/// La charge la plus haute du tōrō de rappel (RespawnAnchorBlock.MAX_CHARGES).
pub const MAX_CHARGE: u8 = 4;

/// Un foyer irori, ordinaire ou d'onibi.
pub fn is_irori(b: B) -> bool {
    b == crate::blocks::IRORI || b == IRORI
}

/// Les blessures d'un irori allumé à qui marche dessus (CampfireBlock : 1, ou 2 pour celui des âmes).
pub fn irori_damage(b: B) -> f32 {
    if b == IRORI { 2.0 } else { 1.0 }
}

/// La charge d'un tōrō de rappel.
pub fn charge(m: u8) -> u8 {
    (m & 7).min(MAX_CHARGE)
}

/// Sa lumière : 0, 3, 7, 11 ou 15 (RespawnAnchorBlock.getScaledChargeLevel(state, 15)).
pub fn anchor_light(m: u8) -> u8 {
    ((charge(m) as u32 * 15) / MAX_CHARGE as u32) as u8
}

/// Ce que le comparateur en lit (getAnalogOutputSignal) : la même mesure.
pub fn anchor_signal(m: u8) -> u8 {
    anchor_light(m)
}

/// La lumière d'un bloc des âmes selon sa meta ; None pour un autre bloc.
pub fn emit(b: B, m: u8) -> Option<u8> {
    match b {
        IRORI => Some(if m & 1 == 1 { 10 } else { 0 }),
        ANCHOR => Some(anchor_light(m)),
        _ => None,
    }
}

/// La tuile d'une face d'un bloc des âmes. Faces : 0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z.
pub fn tile(b: B, m: u8, f: usize) -> Option<crate::blocks::Tile> {
    use crate::blocks::t;
    Some(match b {
        TORCH => t::TAMASHII0,
        TORO if f == 2 || f == 3 => t::IRON_BLOCK,
        TORO => t::TAMASHII0 + 1,
        NAMIDA => t::TAMASHII0 + 2,
        IRORI if f != 2 => t::IRORI_SIDE,
        IRORI if m & 1 == 1 => t::TAMASHII1,
        IRORI => t::IRORI_TOP,
        ANCHOR if f == 2 => t::TAMASHII1 + 2 + charge(m) as crate::blocks::Tile,
        ANCHOR if f == 3 => t::TAMASHII1 + 7,
        ANCHOR => t::TAMASHII1 + 1,
        _ => return None,
    })
}

/// Le nom d'un bloc des âmes.
pub fn name(b: B) -> Option<&'static str> {
    Some(match b {
        TORCH => "Lanterne d'onibi",
        TORO => "Tsuri-dōrō d'onibi",
        IRORI => "Irori d'onibi",
        NAMIDA => "Obsidienne en larmes",
        ANCHOR => "Tōrō de rappel",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_anchor_glows_by_its_charge() {
        assert_eq!((0..=4).map(anchor_light).collect::<Vec<_>>(), vec![0, 3, 7, 11, 15]);
        assert_eq!(anchor_signal(7), 15, "la charge ne passe pas quatre");
        assert_eq!(emit(IRORI, 0), Some(0));
        assert_eq!(emit(IRORI, 1), Some(10));
        assert_eq!(crate::blocks::emit(TORCH, 0), 10);
        assert_eq!(crate::blocks::emit(NAMIDA, 0), 10);
        assert_eq!(crate::blocks::emit(ANCHOR, 2), 7);
        assert_eq!(crate::blocks::emit(crate::blocks::IRORI, 0), 0, "l'irori eteint n'eclaire pas");
        assert!(crate::blocks::is_lantern(TORO));
    }
}
