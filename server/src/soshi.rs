//! Les livres qu'on ecrit (les regles dans `shared::soshi`) : le serveur garde leurs contenus, sous leur cle, dans
//! `livres.bin` a cote du monde ; il ouvre le livre tenu, recoit les pages ecrites et la signature, et nomme les
//! soshi aupres de qui en porte.
use super::*;
use shared::items::{WRITABLE_BOOK, WRITTEN_BOOK};
use shared::soshi::{self, Book};

/// Le fichier des livres, a cote du monde.
const FILE: &str = "livres.bin";

/// Les livres gardes dans la sauvegarde (aucun si elle n'en a pas, ou s'il est illisible).
pub(crate) fn load(dir: &Option<PathBuf>) -> HashMap<u64, Book> {
    let Some(data) = dir.as_ref().and_then(|d| std::fs::read(d.join(FILE)).ok()) else { return HashMap::new() };
    bincode::deserialize::<Vec<(u64, Book)>>(&data).map(|v| v.into_iter().collect()).unwrap_or_default()
}

/// Les titres des soshi parmi `stacks` que le client ne connait pas encore : il les recoit.
pub(crate) fn tell_titles<'a>(books: &HashMap<u64, Book>, c: &mut Client, stacks: impl Iterator<Item = &'a Slot>) {
    for st in stacks.flatten().filter(|s| s.id == WRITTEN_BOOK) {
        let key = soshi::content(st.art);
        if let Some(b) = books.get(&key).filter(|_| c.titles.insert(key)) {
            c.send(ServerMsg::BookTitle { key, title: b.title.clone(), author: b.author.clone() });
        }
    }
}

impl Server {
    /// Ecrit les livres a cote du monde.
    pub(crate) fn save_books(&self) {
        let Some(dir) = &self.save_dir else { return };
        let list: Vec<(&u64, &Book)> = self.books.iter().collect();
        if let Ok(body) = bincode::serialize(&list) {
            if let Err(e) = disque::ecrire_en_gardant(&dir.join(FILE), &body) {
                eprintln!("Echec de la sauvegarde des livres : {e}");
            }
        }
    }

    /// Range un contenu et rend sa cle.
    fn keep_book(&mut self, book: Book) -> u64 {
        let key = soshi::key(&book);
        self.books.entry(key).or_insert(book);
        key
    }

