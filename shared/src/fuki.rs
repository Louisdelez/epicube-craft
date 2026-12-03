//! Les fuki, les grandes feuilles des grottes moussues (le small_dripleaf et le big_dripleaf de Minecraft 26.3 :
//! SmallDripleafBlock, BigDripleafBlock, BigDripleafStemBlock) :
//! - le **fuki** (la petite) : deux blocs, sur l'argile ou la mousse ; aux ciseaux seulement ; l'engrais en fait un
//!   akita-buki de 2 a 5 de haut ;
//! - l'**akita-buki** (la grande, le pétasite géant d'Akita) : une feuille plate au bout d'une tige ; on tient
//!   dessus, mais 10 ticks apres qu'un corps s'y pose elle penche, 10 ticks plus tard elle bascule et ne porte plus
//!   rien, et 100 ticks plus tard elle se redresse ; une fleche la fait basculer d'un coup ; le ki la tient droite ;
//!   l'engrais l'allonge d'un bloc ; casser une piece abat toute la plante.
use crate::blocks::{B, Box6, AKITABUKI, AKITABUKI_E, AIR, ARETSUCHI, DIRT, DORO, DORO_NE, FUYODO, KINSHI, FARMLAND, FUKI, GRASS, MOSS, NENDO, NE_TSUCHI, SNOW, WATER};

/// Meta de la feuille et de la tige : bits 0-1, leur sens (l'indice de `signal::DIRS4`, la ou la feuille
/// regarde ; la tige est derriere) ; bits 2-3 de la feuille, sa bascule.
pub const TILT_SHIFT: u8 = 2;
/// Les quatre etats de la feuille (Tilt) : droite, qui va pencher, penchee, basculee.
pub const NONE: u8 = 0;
pub const UNSTABLE: u8 = 1;
pub const PARTIAL: u8 = 2;
pub const FULL: u8 = 3;

/// Le temps, en ticks, avant l'etat suivant (DELAY_UNTIL_NEXT_TILT_STATE).
pub fn delay(tilt: u8) -> u64 {
    match tilt {
        UNSTABLE | PARTIAL => 10,
        _ => 100,
    }
}

pub fn tilt(m: u8) -> u8 {
    (m >> TILT_SHIFT) & 3
}

pub fn with_tilt(m: u8, t: u8) -> u8 {
    (m & 3) | (t & 3) << TILT_SHIFT
}

pub fn dir(m: u8) -> u8 {
    m & 3
}

/// Un akita-buki, feuille ou tige.
pub fn is_big(b: B) -> bool {
    matches!(b, AKITABUKI | AKITABUKI_E)
}

/// Ce qui porte un akita-buki (l'etiquette `big_dripleaf_placeable`) : l'argile, la mousse, la terre et ce qui en
/// tient lieu, la terre labouree.
pub fn placeable(b: B) -> bool {
    matches!(b, NENDO | MOSS | DIRT | GRASS | SNOW | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | FARMLAND)
}

/// Ce qui porte un fuki (`small_dripleaf_placeable`) : l'argile et la mousse (la terre aussi sous l'eau, dans
/// Minecraft ; les blocs ne tenant pas l'eau ici, seulement l'argile et la mousse).
pub fn small_placeable(b: B) -> bool {
    matches!(b, NENDO | MOSS)
}

/// La feuille tient-elle sur `below` (BigDripleafBlock.canSurvive) ?
pub fn head_holds(below: B) -> bool {
    is_big(below) || placeable(below)
}

/// La tige tient-elle entre `below` et `above` (BigDripleafStemBlock.canSurvive) ?
pub fn stem_holds(below: B, above: B) -> bool {
    (below == AKITABUKI_E || placeable(below)) && is_big(above)
}

/// Une case ou l'akita-buki peut pousser (canReplace) : de l'air, de l'eau, ou un fuki.
pub fn room(b: B) -> bool {
    matches!(b, AIR | WATER | FUKI)
}

