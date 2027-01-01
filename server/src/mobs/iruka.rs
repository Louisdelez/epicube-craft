//! L'iruka, le dauphin (Dolphin de Minecraft 26.3 : Dolphin.tick, BreathAirGoal, DolphinSwimWithPlayerGoal,
//! PlayWithItemsGoal, DolphinJumpGoal, FollowBoatGoal, TryFindWaterGoal, MeleeAttackGoal, HurtByTargetGoal) :
//! - 10 PV, 0,9 x 0,6, morsure de 3 (2,5 en facile, 4,5 en difficile) ; il ne s'accouple pas ;
//! - il nait dans la mer (pas celle des neiges), par 1 ou 2, entre la surface et douze blocs dessous, avec l'ika ;
//!   un sur dix est un petit, que le poisson cru fait grandir ;
//! - il tient 4 800 ticks sous l'eau, et remonte respirer quand il lui en reste moins de 140 ; hors de l'eau et
//!   de la pluie, il seche en 2 400 ticks, puis perd un point toutes les demi-secondes ; a terre, il cherche l'eau
//!   a 8 blocs et s'y jette ;
//! - il nage au hasard ; pres de la surface, il saute hors de l'eau de temps en temps ;
//! - il nage avec le joueur qui nage a 10 blocs, et lui donne la grace de l'iruka (5 secondes, une fois sur six par
//!   tick) ; il suit le joueur en barque a 5 blocs ;
//! - il va prendre ce qui flotte a 8 blocs, le garde un moment, puis le lance devant lui ;
//! - neutre : frappe, il mord son agresseur, et toute sa bande avec lui (16 blocs) ; jamais en paisible ;
//! - nourri de poisson cru, il le mange ;
//! - mort, 0 ou 1 saba cru (grille s'il brulait) ; 1 a 3 points d'experience.
use super::*;

/// Les bruits de l'iruka (`sound::IRUKA`).
pub const S_WHISTLE: u8 = 0;
pub const S_EAT: u8 = 1;
pub const S_BITE: u8 = 2;
pub const S_JUMP: u8 = 3;
pub const S_PLAY: u8 = 4;
pub const S_DRY: u8 = 5;

/// L'air sous l'eau (Dolphin.getMaxAirSupply) ; il remonte en dessous de 140 (BreathAirGoal).
pub const MAX_AIR: i32 = 4800;
const LOW_AIR: i32 = 140;
/// Hors de l'eau, il seche en 2 400 ticks (Dolphin.TOTAL_MOISTNESS_LEVEL).
pub const MOIST: i32 = 2400;
/// Ses allures : au hasard, a la poursuite, avec un nageur.
/// (SmoothSwimmingMoveControl : 4 × 1,2 × k dans l'eau, k valant 1,0, 1,2 et 4,0.)
const CRUISE: f64 = 4.8;
const CHASE: f64 = 5.76;
const ESCORT: f64 = 19.2;

#[derive(Clone, Debug)]
pub(crate) struct Iruka {
    pub(crate) air: i32,
    pub(crate) moist: i32,
    want: Vec3,
    seen_hp: f64,
    /// Le joueur qu'il mord.
    pub(crate) foe: Option<u32>,
    jump_cd: i32,
    hold_t: i32,
    play_cd: i32,
    seek: Option<u32>,
    grace_cd: i32,
    /// Nourri de poisson (Dolphin.gotFish).
    pub(crate) fed: bool,
    /// G23 : le tresor vers lequel il mene, une fois nourri (DolphinSwimToTreasureGoal).
    pub(crate) treasure: Option<Vec3>,
}
crate::coutures::suit!(Iruka: want, treasure);

impl Default for Iruka {
    fn default() -> Self {
        Iruka { air: MAX_AIR, moist: MOIST, want: Vec3::ZERO, seen_hp: -1.0, foe: None, jump_cd: 0, hold_t: 0, play_cd: 0, seek: None, grace_cd: 0, fed: false, treasure: None }
    }
}

fn water(world: &World, p: Vec3) -> bool {
    world.get(cell(p)).is_some_and(|(b, _)| b == WATER)
}

/// G23 : l'epave ou les torii engloutis les plus proches, a 50 chunks (findNearestMapStructure, dolphin_located).
pub(crate) fn treasure_near(seed: shared::gen::Seed, at: Vec3) -> Option<Vec3> {
    use shared::structures::Kind;
    // Un pays qui a son propre sol n'a ni les epaves ni les torii engloutis du Japon.
    if shared::terre::sol(seed.terre).is_some() {
        return None;
    }
    let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
    [Kind::Epave, Kind::Minasoko]
        .into_iter()
        .filter_map(|k| shared::structures::find(seed, k, x, z, 800))
        .map(|s| Vec3::new(s.x as f64 + 0.5, s.y as f64, s.z as f64 + 0.5))
        .filter(|p| (p.x - at.x).abs() <= 800.0 && (p.z - at.z).abs() <= 800.0)
        .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)))
}

