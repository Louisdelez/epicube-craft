//! Les panneaux kanban et les ema suspendus, comme les panneaux de Minecraft 26.3 (SignBlock, StandingSignBlock,
//! WallSignBlock, CeilingHangingSignBlock, WallHangingSignBlock, SignBlockEntity, SignText, SignRenderer) :
//! - le kanban se dresse sur son pied, tourne vers qui le pose (seize sens), ou se plaque a un mur ; l'ema pend
//!   sous un bloc par deux chaines, ou a une potence plantee dans un mur ;
//! - chacun porte quatre lignes par face, devant et derriere ; une teinture colore la face que l'on regarde,
//!   l'encre de hotaru-ika la fait luire, la poche d'encre l'eteint, la cire de mitsuro la fige pour toujours ;
//! - l'ecrit voyage avec le chunk (`Chunk::text`), sous la forme que donne `Sign::encode`.
//!
//! Le texte est dessine par le client (voir `client::kanban`) ; les regles de pose sont au serveur.
use crate::blocks::B;
use crate::woods;

/// Lignes par face.
pub const LINES: usize = 4;
/// Caracteres gardes par ligne, au plus (le client coupe bien avant, a la largeur du panneau).
pub const MAX_CHARS: usize = 64;
/// La largeur d'une ligne et la hauteur d'un interligne, en points de la police de Minecraft (huit points de
/// haut) : 90 et 10 sur le kanban, 60 et 9 sur l'ema. Et ce que vaut un de ces points, en blocs.
pub const WIDTH: f32 = 90.0;
pub const LINE: f32 = 10.0;
pub const POINT: f32 = 1.0 / 96.0;
pub const EMA_WIDTH: f32 = 60.0;
pub const EMA_LINE: f32 = 9.0;
pub const EMA_POINT: f32 = 0.9 / 64.0;

/// A quelle distance d'un panneau on peut encore l'ecrire (SignBlockEntity.playerIsTooFarAwayToEdit : 8 blocs).
pub const REACH: f64 = 8.0;

/// Une face : ses lignes, la couleur de son encre (une teinture, voir `dyes`) et si elle luit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Side {
    pub lines: [String; LINES],
    pub color: u8,
    pub glow: bool,
}

impl Default for Side {
    fn default() -> Self {
        Side { lines: Default::default(), color: crate::dyes::BLACK, glow: false }
    }
}

impl Side {
    /// La face porte-t-elle un message (SignText.hasMessage) ?
    pub fn written(&self) -> bool {
        self.lines.iter().any(|l| !l.is_empty())
    }
}

/// Un panneau : le devant (0) et le derriere (1), et s'il est cire.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sign {
    pub sides: [Side; 2],
    pub waxed: bool,
}

/// Une ligne telle qu'on la garde : sans caractere de controle, `MAX_CHARS` caracteres au plus.
pub fn clean(line: &str) -> String {
    line.chars().filter(|c| !c.is_control()).take(MAX_CHARS).collect()
}

impl Sign {
    /// L'ecrit tel qu'il voyage : cinq caracteres (la couleur et la lueur de chaque face, la cire), puis les huit
    /// lignes, chacune apres un saut de ligne.
    pub fn encode(&self) -> String {
        let mut out = String::new();
        for side in &self.sides {
            out.push((b'a' + side.color.min(15)) as char);
            out.push(if side.glow { '1' } else { '0' });
        }
        out.push(if self.waxed { '1' } else { '0' });
        for side in &self.sides {
            for line in &side.lines {
                out.push('\n');
                out += &clean(line);
            }
        }
        out
    }

    /// Relit un ecrit ; ce qui manque ou ne se lit pas reste vierge.
    pub fn decode(text: &str) -> Sign {
        let mut sign = Sign::default();
        let mut parts = text.split('\n');
        let head: Vec<char> = parts.next().unwrap_or("").chars().collect();
        for (k, side) in sign.sides.iter_mut().enumerate() {
            if let Some(c) = head.get(k * 2).filter(|c| ('a'..='p').contains(*c)) {
                side.color = *c as u8 - b'a';
            }
            side.glow = head.get(k * 2 + 1) == Some(&'1');
        }
        sign.waxed = head.get(4) == Some(&'1');
        for (k, line) in parts.take(LINES * 2).enumerate() {
            sign.sides[k / LINES].lines[k % LINES] = clean(line);
        }
        sign
    }
}

