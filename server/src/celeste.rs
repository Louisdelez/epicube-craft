//! Les pierres du palais celeste (les briques de pierre de l'End, le purpur, la baguette de l'End) : leurs regles
//! sont dans `shared::ishi` et `shared::shakujo` ; ici, la photo et les essais.
use super::*;

impl Server {
    /// Le palais celeste pour la photo : un sol de pierre celeste, un mur de briques celestes et ses formes, du jade
    /// lilas, ses piliers debout et couche, des shakujo dans tous les sens.
    pub(crate) fn demo_celeste(&mut self) {
        use shared::ishi::{self, *};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 4];
        for z in -5..=6 {
            for x in -7..=7 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::ZENITH_STONE, 0);
                for dy in 0..7 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let id = |f: usize, form: u8| ishi::id(f, form).unwrap_or(blocks::STONE);
        // Le fond : un mur de briques celestes, coiffe de jade lilas.
        for x in -5..=5 {
            for y in 0..3 {
                self.world.set([o[0] + x, o[1] + y, o[2] + 3], id(CELESTE, BLOCK), 0);
            }
            self.world.set([o[0] + x, o[1] + 3, o[2] + 3], id(JADE, BLOCK), 0);
        }
        // Les piliers debout aux deux bouts, un pilier couche devant.
        for x in [-4, 4] {
            for y in 0..3 {
                self.world.set([o[0] + x, o[1] + y, o[2] + 2], id(JADE_PILIER, BLOCK), 0);
            }
            self.world.set([o[0] + x, o[1] + 3, o[2] + 2], shared::shakujo::SHAKUJO, shared::shakujo::meta([0, 1, 0], None));
        }
        for x in -1..=1 {
            self.world.set([o[0] + x, o[1], o[2] + 2], id(JADE_PILIER, BLOCK), shared::woods::axis_meta([1, 0, 0]));
        }
        // Les formes : marches, demi-blocs, muret.
        self.world.set([o[0] - 3, o[1], o[2] + 1], id(CELESTE, STAIRS), 3);
        self.world.set([o[0] - 2, o[1], o[2] + 1], id(CELESTE, SLAB), 0);
        self.world.set([o[0] + 2, o[1], o[2] + 1], id(JADE, SLAB), 0);
        self.world.set([o[0] + 3, o[1], o[2] + 1], id(JADE, STAIRS), 3);
        for x in [-6, 6] {
            for z in 0..3 {
                self.world.set([o[0] + x, o[1], o[2] + z], id(CELESTE, WALL), 0);
            }
        }
        // Les shakujo : debout sur le pilier couche, pendu sous le jade, couche contre le mur.
        self.world.set([o[0], o[1] + 1, o[2] + 2], shared::shakujo::SHAKUJO, shared::shakujo::meta([0, 1, 0], None));
        self.world.set([o[0] + 2, o[1] + 2, o[2] + 2], shared::shakujo::SHAKUJO, shared::shakujo::meta([0, 0, -1], None));
        self.world.set([o[0] - 2, o[1] + 2, o[2] + 2], shared::shakujo::SHAKUJO, shared::shakujo::meta([0, 0, -1], None));
        self.world.updates.clear();
        self.time = 13000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;
    use shared::ishi::{self, *};
    use shared::shakujo::SHAKUJO;

