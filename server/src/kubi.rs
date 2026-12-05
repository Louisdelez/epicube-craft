//! Les tetes (D16c) : la demonstration ; ce que laisse le souffle d'une chōchin-obake chargee (voir
//! `shared::dokuro` et `mobs`).
use crate::*;
use shared::blocks::{self, AIR};
use shared::dokuro;

impl Server {
    /// Demonstration : les sept tetes sur l'herbe, tournees vers le joueur, et les memes adossees a un mur.
    pub(crate) fn demo_kubi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=10 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], if z == 6 && dy < 4 { blocks::PLANKS } else { AIR }, 0);
                }
            }
        }
        let heads = [dokuro::GASHA, dokuro::HONE, dokuro::ONI, dokuro::HITO, dokuro::CHOCHIN, dokuro::RYUJIN, dokuro::INOSHISHI];
        let wall = dokuro::wall_meta(shared::signal::index4([0.0, 0.0, -1.0]));
        for (k, h) in heads.iter().enumerate() {
            let x = o[0] - 6 + 2 * k as i32;
            self.world.set([x, o[1], o[2] + 3], *h, dokuro::floor_meta([0.0, 0.0, -1.0]));
            self.world.set([x, o[1] + 2, o[2] + 5], *h, wall);
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::items;
    use shared::mobs as mk;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -16..=24 {
            for dx in -16..=24 {
                for dy in -2..=24 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { blocks::BEDROCK } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// Le souffle d'une chōchin-obake chargee tue deux samourais squelettes : un seul crane tombe ; non chargee,
    /// aucun.
    fn heads_after(powered: bool) -> usize {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        srv.time = 0.25;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 22.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        let l = srv.next_drop;
        srv.spawn_mob(mk::BOMBYX, Vec3::new(4.5, y, 4.5), 0.0, 20.0);
        srv.spawn_mob(mk::SKELETON, Vec3::new(6.5, y, 4.5), 0.0, 20.0);
        srv.spawn_mob(mk::SKELETON, Vec3::new(2.5, y, 4.5), 0.0, 20.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == l).unwrap();
        m.chochin.powered = powered;
        m.chochin.ignited = true;
        for _ in 0..60 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| m.kind != mk::SKELETON || m.hp <= 0.0), "les squelettes sont morts");
        srv.drops.iter().filter(|d| d.stack.id == dokuro::HONE as items::Id).map(|d| d.stack.n as usize).sum()
    }

    /// D16c : un crane par souffle charge, rien sans charge ; la tete se porte et trompe les siens.
    #[test]
    fn the_charged_blast_beheads() {
        assert_eq!(heads_after(true), 1);
        assert_eq!(heads_after(false), 0);
        assert_eq!(items::armor_slot_of(dokuro::CHOCHIN as items::Id), Some(items::HEAD));
    }
}
