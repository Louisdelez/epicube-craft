//! Les sanzoku, brigands a la masakari (le vindicateur de Minecraft 26.3 : Vindicator, VindicatorMeleeAttackGoal) :
//! - 24 PV, 0,35 de vitesse, 12 blocs de suivi ; une hache de fer a la main : 5 de coup, plus la hache, qui abat le
//!   bouclier qui la pare ;
//! - ils s'en prennent a qui les frappe (et les sanzoku a portee avec eux), au joueur, aux villageois et au
//!   gyoshonin, au Nio, tous en vue ;
//! - ils courent sur leur cible et frappent une fois par seconde (MeleeAttackGoal, 20 ticks) a portee de bras ;
//! - tues par un joueur, ils laissent 0 a 1 koban (plus 0 a 1 par niveau de Butin) ; leur hache, une fois sur douze ;
//! - nomme « Johnny », il s'en prend en dernier recours a toute creature en vue (VindicatorJohnnyAttackGoal, G22).
use super::*;
use compagnons::Foe;

/// Leur portee de suivi.
const FOLLOW: f64 = 12.0;
/// Une seconde entre deux coups.
const SWING: i32 = 20;

/// Le sanzoku nomme « Johnny » (Vindicator.setCustomName).
pub(crate) fn johnny(m: &Mob) -> bool {
    m.kind == mk::SANZOKU && m.name.as_deref() == Some("Johnny")
}

/// Un sanzoku qui nait : sa hache de fer.
pub(crate) fn arm(m: &mut Mob) {
    m.hand = Some(Stack::new(items::tool_id(items::AXE, 2), 1));
}

/// Ce qu'il laisse, tue par un joueur : 0 a 1 koban, plus 0 a Butin.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if !by_player {
        return Vec::new();
    }
    let n = rng.range(0, 2) + rng.range(0, looting + 1);
    (n > 0).then(|| Stack::new(items::KOBAN, n as u8)).into_iter().collect()
}

impl Server {
    /// Le coup d'un assaillant (sanzoku, shikigami) sur une creature : le villageois fuit, le Nio et le gyoshonin se
    /// retournent contre lui.
    pub(super) fn raider_hack(&mut self, victim: u32, dmg: f64, knock: Vec3, by: u32) {
        let Some(from) = self.mobs.iter().find(|m| m.id == by && m.hp > 0.0).map(|m| m.pos) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0) else { return };
        if m.hurt_cd > 0.0 {
            return;
        }
        let d = taken(m, items::mitigate(dmg, m.armor_pts(), m.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0)));
        m.hp -= d;
        m.hurt_cd = 0.5;
        m.vel += knock * m.knock_k() * shared::physics::ELAN;
        if !mk::hostile(m.kind) && m.kind != mk::NIO {
            (m.panic, m.flee_from) = (4.0, from);
        }
        self.broadcast(ServerMsg::MobHurt { id: victim }, None);
        self.nio_struck(victim, Foe::Mob(by));
        self.trader_struck(victim, Foe::Mob(by));
        self.hito_feud(victim, by);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn ground(srv: &mut Server) -> f64 {
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -40..=40 {
            for dx in -40..=40 {
                for dy in -2..=20 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// D11i : le sanzoku court sur le joueur, frappe de sa hache une fois par seconde, et abat son bouclier.
    #[test]
    fn the_sanzoku_runs_and_cleaves() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 14.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::SANZOKU, Vec3::new(8.5, y, 6.5), 0.0, mk::max_hp(mk::SANZOKU));
        assert_eq!(mk::max_hp(mk::SANZOKU), 24.0);
        let axe = items::tool_id(items::AXE, 2);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hand.map(|s| s.id), Some(axe));
        let mut hits = Vec::new();
        let mut hp = srv.clients[&1].hp;
        for t in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
            let now = srv.clients[&1].hp;
            if now < hp {
                hits.push(t);
                srv.clients.get_mut(&1).unwrap().hp = 20.0;
            }
            hp = srv.clients[&1].hp;
            if hits.len() >= 3 {
                break;
            }
        }
        assert!(hits.len() >= 3, "{hits:?}");
        assert!(hits.windows(2).all(|w| w[1] - w[0] >= SWING as usize), "{hits:?}");
        // Le coup : 5, plus la hache de fer.
        assert!(mk::melee(mk::SANZOKU) + oni::weapon_bonus(&Stack::new(axe, 1)) > 10.0);
        // Butin : rien sans joueur ; au plus un koban, plus le Butin.
        let mut rng = Rng::new(5);
        assert!(loot(false, 3, &mut rng).is_empty());
        for _ in 0..50 {
            assert!(loot(true, 0, &mut rng).iter().all(|s| s.id == items::KOBAN && s.n <= 1));
        }
    }

    /// G22 : nomme « Johnny », il frappe toute creature, meme un autre assaillant ; sans ce nom, il les laisse.
    #[test]
    fn johnny_cleaves_any_creature() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let id = srv.next_drop;
        srv.spawn_mob(mk::SANZOKU, Vec3::new(8.5, y, 6.5), 0.0, mk::max_hp(mk::SANZOKU));
        let pig = srv.next_drop;
        srv.spawn_mob(mk::PIG, Vec3::new(8.5, y, 9.5), 0.0, 10.0);
        let run = |srv: &mut Server| {
            for _ in 0..200 {
                srv.tick += 1;
                srv.tick_mobs();
                if srv.mobs.iter().find(|m| m.id == pig).is_none_or(|m| m.hp < 10.0) {
                    return true;
                }
            }
            false
        };
        assert!(!run(&mut srv), "sans nom, il laisse le cochon");
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().name = Some("Johnny".into());
        let p = srv.mobs.iter().find(|m| m.id == id).unwrap().pos;
        srv.mobs.iter_mut().find(|m| m.id == pig).unwrap().pos = p + Vec3::new(0.0, 0.0, 3.0);
        assert!(run(&mut srv), "Johnny le frappe");
    }
}

