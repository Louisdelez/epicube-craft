//! Les effets durables des creatures, comme ceux des mobs de Minecraft 26.3 (LivingEntity.tickEffects,
//! canBeAffected, MobEffect.applyEffectTick, onMobHurt, onMobRemoved) :
//! - un effet recu se cumule selon la meme regle que chez le joueur, et s'use d'un tick par tick ;
//! - les morts-vivants ne prennent ni le poison ni la regeneration, l'ishi-mushi pas le Mushi-tsuki, le nuppeppo
//!   pas le Suintement ;
//! - le poison ronge un point toutes les 25 >> niveau ticks sans descendre sous un point ; la fletrissure, toutes
//!   les 40 >> niveau, et elle tue ; la regeneration rend un point toutes les 50 >> niveau ;
//! - vitesse et lenteur changent son pas ; la levitation l'eleve de 0,05 bloc par tick et par niveau ; la chute
//!   lente divise la pesanteur par huit ; la resistance retient 20 % des coups par niveau ; la force et la
//!   faiblesse changent ses coups ; la resistance au feu l'en protege ; la surbrillance le fait luire ;
//! - Mushi-tsuki : une blessure sur dix fait sortir un ou deux ishi-mushi ;
//! - a sa mort (comme a celle d'un joueur) : Charge de vent, une rafale de 3 a 5 a mi-hauteur ; Tissage, deux ou
//!   trois toiles posees au hasard autour (pas sans la regle `mobGriefing`, sauf pour un joueur) ; Suintement,
//!   deux nuppeppo moyens, moins s'il y en a trop alentour (la regle `maxEntityCramming`).
use super::*;
use shared::effects::{self as fx, Effect};

/// Ce que la mort d'un corps sous effets laisse : (ou il est, sa hauteur, rafale, toiles, nuppeppo, un joueur).
pub(crate) struct DeathFx {
    pub at: Vec3,
    pub height: f64,
    pub wind: bool,
    pub weave: bool,
    pub ooze: bool,
    pub player: bool,
}

impl DeathFx {
    pub(crate) fn of(fx: &fx::Effects, at: Vec3, height: f64, player: bool) -> Option<DeathFx> {
        let d = DeathFx { at, height, wind: fx.has(fx::WIND_CHARGED), weave: fx.has(fx::WEAVING), ooze: fx.has(fx::OOZING), player };
        (d.wind || d.weave || d.ooze).then_some(d)
    }
}

/// La creature peut-elle recevoir cet effet (LivingEntity.canBeAffected) ?
pub(crate) fn can_take(kind: shared::mobs::Espece, e: fx::Kind) -> bool {
    match e {
        fx::POISON | fx::REGENERATION => !crate::undead(kind),
        fx::INFESTED => kind != mk::ISHI_MUSHI,
        fx::OOZING => !mk::nuppe_kind(kind),
        // Le gashadokuro et Orochi ne se fletrissent pas (WitherSkeleton, WitherBoss : canBeAffected).
        fx::WITHER => !matches!(kind, mk::GASHADOKURO | mk::OROCHI),
        _ => true,
    }
}

/// La pesanteur d'un tick sur l'elan vertical `vy` (en blocs par seconde) : la levitation l'eleve vers 0,05 bloc
/// par tick et par niveau, la chute lente ne laisse qu'un huitieme de la pesanteur a qui tombe.
pub(crate) fn fall(m: &Mob, vy: f64) -> f64 {
    if let Some(a) = m.fx.amp(fx::LEVITATION) {
        return vy + (0.05 * 20.0 * (a as f64 + 1.0) - vy) * 0.2;
    }
    let g = shared::physics::G / if vy <= 0.0 && m.fx.has(fx::SLOW_FALLING) { 8.0 } else { 1.0 };
    (vy - g * DT).max(-50.0)
}

/// Ne craint pas le feu : de nature, ou sous Resistance au feu.
pub(crate) fn fireproof(m: &Mob) -> bool {
    mk::fire_immune(m.kind) || m.fx.has(fx::FIRE_RESISTANCE)
}