impl Server {
    /// Un iruka frappe : sa bande, a 16 blocs (10 de haut), mord le meme agresseur (HurtByTargetGoal.setAlertOthers).
    pub(super) fn iruka_pod(&mut self, at: Vec3, who: u32) {
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::IRUKA && m.age >= 0.0 && m.iruka.foe.is_none()) {
            if (m.pos.x - at.x).abs() <= 16.0 && (m.pos.z - at.z).abs() <= 16.0 && (m.pos.y - at.y).abs() <= 10.0 {
                m.iruka.foe = Some(who);
            }
        }
    }

    /// Le poisson cru donne a un iruka : il le mange ; un petit grandit d'un dixieme du temps qui reste. Vrai s'il a
    /// ete traite.
    pub(crate) fn iruka_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (creative, held, eye) = (c.mode == shared::rules::CREATIVE, c.held(), c.eye());
        if !held.is_some_and(|h| mk::food(mk::IRUKA, h)) {
            return false;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::IRUKA) else { return false };
        if eye.distance(m.pos) > 6.0 {
            return true;
        }
        if m.age < 0.0 {
            if m.age_lock {
                return true;
            }
            m.mange_et_grandit();
        } else {
            m.iruka.fed = true;
        }
        let at = m.pos;
        self.sound(cell(at), shared::proto::sound::IRUKA, S_EAT);
        if !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                if let Some(st) = c.inv[c.sel] {
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                    c.inv_dirty = true;
                }
            }
        }
        true
    }

    /// EPICUBE_DEMO=iruka : un bassin d'eau claire devant le joueur ; trois iruka, dont un petit.
    pub(crate) fn demo_iruka(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=16 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pool = z >= 2 && x.abs() <= 8;
                for dy in -6..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if !pool => GRASS,
                        -2..=-1 if pool => WATER,
                        -3 if pool => SAND,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, baby) in [(-3.0, 8.0, false), (2.0, 9.0, false), (0.0, 6.0, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::IRUKA, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64 - 1.0, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 10.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI * 0.6;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'iruka.
    pub(super) fn iruka_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let k = if m.age < 0.0 { 0.65 } else { 1.0 };
        let wet = water(&self.srv.world, m.pos + Vec3::Y * (h * k * 0.5));
        let under = water(&self.srv.world, m.pos + Vec3::Y * (h * k * 0.9));
        // Frappe par un joueur : il le mord, et sa bande avec lui.
        if m.iruka.seen_hp < 0.0 {
            m.iruka.seen_hp = m.hp;
        }
        if m.hp < m.iruka.seen_hp && self.srv.rules.difficulty != shared::rules::PEACEFUL {
            if let Some((who, _)) = m.slayer {
                m.iruka.foe = Some(who);
                acts.push(Act::Pod(m.pos, who));
            }
        }
        m.iruka.seen_hp = m.hp;
        m.iruka.jump_cd -= 1;
        m.iruka.play_cd -= 1;
        m.iruka.grace_cd -= 1;
        // L'air, sous l'eau ; l'humidite, hors de l'eau et de la pluie.
        if under {
            m.iruka.air -= 1;
            if m.iruka.air <= -20 {
                m.iruka.air = 0;
                m.hp -= 2.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        } else {
            m.iruka.air = MAX_AIR;
        }
        let rained = self.srv.weather.rain && self.light_levels(cell(m.pos + Vec3::Y * h), true, 0).0 >= 15;
        if wet || rained {
            m.iruka.moist = MOIST;
        } else {
            m.iruka.moist -= 1;
            if m.iruka.moist <= 0 && self.srv.tick % 10 == 0 {
                m.hp -= 1.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
                self.sound(cell(m.pos), shared::proto::sound::IRUKA, S_DRY);
            }
        }
        if !wet {
            self.iruka_ashore(m, hw * k, h * k);
            return;
        }
        // Ce qu'il tient : il le lance devant lui apres un moment.
        if let Some(st) = m.hand {
            m.iruka.hold_t += 1;
            if m.iruka.hold_t > 40 + self.rng.range(0, 60) {
                let dir = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
                self.spawn_drop(m.pos + dir * 0.6 + Vec3::Y * 0.4, dir * 6.0 + Vec3::Y * 2.0, st, 2.0);
                m.hand = None;
                m.iruka.hold_t = 0;
                m.iruka.play_cd = self.rng.range(0, 100);
                self.sound(cell(m.pos), shared::proto::sound::IRUKA, S_PLAY);
            }
        }
        let mut goal: Option<(Vec3, f64)> = None;
        // Peu d'air : droit vers la surface.
        if m.iruka.air < LOW_AIR {
            goal = Some((m.pos + Vec3::Y * 4.0, CHASE));
        }
        // G23 : nourri de poisson, il mene a l'epave ou aux torii engloutis les plus proches (50 chunks, le tag
        // dolphin_located), tant qu'il a 100 ticks d'air ; a 4 blocs (a plat) du but, ou sans but, il a fini.
        if goal.is_none() && m.iruka.fed && m.iruka.air >= 100 {
            if m.iruka.treasure.is_none() {
                m.iruka.treasure = treasure_near(self.srv.world.graine(), m.pos);
                if m.iruka.treasure.is_some() {
                    acts.push(Act::Send(ServerMsg::Particles { kind: 17, pos: [m.pos.x, m.pos.y + 0.6, m.pos.z], delta: [0.4, 0.4, 0.4], speed: 0.0, count: 7 }));
                } else {
                    m.iruka.fed = false;
                }
            }
            if let Some(t) = m.iruka.treasure {
                let flat = Vec3::new(t.x - m.pos.x, 0.0, t.z - m.pos.z);
                if flat.length() < 4.0 {
                    (m.iruka.fed, m.iruka.treasure) = (false, None);
                } else {
                    let dive = (t.y - m.pos.y).clamp(-2.0, 2.0);
                    goal = Some((m.pos + flat.normalize() * 8.0 + Vec3::Y * dive, CRUISE * 1.3));
                }
            }
        }
        // Son agresseur : il le poursuit et le mord.
        if m.iruka.foe.is_some() && (self.srv.rules.difficulty == shared::rules::PEACEFUL || !players.iter().any(|p| Some(p.0) == m.iruka.foe && !p.3 && p.1.distance(m.pos) < 32.0)) {
            m.iruka.foe = None;
        }
        if let (None, Some(p)) = (goal, m.iruka.foe.and_then(|f| players.iter().find(|p| p.0 == f))) {
            let to = p.1 + Vec3::Y * 0.8;
            let d = to - m.pos;
            if d.length() < hw + 1.2 && m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                acts.push(Act::Hurt(p.0, m.melee(), d.normalize_or_zero() * 6.0 + Vec3::Y * 3.0, m.id));
                self.sound(cell(m.pos), shared::proto::sound::IRUKA, S_BITE);
            }
            goal = Some((to, CHASE));
        }
        // Un joueur qui nage a 10 blocs : il nage avec lui, et lui donne sa grace.
        if goal.is_none() {
            let swimmer = self
                .clients
                .iter()
                .filter(|(_, c)| c.ready && !c.dead && c.dim == self.srv.dim && c.sprinting && c.mode != shared::rules::SPECTATOR)
                .map(|(id, c)| (*id, Vec3::from(c.pos)))
                .filter(|(_, p)| p.distance(m.pos) < 10.0 && water(&self.srv.world, *p + Vec3::Y * 0.5))
                .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)));
            if let Some((pid, p)) = swimmer {
                goal = Some((p + Vec3::Y * 0.5, ESCORT));
                if m.iruka.grace_cd <= 0 && self.rng.range(0, 6) == 0 {
                    m.iruka.grace_cd = 20;
                    self.give_effect(pid, shared::effects::Effect::new(shared::effects::DOLPHINS_GRACE, 0, 100));
                }
            }
        }
        // Un joueur en barque a 5 blocs : il le suit.
        if goal.is_none() {
            let boater = self
                .clients
                .values()
                .filter(|c| c.ready && !c.dead && c.dim == self.srv.dim && c.riding.is_some())
                .map(|c| Vec3::from(c.pos))
                .filter(|p| p.distance(m.pos) < 5.0 && water(&self.srv.world, *p - Vec3::Y * 0.3))
                .min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)));
            if let Some(p) = boater {
                goal = Some((p - Vec3::Y * 0.5, CHASE));
            }
        }
        // Ce qui flotte a 8 blocs : il va le prendre.
        if goal.is_none() && m.hand.is_none() && m.iruka.play_cd <= 0 && m.age >= 0.0 {
            let srv = self.srv;
            let seek = m.iruka.seek.and_then(|id| srv.drops.iter().find(|d| d.id == id && self.reste(d) > 0)).or_else(|| {
                if self.rng.range(0, 10) != 0 {
                    return None;
                }
                srv.drops
                    .iter()
                    .filter(|d| d.delay <= 0.0 && self.reste(d) > 0 && d.pos.distance(m.pos) <= 8.0 && water(&srv.world, d.pos))
                    .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
            });
            match seek.map(|d| (d.id, d.pos, Stack { n: self.reste(d), ..d.stack })) {
                Some((id, pos, stack)) if pos.distance(m.pos) < 1.4 => {
                    self.ramasser(id, pos, stack);
                    m.hand = Some(Stack { n: 1, ..stack });
                    m.iruka.hold_t = 0;
                    m.iruka.seek = None;
                    self.sound(cell(m.pos), shared::proto::sound::IRUKA, S_PLAY);
                }
                Some((id, pos, _)) => {
                    m.iruka.seek = Some(id);
                    goal = Some((pos, CRUISE));
                }
                None => m.iruka.seek = None,
            }
        }
        // Il siffle de temps en temps.
        if self.rng.range(0, 400) == 0 {
            self.sound(cell(m.pos), shared::proto::sound::IRUKA, S_WHISTLE);
        }
        // Sinon, au hasard : un point d'eau a 10 blocs et 7 de haut, une fois sur dix quand il n'a plus de but.
        let want = match goal {
            Some((to, pace)) => (to - m.pos).normalize_or_zero() * pace,
            None => {
                if m.iruka.want == Vec3::ZERO || self.rng.range(0, 60) == 0 {
                    let c = cell(m.pos);
                    for _ in 0..10 {
                        let p = [c[0] + self.rng.range(-10, 11), c[1] + self.rng.range(-3, 4), c[2] + self.rng.range(-10, 11)];
                        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                        if water(&self.srv.world, at) {
                            m.iruka.want = (at - m.pos).normalize_or_zero() * CRUISE;
                            break;
                        }
                    }
                }
                m.iruka.want
            }
        };
        m.vel += (want - m.vel) * 0.1;
        // Pres de la surface, il saute (DolphinJumpGoal) : en elan, de l'eau devant, de l'air dessus.
        let flat = Vec3::new(m.vel.x, 0.0, m.vel.z);
        if !under && m.iruka.jump_cd <= 0 && flat.length() > 2.0 && self.rng.range(0, 10) == 0 {
            let ahead = m.pos + flat.normalize_or_zero() * 2.0;
            if water(&self.srv.world, ahead) && !water(&self.srv.world, ahead + Vec3::Y * 1.2) {
                m.vel = flat.normalize_or_zero() * 6.0 + Vec3::Y * 9.0;
                m.iruka.jump_cd = 80 + self.rng.range(0, 80);
                self.sound(cell(m.pos), shared::proto::sound::IRUKA, S_JUMP);
            }
        }
        if m.vel.x.abs() + m.vel.z.abs() > 0.2 {
            let goal = m.vel.x.atan2(m.vel.z);
            let turn = (goal - m.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m.yaw += turn * 0.25;
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw * k, h * k, 0.0, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall {
            m.iruka.want = Vec3::ZERO;
        }
    }

    /// A terre (TryFindWaterGoal) : il tombe, cherche l'eau a 8 blocs et s'y jette par bonds.
    fn iruka_ashore(&mut self, m: &mut Mob, hw: f64, h: f64) {
        m.vel.x *= 0.8;
        m.vel.z *= 0.8;
        m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
        if m.on_ground && self.rng.range(0, 10) == 0 {
            let c = cell(m.pos);
            let mut best: Option<(Vec3, f64)> = None;
            for dz in -8..=8 {
                for dx in -8..=8 {
                    for dy in -2..=1 {
                        let p = Vec3::new((c[0] + dx) as f64 + 0.5, (c[1] + dy) as f64 + 0.5, (c[2] + dz) as f64 + 0.5);
                        let d = p.distance(m.pos);
                        if best.is_none_or(|b| d < b.1) && water(&self.srv.world, p) {
                            best = Some((p, d));
                        }
                    }
                }
            }
            let dir = match best {
                Some((p, _)) => Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z).normalize_or_zero(),
                None => {
                    let a = self.rng.d() * std::f64::consts::TAU;
                    Vec3::new(a.sin(), 0.0, a.cos())
                }
            };
            m.vel = dir * 2.4 + Vec3::Y * 3.0;
            m.yaw = dir.x.atan2(dir.z);
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un bassin de 20 x 20, 6 de profondeur, a la mer.
    fn pool() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -14i32..=14 {
            for dx in -14i32..=14 {
                for dy in -8..=6 {
                    let rim = dx.abs() > 10 || dz.abs() > 10;
                    let b = if dy <= -7 || (rim && dy < 0) {
                        STONE
                    } else if dy < 0 {
                        WATER
                    } else {
                        AIR
                    };
                    srv.world.set([8 + dx, 100 + dy, 8 + dz], b, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 97.0, 8.5))
    }

    fn fin(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// D9r : il nage dans son bassin sans en sortir, retient son souffle et remonte ; a terre il seche ; il saute.
    #[test]
    fn it_swims_breathes_and_dries() {
        let (mut srv, at) = pool();
        let id = srv.next_drop;
        srv.spawn_mob(mk::IRUKA, at, 0.0, 10.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().iruka.air = LOW_AIR - 1;
        let mut top: f64 = 0.0;
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
            top = top.max(fin(&srv, id).pos.y);
        }
        assert!(top > at.y + 1.5, "il remonte respirer ({top})");
        assert!(fin(&srv, id).iruka.air > LOW_AIR, "il a respire");
        for _ in 0..600 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let m = fin(&srv, id);
        assert_eq!(m.hp, 10.0);
        assert!(water(&srv.world, m.pos + Vec3::Y * 0.3), "toujours dans l'eau ({})", m.pos);
        // A terre, loin de l'eau : il seche, puis perd des points.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        // Haut dans le ciel, sur une dalle : ni mer ni riviere a portee, quelle que soit la generation.
        m.pos = Vec3::new(40.5, 301.0, 40.5);
        m.iruka.moist = 5;
        for dz in -10..=10 {
            for dx in -10..=10 {
                srv.world.set([40 + dx, 300, 40 + dz], STONE, 0);
            }
        }
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(fin(&srv, id).hp < 10.0, "il seche");
    }

    /// G23 : nourri, il mene au tresor le plus proche, et s'arrete a 4 blocs.
    #[test]
    fn fed_iruka_leads_to_treasure() {
        let (mut srv, at) = pool();
        let id = srv.next_drop;
        srv.spawn_mob(mk::IRUKA, at, 0.0, 10.0);
        let seed = srv.world.graine();
        let want = super::treasure_near(seed, at);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().iruka.fed = true;
        for _ in 0..5 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let m = fin(&srv, id);
        match want {
            Some(t) => {
                assert_eq!(m.iruka.treasure, Some(t));
                assert!(m.iruka.fed);
            }
            None => assert!(!m.iruka.fed, "sans tresor, il oublie"),
        }
        // Arrive a 4 blocs (a plat), il a fini.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        (m.iruka.fed, m.iruka.treasure) = (true, Some(m.pos + Vec3::new(1.0, -3.0, 1.0)));
        srv.tick += 1;
        srv.tick_mobs();
        assert!(!fin(&srv, id).iruka.fed && fin(&srv, id).iruka.treasure.is_none());
    }

    /// D9r : frappe, sa bande mord ; le nageur recoit la grace ; le poisson se mange.
    #[test]
    fn pods_bite_back_and_swimmers_get_grace() {
        let (mut srv, at) = pool();
        let a = srv.next_drop;
        srv.spawn_mob(mk::IRUKA, at, 0.0, 10.0);
        let b = srv.next_drop;
        srv.spawn_mob(mk::IRUKA, at + Vec3::new(3.0, 0.0, 0.0), 0.0, 10.0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 2.0, at.y, at.z + 2.0]);
        cl.ready = true;
        cl.sprinting = true;
        srv.clients.insert(1, cl);
        let mut graced = false;
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
            graced |= srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::DOLPHINS_GRACE);
        }
        assert!(graced, "la grace de l'iruka");
        srv.clients.get_mut(&1).unwrap().sprinting = false;
        let hp = srv.clients[&1].hp;
        let m = srv.mobs.iter_mut().find(|m| m.id == a).unwrap();
        m.hp -= 2.0;
        m.slayer = Some((1, 0));
        srv.tick_mobs();
        assert_eq!(fin(&srv, a).iruka.foe, Some(1));
        assert_eq!(fin(&srv, b).iruka.foe, Some(1), "la bande le suit");
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(srv.clients[&1].hp < hp, "mordu");
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::RAW_FISH, 2));
        srv.interact(1, b);
        assert!(fin(&srv, b).iruka.fed);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
    }
}
