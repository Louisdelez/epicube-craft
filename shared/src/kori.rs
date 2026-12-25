//! Les glaces des pays froids (E2d : les blocs de glace tassee et de glace bleue de Minecraft 26.3) :
//! - la glace tassee : neuf glaces la font ; elle ne fond pas, glisse comme la glace, ne se prend qu'au Toucher de
//!   soie ; elle dresse les colonnes de la foret de juhyo, couvre les sommets geles et les icebergs ;
//! - la glace bleue (aogori) : neuf glaces tassees la font ; plus dure, elle glisse plus encore (0,989) ; on la trouve
//!   au coeur des icebergs.
//! La calcite des pics de pierre est le hokai-seki des geodes (`ishi::HOKAI`).
//!
//! La neige poudreuse (konayuki, E2e : le PowderSnowBlock de Minecraft 26.3) :
//! - on s'y enfonce : elle ne porte personne, sauf qui a aux pieds des bottes de cuir et ne se baisse pas (et
//!   l'usagi et le kitsune, qui ont le pied leger) ; dedans, chaque pas ne vaut que 0,9 de la poussee, sans elan, et
//!   l'on coule doucement ; avec des bottes de cuir, on y remonte comme a une echelle ;
//! - elle gele : chaque tick dedans ajoute un tick de froid (deux s'en vont dehors) ; a 140, gele, on perd un point
//!   toutes les 40 ticks (cinq pour les creatures de feu), et le froid ralentit jusqu'a moitie ; une seule piece
//!   d'armure de cuir en garde ; le yuki-bushi, le higuma, le yuki-daruma n'y craignent rien ;
//! - elle eteint qui y entre en feu, et fond alors ; elle efface la chute de qui y tombe ;
//! - elle ne laisse rien : on la prend au seau (le seau de konayuki), qui la repose ; le kama s'en remplit sous la
//!   neige, et un seau l'y prend ou l'y verse ;
//! - le samourai squelette qui y reste 140 ticks devient, 300 ticks plus tard, un yuki-bushi.
use crate::blocks::B;
use crate::items::{Id, Stack};

/// La glace tassee, apres le kensa et le shiken ; la glace bleue.
pub const ASSHUKU: B = crate::kensa::END;
pub const AOGORI: B = ASSHUKU + 1;
/// La neige poudreuse.
pub const KONAYUKI: B = ASSHUKU + 2;
/// Fin (exclue).
pub const END: B = ASSHUKU + 3;

/// Le seau de konayuki, apres les ema.
pub const KONAYUKI_BUCKET: Id = crate::ema::END;

/// Les ticks de froid qui gelent (getTicksRequiredToFreeze), et l'intervalle des degats du gel.
pub const FREEZE_TICKS: u16 = 140;
pub const FREEZE_EVERY: u64 = 40;
/// Ce que le gel retire, et aux creatures de feu (`freeze_hurts_extra_types`).
pub const FREEZE_DAMAGE: f64 = 1.0;
pub const FREEZE_DAMAGE_HOT: f64 = 5.0;
/// Le pas dans la neige poudreuse (makeStuckInBlock 0,9 ; 1,5 en hauteur).
pub const STUCK_XZ: f64 = 0.9;
pub const STUCK_Y: f64 = 1.5;
/// Le samourai squelette : ticks dans la neige avant de geler, puis ticks avant de devenir yuki-bushi.
pub const STRAY_AFTER: i32 = 140;
pub const STRAY_CONVERT: i32 = 300;

pub fn is_ice(b: B) -> bool {
    b == ASSHUKU || b == AOGORI
}

/// Le corps (pieds en `pos`, demi-largeur `hw`, hauteur `h`) touche-t-il de la neige poudreuse (isInPowderSnow) ?
pub fn in_powder(get: impl Fn([i32; 3]) -> B, pos: [f64; 3], hw: f64, h: f64) -> bool {
    powder_at(get, pos, hw, h).is_some()
}

/// La premiere case de neige poudreuse que touche le corps.
pub fn powder_at(get: impl Fn([i32; 3]) -> B, pos: [f64; 3], hw: f64, h: f64) -> Option<[i32; 3]> {
    let e = 1e-3;
    for y in (pos[1] + e).floor() as i32..=(pos[1] + h - e).floor() as i32 {
        for z in (pos[2] - hw + e).floor() as i32..=(pos[2] + hw - e).floor() as i32 {
            for x in (pos[0] - hw + e).floor() as i32..=(pos[0] + hw - e).floor() as i32 {
                if get([x, y, z]) == KONAYUKI {
                    return Some([x, y, z]);
                }
            }
        }
    }
    None
}

