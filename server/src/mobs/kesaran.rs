//! Le kesaran-pasaran, la boule de duvet blanc qui porte bonheur et rapporte les objets (Allay de Minecraft 26.3 : Allay.mobInteract,
//! Allay.wantsToPickUp, AllayAi, GoAndGiveItemsToTarget, StayCloseToTarget) :
//! - 20 PV, 0,35 x 0,6 ; il vole, ne tombe pas, fuit l'eau ; il se soigne d'un point tous les 10 ticks ;
//! - un objet tendu : il en prend un (le joueur le perd, sauf en creatif), le tient et aime ce joueur ; la main vide,
//!   on lui reprend ce qu'il tient, et il n'aime plus personne ;
//! - tenant un objet, il ramasse les objets pareils (de meme sorte, quelle que soit leur parure) a 32 blocs de lui et de
//!   celui qu'il aime, a 1,3 bloc de son corps, dans un sac d'une pile ; pas si les creatures n'ont pas le droit de
//!   toucher au monde (mobGriefing) ;
//! - son sac plein, ou plus rien a ramasser, il le porte a celui qu'il aime et le lui lance a 3 blocs ; il ne ramasse
//!   plus rien pendant 3 secondes ;
//! - un taiko (le bloc musical) qui sonne a 16 blocs pendant qu'il tient un objet devient son taiko prefere pour
//!   30 secondes (chaque coup les relance) : il y porte son sac, au-dessus du tambour, plutot qu'a son ami ;
//! - sinon il reste a 4 blocs de celui qu'il aime, s'il est a 64 blocs ; sans ami, il vole au hasard ;
//! - celui qu'il aime ne peut pas le blesser ; frappe par un autre, il s'envole ;
//! - mort, il laisse ce qu'il tenait et son sac ; pas d'experience. Il ne s'en va pas ;
//! - a 10 blocs d'un chikuonki qui joue, il danse ; dansant, un eclat de suishō tendu le dedouble (le joueur perd
//!   l'eclat, sauf en creatif) ; ni l'un ni l'autre ne se dedouble plus pendant 5 minutes (Allay.duplicateAllay,
//!   DUPLICATION_COOLDOWN_TICKS).
use super::*;
use compagnons::owner_key;

/// Les bruits du kesaran (`sound::KESARAN`).
pub const S_AMBIENT_ITEM: u8 = 0;
pub const S_AMBIENT: u8 = 1;
pub const S_GIVEN: u8 = 2;
pub const S_TAKEN: u8 = 3;
pub const S_THROW: u8 = 4;
/// Il se dedouble : un carillon, des coeurs.
pub const S_DUPLICATED: u8 = 5;

/// Il danse a 10 blocs d'un chikuonki qui joue (la portee de JUKEBOX_PLAY).
pub const DANCE_RANGE: f64 = 10.0;
/// Le repos apres un dedoublement : 6 000 ticks.
pub const DUPLICATION_REST: i32 = 6000;

/// Le repos apres avoir lance son sac (ITEM_PICKUP_COOLDOWN_TICKS).
pub const PICKUP_REST: i32 = 60;
/// Le temps qu'il garde un taiko en tete (LIKED_NOTEBLOCK_COOLDOWN_TICKS).
pub const NOTE_MEMORY: i32 = 600;
/// Il entend un taiko a 16 blocs.
pub const NOTE_RANGE: f64 = 16.0;
/// Il cherche les objets a 32 blocs.
pub const SEEK_RANGE: f64 = 32.0;
/// Il suit son ami a 64 blocs, et se tient a 4 de lui.
pub const LIKED_RANGE: f64 = 64.0;
const CLOSE: f64 = 4.0;
/// Il lance son sac a 3 blocs de sa cible.
const THROW_RANGE: f64 = 3.0;
/// Il ramasse a 1,3 bloc de son corps (sa boite elargie d'un bloc).
const REACH: f64 = 1.3;
/// Ses allures (blocs par seconde) : vers son ami ou sa cible, vers un objet, au hasard (Allay : 222 × (0,1 × k)²,
/// k valant 2,25, 1,75 et 1,0).
const FLY: f64 = 11.24;
const FETCH: f64 = 6.8;
const WANDER: f64 = 2.22;

