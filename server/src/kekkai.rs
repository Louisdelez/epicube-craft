//! Le kekkai et l'akari cote serveur (D17a ; les regles dans `shared::kekkai`) : la lumiere qui monte d'un cran.
use super::*;
use shared::kekkai::{self as kk, AKARI, KEKKAI};

impl Server {
    /// Un clic droit sur un akari (LightBlock.useWithoutItem) : en creatif, l'akari en main, un cran de lumiere de
    /// plus ; sinon rien (l'objet se pose).
    pub(crate) fn akari_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.mode != shared::rules::CREATIVE || c.held() != Some(AKARI as items::Id) {
            return false;
        }
        self.world.set(pos, AKARI, kk::next_level(m));
        true
    }

    /// EPICUBE_DEMO=kekkai : une allee de kekkai qu'on ne voit pas, et des akari de toutes les lumieres dans une salle
    /// sombre ; le joueur, en creatif, tient un akari.
    pub(crate) fn demo_kekkai(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -8..=8 {
            for dz in -2..=9 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::STONE, 0);
                for y in 0..5 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], blocks::AIR, 0);
                }
                self.world.set([o[0] + dx, o[1] + 5, o[2] + dz], blocks::STONE, 0);
            }
        }
        for dz in 2..=8 {
            for y in 0..3 {
                self.world.set([o[0] - 3, o[1] + y, o[2] + dz], KEKKAI, 0);
            }
        }
        for (k, level) in [15u8, 11, 7, 3].into_iter().enumerate() {
            self.world.set([o[0] + 1 + 2 * k as i32 - 2, o[1] + 1, o[2] + 6], AKARI, level);
        }
        self.time = 18000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D17a : le kekkai arrete et ne se casse pas en survie ; l'akari se pose a 15, monte d'un cran en creatif, ne
    /// bouge pas en survie, eclaire ; un bloc pose a sa place le remplace ; le poussoir ne bouge pas le kekkai.
    #[test]
    fn the_akari_climbs_one_step_in_creative() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 4.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        c.inv[0] = Some(Stack::new(AKARI as items::Id, 1));
        c.inv[1] = Some(Stack::new(blocks::PLANKS as items::Id, 1));
        srv.clients.insert(1, c);
        // Pose : il eclaire de 15.
        let p = [8, y, 8];
        assert!(srv.place(1, [8, y - 1, 8], p));
        assert_eq!(srv.world.get(p), Some((AKARI, 15)));
        // Un cran : 15 repasse a 0, puis 1.
        assert!(srv.akari_use(1, p, 15));
        assert_eq!(srv.world.get(p), Some((AKARI, 0)));
        assert!(srv.akari_use(1, p, 0));
        assert_eq!(srv.world.get(p), Some((AKARI, 1)));
        // En survie, ou sans akari en main, rien.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        assert!(!srv.akari_use(1, p, 1));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(!srv.akari_use(1, p, 1));
        // Une planche posee a sa place le remplace.
        assert!(srv.place(1, [8, y - 1, 8], p));
        assert_eq!(srv.world.get(p).map(|x| x.0), Some(blocks::PLANKS));
        // Le kekkai ne se casse pas en survie, et ne rend rien.
        let q = [9, y, 8];
        srv.world.set(q, KEKKAI, 0);
        assert!(items::break_time(KEKKAI, Some(items::tool_id(items::PICK, 4))).is_none());
        let before = srv.drops.len();
        srv.break_block(q, true);
        assert_eq!(srv.drops.len(), before);
    }
}
