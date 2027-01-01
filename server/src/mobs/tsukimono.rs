//! Le tsukimono, le villageois possede (le ZombieVillager de Minecraft 26.3) :
//! - un oni (la classe Zombie) aux chiffres de l'oni, qui garde le metier du villageois qu'il etait ; il nait parmi
//!   les monstres (poids 5 contre 95 a l'oni, 1 contre 19 dans les dunes), d'un metier au hasard ;
//! - les oni s'en prennent aux villageois quand ils n'ont pas de joueur en vue (NearestAttackableTargetGoal
//!   AbstractVillager, a leur portee de traque, une fois sur dix ticks) ; le funayurei seulement la nuit ou dans l'eau ;
//! - un villageois tue par un oni devient tsukimono une fois sur deux en normal, toujours en difficile, jamais en
//!   facile (Zombie.killedEntity) ;
//! - affaibli (faiblesse) et nourri d'une kin-ringo (la pomme doree), il s'exorcise : 3 600 a 6 000 ticks, plus vite
//!   pres des koshi de fer et des futons (un tick de plus par tick, pour 30 % de chacun dans un cube de 8, au plus 14,
//!   une recherche par cent ticks) ; il tremble pendant ce temps, frappe plus fort (force I) et ne s'en va plus ;
//!   puis il redevient villageois, du meme metier, et laisse tomber ce qu'il portait.
use super::*;

/// Ce que le tsukimono porte en plus.
#[derive(Clone, Copy, Default)]
pub(crate) struct Tsuki {
    /// Les ticks d'exorcisme qui restent (0 : aucun).
    pub(crate) cure: i32,
    /// Qui l'exorcise.
    pub(crate) by: Option<u32>,
    /// La faiblesse qu'un remede lui a donnee, en ticks (toute creature la garde ici).
    pub(crate) weak: i32,
}

/// Le bonus de force pendant l'exorcisme (force I : 3 points).
pub(crate) const CURE_STRENGTH: f64 = 3.0;

/// L'allure d'un tsukimono : celle du metier du villageois qu'il etait (voir `trade::look`).
pub(crate) fn job(m: &Mob) -> u8 {
    m.pet.variant.min(4)
}

/// Ce que chaque monstre chasse hors des joueurs (les NearestAttackableTargetGoal de Minecraft 26.3) :
/// - les oni : villageois, marchands, Nio, et les petits umigame sur la plage ; le funayurei aussi l'osanshouo ;
/// - les samourais squelettes (AbstractSkeleton) : le Nio et les petits umigame sur la plage ;
/// - le gashadokuro (WitherSkeleton) : de meme, et les inoshishi-bito ;
/// - les tsuchigumo (SpiderTargetGoal) : le Nio, dans le noir seulement.
pub(crate) fn quarry(hunter: shared::mobs::Espece, b: &compagnons::Body) -> bool {
    let turtle = b.kind == mk::UMIGAME && b.baby && b.land;
    if mk::oni_kind(hunter) {
        return matches!(b.kind, mk::VILLAGER | mk::NIO | mk::GYOSHONIN) || turtle || (hunter == mk::FUNAYUREI && b.kind == mk::OSANSHOUO);
    }
    if mk::bone_kind(hunter) {
        return b.kind == mk::NIO || turtle;
    }
    if hunter == mk::GASHADOKURO {
        return matches!(b.kind, mk::NIO | mk::INOSHISHI_BITO) || turtle;
    }
    mk::spider_kind(hunter) && b.kind == mk::NIO
}

/// Ceux qui chassent d'autres creatures que les joueurs (voir `quarry`).
pub(crate) fn hunter(kind: shared::mobs::Espece) -> bool {
    mk::oni_kind(kind) || mk::bone_kind(kind) || mk::spider_kind(kind) || matches!(kind, mk::GASHADOKURO | mk::GAKI)
}