#[derive(Clone, Debug, Default)]
pub(crate) struct Kesaran {
    /// Celui qu'il aime (sa cle de maitre).
    pub(crate) liked: Option<String>,
    /// Son sac : une pile d'objets pareils a celui qu'il tient.
    pub(crate) bag: Option<Stack>,
    /// Son taiko prefere, et le temps qu'il y pense encore.
    pub(crate) note: Option<([i32; 3], i32)>,
    pub(crate) pickup_cd: i32,
    goal: Option<Vec3>,
    /// Le temps avant de pouvoir se dedoubler encore.
    pub(crate) dup_cd: i32,
}

/// Les objets qu'il juge pareils : de la meme sorte (allayConsidersItemEqual), quelle que soit leur parure.
pub(crate) fn alike(held: &Stack, st: &Stack) -> bool {
    held.id == st.id
}

/// Ce que son sac peut encore prendre de cette pile (une seule pile, de memes objets que ce qu'il contient).
pub(crate) fn room(bag: &Option<Stack>, st: &Stack) -> u8 {
    let max = items::max_stack(st.id);
    match bag {
        None => max,
        Some(b) if b.id == st.id && b.dur == st.dur && b.ench == st.ench && b.art == st.art => max.saturating_sub(b.n),
        Some(_) => 0,
    }
}

