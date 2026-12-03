//! La maconnerie des familles de pierre (voir `shared::ishi`) : la vitrine des pierres, et les essais de pose.
use super::*;
use shared::blocks::*;
use shared::ishi::{self, FAMS, SLAB, STAIRS, WALL};

impl Server {
    /// Pour les photos (EPICUBE_DEMO=pierres, pierres2) : devant le joueur, une famille par colonne (la moitie des
    /// familles a chaque vitrine) : deux blocs au fond, puis ses marches tournees vers le joueur, son demi-bloc et son
    /// muret, les murets voisins relies.
    pub(crate) fn demo_stones(&mut self, part: usize) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -6..=14 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..48 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let half = FAMS.len().div_ceil(2);
        for (i, k) in (part * half..((part + 1) * half).min(FAMS.len())).enumerate() {
            let x = o[0] + i as i32 - half as i32 / 2;
            let z = o[2] + 6;
            self.world.set([x, o[1], z], ishi::block(k), 0);
            self.world.set([x, o[1] + 1, z], ishi::block(k), 0);
            // Les marches montent vers le fond (le haut tourne vers +z).
            if let Some(s) = ishi::id(k, STAIRS) {
                self.world.set([x, o[1], z - 1], s, shared::signal::index4([0.0, 0.0, 1.0]));
            }
            if let Some(s) = ishi::id(k, SLAB) {
                self.world.set([x, o[1], z - 2], s, 0);
            }
            if let Some(w) = ishi::id(k, WALL) {
                // Un muret sur trois porte un bloc (ses cotes montent), un sur trois une torche (son poteau reste).
                let above = match i % 3 {
                    0 => ishi::block(k),
                    1 => TORCH,
                    _ => AIR,
                };
                self.world.set([x, o[1] + 1, z - 3], above, 0);
                self.world.set([x, o[1], z - 3], w, ishi::wall_meta(above, 0));
            }
        }
        self.world.updates.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], DIRT, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, pos: [i32; 3], held: Option<Stack>) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5]);
        c.ready = true;
        c.inv[0] = held;
        srv.clients.insert(1, c);
        rx
    }

    use shared::ishi::{ANZAN, MURAILLE};
    use shared::items::{self, Stack};

    /// D7a : murets, demi-blocs et marches des familles de pierre se posent comme les autres et se rendent eux-memes.
    #[test]
    fn stone_forms_are_laid_and_mined() {
        let (mut srv, c) = lab();
        let wall = ishi::id(MURAILLE, WALL).unwrap();
        let floor = [c[0], c[1] - 1, c[2]];
        srv.world.set(floor, STONE, 0);
        let _rx = player(&mut srv, [c[0] + 3, c[1] - 1, c[2]], Some(Stack::new(wall as items::Id, 4)));
        assert!(srv.place(1, floor, c));
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(wall));
        // Le muret arrete les corps sur un bloc et demi, et se relie au bloc voisin.
        let near = |dx: i32, dz: i32| if (dx, dz) == (1, 0) { (STONE, 0) } else { (AIR, 0) };
        assert_eq!(arm_links(wall, &near), [true, false, false, false]);
        assert!(boxes(wall, 0, true, |dx, dz| near(dx, dz).0).iter().all(|b| b[4] == 1.5));
        assert_eq!(items::drops(wall, 0, &mut shared::util::Rng::new(1)), vec![Stack::new(wall as items::Id, 1)]);
        // Un demi-bloc double rend deux demi-blocs ; les marches d'anzan-gan ont l'aspect de l'anzan-gan.
        let slab = ishi::id(ANZAN, SLAB).unwrap();
        assert_eq!(items::drops(slab, 2, &mut shared::util::Rng::new(1)), vec![Stack::new(slab as items::Id, 2)]);
        let stairs = ishi::id(ANZAN, STAIRS).unwrap();
        assert_eq!((shape(slab), shape(stairs), material(stairs)), (Shape::Slab, Shape::Stairs, ishi::block(ANZAN)));
        assert_eq!(tile(stairs, 0, 2), tile(ishi::block(ANZAN), 0, 2));
        assert!(items::hardness(stairs) == 1.5 && items::best_tool(stairs).is_some());
        // Un bloc plein pose dessus : ses cotes montent jusqu'a lui ; une torche : le poteau reste ; rien : il redescend.
        let up = [c[0], c[1] + 1, c[2]];
        srv.world.set(up, STONE, 0);
        srv.react(c);
        assert_eq!(srv.world.get(c), Some((wall, ishi::TALL)));
        let line = |dx: i32, _dz: i32| if dx != 0 { (STONE, 0) } else { (AIR, 0) };
        let drawn = |m: u8| shared::blocks::boxes_in(wall, m, false, line);
        assert!(drawn(ishi::TALL).len() == 2 && drawn(ishi::TALL).iter().all(|b| b[4] == 1.0), "droit sous un bloc : deux cotes hauts, sans poteau");
        srv.world.set(up, shared::blocks::TORCH, 0);
        srv.react(c);
        assert_eq!(srv.world.get(c), Some((wall, ishi::RAISED)));
        assert_eq!(drawn(ishi::RAISED).len(), 3, "la torche garde le poteau");
        srv.world.set(up, AIR, 0);
        srv.react(c);
        assert_eq!(srv.world.get(c), Some((wall, 0)));
        // Le soufre et le cinabre : io-ishi, shinsha, leurs polis, briques et sculptes, numerotes apres le sable rouge.
        assert!(ishi::block(ishi::IO) > shared::blocks::AKASUNA && items::name(ishi::id(ishi::SHINSHA_BRIQUES, WALL).unwrap() as items::Id) == "Muret de briques de shinsha");
    }
}