/// La hauteur d'un akita-buki ne d'un fuki a l'engrais (placeWithRandomHeight) : 2 a 5, moins s'il manque de place ;
/// `room(k)` dit si la `k`-ieme case au-dessus du pied (0 : le pied) est libre. Rend le nombre de blocs (la tige,
/// puis la feuille au bout) ; au moins 1, le pied lui-meme.
pub fn grown_height(rng: &mut crate::util::Rng, room: impl Fn(i32) -> bool) -> i32 {
    let want = rng.range(2, 6);
    (0..want).take_while(|k| room(*k)).count().max(1) as i32
}

/// Les boites de la feuille, en blocs : la feuille selon sa bascule (11 a 15 seiziemes, 11 a 13 penchee, rien
/// basculee) et le haut de la tige, derriere elle (BigDripleafBlock : LEAF_SHAPES, STEM_SHAPES).
pub fn head_boxes(m: u8) -> Vec<Box6> {
    let mut v = vec![stem_box(m, 15.0)];
    match tilt(m) {
        NONE | UNSTABLE => v.push([0.0, 11.0 / 16.0, 0.0, 1.0, 15.0 / 16.0, 1.0]),
        PARTIAL => v.push([0.0, 11.0 / 16.0, 0.0, 1.0, 13.0 / 16.0, 1.0]),
        _ => {}
    }
    v
}

/// La tige, six seiziemes de cote, derriere la feuille, haute de `top` seiziemes.
pub fn stem_box(m: u8, top: f32) -> Box6 {
    crate::copper::facing([5.0, 0.0, 2.0, 11.0, top, 8.0].map(|v| v / 16.0), dir(m))
}

/// La feuille a voir : un plan epais d'un seizieme, plus bas et plus court quand elle penche, pendant a la
/// verticale devant la tige quand elle bascule.
pub fn leaf_box(m: u8) -> Box6 {
    let b = match tilt(m) {
        NONE | UNSTABLE => [0.0, 14.0, 0.0, 16.0, 15.0, 16.0],
        PARTIAL => [0.0, 12.0, 0.0, 16.0, 13.0, 14.0],
        _ => [0.0, 1.0, 8.0, 16.0, 15.0, 9.0],
    };
    crate::copper::facing(b.map(|v| v / 16.0), dir(m))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::Rng;

    #[test]
    fn leaves_tilt_and_stand_on_their_ground() {
        let m = with_tilt(2, UNSTABLE);
        assert_eq!((dir(m), tilt(m), delay(UNSTABLE), delay(PARTIAL), delay(FULL)), (2, UNSTABLE, 10, 10, 100));
        // Droite : une feuille de 11 a 15 seiziemes ; penchee, jusqu'a 13 ; basculee, la tige seule.
        assert_eq!(head_boxes(with_tilt(2, NONE))[1][4], 15.0 / 16.0);
        assert_eq!(head_boxes(with_tilt(2, PARTIAL))[1][4], 13.0 / 16.0);
        assert_eq!(head_boxes(with_tilt(2, FULL)).len(), 1);
        // La tige est derriere la feuille qui regarde vers +z.
        let s = stem_box(2, 16.0);
        assert!(s[2] < 0.5 && s[5] <= 0.5 && s[0] > 0.3 && s[3] < 0.7);
        assert!(head_holds(NENDO) && head_holds(AKITABUKI_E) && !head_holds(crate::blocks::STONE));
        assert!(stem_holds(MOSS, AKITABUKI) && stem_holds(AKITABUKI_E, AKITABUKI_E) && !stem_holds(MOSS, AIR));
        assert!(small_placeable(NENDO) && !small_placeable(GRASS));
        // 2 a 5 de haut, moins sous un plafond.
        let mut seen = [0; 6];
        for s in 0..400 {
            seen[grown_height(&mut Rng::new(s), |_| true) as usize] += 1;
        }
        assert!(seen[0] == 0 && seen[1] == 0 && (2..6).all(|h| seen[h] > 60), "{seen:?}");
        assert_eq!(grown_height(&mut Rng::new(3), |k| k < 1), 1);
    }
}
