//! Les garnitures maki-e cote serveur (D16m ; les regles dans `shared::makie`) : la kajiba les laque, la tenue les
//! montre a tous, le yoroi-kake aussi.
use super::*;
use shared::makie::{self as mz, pack, template};

impl Server {
    /// EPICUBE_DEMO=makie : une rangee de yoroi-kake en armures garnies de tous les motifs, de matieres diverses ; une
    /// kajiba ; un coffre de gabarits et de matieres.
    pub(crate) fn demo_makie(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -8..=8 {
            for dz in -2..=7 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::PLANKS, 0);
                for y in 0..4 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], blocks::AIR, 0);
                }
            }
        }
        let face = shared::yoroikake::placed_yaw(0.0);
        // (matiere de l'armure, quatre motifs, deux matieres de laque)
        let suits: [(u8, [usize; 4], [usize; 2]); 5] = [(2, [0, 1, 2, 3], [5, 3]), (4, [4, 5, 6, 7], [2, 9]), (3, [8, 9, 10, 11], [5, 7]), (5, [12, 13, 14, 15], [5, 4]), (6, [16, 17, 16, 17], [8, 0])];
        for (k, (tier, pats, mats)) in suits.iter().enumerate() {
            let at = Vec3::new(o[0] as f64 - 4.0 + 2.0 * k as f64 + 0.5, o[1] as f64, o[2] as f64 + 4.5);
            let mob = self.next_drop;
            self.spawn_mob(shared::mobs::YOROI_KAKE, at, 0.0, shared::yoroikake::HP);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                m.yaw = face;
                let piece = |s: u8| Some(Stack { art: pack(pats[s as usize], mats[s as usize % 2]), ..Stack::new(items::armor_id(s, *tier), 1) });
                m.head = piece(items::HEAD);
                m.wear = [piece(items::BODY), piece(items::LEGS), piece(items::FEET)];
            }
        }
        self.world.set([o[0] + 6, o[1], o[2] + 2], blocks::KAJIBA, 0);
        let chest = [o[0] + 6, o[1], o[2] + 4];
        self.world.set(chest, blocks::CHEST, 2);
        let mut slots: Vec<Slot> = (0..mz::PATTERNS).map(|k| Some(Stack::new(template(k), 1))).collect();
        slots.extend(mz::MATERIALS.iter().take(9).map(|m| Some(Stack::new(m.0, 16))));
        slots.truncate(27);
        self.world.chests.insert(chest, slots);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16m : la kajiba laque un kabuto de diamant ; le gabarit et l'or s'en vont ; porte, sa garniture est annoncee
    /// aux autres ; un yoroi-kake qui le porte l'annonce aussi ; le butin de l'o-shachihoko et des pistes.
    #[test]
    fn the_forge_lacquers_a_makie_trim_that_everyone_sees() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let at = [8, 301, 8];
        srv.world.set([8, 300, 8], blocks::STONE, 0);
        srv.world.set(at, blocks::KAJIBA, 0);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = crate::Client::new(tx, [8.5, 301.0, 6.5]);
        cl.ready = true;
        let helm = items::armor_id(items::HEAD, 4);
        cl.inv[0] = Some(Stack::new(template(mz::BOLT), 2));
        cl.inv[1] = Some(Stack::new(helm, 1));
        cl.inv[2] = Some(Stack::new(items::GOLD_INGOT, 3));
        srv.clients.insert(1, cl);
        let (tx2, rx2) = std::sync::mpsc::channel();
        let mut other = crate::Client::new(tx2, [10.5, 301.0, 6.5]);
        other.ready = true;
        srv.clients.insert(2, other);
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        assert_eq!(srv.clients[&1].window, Win::Kajiba(at));
        for k in 0..3 {
            srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Inv(k), right: false, shift: true });
        }
        let c = &srv.clients[&1];
        assert_eq!((c.craft[0].map(|s| s.n), c.craft[1].map(|s| s.id), c.craft[2].map(|s| s.n)), (Some(2), Some(helm), Some(3)));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::CraftOut, right: false, shift: false });
        let c = &srv.clients[&1];
        let out = c.cursor.unwrap();
        assert_eq!((out.id, mz::unpack(out.art)), (helm, Some((mz::BOLT, 5))));
        assert_eq!((c.craft[0].map(|s| s.n), c.craft[1], c.craft[2].map(|s| s.n)), (Some(1), None, Some(2)));
        // Porte : les autres voient sa garniture.
        let c = srv.clients.get_mut(&1).unwrap();
        c.armor[0] = c.cursor.take();
        srv.flush();
        let code = pack(mz::BOLT, 5) as u16;
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::Trims { id: 1, mob: false, trims } if trims == [code, 0, 0, 0])));
        // Sur un yoroi-kake, de meme.
        srv.world.ensure((0, 0));
        let mob = srv.next_drop;
        srv.spawn_mob(shared::mobs::YOROI_KAKE, Vec3::new(8.5, 301.0, 10.5), 0.0, shared::yoroikake::HP);
        srv.mobs.iter_mut().find(|m| m.id == mob).unwrap().wear[0] = Some(Stack { art: pack(mz::EYE, 7), ..Stack::new(items::armor_id(items::BODY, 2), 1) });
        srv.tick_mobs();
        srv.flush();
        let want = [0, pack(mz::EYE, 7) as u16, 0, 0];
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::Trims { id, mob: true, trims } if id == mob && trims == want)));
        assert!(srv.mob_msgs().iter().any(|m| matches!(m, ServerMsg::Trims { id, .. } if *id == mob)));
        // L'o-shachihoko laisse la maree une fois sur cinq ; les ruines rares des pistes cachent quatre gabarits.
        let mut rng = Rng::new(3);
        let tides = (0..1000).filter(|_| mobs::shachihoko::loot(shared::mobs::O_SHACHIHOKO, true, false, 0, &mut rng).iter().any(|s| s.id == template(mz::TIDE))).count();
        assert!((140..260).contains(&tides), "{tides}");
        let rare = shared::hakkutsu::entries(shared::hakkutsu::TRAIL_RARE);
        assert!([mz::WAYFINDER, mz::RAISER, mz::SHAPER, mz::HOST].iter().all(|k| rare.iter().any(|e| e.0 == template(*k))));
    }

    /// D8d : la kajiba forge une epee de diamant enchantee en tamahagane ; le gabarit, le lingot et l'epee s'en vont.
    #[test]
    fn the_forge_upgrades_with_its_template() {
        use shared::items::{tool_id, SWORD, TAMAHAGANE, TAMA_GABARIT};
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let at = [8, 301, 8];
        srv.world.set([8, 300, 8], shared::blocks::STONE, 0);
        srv.world.set(at, shared::blocks::KAJIBA, 0);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 6.5]);
        cl.ready = true;
        let sword = Stack { ench: shared::ench::Ench::NONE.with(shared::ench::SHARPNESS, 4), ..Stack::new(tool_id(SWORD, 3), 1) };
        cl.inv[0] = Some(sword);
        cl.inv[1] = Some(Stack::new(TAMA_GABARIT, 2));
        cl.inv[2] = Some(Stack::new(TAMAHAGANE, 1));
        srv.clients.insert(1, cl);
        srv.use_item(1, Some((at, [at[0], at[1], at[2] - 1])));
        assert_eq!(srv.clients[&1].window, Win::Kajiba(at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Window { kind: WindowKind::Smithing })));
        // Maj-clic : chacun dans sa case.
        for k in 0..3 {
            srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Inv(k), right: false, shift: true });
        }
        let cl = &srv.clients[&1];
        assert_eq!((cl.craft[0].map(|s| s.n), cl.craft[1].map(|s| s.id), cl.craft[2].map(|s| s.id)), (Some(2), Some(tool_id(SWORD, 3)), Some(TAMAHAGANE)));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::CraftOut, right: false, shift: false });
        let cl = &srv.clients[&1];
        assert_eq!(cl.cursor.map(|s| (s.id, s.ench)), Some((tool_id(SWORD, 4), sword.ench)));
        assert_eq!((cl.craft[0].map(|s| s.n), cl.craft[1], cl.craft[2]), (Some(1), None, None));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::SMITH, .. })));
        // Un baton ne va pas dans la case du metal (un lingot de fer, si : il laque une garniture maki-e).
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.cursor = Some(Stack::new(items::STICK, 1));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Craft(2), right: false, shift: false });
        assert!(srv.clients[&1].craft[2].is_none());
    }
}
