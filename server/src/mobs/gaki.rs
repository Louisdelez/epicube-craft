//! Le gaki, l'affame de Yomi (le piglin zombifie de Minecraft 26.3 : ZombifiedPiglin, NeutralMob) :
//! - 20 PV, 2 d'armure, 0,23 de vitesse, 35 blocs de suivi, 5 de coup et un tachi d'or a la main (8 en tout) ; un
//!   sur vingt nait petit ; il ne brule pas au soleil, ni dans le feu ni dans la lave ; jamais de renforts ;
//! - neutre : il ne s'en prend qu'a qui le frappe ; alors toute la bande a portee de suivi (dix blocs en hauteur)
//!   qui n'a pas de cible prend la meme (HurtByTargetGoal.setAlertOthers), et tant qu'il la voit, il rappelle les
//!   siens toutes les 4 a 6 secondes ;
//! - sa colere dure 20 a 39 secondes, qui ne s'ecoulent que lorsqu'il a perdu sa proie ; un joueur mort est oublie
//!   (la regle pardon_des_morts) ;
//! - il nait par bandes de quatre dans les landes de braise (100), seul ou a quatre dans le bois de higanbana (1), a
//!   quatre dans la forteresse (5) ; dans le monde d'en haut, sur le voile d'un torii de Yomi (une chance sur 2000 par
//!   niveau de difficulte a chaque tick au hasard), et du sanglier que frappe la foudre ;
//! - tue, il laisse 0 a 1 chair putride et 0 a 1 pepite d'or (plus 0 a Butin chacun) ; tue par un joueur, un lingot
//!   d'or une fois sur quarante (plus 1 % par niveau de Butin) ; 5 points d'experience.
use super::*;

/// Sa colere : 20 a 39 secondes (TimeUtil.rangeOfSeconds(20, 39)).
pub(crate) const ANGER: (i32, i32) = (400, 780);
/// Entre deux rappels de la bande : 4 a 6 secondes.
const ALERT: (i32, i32) = (80, 120);

/// L'etat d'un gaki : sa colere (ticks restants, et contre qui), le prochain rappel.
#[derive(Clone, Copy, Default)]
pub(crate) struct Gaki {
    pub(crate) anger: i32,
    pub(crate) at: Option<u32>,
    alert: i32,
}

/// Ce qu'il laisse : 0 a 1 chair putride, 0 a 1 pepite d'or, plus 0 a Butin chacun ; tue par un joueur, 2,5 % (plus
/// 1 % par niveau de Butin) d'un lingot d'or.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let mut out = Vec::new();
    for id in [items::ROTTEN, items::GOLD_NUGGET] {
        let n = rng.range(0, 2) + rng.range(0, looting + 1);
        if n > 0 {
            out.push(Stack::new(id, n as u8));
        }
    }
    if by_player && rng.d() < 0.025 + 0.01 * looting as f64 {
        out.push(Stack::new(items::GOLD_INGOT, 1));
    }
    out
}

/// Son tachi d'or.
pub(crate) fn sword() -> Stack {
    Stack::new(items::tool_id(items::SWORD, 6), 1)
}

impl Server {
    /// Les gaki a portee de suivi (dix blocs en hauteur) sans cible prennent celle de leur frere.
    pub(crate) fn gaki_alert(&mut self, from: u32, at: Vec3, range: f64, player: u32) {
        for o in self.mobs.iter_mut().filter(|o| o.id != from && o.kind == mk::GAKI && o.hp > 0.0 && o.target.is_none()) {
            if (o.pos.x - at.x).abs() <= range && (o.pos.z - at.z).abs() <= range && (o.pos.y - at.y).abs() <= 10.0 {
                (o.target, o.unseen, o.path_cd) = (Some(player), 0, 0);
            }
        }
    }