impl Server {
    /// La creature `id` recoit un effet durable (deja mis a sa duree).
    pub(crate) fn mob_take_effect(&mut self, id: u32, e: Effect) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
        if !can_take(m.kind, e.kind) || m.hp <= 0.0 {
            return;
        }
        let (kind, ticks) = (e.kind, e.ticks);
        if m.fx.add(e) && kind == fx::GLOWING {
            let ticks = if ticks < 0 { u16::MAX } else { ticks.min(u16::MAX as i32) as u16 };
            self.broadcast(ServerMsg::MobGlow { id, ticks }, None);
        }
    }

    /// La creature blessee sous Mushi-tsuki : une fois sur dix, un ou deux ishi-mushi sortent d'elle
    /// (InfestedMobEffect.onMobHurt).
    pub(super) fn kusuri_hurt(&mut self, at: Vec3, yaw: f64) {
        for _ in 0..self.rng.range(1, 3) {
            let a = yaw + (self.rng.d() - 0.5) * std::f64::consts::PI;
            let id = self.next_drop;
            self.spawn_mob(mk::ISHI_MUSHI, at, 0.0, mk::max_hp(mk::ISHI_MUSHI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.vel = Vec3::new(-a.sin(), 0.0, a.cos()) * 6.0;
                m.yaw = a;
            }
        }
    }

    /// Ce que laisse la mort d'un corps sous Charge de vent, Tissage ou Suintement.
    pub(crate) fn death_fx(&mut self, d: DeathFx) {
        if d.wind {
            let r = 3.0 + self.rng.d() * 2.0;
            self.wind_blast(d.at + Vec3::Y * d.height / 2.0, r, 1.22, false, false);
        }
        if d.weave && (d.player || self.game.on(shared::gamerules::MOB_GRIEFING)) {
            let want = self.rng.range(2, 4) as usize;
            let c = cell(d.at);
            let mut webs: Vec<[i32; 3]> = Vec::new();
            for _ in 0..15 {
                let q = [c[0] + self.rng.range(-1, 2), c[1] + self.rng.range(-1, 2), c[2] + self.rng.range(-1, 2)];
                let here = self.world.get(q).is_some_and(|(b, _)| items::replaceable(b));
                let below = self.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|(b, bm)| blocks::sturdy_up(b, bm));
                if here && below && !webs.contains(&q) {
                    webs.push(q);
                    if webs.len() >= want {
                        break;
                    }
                }
            }
            for q in webs {
                self.world.set(q, blocks::COBWEB, 0);
            }
        }
        if d.ooze {
            // Deux nuppeppo moyens, sans depasser l'entassement permis a 2 blocs du corps.
            let cram = self.game.get(shared::gamerules::MAX_ENTITY_CRAMMING);
            let near = self.mobs.iter().filter(|m| m.kind == mk::NUPPEPPO && !m.dead && m.hp > 0.0 && (m.pos - d.at).abs().max_element() <= 2.0 + 1.0).count() as i64;
            let n = if cram < 1 { 2 } else { (cram as i64 - near.min(cram as i64)).clamp(0, 2) };
            for _ in 0..n {
                let id = self.next_drop;
                self.spawn_mob(mk::NUPPEPPO, d.at + Vec3::Y * 0.5, 0.0, shared::mobs::nuppe::hp(2));
                self.set_nuppe_size(id, 2);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.yaw = self.rng.d() * std::f64::consts::TAU;
                }
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick des effets d'une creature : ce qu'ils font, et leur usure.
    pub(super) fn kusuri_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if m.fx.list.is_empty() {
            return;
        }
        let undead = crate::undead(m.kind);
        let keep = m.fx.resistance_keep();
        let mut hurt = false;
        for e in m.fx.list.iter() {
            if !e.acts_now() {
                continue;
            }
            match e.kind {
                fx::POISON if !undead && m.hp > 1.0 => {
                    m.hp = (m.hp - keep).max(1.0);
                    hurt = true;
                }
                fx::WITHER => {
                    m.hp -= keep;
                    hurt = true;
                }
                fx::REGENERATION if !undead && m.hp > 0.0 => m.hp = (m.hp + 1.0).min(m.max_hp()),
                _ => {}
            }
        }
        if hurt {
            m.shaken = true;
            acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
        }
        let mut ended = false;
        m.fx.list.retain_mut(|e| {
            let (alive, _) = e.tick_down();
            ended |= !alive && e.kind == fx::GLOWING;
            alive
        });
        if ended {
            acts.push(Act::Send(ServerMsg::MobGlow { id: m.id, ticks: 0 }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> i32 {
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -16..=24 {
            for dx in -16..=24 {
                for dy in -2..=20 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y
    }

    fn mob(srv: &mut Server, kind: shared::mobs::Espece, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        id
    }

    fn get(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// G2 : les creatures gardent leurs effets ; poison, fletrissure, regeneration, levitation, resistance ; et ce
    /// que laisse une mort sous Charge de vent, Tissage, Suintement.
    #[test]
    fn creatures_keep_their_effects() {
        let mut srv = Server::new(23, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 40.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let at = Vec3::new(4.5, y as f64, 4.5);

        // Le poison ronge sans tuer ; le mort-vivant ne le prend pas.
        let cow = mob(&mut srv, mk::COW, at);
        let zombie = mob(&mut srv, mk::ZOMBIE, at + Vec3::X * 6.0);
        for id in [cow, zombie] {
            srv.mob_effect(id, Effect::new(fx::POISON, 1, 400), 1.0);
        }
        assert!(get(&srv, cow).fx.has(fx::POISON) && !get(&srv, zombie).fx.has(fx::POISON));
        for _ in 0..400 {
            srv.tick_mobs();
        }
        assert_eq!(get(&srv, cow).hp, 1.0);
        assert!(!get(&srv, cow).fx.has(fx::POISON));
        // La regeneration rend un point toutes les 50 >> niveau ticks.
        srv.mob_effect(cow, Effect::new(fx::REGENERATION, 1, 100), 1.0);
        for _ in 0..100 {
            srv.tick_mobs();
        }
        assert_eq!(get(&srv, cow).hp, 5.0);
        // La resistance IV retient 80 % d'un coup.
        srv.mob_effect(cow, Effect::new(fx::RESISTANCE, 3, 100), 1.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == cow).unwrap();
        assert!((taken(m, 5.0) - 1.0).abs() < 1e-9);
        // La lenteur IV fait 60 % de pas en moins ; la levitation eleve.
        assert!((fx::Effects { list: vec![Effect::new(fx::SLOWNESS, 3, 20)] }.speed_factor() - 0.4).abs() < 1e-9);
        let y0 = get(&srv, cow).pos.y;
        srv.mob_effect(cow, Effect::new(fx::LEVITATION, 0, 40), 1.0);
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert!(get(&srv, cow).pos.y > y0 + 1.0, "{} {}", get(&srv, cow).pos.y, y0);
        // La fletrissure tue.
        srv.mob_effect(cow, Effect::new(fx::WITHER, 4, 400), 1.0);
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert!(!srv.mobs.iter().any(|m| m.id == cow));
        srv.mobs.clear();

        // Une mort sous Suintement : deux nuppeppo moyens ; sous Tissage, deux ou trois toiles ; sous Charge de vent, une
        // rafale qui repousse le joueur proche.
        let cow = mob(&mut srv, mk::COW, at);
        for k in [fx::OOZING, fx::WEAVING, fx::WIND_CHARGED] {
            srv.mob_effect(cow, Effect::new(k, 0, 400), 1.0);
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [6.5, y as f64, 4.5]);
        c.ready = true;
        srv.clients.insert(2, c);
        srv.mobs.iter_mut().find(|m| m.id == cow).unwrap().hp = 0.0;
        srv.tick_mobs();
        let slimes: Vec<u8> = srv.mobs.iter().filter(|m| m.kind == mk::NUPPEPPO).map(|m| m.size).collect();
        assert_eq!(slimes, vec![2, 2]);
        let mut webs = 0;
        for dz in -1..=1 {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    webs += srv.world.get([4 + dx, y + dy, 4 + dz]).is_some_and(|(b, _)| b == blocks::COBWEB) as i32;
                }
            }
        }
        assert!((2..=3).contains(&webs), "{webs}");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Knock { .. })));
        // Le nuppeppo ne prend pas le Suintement ; un joueur qui meurt sous Suintement en laisse aussi.
        let slime = srv.mobs[0].id;
        srv.mob_effect(slime, Effect::new(fx::OOZING, 0, 400), 1.0);
        assert!(!get(&srv, slime).fx.has(fx::OOZING));
        srv.mobs.clear();
        srv.clients.get_mut(&2).unwrap().effects.add(Effect::new(fx::OOZING, 0, 400));
        srv.kill(2);
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::NUPPEPPO).count(), 2);
    }
}