    /// Le clic droit avec un livre ecrit en main : le cahier s'ouvre pour qu'on y ecrive, le soshi pour qu'on le
    /// lise (WritableBookItem.use, WrittenBookItem.use).
    pub(crate) fn book_open(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| soshi::is_writing(s.id)) else { return false };
        let key = soshi::content(st.art);
        let mut book = self.books.get(&key).cloned().unwrap_or_default();
        // Le cahier montre qui le signerait.
        if st.id == WRITABLE_BOOK {
            book.author = c.name.clone();
        }
        c.reading = Some(st.art);
        c.send(ServerMsg::OpenBook { book, written: st.id == WRITTEN_BOOK, generation: soshi::generation(st.art), lectern: None, page: 0 });
        true
    }

    /// Le cahier refermé : ses pages, et sa signature s'il en porte une (ServerboundEditBookPacket). Le cahier est
    /// celui que le joueur a ouvert, dans sa main ou dans l'autre.
    pub(crate) fn book_edit(&mut self, id: u32, pages: Vec<String>, title: Option<String>) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(opened) = c.reading.take() else { return };
        let author = c.name.clone();
        let mine = |s: &Slot| s.is_some_and(|s| s.id == WRITABLE_BOOK && s.art == opened);
        let main = mine(&c.inv[c.sel]);
        if !main && !mine(&c.offhand) {
            return;
        }
        let pages = soshi::clean_pages(&pages);
        let signed = title.as_deref().and_then(soshi::clean_title);
        if title.is_some() && signed.is_none() {
            return;
        }
        let st = match signed {
            Some(title) => {
                let key = self.keep_book(Book { title, author, pages });
                Stack { art: soshi::with_generation(key, 0), ..Stack::new(WRITTEN_BOOK, 1) }
            }
            None if pages.iter().all(String::is_empty) => Stack::new(WRITABLE_BOOK, 1),
            None => Stack { art: self.keep_book(Book { pages, ..Default::default() }), ..Stack::new(WRITABLE_BOOK, 1) },
        };
        let Some(c) = self.clients.get_mut(&id) else { return };
        if main {
            c.inv[c.sel] = Some(st);
        } else {
            c.offhand = Some(st);
        }
        c.inv_dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// D8f : le cahier s'ouvre, garde ses pages, se signe ; le soshi porte son titre et son auteur, se recopie a
    /// l'etabli ; les livres survivent a la sauvegarde.
    #[test]
    fn a_book_is_written_signed_and_copied() {
        let dir = std::env::temp_dir().join(format!("epicube-livres-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut srv = Server::new(7, Some(dir.clone()));
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 6.5]);
        cl.ready = true;
        cl.name = "Sei".into();
        cl.inv[0] = Some(Stack::new(WRITABLE_BOOK, 1));
        srv.clients.insert(1, cl);
        // Ouvert vide, puis deux pages ecrites : le cahier les garde.
        srv.use_item(1, None);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::OpenBook { written: false, ref book, .. } if book.pages.is_empty())));
        srv.on_msg(1, ClientMsg::BookEdit { pages: vec!["haru".into(), "natsu\u{7}".into()], title: None });
        let st = srv.clients[&1].inv[0].unwrap();
        assert_eq!((st.id, srv.books[&st.art].pages.clone()), (WRITABLE_BOOK, vec!["haru".to_string(), "natsu".to_string()]));
        // Sans l'avoir rouvert, rien ne change ; rouvert, il montre ses pages.
        srv.on_msg(1, ClientMsg::BookEdit { pages: vec![], title: Some("X".into()) });
        assert_eq!(srv.clients[&1].inv[0].unwrap().id, WRITABLE_BOOK);
        srv.use_item(1, None);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::OpenBook { ref book, .. } if book.pages.len() == 2)));
        // Un titre vide est refuse ; un vrai titre signe le livre, de l'auteur.
        srv.on_msg(1, ClientMsg::BookEdit { pages: vec!["haru".into()], title: Some("   ".into()) });
        assert_eq!(srv.clients[&1].inv[0].unwrap().id, WRITABLE_BOOK);
        srv.use_item(1, None);
        srv.on_msg(1, ClientMsg::BookEdit { pages: vec!["haru".into(), "aki".into()], title: Some(" Shiki ".into()) });
        let signed = srv.clients[&1].inv[0].unwrap();
        assert_eq!((signed.id, soshi::generation(signed.art)), (WRITTEN_BOOK, 0));
        let book = srv.books[&soshi::content(signed.art)].clone();
        assert_eq!((book.title.as_str(), book.author.as_str(), book.pages.len()), ("Shiki", "Sei", 2));
        srv.tick();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::BookTitle { ref title, ref author, .. } if title == "Shiki" && author == "Sei")));
        // Le soshi se lit, ne s'ecrit plus.
        srv.use_item(1, None);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::OpenBook { written: true, generation: 0, .. })));
        srv.on_msg(1, ClientMsg::BookEdit { pages: vec!["autre".into()], title: None });
        assert_eq!(srv.clients[&1].inv[0], Some(signed));
        // A l'etabli, avec deux cahiers : deux copies de l'original, et l'original reste dans la grille.
        let c = srv.clients.get_mut(&1).unwrap();
        c.window = Win::Table;
        c.craft[0] = c.inv[0].take();
        c.craft[1] = Some(Stack::new(WRITABLE_BOOK, 1));
        c.craft[2] = Some(Stack::new(WRITABLE_BOOK, 1));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::CraftOut, right: false, shift: false });
        let c = &srv.clients[&1];
        assert_eq!(c.cursor.map(|s| (s.id, s.n, soshi::generation(s.art))), Some((WRITTEN_BOOK, 2, 1)));
        assert_eq!((c.craft[0], c.craft[1], c.craft[2]), (Some(signed), None, None));
        // Sauve puis relu.
        srv.save_books();
        assert_eq!(load(&Some(dir.clone()))[&soshi::content(signed.art)], book);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