impl crate::tour::Tour<'_> {
    /// Une cible pour un assaillant, une fois sur dix (NearestAttackableTargetGoal) : le joueur en vue, sinon un
    /// villageois ou le gyoshonin, sinon le Nio ; `sight` : les creatures aussi doivent etre en vue.
    pub(super) fn raider_pick(&mut self, m: &Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], follow: f64, sight: bool) -> Option<Foe> {
        if self.rng.range(0, 10) != 0 {
            return None;
        }
        let eye = m.pos + Vec3::Y * m.dims().1 * 0.85;
        let sees = |p: Vec3, h: f64| shared::path::sees(&self.srv.world, eye, p + Vec3::Y * h * 0.85);
        let near = |a: &Vec3, b: &Vec3| a.distance(m.pos).total_cmp(&b.distance(m.pos));
        let player = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) <= follow && sees(p.1, 1.8)).min_by(|a, b| near(&a.1, &b.1)).map(|p| Foe::Player(p.0));
        let mob = |kinds: &[shared::mobs::Espece]| scene.bodies.iter().filter(|b| kinds.contains(&b.kind) && b.pos.distance(m.pos) <= follow && (!sight || sees(b.pos, b.h))).min_by(|a, b| near(&a.pos, &b.pos)).map(|b| Foe::Mob(b.id));
        let any = || {
            // Johnny : toute creature qu'on peut frapper (LivingEntity.attackable : pas le yoroi-kake).
            scene
                .bodies
                .iter()
                .filter(|b| johnny(m) && b.id != m.id && !matches!(b.kind, mk::YOROI_KAKE | mk::REISEKI) && b.pos.distance(m.pos) <= follow && (!sight || sees(b.pos, b.h)))
                .min_by(|a, b| near(&a.pos, &b.pos))
                .map(|b| Foe::Mob(b.id))
        };
        player.or_else(|| mob(&[mk::VILLAGER, mk::GYOSHONIN])).or_else(|| mob(&[mk::NIO])).or_else(any)
    }

    /// Le sanzoku : choisir sa cible, y courir, frapper.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sanzoku_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.panic = 0.0;
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
        }
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8, 0.3)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h, b.hw)),
        };
        if m.nob.foe.is_some_and(|f| at(f).is_none_or(|(p, _, _)| p.distance(m.pos) > FOLLOW)) {
            m.nob.foe = None;
        }
        if m.nob.foe.is_none() {
            m.nob.foe = self.raider_pick(m, scene, players, FOLLOW, true);
            if m.nob.foe.is_some() {
                self.sound(cell(m.pos), shared::proto::sound::SANZOKU, 0);
            }
        }
        m.ill.hit_cd -= 1;
        let Some(foe) = m.nob.foe else { return self.raid_walk(m, speed, paths) };
        let (goal, h, thw) = at(foe)?;
        let (hw, mh) = m.dims();
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        // A portee de bras : sa boite elargie de 0,83 de chaque cote touche celle de sa cible ; du dos de l'ushi-oni,
        // la largeur de sa monture (VindicatorMeleeAttackGoal.getAttackReachSqr).
        let arm = if m.seat.is_some() { 0.83 + mk::size(mk::USHI_ONI).0 * 2.0 - 0.1 } else { 0.83 };
        let lift = if m.seat.is_some() { 1.6 } else { 0.0 };
        let reach = flat.x.abs() < hw + thw + arm && flat.z.abs() < hw + thw + arm && goal.y < m.pos.y + mh && goal.y + h > m.pos.y - lift;
        let want = if flat.length() > hw + thw + 0.3 { steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
        if reach && m.ill.hit_cd <= 0 && shared::path::sees(&self.srv.world, m.pos + Vec3::Y * mh * 0.85, goal + Vec3::Y * h * 0.85) {
            m.ill.hit_cd = SWING;
            let dmg = m.melee() + m.hand.map_or(0.0, |st| oni::weapon_bonus(&st));
            let knock = dir * 7.0 + Vec3::Y * 4.5;
            acts.push(match foe {
                Foe::Player(p) => Act::Hurt(p, dmg, knock, m.id),
                Foe::Mob(v) => Act::Hack(v, dmg, knock, m.id),
            });
            self.sound(cell(m.pos), shared::proto::sound::SANZOKU, 1);
        }
        Some((want, Some(dir)))
    }
}
