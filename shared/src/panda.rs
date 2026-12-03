//! Les genes du panda (Panda.Gene de Minecraft 26.3) : chaque panda en porte deux, le principal et le cache. Les
//! genes du paresseux, de l'inquiet, du joueur, du bagarreur et du commun dominent ; ceux du brun et du faible
//! recedent : ils ne se montrent que si les deux genes sont les memes, sinon le panda est commun.
//!
//! La robe du panda (`variant` cote serveur) tient ses deux genes : le principal dans les bits 0 a 2, le cache dans
//! les bits 3 a 5. Son etat visible (`MobState`) : le gene qui se montre (bits 0 a 2), puis ce qu'il fait.

pub const NORMAL: u8 = 0;
pub const LAZY: u8 = 1;
pub const WORRIED: u8 = 2;
pub const PLAYFUL: u8 = 3;
pub const BROWN: u8 = 4;
pub const WEAK: u8 = 5;
pub const AGGRESSIVE: u8 = 6;

/// Les sept caracteres, en japonais : le commun, le paresseux, l'inquiet, le joueur, le brun, le faible, le
/// bagarreur.
pub const NAMES: [&str; 7] = ["futsū", "namake", "shinpai", "yancha", "chairo", "yowamushi", "kenkadori"];

/// Ce qu'il fait, dans son etat visible : assis, il mange, couche sur le dos, il roule, il eternue, il a peur de
/// l'orage.
pub const SIT: i16 = 8;
pub const EAT: i16 = 16;
pub const LIE: i16 = 32;
pub const ROLL: i16 = 64;
pub const SNEEZE: i16 = 128;
pub const SCARED: i16 = 256;

pub fn recessive(g: u8) -> bool {
    matches!(g, BROWN | WEAK)
}

/// Le caractere qui se montre.
pub fn shown(main: u8, hidden: u8) -> u8 {
    if recessive(main) && main != hidden {
        NORMAL
    } else {
        main.min(AGGRESSIVE)
    }
}

/// Un gene tire au sort sur seize (Gene.getRandom) : paresseux, inquiet, joueur, bagarreur un sur seize chacun,
/// faible cinq, brun deux, commun cinq.
pub fn random(roll16: u32) -> u8 {
    match roll16 {
        0 => LAZY,
        1 => WORRIED,
        2 => PLAYFUL,
        4 => AGGRESSIVE,
        r if r < 9 => WEAK,
        9 | 10 => BROWN,
        _ => NORMAL,
    }
}

pub fn pack(main: u8, hidden: u8) -> u8 {
    (main & 7) | ((hidden & 7) << 3)
}

pub fn main(v: u8) -> u8 {
    (v & 7).min(AGGRESSIVE)
}

pub fn hidden(v: u8) -> u8 {
    ((v >> 3) & 7).min(AGGRESSIVE)
}

/// Les genes d'un petit (setGeneFromParents) : un gene de chaque parent, tire au hasard parmi ses deux, le
/// principal venant de l'un ou de l'autre ; chacun mute une fois sur 32. `roll(n)` tire un entier de 0 a n - 1.
pub fn child(a: u8, b: u8, mut roll: impl FnMut(u32) -> u32) -> u8 {
    let one = |v: u8, roll: &mut dyn FnMut(u32) -> u32| if roll(2) == 0 { main(v) } else { hidden(v) };
    let (mut m, mut h) = if roll(2) == 0 { (one(a, &mut roll), one(b, &mut roll)) } else { (one(b, &mut roll), one(a, &mut roll)) };
    if roll(32) == 0 {
        m = random(roll(16));
    }
    if roll(32) == 0 {
        h = random(roll(16));
    }
    pack(m, h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genes() {
        assert_eq!(shown(BROWN, NORMAL), NORMAL);
        assert_eq!(shown(BROWN, BROWN), BROWN);
        assert_eq!(shown(LAZY, WEAK), LAZY);
        let counts = (0..16).fold([0; 7], |mut c, r| {
            c[random(r) as usize] += 1;
            c
        });
        assert_eq!(counts, [5, 1, 1, 1, 2, 5, 1]);
        let mut seed = 11u32;
        let mut roll = |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 8) % n
        };
        let v = child(pack(BROWN, BROWN), pack(BROWN, BROWN), &mut roll);
        assert!(main(v) == BROWN || hidden(v) == BROWN);
    }
}
