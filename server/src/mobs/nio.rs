//! Le Nio, le gardien de fer des temples (l'iron golem de Minecraft 26.3 : IronGolem, DefendVillageTargetGoal,
//! OfferFlowerGoal, Villager.spawnGolemIfNeeded) :
//! - 100 PV, il ne craint ni les chutes ni le recul ; il frappe de 7,5 a 21,5 (selon la difficulte, pour un joueur)
//!   et lance sa cible en l'air, une fois par seconde ;
//! - il s'en prend aux monstres a 16 blocs (sauf la lanterne hantee), a qui le frappe, et, s'il n'est pas l'oeuvre
//!   d'un joueur, au joueur que deteste un villageois proche (reputation de -100 ou moins) ;
//! - il garde le village : au-dela de 24 blocs de son point de depart, il y revient ; le jour, il tend parfois un
//!   lycoris a un villageois (une chance sur 8 000 par tick, 20 secondes) ;
//! - ses fissures se voient a 75, 50 et 25 % de sa vie ; un lingot de fer le repare de 25 ;
//! - il laisse 3 a 5 lingots de fer et 0 a 2 lycoris ;
//! - quatre blocs de fer en T coiffes d'une kabocha sculptee l'eveillent (oeuvre d'un joueur) ; chaque village en a
//!   un ; cinq villageois a 10 blocs qui ont dormi et travaille depuis peu, sans Nio en vue, en appellent un en
//!   bavardant.
use super::*;
use compagnons::Foe;

/// Sa portee de suivi.
const FOLLOW: f64 = 16.0;
/// Au-dela, il revient au village.
const LEASH: f64 = 24.0;
/// Entre deux coups (MeleeAttackGoal : 20 ticks), et la duree du geste montre.
const SWING: i32 = 20;
/// Le lycoris tendu (OfferFlowerGoal : 400 ticks).
const FLOWER: i32 = 400;

/// L'etat montre : ses fissures (2 bits), le lycoris tendu, le coup porte.
pub(crate) const HOLDS_FLOWER: i16 = 4;
pub(crate) const SWINGS: i16 = 8;

/// Ce que fait un Nio.
#[derive(Clone, Copy, Default)]
pub(crate) struct Nio {
    /// L'oeuvre d'un joueur : il ne s'en prend jamais aux joueurs detestes du village.
    pub(crate) made: bool,
    pub(crate) foe: Option<Foe>,
    pub(crate) swing: i32,
    pub(crate) flower: i32,
    pub(crate) shown: i16,
    /// G22 : a qui il tend son lycoris (un villageois ou un karakuri).
    pub(crate) gift: Option<u32>,
}

/// Ses fissures, de 0 (aucune) a 3, selon sa vie.
pub(crate) fn cracks(hp: f64) -> i16 {
    let f = hp / mk::max_hp(mk::NIO);
    if f >= 0.75 {
        0
    } else if f >= 0.5 {
        1
    } else if f >= 0.25 {
        2
    } else {
        3
    }
}

pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::NIO).then(|| cracks(m.hp) | if m.nio.flower > 0 { HOLDS_FLOWER } else { 0 } | if m.nio.swing > SWING - 8 { SWINGS } else { 0 })
}

