//! Le kekkai, la barriere invisible, et l'akari, la lumiere invisible (BarrierBlock et LightBlock de Minecraft 26.3) :
//! - deux blocs du createur : ils ne se fabriquent pas et ne se cassent pas hors du mode creatif (durete -1,
//!   resistance 3 600 000,8) ; ils ne laissent rien ;
//! - le kekkai arrete tout comme un bloc plein, mais ne se voit pas ; la lumiere et le ciel le traversent ; rien ne nait
//!   dessus ; un poussoir ne le bouge pas ;
//! - l'akari eclaire de 0 a 15 (15 quand on le pose) ; on le traverse ; on ne le vise qu'en le tenant ; un clic droit,
//!   en le tenant, monte sa lumiere d'un cran (apres 15 vient 0) ; un bloc pose a sa place le remplace ;
//! - tenir l'un des deux en creatif fait voir leurs reperes autour de soi (le BLOCK_MARKER de ClientLevel.animateTick :
//!   a chaque tick, 667 cases tirees a 16 blocs et 667 a 32 ; chaque repere trouve reste 80 ticks).
use crate::blocks::B;
use crate::items::Id;

/// Le kekkai, apres le kagami-mochi ; l'akari.
pub const KEKKAI: B = crate::kagami::END;
pub const AKARI: B = KEKKAI + 1;
/// Fin (exclue).
pub const END: B = KEKKAI + 2;

/// La lumiere d'un akari pose.
pub const PLACED: u8 = 15;
/// Les reperes : la portee des deux tirages, leur nombre par tick, leur duree.
pub const NEAR: i32 = 16;
pub const FAR: i32 = 32;
pub const SAMPLES: usize = 667;
pub const MARKER_TICKS: u32 = 80;

pub fn is(b: B) -> bool {
    (KEKKAI..END).contains(&b)
}

/// La lumiere d'un akari.
pub fn level(m: u8) -> u8 {
    m & 15
}

/// Le cran suivant (LightBlock.useWithoutItem).
pub fn next_level(m: u8) -> u8 {
    (level(m) + 1) % 16
}

/// La lumiere qu'il donne.
pub fn emit(b: B, m: u8) -> u8 {
    if b == AKARI {
        level(m)
    } else {
        0
    }
}

/// Le bloc dont on voit les reperes en tenant cet objet.
pub fn marker_of(held: Id) -> Option<B> {
    let b = held as B;
    is(b).then_some(b)
}

/// Ce qui l'arrete : le kekkai, un bloc plein ; l'akari, rien.
pub fn hull(b: B) -> Vec<[f32; 6]> {
    if b == KEKKAI {
        vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
    } else {
        Vec::new()
    }
}

/// Un rayon le vise-t-il ? Le kekkai toujours (on le frappe, on pose contre lui) ; l'akari, seulement si l'on tient
/// un akari (LightBlock.getShape).
pub fn aimed(b: B, holding_akari: bool) -> bool {
    b != AKARI || holding_akari
}

/// La case qui decalle le tirage d'un repere (ClientLevel.doAnimateTick : `r` tirages entiers de 0 a `radius`).
pub fn offset(r: [i32; 6]) -> [i32; 3] {
    [r[0] - r[1], r[2] - r[3], r[4] - r[5]]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blocks;
    use crate::items as it;

    /// D17a : le kekkai arrete sans se voir, l'akari eclaire sans arreter ; ni l'un ni l'autre ne se casse en survie ni
    /// ne laisse rien ; l'akari monte d'un cran ; on vise l'akari en le tenant.
    #[test]
    fn the_kekkai_stops_and_the_akari_shines_unseen() {
        assert!(blocks::solid(KEKKAI, 0) && !blocks::solid(AKARI, 15));
        assert_eq!(blocks::boxes(KEKKAI, 0, true, |_, _| blocks::AIR), vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]);
        assert!(blocks::boxes(AKARI, 15, true, |_, _| blocks::AIR).is_empty());
        assert!(blocks::parts(KEKKAI, 0).is_empty() && blocks::parts(AKARI, 15).is_empty());
        assert_eq!((blocks::emit(AKARI, 15), blocks::emit(AKARI, 7), blocks::emit(KEKKAI, 0)), (15, 7, 0));
        assert_eq!((next_level(15), next_level(3)), (0, 4));
        assert!(it::break_time(KEKKAI, None).is_none() && it::break_time(AKARI, None).is_none());
        let mut rng = crate::util::Rng::new(1);
        assert!(it::drops(KEKKAI, 0, &mut rng).is_empty() && it::drops(AKARI, 15, &mut rng).is_empty());
        assert_eq!(it::place_block(AKARI as Id), Some(AKARI));
        assert!(it::replaceable(AKARI) && !it::replaceable(KEKKAI));
        assert!(aimed(KEKKAI, false) && !aimed(AKARI, false) && aimed(AKARI, true));
        assert_eq!((it::name(KEKKAI as Id), it::name(AKARI as Id)), ("Kekkai".to_string(), "Akari".to_string()));
        assert_eq!(marker_of(AKARI as Id), Some(AKARI));
        assert_eq!(marker_of(it::STICK), None);
        assert_eq!(crate::signal::push_kind(KEKKAI, 0), crate::signal::Push::Fixed);
        assert_eq!(offset([16, 3, 0, 0, 5, 9]), [13, 0, -4]);
    }
}
