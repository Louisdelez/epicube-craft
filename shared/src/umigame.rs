//! Les oeufs d'umigame (TurtleEggBlock de Minecraft 26.3) : un a quatre oeufs par case, qui se fendent deux fois
//! avant d'eclore. La meta : le nombre d'oeufs moins un (bits 0 et 1), le degre d'eclosion (bits 2 et 3, de 0 a 2).

/// Le degre ou les oeufs eclosent au tick suivant.
pub const HATCH_MAX: u8 = 2;

pub fn eggs(m: u8) -> u8 {
    (m & 3) + 1
}

pub fn hatch(m: u8) -> u8 {
    ((m >> 2) & 3).min(HATCH_MAX)
}

pub fn meta(eggs: u8, hatch: u8) -> u8 {
    (eggs.clamp(1, 4) - 1) | (hatch.min(HATCH_MAX) << 2)
}

/// La boite qui arrete : un oeuf seul au milieu, plusieurs sur presque toute la case (ONE_EGG_AABB,
/// MULTIPLE_EGGS_AABB), en seiziemes.
pub fn collision(m: u8) -> [f32; 6] {
    if eggs(m) == 1 {
        [3.0, 0.0, 3.0, 12.0, 7.0, 12.0]
    } else {
        [1.0, 0.0, 1.0, 15.0, 7.0, 15.0]
    }
}

/// Le dessin : chaque oeuf, un petit pave arrondi, en seiziemes ; le premier est le plus gros.
pub fn egg_boxes(m: u8) -> Vec<[f32; 6]> {
    const SPOTS: [[f32; 6]; 4] = [[5.0, 0.0, 4.0, 9.0, 7.0, 8.0], [9.0, 0.0, 9.0, 12.0, 5.0, 12.0], [3.0, 0.0, 10.0, 6.0, 5.0, 13.0], [11.0, 0.0, 3.0, 14.0, 4.0, 6.0]];
    SPOTS[..eggs(m) as usize].to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn egg_meta() {
        let m = meta(3, 2);
        assert_eq!((eggs(m), hatch(m)), (3, 2));
        assert_eq!(eggs(meta(1, 0) + 1), 2, "un oeuf de plus garde l'eclosion");
        assert_eq!(egg_boxes(meta(4, 0)).len(), 4);
    }
}
