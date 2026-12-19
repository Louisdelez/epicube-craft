//! Les ema d'invocation cote serveur (D17b ; les regles dans `shared::ema`) : faire paraitre une creature, changer une
//! stele maudite, faire paraitre un petit, le lanceur.
use super::*;
use shared::ema;
use shared::mobs as mk;

impl Server {
    /// Le paisible refuse-t-il cette creature ? (comme /invoquer)
    fn ema_refused(&self, kind: shared::mobs::Espece) -> bool {
        self.rules.difficulty == shared::rules::PEACEFUL && mk::hostile(kind) && kind != mk::WYRM
    }

    /// L'ema tenu s'en va (sauf en creatif).
    fn ema_spend(&mut self, id: u32) {
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
            c.inv_dirty = true;
        }
    }

    /// Fait paraitre une creature adulte, comme /invoquer ; son numero.
    pub(crate) fn ema_spawn(&mut self, kind: shared::mobs::Espece, at: Vec3, baby: bool) -> u32 {
        let mob = self.next_drop;
        self.spawn_mob(kind, at, if baby { -mk::BABY_TIME } else { 1.0 }, mk::max_hp(kind));
        if !baby {
            self.monster_finalize(mob);
        }
        mob
    }

    /// Un ema utilise sur le bloc `pos`, par sa face `place` (SpawnEggItem.useOn) : sur une stele maudite, en
    /// creatif, il change sa creature ; ailleurs, la creature parait.
    pub(crate) fn ema_use(&mut self, id: u32, pos: [i32; 3], place: [i32; 3], kind: shared::mobs::Espece) -> bool {
        let Some((b, m)) = self.world.get(pos) else { return false };
        let creative = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
        if b == blocks::SPAWNER {
            // Un genre qui ne tient pas dans la metadonnee va dans la parure de la case.
            let (meta, art) = u8::try_from(kind).map_or((0, kind as u64), |k| (k, 0));
            if creative && (m != meta || self.world.art(pos) != art) {
                self.world.set(pos, blocks::SPAWNER, meta);
                self.world.set_art(pos, art);
            }
            return true;
        }
        if self.ema_refused(kind) {
            self.info(id, "En paisible, les créatures hostiles ne viennent pas");
            return true;
        }
        let top = |b: blocks::B, m: u8| blocks::boxes(b, m, true, |_, _| AIR).iter().map(|bx| bx[4]).fold(0.0f32, f32::max);
        let passable = blocks::boxes(b, m, true, |_, _| AIR).is_empty();
        let cell = ema::spawn_cell(pos, place, passable);
        let Some((cb, cm)) = self.world.get(cell) else { return false };
        // Par le dessus d'un bloc plus haut qu'un bloc (cloture, muret), elle se tient dessus.
        let from_top = cell != pos && place == [pos[0], pos[1] + 1, pos[2]];
        let lift = ema::lift(top(cb, cm), from_top.then(|| top(b, m)));
        let at = Vec3::new(cell[0] as f64 + 0.5, cell[1] as f64 + lift, cell[2] as f64 + 0.5);
        self.ema_spawn(kind, at, false);
        self.ema_spend(id);
        true
    }

    /// Un ema utilise sur une creature (Mob.checkAndHandleImportantInteractions) : de son genre, et si elle peut etre
    /// petite, un petit parait a cote d'elle. Vrai si le geste est pris.
    pub(crate) fn ema_on_mob(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(kind) = self.clients.get(&id).and_then(|c| c.inv[c.sel]).and_then(|st| ema::kind_of(st.id)) else { return false };
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id) else { return false };
        if m.espece() != kind || !ema::can_be_baby(kind) {
            return false;
        }
        let at = m.pos;
        self.ema_spawn(kind, at, true);
        self.ema_spend(id);
        true
    }

    /// Le lanceur lance un ema : la creature parait devant lui (SpawnEggItem, DispenseItemBehavior).
    pub(crate) fn ema_dispense(&mut self, front: [i32; 3], kind: shared::mobs::Espece, upward: bool) -> bool {
        if self.ema_refused(kind) {
            return false;
        }
        let Some((b, m)) = self.world.get(front) else { return false };
        let inside = blocks::boxes(b, m, true, |_, _| AIR).iter().map(|bx| bx[4]).fold(0.0f32, f32::max);
        let lift = if upward { 0.0 } else { ema::lift(inside, None) };
        self.ema_spawn(kind, Vec3::new(front[0] as f64 + 0.5, front[1] as f64 + lift, front[2] as f64 + 0.5), false);
        true
    }

    /// EPICUBE_DEMO=ema : un pre ou paraissent quelques creatures de leurs ema ; le joueur, en creatif, a neuf ema dans
    /// sa barre.
    pub(crate) fn demo_ema(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -8..=8 {
            for dz in -2..=9 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::GRASS, 0);
                for y in 0..5 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], AIR, 0);
                }
            }
        }
        for (k, kind) in DEMO_KINDS.iter().enumerate() {
            let at = Vec3::new(o[0] as f64 - 5.5 + 2.2 * k as f64, o[1] as f64, o[2] as f64 + 6.5);
            let mob = self.ema_spawn(*kind, at, false);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                m.yaw = std::f64::consts::PI;
            }
        }
        self.time = 6000.0 / 24000.0;
    }
}

