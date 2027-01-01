//! L'io-mochi, le mochi de soufre (le sulfur cube de Minecraft 26.3) :
//! - gros (8 PV, 0,98 de cote) ou petit (4 PV, la moitie : son « petit », qui grandit en 20 minutes ; le mochi le
//!   fait grandir d'un dixieme, la tanpopo doree l'en empeche) ; il ne frappe personne ;
//! - sans rien dans le ventre, il saute au hasard (un saut tous les 10 a 40 ticks : 0,42 de haut, 0,24 bloc par tick
//!   de cote, 0,18 pour le petit) ; le gros suit a 10 blocs qui tient un bloc qu'il avalerait ; dans l'eau, il flotte ;
//! - le gros avale un bloc plein : jete au sol (sauf sans la regle `mobGriefing`), ou tendu d'un clic droit (l'ancien
//!   tombe) ; il ne bouge plus de lui-meme et prend la physique de sa famille (`shared::iomochi`) : la pesanteur, le
//!   frottement au sol (0,454 de perte par tick a l'ordinaire, fois le sien), le frein dans l'air (0,09 fois le
//!   sien), le rebond a l'atterrissage, et dans l'eau il flotte ou coule ;
//! - frappe, il ne prend aucun mal : il part comme un ballon, d'autant plus loin que le coup est fort (0,5 + un
//!   dixieme des degats + 0,5 par niveau de Recul, fois 1 moins sa resistance), selon ses poussees ; aucun tir, aucune
//!   explosion, aucune chute ne le blesse ; le feu, si ;
//! - les cisailles lui otent son bloc ; le seau prend le gros qui ne brule pas, avec son bloc ;
//! - avec l'explosif dans le ventre, le briquet, le feu ou la lave allument sa meche (120 ticks), une explosion
//!   voisine aussi (15 a 44 ticks) ; elle brulee, il saute (puissance 3) sans laisser de petits ;
//! - mort, le gros laisse son bloc, 1 a 2 points d'experience, et deux petits ; le petit, rien.
use super::*;
use shared::iomochi::{arch, phys, LIT};

/// La meche allumee a la main, au feu (TntBlock) ; par une explosion voisine, 15 a 44 ticks.
pub(crate) const FUSE: i32 = 120;

/// Ce que porte un io-mochi.
#[derive(Clone, Copy, Default)]
pub(crate) struct Io {
    /// Le bloc avale.
    pub(crate) block: Option<B>,
    /// Sa meche (0 : eteinte).
    pub(crate) fuse: i32,
    /// Les ticks avant son prochain saut.
    pub(crate) hop: i32,
    /// Il a saute : ni bloc, ni petits.
    pub(crate) blown: bool,
    shown: i16,
}

impl Io {
    fn state(&self) -> i16 {
        self.block.map_or(0, |b| b as i16) | if self.fuse > 0 { LIT } else { 0 }
    }
}

/// Un bloc qu'il avalerait.
pub(crate) fn swallows(id: shared::items::Id) -> bool {
    shared::blocks::is_block_item(id) && arch(id as B).is_some()
}

/// L'etat a montrer a qui arrive.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::IO_MOCHI).then(|| m.io.state()).filter(|s| *s > 0)
}

/// Il a un bloc dans le ventre : rien ne le blesse, que le feu.
pub(crate) fn armored(m: &Mob) -> bool {
    m.kind == mk::IO_MOCHI && m.io.block.is_some()
}

/// Un coup le lance (LivingEntity.knockback, aux poussees de sa famille) : `dmg` les degats du coup, `kb` le niveau
/// de Recul.
pub(crate) fn launch(m: &mut Mob, from: Vec3, dmg: f64, kb: f64) {
    let Some(a) = m.io.block.and_then(arch) else { return };
    let ph = phys(a);
    let s = (0.5 + 0.1 * dmg + 0.5 * kb) * (1.0 - ph.resist);
    if s <= 0.0 {
        return;
    }
    let dir = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
    let v = m.vel / 20.0;
    let up = if m.on_ground { 0.0 } else { v.y * 0.5 };
    let v = Vec3::new(v.x * 0.5 + dir.x * s * ph.push, up + s * ph.lift * 2.5, v.z * 0.5 + dir.z * s * ph.push);
    m.vel = v * 20.0 * shared::physics::ELAN;
    m.on_ground = false;
}

