//! La jarre haniwa cote serveur (D16j ; les regles dans `shared::haniwa`) : y mettre un objet, la tremie, la
//! balance, la fleche qui la brise.
use super::*;
use shared::haniwa::{self as hw, HANIWA};
use shared::proto::sound;

/// Le son : refus (0) ; un objet entre, sa pile remplie de 1 a 64 sur 64 (1 a 64) ; elle eclate (65).
pub const S_NO: u8 = 0;
pub const S_SHATTER: u8 = 65;

impl Server {
    /// La pile que garde la jarre en `pos`.
    pub(crate) fn haniwa_inside(&self, pos: [i32; 3]) -> Option<Stack> {
        self.world.chests.get(&pos).and_then(|s| s.first().copied().flatten())
    }

    /// Met un exemplaire de `st` dans la jarre, si elle l'accepte ; le son dit combien elle en garde.
    pub(crate) fn haniwa_insert(&mut self, pos: [i32; 3], st: Stack) -> bool {
        let inside = self.haniwa_inside(pos);
        if !hw::accepts(inside, st) {
            return false;
        }
        let now = match inside {
            None => Stack { n: 1, ..st },
            Some(s) => Stack { n: s.n + 1, ..s },
        };
        self.world.chests.insert(pos, vec![Some(now)]);
        self.cont_dirty.insert(pos);
        let full = (now.n as f32 / items::max_stack(now.id) as f32 * 63.0).round() as u8 + 1;
        self.sound(pos, sound::HANIWA, full.min(64));
        true
    }

    /// La tremie en tire un objet.
    pub(crate) fn haniwa_take(&mut self, pos: [i32; 3]) {
        if let Some(s) = self.haniwa_inside(pos) {
            self.world.chests.insert(pos, vec![(s.n > 1).then_some(Stack { n: s.n - 1, ..s })]);
            self.cont_dirty.insert(pos);
        }
    }

    /// Un clic droit sur la jarre (DecoratedPotBlock.useItemOn, useWithoutItem) : un objet de la main y entre s'il
    /// le peut (il quitte la main, sauf en creatif) ; sinon elle tressaille de refus. Le clic est toujours pris.
    pub(crate) fn haniwa_use(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (held, creative) = (c.inv[c.sel], c.mode == shared::rules::CREATIVE);
        match held {
            Some(st) if self.haniwa_insert(pos, Stack { n: 1, ..st }) => {
                if !creative {
                    if let Some(c) = self.clients.get_mut(&id) {
                        c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                        c.inv_dirty = true;
                    }
                }
            }
            _ => self.sound(pos, sound::HANIWA, S_NO),
        }
        true
    }

    /// La jarre touchee par une fleche eclate en ses morceaux, avec son contenu (DecoratedPotBlock.onProjectileHit).
    pub(crate) fn haniwa_shatter(&mut self, pos: [i32; 3]) {
        let art = self.world.art(pos);
        let inside = self.world.chests.remove(&pos);
        self.world.set_art(pos, 0);
        self.break_block(pos, false);
        self.sound(pos, sound::HANIWA, S_SHATTER);
        if self.game.on(shared::gamerules::BLOCK_DROPS) {
            for st in hw::shards(art) {
                self.drop_at_block(pos, st);
            }
        }
        for st in inside.into_iter().flatten().flatten() {
            self.drop_at_block(pos, st);
        }
    }

