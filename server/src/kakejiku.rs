//! Les kakejiku cote serveur (D16e ; les regles dans `shared::kakejiku`) : les accrocher, les decrocher.
use super::*;
use shared::kakejiku::{self, KAKEJIKU, VARIANTS};

impl Server {
    /// Accroche le kakejiku tenu dans la case `cell`, contre la face `normal` (Painting.create) : l'une des plus
    /// grandes peintures qui tiennent, au hasard. Faux s'il n'y en a aucune, ou contre un sol ou un plafond.
    pub(crate) fn kakejiku_place(&mut self, id: u32, st: Stack, cell: [i32; 3], normal: [i32; 3]) -> bool {
        if normal[1] != 0 {
            return false;
        }
        let back = shared::signal::neg(normal);
        let fits = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| items::replaceable(b)) && self.world.get(shared::signal::add(q, back)).is_some_and(|(b, _)| blocks::opaque(b));
        let list = kakejiku::candidates(cell, normal, fits);
        if list.is_empty() || !self.mod_allows("place", id, cell, KAKEJIKU) {
            return false;
        }
        let k = list[self.rng.range(0, list.len() as i32) as usize];
        self.hang_kakejiku(cell, normal, k);
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
        self.sound(cell, shared::proto::sound::TOKONOMA, 3);
        true
    }

    /// Accroche la peinture `k` en `cell`, tournee vers `d`.
    pub(crate) fn hang_kakejiku(&mut self, cell: [i32; 3], d: [i32; 3], k: usize) {
        let m = shared::signal::index4([d[0] as f64, 0.0, d[2] as f64]);
        for (q, col, row) in kakejiku::cells(cell, d, VARIANTS[k].w, VARIANTS[k].h) {
            self.world.set(q, KAKEJIKU, m);
            self.world.set_art(q, kakejiku::art(k, col, row));
        }
    }

    /// Le kakejiku dont une case est en `pos` se decroche tout entier ; il rend un kakejiku si `harvest`.
    pub(crate) fn break_kakejiku(&mut self, pos: [i32; 3], m: u8, harvest: bool) {
        let cells = match kakejiku::read(self.world.art(pos)) {
            Some((k, col, row)) => {
                let at = kakejiku::anchor(pos, m, k, col, row);
                kakejiku::cells(at, kakejiku::face(m), VARIANTS[k].w, VARIANTS[k].h).into_iter().map(|c| c.0).filter(|q| self.world.get(*q).is_some_and(|(b, qm)| b == KAKEJIKU && qm & 3 == m & 3 && kakejiku::read(self.world.art(*q)).is_some_and(|x| x.0 == k))).collect()
            }
            None => vec![pos],
        };
        for q in cells {
            self.world.set_art(q, 0);
            self.world.set(q, AIR, 0);
        }
        if harvest && self.game.on(shared::gamerules::ENTITY_DROPS) {
            self.drop_at_block(pos, Stack::new(KAKEJIKU as items::Id, 1));
        }
        self.sound(pos, shared::proto::sound::TOKONOMA, 4);
    }

    /// EPICUBE_DEMO=kakejiku : un long mur, et chaque peinture accrochee, des plus petites aux plus grandes, en
    /// rangs.
    pub(crate) fn demo_kakejiku(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let row = std::env::var("KAKEJIKU_RANG").ok().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
        for z in -2..=12 {
            for x in -40..=40 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..14 {
                    self.world.set([p[0], o[1] + dy, p[2]], if z == 9 { blocks::PLANKS } else { AIR }, 0);
                }
            }
        }
        // Les peintures d'un rang (0 : jusqu'aux deux-sur-deux, 1 : les grandes), de droite a gauche pour qui
        // regarde le mur depuis le point d'apparition (vers +z) : la droite est -x.
        let list: Vec<usize> = (0..VARIANTS.len()).filter(|k| (VARIANTS[*k].w as u32 * VARIANTS[*k].h as u32 > 4) == (row == 1)).collect();
        let (mut x, mut y, mut tallest) = (o[0] + 12, o[1] + 1, 0);
        for k in list {
            let (w, h) = (VARIANTS[k].w as i32, VARIANTS[k].h as i32);
            if x - w < o[0] - 12 {
                x = o[0] + 12;
                y += tallest + 1;
                tallest = 0;
            }
            // L'ancre : la colonne (w - 1) / 2 depuis la gauche, la rangee h / 2 depuis le haut.
            self.hang_kakejiku([x - (w - 1) / 2, y + (h - 1) - h / 2, o[2] + 8], [0, 0, -1], k);
            x -= w + 1;
            tallest = tallest.max(h);
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16e : contre un mur de deux sur deux, un deux-sur-deux ; frappe, il se decroche tout entier et rend un
    /// kakejiku ; un appui retire le decroche ; rien contre le sol.
    #[test]
    fn the_kakejiku_hangs_and_falls() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                for yy in y - 1..y + 8 {
                    srv.world.set([x, yy, z], if yy == y - 1 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        // Un mur de deux sur deux en z = 6 (x 4 et 5, y et y + 1) ; on vise sa face nord (z = 5).
        for (x, yy) in [(4, y), (5, y), (4, y + 1), (5, y + 1)] {
            srv.world.set([x, yy, 6], blocks::STONE, 0);
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [4.5, y as f64, 2.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(KAKEJIKU as items::Id, 3));
        srv.clients.insert(1, c);
        // Contre le sol : rien.
        assert!(!srv.place(1, [4, y - 1, 3], [4, y, 3]));
        // La case visee : x 4 si la droite (-x, pour qui regarde vers +z) s'etend vers 5 ? Face au nord, la droite
        // de qui regarde est l'ouest (-x) : on vise x = 5, la peinture s'etend vers x = 4.
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        let cells: Vec<[i32; 3]> = [(4, y), (5, y), (4, y + 1), (5, y + 1)].iter().map(|(x, yy)| [*x, *yy, 5]).collect();
        assert!(cells.iter().all(|q| srv.world.get(*q).map(|x| x.0) == Some(KAKEJIKU)), "{:?}", cells.iter().map(|q| srv.world.get(*q)).collect::<Vec<_>>());
        let k = kakejiku::read(srv.world.art(cells[0])).unwrap().0;
        assert_eq!((VARIANTS[k].w, VARIANTS[k].h), (2, 2));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        // Frappe : tout part, un kakejiku tombe.
        srv.clients.get_mut(&1).unwrap().last_dig = std::time::Instant::now().checked_sub(std::time::Duration::from_secs(2)).unwrap();
        srv.on_msg(1, ClientMsg::Dig { pos: cells[3] });
        assert!(cells.iter().all(|q| srv.world.get(*q).map(|x| x.0) == Some(AIR)));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == KAKEJIKU as items::Id).count(), 1);
        // Raccroche, puis un appui retire : il tombe.
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        srv.world.set([4, y + 1, 6], AIR, 0);
        srv.run_updates(4);
        assert!(cells.iter().all(|q| srv.world.get(*q).map(|x| x.0) == Some(AIR)));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == KAKEJIKU as items::Id).count(), 2);
        // Il reste un mur en L : un deux-sur-un ou un un-sur-deux.
        assert!(srv.place(1, [5, y, 6], [5, y, 5]));
        let k = kakejiku::read(srv.world.art([5, y, 5])).unwrap().0;
        assert_eq!(VARIANTS[k].w * VARIANTS[k].h, 2);
    }
}