impl Server {
    /// Le coup d'un oni sur un villageois : il panique ; tue, il devient tsukimono selon la difficulte.
    pub(super) fn oni_strike(&mut self, victim: u32, dmg: f64, dir: Vec3, by: u32) {
        let Some(from) = self.mobs.iter().find(|m| m.id == by && m.hp > 0.0).map(|m| m.pos) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0) else { return };
        if m.hurt_cd > 0.0 {
            return;
        }
        let d = taken(m, items::mitigate(dmg, m.armor_pts(), m.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0)));
        m.hp -= d;
        m.hurt_cd = 0.5;
        m.vel += (dir * 7.0 + Vec3::Y * 4.5) * m.knock_k() * shared::physics::ELAN;
        (m.panic, m.flee_from) = (4.0, from);
        let (dead, kind) = (m.hp <= 0.0, m.kind);
        self.broadcast(ServerMsg::MobHurt { id: victim }, None);
        // Le Nio frappe se retourne contre l'oni.
        self.nio_struck(victim, compagnons::Foe::Mob(by));
        self.trader_struck(victim, compagnons::Foe::Mob(by));
        if dead && kind == mk::VILLAGER {
            let turns = match self.rules.difficulty {
                shared::rules::HARD => true,
                shared::rules::NORMAL => self.rng.range(0, 2) == 0,
                _ => false,
            };
            if turns {
                self.possess(victim);
            }
        }
    }

    /// Le villageois `id` devient tsukimono, du meme metier, a la meme place.
    pub(crate) fn possess(&mut self, id: u32) {
        let Some(k) = self.mobs.iter().position(|m| m.id == id && m.kind == mk::VILLAGER) else { return };
        let v = self.mobs.remove(k);
        self.broadcast(ServerMsg::MobRemove { id }, None);
        let t = self.next_drop;
        self.spawn_mob(mk::TSUKIMONO, v.pos, 0.0, mk::max_hp(mk::TSUKIMONO));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == t) {
            m.yaw = v.yaw;
            m.pet.variant = shared::trade::look(v.folk.prof);
            m.folk = v.folk.clone();
            m.pet.kept = true;
        }
        self.sound(cell(v.pos), shared::proto::sound::TSUKI, 2);
    }

    /// Un tsukimono ne naturellement : un metier au hasard.
    pub(super) fn tsuki_finalize(&mut self, id: u32) {
        let prof = self.rng.range(0, shared::trade::PROFESSIONS as i32) as shared::trade::Metier;
        let seed = ((self.rng.next() as u64) << 32) | self.rng.next() as u64;
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::TSUKIMONO) {
            m.folk = crate::village::Folk::of(prof, seed);
            m.pet.variant = shared::trade::look(prof);
        }
    }

    /// La kin-ringo tendue a un tsukimono affaibli : l'exorcisme commence.
    pub(crate) fn tsuki_cure(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.held() != Some(items::KIN_RINGO) {
            return false;
        }
        let creative = c.mode == shared::rules::CREATIVE;
        let ticks = 3600 + self.rng.range(0, 2401);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::TSUKIMONO && m.hp > 0.0) else { return false };
        if m.tsuki.weak <= 0 || m.tsuki.cure > 0 {
            return false;
        }
        (m.tsuki.cure, m.tsuki.by, m.tsuki.weak, m.pet.kept) = (ticks, Some(id), 0, true);
        let at = cell(m.pos);
        self.broadcast(ServerMsg::MobState { id: mob_id, state: 1, metier: 0 }, None);
        if !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                if let Some(st) = c.inv[c.sel].as_mut() {
                    st.n -= 1;
                    if st.n == 0 {
                        c.inv[c.sel] = None;
                    }
                }
                c.inv_dirty = true;
            }
        }
        self.sound(at, shared::proto::sound::TSUKI, 0);
        true
    }

    /// L'exorcisme acheve : le villageois revient, ce que portait le tsukimono tombe.
    pub(super) fn tsuki_cured(&mut self, at: Vec3, yaw: f64, folk: Box<crate::village::Folk>, gear: Vec<Stack>, by: Option<u32>) {
        let id = self.next_drop;
        // Celui qui l'a gueri : une grande et une petite faveur (ZOMBIE_VILLAGER_CURED), ses prix baissent.
        let key = by.and_then(|b| self.clients.get(&b)).map(|c| super::compagnons::owner_key(&c.account));
        if let Some(b) = by {
            self.emaki_event(b, shared::emaki::ev::CURE_ZOMBIE);
        }
        self.spawn_mob(folk.corps(), at, 0.0, mk::max_hp(mk::VILLAGER));
        if let Some(v) = self.mobs.iter_mut().find(|m| m.id == id) {
            (v.yaw, v.home) = (yaw, at);
            v.folk = *folk;
            v.folk.job = None;
            if let Some(key) = key {
                v.folk.add_gossip(&key, crate::village::gossip::MAJOR_POSITIVE, 20);
                v.folk.add_gossip(&key, crate::village::gossip::MINOR_POSITIVE, 25);
            }
        }
        if self.game.on(shared::gamerules::MOB_DROPS) {
            for st in gear {
                self.spawn_drop(at + Vec3::Y * 0.5, Vec3::Y * 2.0, st, 0.5);
            }
        }
        self.sound(cell(at), shared::proto::sound::TSUKI, 1);
    }
}