    /// EPICUBE_DEMO=haniwa : une rangee de jarres, nue puis ornees, tournees vers le joueur ; un coffre de tessons et
    /// de tuiles.
    pub(crate) fn demo_haniwa(&mut self) {
        use shared::hakkutsu::{self as hk, tesson};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -7..=7 {
            for dz in -2..=7 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::SAND, 0);
                for y in 0..4 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], blocks::AIR, 0);
                }
            }
        }
        // Face au joueur (vers le nord, -z) : la face, puis des flancs ornes de tous les tessons.
        let north = shared::signal::DIRS4.iter().position(|d| *d == [0, 0, -1]).unwrap_or(0) as u8;
        for k in 0..6 {
            let p = [o[0] - 5 + 2 * k, o[1], o[2] + 4];
            let art = if k == 0 { 0 } else { hw::pack(std::array::from_fn(|s| Some((4 * (k as usize - 1) + s) % hk::MOTIFS.len()))) };
            self.world.set(p, HANIWA, north);
            self.world.set_art(p, art);
        }
        // Une jarre garnie de koban.
        let p = [o[0] + 1, o[1], o[2] + 6];
        self.world.set(p, HANIWA, north);
        self.world.set_art(p, hw::pack([Some(hk::PRIZE), Some(hk::PLENTY), Some(hk::PLENTY), Some(hk::PRIZE)]));
        self.world.chests.insert(p, vec![Some(Stack::new(items::KOBAN, 32))]);
        let chest = [o[0] - 3, o[1], o[2] + 6];
        self.world.set(chest, blocks::CHEST, 2);
        let mut slots: Vec<Slot> = (0..hk::MOTIFS.len()).map(|k| Some(Stack::new(tesson(k), 4))).collect();
        slots.push(Some(Stack::new(items::KAWARA_HEN, 16)));
        slots.resize(27, None);
        self.world.chests.insert(chest, slots);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::hakkutsu::{tesson, HEART, SKULL};

    fn floor(srv: &mut Server, y: i32) {
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
            }
        }
    }

    /// D16j : posee, elle garde ses ornements ; elle prend des objets pareils, pas d'autres ; la tremie et la
    /// balance ; cassee a la pioche, elle eclate ; a la main, elle tombe entiere ; la fleche la brise.
    #[test]
    fn the_haniwa_keeps_one_stack() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        floor(&mut srv, y);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 4.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        let art = hw::pack([Some(SKULL), None, None, Some(HEART)]);
        c.inv[0] = Some(Stack { art, ..Stack::new(HANIWA as items::Id, 1) });
        c.inv[1] = Some(Stack::new(items::COAL, 3));
        c.inv[2] = Some(Stack::new(items::DIAMOND, 1));
        c.yaw = 0.0;
        srv.clients.insert(1, c);
        // Posee : ses ornements la suivent.
        let p = [8, y, 8];
        assert!(srv.place(1, [8, y - 1, 8], p));
        assert_eq!(srv.world.get(p).map(|x| x.0), Some(HANIWA));
        assert_eq!(srv.world.art(p), art);
        // Du charbon y entre, un a la fois ; le diamant non ; la main vide non plus.
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(srv.haniwa_use(1, p));
        assert!(srv.haniwa_use(1, p));
        assert_eq!(srv.haniwa_inside(p).map(|s| (s.id, s.n)), Some((items::COAL, 2)));
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(1));
        srv.clients.get_mut(&1).unwrap().sel = 2;
        assert!(srv.haniwa_use(1, p));
        assert_eq!(srv.clients[&1].inv[2].map(|s| s.n), Some(1), "le diamant reste en main");
        // La tremie : elle y met du charbon, pas un diamant ; elle en tire.
        assert!(srv.insert_into(p, Stack::new(items::COAL, 1), [0, -1, 0]));
        assert!(!srv.insert_into(p, Stack::new(items::DIAMOND, 1), [0, -1, 0]));
        assert_eq!(srv.hopper_source(p), Some(Some(Stack::new(items::COAL, 3))));
        srv.hopper_take(p, Stack::new(items::COAL, 1));
        assert_eq!(srv.haniwa_inside(p).map(|s| s.n), Some(2));
        // La balance lit sa pile.
        let q = [8, y, 9];
        srv.world.set(q, blocks::COMPARATOR, shared::signal::DIRS4.iter().position(|d| *d == [0, 0, 1]).unwrap() as u8);
        assert_eq!(srv.comparator_inputs(q, srv.world.get(q).unwrap().1).0, 1);
        // A la pioche, elle eclate : ses morceaux et son charbon.
        let before = srv.drops.len();
        srv.dig_tool = Some(items::tool_id(items::PICK, 0));
        srv.break_block(p, true);
        let ids: Vec<_> = srv.drops[before..].iter().map(|d| (d.stack.id, d.stack.n)).collect();
        assert!(ids.contains(&(tesson(SKULL), 1)) && ids.contains(&(tesson(HEART), 1)) && ids.contains(&(items::COAL, 2)));
        assert_eq!(ids.iter().filter(|x| x.0 == items::KAWARA_HEN).count(), 2);
        // A la main, elle tombe entiere, ornee.
        srv.world.set(p, HANIWA, 0);
        srv.world.set_art(p, art);
        let before = srv.drops.len();
        srv.dig_tool = None;
        srv.break_block(p, true);
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == HANIWA as items::Id && d.stack.art == art));
        // La fleche la brise.
        srv.world.set(p, HANIWA, 0);
        srv.world.set_art(p, art);
        let before = srv.drops.len();
        srv.haniwa_shatter(p);
        assert_eq!(srv.world.get(p).map(|x| x.0), Some(blocks::AIR));
        assert_eq!(srv.drops[before..].iter().filter(|d| d.stack.id == tesson(SKULL)).count(), 1);
    }
}