/// Les creatures de la vitrine des ema, et les ema de la barre.
pub const DEMO_KINDS: [shared::mobs::Espece; 6] = [mk::COW, mk::SHEEP, mk::CHICKEN, mk::OKAMI, mk::KITSUNE, mk::PANDA];
pub const DEMO_BAR: [shared::mobs::Espece; 9] = [mk::COW, mk::SHEEP, mk::CHICKEN, mk::ZOMBIE, mk::SKELETON, mk::BOMBYX, mk::OKAMI, mk::KITSUNE, mk::NIO];

#[cfg(test)]
mod tests {
    use super::*;

    /// D17b : l'ema fait paraitre sa creature devant la face visee, dans l'herbe a sa place, sur une cloture
    /// dessus ; l'ema s'en va en survie ; en paisible, pas d'hostile ; sur une stele, en creatif seulement ; sur une
    /// creature de son genre, un petit ; le lanceur.
    #[test]
    fn the_ema_summons_its_creature() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
                for dy in 0..4 {
                    srv.world.set([x, y + dy, z], AIR, 0);
                }
            }
        }
        srv.mobs.clear();
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 2.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        let cow = ema::ema(mk::COW).unwrap();
        c.inv[0] = Some(Stack::new(cow, 3));
        srv.clients.insert(1, c);
        // Sur le sol : un cerf adulte au-dessus, l'ema s'en va.
        assert!(srv.ema_use(1, [8, y - 1, 8], [8, y, 8], mk::COW));
        let m = srv.mobs.last().unwrap();
        assert_eq!((m.kind, m.age >= 0.0, m.pos), (mk::COW, true, Vec3::new(8.5, y as f64, 8.5)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        // Dans l'herbe haute : a sa place.
        srv.world.set([4, y, 4], blocks::TALLGRASS, 0);
        assert!(srv.ema_use(1, [4, y, 4], [4, y + 1, 4], mk::COW));
        assert_eq!(srv.mobs.last().unwrap().pos, Vec3::new(4.5, y as f64, 4.5));
        // Sur une cloture, par le dessus : debout dessus.
        let fence = shared::woods::id(shared::woods::FENCE, shared::woods::HINOKI);
        srv.world.set([12, y, 12], fence, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(cow, 3));
        assert!(srv.ema_use(1, [12, y, 12], [12, y + 1, 12], mk::COW));
        assert!((srv.mobs.last().unwrap().pos.y - (y as f64 + 1.5)).abs() < 1e-6);
        // Sur une creature de son genre : un petit.
        let parent = srv.mobs[0].id;
        let n = srv.mobs.len();
        assert!(srv.ema_on_mob(1, parent));
        assert_eq!(srv.mobs.len(), n + 1);
        assert!(srv.mobs.last().unwrap().age < 0.0);
        // Un ema d'oni sur un cerf : rien.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(ema::ema(mk::ZOMBIE).unwrap(), 1));
        assert!(!srv.ema_on_mob(1, parent));
        // En paisible, pas d'oni.
        srv.rules.difficulty = shared::rules::PEACEFUL;
        let n = srv.mobs.len();
        assert!(srv.ema_use(1, [8, y - 1, 3], [8, y, 3], mk::ZOMBIE));
        assert_eq!(srv.mobs.len(), n);
        srv.rules.difficulty = shared::rules::NORMAL;
        // La stele maudite : en survie, rien ; en creatif, elle change.
        srv.world.set([2, y, 2], blocks::SPAWNER, mk::ZOMBIE as u8);
        let fox = ema::ema(mk::KITSUNE).unwrap();
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(fox, 1));
        assert!(srv.ema_use(1, [2, y, 2], [2, y + 1, 2], mk::KITSUNE));
        assert_eq!(srv.world.get([2, y, 2]), Some((blocks::SPAWNER, mk::ZOMBIE as u8)));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        assert!(srv.ema_use(1, [2, y, 2], [2, y + 1, 2], mk::KITSUNE));
        assert_eq!(srv.world.get([2, y, 2]), Some((blocks::SPAWNER, mk::KITSUNE as u8)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1), "le creatif garde son ema");
        // Le lanceur : devant lui.
        let n = srv.mobs.len();
        assert!(srv.ema_dispense([6, y, 10], mk::PIG, false));
        assert_eq!((srv.mobs.len(), srv.mobs.last().unwrap().kind), (n + 1, mk::PIG));
    }
}
