//! Le shodana, la bibliotheque sculptee (la chiseled bookshelf de Minecraft 26.3 : ChiseledBookShelfBlock,
//! ChiseledBookShelfBlockEntity) :
//! - tournee vers qui la pose ; six cases en facade, trois en haut et trois en bas, de gauche a droite pour qui la
//!   regarde (larges de six, cinq et cinq seiziemes) ;
//! - viser une case vide avec un livre l'y range (un seul) ; viser une case pleine, la main vide ou non, rend son
//!   livre ; les livres sont le livre, le makimono (le livre enchante), le cahier et fude et le soshi ;
//! - les tremies y rangent un livre dans la premiere case vide et en tirent ;
//! - une balance lit la derniere case touchee (de 1 a 6 ; 0 tant qu'on n'en a touche aucune) ;
//! - elle ne compte pas pour l'autel d'enchantement.
//!
//! Meta : bits 0 a 5, les cases pleines (ce qui se voit) ; bits 6 et 7, le sens de sa facade (`DIRS4`). Le
//! contenu est un conteneur de six cases (`World::chests`) ; la derniere case touchee, plus un, est sa parure.
use crate::items::{self, Id};
use crate::signal::DIRS4;

pub const SLOTS: usize = 6;

pub fn facing(m: u8) -> usize {
    (m >> 6) as usize
}

pub fn meta(facing: usize, filled: u8) -> u8 {
    ((facing as u8) & 3) << 6 | (filled & 63)
}

pub fn filled(m: u8) -> u8 {
    m & 63
}

/// Un livre qu'elle accepte (l'etiquette `bookshelf_books`).
pub fn is_book(id: Id) -> bool {
    matches!(id, items::BOOK | items::MAKIMONO | items::WRITABLE_BOOK | items::WRITTEN_BOOK)
}

/// La case visee en `local` (le point touche, en blocs depuis le coin de la case) sur sa facade
/// (ChiseledBookShelfBlock.getHitSlot) : la rangee du haut au-dessus de la moitie ; de gauche a droite, des parts de
/// six, cinq et cinq seiziemes.
pub fn slot_at(m: u8, local: [f64; 3]) -> usize {
    let f = DIRS4[facing(m)];
    // La droite de qui regarde la facade.
    let r = [f[2], 0, -f[0]];
    let x = 0.5 + (local[0] - 0.5) * r[0] as f64 + (local[2] - 0.5) * r[2] as f64;
    let col = if x < 0.375 {
        0
    } else if x < 0.6875 {
        1
    } else {
        2
    };
    let row = if local[1] >= 0.5 { 0 } else { 1 };
    col + row * 3
}

/// Les cases pleines d'un contenu (bit `k` pour la case `k`).
pub fn mask(slots: &[items::Slot]) -> u8 {
    slots.iter().take(SLOTS).enumerate().filter(|(_, s)| s.is_some()).fold(0, |m, (k, _)| m | 1 << k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;

    #[test]
    fn slots_are_read_from_the_viewers_left() {
        // Facade vers -z (indice 3) : qui la regarde, tourne vers +z, a sa droite vers -x ; la case 0 (sa gauche) est
        // du cote +x.
        let m = meta(3, 0);
        assert_eq!(slot_at(m, [0.9, 0.8, 0.0]), 0);
        assert_eq!(slot_at(m, [0.5, 0.8, 0.0]), 1);
        assert_eq!(slot_at(m, [0.1, 0.2, 0.0]), 5);
        // Facade vers +z : la case 0 est du cote -x.
        let m = meta(2, 0);
        assert_eq!(slot_at(m, [0.1, 0.8, 1.0]), 0);
        assert_eq!(slot_at(m, [0.9, 0.2, 1.0]), 5);
        // Les parts : six, cinq, cinq seiziemes.
        assert_eq!(slot_at(m, [5.9 / 16.0, 0.8, 1.0]), 0);
        assert_eq!(slot_at(m, [6.1 / 16.0, 0.8, 1.0]), 1);
        assert_eq!(slot_at(m, [11.1 / 16.0, 0.8, 1.0]), 2);
        let book = Some(Stack::new(items::BOOK, 1));
        assert_eq!(mask(&[book, None, book, None, None, book]), 0b100101);
        assert_eq!((facing(meta(3, 0b101)), filled(meta(3, 0b101))), (3, 0b101));
        assert!(is_book(items::MAKIMONO) && !is_book(items::WASHI));
    }
}
