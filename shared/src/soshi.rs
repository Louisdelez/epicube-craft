//! Les livres qu'on ecrit (le livre et la plume et le livre signe de Minecraft 26.3 : WritableBookItem,
//! WrittenBookItem, BookEditScreen, BookViewScreen, BookCloningRecipe) :
//! - le cahier et fude (un livre, une poche d'encre, une plume, sans forme) s'ouvre d'un clic droit : on y ecrit
//!   jusqu'a cent pages de 1024 lettres au plus (quatorze lignes de 114 points) ;
//! - on le signe d'un titre (32 lettres au plus, pas vide) : il devient un soshi, que plus personne ne modifie,
//!   signe du nom de son auteur ; il porte son titre pour nom ;
//! - un soshi original ou sa copie se recopie a l'etabli sur des cahiers : autant de copies que de cahiers, d'une
//!   generation de plus (original, copie de l'original, copie d'une copie) ; l'original reste dans la grille ; une
//!   copie de copie ne se recopie plus ;
//! - le cahier tient seul dans sa case, le soshi par seize (les copies identiques s'empilent).
//!
//! Le contenu ne voyage pas avec l'objet : le serveur le range sous une cle (`key`, tiree du contenu, si bien que
//! deux copies partagent la leur), que porte la parure de l'objet, avec la generation dans ses bits hauts.
use crate::items::{Id, Slot, Stack, WRITABLE_BOOK, WRITTEN_BOOK};
use serde::{Deserialize, Serialize};

/// Les bornes d'un livre (WritableBookContent, WrittenBookContent).
pub const MAX_PAGES: usize = 100;
pub const PAGE_CHARS: usize = 1024;
pub const TITLE_CHARS: usize = 32;
/// La page, en points de police : sa largeur, et ses lignes (BookEditScreen : 114 sur 128, des lignes de 9).
pub const PAGE_WIDTH: f32 = 114.0;
pub const PAGE_LINES: usize = 14;
/// Les generations d'un soshi : la parure porte la sienne dans ses bits hauts.
pub const GEN_SHIFT: u32 = 56;
const KEY_MASK: u64 = (1 << 48) - 1;
pub const GENERATIONS: [&str; 4] = ["Original", "Copie de l'original", "Copie d'une copie", "En lambeaux"];

/// Un livre : son titre et son auteur (vides pour un cahier), ses pages.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Book {
    pub title: String,
    pub author: String,
    pub pages: Vec<String>,
}

/// La cle d'un contenu (FNV-1a sur le titre, l'auteur et les pages), jamais nulle.
pub fn key(b: &Book) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |s: &str| {
        for byte in s.bytes().chain([0x1f]) {
            h ^= byte as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&b.title);
    eat(&b.author);
    for p in &b.pages {
        eat(p);
    }
    (h & KEY_MASK).max(1)
}

/// La cle de contenu d'une parure (sans la generation).
pub fn content(art: u64) -> u64 {
    art & KEY_MASK
}

pub fn generation(art: u64) -> u8 {
    ((art >> GEN_SHIFT) & 3) as u8
}

pub fn with_generation(art: u64, g: u8) -> u64 {
    content(art) | (g.min(3) as u64) << GEN_SHIFT
}

/// Un livre ecrit (cahier ou soshi) : ce qu'ouvre un clic droit, ce que prend un pupitre.
pub fn is_writing(id: Id) -> bool {
    matches!(id, WRITABLE_BOOK | WRITTEN_BOOK)
}

/// Une page telle que le serveur la garde : sans caracteres de commande (le retour a la ligne mis a part), 1024
/// lettres au plus.
pub fn clean_page(s: &str) -> String {
    s.chars().filter(|c| *c == '\n' || !c.is_control()).take(PAGE_CHARS).collect()
}

/// Les pages envoyees par un joueur : cent au plus, chacune nettoyee.
pub fn clean_pages(pages: &[String]) -> Vec<String> {
    pages.iter().take(MAX_PAGES).map(|p| clean_page(p)).collect()
}

/// Un titre de signature : sans blancs autour, ni caracteres de commande ; refuse s'il est vide ou trop long.
pub fn clean_title(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty() && t.chars().count() <= TITLE_CHARS && !t.chars().any(char::is_control)).then(|| t.to_string())
}

/// La copie a l'etabli (BookCloningRecipe) : un soshi qui n'est pas une copie de copie et des cahiers ; elle donne
/// autant de copies que de cahiers, d'une generation de plus, et la case du soshi, qui reste.
pub fn copy(grid: &[Slot]) -> Option<(Stack, usize)> {
    let mut original = None;
    let mut blanks = 0u8;
    for (k, s) in grid.iter().enumerate() {
        let Some(s) = s else { continue };
        match s.id {
            WRITTEN_BOOK if original.is_none() => original = Some((*s, k)),
            WRITABLE_BOOK => blanks += 1,
            _ => return None,
        }
    }
    let (book, at) = original?;
    let g = generation(book.art);
    if blanks == 0 || g >= 2 {
        return None;
    }
    Some((Stack { n: blanks, art: with_generation(book.art, g + 1), ..Stack::new(WRITTEN_BOOK, 1) }, at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn books_are_kept_by_content_and_copied_a_generation_down() {
        let b = Book { title: "Haiku".into(), author: "Basho".into(), pages: vec!["furu ike ya".into()] };
        let k = key(&b);
        assert!(k != 0 && k == content(k) && key(&b.clone()) == k);
        assert_ne!(key(&Book { title: "Haiku".into(), ..b.clone() }), key(&Book { title: "Haiku ".into(), ..b.clone() }));
        assert_eq!(generation(with_generation(k, 2)), 2);
        assert_eq!(content(with_generation(k, 2)), k);
        // Le nettoyage : pas de commandes, la fin de ligne gardee, cent pages, des titres de 1 a 32 lettres.
        assert_eq!(clean_page("a\u{7}b\nc"), "ab\nc");
        assert_eq!(clean_page(&"x".repeat(2000)).chars().count(), PAGE_CHARS);
        assert_eq!(clean_pages(&vec![String::new(); 150]).len(), MAX_PAGES);
        assert_eq!(clean_title("  Chroniques  "), Some("Chroniques".into()));
        assert!(clean_title("   ").is_none() && clean_title(&"t".repeat(33)).is_none());
        // La copie : un original et deux cahiers donnent deux copies de l'original ; l'original reste.
        let orig = Stack { art: with_generation(k, 0), ..Stack::new(WRITTEN_BOOK, 1) };
        let blank = Some(Stack::new(WRITABLE_BOOK, 1));
        let grid = [blank, None, Some(orig), None, blank, None, None, None, None];
        let (out, at) = copy(&grid).unwrap();
        assert_eq!((out.id, out.n, generation(out.art), content(out.art), at), (WRITTEN_BOOK, 2, 1, k, 2));
        // Une copie de copie ne se recopie pas ; sans cahier, rien ; un livre nu ne compte pas.
        let twice = Stack { art: with_generation(k, 2), ..orig };
        assert!(copy(&[Some(twice), blank]).is_none());
        assert!(copy(&[Some(orig)]).is_none());
        assert!(copy(&[Some(orig), Some(Stack::new(crate::items::BOOK, 1))]).is_none());
        assert!(crate::craft::result(&grid).is_some_and(|s| s.n == 2) && crate::craft::kept(&grid) == Some(2));
    }
}