/// Une piece d'armure de cuir (l'etiquette `freeze_immune_wearables`).
pub fn leather(st: Option<Stack>) -> bool {
    st.is_some_and(|s| crate::items::armor(s.id).is_some_and(|(_, tier)| tier == 0))
}

/// Qui porte du cuir ne gele pas.
pub fn warm(armor: &[Option<Stack>]) -> bool {
    armor.iter().any(|s| leather(*s)) || crate::usa::habits::chaud(armor) || crate::suisse::habits::chaud(armor)
}

/// Les bottes de cuir portent sur la neige poudreuse (`canEntityWalkOnPowderSnow`).
pub fn boots_walk(feet: Option<Stack>) -> bool {
    feet.is_some_and(|s| crate::items::armor(s.id) == Some((crate::items::FEET, 0)))
}

/// Le pied leger : l'usagi et le kitsune (l'etiquette `powder_snow_walkable_mobs`).
pub fn light_foot(kind: crate::mobs::Espece) -> bool {
    use crate::mobs as mk;
    matches!(kind, mk::USAGI | mk::KITSUNE | mk::KITSUNE_SITTING | mk::KITSUNE_SLEEPING)
}

/// Ceux que le froid ne prend pas (`freeze_immune_entity_types`).
pub fn frost_immune(kind: crate::mobs::Espece) -> bool {
    use crate::mobs as mk;
    matches!(kind, mk::YUKI_BUSHI | mk::HIGUMA | mk::HIGUMA_STANDING | mk::YUKI_DARUMA | mk::YUKI_DARUMA_BARE)
}

/// Les creatures de feu, que le gel blesse cinq fois plus (`freeze_hurts_extra_types`).
pub fn frost_sensitive(kind: crate::mobs::Espece) -> bool {
    use crate::mobs as mk;
    matches!(kind, mk::BRAISIER | mk::YOGAN_GANI | mk::YOGAN_GANI_COLD | mk::YOGAN_NUPPE)
}

/// Un tick de froid de plus dans la neige, deux de moins dehors (Entity.tick, `setTicksFrozen`) ; le compte est
/// borne a `FREEZE_TICKS`.
pub fn chill(frozen: u16, inside: bool, can_freeze: bool) -> u16 {
    if inside && can_freeze {
        (frozen + 1).min(FREEZE_TICKS)
    } else {
        frozen.saturating_sub(2)
    }
}

/// Gele tout a fait.
pub fn frozen(ticks: u16) -> bool {
    ticks >= FREEZE_TICKS
}

