//! Le nettaigyo, le poisson tropical (TropicalFish de Minecraft 26.3) :
//! - deux formes (la petite, fuselee ; la grande, haute comme un disque), six motifs chacune, seize couleurs de
//!   fond et seize de motif : 3 072 robes ;
//! - neuf fois sur dix, un banc qui nait prend l'une des 22 robes communes (COMMON_VARIANTS), sinon une robe tiree
//!   au hasard ; tout le banc la partage ;
//! - le seau qui le prend garde sa robe, et la dit : le nom de l'espece pour une robe commune, sinon ses couleurs et
//!   son motif.
//!
//! La robe tient en douze bits : la forme (bit 0), le motif (bits 1 a 3), le fond (bits 4 a 7), le motif (bits 8 a
//! 11).
use crate::dyes::*;

pub fn pack(shape: u8, pattern: u8, base: u8, color: u8) -> u16 {
    (shape as u16 & 1) | ((pattern as u16 % 6) << 1) | ((base as u16 & 15) << 4) | ((color as u16 & 15) << 8)
}

pub fn shape(robe: u16) -> u8 {
    (robe & 1) as u8
}

pub fn pattern(robe: u16) -> u8 {
    (((robe >> 1) & 7) as u8).min(5)
}

pub fn base(robe: u16) -> u8 {
    ((robe >> 4) & 15) as u8
}

pub fn color(robe: u16) -> u8 {
    ((robe >> 8) & 15) as u8
}

/// Les motifs, par forme : la petite (kob, sunstreak, snooper, dasher, brinely, spotty), la grande (flopper,
/// stripey, glitter, blockfish, betty, clayfish).
pub const PATTERNS: [[&str; 6]; 2] = [["mon", "nami", "kasuri", "shima", "hikari", "mizutama"], ["hire", "tatejima", "kirameki", "ichimatsu", "yokojima", "tsuchi"]];

/// Les 22 robes communes (TropicalFish.COMMON_VARIANTS), dans leur ordre, et le nom de leur espece.
pub const COMMON: [(u8, u8, u8, u8, &str); 22] = [
    (1, 1, ORANGE, GRAY, "Hanadai"),
    (1, 0, GRAY, GRAY, "Kurohagi"),
    (1, 0, GRAY, BLUE, "Nanyohagi"),
    (1, 5, WHITE, GRAY, "Chochouo"),
    (0, 1, BLUE, GRAY, "Shikurido"),
    (0, 0, ORANGE, WHITE, "Kumanomi"),
    (0, 5, PINK, LIGHT_BLUE, "Beta"),
    (1, 3, PURPLE, YELLOW, "Mejinadai"),
    (1, 5, WHITE, RED, "Fuedai"),
    (0, 5, WHITE, YELLOW, "Himeji"),
    (1, 2, WHITE, GRAY, "Tsunodashi"),
    (1, 5, WHITE, ORANGE, "Torayatsuko"),
    (0, 3, CYAN, PINK, "Budai"),
    (0, 4, LIME, LIGHT_BLUE, "Kinchakudai"),
    (1, 4, RED, WHITE, "Akashikurido"),
    (0, 2, GRAY, RED, "Kuchibeni-gimpo"),
    (1, 3, RED, WHITE, "Akahata"),
    (1, 0, WHITE, YELLOW, "Itohiki"),
    (0, 0, RED, WHITE, "Hamakumanomi"),
    (0, 1, GRAY, WHITE, "Mongarakawahagi"),
    (0, 3, CYAN, YELLOW, "Kibire-budai"),
    (1, 0, YELLOW, YELLOW, "Kiiro-hagi"),
];

pub fn common(k: usize) -> u16 {
    let (s, p, b, c, _) = COMMON[k % COMMON.len()];
    pack(s, p, b, c)
}

/// La robe d'un banc qui nait : commune neuf fois sur dix, sinon au hasard. `roll` tire un entier de 0 a n - 1.
pub fn spawn_robe(mut roll: impl FnMut(u32) -> u32) -> u16 {
    if roll(10) < 9 {
        common(roll(COMMON.len() as u32) as usize)
    } else {
        pack(roll(2) as u8, roll(6) as u8, roll(16) as u8, roll(16) as u8)
    }
}

/// Les couleurs, en adjectifs.
const COLORS: [&str; 16] = ["blanc", "orange", "magenta", "bleu clair", "jaune", "vert clair", "rose", "gris", "gris clair", "cyan", "violet", "bleu", "brun", "vert", "rouge", "noir"];

/// Ce que dit le seau d'une robe : l'espece d'une robe commune, sinon « Mon orange et blanc ».
pub fn describe(robe: u16) -> String {
    let (s, p, b, c) = (shape(robe), pattern(robe), base(robe), color(robe));
    if let Some(e) = COMMON.iter().find(|e| (e.0, e.1, e.2, e.3) == (s, p, b, c)) {
        return e.4.to_string();
    }
    let name = PATTERNS[s as usize][p as usize];
    let mut cap = name.chars();
    let first = cap.next().map(|ch| ch.to_uppercase().collect::<String>()).unwrap_or_default();
    if b == c {
        format!("{first}{} {}", cap.as_str(), COLORS[b as usize])
    } else {
        format!("{first}{} {} et {}", cap.as_str(), COLORS[b as usize], COLORS[c as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn robes_pack_and_name() {
        let r = pack(1, 4, RED, WHITE);
        assert_eq!((shape(r), pattern(r), base(r), color(r)), (1, 4, RED, WHITE));
        assert!(r < 1 << 12);
        assert_eq!(describe(common(5)), "Kumanomi");
        assert_eq!(describe(pack(0, 3, ORANGE, BLACK)), "Shima orange et noir");
        // Neuf bancs sur dix portent une robe commune.
        let mut seed = 7u32;
        let mut roll = |n: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            (seed >> 8) % n
        };
        let commons = (0..2000)
            .filter(|_| {
                let r = spawn_robe(&mut roll);
                (0..22).map(common).any(|c| c == r)
            })
            .count();
        assert!((1700..1900).contains(&commons), "{commons}");
    }
}
