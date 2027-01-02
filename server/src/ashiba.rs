//! L'ashiba cote serveur (D16b ; les regles dans `shared::ashiba`) : sa distance suit ses voisins ; trop loin, il
//! casse (ou tombe, s'il l'etait deja).
use super::*;
use shared::ashiba::{self, ASHIBA, FAR};

impl Server {
    /// Le tick d'un ashiba dont un voisin a change (ScaffoldingBlock.tick).
    pub(crate) fn ashiba_tick(&mut self, p: [i32; 3], m: u8) {
        let n = ashiba::state(|q| self.world.get(q).unwrap_or((AIR, 0)), p);
        if ashiba::distance_of(n) == FAR {
            if ashiba::distance_of(m) == FAR {
                self.world.set(p, AIR, 0);
                self.start_fall(p, ASHIBA, n);
            } else {
                self.break_block(p, true);
            }
        } else if n != m {
            self.world.set(p, ASHIBA, n);
        }
    }

    /// EPICUBE_DEMO=ashiba : une tour d'ashiba sur le sol, et sa passerelle en porte-a-faux de six cases, avec son
    /// plancher du bas ; un objet pose dessus.
    pub(crate) fn demo_ashiba(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=14 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..12 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let get = |s: &Self, q: [i32; 3]| s.world.get(q).unwrap_or((AIR, 0));
        let mut cells = Vec::new();
        for y in 0..5 {
            cells.push([o[0] + 4, o[1] + y, o[2] + 7]);
        }
        for x in 1..=6 {
            cells.push([o[0] + 4 - x, o[1] + 4, o[2] + 7]);
        }
        for y in 0..3 {
            cells.push([o[0] + 4, o[1] + y, o[2] + 8]);
        }
        for q in cells {
            let m = ashiba::state(|c| get(self, c), q);
            self.world.set(q, ASHIBA, m);
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16b : pose sur un ashiba, il monte la colonne ; vise par-dessus, il s'avance ; trop loin, il ne se pose
    /// pas ; son appui casse, la rangee casse ; on tient debout dessus.
    #[test]
    fn the_ashiba_climbs_and_reaches() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for y in 199..=215 {
                    srv.world.set([x, y, z], if y == 199 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 200.0, 5.5]);
        cl.ready = true;
        cl.inv[cl.sel] = Some(Stack::new(ASHIBA as items::Id, 64));
        srv.clients.insert(1, cl);
        assert!(srv.place(1, [8, 199, 8], [8, 200, 8]));
        assert_eq!(srv.world.get([8, 200, 8]), Some((ASHIBA, 0)));
        // Sur un ashiba, par le cote : il monte.
        assert!(srv.place(1, [8, 200, 8], [8, 200, 7]));
        assert!(srv.place(1, [8, 200, 8], [8, 200, 7]));
        assert_eq!(srv.world.get([8, 202, 8]), Some((ASHIBA, 0)));
        // Vise par-dessus, dans le sens du regard (+z) : la rangee s'avance, six au plus.
        for _ in 0..6 {
            assert!(srv.place(1, [8, 202, 8], [8, 203, 8]));
        }
        srv.run_updates(3);
        assert_eq!(srv.world.get([8, 202, 14]), Some((ASHIBA, ashiba::meta(6, true))));
        assert!(!srv.place(1, [8, 202, 8], [8, 203, 8]), "pas de septieme");
        // On tient debout dessus : un objet y repose.
        let mut pos = Vec3::new(8.5, 204.0, 12.5);
        let mut vel = Vec3::ZERO;
        for _ in 0..40 {
            step_drop(&srv.world, &mut pos, &mut vel, &shared::physics::Corps::de(&Stack::new(items::APPLE, 1)), shared::physics::G, 0.05);
        }
        assert!((pos.y - 203.0).abs() < 0.01, "pose sur l'ashiba : {}", pos.y);
        // La colonne cassee a sa base : tout ce qu'elle portait casse.
        srv.break_block([8, 200, 8], true);
        srv.run_updates(20);
        assert!((200..=202).all(|y| srv.world.get([8, y, 8]).is_none_or(|b| b.0 != ASHIBA)));
        assert!((9..=14).all(|z| srv.world.get([8, 202, z]).is_none_or(|b| b.0 != ASHIBA)));
        assert!(srv.drops.iter().filter(|d| d.stack.id == ASHIBA as items::Id).count() >= 3);
    }
}