    /// D13l : les recettes et la tailleuse des briques celestes et du jade lilas ; le pilier se couche comme un tronc ;
    /// le shakujo pointe vers la face visee, a l'inverse sur un shakujo de meme sens, luit a 14, se casse d'un coup et
    /// se rend lui-meme.
    #[test]
    fn the_celestial_stones_and_the_shakujo() {
        use shared::craft::result;
        let s = |id: shared::items::Id, n: u8| Some(Stack::new(id, n));
        let zs = s(blocks::ZENITH_STONE as shared::items::Id, 1);
        assert_eq!(result(&[zs, zs, None, zs, zs, None, None, None, None]), s(ishi::block(CELESTE) as shared::items::Id, 4));
        assert_eq!(shared::craft::smelt(items::PEACH), Some(items::YAKI_MOMO));
        let ym = s(items::YAKI_MOMO, 1);
        assert_eq!(result(&[ym, ym, None, ym, ym, None, None, None, None]), s(ishi::block(JADE) as shared::items::Id, 4));
        let slab = s(ishi::id(JADE, SLAB).unwrap() as shared::items::Id, 1);
        assert_eq!(result(&[slab, None, None, slab, None, None, None, None, None]), s(ishi::block(JADE_PILIER) as shared::items::Id, 1));
        assert_eq!(result(&[s(items::HONOO_BO, 1), None, None, ym, None, None, None, None, None]), s(SHAKUJO as shared::items::Id, 4));
        assert_eq!(ishi::id(JADE, WALL), None, "le jade lilas n'a pas de muret");
        let cuts = shared::ishikiri::cuts(blocks::ZENITH_STONE as shared::items::Id);
        assert_eq!(cuts, vec![(ishi::block(CELESTE) as shared::items::Id, 1), (ishi::id(CELESTE, SLAB).unwrap() as shared::items::Id, 2), (ishi::id(CELESTE, STAIRS).unwrap() as shared::items::Id, 1), (ishi::id(CELESTE, WALL).unwrap() as shared::items::Id, 1)]);
        assert!(shared::ishikiri::cuts(ishi::block(JADE) as shared::items::Id).contains(&(ishi::block(JADE_PILIER) as shared::items::Id, 1)));
        assert_eq!(shared::props::props(ishi::block(CELESTE)).map(|p| (p.hardness, p.resistance)), Some((3.0, 9.0)));
        assert_eq!(items::name(SHAKUJO as shared::items::Id), "Shakujō céleste");
        assert_eq!((blocks::emit(SHAKUJO, 0), blocks::solid(SHAKUJO, 0)), (14, true));

        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, y as f64, -2.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        // Le pilier contre le flanc d'un bloc : couche selon x.
        srv.world.set([2, y, 0], blocks::STONE, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ishi::block(JADE_PILIER) as shared::items::Id, 1));
        srv.on_msg(1, ClientMsg::Use { target: Some(([2, y, 0], [1, y, 0])), hit: [128; 3] });
        let (pb, pm) = srv.world.get([1, y, 0]).unwrap();
        assert_eq!((pb, shared::woods::axis_meta([1, 0, 0])), (ishi::block(JADE_PILIER), pm));
        assert_ne!(blocks::tile(pb, pm, 0), blocks::tile(pb, pm, 2), "ses bouts regardent selon x");
        // Le shakujo sur le sol : debout ; un second sur son bout : tete-beche ; un troisieme sur celui-ci : debout.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(SHAKUJO as shared::items::Id, 3));
        srv.on_msg(1, ClientMsg::Use { target: Some(([0, y - 1, 0], [0, y, 0])), hit: [128; 3] });
        srv.on_msg(1, ClientMsg::Use { target: Some(([0, y, 0], [0, y + 1, 0])), hit: [128; 3] });
        srv.on_msg(1, ClientMsg::Use { target: Some(([0, y + 1, 0], [0, y + 2, 0])), hit: [128; 3] });
        let dir = |srv: &Server, p: [i32; 3]| srv.world.get(p).map(|x| shared::shakujo::pointing(x.1));
        assert_eq!((dir(&srv, [0, y, 0]), dir(&srv, [0, y + 1, 0]), dir(&srv, [0, y + 2, 0])), (Some([0, 1, 0]), Some([0, -1, 0]), Some([0, 1, 0])));
        // Son support parti, il tient ; casse, il se rend lui-meme.
        srv.world.set([0, y - 1, 0], AIR, 0);
        srv.tick += 1;
        assert_eq!(srv.world.get([0, y, 0]).map(|x| x.0), Some(SHAKUJO));
        srv.digger = Some(1);
        srv.break_block([0, y + 2, 0], true);
        srv.digger = None;
        assert!(srv.drops.iter().any(|d| d.stack == Stack::new(SHAKUJO as shared::items::Id, 1)));
    }
}
