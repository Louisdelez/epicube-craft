//! Le shinbitsu, le coffre des kami (les regles dans `shared::shinbitsu`) : ses cases sont celles du joueur qui
//! l'ouvre (`Client::ender`), gardees dans sa sauvegarde.
use super::*;

impl Server {
    /// Des shinbitsu pour la photo, sur un socle d'obsidienne.
    pub(crate) fn demo_shinbitsu(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 3];
        for z in -4..=6 {
            for x in -6..=6 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::OBSIDIAN, 0);
                for dy in 0..6 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (x, f) in [(-2, 3usize), (0, 3), (2, 0)] {
            self.world.set([o[0] + x, o[1], o[2]], shared::shinbitsu::SHINBITSU, shared::kura::meta(f, shared::kura::SINGLE));
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;
    use shared::shinbitsu::SHINBITSU;

    fn join(srv: &mut Server, id: u32, at: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(id, c);
    }

    /// D13k : le shinbitsu se pose tourne vers le joueur ; ses cases sont a chacun, les memes d'un shinbitsu a
    /// l'autre ; un bloc plein dessus l'empeche de s'ouvrir ; casse, il rend huit obsidiennes ; la sauvegarde garde ses
    /// cases, et le format d'avant (VX68) se relit sans elles.
    #[test]
    fn the_shinbitsu_is_each_players_own() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        join(&mut srv, 1, [0.5, y as f64, -2.5]);
        join(&mut srv, 2, [4.5, y as f64, -2.5]);
        let o = Some(Stack::new(blocks::OBSIDIAN as shared::items::Id, 1));
        let grid = [o, o, o, o, Some(Stack::new(shared::jingu::RYUJIN_ME, 1)), o, o, o, o];
        assert_eq!(shared::craft::result(&grid).map(|st| st.id), Some(SHINBITSU as shared::items::Id));
        let floor = [0, y - 1, 0];
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(SHINBITSU as shared::items::Id, 2));
        srv.on_msg(1, ClientMsg::Use { target: Some((floor, [0, y, 0])), hit: [128; 3] });
        let a = [0, y, 0];
        assert_eq!(srv.world.get(a).map(|x| (x.0, shared::kura::facing(x.1))), Some((SHINBITSU, 3)), "il regarde le joueur (vers -z)");
        srv.on_msg(1, ClientMsg::Use { target: Some(([4, y - 1, 0], [4, y, 0])), hit: [128; 3] });
        let b = [4, y, 0];
        // Le premier joueur y range des diamants.
        srv.on_msg(1, ClientMsg::Use { target: Some((a, [0, y + 1, 0])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].window, Win::Shinbitsu(a));
        srv.clients.get_mut(&1).unwrap().cursor = Some(Stack::new(items::DIAMOND, 12));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Cont(4), right: false, shift: false });
        assert_eq!(srv.clients[&1].ender[4], Some(Stack::new(items::DIAMOND, 12)));
        // Un deplacement rapide y range aussi.
        srv.clients.get_mut(&1).unwrap().inv[9] = Some(Stack::new(items::COAL, 5));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Inv(9), right: false, shift: true });
        assert_eq!(srv.clients[&1].ender[0], Some(Stack::new(items::COAL, 5)));
        srv.on_msg(1, ClientMsg::CloseWindow);
        // L'autre shinbitsu montre les memes cases ; le second joueur n'y voit que les siennes, vides.
        srv.on_msg(1, ClientMsg::Use { target: Some((b, [4, y + 1, 0])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].window, Win::Shinbitsu(b));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Cont(4), right: false, shift: false });
        assert_eq!(srv.clients[&1].cursor, Some(Stack::new(items::DIAMOND, 12)));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Cont(4), right: false, shift: false });
        srv.on_msg(1, ClientMsg::CloseWindow);
        srv.on_msg(2, ClientMsg::Use { target: Some((a, [0, y + 1, 0])), hit: [128; 3] });
        assert_eq!(srv.clients[&2].window, Win::Shinbitsu(a));
        assert!(srv.clients[&2].ender.iter().all(|s| s.is_none()));
        srv.on_msg(2, ClientMsg::CloseWindow);
        // Un bloc plein dessus : il ne s'ouvre pas.
        srv.world.set([0, y + 1, 0], blocks::STONE, 0);
        srv.on_msg(1, ClientMsg::Use { target: Some((a, [0, y + 1, 0])), hit: [128; 3] });
        assert_ne!(srv.clients[&1].window, Win::Shinbitsu(a));
        // Casse a la pioche : huit obsidiennes.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::PICK, 2), 1));
        srv.clients.get_mut(&1).unwrap().sel = 0;
        srv.digger = Some(1);
        srv.break_block(b, true);
        srv.digger = None;
        let drops: Vec<Stack> = srv.drops.iter().map(|d| d.stack).collect();
        assert_eq!(drops, vec![Stack::new(blocks::OBSIDIAN as shared::items::Id, 8)]);
        // La sauvegarde garde ses cases ; le format d'avant se relit sans elles.
        let c = &srv.clients[&1];
        let save = PlayerSave { ender: c.ender.clone(), ..PlayerSave::base(c.pos, 20.0, 20.0, Vec::new(), None, 0, 0) };
        let back = read_player(&encode_player(&save).unwrap()).unwrap();
        assert_eq!(back.ender[4], Some(Stack::new(items::DIAMOND, 12)));
        let v8 = bincode::serialize(&(c.pos, 20.0f64, 20.0f64, Vec::<Slot>::new(), None::<[f64; 3]>, 0u8, 7u32, 3.0f64, 1.0f64, 9.0f64, shared::effects::Effects::default(), 0i32, 2.0f64, 500u32, shared::sasayaki::Warning { level: 2, cooldown: 0, calm: 0 })).unwrap();
        let p8 = read_player(&[PLAYER_MAGIC_V8.to_vec(), v8].concat()).expect("format VX68");
        assert_eq!((p8.warning.level, p8.ender.len()), (2, 0));
    }
}
