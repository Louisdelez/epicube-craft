//! G10 : l'ittan-momen, le rouleau d'etoffe volant (le ghast heureux de Minecraft 26.3 : HappyGhast, HappyGhastAi,
//! DriedGhastBlock, les harnais) :
//! - le hoshi-momen, le rouleau desseche (dried_ghast) : huit larmes d'okubi autour d'un sable des ames ; il se pose
//!   tourne vers qui le pose, se casse d'un coup et se rend lui-meme ; pose dans une source (ou rempli au seau), il
//!   garde l'eau ; gorge d'eau, il se regonfle d'un degre toutes les 5 000 ticks (trois degres), puis eclot en petit
//!   ittan-momen tourne comme lui ; a sec, il perd un degre a chaque fois ;
//! - les seize furoshiki, les harnais (`*_harness`) : trois cuirs sur deux parois shoji et une fourrure de leur
//!   couleur ; une teinture et un furoshiki d'une autre couleur le reteignent ; ils ne s'empilent pas ;
//! - l'ema de l'ittan-momen.
//!
//! La creature (voir le serveur, `ittan`) : 20 PV, 4 x 4 x 4 (le petit 0,2375 fois), elle vole ; le petit suit le
//! joueur, et qui tient une boule de neige ; la boule de neige le fait grandir ; l'adulte suit qui tient un furoshiki,
//! le prend d'un clic droit, porte quatre passagers, et le premier joueur le mene ; il reste immobile tant qu'un
//! joueur se tient sur lui, et se soigne d'un point toutes les 30 secondes (toutes les secondes sous la pluie ou dans
//! les nuages) ; les cisailles reprennent le furoshiki.
use crate::blocks::B;
use crate::items::{self, Id};

/// Le rouleau desseche, apres les blocs de G7 (meta : bits 0-1 le regard, bits 2-3 le degre de gonflement).
pub const HOSHI_MOMEN: B = crate::tsuika::END;
/// Fin (exclue) des blocs.
pub const END: B = HOSHI_MOMEN + 1;

/// Les seize furoshiki, apres les oeufs de G9, dans l'ordre des couleurs (`dyes`).
pub const FUROSHIKI: Id = items::CHA_TAMAGO + 1;
/// L'ema de l'ittan-momen.
pub const EMA: Id = FUROSHIKI + 16;
/// Fin (exclue) des objets.
pub const ITEMS_END: Id = EMA + 1;

/// Le degre ou il eclot.
pub const MAX_HYDRATION: u8 = 3;
/// Le delai d'un degre (HYDRATION_TICK_DELAY).
pub const HYDRATATION: f64 = crate::temps::conte(250.0);
/// Sa boite : dix seiziemes de cote, dix de haut (Block.column(10, 10, 0, 10)).
pub const BOX: [f32; 6] = [3.0, 0.0, 3.0, 13.0, 10.0, 13.0];

/// La taille du petit (BABY_SCALE).
pub const BABY_SCALE: f64 = 0.2375;
/// Le nombre de passagers (MAX_PASSANGERS).
pub const SEATS: usize = 4;

/// Son regard (0 a 3 : +X, -X, +Z, -Z, comme `signal::DIRS4`).
pub fn facing(m: u8) -> u8 {
    m & 3
}

/// Son degre de gonflement (0 a 3).
pub fn hydration(m: u8) -> u8 {
    (m >> 2) & 3
}

/// La meta d'un rouleau de ce regard, a ce degre.
pub fn meta(facing: u8, hydration: u8) -> u8 {
    (facing & 3) | (hydration.min(MAX_HYDRATION) << 2)
}

/// Un furoshiki.
pub fn is_harness(id: Id) -> bool {
    (FUROSHIKI..FUROSHIKI + 16).contains(&id)
}

/// Sa couleur.
pub fn harness_color(id: Id) -> Option<u8> {
    is_harness(id).then(|| (id - FUROSHIKI) as u8)
}

/// Le furoshiki de cette couleur.
pub fn harness(color: u8) -> Id {
    FUROSHIKI + (color & 15) as Id
}

/// Le nom d'un de ces objets.
pub fn name(id: Id) -> Option<String> {
    if id == HOSHI_MOMEN as Id {
        return Some("Hoshi-momen".to_string());
    }
    if id == EMA {
        return Some("Ema d'invocation : ittan-momen".to_string());
    }
    harness_color(id).map(|c| format!("Furoshiki {}", crate::dyes::MASC[c as usize]))
}

/// La tuile d'une face du rouleau : un flanc et un dessus par degre. Faces : 0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z ;
/// le flanc de devant porte son visage.
pub fn tile(b: B, m: u8, f: usize) -> Option<crate::blocks::Tile> {
    use crate::blocks::t;
    if b != HOSHI_MOMEN {
        return None;
    }
    let k = hydration(m) as crate::blocks::Tile;
    // La face de devant : celle que regarde le rouleau.
    let front = [0, 1, 4, 5][facing(m) as usize];
    Some(match f {
        2 | 3 => t::G10_TILES + 4 + k,
        _ if f == front => t::G10_TILES + 8 + k,
        _ => t::G10_TILES + k,
    })
}

/// Le lacet d'un rouleau de ce regard (le lacet 0 regarde +Z, un quart de tour +X).
pub fn facing_yaw(facing: u8) -> f64 {
    use std::f64::consts::{FRAC_PI_2, PI};
    [FRAC_PI_2, -FRAC_PI_2, 0.0, PI][(facing & 3) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dried_roll_and_its_harnesses() {
        assert_eq!((facing(meta(2, 3)), hydration(meta(2, 3))), (2, 3));
        assert_eq!(hydration(meta(1, 9)), MAX_HYDRATION);
        assert_eq!((harness_color(FUROSHIKI), harness_color(EMA - 1), harness_color(EMA)), (Some(0), Some(15), None));
        assert_eq!(harness(crate::dyes::RED), FUROSHIKI + crate::dyes::RED as Id);
        assert!(name(FUROSHIKI).is_some_and(|n| n.starts_with("Furoshiki")));
        assert_eq!(items::max_stack(FUROSHIKI), 1);
        assert_eq!(facing_yaw(2), 0.0);
    }
}
