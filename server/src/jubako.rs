//! Les jūbako (les regles dans `shared::jubako`) : le serveur garde le contenu des jūbako-objets sous leur cle, dans
//! `jubako.bin` a cote du monde ; il le rend au jūbako pose, le reprend du jūbako casse, ouvre et ferme son
//! couvercle, le lave au kama.
use super::*;
use shared::blocks::B;
use shared::jubako;

/// Le fichier des contenus, a cote du monde.
const FILE: &str = "jubako.bin";

/// Les contenus gardes dans la sauvegarde (aucun si elle n'en a pas, ou s'il est illisible).
pub(crate) fn load(dir: &Option<PathBuf>) -> HashMap<u64, Vec<Slot>> {
    let Some(data) = dir.as_ref().and_then(|d| crate::disque::lire_seulement(&d.join(FILE))) else { return HashMap::new() };
    let l = bincode::deserialize::<Vec<(u64, Vec<Slot>)>>(&data).unwrap_or_default();
    l.iter().for_each(|(k, v)| shared::rangement::retenir(*k, v.iter().flatten().copied()));
    l.into_iter().collect()
}

impl Server {
    /// Ecrit les contenus a cote du monde.
    pub(crate) fn save_jubako(&self) {
        let Some(dir) = &self.save_dir else { return };
        let list: Vec<(&u64, &Vec<Slot>)> = self.jubako.iter().collect();
        if let Ok(body) = bincode::serialize(&list) {
            disque::ecrire_en_gardant_plus_tard(dir.join(FILE), body);
        }
    }

    /// Le jūbako-objet que donne celui pose en `pos`, avec son contenu (qui quitte le monde).
    fn jubako_item(&mut self, pos: [i32; 3], b: B) -> (Stack, bool) {
        let slots = self.world.chests.remove(&pos).unwrap_or_default();
        let key = jubako::key(&slots);
        if key != 0 {
            shared::rangement::retenir(key, slots.iter().flatten().copied());
            self.jubako.entry(key).or_insert(slots);
        }
        (Stack { art: key, ..Stack::new(b as shared::items::Id, 1) }, key != 0)
    }

    /// Un jūbako casse : il tombe avec son contenu (ShulkerBoxBlock.playerWillDestroy, sa table de butin) ; casse en
    /// creatif, seulement s'il n'est pas vide.
    pub(crate) fn break_jubako(&mut self, pos: [i32; 3], b: B, harvest: bool) {
        let (st, full) = self.jubako_item(pos, b);
        self.world.set(pos, AIR, 0);
        let creative = self.digger.and_then(|d| self.clients.get(&d)).is_some_and(|c| c.mode == shared::rules::CREATIVE);
        let drops = self.game.on(shared::gamerules::BLOCK_DROPS);
        if (creative && full) || (!creative && harvest && drops) {
            self.drop_at_block(pos, st);
        }
    }

    /// Le jūbako qu'on vient de poser reprend le contenu de son objet.
    pub(crate) fn jubako_placed(&mut self, pos: [i32; 3], art: u64) {
        let slots = self.jubako.get(&art).cloned().unwrap_or_else(|| vec![None; 27]);
        self.world.chests.insert(pos, slots);
    }

    /// Son couvercle ne s'ouvre pas si un bloc le gene de son cote (ShulkerBoxBlock.canOpen).
    pub(crate) fn jubako_blocked(&self, pos: [i32; 3], m: u8) -> bool {
        let d = shared::signal::DIRS6[jubako::face(m)];
        self.world.get(shared::signal::add(pos, d)).is_some_and(|(b, bm)| blocks::solid(b, bm))
    }

    /// Le couvercle : ouvert tant que quelqu'un y regarde.
    pub(crate) fn jubako_lid(&mut self, p: [i32; 3]) {
        let Some((b, m)) = self.world.get(p).filter(|(b, _)| jubako::is(*b)) else { return };
        let open = self.store_viewers(p) > 0;
        let n = jubako::meta(jubako::face(m) as u8, open);
        if n != m {
            self.world.set(p, b, n);
            // G42 : le couvercle qui s'ouvre pousse les creatures devant lui (ShulkerBoxBlockEntity.moveCollidedEntities).
            if open {
                self.jubako_push(p, n);
            }
        }
    }

