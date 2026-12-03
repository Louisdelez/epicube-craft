//! Le kakao, la cabosse du cacaoyer (la cabosse de cacao de Minecraft 26.3 : CocoaBlock, CocoaDecorator) :
//! - il s'accroche au flanc d'un tronc de kusu (bille, bois, ecorce ou non) et tombe sans lui ;
//! - il murit en trois ages, une fois sur cinq a chaque tic aleatoire ; l'engrais le fait passer a l'age suivant ;
//! - il rend une feve, trois une fois mur ;
//! - les kusu des jungles en portent une fois sur cinq, sur les trois buches du bas.
use crate::blocks::{Box6, B};

/// Le dernier age : la cabosse mure.
pub const AGE_MAX: u8 = 2;

/// Meta : bits 0-1, le cote du tronc (l'indice de `signal::DIRS4` vers lui) ; bits 2-3, son age.
pub fn meta(dir: u8, age: u8) -> u8 {
    (dir & 3) | (age.min(AGE_MAX) << 2)
}

pub fn dir(m: u8) -> u8 {
    m & 3
}

pub fn age(m: u8) -> u8 {
    (m >> 2 & 3).min(AGE_MAX)
}

/// Ce qui porte une cabosse : le tronc du kusu, bille ou bois, ecorce ou non (l'etiquette `jungle_logs`).
pub fn holds(b: B) -> bool {
    crate::woods::log_forms(crate::woods::KUSU).contains(&b)
}

/// La cabosse, en blocs : de 4 + 2 x age seiziemes de large et 5 + 2 x age de haut, son haut a un quart de bloc sous
/// celui du tronc, collee a lui (CocoaBlock.SHAPES).
pub fn pod_box(m: u8) -> Box6 {
    let n = age(m) as f32;
    let (w, h) = (4.0 + 2.0 * n, 5.0 + 2.0 * n);
    crate::copper::facing([8.0 - w / 2.0, 12.0 - h, 15.0 - w, 8.0 + w / 2.0, 12.0, 15.0].map(|v| v / 16.0), dir(m))
}

/// Sa queue, un plan a plat qui monte de la cabosse au tronc.
pub fn stem_box(m: u8) -> Box6 {
    crate::copper::facing([8.0, 12.0, 12.0, 8.0, 16.0, 16.0].map(|v| v / 16.0), dir(m))
}

/// Les feves qu'elle rend : une, trois une fois mure (sans Fortune).
pub fn beans(m: u8) -> u8 {
    if age(m) == AGE_MAX {
        3
    } else {
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pods_hang_on_kusu_and_swell_as_they_ripen() {
        use crate::woods::{log, stripped_wood, HINOKI, KUSU};
        assert!(holds(log(KUSU)) && holds(stripped_wood(KUSU)));
        assert!(!holds(log(HINOKI)) && !holds(crate::blocks::STONE));
        let m = meta(2, 1);
        assert_eq!((dir(m), age(m), beans(m), beans(meta(2, 2))), (2, 1, 1, 3));
        // Tournee vers +z : collee au tronc en z = 15/16, de 6 de large et 7 de haut a l'age 1, le haut a 12/16.
        let b = pod_box(m);
        assert_eq!(b, [5.0, 5.0, 9.0, 11.0, 12.0, 15.0].map(|v| v / 16.0));
        assert_eq!(pod_box(meta(2, 2))[3] - pod_box(meta(2, 2))[0], 0.5);
        // Vers +x : la cabosse est du cote +x de sa case.
        assert!(pod_box(meta(0, 0))[3] > 0.9);
    }
}
