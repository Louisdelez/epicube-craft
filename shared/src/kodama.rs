//! Le coeur de kodama, l'esprit des yanagi (le creaking_heart de Minecraft 26.3 : CreakingHeartBlock,
//! CreakingHeartDecorator), et la resine urushi qu'il donne (resin_clump, resin_block, resin_brick) :
//! - un **coeur** se pose comme une buche, dans l'axe de la face visee ; entre deux buches de yanagi dans son
//!   axe, il dort le jour et s'eveille la nuit ; sinon il est deracine ;
//! - il se casse a la hache (10, 10) et rend 1 a 3 amas d'urushi (un de plus au plus par niveau de Fortune), ou
//!   lui-meme au toucher de soie ; ne dans un arbre, il laisse 20 a 24 points d'experience ;
//! - il nait dans un yanagi sur dix du jardin pale, a la place d'une buche entouree de buches sur ses six faces ;
//! - l'**amas d'urushi** se colle a une a six faces pleines, comme le lichen ; neuf font un **bloc d'urushi**, qui
//!   les rend ; cuit au four, il donne une **brique d'urushi**.
//! - le gardien qu'il reveille, le kodama lui-meme, est une creature (voir le serveur, `mobs::kodama`) ; frappe, il
//!   fait suinter de l'urushi sur les buches de yanagi autour du coeur (`spread_resin`).
use crate::blocks::B;
use crate::signal::{add, P3};

/// Meta : l'axe (bits 0-1, comme une buche), l'etat (bits 2-3), ne dans un arbre (bit 4).
pub const UPROOTED: u8 = 0;
pub const DORMANT: u8 = 1;
pub const AWAKE: u8 = 2;
pub const NATURAL: u8 = 16;

pub fn state(m: u8) -> u8 {
    (m >> 2) & 3
}

pub fn with_state(m: u8, s: u8) -> u8 {
    (m & !12) | (s & 3) << 2
}

/// L'axe d'un coeur, en direction.
pub fn axis_dir(m: u8) -> P3 {
    match m & 3 {
        crate::woods::AXIS_X => [1, 0, 0],
        crate::woods::AXIS_Z => [0, 0, 1],
        _ => [0, 1, 0],
    }
}

/// Une buche (ou du bois) de yanagi, ecorcee ou non (l'etiquette `pale_oak_logs`).
pub fn yanagi_log(b: B) -> bool {
    crate::woods::log_forms(crate::woods::YANAGI).contains(&b)
}

/// Le coeur est-il entre deux buches de yanagi dans son axe (CreakingHeartBlock.isSurroundedByLogs) ?
pub fn rooted(get: &dyn Fn(P3) -> B, p: P3, m: u8) -> bool {
    let d = axis_dir(m);
    yanagi_log(get(add(p, d))) && yanagi_log(get(add(p, [-d[0], -d[1], -d[2]])))
}

/// La nuit des kodama (isNaturalNight) : de 12 600 a 23 400 ticks d'un jour de 24 000, `time` allant de 0 (le
/// lever) a 1.
pub fn night(time: f64) -> bool {
    let t = time.rem_euclid(1.0) * 24000.0;
    (12600.0..=23400.0).contains(&t)
}

/// L'etat que doit avoir le coeur.
pub fn wanted(rooted: bool, night: bool) -> u8 {
    match (rooted, night) {
        (false, _) => UPROOTED,
        (true, false) => DORMANT,
        (true, true) => AWAKE,
    }
}

/// Ce que rend le coeur casse sans toucher de soie : 1 a 3 amas, plus 0 a `fortune`.
pub fn resin(rng: &mut crate::util::Rng, fortune: i32) -> u8 {
    (rng.range(1, 4) + rng.range(0, fortune.max(0) + 1)) as u8
}

/// Ou suinte l'urushi quand on frappe le kodama (CreakingHeartBlockEntity.spreadResin) : en largeur depuis le coeur, par
/// les buches de yanagi, a deux pas au plus et 64 cases au plus, chaque buche essaie ses six faces dans un ordre tire au
/// hasard ; la premiere case d'air, ou d'amas d'urushi sans cette face, recoit un amas colle a la buche. Renvoie la case
/// et la meta de l'amas.
pub fn spread_resin(get: crate::signal::Get, heart: P3, rng: &mut crate::util::Rng) -> Option<(P3, u8)> {
    use crate::blocks::{AIR, URUSHI_KAI};
    let mut shuffled = || {
        let mut d = crate::signal::DIRS6;
        for i in (1..6).rev() {
            d.swap(i, rng.range(0, i as i32 + 1) as usize);
        }
        d
    };
    let mut seen = std::collections::HashSet::from([heart]);
    let mut queue = std::collections::VecDeque::from([(heart, 0)]);
    let mut visited = 0;
    while let Some((p, depth)) = queue.pop_front() {
        visited += 1;
        if visited > 64 {
            break;
        }
        if yanagi_log(get(p).0) {
            for d in shuffled() {
                let q = add(p, d);
                let (b, m) = get(q);
                let face = crate::hotaru::bit(crate::signal::neg(d));
                if b == AIR || (b == URUSHI_KAI && m & face == 0) {
                    return Some((q, if b == AIR { face } else { m | face }));
                }
            }
        }
        if depth < 2 {
            for d in shuffled() {
                let q = add(p, d);
                if yanagi_log(get(q).0) && seen.insert(q) {
                    queue.push_back((q, depth + 1));
                }
            }
        }
    }
    None
}