/// La couleur d'une encre (DyeColor.getTextColor).
pub fn ink_rgb(color: u8) -> u32 {
    [
        0xFFFFFF, 0xFF681F, 0xFF00FF, 0x9AC0CD, 0xFFFF00, 0xBFFF00, 0xFF69B4, 0x808080, 0xD3D3D3, 0x00FFFF, 0xA020F0, 0x0000FF, 0x8B4513, 0x00FF00, 0xFF0000,
        0x000000,
    ][(color & 15) as usize]
}

/// La couleur sombre d'une encre : celle du texte qui ne luit pas, et du lisere de celui qui luit
/// (SignRenderer.getDarkColor : quatre dixiemes de l'encre ; un creme pour le lisere du noir qui luit).
pub fn dark_rgb(color: u8, glow: bool) -> u32 {
    if color & 15 == crate::dyes::BLACK && glow {
        return 0xF0EBCC;
    }
    let c = ink_rgb(color);
    let ch = |shift: u32| (((c >> shift) & 0xFF) as f32 * 0.4) as u32;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

/// Ou regarde la face de devant d'un panneau : son sens sur seize pour le kanban debout et l'ema pendu (0 vers +z,
/// en tournant vers +x), la face de son mur pour le kanban plaque, celle de sa potence pour l'ema d'un mur. Un
/// angle, comme celui du regard d'un joueur.
pub fn yaw(b: B, m: u8) -> f64 {
    match woods::form(b) {
        Some(woods::WALL_SIGN | woods::WALL_EMA) => {
            let d = crate::signal::DIRS4[(m & 3) as usize];
            (d[0] as f64).atan2(d[2] as f64)
        }
        _ => (m & 15) as f64 * std::f64::consts::TAU / 16.0,
    }
}

/// Le sens sur seize ramene au plus proche des quatre sens droits (un ema pendu sous un bloc plein).
pub fn square(rotation: u8) -> u8 {
    ((rotation + 2) / 4 * 4) & 15
}

/// L'axe que suit la planche d'un panneau aux quatre sens droits : 0 quand elle s'etend d'est en ouest (elle
/// regarde vers z), 1 du nord au sud ; rien pour un panneau tourne en biais.
pub fn axis(b: B, m: u8) -> Option<u8> {
    match woods::form(b)? {
        woods::WALL_SIGN | woods::WALL_EMA => Some((crate::signal::DIRS4[(m & 3) as usize][0] != 0) as u8),
        woods::SIGN | woods::EMA if m & 3 == 0 => Some((m & 15) / 4 % 2),
        _ => None,
    }
}

/// Le joueur en `eye` regarde-t-il le devant du panneau pose en `cell` (SignBlock.isFacingFrontText) ? Le kanban
/// plaque a son mur se juge depuis sa planche, a sept seiziemes du milieu de sa case.
pub fn faces_front(b: B, m: u8, cell: [i32; 3], eye: [f64; 3]) -> bool {
    let facing = yaw(b, m);
    let back = if woods::form(b) == Some(woods::WALL_SIGN) { 0.4375 } else { 0.0 };
    let center = [cell[0] as f64 + 0.5 - facing.sin() * back, cell[2] as f64 + 0.5 - facing.cos() * back];
    let to = (eye[0] - center[0]).atan2(eye[2] - center[1]);
    let turn = (to - facing + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
    turn.abs() <= std::f64::consts::FRAC_PI_2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dyes;

    #[test]
    fn a_sign_reads_back_as_written() {
        let mut s = Sign::default();
        assert_eq!(s.encode(), "p0p00\n\n\n\n\n\n\n\n");
        assert_eq!(Sign::decode(&s.encode()), s);
        s.sides[0].lines = ["Maison de thé".into(), "".into(), "ouverte".into(), "→ 茶".into()];
        s.sides[0].color = dyes::RED;
        s.sides[1].lines[3] = "derrière".into();
        s.sides[1].glow = true;
        s.waxed = true;
        let text = s.encode();
        assert!(text.starts_with("o0p11\nMaison de thé\n\nouverte\n"));
        assert_eq!(Sign::decode(&text), s);
        assert!(s.sides[0].written() && s.sides[1].written() && !Sign::default().sides[0].written());
        // Un ecrit abime ou vide : un panneau vierge, a l'encre noire.
        assert_eq!(Sign::decode(""), Sign::default());
        assert_eq!(Sign::decode("zz"), Sign::default());
        assert_eq!(Sign::decode("a1").sides[0], Side { color: dyes::WHITE, glow: true, ..Default::default() });
        // Les lignes sont nettoyees et bornees.
        assert_eq!(clean("a\tb\u{7}c"), "abc");
        assert_eq!(clean(&"x".repeat(200)).len(), MAX_CHARS);
        let long = format!("p0p00\n{}\nfin", "é".repeat(100));
        assert_eq!((Sign::decode(&long).sides[0].lines[0].chars().count(), Sign::decode(&long).sides[0].lines[1].as_str()), (MAX_CHARS, "fin"));
    }

    #[test]
    fn inks_and_their_dark_shade() {
        assert_eq!((ink_rgb(dyes::BLACK), ink_rgb(dyes::WHITE), ink_rgb(dyes::RED), ink_rgb(dyes::ORANGE)), (0, 0xFFFFFF, 0xFF0000, 0xFF681F));
        // Sans lueur : quatre dixiemes de l'encre. Le noir qui luit prend un lisere creme.
        assert_eq!((dark_rgb(dyes::WHITE, false), dark_rgb(dyes::RED, true), dark_rgb(dyes::BLACK, false), dark_rgb(dyes::BLACK, true)), (0x666666, 0x660000, 0, 0xF0EBCC));
    }

    #[test]
    fn where_a_sign_looks() {
        use std::f64::consts::{FRAC_PI_2, PI};
        let (stand, wall, ema, wall_ema) = (woods::sign(woods::SUGI), woods::wall_sign(woods::SUGI), woods::ema(woods::SUGI), woods::wall_ema(woods::SUGI));
        assert!((yaw(stand, 0)).abs() < 1e-9 && (yaw(stand, 4) - FRAC_PI_2).abs() < 1e-9 && (yaw(ema, 8 | woods::EMA_MIDDLE) - PI).abs() < 1e-9);
        // DIRS4 : +x, -x, +z, -z.
        assert!((yaw(wall, 0) - FRAC_PI_2).abs() < 1e-9 && (yaw(wall, 2)).abs() < 1e-9 && (yaw(wall_ema, 3) - PI).abs() < 1e-9);
        assert_eq!((square(0), square(1), square(2), square(5), square(14), square(15)), (0, 0, 4, 4, 0, 0));
        assert_eq!((axis(stand, 0), axis(stand, 4), axis(stand, 8), axis(stand, 3), axis(wall, 0), axis(wall_ema, 2)), (Some(0), Some(1), Some(0), None, Some(1), Some(0)));
        // Devant un kanban tourne vers +z : au sud de lui (z plus grand) on lit le devant, au nord le derriere.
        let cell = [10, 64, 10];
        assert!(faces_front(stand, 0, cell, [10.5, 65.0, 13.0]) && !faces_front(stand, 0, cell, [10.5, 65.0, 8.0]));
        assert!(faces_front(stand, 0, cell, [13.0, 65.0, 10.6]) && !faces_front(stand, 0, cell, [13.0, 65.0, 10.4]));
        // Le kanban plaque (il regarde vers +x, son mur a l'ouest) : sa planche est a l'ouest de sa case.
        assert!(faces_front(wall, 0, cell, [10.2, 65.0, 10.5]) && !faces_front(wall, 0, cell, [10.0, 65.0, 10.5]));
    }
}