impl Server {
    /// Un taiko vient de sonner : les kesaran qui tiennent un objet a 16 blocs en font leur taiko prefere, sauf si de
    /// la laine etouffe le son entre eux (G22 : VibrationSystem, OCCLUDES_VIBRATION_SIGNALS).
    pub(crate) fn kesaran_hear(&mut self, pos: [i32; 3]) {
        let at = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        let world = &self.world;
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::KESARAN && m.hp > 0.0 && m.hand.is_some()) {
            let ear = m.pos + Vec3::Y * 0.3;
            if m.pos.distance(at) <= NOTE_RANGE && !shared::sasayaki::occluded(|q| world.get(q).map_or(AIR, |x| x.0), at.to_array(), ear.to_array()) {
                m.kesaran.note = Some((pos, NOTE_MEMORY));
            }
        }
    }

    /// Ou porter son sac : au-dessus de son taiko prefere s'il sonne encore et qu'il est la, sinon a son ami.
    fn kesaran_target(&self, m: &Mob, scene: &compagnons::Scene) -> Option<Vec3> {
        if let Some((p, t)) = m.kesaran.note {
            if t > 0 && self.world.get(p).is_some_and(|(b, _)| b == blocks::NOTE) {
                return Some(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5));
            }
        }
        let o = m.kesaran.liked.as_ref().and_then(|k| scene.owners.get(k))?;
        (o.pos.distance(m.pos) <= LIKED_RANGE).then_some(o.pos + Vec3::Y)
    }

    /// L'objet pareil le plus proche, s'il peut le prendre.
    fn kesaran_wanted(&self, m: &Mob, friend: Option<Vec3>) -> Option<(u32, Vec3)> {
        let held = m.hand?;
        if !self.game.on(shared::gamerules::MOB_GRIEFING) || m.kesaran.pickup_cd > 0 {
            return None;
        }
        self.drops
            .iter()
            .filter(|d| alike(&held, &d.stack) && room(&m.kesaran.bag, &d.stack) > 0)
            .filter(|d| d.pos.distance(m.pos) <= SEEK_RANGE && friend.is_none_or(|f| f.distance(d.pos) <= SEEK_RANGE))
            .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
            .map(|d| (d.id, d.pos))
    }

    /// Il ramasse ce qui est a sa portee.
    fn kesaran_pick(&mut self, m: &mut Mob) {
        let Some(held) = m.hand else { return };
        let (_, h) = m.dims();
        let center = m.pos + Vec3::Y * h * 0.5;
        let mut gone = Vec::new();
        for d in self.drops.iter_mut() {
            if d.age < d.delay || !alike(&held, &d.stack) || d.pos.distance(center) > REACH + h * 0.5 {
                continue;
            }
            let n = room(&m.kesaran.bag, &d.stack).min(d.stack.n);
            if n == 0 {
                continue;
            }
            match &mut m.kesaran.bag {
                Some(b) => b.n += n,
                None => m.kesaran.bag = Some(Stack { n, ..d.stack }),
            }
            d.stack.n -= n;
            if d.stack.n == 0 {
                gone.push(d.id);
            }
        }
        if !gone.is_empty() {
            self.drops.retain(|d| !gone.contains(&d.id));
            for id in gone {
                self.broadcast(ServerMsg::DropRemove { id }, None);
            }
        }
    }

    /// Il lance son sac vers sa cible.
    fn kesaran_throw(&mut self, m: &mut Mob, to: Vec3) {
        let Some(st) = m.kesaran.bag.take() else { return };
        let from = m.pos + Vec3::Y * 0.3;
        let d = to - from;
        let flat = Vec3::new(d.x, 0.0, d.z);
        let vel = flat.normalize_or_zero() * (flat.length() * 1.5).min(4.0) + Vec3::Y * 2.0;
        self.spawn_drop(from, vel, st, 0.5);
        m.kesaran.pickup_cd = PICKUP_REST;
        self.sound(cell(m.pos), shared::proto::sound::KESARAN, S_THROW);
    }

    /// Un tick de kesaran.
    pub(super) fn kesaran_step(&mut self, m: &mut Mob, scene: &compagnons::Scene) {
        let (hw, h) = m.dims();
        m.kesaran.pickup_cd -= 1;
        m.kesaran.dup_cd = (m.kesaran.dup_cd - 1).max(0);
        if let Some((_, t)) = &mut m.kesaran.note {
            *t -= 1;
            if *t <= 0 {
                m.kesaran.note = None;
            }
        }
        // Il se soigne d'un point tous les 10 ticks.
        m.timer += 1.0;
        if m.timer >= 10.0 {
            m.timer = 0.0;
            m.hp = (m.hp + 1.0).min(m.max_hp());
        }
        if self.rng.range(0, 160) == 0 {
            self.sound(cell(m.pos), shared::proto::sound::KESARAN, if m.hand.is_some() { S_AMBIENT_ITEM } else { S_AMBIENT });
        }
        let friend = m.kesaran.liked.as_ref().and_then(|k| scene.owners.get(k)).map(|o| o.pos).filter(|p| p.distance(m.pos) <= LIKED_RANGE);
        let mut want: Option<(Vec3, f64)> = None;
        if m.panic > 0.0 {
            // Frappe : il s'envole, loin de qui l'a frappe.
            m.panic -= DT;
            let away = Vec3::new(m.pos.x - m.flee_from.x, 0.0, m.pos.z - m.flee_from.z).normalize_or_zero();
            want = Some((m.pos + away * 4.0 + Vec3::Y * 2.0, FLY));
        } else {
            self.kesaran_pick(m);
            let full = m.kesaran.bag.is_some_and(|b| b.n >= items::max_stack(b.id));
            let seek = if full { None } else { self.kesaran_wanted(m, friend) };
            if let Some((_, at)) = seek {
                want = Some((at, FETCH));
            } else if m.kesaran.bag.is_some() {
                // Son sac a porter.
                if let Some(t) = self.kesaran_target(m, scene) {
                    if t.distance(m.pos + Vec3::Y * h * 0.5) <= THROW_RANGE {
                        // Exploits de son ami : un objet rapporte, ou un kagami-mochi porte au taiko.
                        let to_note = m.kesaran.note.is_some_and(|(p, t)| t > 0 && self.world.get(p).is_some_and(|(b, _)| b == blocks::NOTE));
                        let cake = m.kesaran.bag.is_some_and(|b| b.id == shared::kagami::KAGAMI as u16);
                        if let Some(f) = m.kesaran.liked.as_ref().and_then(|k| scene.owners.get(k)).map(|o| o.id) {
                            use shared::emaki::ev;
                            match (to_note, cake) {
                                (false, _) => self.emaki_due.push((f, ev::ALLAY_DELIVER)),
                                (true, true) => self.emaki_due.push((f, ev::ALLAY_CAKE)),
                                _ => {}
                            }
                        }
                        self.kesaran_throw(m, t);
                    } else {
                        want = Some((t, FLY));
                    }
                }
            } else if let Some(p) = friend {
                if p.distance(m.pos) > CLOSE {
                    want = Some((p + Vec3::Y, FLY));
                }
            }
        }
        // Sans rien a faire, il vole au hasard, pres du sol.
        if want.is_none() {
            if m.kesaran.goal.is_some_and(|g| g.distance(m.pos) < 0.8) {
                m.kesaran.goal = None;
            }
            if m.kesaran.goal.is_none() && self.rng.range(0, 80) == 0 {
                let a = self.rng.d() * std::f64::consts::TAU;
                let r = 2.0 + self.rng.d() * 5.0;
                let around = friend.unwrap_or(m.pos);
                let mut g = around + Vec3::new(a.sin() * r, 0.0, a.cos() * r);
                let c = cell(g);
                let mut y = c[1] + 4;
                while y > c[1] - 8 && self.world.get([c[0], y - 1, c[2]]).is_some_and(|(b, bm)| !blocks::solid(b, bm) && b != WATER && b != LAVA) {
                    y -= 1;
                }
                g.y = y as f64 + 0.5 + self.rng.d() * 2.0;
                m.kesaran.goal = Some(g);
            }
            want = m.kesaran.goal.map(|g| (g, WANDER));
        } else {
            m.kesaran.goal = None;
        }
        match want {
            Some((t, speed)) => {
                let d = t - m.pos;
                let v = if d.length() < 0.5 { Vec3::ZERO } else { d.normalize_or_zero() * speed.min(d.length() * 4.0) };
                m.vel += (v - m.vel) * 0.15;
            }
            // Il flotte sur place.
            None => m.vel *= 0.8,
        }
        // Il fuit l'eau vers le haut.
        if self.world.get(cell(m.pos)).is_some_and(|(b, _)| matches!(b, WATER | LAVA)) {
            m.vel.y = m.vel.y.max(2.0);
        }
        let r = move_body(&self.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall && m.kesaran.goal.is_some() && self.rng.range(0, 10) == 0 {
            m.kesaran.goal = None;
        }
        if m.vel.x.abs() + m.vel.z.abs() > 0.1 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        } else if let Some(p) = friend {
            let d = p - m.pos;
            if d.length() > 0.1 {
                m.yaw = d.x.atan2(d.z);
            }
        }
    }

    /// Celui qu'il aime ne peut pas le blesser.
    pub(crate) fn kesaran_spares(&self, m: &Mob, player: u32) -> bool {
        m.kind == mk::KESARAN && m.kesaran.liked.as_ref().is_some_and(|k| self.clients.get(&player).is_some_and(|c| owner_key(&c.account) == *k))
    }

    /// Le kesaran en `at` danse-t-il : un chikuonki joue a 10 blocs de lui.
    pub(crate) fn kesaran_dancing(&self, at: Vec3) -> bool {
        self.world.songs.keys().any(|p| Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5).distance(at) <= DANCE_RANGE)
    }

    /// Clic droit sur un kesaran (Allay.mobInteract). Vrai s'il a ete traite.
    pub(crate) fn kesaran_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (key, creative, held) = (owner_key(&c.account), c.mode == shared::rules::CREATIVE, c.inv[c.sel]);
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::KESARAN && m.hp > 0.0) else { return false };
        let (at, holds) = (m.pos, m.hand);
        // Dansant, un eclat de suishō le dedouble (Allay.duplicateAllay) : un nouveau kesaran, les mains vides.
        if let Some(st) = held.filter(|s| s.id == items::SUISHO && m.kesaran.dup_cd == 0 && self.kesaran_dancing(at)) {
            let twin = self.next_drop;
            self.spawn_mob(mk::KESARAN, at, 0.0, mk::max_hp(mk::KESARAN));
            for m in self.mobs.iter_mut().filter(|m| m.id == mob_id || m.id == twin) {
                m.kesaran.dup_cd = DUPLICATION_REST;
            }
            if !creative {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                    c.inv_dirty = true;
                }
            }
            self.sound(cell(at), shared::proto::sound::KESARAN, S_DUPLICATED);
            return true;
        }
        match (held, holds) {
            // Un objet tendu, les mains vides : il en prend un, et aime ce joueur.
            (Some(st), None) => {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.hand = Some(Stack { n: 1, ..st });
                    m.kesaran.liked = Some(key);
                }
                if !creative {
                    if let Some(c) = self.clients.get_mut(&id) {
                        c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                        c.inv_dirty = true;
                    }
                }
                self.sound(cell(at), shared::proto::sound::KESARAN, S_GIVEN);
                true
            }
            // La main vide : on lui reprend ce qu'il tient ; il n'aime plus personne.
            (None, Some(st)) => {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.hand = None;
                    m.kesaran.liked = None;
                    m.kesaran.note = None;
                }
                if let Some(c) = self.clients.get_mut(&id) {
                    c.inv[c.sel] = Some(st);
                    c.inv_dirty = true;
                }
                self.sound(cell(at), shared::proto::sound::KESARAN, S_TAKEN);
                true
            }
            _ => false,
        }
    }

    /// EPICUBE_DEMO=kesaran : un pre devant le joueur, un kesaran-pasaran qui tient une pomme et deux qui volent, des pommes
    /// au sol et un taiko.
    pub(crate) fn demo_kesaran(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.set([o[0] + 3, o[1], o[2] + 6], blocks::NOTE, 0);
        self.world.updates.clear();
        for (k, (x, y, z)) in [(-1.0, 1.2, 4.0), (1.5, 1.8, 5.0), (-3.0, 2.4, 6.5)].into_iter().enumerate() {
            let id = self.next_drop;
            self.spawn_mob(mk::KESARAN, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64 + y, o[2] as f64 + z), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI;
                if k == 0 {
                    m.hand = Some(Stack::new(items::APPLE, 1));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Client;
    use std::sync::mpsc;

    fn meadow() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -20..=20 {
            for dx in -20..=20 {
                srv.world.set([8 + dx, 299, 8 + dz], GRASS, 0);
                for dy in 0..=10 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn spirit(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    fn player(srv: &mut Server, at: Vec3) {
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x, at.y, at.z]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
    }

    /// D9u : il prend un objet tendu et aime ce joueur, qui ne peut plus le blesser ; on le lui reprend la main vide.
    #[test]
    fn it_takes_gives_back_and_spares_its_friend() {
        let (mut srv, at) = meadow();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KESARAN, at + Vec3::new(1.5, 1.0, 0.0), 0.0, 20.0);
        player(&mut srv, at);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::APPLE, 5));
        assert!(srv.kesaran_interact(1, id));
        assert_eq!(spirit(&srv, id).hand.map(|s| (s.id, s.n)), Some((items::APPLE, 1)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(4), "un seul objet donne");
        assert!(spirit(&srv, id).kesaran.liked.is_some());
        // Son ami ne le blesse pas.
        assert!(srv.kesaran_spares(spirit(&srv, id), 1));
        let hp = spirit(&srv, id).hp;
        srv.attack(1, id);
        assert_eq!(spirit(&srv, id).hp, hp, "pas de mal de son ami");
        // Il se soigne d'un point tous les 10 ticks.
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hp = 10.0;
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!((11.0..=13.0).contains(&spirit(&srv, id).hp), "soigne : {}", spirit(&srv, id).hp);
        // La main vide : on le lui reprend.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        assert!(srv.kesaran_interact(1, id));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::APPLE));
        assert!(spirit(&srv, id).hand.is_none() && spirit(&srv, id).kesaran.liked.is_none());
    }

    /// D9u : il ramasse les objets pareils au sien (pas les autres), les rapporte a son ami et les lui lance ; un
    /// taiko qui sonne devient sa cible.
    #[test]
    fn it_fetches_alike_items_and_follows_the_drum() {
        let (mut srv, at) = meadow();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KESARAN, at + Vec3::new(1.5, 1.0, 0.0), 0.0, 20.0);
        player(&mut srv, at);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::APPLE, 1));
        srv.kesaran_interact(1, id);
        srv.spawn_drop(at + Vec3::new(10.0, 0.2, 6.0), Vec3::ZERO, Stack::new(items::APPLE, 3), 0.0);
        srv.spawn_drop(at + Vec3::new(-8.0, 0.2, 6.0), Vec3::ZERO, Stack::new(items::RAW_MEAT, 2), 0.0);
        // Le joueur s'eloigne un peu, pour ne pas ramasser lui-meme.
        let mut fetched = false;
        for _ in 0..400 {
            srv.tick_mobs();
            srv.tick_drops();
            fetched |= spirit(&srv, id).kesaran.bag.is_some_and(|b| b.n == 3);
        }
        assert!(fetched, "il a pris les trois pommes");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::RAW_MEAT), "pas la viande");
        let apples = srv.clients[&1].inv.iter().flatten().filter(|s| s.id == items::APPLE).map(|s| s.n as u32).sum::<u32>();
        assert_eq!(apples, 3, "rapportees a son ami");
        assert!(spirit(&srv, id).hand.is_some(), "il garde la sienne");
        // Un taiko sonne : il y portera ses prochaines trouvailles.
        let drum = [cell(at)[0] + 6, 300, cell(at)[2] - 6];
        srv.world.set(drum, blocks::NOTE, 0);
        srv.kesaran_hear(drum);
        assert_eq!(spirit(&srv, id).kesaran.note.map(|n| n.0), Some(drum));
        // G22 : un mur de laine entre eux etouffe le taiko.
        let other = [drum[0] - 12, 300, drum[2]];
        srv.world.set(other, blocks::NOTE, 0);
        let p = cell(spirit(&srv, id).pos);
        let (sx, sz) = if (other[0] - p[0]).abs() >= (other[2] - p[2]).abs() { (1, 0) } else { (0, 1) };
        let mid = [(other[0] + p[0]) / 2, 300, (other[2] + p[2]) / 2];
        for a in -6..=6 {
            for dy in 0..=6 {
                srv.world.set([mid[0] + a * sz, 297 + dy + p[1] - 300, mid[2] + a * sx], WOOL, 0);
            }
        }
        assert!(spirit(&srv, id).pos.distance(Vec3::new(other[0] as f64 + 0.5, 300.5, other[2] as f64 + 0.5)) <= NOTE_RANGE, "a portee");
        srv.kesaran_hear(other);
        assert_eq!(spirit(&srv, id).kesaran.note.map(|n| n.0), Some(drum), "la laine etouffe le second taiko");
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().kesaran.bag = Some(Stack::new(items::APPLE, 2));
        srv.clients.get_mut(&1).unwrap().pos = [at.x - 12.0, at.y, at.z + 12.0];
        let mut thrown = None;
        for _ in 0..200 {
            srv.tick_mobs();
            if spirit(&srv, id).kesaran.bag.is_none() {
                thrown = Some(spirit(&srv, id).pos);
                break;
            }
        }
        let p = thrown.expect("il a lance son sac");
        let top = Vec3::new(drum[0] as f64 + 0.5, 301.0, drum[2] as f64 + 0.5);
        assert!(p.distance(top) < 3.5, "pres du taiko : {p:?}");
        assert!(spirit(&srv, id).kesaran.pickup_cd > 50, "repos de 3 secondes");
    }
}