impl crate::tour::Tour<'_> {
    /// Un oni sans joueur en vue cherche un villageois : il garde celui qu'il chasse tant qu'il est a sa portee de
    /// traque, sinon une fois sur dix ticks il prend le plus proche qu'il voit.
    pub(super) fn oni_hunt(&mut self, m: &mut Mob, scene: &compagnons::Scene, day: bool) -> Option<(u32, Vec3)> {
        // La tsuchigumo ne chasse le Nio que dans le noir (SpiderTargetGoal : luminosite sous 0,5).
        let dark_ok = !mk::spider_kind(m.kind) || !self.bright_now(cell(m.pos), 12);
        if !hunter(m.kind) || m.de_pays() || !dark_ok || m.target.is_some() || self.srv.rules.difficulty == shared::rules::PEACEFUL {
            m.hunt = None;
            return None;
        }
        let range = m.follow_range();
        let (_, h) = m.dims();
        let eye = m.pos + Vec3::Y * h * 0.85;
        let funa = m.kind == mk::FUNAYUREI;
        // Ses proies (voir `quarry`).
        let kind = m.kind;
        let prey = |b: &compagnons::Body| b.id != m.id && quarry(kind, b);
        // Le yuki-daruma qui l'a bombarde, il le poursuit aussi.
        // Le gaki fache garde celle qui l'a blesse (voir `gaki`).
        let revenge = m.kind == mk::GAKI && m.gaki.anger > 0;
        if let Some(v) = m.hunt.and_then(|id| scene.body(id)).filter(|b| (prey(b) || b.kind == mk::YUKI_DARUMA || revenge) && b.pos.distance(m.pos) <= range && (!funa || self.funa_ok(day, b.pos))) {
            return Some((v.id, v.pos));
        }
        m.hunt = None;
        if !scene.bodies.iter().any(prey) || self.rng.range(0, 10) != 0 {
            return None;
        }
        let v = scene
            .bodies
            .iter()
            .filter(|b| prey(b) && b.pos.distance(m.pos) <= range && (!funa || self.funa_ok(day, b.pos)))
            .filter(|b| shared::path::sees(&self.srv.world, eye, b.pos + Vec3::Y * 1.62))
            .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))?;
        m.hunt = Some(v.id);
        m.path_cd = 0;
        Some((v.id, v.pos))
    }

    /// L'oni marche sur le villageois qu'il chasse et le frappe a portee (une fois par seconde).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn oni_hunt_step(&mut self, m: &mut Mob, victim: u32, at: Vec3, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> (Vec3, Vec3) {
        let (hw, _) = m.dims();
        let to = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
        let (flat, dir) = (to.length(), to.normalize_or_zero());
        // Le samourai squelette tire a l'arc a 15 blocs, comme sur un joueur (RangedBowAttackGoal).
        if mk::bone_kind(m.kind) {
            let seen = shared::path::sees(&self.srv.world, m.pos + Vec3::Y * 1.5, at + Vec3::Y * 0.5);
            let want = if flat > 15.0 || !seen { steer(&self.srv.world, m, at, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
            if seen && flat <= 15.0 {
                m.fuse += DT;
                if m.fuse >= 1.0 && m.atk_cd <= 0.0 {
                    m.fuse = 0.0;
                    m.atk_cd = bushi::interval(m.kind, difficulty >= shared::rules::HARD);
                    let from = m.pos + Vec3::Y * 1.5;
                    let mut aim = at + Vec3::Y * 0.4 - from;
                    aim.y += flat * 0.1;
                    let base = bushi::arrow_base(&mut self.rng, difficulty);
                    acts.push(Act::Arrow(from, aim.normalize_or_zero() * 32.0, base, bushi::tip_of(m.kind), m.id, m.hand.map_or(shared::ench::Ench::NONE, |st| st.ench)));
                }
            }
            return (want, dir);
        }
        // G22 : Kuraoni court a 1,2 sur la creature qui l'a fache et la frappe de 30 toutes les 18 ticks ; son coup
        // repousse son cri (Warden.doHurtTarget).
        if m.kind == mk::KURAONI {
            let busy = super::kuraoni::busy(m);
            let want = if flat > 0.8 && !busy { steer(&self.srv.world, m, at, speed * mk::pace(1.2), difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
            if !busy && (at.y - m.pos.y).abs() < 1.8 && flat < hw + 1.0 && m.atk_cd <= 0.0 {
                m.atk_cd = 0.9;
                m.kuraoni.sonic_rest = super::kuraoni::SONIC_REST;
                acts.push(Act::Bite(victim, m.melee(), dir, m.id));
            }
            return (want, dir);
        }
        let want = if flat > 0.8 { steer(&self.srv.world, m, at, speed, difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
        if (at.y - m.pos.y).abs() < 1.8 && flat < hw + 1.0 && m.atk_cd <= 0.0 {
            m.atk_cd = 1.0;
            let dmg = m.melee() + m.hand.map_or(0.0, |st| oni::weapon_bonus(&st)) + if m.tsuki.cure > 0 { CURE_STRENGTH } else { 0.0 };
            acts.push(Act::Strike(victim, dmg, dir, m.id));
        }
        (want, dir)
    }

    /// Un tick d'exorcisme : un de plus par koshi de fer ou futon trouve (30 % chacun), une recherche sur cent.
    pub(super) fn tsuki_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if m.tsuki.weak > 0 {
            m.tsuki.weak -= 1;
        }
        if m.kind != mk::TSUKIMONO || m.tsuki.cure <= 0 || m.hp <= 0.0 {
            return;
        }
        let mut step = 1;
        if self.rng.d() < 0.01 {
            let c = cell(m.pos);
            let mut found = 0;
            'search: for x in c[0] - 4..c[0] + 4 {
                for y in c[1] - 4..c[1] + 4 {
                    for z in c[2] - 4..c[2] + 4 {
                        if found >= 14 {
                            break 'search;
                        }
                        if self.srv.world.get([x, y, z]).is_some_and(|(b, _)| b == IRON_BARS || is_bed(b)) {
                            if self.rng.d() < 0.3 {
                                step += 1;
                            }
                            found += 1;
                        }
                    }
                }
            }
        }
        m.tsuki.cure -= step;
        if m.tsuki.cure <= 0 {
            m.tsuki.cure = 0;
            m.dead = true;
            let gear: Vec<Stack> = (0..5).filter_map(|k| m.gear(k)).collect();
            acts.push(Act::Cured(m.pos, m.yaw, Box::new(m.folk.clone()), gear, m.tsuki.by));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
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
        y as f64
    }

    /// D10l : l'oni tue le villageois, qui devient tsukimono (en difficile) ; affaibli et nourri d'une kin-ringo,
    /// le tsukimono redevient villageois du meme metier.
    #[test]
    fn the_oni_possess_villagers_and_the_kin_ringo_frees_them() {
        assert!(mk::oni_kind(mk::TSUKIMONO) && mk::hostile(mk::TSUKIMONO) && crate::undead(mk::TSUKIMONO));
        assert_eq!((mk::max_hp(mk::TSUKIMONO), mk::melee(mk::TSUKIMONO)), (20.0, 3.0));
        let mut srv = Server::new(23, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        let y = ground(&mut srv);
        srv.time = 0.75;
        // Un villageois kannushi de niveau 3, un oni a quelques pas, aucun joueur en vue.
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(4.5, y, 4.5), 0.0, 20.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == v) {
            m.folk = crate::village::Folk::of(shared::trade::CLERIC, 9);
            (m.folk.level, m.folk.xp) = (3, 90);
        }
        let o = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(8.5, y, 4.5), 0.0, 20.0);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 22.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        let mut possessed = None;
        for _ in 0..1200 {
            if let Some(vm) = srv.mobs.iter_mut().find(|m| m.id == v) {
                vm.pos = Vec3::new(4.5, y, 4.5);
                vm.panic = 0.0;
            }
            srv.tick_mobs();
            if let Some(t) = srv.mobs.iter().find(|m| m.kind == mk::TSUKIMONO) {
                possessed = Some(t.id);
                break;
            }
        }
        let t = possessed.expect("le villageois possede");
        assert!(srv.mobs.iter().all(|m| m.kind != mk::VILLAGER) && srv.mobs.iter().any(|m| m.id == o));
        assert_eq!(srv.mobs.iter().find(|m| m.id == t).map(job), Some(3));
        srv.mobs.retain(|m| m.id == t);

        // Sans faiblesse, la kin-ringo n'y fait rien ; affaibli, l'exorcisme commence (3 600 a 6 000 ticks).
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::KIN_RINGO, 2));
        srv.clients.get_mut(&1).unwrap().sel = 0;
        assert!(!srv.tsuki_cure(1, t));
        srv.mob_effect(t, shared::effects::Effect::new(shared::effects::WEAKNESS, 0, 1800), 1.0);
        assert!(srv.tsuki_cure(1, t));
        let cure = srv.mobs[0].tsuki.cure;
        assert!((3600..=6000).contains(&cure) && srv.mobs[0].pet.kept, "{cure}");
        assert!(!srv.tsuki_cure(1, t), "une seule fois");
        // Pres des futons et des koshi de fer, il va plus vite.
        srv.mobs[0].tsuki.cure = 3;
        srv.mobs[0].pos = Vec3::new(4.5, y, 4.5);
        for _ in 0..3 {
            srv.tick_mobs();
        }
        let back: Vec<_> = srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER).collect();
        assert_eq!(back.len(), 1);
        assert_eq!((back[0].folk.prof, back[0].folk.level, back[0].folk.xp), (shared::trade::CLERIC, 3, 90), "le meme metier");
        // Le guerisseur : une grande faveur et une petite, 20 x 5 + 25 (ses prix baissent d'autant).
        let key = compagnons::owner_key(&srv.clients[&1].account);
        assert_eq!(back[0].folk.reputation_of(&key), 125);
        assert!(srv.mobs.iter().all(|m| m.kind != mk::TSUKIMONO));
    }

    /// En facile, l'oni tue le villageois sans le posseder.
    #[test]
    fn on_easy_the_villager_simply_dies() {
        let mut srv = Server::new(23, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::EASY;
        let y = ground(&mut srv);
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(4.5, y, 4.5), 1.0, 1.0);
        let o = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(5.5, y, 4.5), 0.0, 20.0);
        srv.oni_strike(v, 5.0, Vec3::X, o);
        assert!(srv.mobs.iter().all(|m| m.kind != mk::TSUKIMONO));
        assert!(srv.mobs.iter().any(|m| m.id == v && m.hp <= 0.0));
    }
}
