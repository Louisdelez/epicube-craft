//! Les orbes d'experience (des hitodama vertes), comme les ExperienceOrb de Minecraft 26.3 : leurs tailles,
//! et leur mouvement, le meme sur le serveur et chez les joueurs (qui le prolongent entre deux nouvelles).
use crate::physics::{d, BlockSource};
use glam::DVec3;

/// Les valeurs d'une orbe, de la plus grosse a la plus petite.
pub const SIZES: [u32; 11] = [2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3, 1];
/// Une orbe suit le joueur le plus proche a 8 blocs au plus.
pub const FOLLOW: f64 = 8.0;
/// Elle s'eteint au bout de 5 minutes.
pub const LIFE_TICKS: u32 = 6000;
/// Demi-largeur et hauteur de sa boite (0,5 bloc de cote).
pub const HW: f64 = 0.25;
pub const H: f64 = 0.5;

/// La plus grosse orbe que `xp` points peuvent faire (ExperienceOrb.getExperienceValue).
pub fn value_for(xp: u32) -> u32 {
    SIZES.iter().copied().find(|&s| xp >= s).unwrap_or(1)
}

/// Les orbes que donnent `xp` points, de la plus grosse a la plus petite.
pub fn split(mut xp: u32) -> Vec<u32> {
    let mut v = Vec::new();
    while xp > 0 {
        let s = value_for(xp);
        xp -= s;
        v.push(s);
    }
    v
}

/// La taille de l'image d'une orbe, de 0 a 10 (ExperienceOrb.getIcon).
pub fn icon(value: u32) -> u8 {
    (SIZES.len() - 1 - SIZES.iter().position(|&s| value >= s).unwrap_or(SIZES.len() - 1)) as u8
}

/// Un tick (1/20 s) de mouvement. `vel` en blocs par seconde ; `target` : le milieu du joueur suivi ;
/// `in_water` : l'orbe flotte. Renvoie vrai si elle est posee.
pub fn step(w: &impl BlockSource, pos: &mut DVec3, vel: &mut DVec3, target: Option<DVec3>, in_water: bool) -> bool {
    const K: f64 = 20.0;
    if in_water {
        // Elle remonte doucement (setUnderwaterMovement).
        *vel = DVec3::new(vel.x * 0.99, (vel.y / K + 5.0e-4).min(0.06) * K, vel.z * 0.99);
    } else {
        vel.y -= 0.03 * K;
    }
    if let Some(t) = target {
        let to = t - *pos;
        let d2 = to.length_squared();
        if d2 < FOLLOW * FOLLOW {
            let e = 1.0 - d2.sqrt() / FOLLOW;
            *vel += to.normalize_or_zero() * (e * e * 0.1 * K);
        }
    }
    let r = d::move_body(w, pos, vel, HW, H, 0.0, 1.0 / K);
    let f = if r.on_ground { 0.6 * 0.98 } else { 0.98 };
    vel.x *= f;
    vel.z *= f;
    vel.y *= 0.98;
    if r.on_ground {
        vel.y *= -0.9;
    }
    r.on_ground
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_minecraft_ones() {
        assert_eq!(split(0), Vec::<u32>::new());
        assert_eq!(split(5), vec![3, 1, 1]);
        assert_eq!(split(10), vec![7, 3]);
        assert_eq!(split(100), vec![73, 17, 7, 3]);
        assert_eq!(split(12_000).iter().sum::<u32>(), 12_000);
        assert_eq!(split(12_000)[0], 2477);
        assert_eq!((icon(1), icon(3), icon(7), icon(2477), icon(9999)), (0, 1, 2, 10, 10));
    }
}