impl Server {
    /// DefendVillageTargetGoal : les joueurs que deteste un villageois (reputation de -100 ou moins) a 10 blocs de lui,
    /// et ou est ce villageois. Rien a calculer sans Nio.
    pub(super) fn grudges(&self) -> Vec<(u32, Vec3)> {
        if !self.mobs.iter().any(|m| m.kind == mk::NIO && !m.nio.made) {
            return Vec::new();
        }
        let mut out = Vec::new();
        for v in self.mobs.iter().filter(|v| v.kind == mk::VILLAGER && v.hp > 0.0 && !v.folk.gossip.is_empty()) {
            for (id, c) in self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim) {
                let p = Vec3::from(c.pos);
                if (p - v.pos).abs().max_element() <= 10.0 && self.reputation(v, *id) <= -100 {
                    out.push((*id, v.pos));
                }
            }
        }
        out
    }

    /// Le coup du Nio sur une creature : elle s'envole.
    pub(crate) fn nio_smash(&mut self, victim: u32, dmg: f64, knock: Vec3, nio: u32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0) else { return };
        if m.hurt_cd > 0.0 {
            return;
        }
        let d = taken(m, items::mitigate(dmg, m.armor_pts(), m.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0)));
        m.hp -= d;
        m.hurt_cd = 0.5;
        m.vel += knock * m.knock_k() * shared::physics::ELAN;
        self.broadcast(ServerMsg::MobHurt { id: victim }, None);
        self.nobushi_struck(victim, Foe::Mob(nio));
    }

    /// Un Nio frappe se retourne contre qui l'a frappe (HurtByTargetGoal).
    pub(crate) fn nio_struck(&mut self, mob: u32, foe: Foe) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && m.kind == mk::NIO) {
            m.nio.foe = Some(foe);
            m.nio.flower = 0;
        }
    }

    /// Un lingot de fer le repare de 25 PV, s'il est entame (IronGolem.mobInteract).
    pub(crate) fn nio_repair(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.inv[c.sel].map(|s| s.id) != Some(items::IRON_INGOT) {
            return false;
        }
        let creative = c.mode == shared::rules::CREATIVE;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::NIO) else { return false };
        if m.hp >= m.max_hp() {
            return false;
        }
        m.hp = (m.hp + 25.0).min(m.max_hp());
        let at = cell(m.pos);
        if !creative {
            self.consume_held(id);
        }
        self.sound(at, shared::proto::sound::NIO, 1);
        true
    }

    /// Une kabocha sculptee posee sur quatre blocs de fer en T (les deux cases sous les bras et celles a cote de
    /// la tete vides) : un Nio s'eveille, oeuvre d'un joueur.
    pub(crate) fn try_nio(&mut self, top: [i32; 3]) -> bool {
        let body = [top[0], top[1] - 1, top[2]];
        let legs = [top[0], top[1] - 2, top[2]];
        let iron = |p: [i32; 3]| self.world.get(p).is_some_and(|(b, _)| b == IRON_BLOCK);
        let empty = |p: [i32; 3]| self.world.get(p).is_some_and(|(b, m)| b == AIR || !blocks::solid(b, m));
        if !iron(body) || !iron(legs) {
            return false;
        }
        for axis in [[1, 0, 0], [0, 0, 1]] {
            let arm = |s: i32| [body[0] + axis[0] * s, body[1], body[2] + axis[2] * s];
            let side = |p: [i32; 3], s: i32| [p[0] + axis[0] * s, p[1], p[2] + axis[2] * s];
            if iron(arm(1)) && iron(arm(-1)) && [1, -1].iter().all(|&s| empty(side(legs, s)) && empty(side(top, s))) {
                for p in [top, body, legs, arm(1), arm(-1)] {
                    self.world.set(p, AIR, 0);
                }
                let id = self.next_drop;
                self.spawn_mob(mk::NIO, Vec3::new(legs[0] as f64 + 0.5, legs[1] as f64 + 0.05, legs[2] as f64 + 0.5), 0.0, mk::max_hp(mk::NIO));
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.nio.made = true;
                    m.pet.variant = 1;
                }
                self.sound(body, shared::proto::sound::NIO, 2);
                return true;
            }
        }
        false
    }

    /// Le Nio d'un village tout neuf, pres de son bonsho.
    pub(crate) fn settle_nio(&mut self) {
        for bell in std::mem::take(&mut self.world.new_bells) {
            // Les Nio ne gardent que les villages du Japon.
            if self.dim != shared::terre::JAPON {
                continue;
            }
            if let Some(at) = self.nio_spot(Vec3::new(bell[0] as f64 + 0.5, bell[1] as f64, bell[2] as f64 + 0.5), 20) {
                self.spawn_mob(mk::NIO, at, 0.0, mk::max_hp(mk::NIO));
            }
        }
    }

    /// Une place pour un Nio a 8 blocs de cote et 6 de haut (SpawnUtil.trySpawnMob) : un sol ferme, trois cases
    /// libres au-dessus ; `tries` tirages au plus.
    fn nio_spot(&mut self, near: Vec3, tries: u32) -> Option<Vec3> {
        for _ in 0..tries {
            let (dx, dz) = (self.rng.range(-8, 9), self.rng.range(-8, 9));
            for dy in (-6..=6).rev() {
                let p = [near.x.floor() as i32 + dx, near.y.floor() as i32 + dy, near.z.floor() as i32 + dz];
                let ground = self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(b, m)| blocks::solid(b, m));
                let free = (0..3).all(|k| self.world.get([p[0], p[1] + k, p[2]]).is_some_and(|(b, m)| !blocks::solid(b, m) && b != WATER && b != LAVA));
                if ground && free {
                    return Some(Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5));
                }
            }
        }
        None
    }

    /// Villager.spawnGolemIfNeeded : si `need` villageois a 10 blocs de celui-ci (lui compris) veulent un Nio (ils
    /// ont dormi depuis moins d'un jour, travaille depuis moins d'un jour et demi, et n'ont pas vu de Nio depuis 30
    /// secondes), l'un apparait a 8 blocs et ils le voient.
    pub(crate) fn summon_nio(&mut self, near: Vec3, need: usize) -> bool {
        if self.dim != shared::terre::JAPON {
            return false;
        }
        let now = self.tick;
        let wants = |v: &Mob| v.kind == mk::VILLAGER && v.age >= 0.0 && v.hp > 0.0 && v.folk.wants_nio(now);
        let callers: Vec<usize> = (0..self.mobs.len()).filter(|&i| wants(&self.mobs[i]) && (self.mobs[i].pos - near).abs().max_element() <= 10.0).collect();
        if callers.len() < need {
            return false;
        }
        // Dix essais (SpawnUtil.trySpawnMob).
        let Some(at) = self.nio_spot(near, 10) else { return false };
        self.spawn_mob(mk::NIO, at, 0.0, mk::max_hp(mk::NIO));
        for i in callers {
            self.mobs[i].folk.golem_seen = now;
        }
        true
    }

    /// Les villageois qui voient un Nio a 16 blocs s'en souviennent (GolemSensor).
    pub(crate) fn folk_see_nio(&mut self) {
        if self.tick % 20 != 0 {
            return;
        }
        let nios: Vec<Vec3> = self.mobs.iter().filter(|m| m.kind == mk::NIO && m.hp > 0.0).map(|m| m.pos).collect();
        let now = self.tick;
        for v in self.mobs.iter_mut().filter(|v| v.kind == mk::VILLAGER) {
            if nios.iter().any(|p| p.distance(v.pos) <= 16.0) {
                v.folk.golem_seen = now;
            }
        }
        // Un villageois qui fuit en appelle un a trois, toutes les 5 secondes (VillagerPanicTrigger).
        if now % 100 == 0 {
            let afraid: Vec<Vec3> = self.mobs.iter().filter(|v| v.kind == mk::VILLAGER && v.age >= 0.0 && v.hp > 0.0 && v.panic > 0.0).map(|v| v.pos).collect();
            for at in afraid {
                self.summon_nio(at, 3);
            }
        }
    }
}