/// Ou nait le coeur dans un yanagi (CreakingHeartDecorator) : la premiere, dans un ordre tire au hasard, des buches
/// dont les six voisines sont des buches de l'arbre.
pub fn spot(logs: &[P3], rng: &mut crate::util::Rng) -> Option<P3> {
    let set: std::collections::HashSet<P3> = logs.iter().copied().collect();
    let mut order = logs.to_vec();
    for i in (1..order.len()).rev() {
        order.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    order.into_iter().find(|p| crate::signal::DIRS6.iter().all(|d| set.contains(&add(*p, *d))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;

    #[test]
    fn hearts_wake_between_yanagi_logs_at_night() {
        let log = crate::woods::log(crate::woods::YANAGI);
        let column = |q: P3| if q[0] == 0 && q[2] == 0 && q[1] != 0 { log } else { crate::blocks::AIR };
        assert!(rooted(&column, [0, 0, 0], 0) && !rooted(&column, [0, 0, 0], crate::woods::AXIS_X));
        assert!(!rooted(&|_| crate::woods::log(crate::woods::HINOKI), [0, 0, 0], 0));
        assert!(!night(0.25) && night(0.75) && !night(0.99) && night(0.53));
        assert_eq!((wanted(false, true), wanted(true, false), wanted(true, true)), (UPROOTED, DORMANT, AWAKE));
        let m = with_state(crate::woods::AXIS_Z | NATURAL, AWAKE);
        assert_eq!((state(m), m & 3, m & NATURAL, axis_dir(m)), (AWAKE, crate::woods::AXIS_Z, NATURAL, [0, 0, 1]));
        let mut rng = Rng::new(3);
        let (mut lo, mut hi) = (9, 0);
        for _ in 0..400 {
            let n = resin(&mut rng, 3);
            (lo, hi) = (lo.min(n), hi.max(n));
        }
        assert_eq!((lo, hi), (1, 6));
        // Un tronc de trois sur trois : seule la buche du milieu, entouree, peut porter le coeur.
        let mut logs = Vec::new();
        for y in 0..3 {
            for x in -1..=1 {
                for z in -1..=1 {
                    logs.push([x, y, z]);
                }
            }
        }
        assert_eq!(spot(&logs, &mut Rng::new(1)), Some([0, 1, 0]));
        assert_eq!(spot(&[[0, 0, 0], [0, 1, 0]], &mut Rng::new(1)), None);
    }

    /// D10o : frappe le kodama, l'urushi suinte sur une buche de yanagi voisine du coeur, collee a elle.
    #[test]
    fn resin_seeps_onto_the_logs_around_the_heart() {
        use crate::blocks::{AIR, URUSHI_KAI};
        let log = crate::woods::log(crate::woods::YANAGI);
        // Un tronc : le coeur en (0, 0, 0), des buches au-dessus et au-dessous.
        let world = |q: P3| match q {
            [0, 0, 0] => (crate::blocks::KODAMA, 0),
            [0, y, 0] if y.abs() <= 3 => (log, 0),
            _ => (AIR, 0),
        };
        let mut rng = Rng::new(5);
        for _ in 0..20 {
            let (q, m) = spread_resin(&world, [0, 0, 0], &mut rng).expect("une place");
            // Une case d'air, collee par sa seule face a une buche a deux pas du coeur au plus.
            assert_eq!((world(q).0, m.count_ones()), (AIR, 1));
            let d = crate::signal::DIRS6.into_iter().find(|d| crate::hotaru::bit(*d) == m).unwrap();
            let on = add(q, d);
            assert!(yanagi_log(world(on).0) && on[1].abs() <= 2, "{q:?} {on:?}");
        }
        // Rien autour d'un coeur sans buche.
        assert_eq!(spread_resin(&|_| (AIR, 0), [0, 0, 0], &mut rng), None);
        // Un amas deja colle d'un cote recoit l'autre face.
        let clump = crate::hotaru::bit([-1, 0, 0]);
        let world2 = |q: P3| match q {
            [0, 1, 0] => (log, 0),
            [1, 1, 0] => (URUSHI_KAI, crate::hotaru::bit([0, -1, 0])),
            _ if q[1] == 1 => (crate::blocks::STONE, 0),
            [0, 2, 0] | [0, 0, 0] => (crate::blocks::STONE, 0),
            _ => (AIR, 0),
        };
        assert_eq!(spread_resin(&world2, [0, 0, 0], &mut rng), Some(([1, 1, 0], clump | crate::hotaru::bit([0, -1, 0]))));
    }
}
