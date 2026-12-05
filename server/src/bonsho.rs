//! Le bonsho cote serveur, pour D16f (les regles dans `shared::bonsho` ; qu'il sonne, dans `village`) : la vitrine
//! des quatre accroches, et ce qu'il fait quand on le pose, le frappe ou lui retire son appui.
use super::*;
use shared::bonsho::{self as bs, CEILING, DOUBLE_WALL, FLOOR, SINGLE_WALL};

impl Server {
    /// EPICUBE_DEMO=bonsho : un bonsho sur le sol, un sous un auvent, un contre un mur, un entre deux murs.
    pub(crate) fn demo_bonsho(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=10 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let z = o[2] + 5;
        // Au sol.
        self.world.set([o[0] + 5, o[1], z], blocks::BONSHO, bs::meta([1, 0, 0], FLOOR));
        // Sous un auvent.
        for x in 1..=3 {
            self.world.set([o[0] + x, o[1] + 3, z], blocks::PLANKS, 0);
        }
        self.world.set([o[0] + 2, o[1] + 2, z], blocks::BONSHO, bs::meta([1, 0, 0], CEILING));
        // Contre un mur (au fond).
        for y in 0..4 {
            self.world.set([o[0] - 1, o[1] + y, z + 1], blocks::PLANKS, 0);
            self.world.set([o[0] - 4, o[1] + y, z], blocks::PLANKS, 0);
            self.world.set([o[0] - 6, o[1] + y, z], blocks::PLANKS, 0);
        }
        self.world.set([o[0] - 1, o[1] + 2, z], blocks::BONSHO, bs::meta([0, 0, 1], SINGLE_WALL));
        // Entre deux murs.
        self.world.set([o[0] - 5, o[1] + 2, z], blocks::BONSHO, bs::meta([1, 0, 0], DOUBLE_WALL));
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16f : pose au sol, au plafond, entre deux murs ; il ne sonne que frappe sur le bon flanc ; un mur s'en va,
    /// il tient a l'autre ; plus d'appui, il tombe.
    #[test]
    fn the_bonsho_hangs_and_rings_where_struck() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                for yy in y - 1..y + 6 {
                    srv.world.set([x, yy, z], if yy == y - 1 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [5.5, y as f64, 2.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        c.inv[0] = Some(Stack::new(blocks::BONSHO as items::Id, 1));
        srv.clients.insert(1, c);
        // Au sol.
        assert!(srv.place(1, [5, y - 1, 5], [5, y, 5]));
        assert_eq!(srv.world.get([5, y, 5]).map(|x| bs::attach(x.1)), Some(FLOOR));
        // Sous un plafond.
        srv.world.set([8, y + 3, 5], blocks::STONE, 0);
        assert!(srv.place(1, [8, y + 3, 5], [8, y + 2, 5]));
        assert_eq!(srv.world.get([8, y + 2, 5]).map(|x| bs::attach(x.1)), Some(CEILING));
        // Entre deux murs (x 10 et 12), vise sur la face ouest du mur est.
        srv.world.set([10, y + 1, 8], blocks::STONE, 0);
        srv.world.set([12, y + 1, 8], blocks::STONE, 0);
        assert!(srv.place(1, [12, y + 1, 8], [11, y + 1, 8]));
        let (_, m) = srv.world.get([11, y + 1, 8]).unwrap();
        assert_eq!((bs::attach(m), bs::face(m)), (DOUBLE_WALL, [1, 0, 0]));
        // Frappe : de cote (nord), il sonne ; dessus, non.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.clients.get_mut(&1).unwrap().pos = [11.5, y as f64, 6.5];
        srv.clients.get_mut(&1).unwrap().hit = [0.5, 0.4, 0.0];
        assert!(srv.use_hand(1, Some(([11, y + 1, 8], [11, y + 1, 7]))));
        srv.clients.get_mut(&1).unwrap().hit = [0.5, 1.0, 0.5];
        assert!(!srv.use_hand(1, Some(([11, y + 1, 8], [11, y + 2, 8]))));
        // Le mur est s'en va : il tient a l'ouest ; puis l'ouest aussi : il tombe.
        srv.world.set([12, y + 1, 8], AIR, 0);
        srv.run_updates(4);
        let (b, m) = srv.world.get([11, y + 1, 8]).unwrap();
        assert_eq!((b, bs::attach(m), bs::face(m)), (blocks::BONSHO, SINGLE_WALL, [-1, 0, 0]));
        srv.world.set([10, y + 1, 8], AIR, 0);
        srv.run_updates(4);
        assert_eq!(srv.world.get([11, y + 1, 8]).map(|x| x.0), Some(AIR));
    }
}