    /// G42 : les creatures que touche la boite du jūbako ouvert sont poussees hors d'elle, vers sa face.
    fn jubako_push(&mut self, p: [i32; 3], m: u8) {
        let bx = jubako::open_box(m, 1.0);
        let d = shared::signal::DIRS6[jubako::face(m)];
        let (lo, hi) = (Vec3::new(p[0] as f64 + bx[0] as f64, p[1] as f64 + bx[1] as f64, p[2] as f64 + bx[2] as f64), Vec3::new(p[0] as f64 + bx[3] as f64, p[1] as f64 + bx[4] as f64, p[2] as f64 + bx[5] as f64));
        for mob in self.mobs.iter_mut().filter(|m| m.hp > 0.0 && m.seat.is_none()) {
            let (hw, h) = mob.dims();
            let (a, b) = (mob.pos - Vec3::new(hw, 0.0, hw), mob.pos + Vec3::new(hw, h, hw));
            if a.x >= hi.x || b.x <= lo.x || a.y >= hi.y || b.y <= lo.y || a.z >= hi.z || b.z <= lo.z {
                continue;
            }
            // Ce qu'il faut pour sortir de la boite, vers sa face, et un centieme de plus.
            let by = match d {
                [1, 0, 0] => hi.x - a.x,
                [-1, 0, 0] => b.x - lo.x,
                [0, 1, 0] => hi.y - a.y,
                [0, -1, 0] => b.y - lo.y,
                [0, 0, 1] => hi.z - a.z,
                _ => b.z - lo.z,
            };
            mob.pos += Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64) * (by + 0.01);
        }
    }

    /// Poser `st` dans la fenetre `win` le mettrait-il dans un jūbako ? On ne met pas un jūbako dans un jūbako.
    pub(crate) fn into_jubako(&self, win: Win, st: &Stack) -> bool {
        jubako::is_item(st.id) && matches!(win, Win::Chest(p) if self.world.get(p).is_some_and(|(b, _)| jubako::is(b)))
    }

    /// Le kama plein d'eau rend nu le jūbako teint tenu, contenu compris, et baisse d'un niveau.
    pub(crate) fn jubako_wash(&mut self, id: u32, p: [i32; 3], level: u8) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        if jubako::color(st.id as B).is_none() || level == 0 {
            return false;
        }
        self.world.set(p, blocks::KAMA, crate::chaudron::kama_meta(crate::chaudron::KAMA_WATER, level - 1));
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv[c.sel] = Some(Stack { id: jubako::START as shared::items::Id, ..st });
            c.inv_dirty = true;
        }
        true
    }

    /// Le kama plein d'eau lave le cuir teint tenu (CauldronInteraction.DYED_ITEM) et baisse d'un niveau.
    pub(crate) fn leather_wash(&mut self, id: u32, p: [i32; 3], level: u8) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        if shared::somekawa::color(&st).is_none() || level == 0 {
            return false;
        }
        self.world.set(p, blocks::KAMA, crate::chaudron::kama_meta(crate::chaudron::KAMA_WATER, level - 1));
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv[c.sel] = Some(shared::somekawa::washed(st));
            c.inv_dirty = true;
        }
        true
    }

    /// Des jūbako pour la photo : nu et teints, fermes et ouverts, sur le sol, au mur, au plafond.
    pub(crate) fn demo_jubako(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 4];
        for z in -6..=8 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::PLANKS, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (k, (color, open)) in [(None, false), (None, true), (Some(shared::dyes::RED), false), (Some(shared::dyes::RED), true), (Some(shared::dyes::LIGHT_BLUE), false), (Some(shared::dyes::BLACK), true), (Some(shared::dyes::YELLOW), false)].into_iter().enumerate() {
            let p = [o[0] - 6 + 2 * k as i32, o[1], o[2]];
            self.world.set(p, jubako::block(color), jubako::meta(2, open));
        }
        // Au mur, tourne vers le joueur ; au plafond, tourne vers le bas.
        for x in -3..=3 {
            self.world.set([o[0] + x, o[1], o[2] + 3], blocks::PLANKS, 0);
            self.world.set([o[0] + x, o[1] + 1, o[2] + 3], blocks::PLANKS, 0);
        }
        self.world.set([o[0] - 1, o[1] + 1, o[2] + 2], jubako::block(Some(shared::dyes::GREEN)), jubako::meta(5, true));
        self.world.set([o[0] + 1, o[1] + 1, o[2] + 2], jubako::block(Some(shared::dyes::PURPLE)), jubako::meta(5, false));
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn join(srv: &mut Server, at: [f64; 3]) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    /// D13e : un jūbako pose s'ouvre, se remplit, se casse en gardant son contenu, se repose plein ; on n'y met pas
    /// de jūbako ; un bloc dessus l'empeche de s'ouvrir ; teint, le kama le rend nu.
    #[test]
    fn the_jubako_keeps_its_contents() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        let _rx = join(&mut srv, [0.5, y as f64, -2.5]);
        let red = jubako::block(Some(shared::dyes::RED));
        // Pose sur le sol : il regarde en haut.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(red as shared::items::Id, 1));
        let floor = [0, y - 1, 0];
        srv.on_msg(1, ClientMsg::Use { target: Some((floor, [0, y, 0])), hit: [128; 3] });
        let at = [0, y, 0];
        assert_eq!(srv.world.get(at), Some((red, jubako::meta(2, false))));
        // Il s'ouvre, on y range des diamants ; pas un jūbako.
        srv.on_msg(1, ClientMsg::Use { target: Some((at, [0, y + 1, 0])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].window, Win::Chest(at));
        assert!(srv.world.get(at).is_some_and(|(_, m)| m & jubako::OPEN != 0), "le couvercle s'ouvre");
        srv.world.chests.get_mut(&at).unwrap()[4] = Some(Stack::new(items::DIAMOND, 12));
        srv.clients.get_mut(&1).unwrap().cursor = Some(Stack::new(jubako::START as shared::items::Id, 1));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Cont(0), right: false, shift: false });
        assert!(srv.world.chests[&at][0].is_none(), "pas de jūbako dans un jūbako");
        srv.clients.get_mut(&1).unwrap().cursor = None;
        assert!(!srv.insert_into(at, Stack::new(jubako::START as shared::items::Id, 1), [0, -1, 0]), "ni par une tremie");
        srv.on_msg(1, ClientMsg::CloseWindow);
        assert!(srv.world.get(at).is_some_and(|(_, m)| m & jubako::OPEN == 0), "il se referme");
        // Casse : un seul objet, qui garde les diamants.
        srv.digger = Some(1);
        srv.break_block(at, true);
        srv.digger = None;
        assert_eq!(srv.world.get(at).map(|x| x.0), Some(AIR));
        let drops: Vec<Stack> = srv.drops.iter().map(|d| d.stack).collect();
        assert_eq!(drops.len(), 1);
        let st = drops[0];
        assert!(st.id == red as shared::items::Id && st.art != 0);
        assert_eq!(srv.jubako[&st.art][4], Some(Stack::new(items::DIAMOND, 12)));
        // Repose : les diamants sont dedans.
        srv.drops.clear();
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(st);
        srv.on_msg(1, ClientMsg::Use { target: Some((floor, at)), hit: [128; 3] });
        assert_eq!(srv.world.chests[&at][4], Some(Stack::new(items::DIAMOND, 12)));
        // Un bloc au-dessus l'empeche de s'ouvrir.
        srv.world.set([0, y + 1, 0], blocks::STONE, 0);
        srv.on_msg(1, ClientMsg::Use { target: Some((at, [0, y + 1, 0])), hit: [128; 3] });
        assert_ne!(srv.clients[&1].window, Win::Chest(at));
        // Une explosion le fait tomber entier.
        srv.blast = 1;
        srv.explode_with(Vec3::new(0.5, y as f64 + 0.5, 1.5), 4.0, false);
        assert!(srv.drops.iter().any(|d| d.stack.id == red as shared::items::Id && d.stack.art == st.art), "{:?}", srv.drops.iter().map(|d| d.stack).collect::<Vec<_>>());
        // Le kama plein d'eau le rend nu, contenu compris.
        let kama = [3, y, 3];
        srv.world.set(kama, blocks::KAMA, crate::chaudron::kama_meta(crate::chaudron::KAMA_WATER, 3));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(st);
        srv.clients.get_mut(&1).unwrap().sel = 0;
        srv.on_msg(1, ClientMsg::Use { target: Some((kama, [3, y + 1, 3])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].inv[0], Some(Stack { id: jubako::START as shared::items::Id, ..st }));
        assert_eq!(srv.world.get(kama).map(|x| crate::chaudron::kama_level(x.1)), Some(2));
    }
}