impl Server {
    /// La demonstration « nio » : trois Nio devant un villageois ; le premier intact, le deuxieme fendu, qui tend un
    /// lycoris, le troisieme bien entame.
    pub(crate) fn demo_nio(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -12i32..=12 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.time = 6000.0 / 24000.0;
        for (k, hp) in [(0, 100.0), (1, 60.0), (2, 20.0)] {
            let id = self.next_drop;
            self.spawn_mob(mk::NIO, Vec3::new(o[0] as f64 + 3.5 - 3.0 * k as f64, o[1] as f64, o[2] as f64 + 6.5), 0.0, hp);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI;
                (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
                m.nio.made = true;
                if k == 1 {
                    m.nio.flower = 100_000;
                }
            }
        }
        self.spawn_mob(mk::VILLAGER, Vec3::new(o[0] as f64 - 0.5, o[1] as f64, o[2] as f64 + 8.5), 0.0, 20.0);
        self.world.updates.clear();
    }
}

impl crate::village::Folk {
    /// Il veut un Nio (Villager.wantsToSpawnGolem) : pas de Nio vu depuis 600 ticks, dormi depuis moins de 24 000,
    /// travaille depuis moins de 36 000.
    pub(crate) fn wants_nio(&self, now: u64) -> bool {
        let seen = self.golem_seen > 0 && now < self.golem_seen + 600;
        let slept = self.slept > 0 && now < self.slept + 24000;
        let worked = self.worked() > 0 && now < self.worked() + 36000;
        !seen && slept && worked
    }

