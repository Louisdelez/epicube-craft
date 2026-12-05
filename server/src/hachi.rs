//! Le hachi cote serveur (D16a ; les regles dans `shared::hachi`) : y mettre une plante, la reprendre.
use super::*;
use shared::hachi::{self, HACHI};

impl Server {
    /// Un clic droit sur un hachi (FlowerPotBlock.useItemOn, useWithoutItem) : vide, la plante tenue y va ; garni,
    /// une main sans plante la reprend. Le clic est toujours pris (rien ne se pose sur un hachi).
    pub(crate) fn hachi_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if !shared::rules::builds(c.mode) {
            return false;
        }
        let held = c.inv[c.sel];
        let creative = c.mode == shared::rules::CREATIVE;
        let potted = held.and_then(|st| blocks::from_item(st.id)).and_then(hachi::meta_of);
        match (hachi::plant(m), potted) {
            (None, Some(k)) => {
                self.world.set(pos, HACHI, k);
                if let Some(c) = self.clients.get_mut(&id) {
                    if !creative {
                        c.inv[c.sel] = held.and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    }
                    c.inv_dirty = true;
                }
            }
            (Some(p), None) => {
                self.world.set(pos, HACHI, 0);
                self.give(id, Stack::new(p as items::Id, 1));
            }
            _ => {}
        }
        true
    }

    /// EPICUBE_DEMO=hachi : une etagere de hachi garnis de chaque plante, en rangs, et un vide.
    pub(crate) fn demo_hachi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=10 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::PLANKS, 0);
                for dy in 0..6 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let n = hachi::plants().len() as i32 + 1;
        for k in 0..n {
            let (x, row) = (k % 10, k / 10);
            let p = [o[0] - 9 + x * 2, o[1] + row, o[2] + 4 + row];
            // Chaque rang sur une marche de planches.
            for y in o[1]..p[1] {
                self.world.set([p[0], y, p[2]], blocks::PLANKS, 0);
            }
            self.world.set(p, HACHI, k as u8);
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16a : une fleur tenue va au hachi vide ; une autre plante n'y fait rien ; la main vide la reprend ; casse,
    /// il rend pot et plante.
    #[test]
    fn the_hachi_takes_and_gives_plants() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let p = [8, 200, 8];
        srv.world.set([8, 199, 8], blocks::STONE, 0);
        srv.world.set(p, HACHI, 0);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 200.0, 6.5]);
        cl.ready = true;
        cl.inv[cl.sel] = Some(Stack::new(blocks::SHIITAKE as items::Id, 3));
        srv.clients.insert(1, cl);
        assert!(srv.hachi_use(1, p, 0));
        let m = hachi::meta_of(blocks::SHIITAKE).unwrap();
        assert_eq!(srv.world.get(p), Some((HACHI, m)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        // Une autre plante en main : rien.
        assert!(srv.hachi_use(1, p, m));
        assert_eq!(srv.world.get(p), Some((HACHI, m)));
        // Main vide : la plante revient.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        assert!(srv.hachi_use(1, p, m));
        assert_eq!(srv.world.get(p), Some((HACHI, 0)));
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == blocks::SHIITAKE as items::Id));
        // Casse garni : le pot et la plante.
        srv.world.set(p, HACHI, m);
        srv.break_block(p, true);
        let ids: Vec<items::Id> = srv.drops.iter().map(|d| d.stack.id).collect();
        assert!(ids.contains(&(HACHI as items::Id)) && ids.contains(&(blocks::SHIITAKE as items::Id)));
    }
}
