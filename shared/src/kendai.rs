//! Le kendai, le pupitre (le lectern de Minecraft 26.3 : LecternBlock, LecternBlockEntity, LecternMenu) :
//! - tourne vers qui le pose ; un cahier ou un soshi tenu s'y pose d'un clic droit (un seul, qui quitte la main) ;
//! - un clic droit sur le pupitre garni ouvre son livre : on le lit, on tourne ses pages, on le prend ;
//! - tourner une page le fait battre : il donne 15 pendant deux ticks autour de lui, et charge fortement le bloc
//!   qui le porte ;
//! - une balance lit sa page : 1 sur la premiere, 15 sur la derniere, en proportion entre les deux (15 pour un
//!   livre d'une page) ; 0 sans livre ;
//! - casse, il rend son livre.
//!
//! Meta : bits 0 et 1, le sens de son pupitre (`DIRS4`, vers qui le lit) ; bit 2, le livre pose ; bit 3, le
//! battement. Le livre est un conteneur d'une case (`World::chests`), la page ouverte sa parure.
pub const BOOK: u8 = 4;
pub const POWERED: u8 = 8;
/// Le battement dure deux ticks (LecternBlock.signalPageChange).
pub const PULSE: u64 = 2;

pub fn facing(m: u8) -> usize {
    (m & 3) as usize
}

pub fn meta(facing: usize, book: bool, powered: bool) -> u8 {
    (facing as u8 & 3) | if book { BOOK } else { 0 } | if powered { POWERED } else { 0 }
}

pub fn has_book(m: u8) -> bool {
    m & BOOK != 0
}

/// Ce que lit une balance (LecternBlockEntity.getRedstoneSignal) : la page ouverte, parmi `pages`.
pub fn signal(page: usize, pages: usize) -> u8 {
    let f = if pages > 1 { page as f32 / (pages - 1) as f32 } else { 1.0 };
    (f * 14.0).floor() as u8 + 1
}

/// Ses boites, en seiziemes : le socle, le pied, la tablette (LecternBlock.SHAPE_COLLISION : on se tient dessus a
/// quinze seiziemes).
pub const BOXES: [[f32; 6]; 3] = [[0.0, 0.0, 0.0, 16.0, 2.0, 16.0], [4.0, 2.0, 4.0, 12.0, 13.0, 12.0], [0.0, 13.0, 0.0, 16.0, 15.0, 16.0]];

/// Le livre ouvert sur la tablette, plus large qu'haut pour qui le lit.
pub fn book_box(m: u8) -> [f32; 6] {
    if facing(m) < 2 {
        [4.0, 15.0, 1.0, 12.0, 16.0, 15.0]
    } else {
        [1.0, 15.0, 4.0, 15.0, 16.0, 12.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lectern_reads_its_page() {
        assert_eq!((signal(0, 10), signal(9, 10), signal(4, 10)), (1, 15, 7));
        assert_eq!((signal(0, 1), signal(0, 2), signal(1, 2)), (15, 1, 15));
        let m = meta(2, true, false);
        assert!(has_book(m) && m & POWERED == 0 && facing(m) == 2);
        assert!(!has_book(meta(3, false, true)));
    }
}
