//! Le kendai, le pupitre (LecternBlock.useItemOn, useWithoutItem, LecternMenu ; les regles dans `shared::kendai`) :
//! un livre ecrit s'y pose, s'y lit, s'y prend ; tourner sa page le fait battre, la balance la lit.
use super::*;
use shared::blocks::KENDAI;
use shared::kendai;
use shared::soshi;

/// Le son du kendai (`sound::BOOK`) : un livre pose, un livre pris.
const S_PUT: u8 = 0;
const S_TAKE: u8 = 1;

impl Server {
    /// Le livre pose sur le kendai en `p`, s'il en porte un.
    fn lectern_book(&self, p: [i32; 3]) -> Option<Stack> {
        self.world.get(p).filter(|(b, m)| *b == KENDAI && kendai::has_book(*m))?;
        self.world.chests.get(&p).and_then(|s| s.first().copied().flatten())
    }

    /// Le nombre de pages du livre `st` (au moins une).
    fn pages_of(&self, st: &Stack) -> usize {
        self.books.get(&soshi::content(st.art)).map_or(0, |b| b.pages.len()).max(1)
    }

    /// Le clic droit sur un kendai : nu, il prend le cahier ou le soshi tenu ; garni, il ouvre son livre. Faux s'il
    /// ne se passe rien (nu, sans livre en main).
    pub(crate) fn kendai_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if !kendai::has_book(m) {
            let Some(st) = c.inv[c.sel].filter(|s| soshi::is_writing(s.id)) else { return false };
            if !shared::rules::builds(c.mode) {
                return false;
            }
            let creative = c.mode == shared::rules::CREATIVE;
            self.fit_container(pos, KENDAI);
            if let Some(slots) = self.world.chests.get_mut(&pos) {
                slots[0] = Some(Stack { n: 1, ..st });
            }
            if let Some(c) = self.clients.get_mut(&id) {
                if !creative {
                    c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                }
                c.inv_dirty = true;
            }
            self.world.set(pos, KENDAI, kendai::meta(kendai::facing(m), true, false));
            self.world.set_art(pos, 0);
            self.world.signal_dirty = true;
            self.sound(pos, shared::proto::sound::BOOK, S_PUT);
            return true;
        }
        let Some(st) = self.lectern_book(pos) else { return false };
        let mut book = self.books.get(&soshi::content(st.art)).cloned().unwrap_or_default();
        if book.pages.is_empty() {
            book.pages.push(String::new());
        }
        let page = (self.world.art(pos) as usize).min(book.pages.len() - 1) as u16;
        let Some(c) = self.clients.get_mut(&id) else { return false };
        c.lectern = Some(pos);
        c.send(ServerMsg::OpenBook { book, written: st.id == items::WRITTEN_BOOK, generation: soshi::generation(st.art), lectern: Some(pos), page });
        true
    }

    /// Le kendai que lit le joueur, s'il le lit encore (garni, a portee).
    fn read_lectern(&self, id: u32) -> Option<([i32; 3], Stack)> {
        let p = self.clients.get(&id)?.lectern?;
        let st = self.lectern_book(p)?;
        self.in_reach(id, p).then_some((p, st))
    }

    /// La page tournee au kendai (LecternMenu.clickMenuButton) : elle reste ouverte pour tous, et le pupitre bat.
    pub(crate) fn kendai_page(&mut self, id: u32, page: u16) {
        let Some((p, st)) = self.read_lectern(id) else { return };
        let page = (page as usize).min(self.pages_of(&st) - 1) as u64;
        if self.world.art(p) != page {
            self.world.set_art(p, page);
            if let Some((_, m)) = self.world.get(p) {
                self.lectern_pulse(p, m);
            }
        }
    }

    /// Le livre pris au kendai (LecternMenu : le bouton « Prendre le livre ») : il revient au joueur.
    pub(crate) fn kendai_take(&mut self, id: u32) {
        let Some((p, st)) = self.read_lectern(id) else { return };
        if !self.clients.get(&id).is_some_and(|c| shared::rules::builds(c.mode)) {
            return;
        }
        if let Some(slots) = self.world.chests.get_mut(&p) {
            slots[0] = None;
        }
        let m = self.world.get(p).map_or(0, |x| x.1);
        self.world.set(p, KENDAI, kendai::meta(kendai::facing(m), false, false));
        self.world.set_art(p, 0);
        self.world.signal_dirty = true;
        if let Some(c) = self.clients.get_mut(&id) {
            c.lectern = None;
        }
        self.give(id, st);
        self.sound(p, shared::proto::sound::BOOK, S_TAKE);
    }

    /// Ce que lit une balance au kendai en `q` : sa page, 0 sans livre.
    pub(crate) fn kendai_signal(&self, q: [i32; 3]) -> u8 {
        match self.lectern_book(q) {
            Some(st) => kendai::signal(self.world.art(q) as usize, self.pages_of(&st)),
            None => 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    /// D8g : un soshi pose sur le kendai, ouvert a sa page ; tourner la page le fait battre et change ce que lit la
    /// balance ; pris, il revient ; casse garni, il rend le livre.
    #[test]
    fn the_lectern_holds_a_book_and_beats_with_its_pages() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let at = [8, 301, 8];
        srv.world.set(at, KENDAI, kendai::meta(3, false, false));
        let book = soshi::Book { title: "Shiki".into(), author: "Sei".into(), pages: (0..5).map(|k| format!("page {k}")).collect() };
        let key = soshi::key(&book);
        srv.books.insert(key, book);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 6.5]);
        cl.ready = true;
        cl.inv[0] = Some(Stack { art: key, ..Stack::new(items::WRITTEN_BOOK, 2) });
        srv.clients.insert(1, cl);
        // La main vide sur un kendai nu : rien. Le soshi : pose, un seul.
        srv.use_item(1, Some((at, [8, 301, 7])));
        assert!(kendai::has_book(srv.world.get(at).unwrap().1));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::BOOK, .. })));
        // Garni : il s'ouvre a la premiere page ; la balance lit 1.
        srv.use_item(1, Some((at, [8, 301, 7])));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::OpenBook { lectern: Some(p), page: 0, written: true, .. } if p == at)));
        assert_eq!(srv.kendai_signal(at), 1);
        // La derniere page : 15, et le pupitre bat deux ticks.
        srv.on_msg(1, ClientMsg::LecternPage { page: 40 });
        assert_eq!((srv.world.art(at), srv.kendai_signal(at)), (4, 15));
        assert!(srv.world.get(at).unwrap().1 & kendai::POWERED != 0);
        for _ in 0..4 {
            srv.tick_signal();
        }
        assert_eq!(srv.world.get(at).unwrap().1 & kendai::POWERED, 0);
        // Pris : le livre revient, le kendai est nu, la balance lit 0.
        srv.on_msg(1, ClientMsg::LecternTake);
        assert!(!kendai::has_book(srv.world.get(at).unwrap().1));
        assert_eq!(srv.clients[&1].inv.iter().flatten().filter(|s| s.id == items::WRITTEN_BOOK).map(|s| s.n).sum::<u8>(), 2);
        assert_eq!(srv.kendai_signal(at), 0);
        // Un livre nu ne s'y pose pas ; reposé puis casse, il rend le livre.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BOOK, 1));
        assert!(!srv.kendai_use(1, at, srv.world.get(at).unwrap().1));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack { art: key, ..Stack::new(items::WRITTEN_BOOK, 1) });
        assert!(srv.kendai_use(1, at, srv.world.get(at).unwrap().1));
        srv.break_block(at, true);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::WRITTEN_BOOK));
    }
}