impl Server {
    /// Clic droit sur un io-mochi : le seau, les cisailles, le briquet, le mochi au petit, un bloc a avaler. Vrai si
    /// c'est traite.
    pub(crate) fn io_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (held, creative, eye) = (c.held(), c.mode == shared::rules::CREATIVE, c.eye());
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::IO_MOCHI && m.hp > 0.0 && !m.dead) else { return false };
        if eye.distance(m.pos) > 6.0 {
            return false;
        }
        let (big, lit, at) = (m.age >= 0.0, m.io.fuse > 0, m.pos);
        let spend = |srv: &mut Server, back: Option<Stack>| {
            if creative && back.is_none() {
                return;
            }
            if let Some(c) = srv.clients.get_mut(&id) {
                c.inv[c.sel] = match (back, c.inv[c.sel]) {
                    (Some(b), _) => Some(b),
                    (None, Some(st)) if st.n > 1 => Some(Stack { n: st.n - 1, ..st }),
                    _ => None,
                };
                c.inv_dirty = true;
            }
        };
        match held {
            // Le seau prend le gros qui ne brule pas, avec ce qu'il a avale.
            Some(items::BUCKET) if big && !lit => {
                let art = m.io.block.map_or(0, |b| b as u64);
                self.mobs.retain(|m| m.id != mob_id);
                self.broadcast(ServerMsg::MobRemove { id: mob_id }, None);
                let filled = Stack { art, ..Stack::new(items::IO_MOCHI_BUCKET, 1) };
                if creative {
                    if let Some(c) = self.clients.get_mut(&id) {
                        let _ = items::add_to(&mut c.inv, filled);
                        c.inv_dirty = true;
                    }
                } else {
                    spend(self, Some(filled));
                }
                self.sound(cell(at), shared::proto::sound::IO_MOCHI, 1);
                true
            }
            // Les cisailles lui otent son bloc.
            Some(items::SHEARS) if m.io.block.is_some() && !lit => {
                let b = m.io.block.take().unwrap_or(AIR);
                self.spawn_drop(at + Vec3::Y * 0.6, Vec3::Y * 2.5, Stack::new(b as shared::items::Id, 1), 0.5);
                self.wear_held(id);
                self.sound(cell(at), shared::proto::sound::IO_MOCHI, 1);
                true
            }
            // Le briquet allume l'explosif qu'il a avale.
            Some(items::LIGHTER) if m.io.block == Some(EXPLOSIVE) && !lit => {
                m.io.fuse = FUSE;
                self.wear_held(id);
                self.sound(cell(at), shared::proto::sound::CHOCHIN, 1);
                true
            }
            // Le mochi fait grandir le petit d'un dixieme de ce qui lui reste.
            Some(items::MOCHI) if !big => {
                m.mange_et_grandit();
                spend(self, None);
                self.sound(cell(at), shared::proto::sound::IO_MOCHI, 5);
                true
            }
            // Un bloc a avaler : l'ancien tombe.
            Some(h) if big && !lit && swallows(h) => {
                if let Some(old) = m.io.block.replace(h as B) {
                    self.spawn_drop(at + Vec3::Y * 0.6, Vec3::Y * 2.5, Stack::new(old as shared::items::Id, 1), 0.5);
                }
                spend(self, None);
                self.sound(cell(at), shared::proto::sound::IO_MOCHI, 0);
                true
            }
            _ => false,
        }
    }

    /// Le seau d'io-mochi se vide sur `at` : le gros, et son bloc.
    pub(crate) fn release_io(&mut self, bucket: Stack, at: [i32; 3]) {
        let id = self.next_drop;
        self.spawn_mob(mk::IO_MOCHI, Vec3::new(at[0] as f64 + 0.5, at[1] as f64, at[2] as f64 + 0.5), 0.0, mk::max_hp(mk::IO_MOCHI));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.kept = true;
            m.io.block = (bucket.art > 0).then_some(bucket.art as B).filter(|b| arch(*b).is_some());
        }
    }

    /// Le gros meurt (sans sauter) : deux petits.
    pub(crate) fn io_split(&mut self, at: Vec3) {
        for dx in [-0.25, 0.25] {
            self.spawn_mob(mk::IO_MOCHI, at + Vec3::new(dx, 0.3, dx * 0.5), -mk::BABY_TIME, mk::max_hp(mk::IO_MOCHI) * 0.5);
        }
    }

    /// Une explosion allume la meche des io-mochi a l'explosif voisins (15 a 44 ticks).
    pub(crate) fn io_chain(&mut self, at: Vec3, r: f64) {
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::IO_MOCHI && !m.dead && m.io.block == Some(EXPLOSIVE) && m.io.fuse == 0 && m.pos.distance(at) < r * 2.0) {
            m.io.fuse = 15 + self.rng.range(0, 30);
        }
    }

    /// Vitrine : un pre, des io-mochi gros et petits, l'un a la pierre, l'un a la laine, l'un a l'explosif.
    pub(crate) fn demo_io(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, block, baby) in [(-3.0, 5.0, None, false), (-1.0, 6.5, Some(STONE), false), (1.2, 6.0, Some(WOOL), false), (3.2, 5.5, Some(EXPLOSIVE), false), (0.0, 4.0, None, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::IO_MOCHI, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, mk::max_hp(mk::IO_MOCHI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.pet.kept, m.yaw, m.io.block, m.io.hop) = (true, std::f64::consts::PI, block, 400);
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'io-mochi : son repas, sa meche, ses sauts ou sa physique de ballon.
    pub(super) fn io_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let big = m.age >= 0.0;
        let wet = self.srv.world.get(cell(m.pos + Vec3::Y * h * 0.5)).is_some_and(|(b, _)| b == WATER);
        // Il avale un bloc jete a ses pieds.
        if big && m.io.block.is_none() && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            let near = |d: &crate::Drop| d.delay <= 0.0 && self.reste(d) > 0 && swallows(d.stack.id) && (d.pos.x - m.pos.x).abs() < hw + 0.3 && (d.pos.z - m.pos.z).abs() < hw + 0.3 && d.pos.y > m.pos.y - 0.5 && d.pos.y < m.pos.y + h + 0.5;
            if let Some(i) = self.srv.drops.iter().position(near) {
                let b = self.srv.drops[i].stack.id as B;
                self.prendre(self.srv.drops[i].id, 1);
                m.io.block = Some(b);
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::IO_MOCHI, pitch: 0 }));
            }
        }
        // G23 : chaud (la roche ardente avalee), il brule d'un point ce qui le touche (doPush, sulfur_cube_hot).
        if m.io.block.and_then(arch) == Some(shared::iomochi::Arch::Hot) {
            let touch = |p: Vec3, w: f64, tall: f64| (p.x - m.pos.x).abs() < hw + w && (p.z - m.pos.z).abs() < hw + w && p.y < m.pos.y + h && p.y + tall > m.pos.y;
            for p in players.iter().filter(|p| !p.3 && touch(p.1, 0.3, 1.8)) {
                acts.push(Act::Scald(p.0, false, m.id));
            }
            for v in self.srv.mobs.iter().filter(|v| v.id != m.id && v.hp > 0.0 && !mk::spectral(v.kind)) {
                let (vw, vh) = v.dims();
                if touch(v.pos, vw, vh) {
                    acts.push(Act::Scald(v.id, true, m.id));
                }
            }
        }
        // La meche : le feu, la lave l'allument ; brulee, il saute.
        let explosive = m.io.block == Some(EXPLOSIVE);
        if explosive && m.io.fuse == 0 && (m.fire > 0 || self.srv.world.get(cell(m.pos)).is_some_and(|(b, _)| matches!(b, FIRE | LAVA))) {
            m.io.fuse = FUSE;
        }
        if m.io.fuse > 0 {
            m.io.fuse -= 1;
            if m.io.fuse == 0 {
                m.io.blown = true;
                m.dead = true;
                acts.push(Act::Explode(m.pos + Vec3::Y * h * 0.5, 3.0));
            }
        }
        let mut v = m.vel / 20.0;
        match m.io.block.and_then(arch).map(phys) {
            Some(ph) => {
                if wet {
                    v *= 0.8;
                    v.y += if ph.floats { 0.04 } else { -0.02 };
                } else {
                    v.y -= shared::physics::G_TICK;
                    if m.on_ground {
                        let keep = (1.0 - 0.454 * ph.friction).max(0.0);
                        v.x *= keep;
                        v.z *= keep;
                    } else {
                        let keep = (1.0 - 0.09 * ph.drag).max(0.0);
                        v.x *= keep;
                        v.z *= keep;
                        v.y *= (1.0 - 0.02 * ph.drag).max(0.0);
                    }
                }
            }
            None => {
                if wet {
                    v *= 0.8;
                    v.y += 0.04;
                } else if m.on_ground {
                    v.x *= 0.546;
                    v.z *= 0.546;
                    m.io.hop -= 1;
                    if m.io.hop <= 0 {
                        // Le gros suit qui tient un bloc qu'il avalerait.
                        let lure = big.then(|| players.iter().filter(|p| !p.3 && p.2.is_some_and(swallows) && p.1.distance(m.pos) < 10.0).map(|p| p.1).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)))).flatten();
                        let dir = match lure {
                            Some(p) => Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z).normalize_or_zero(),
                            None => {
                                let a = self.rng.d() * std::f64::consts::TAU;
                                Vec3::new(a.sin(), 0.0, a.cos())
                            }
                        };
                        let pace = if big { 0.24 } else { 0.18 };
                        v = Vec3::new(dir.x * pace, 0.42, dir.z * pace) * shared::physics::ELAN;
                        if dir != Vec3::ZERO {
                            m.yaw = dir.x.atan2(dir.z);
                        }
                        m.io.hop = if lure.is_some() { self.rng.range(10, 21) } else { self.rng.range(10, 41) };
                        acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::IO_MOCHI, pitch: if big { 2 } else { 7 } }));
                    }
                    v.y -= shared::physics::G_TICK;
                } else {
                    v.x *= 0.91;
                    v.z *= 0.91;
                    v.y -= shared::physics::G_TICK;
                }
            }
        }
        let falling = v.y;
        m.vel = v * 20.0;
        let was = m.on_ground;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        // Le petit retombe d'un saut : un bruit mou.
        if r.on_ground && !was && !big && falling < -0.2 {
            acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::IO_MOCHI, pitch: 6 }));
        }
        // Le rebond : ce qu'il garde de sa chute en touchant le sol.
        if let Some(ph) = m.io.block.and_then(arch).map(phys) {
            let up = -falling * ph.bounce;
            if r.on_ground && !was && up > shared::physics::G_TICK * 2.0 {
                m.vel.y = up * 20.0;
                m.on_ground = false;
                if up > 0.15 {
                    acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::IO_MOCHI, pitch: 3 }));
                }
            }
        }
        let state = m.io.state();
        if state != m.io.shown {
            m.io.shown = state;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -2..=3 {
            for dx in -2..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -8..=40 {
            for dx in -8..=40 {
                for dy in -2..=20 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    fn tick(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    fn join(srv: &mut Server, at: [f64; 3], held: Stack) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(held);
        c.sel = 0;
        srv.clients.insert(1, c);
    }

    /// D10t : il avale le bloc tendu ; frappe, il ne prend rien et part comme un ballon, la laine moins loin que le
    /// nori ; les cisailles le vident ; le seau le prend avec son bloc ; mort, deux petits.
    #[test]
    fn the_io_mochi_swallows_and_rolls() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        let a = srv.next_drop;
        srv.spawn_mob(mk::IO_MOCHI, Vec3::new(8.5, y, 8.5), 0.0, 8.0);
        join(&mut srv, [8.5, y, 6.5], Stack::new(NORI_BLOCK, 2));
        assert!(srv.io_interact(1, a));
        assert_eq!(srv.mobs.iter().find(|m| m.id == a).unwrap().io.block, Some(NORI_BLOCK));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        tick(&mut srv, 20);
        // Un coup de poing : aucun mal, il roule loin (le nori : la balle de golf).
        let reach = |srv: &mut Server, id: u32| {
            let z0 = srv.mobs.iter().find(|m| m.id == id).unwrap().pos.z;
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
                launch(m, Vec3::new(8.5, y, 6.5), 1.0, 0.0);
            }
            tick(srv, 80);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            assert_eq!(m.hp, 8.0);
            m.pos.z - z0
        };
        let golf = reach(&mut srv, a);
        // La laine (le ballon de plage) freine dans l'air et part moins loin.
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            m.io.block = Some(WOOL);
            m.pos = Vec3::new(8.5, y, 8.5);
        }
        tick(&mut srv, 5);
        let beach = reach(&mut srv, a);
        assert!(golf > 3.0 && beach > 0.5 && golf > beach * 1.5, "{golf} {beach}");
        assert_eq!(taken(srv.mobs.iter_mut().find(|m| m.id == a).unwrap(), 10.0), 0.0);

        // Les cisailles le vident ; le seau prend le gros avec son bloc.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack { dur: items::max_dur(items::SHEARS), ..Stack::new(items::SHEARS, 1) });
        let at = srv.mobs.iter().find(|m| m.id == a).unwrap().pos;
        srv.clients.get_mut(&1).unwrap().pos = [at.x, y, at.z - 2.0];
        assert!(srv.io_interact(1, a));
        assert_eq!(srv.mobs.iter().find(|m| m.id == a).unwrap().io.block, None);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            m.io.block = Some(STONE);
        }
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        assert!(srv.io_interact(1, a));
        assert!(srv.mobs.iter().all(|m| m.id != a));
        let bucket = srv.clients[&1].inv[0].unwrap();
        assert_eq!((bucket.id, bucket.art), (items::IO_MOCHI_BUCKET, STONE as u64));
        let b = srv.next_drop;
        srv.release_io(bucket, [12, y as i32, 12]);
        assert_eq!(srv.mobs.iter().find(|m| m.id == b).unwrap().io.block, Some(STONE));

        // Vide et tue, le gros laisse deux petits.
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == b) {
            m.io.block = None;
            m.hp = 0.0;
        }
        tick(&mut srv, 2);
        let small = srv.mobs.iter().filter(|m| m.kind == mk::IO_MOCHI && m.age < 0.0).count();
        assert_eq!(small, 2);
    }

    /// Avec l'explosif dans le ventre, le briquet allume sa meche : 120 ticks, puis il saute, sans petits.
    /// G23 : la roche ardente avalee, il brule d'un point qui le touche ; pas le joueur sous resistance au feu.
    #[test]
    fn the_hot_io_mochi_scalds() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let a = srv.next_drop;
        srv.spawn_mob(mk::IO_MOCHI, Vec3::new(8.5, y, 8.5), 0.0, 8.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            m.io.block = Some(shared::awa::ARDENT);
        }
        join(&mut srv, [8.5, y, 9.2], Stack::new(NORI_BLOCK, 1));
        let hp = srv.clients[&1].hp;
        tick(&mut srv, 2);
        assert!(srv.clients[&1].hp < hp, "il brule");
        let c = srv.clients.get_mut(&1).unwrap();
        (c.hp, c.inv_t) = (20.0, 0.0);
        srv.give_effect(1, shared::effects::Effect::new(shared::effects::FIRE_RESISTANCE, 0, 600));
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            m.pos = Vec3::new(8.5, y, 8.5);
        }
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 9.2];
        tick(&mut srv, 2);
        assert_eq!(srv.clients[&1].hp, 20.0, "la resistance au feu le garde");
    }

    #[test]
    fn the_explosive_io_mochi_blows() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        let a = srv.next_drop;
        srv.spawn_mob(mk::IO_MOCHI, Vec3::new(8.5, y, 8.5), 0.0, 8.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            m.io.block = Some(EXPLOSIVE);
        }
        join(&mut srv, [8.5, y, 4.5], Stack { dur: items::max_dur(items::LIGHTER), ..Stack::new(items::LIGHTER, 1) });
        assert!(srv.io_interact(1, a));
        tick(&mut srv, (FUSE - 1) as usize);
        assert!(srv.mobs.iter().any(|m| m.id == a), "pas encore");
        tick(&mut srv, 2);
        assert!(srv.mobs.iter().all(|m| m.id != a && m.kind != mk::IO_MOCHI), "il a saute, sans petits");
    }
}
