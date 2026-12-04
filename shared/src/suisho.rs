//! Le suishō, le cristal des geodes (D15g : AmethystBlock, BuddingAmethystBlock, AmethystClusterBlock et
//! TintedGlassBlock de Minecraft 26.3) :
//! - le bloc de suishō (quatre eclats) carillonne quand une fleche le touche ;
//! - la roche-mere bourgeonnante ne se recolte pas, meme au Toucher de soie, et casse sous un poussoir ; une fois
//!   sur cinq par tic, elle fait pousser une pousse de suishō sur l'une de ses six faces (prise au hasard) : une
//!   petite dans l'air, puis une moyenne, une grande, et enfin un cristal de roche (`blocks::CRYSTAL`) ;
//! - les pousses et le cristal s'accrochent a la face pleine qu'ils touchent, dans les six sens ; ils luisent (1,
//!   2, 4, 5) ; une pousse ne rend qu'elle-meme, au Toucher de soie ;
//! - le kage-shōji (quatre eclats autour d'une paroi shōji, deux) arrete toute la lumiere sans arreter le regard,
//!   et se recolte toujours.
//!
//! Meta d'une pousse ou d'un cristal : le sens ou il pointe (0 haut, 1 bas, 2 a 5 les quatre cotes de `DIRS4`).
use crate::blocks::{B, AIR, CRYSTAL};

/// Le bloc de suishō, apres la roche de shōnyū.
pub const SUISHO_BLOCK: B = crate::shonyu::END;
/// La roche-mere bourgeonnante.
pub const BUDDING: B = SUISHO_BLOCK + 1;
/// Les trois pousses : petite, moyenne, grande.
pub const BUD_S: B = SUISHO_BLOCK + 2;
pub const BUD_M: B = SUISHO_BLOCK + 3;
pub const BUD_L: B = SUISHO_BLOCK + 4;
/// Le kage-shōji, le verre fume.
pub const KAGE_SHOJI: B = SUISHO_BLOCK + 5;
/// Fin (exclue).
pub const END: B = SUISHO_BLOCK + 6;

/// Une chance sur cinq par tic de pousser.
pub const GROW_ODDS: i32 = 5;

/// Une pousse ou le cristal ?
pub fn is_crystal(b: B) -> bool {
    matches!(b, BUD_S | BUD_M | BUD_L | CRYSTAL)
}

/// Le stade d'une pousse (0 petite, 1 moyenne, 2 grande, 3 le cristal).
pub fn stage(b: B) -> Option<u8> {
    match b {
        BUD_S => Some(0),
        BUD_M => Some(1),
        BUD_L => Some(2),
        CRYSTAL => Some(3),
        _ => None,
    }
}

/// Le bloc d'un stade.
pub fn of_stage(s: u8) -> B {
    [BUD_S, BUD_M, BUD_L, CRYSTAL][s.min(3) as usize]
}

/// Le sens d'une meta.
pub fn dir(m: u8) -> [i32; 3] {
    match m & 7 {
        0 => [0, 1, 0],
        1 => [0, -1, 0],
        k => crate::signal::DIRS4[((k - 2) & 3) as usize],
    }
}

/// La meta d'un sens.
pub fn facing(d: [i32; 3]) -> u8 {
    match d {
        [0, 1, 0] => 0,
        [0, -1, 0] => 1,
        _ => crate::signal::DIRS4.iter().position(|q| *q == d).map_or(0, |k| k as u8 + 2),
    }
}

/// La face qui le porte : a l'oppose de son sens.
pub fn support(m: u8) -> [i32; 3] {
    crate::signal::neg(dir(m))
}

/// Leur lumiere : 1, 2, 4, puis 5 pour le cristal.
pub fn light(b: B) -> u8 {
    match b {
        BUD_S => 1,
        BUD_M => 2,
        BUD_L => 4,
        CRYSTAL => 5,
        _ => 0,
    }
}

/// La pousse sur la face `face` d'une roche bourgeonnante, la ou est `target` (BuddingAmethystBlock.randomTick) :
/// une petite pousse dans l'air ; la pousse suivante sur une pousse tournee dans ce sens ; rien sinon.
pub fn grow(target: (B, u8), face: u8) -> Option<(B, u8)> {
    if target.0 == AIR {
        return Some((BUD_S, face));
    }
    let s = stage(target.0)?;
    (s < 3 && target.1 & 7 == face).then(|| (of_stage(s + 1), face))
}

