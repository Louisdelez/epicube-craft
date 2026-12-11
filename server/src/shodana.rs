//! Le shodana, la bibliotheque sculptee (ChiseledBookShelfBlock.useItemOn, useWithoutItem,
//! ChiseledBookShelfBlockEntity ; les regles des cases dans `shared::shodana`) :
//! - un livre tenu, visant une case vide de la facade, s'y range (en creatif, il reste en main) ;
//! - viser une case pleine (la main vide, un livre ou autre chose) rend son livre, dans l'inventaire ou a terre ;
//! - ce qui se voit (les cases pleines, dans la meta) et la derniere case touchee (la parure, pour la balance)
//!   suivent le contenu, quel que soit ce qui l'a change (joueur, tremie).
use super::*;
use shared::blocks::SHODANA;
use shared::shodana;

/// Le son du shodana (`sound::SHELF`, comme le tana) : un livre range, un livre repris.
const S_PLACE: u8 = 0;
const S_TAKE: u8 = 1;

impl Server {
    /// Le clic droit sur un shodana. Faux s'il ne se passe rien (on ne vise pas sa facade) : l'objet tenu agit
    /// alors, comme contre un autre bloc.
    pub(crate) fn shodana_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if !shared::rules::builds(c.mode) {
            return false;
        }
        let (eye, creative, held) = (c.eye().to_array(), c.mode == shared::rules::CREATIVE, c.inv[c.sel]);
        let look = [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()];
        let o: [f64; 3] = std::array::from_fn(|a| eye[a] - pos[a] as f64);
        let Some((at, n)) = crate::tana::ray_hit(o, look, &[[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]) else { return false };
        if n != shared::signal::DIRS4[shodana::facing(m)] {
            return false;
        }
        let k = shodana::slot_at(m, at);
        self.fit_container(pos, SHODANA);
        let Some(slots) = self.world.chests.get_mut(&pos) else { return false };
        match (held, slots[k]) {
            // Un livre dans une case vide : il s'y range, un seul.
            (Some(st), None) if shodana::is_book(st.id) => {
                slots[k] = Some(Stack { n: 1, ..st });
                if let Some(c) = self.clients.get_mut(&id) {
                    if !creative {
                        c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                    }
                    c.inv_dirty = true;
                }
                if st.id == items::MAKIMONO {
                    self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHODANA_RANGE_MAKIMONO);
                } else {
                    self.sound(pos, shared::proto::sound::SHELF, S_PLACE);
                }
            }
            // Rien a ranger : une case vide ne fait rien, mais le geste est pris (l'objet tenu n'agit pas).
            (_, None) => return true,
            // Une case pleine rend son livre.
            (_, Some(book)) => {
                slots[k] = None;
                let makimono = book.id == items::MAKIMONO;
                self.give(id, book);
                if makimono {
                    self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHODANA_RETIRE_MAKIMONO);
                } else {
                    self.sound(pos, shared::proto::sound::SHELF, S_TAKE);
                }
            }
        }
        self.world.set_art(pos, k as u64 + 1);
        self.cont_dirty.insert(pos);
        true
    }

    /// Les shodana dont le contenu a change : leurs cases pleines suivent, et la derniere case touchee (la plus
    /// basse de celles qui ont change, quand ce n'est pas le joueur qui l'a dit).
    pub(crate) fn shodana_sync(&mut self) {
        let list: Vec<([i32; 3], u8)> = self.cont_dirty.iter().filter_map(|p| self.world.get(*p).filter(|(b, _)| *b == SHODANA).map(|(_, m)| (*p, m))).collect();
        for (p, m) in list {
            let now = self.world.chests.get(&p).map_or(0, |s| shodana::mask(s));
            let was = shodana::filled(m);
            if now != was {
                self.world.set(p, SHODANA, shodana::meta(shodana::facing(m), now));
                let changed = now ^ was;
                let last = self.world.art(p);
                if last == 0 || changed & (1 << (last - 1)) == 0 {
                    self.world.set_art(p, changed.trailing_zeros() as u64 + 1);
                }
            }
        }
    }

    /// Une tremie range un livre dans la premiere case vide (un seul, et seulement un livre).
    pub(crate) fn shodana_insert(&mut self, to: [i32; 3], st: Stack) -> bool {
        if !shodana::is_book(st.id) || st.n != 1 {
            return false;
        }
        self.fit_container(to, SHODANA);
        let Some(slots) = self.world.chests.get_mut(&to) else { return false };
        let Some(k) = slots.iter().position(|s| s.is_none()) else { return false };
        slots[k] = Some(st);
        self.world.set_art(to, k as u64 + 1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    /// D8e : un livre se range dans la case visee, un autre clic le rend ; la meta montre les cases pleines, la
    /// balance lit la derniere touchee ; la tremie y range un livre.
    #[test]
    fn books_go_where_you_aim_and_come_back() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let at = [8, 301, 8];
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        // Facade vers -z, le joueur devant, qui la regarde (vers +z).
        srv.world.set(at, SHODANA, shodana::meta(3, 0));
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 5.5]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(items::BOOK, 3));
        srv.clients.insert(1, cl);
        // Le regard : de l'oeil vers un point de la facade (z = 8), en haut a gauche pour lui (x proche de 9).
        let aim = |srv: &mut Server, x: f64, y: f64| {
            let c = srv.clients.get_mut(&1).unwrap();
            let eye = c.eye();
            let d = [x - eye.x, y - eye.y, 8.0 - eye.z];
            let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            c.yaw = d[0].atan2(d[2]);
            c.pitch = (d[1] / len).asin();
        };
        aim(&mut srv, 8.9, 301.8);
        assert!(srv.shodana_use(1, at, shodana::meta(3, 0)));
        srv.shodana_sync();
        assert_eq!(srv.world.get(at), Some((SHODANA, shodana::meta(3, 0b1))));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        assert_eq!(srv.world.art(at), 1);
        // En bas a droite : la case 5.
        aim(&mut srv, 8.1, 301.2);
        assert!(srv.shodana_use(1, at, srv.world.get(at).unwrap().1));
        srv.shodana_sync();
        assert_eq!(shodana::filled(srv.world.get(at).unwrap().1), 0b100001);
        assert_eq!(srv.world.art(at), 6);
        // Un baton tenu sur une case pleine : le livre revient.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::STICK, 1));
        aim(&mut srv, 8.9, 301.8);
        assert!(srv.shodana_use(1, at, srv.world.get(at).unwrap().1));
        srv.shodana_sync();
        assert_eq!(shodana::filled(srv.world.get(at).unwrap().1), 0b100000);
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == items::BOOK && s.n == 1));
        // Un baton sur une case vide : rien ne change, mais le geste est pris.
        assert!(srv.shodana_use(1, at, srv.world.get(at).unwrap().1));
        assert_eq!(srv.world.art(at), 1);
        // La tremie : un livre dans la premiere case vide, pas un baton.
        assert!(srv.shodana_insert(at, Stack::new(items::MAKIMONO, 1)));
        assert!(!srv.shodana_insert(at, Stack::new(items::STICK, 1)));
        srv.cont_dirty.insert(at);
        srv.shodana_sync();
        assert_eq!(shodana::filled(srv.world.get(at).unwrap().1), 0b100001);
        assert_eq!(srv.world.art(at), 1);
        // Casse, il rend ses livres.
        srv.break_block(at, true);
        assert_eq!(srv.drops.iter().filter(|d| matches!(d.stack.id, items::BOOK | items::MAKIMONO)).count(), 2);
    }
}