/// Le ralentissement du froid (SPEED_MODIFIER_POWDER_SNOW : -0,05 sur une vitesse de base de 0,1) : jusqu'a moitie.
pub fn chill_speed(ticks: u16) -> f64 {
    1.0 - 0.5 * ticks.min(FREEZE_TICKS) as f64 / FREEZE_TICKS as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks::{self, ICE};
    use crate::items::{self as it, Stack};

    /// E2d : la glace tassee de neuf glaces, la bleue de neuf tassees ; elles glissent, ne se prennent qu'au Toucher
    /// de soie.
    #[test]
    fn packed_ice_and_blue_ice() {
        let grid = |b: B| vec![Some(Stack::new(b as it::Id, 1)); 9];
        assert_eq!(crate::craft::result(&grid(ICE)).map(|s| (s.id, s.n)), Some((ASSHUKU as it::Id, 1)));
        assert_eq!(crate::craft::result(&grid(ASSHUKU)).map(|s| (s.id, s.n)), Some((AOGORI as it::Id, 1)));
        assert_eq!((blocks::friction(ASSHUKU), blocks::friction(AOGORI), blocks::friction(blocks::STONE)), (0.98, 0.989, 0.6));
        let mut rng = crate::util::Rng::new(3);
        assert!(it::drops(ASSHUKU, 0, &mut rng).is_empty() && it::drops(AOGORI, 0, &mut rng).is_empty());
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert_eq!(it::drops_with(AOGORI, 0, &mut rng, silk).first().map(|s| s.id), Some(AOGORI as it::Id));
        assert_eq!((it::name(ASSHUKU as it::Id), it::name(AOGORI as it::Id)), ("Glace tassée".to_string(), "Glace bleue aogōri".to_string()));
        assert!(blocks::opaque(ASSHUKU) && blocks::opaque(AOGORI));
    }

    /// Un bac de neige poudreuse de trois blocs de haut sur de la pierre, x et z de 0 a 2.
    struct Pit;
    impl crate::physics::BlockSource for Pit {
        fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
            Some(match y {
                ..=-1 => (blocks::STONE, 0),
                0..=2 if (0..3).contains(&x) && (0..3).contains(&z) => (KONAYUKI, 0),
                _ => (blocks::AIR, 0),
            })
        }
    }

    /// E2e : la neige poudreuse ne porte que les bottes de cuir (pas qui se baisse), gele qui n'a pas de cuir, ne
    /// laisse rien, se prend au seau.
    #[test]
    fn powder_snow_sinks_and_freezes() {
        use crate::physics::{d::move_body, Descending, PowderWalker};
        use glam::DVec3;
        assert!(!blocks::solid(KONAYUKI, 0) && !blocks::opaque(KONAYUKI) && blocks::opacity(KONAYUKI) == 1);
        // Sans bottes, on tombe au fond ; avec, on tient sur le dessus ; accroupi avec, on s'enfonce.
        let fall = |walker: u8| {
            let (mut p, mut v) = (DVec3::new(1.5, 4.0, 1.5), DVec3::ZERO);
            for _ in 0..40 {
                v.y = (v.y - 1.6).max(-20.0);
                match walker {
                    0 => move_body(&Pit, &mut p, &mut v, 0.3, 1.8, 0.6, 0.05),
                    1 => move_body(&PowderWalker(&Pit), &mut p, &mut v, 0.3, 1.8, 0.6, 0.05),
                    _ => move_body(&Descending(&PowderWalker(&Pit)), &mut p, &mut v, 0.3, 1.8, 0.6, 0.05),
                };
            }
            p.y
        };
        assert!((fall(0) - 0.0).abs() < 1e-6 && (fall(1) - 3.0).abs() < 1e-6 && (fall(2) - 0.0).abs() < 1e-6, "{} {} {}", fall(0), fall(1), fall(2));
        let get = |q: [i32; 3]| crate::physics::BlockSource::cell(&Pit, q[0], q[1], q[2]).map_or(blocks::AIR, |c| c.0);
        assert!(in_powder(get, [1.5, 0.0, 1.5], 0.3, 1.8) && !in_powder(get, [1.5, 3.0, 1.5], 0.3, 1.8));
        assert_eq!(powder_at(get, [5.5, 0.0, 5.5], 0.3, 1.8), None);
        // Le froid : un tick de plus dedans, deux de moins dehors, borne a 140 ; gele, a moitie vitesse.
        let mut f = 0;
        for _ in 0..200 {
            f = chill(f, true, true);
        }
        assert!(frozen(f) && f == FREEZE_TICKS && (chill_speed(f) - 0.5).abs() < 1e-9 && chill_speed(0) == 1.0);
        assert_eq!((chill(f, false, true), chill(10, true, false), chill(1, false, true)), (138, 8, 0));
        // Le cuir : une piece suffit ; les bottes de cuir portent ; une autre armure non.
        let leather_boots = Some(Stack::new(it::ARMOR_BASE + crate::items::FEET as it::Id, 1));
        let iron_boots = Some(Stack::new(it::ARMOR_BASE + 2 * 4 + crate::items::FEET as it::Id, 1));
        assert!(warm(&[None, None, None, leather_boots]) && !warm(&[None, None, None, iron_boots]));
        assert!(boots_walk(leather_boots) && !boots_walk(iron_boots) && !boots_walk(Some(Stack::new(it::ARMOR_BASE, 1))));
        assert!(light_foot(crate::mobs::USAGI) && frost_immune(crate::mobs::YUKI_BUSHI) && frost_sensitive(crate::mobs::BRAISIER) && !frost_immune(crate::mobs::SKELETON));
        // Elle ne laisse rien, meme au Toucher de soie ; son seau a son nom, son image, et ne s'empile pas.
        let mut rng = crate::util::Rng::new(5);
        let silk = crate::ench::Ench::NONE.with(crate::ench::SILK_TOUCH, 1);
        assert!(it::drops(KONAYUKI, 0, &mut rng).is_empty() && it::drops_with(KONAYUKI, 0, &mut rng, silk).is_empty());
        assert_eq!((it::name(KONAYUKI as it::Id), it::name(KONAYUKI_BUCKET)), ("Neige poudreuse konayuki".to_string(), "Seau de konayuki".to_string()));
        assert_eq!((it::icon(KONAYUKI_BUCKET), it::max_stack(KONAYUKI_BUCKET), KONAYUKI_BUCKET), (blocks::t::KONAYUKI_BUCKET_ICON, 1, it::LATE_BASE + 230));
        assert_eq!(crate::props::props(KONAYUKI).map(|p| (p.hardness, p.tool)), Some((0.25, crate::props::T_PELLE)));
    }
}