    /// Un joueur frappe un gaki : il s'en prend a lui, et la bande avec lui.
    pub(crate) fn gaki_struck(&mut self, mob: u32, player: u32) {
        let fair = self.clients.get(&player).is_some_and(|c| !c.dead && !shared::rules::invulnerable(c.mode));
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && m.hp > 0.0) else { return };
        if !fair {
            return;
        }
        (m.target, m.unseen, m.path_cd) = (Some(player), 0, 0);
        let (at, range) = (m.pos, m.follow_range());
        self.gaki_alert(mob, at, range, player);
    }

    /// G9 : une creature blesse un gaki : lui et ses freres sans cible a portee s'en prennent a elle (ZombifiedPiglin :
    /// HurtByTargetGoal et alertOthers, pour toute creature, pas seulement les joueurs).
    pub(crate) fn gaki_mob_struck(&mut self, mob: u32, by: u32) {
        let Some((at, range)) = self.mobs.iter().find(|m| m.id == mob && m.kind == mk::GAKI && m.hp > 0.0).map(|m| (m.pos, m.follow_range())) else { return };
        if !self.mobs.iter().any(|m| m.id == by && m.hp > 0.0) {
            return;
        }
        let anger = self.rng.range(ANGER.0, ANGER.1 + 1);
        for o in self.mobs.iter_mut().filter(|o| o.kind == mk::GAKI && o.hp > 0.0 && (o.id == mob || (o.target.is_none() && o.hunt.is_none()))) {
            if (o.pos.x - at.x).abs() <= range && (o.pos.z - at.z).abs() <= range && (o.pos.y - at.y).abs() <= 10.0 {
                (o.hunt, o.path_cd) = (Some(by), 0);
                o.gaki.anger = o.gaki.anger.max(anger);
            }
        }
    }

    /// Un nouveau gaki : son tachi d'or (ZombifiedPiglin.populateDefaultEquipmentSlots).
    pub(crate) fn gaki_born(&mut self, kind: shared::mobs::Espece, pos: Vec3, yaw: f64, keep: bool) -> u32 {
        let id = self.next_drop;
        self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
        self.monster_finalize(id);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.yaw = yaw;
            m.pet.kept |= keep;
        }
        id
    }

    /// La foudre sur un sanglier : il devient gaki, qui reste (Pig.thunderHit) ; en paisible, il n'est que blesse.
    pub(crate) fn pigs_struck(&mut self, ids: &[u32]) {
        for id in ids {
            let Some(i) = self.mobs.iter().position(|m| m.id == *id && m.kind == mk::PIG && m.hp > 0.0) else { continue };
            let (pos, yaw) = (self.mobs[i].pos, self.mobs[i].yaw);
            // Il change sans rien garder de ce qu'il portait (ConversionParams.single(this, false, true)).
            self.mobs.swap_remove(i);
            self.world.cargo.remove(id);
            self.broadcast(ServerMsg::MobRemove { id: *id }, None);
            let g = self.next_drop;
            self.spawn_mob(mk::GAKI, pos, 0.0, mk::max_hp(mk::GAKI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == g) {
                (m.yaw, m.pet.kept) = (yaw, true);
                m.set_gear(0, Some(sword()));
            }
        }
    }

    /// Le voile d'un torii de Yomi, dans le monde d'en haut (NetherPortalBlock.randomTick) : une chance sur 2000 par
    /// niveau de difficulte, un gaki sort sur le sol au pied du voile.
    pub(crate) fn portal_tick(&mut self, p: [i32; 3]) {
        if self.dim != shared::terre::JAPON || !self.spawning || !self.game.on(shared::gamerules::SPAWN_MOBS) {
            return;
        }
        if self.rng.range(0, 2000) >= self.rules.difficulty as i32 {
            return;
        }
        let mut q = p;
        while q[1] > 1 && self.world.get(q).is_some_and(|(b, _)| b == ABYSS_PORTAL) {
            q[1] -= 1;
        }
        let Some((b, bm)) = self.world.get(q) else { return };
        if !blocks::solid(b, bm) || b == BEDROCK {
            return;
        }
        let pos = Vec3::new(q[0] as f64 + 0.5, q[1] as f64 + 1.0, q[2] as f64 + 0.5);
        // Il nait dans le voile, qui se traverse.
        let (hw, h) = mk::size(mk::GAKI);
        if overlaps(&self.world, pos, hw, h) {
            return;
        }
        let yaw = self.rng.d() * std::f64::consts::TAU;
        self.gaki_born(mk::GAKI, pos, yaw, false);
    }

    /// Deux gaki pour la photo, un grand et un petit, sur la mousse pourpre.
    pub(crate) fn demo_gaki(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { CRIMSON_MOSS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        for (dx, dz, yaw, baby) in [(0.0, 5.0, std::f64::consts::PI * 0.9, false), (1.6, 4.0, std::f64::consts::PI * 0.75, true)] {
            let pos = Vec3::new(o[0] as f64 + 0.5 + dx, o[1] as f64, o[2] as f64 + dz);
            let id = self.gaki_born(mk::GAKI, pos, yaw, true);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
                m.age = if baby { -mk::BABY_TIME } else { 0.0 };
                m.seat = None;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Le gaki, chaque tick (NeutralMob.updatePersistentAnger, ZombifiedPiglin.customServerAiStep) : une cible le met
    /// en colere ; sans cible, la colere s'ecoule ; fache, il reprend qui l'a fache des qu'il le voit, et rappelle la
    /// bande.
    pub(super) fn gaki_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], acts: &mut Vec<Act>) {
        // Un joueur mort (ou parti) est pardonne.
        if let Some(p) = m.gaki.at {
            if !players.iter().any(|x| x.0 == p) && self.srv.game.on(shared::gamerules::FORGIVE_DEAD_PLAYERS) {
                m.gaki = Gaki::default();
                m.target = None;
                return;
            }
        }
        if let Some(t) = m.target {
            if m.gaki.at != Some(t) {
                let first = m.gaki.at.is_none();
                m.gaki.at = Some(t);
                m.gaki.anger = self.rng.range(ANGER.0, ANGER.1 + 1);
                if first {
                    m.gaki.alert = self.rng.range(ALERT.0, ALERT.1 + 1);
                    self.sound(cell(m.pos), shared::proto::sound::GAKI, 0);
                }
            }
        } else if m.gaki.anger > 0 {
            m.gaki.anger -= 1;
            if m.gaki.anger == 0 {
                m.gaki = Gaki::default();
                return;
            }
        }
        let Some(at) = m.gaki.at else { return };
        let eye = m.pos + Vec3::Y * m.dims().1 * 0.85;
        // Fache, il reprend sa proie des qu'il la voit, une fois sur dix (NearestAttackableTargetGoal, isAngryAt).
        if m.target.is_none() && self.rng.range(0, 10) == 0 {
            if let Some(p) = players.iter().find(|p| p.0 == at && !p.3 && p.1.distance(m.pos) <= m.follow_range()) {
                if shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62) {
                    (m.target, m.unseen, m.path_cd) = (Some(at), 0, 0);
                }
            }
        }
        // Le rappel de la bande, tant qu'il voit sa cible.
        if let Some(t) = m.target {
            if m.gaki.alert > 0 {
                m.gaki.alert -= 1;
            } else {
                if players.iter().any(|p| p.0 == t && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62)) {
                    acts.push(Act::GakiAlert(m.id, m.pos, m.follow_range(), t));
                }
                m.gaki.alert = self.rng.range(ALERT.0, ALERT.1 + 1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn tick(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// D12a : neutre, le gaki ne bouge pas vers le joueur ; frappe, il s'en prend a lui, et la bande avec lui ; sa
    /// colere s'ecoule une fois la proie perdue ; un mort est pardonne.
    #[test]
    fn the_gaki_is_neutral_until_struck_then_the_band_comes() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 14.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let a = srv.gaki_born(mk::GAKI, Vec3::new(8.5, y, 8.5), 0.0, true);
        let b = srv.gaki_born(mk::GAKI, Vec3::new(-8.5, y, 4.5), 0.0, true);
        let far = srv.gaki_born(mk::GAKI, Vec3::new(8.5, y, -32.0), 0.0, true);
        let sw = sword().id;
        assert!(srv.mobs.iter().filter(|m| m.kind == mk::GAKI).all(|m| m.hand.map(|s| s.id) == Some(sw)));
        assert_eq!(mk::max_hp(mk::GAKI), 20.0);
        assert!(mk::melee(mk::GAKI) + oni::weapon_bonus(&sword()) >= 8.0);
        tick(&mut srv, 200);
        assert!(srv.mobs.iter().all(|m| m.target.is_none()), "neutre");
        assert_eq!(srv.clients[&1].hp, 20.0);
        srv.gaki_struck(a, 1);
        let t = |srv: &Server, id: u32| srv.mobs.iter().find(|m| m.id == id).unwrap().target;
        assert_eq!((t(&srv, a), t(&srv, b)), (Some(1), Some(1)));
        // Hors de portee de suivi (35 blocs de l'appelant), le troisieme ne vient pas.
        assert_eq!(t(&srv, far), None);
        let mut hit = false;
        for _ in 0..200 {
            tick(&mut srv, 1);
            srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
            if srv.clients[&1].hp < 20.0 {
                hit = true;
                break;
            }
        }
        assert!(hit, "la bande frappe");
        let g = srv.mobs.iter().find(|m| m.id == a).unwrap().gaki;
        assert!(g.at == Some(1) && (ANGER.0..=ANGER.1).contains(&g.anger) || g.anger > 0);
        // La proie partie (morte), il pardonne.
        srv.clients.get_mut(&1).unwrap().dead = true;
        tick(&mut srv, 2);
        assert!(srv.mobs.iter().filter(|m| m.kind == mk::GAKI).all(|m| m.gaki.at.is_none() && m.target.is_none()));
    }

    /// D12a : la colere ne s'ecoule que sans proie : 20 a 39 secondes ; le feu et la lave ne le blessent pas.
    #[test]
    fn anger_fades_only_without_prey_and_fire_spares_him() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 60.0]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        srv.clients.insert(1, c);
        let a = srv.gaki_born(mk::GAKI, Vec3::new(8.5, y, 8.5), 0.0, true);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            m.gaki.at = Some(1);
            m.gaki.anger = 100;
            m.fire = 200;
        }
        // Le joueur est trop loin pour etre vu : la colere s'ecoule, tick a tick.
        tick(&mut srv, 99);
        let m = srv.mobs.iter().find(|m| m.id == a).unwrap();
        assert_eq!((m.gaki.anger, m.gaki.at), (1, Some(1)));
        assert_eq!(m.hp, 20.0, "le feu ne le blesse pas");
        tick(&mut srv, 1);
        let m = srv.mobs.iter_mut().find(|m| m.id == a).unwrap();
        assert_eq!((m.gaki.anger, m.gaki.at), (0, None));
        (m.pos, m.vel, m.wander, m.timer) = (Vec3::new(8.5, y, 8.5), Vec3::ZERO, Vec3::ZERO, 1000.0);
        srv.world.set([8, y as i32, 8], LAVA, 0);
        tick(&mut srv, 40);
        assert_eq!(srv.mobs.iter().find(|m| m.id == a).unwrap().hp, 20.0, "ni la lave");
    }

    /// D12a : le butin, la foudre sur le sanglier, le voile du torii.
    #[test]
    fn loot_lightning_and_portal() {
        let mut rng = Rng::new(3);
        let (mut ingots, n) = (0, 20_000);
        for _ in 0..n {
            for s in loot(true, 0, &mut rng) {
                assert!(s.n <= 1);
                ingots += (s.id == items::GOLD_INGOT) as u32;
            }
            assert!(loot(false, 0, &mut rng).iter().all(|s| s.id != items::GOLD_INGOT));
        }
        assert!((350..650).contains(&ingots), "{ingots}");
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let pig = srv.next_drop;
        srv.spawn_mob(mk::PIG, Vec3::new(2.5, y, 2.5), 0.0, 10.0);
        srv.lightning([2, y as i32, 2]);
        assert!(!srv.mobs.iter().any(|m| m.id == pig));
        let g = srv.mobs.iter().find(|m| m.kind == mk::GAKI).expect("un gaki");
        assert!(g.pet.kept && g.hand.map(|s| s.id) == Some(sword().id));
        // Le voile : en normale, 2 chances sur 2000.
        srv.spawning = true;
        srv.mobs.clear();
        for k in 0..3 {
            srv.world.set([-6, y as i32 + k, 0], ABYSS_PORTAL, 2);
        }
        for _ in 0..20_000 {
            srv.portal_tick([-6, y as i32 + 2, 0]);
        }
        let n = srv.mobs.iter().filter(|m| m.kind == mk::GAKI).count();
        assert!((5..50).contains(&n), "{n}");
        assert!(srv.mobs.iter().filter(|m| m.kind == mk::GAKI && m.seat.is_none()).all(|m| (m.pos.y - y).abs() < 0.01));
    }
}