    /// Le dernier tick ou il a travaille a son poste, garde dans `more`.
    pub(crate) fn worked(&self) -> u64 {
        self.more.iter().find(|x| x.0 == 4).map_or(0, |x| x.1.max(0) as u64)
    }

    pub(crate) fn set_worked(&mut self, t: u64) {
        self.more.retain(|x| x.0 != 4);
        self.more.push((4, t as i64));
    }
}

/// Ce qu'il laisse : 3 a 5 lingots de fer, 0 a 2 lycoris.
pub(crate) fn loot(rng: &mut Rng) -> Vec<Stack> {
    let iron = rng.range(3, 6) as u8;
    let flowers = rng.range(0, 3) as u8;
    [Some(Stack::new(items::IRON_INGOT, iron)), (flowers > 0).then(|| Stack::new(blocks::FLOWER as shared::items::Id, flowers))].into_iter().flatten().collect()
}

fn cell(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

impl crate::tour::Tour<'_> {
    /// Le Nio : choisir sa cible, la poursuivre, frapper ; sinon garder le village.
    pub(super) fn nio_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], grudges: &[(u32, Vec3)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        // Il ne fuit jamais.
        m.panic = 0.0;
        m.nio.swing -= 1;
        // G22 : au bout des 400 ticks, le karakuri qu'il regardait, tout pres, garde le lycoris sur son antenne
        // (OfferFlowerGoal.stop : ACCEPTS_IRON_GOLEM_GIFT, la boite du Nio grandie de 6, 2, 6).
        if m.nio.flower == 1 {
            let (nhw, nh) = m.dims();
            let close = |b: &compagnons::Body| (b.pos.x - m.pos.x).abs() < nhw + 6.0 + b.hw && (b.pos.z - m.pos.z).abs() < nhw + 6.0 + b.hw && b.pos.y < m.pos.y + nh + 2.0 && b.pos.y + b.h > m.pos.y - 2.0;
            if let Some(g) = m.nio.gift.and_then(|g| scene.body(g)).filter(|b| b.kind == mk::KARAKURI && close(b)) {
                acts.push(Act::Gift(g.id));
            }
        }
        m.nio.flower -= 1;
        let s = shown_state(m).unwrap_or(0);
        if s != m.nio.shown {
            m.nio.shown = s;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: s, metier: 0 }));
        }
        // La cible tient-elle ? Un joueur present et vulnerable, une creature vivante, a sa portee.
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 0.3)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.hw)),
        };
        if m.nio.foe.is_some_and(|f| at(f).is_none_or(|(p, _)| p.distance(m.pos) > FOLLOW * 1.5)) {
            m.nio.foe = None;
        }
        // Une nouvelle cible, deux fois par seconde : le monstre le plus proche, sinon le joueur deteste.
        if m.nio.foe.is_none() && (self.srv.tick + m.id as u64) % 10 == 0 {
            let monster = scene
                .bodies
                .iter()
                .filter(|b| mk::hostile(b.kind) && b.kind != mk::BOMBYX && b.pos.distance(m.pos) <= FOLLOW)
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| Foe::Mob(b.id));
            let hated = (!m.nio.made)
                .then(|| grudges.iter().filter(|g| g.1.distance(m.pos) <= 10.0).filter_map(|g| players.iter().find(|p| p.0 == g.0 && !p.3)).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos))).map(|p| Foe::Player(p.0)))
                .flatten();
            m.nio.foe = monster.or(hated);
        }
        if let Some(foe) = m.nio.foe {
            let (goal, hw) = at(foe)?;
            m.nio.flower = 0;
            let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
            let dir = flat.normalize_or_zero();
            if flat.length() < 0.7 + hw + 1.0 && (goal.y - m.pos.y).abs() < 2.5 {
                if m.nio.swing <= 0 {
                    m.nio.swing = SWING;
                    // IronGolem.doHurtTarget : 15 / 2 + un tirage de 0 a 14 ; la cible s'envole (0,4 bloc par tick).
                    let dmg = 7.5 + self.rng.range(0, 15) as f64;
                    let knock = dir * 2.0 + Vec3::Y * 8.0;
                    match foe {
                        Foe::Player(p) => acts.push(Act::Hurt(p, dmg, knock, m.id)),
                        Foe::Mob(v) => acts.push(Act::Smash(v, dmg, knock, m.id)),
                    }
                    acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::NIO, pitch: 0 }));
                }
                return Some((Vec3::ZERO, Some(dir)));
            }
            return Some((steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)));
        }
        // Le lycoris tendu : il se tient face a celui a qui il le tend.
        if m.nio.flower > 0 {
            let child = m.nio.gift.and_then(|g| scene.body(g)).filter(|b| b.pos.distance(m.pos) < 8.0);
            return match child {
                Some(c) => Some((Vec3::ZERO, Some(Vec3::new(c.pos.x - m.pos.x, 0.0, c.pos.z - m.pos.z).normalize_or_zero()))),
                None => {
                    m.nio.flower = 0;
                    None
                }
            };
        }
        // OfferFlowerGoal : le jour, une chance sur 8 000 par tick, un villageois a 6 blocs.
        let t = (self.srv.moment_en(m.pos).1 * 24000.0).rem_euclid(24000.0);
        // G22 : le plus proche des villageois et des karakuri (CANDIDATE_FOR_IRON_GOLEM_GIFT).
        if t < 12000.0 && self.rng.range(0, 8000) == 0 {
            let near = scene.bodies.iter().filter(|b| matches!(b.kind, mk::VILLAGER | mk::KARAKURI) && b.pos.distance(m.pos) < 6.0).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)));
            if let Some(b) = near {
                m.nio.flower = FLOWER;
                m.nio.gift = Some(b.id);
            }
        }
        // Trop loin du village : il y revient.
        if m.pos.distance(m.home) > LEASH {
            let home = m.home;
            return Some((steer(&self.srv.world, m, home, speed, self.srv.rules.difficulty, &mut self.rng, paths), None));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meadow() -> (Server, i32) {
        let mut srv = Server::new(20251, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for z in -8..=24 {
            for x in -8..=24 {
                for dy in -2..=8 {
                    srv.world.set([x, y + dy, z], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.tick = 30000;
        srv.time = 0.25;
        (srv, y)
    }

    fn run(srv: &mut Server, n: u32) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// Quatre blocs de fer en T et une kabocha : un Nio, oeuvre d'un joueur ; il ecrase l'oni et le lance en l'air ;
    /// un lingot le repare ; sa mort laisse du fer.
    #[test]
    fn the_nio_is_built_fights_monsters_and_is_repaired() {
        let (mut srv, y) = meadow();
        for p in [[5, y, 5], [5, y + 1, 5], [4, y + 1, 5], [6, y + 1, 5]] {
            srv.world.set(p, IRON_BLOCK, 0);
        }
        srv.world.set([5, y + 2, 5], CARVED_KABOCHA, 0);
        assert!(srv.try_nio([5, y + 2, 5]));
        let nio = srv.mobs.iter().find(|m| m.kind == mk::NIO).expect("un Nio").id;
        assert!(srv.mobs.iter().find(|m| m.id == nio).unwrap().nio.made);
        assert!([[5, y, 5], [4, y + 1, 5], [5, y + 2, 5]].iter().all(|p| srv.world.get(*p).unwrap().0 == AIR));
        // Un T bancal (un bras manque) ne donne rien.
        for p in [[12, y, 12], [12, y + 1, 12], [11, y + 1, 12]] {
            srv.world.set(p, IRON_BLOCK, 0);
        }
        srv.world.set([12, y + 2, 12], CARVED_KABOCHA, 0);
        assert!(!srv.try_nio([12, y + 2, 12]));

        // Un oni a 6 blocs : il le poursuit et le frappe.
        let oni = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(5.5, y as f64, 11.5), 0.0, 20.0);
        let mut hit = false;
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.mobs.iter().find(|m| m.id == oni).is_none_or(|m| m.hp < 20.0) {
                hit = true;
                break;
            }
        }
        assert!(hit, "l'oni est frappe");

        // Entame, il se repare d'un lingot ; plein, le lingot ne sert pas.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [5.5, y as f64, 3.0]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(Stack::new(items::IRON_INGOT, 2));
        c.sel = 0;
        srv.clients.insert(1, c);
        srv.mobs.iter_mut().find(|m| m.id == nio).unwrap().hp = 40.0;
        assert_eq!(cracks(40.0), 2);
        assert!(srv.nio_repair(1, nio));
        assert_eq!(srv.mobs.iter().find(|m| m.id == nio).unwrap().hp, 65.0);
        srv.mobs.iter_mut().find(|m| m.id == nio).unwrap().hp = 100.0;
        assert!(!srv.nio_repair(1, nio));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
    }

    /// Le Nio du village s'en prend au joueur que deteste un villageois, pas celui d'un joueur.
    #[test]
    fn the_village_nio_defends_against_a_hated_player() {
        let (mut srv, y) = meadow();
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(8.5, y as f64, 8.5), 0.0, 20.0);
        let wild = srv.next_drop;
        srv.spawn_mob(mk::NIO, Vec3::new(4.5, y as f64, 8.5), 0.0, 100.0);
        let made = srv.next_drop;
        srv.spawn_mob(mk::NIO, Vec3::new(12.5, y as f64, 8.5), 0.0, 100.0);
        srv.mobs.iter_mut().find(|m| m.id == made).unwrap().nio.made = true;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 12.0]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        srv.clients.insert(1, c);
        let key = compagnons::owner_key(&srv.clients[&1].account);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().folk.add_gossip(&key, crate::village::gossip::MAJOR_NEGATIVE, 25);
        run(&mut srv, 20);
        let foe = |id: u32| srv.mobs.iter().find(|m| m.id == id).unwrap().nio.foe;
        assert!(matches!(foe(wild), Some(Foe::Player(1))), "le Nio du village le prend pour cible");
        assert!(foe(made).is_none(), "celui d'un joueur, non");
    }

    /// Cinq villageois qui ont dormi et travaille, sans Nio en vue, en appellent un ; ils l'ont vu ensuite.
    #[test]
    fn five_rested_villagers_summon_a_nio() {
        let (mut srv, y) = meadow();
        let now = srv.tick;
        for k in 0..5 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::VILLAGER, Vec3::new(6.5 + k as f64, y as f64, 6.5), 0.0, 20.0);
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.folk.slept = now - 1000;
            m.folk.set_worked(now - 500);
        }
        assert!(!srv.summon_nio(Vec3::new(8.0, y as f64, 6.5), 6), "il en faut six ici");
        assert!(srv.summon_nio(Vec3::new(8.0, y as f64, 6.5), 5));
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::NIO).count(), 1);
        assert!(!srv.summon_nio(Vec3::new(8.0, y as f64, 6.5), 5), "ils viennent d'en voir un");
    }
}
