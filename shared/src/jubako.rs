//! Le jūbako, la boite laquee a couvercle (la boite de shulker de Minecraft 26.3, ShulkerBoxBlock) : 27 cases qui
//! restent dedans quand on la casse. Dix-sept blocs : le jūbako nu, mauve nacre comme la coquille de sazae, et ses
//! seize teintures.
//! - Il se fabrique d'un coffre tansu entre deux coquilles de sazae (l'une dessus, l'autre dessous) ; un jūbako et
//!   une teinture en font un jūbako de sa couleur, contenu compris (ShulkerBoxColoring) ; le kama plein d'eau le
//!   rend nu (CauldronInteraction.SHULKER_BOX).
//! - Pose, il regarde vers la face ou on l'a pose (meta : bits 0-2 la face, celles de `blocks::tile` ; bit 3
//!   ouvert). Son couvercle s'ouvre de ce cote ; un bloc qui l'y gene l'empeche de s'ouvrir.
//! - Casse (a la main, par une explosion, par un poussoir), il tombe en objet avec tout son contenu ; en creatif,
//!   seulement s'il n'est pas vide. Le contenu d'un jūbako-objet est garde par le serveur sous la cle que porte son
//!   `art` (voir `key`) ; 0 : vide.
//! - On ne met pas un jūbako dans un jūbako. Un jūbako-objet ne s'empile pas.
use crate::blocks::{Shape, B, RYU_TAMA};
use crate::items::{Id, Slot};

/// Le jūbako nu, puis ses seize teintures (dans l'ordre de `dyes`).
pub const START: B = RYU_TAMA + 1;
pub const END: B = START + 17;
/// Le couvercle ouvert (bit 3 de la meta).
pub const OPEN: u8 = 8;

/// Un jūbako, nu ou teint.
pub fn is(b: B) -> bool {
    (START..END).contains(&b)
}

/// Un jūbako-objet.
pub fn is_item(id: Id) -> bool {
    is(id as B)
}

/// Le jūbako de cette teinture (None : nu).
pub fn block(color: Option<u8>) -> B {
    match color {
        Some(c) => START + 1 + (c & 15) as B,
        None => START,
    }
}

/// Sa teinture (None : nu).
pub fn color(b: B) -> Option<u8> {
    (is(b) && b != START).then(|| (b - START - 1) as u8)
}

/// La face (de 0 a 5, celles de `blocks::tile`) vers laquelle il s'ouvre.
pub fn face(m: u8) -> usize {
    ((m & 7) as usize).min(5)
}

/// Sa meta : la face, ouvert ou non.
pub fn meta(face: u8, open: bool) -> u8 {
    face.min(5) | if open { OPEN } else { 0 }
}

/// Son nom.
pub fn name(b: B) -> String {
    match color(b) {
        Some(c) => format!("Jūbako {}", crate::dyes::MASC[c as usize]),
        None => "Jūbako".to_string(),
    }
}

/// La forme du jūbako : un modele (voir `boxes`).
pub fn shape() -> Shape {
    Shape::Model
}

/// Ses boites, en seiziemes : le corps, en retrait d'un pixel, et le couvercle qui le coiffe, souleve d'un
/// demi-bloc quand il est ouvert ; tournes vers sa face. Pour les corps : le bloc entier, et le demi-bloc du
/// couvercle souleve quand il est ouvert (ShulkerBoxBlockEntity.getBoundingBox).
pub fn boxes(m: u8, collide: bool) -> Vec<[f32; 6]> {
    let px = |b: [f32; 6]| b.map(|v| v / 16.0);
    if collide {
        return vec![open_box(m, if m & OPEN != 0 { 1.0 } else { 0.0 })];
    }
    let lift = if m & OPEN != 0 { 8.0 } else { 0.0 };
    let up = crate::signal::DIRS6[face(m)];
    [px([1.0, 0.0, 1.0, 15.0, 10.0, 15.0]), px([0.0, 4.0 + lift, 0.0, 16.0, 16.0 + lift, 16.0])].into_iter().map(|b| crate::copper::pointing(b, up)).collect()
}

/// G42 : sa boite pleine quand le couvercle est ouvert de `progress` (0 a 1) : le bloc, allonge vers sa face de
/// la moitie de `progress`.
pub fn open_box(m: u8, progress: f32) -> [f32; 6] {
    let d = crate::signal::DIRS6[face(m)];
    let mut b = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    for k in 0..3 {
        if d[k] > 0 {
            b[k + 3] += 0.5 * progress;
        } else if d[k] < 0 {
            b[k] -= 0.5 * progress;
        }
    }
    b
}

/// G42 : le couvercle s'ouvre ou se ferme d'un dixieme par tick (ShulkerBoxBlockEntity.updateAnimation) ; en
/// s'ouvrant, il monte d'un demi-bloc en tournant de trois quarts de tour (ShulkerBoxRenderer).
pub const LID_STEP: f32 = 0.1;
pub const LID_TURN: f32 = 270.0;

/// La cle d'un contenu, a porter dans l'`art` de l'objet : 0 s'il est vide.
pub fn key(slots: &[Slot]) -> u64 {
    if slots.iter().all(|s| s.is_none()) {
        return 0;
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in format!("{slots:?}").bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;

    /// D13e : dix-sept jūbako ; la cle d'un contenu ; le couvercle tourne vers sa face et se souleve ouvert.
    #[test]
    fn the_jubako_blocks() {
        assert_eq!(END - START, 17);
        assert_eq!((color(START), color(block(Some(crate::dyes::RED)))), (None, Some(crate::dyes::RED)));
        assert!(is(block(Some(15))) && !is(END) && !is(RYU_TAMA));
        assert_eq!(name(block(Some(crate::dyes::RED))), "Jūbako rouge");
        let mut slots: Vec<Slot> = vec![None; 27];
        assert_eq!(key(&slots), 0);
        slots[3] = Some(Stack::new(crate::items::DIAMOND, 5));
        let k = key(&slots);
        assert!(k != 0 && k == key(&slots.clone()));
        slots[3] = Some(Stack::new(crate::items::DIAMOND, 6));
        assert_ne!(key(&slots), k);
        // Pose au sol, le couvercle en haut ; ouvert, il monte d'un demi-bloc ; tourne vers l'est, il est a l'est.
        let closed = boxes(meta(2, false), false);
        assert_eq!(closed[1][4], 1.0);
        assert_eq!(boxes(meta(2, true), false)[1][4], 1.5);
        let east = boxes(meta(0, true), false);
        assert!(east[1][3] > 1.0 && east[1][1] >= 0.0);
        assert_eq!(boxes(meta(3, false), true), vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]);
        // G42 : ouvert, sa boite pleine s'allonge d'un demi-bloc vers sa face.
        assert_eq!(boxes(meta(2, true), true), vec![[0.0, 0.0, 0.0, 1.0, 1.5, 1.0]]);
        assert_eq!(boxes(meta(1, true), true), vec![[-0.5, 0.0, 0.0, 1.0, 1.0, 1.0]]);
    }
}