/// Ses boites (seiziemes), pointant vers le haut puis tournees dans son sens : pour arreter les corps, celles de
/// Minecraft ; a voir, des aiguilles de cristal.
pub fn boxes(b: B, m: u8, collide: bool) -> Vec<[f32; 6]> {
    let parts: &[[f32; 6]] = match (b, collide) {
        (CRYSTAL, true) => &[[3.0, 0.0, 3.0, 13.0, 7.0, 13.0]],
        (BUD_L, true) => &[[3.0, 0.0, 3.0, 13.0, 5.0, 13.0]],
        (BUD_M, true) => &[[3.0, 0.0, 3.0, 13.0, 4.0, 13.0]],
        (_, true) => &[[4.0, 0.0, 4.0, 12.0, 3.0, 12.0]],
        (CRYSTAL, false) => &[[6.0, 0.0, 6.0, 10.0, 13.0, 10.0], [2.5, 0.0, 6.5, 5.5, 8.0, 9.5], [10.5, 0.0, 5.0, 13.5, 10.0, 8.0], [6.0, 0.0, 10.5, 9.0, 7.0, 13.5], [7.0, 0.0, 2.5, 10.0, 6.0, 5.5]],
        (BUD_L, false) => &[[6.0, 0.0, 6.0, 10.0, 9.0, 10.0], [3.0, 0.0, 7.0, 6.0, 5.0, 10.0], [10.0, 0.0, 5.0, 13.0, 6.0, 8.0]],
        (BUD_M, false) => &[[6.0, 0.0, 6.0, 10.0, 6.0, 10.0], [4.0, 0.0, 9.0, 7.0, 4.0, 12.0]],
        (_, false) => &[[6.5, 0.0, 6.5, 9.5, 4.0, 9.5], [5.0, 0.0, 9.5, 7.0, 2.0, 11.5]],
    };
    let d = dir(m);
    parts.iter().map(|b| crate::copper::pointing(b.map(|v| v / 16.0), d)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15g : les sens, la pousse de stade en stade, la lumiere ; les noms, les recettes, ce qu'ils rendent.
    #[test]
    fn the_suisho_buds_grow_into_crystals() {
        for k in 0..6u8 {
            assert_eq!(facing(dir(k)), k);
            assert_eq!(crate::signal::neg(support(k)), dir(k));
        }
        assert_eq!(grow((AIR, 0), 3), Some((BUD_S, 3)));
        assert_eq!(grow((BUD_S, 3), 3), Some((BUD_M, 3)));
        assert_eq!(grow((BUD_L, 3), 3), Some((CRYSTAL, 3)));
        assert_eq!(grow((CRYSTAL, 3), 3), None);
        assert_eq!(grow((BUD_S, 2), 3), None, "tournee ailleurs");
        assert_eq!(grow((crate::blocks::STONE, 0), 0), None);
        assert_eq!([BUD_S, BUD_M, BUD_L, CRYSTAL].map(light), [1, 2, 4, 5]);
        assert_eq!([BUD_S, BUD_M, BUD_L, CRYSTAL].map(|b| crate::blocks::emit(b, 0)), [1, 2, 4, 5]);
        // Une pousse sur un plafond pointe vers le bas : ses boites partent du haut de la case.
        assert!(boxes(BUD_S, facing([0, -1, 0]), true)[0][4] == 1.0);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(SUISHO_BLOCK as Id), "Bloc de suishō");
        assert_eq!(it::name(KAGE_SHOJI as Id), "Kage-shōji");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let s = it::SUISHO;
        assert_eq!(crate::craft::result(&grid([s, s, 0, s, s, 0, 0, 0, 0])).map(|s| s.id), Some(SUISHO_BLOCK as Id));
        let g = crate::blocks::GLASS as Id;
        assert_eq!(crate::craft::result(&grid([0, s, 0, s, g, s, 0, s, 0])).map(|s| (s.id, s.n)), Some((KAGE_SHOJI as Id, 2)));
        // Ce qu'ils rendent : la roche bourgeonnante, rien ; une pousse, rien sans le Toucher de soie ; le
        // kage-shōji, lui-meme.
        let mut rng = crate::util::Rng::new(3);
        let pick = Some(it::tool_id(it::PICK, 0));
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert!(it::drops_by(BUDDING, 0, &mut rng, silk, pick).is_empty());
        assert!(it::drops_by(BUD_L, 0, &mut rng, crate::ench::Ench::NONE, pick).is_empty());
        assert_eq!(it::drops_by(BUD_L, 0, &mut rng, silk, pick), vec![Stack::new(BUD_L as Id, 1)]);
        assert_eq!(it::drops_by(KAGE_SHOJI, 0, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(KAGE_SHOJI as Id, 1)]);
        assert_eq!(it::drops_by(SUISHO_BLOCK, 0, &mut rng, crate::ench::Ench::NONE, pick), vec![Stack::new(SUISHO_BLOCK as Id, 1)]);
        assert_eq!(crate::blocks::opacity(KAGE_SHOJI), 15);
        assert!(!crate::blocks::opaque(KAGE_SHOJI));
    }
}
