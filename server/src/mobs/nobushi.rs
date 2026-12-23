//! Les nobushi, bandits des montagnes (le pillard de Minecraft 26.3 : Pillager, RangedCrossbowAttackGoal,
//! PatrollingMonster, PatrolSpawner) :
//! - 24 PV, 0,35 de vitesse, 32 blocs de suivi ; ils s'en prennent a qui les frappe (et les leurs avec eux), au
//!   joueur en vue, aux villageois et au gyoshonin, au Nio en vue ;
//! - au dokyu : hors de portee (8 blocs) ou a peine en vue, ils approchent (a mi-pas une fois bande) ; a portee, ils
//!   bandent 25 ticks, attendent 20 a 39 ticks, puis tirent, la cible en vue, a 1,6 bloc par tick avec un jeu de
//!   14 - 4 x difficulte (CrossbowAttackMob.performCrossbowAttack) ;
//! - un sur seize (6 %), ne hors d'une bande, est chef : la hata des nobushi plantee dans le dos (la banniere
//!   sinistre sur la tete de Minecraft) ; tue, il la laisse toujours ;
//! - les bandes : toutes les 12 000 a 13 199 ticks, des le cinquieme jour, le jour, une fois sur cinq, pres d'un
//!   joueur au hasard (24 a 47 blocs sur chaque axe) loin d'un village : un chef et ses hommes (la difficulte locale
//!   arrondie au-dessus, plus un), chacun sur un sol ou la lumiere des blocs ne depasse pas 8 ;
//! - en marche (LongDistancePatrolGoal), le chef va vers un but tire a 500 blocs a la ronde, par pas de 10 blocs en
//!   biais, a 0,595 de son pas ; il donne chaque pas aux siens (a 16 blocs), qui suivent a 0,7 ; seul, un nobushi
//!   cesse de marcher ; en marche, il ne s'en va qu'a 128 blocs de tout joueur ;
//! - il laisse 0 a 2 fleches (plus 0 a 1 par niveau de Butin), son dokyu une fois sur douze (Mob.dropCustomDeathLoot).
use super::*;
use compagnons::Foe;

/// La portee de tir (attackRadius).
const RANGE: f64 = 8.0;
/// Sa portee de suivi.
const FOLLOW: f64 = 32.0;
/// Le temps de bander son dokyu (CrossbowItem.getChargeDuration).
const CHARGE: i32 = 25;
/// La vitesse du trait (CrossbowAttackMob : 1,6 bloc par tick).
const BOLT_SPEED: f64 = 32.0;
/// Un chef nait une fois sur seize hors des bandes (PatrollingMonster.finalizeSpawn : 6 %).
const CAPTAIN_CHANCE: f64 = 0.06;
/// Le but de marche, a 500 blocs a la ronde ; atteint a 10 blocs.
const PATROL_REACH: i32 = 500;
/// Les siens, a 16 blocs.
const BAND: f64 = 16.0;

/// L'etat montre : chef (le modele a hata), dokyu en train d'etre bande, dokyu bande.
pub(crate) const CAPTAIN: i16 = 1;
pub(crate) const CHARGING: i16 = 2;
pub(crate) const CHARGED: i16 = 4;

/// Le dokyu du nobushi (RangedCrossbowAttackGoal.CrossbowState).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) enum Bow {
    #[default]
    Empty,
    /// Bande depuis tant de ticks.
    Charging(i32),
    /// Bande : il attend encore tant de ticks.
    Charged(i32),
    Ready,
}

/// Ce que fait un nobushi.
#[derive(Clone, Copy, Default)]
pub(crate) struct Nobushi {
    pub(crate) foe: Option<Foe>,
    pub(crate) bow: Bow,
    /// Depuis combien de ticks il voit sa cible (negatif : depuis combien il ne la voit plus).
    pub(crate) seen: i32,
    pub(crate) captain: bool,
    /// En marche avec une bande.
    pub(crate) patrolling: bool,
    pub(crate) leader: bool,
    /// Le but de la marche : celui du chef, ou le pas que le chef a donne.
    pub(crate) goal: Option<Vec3>,
    /// Le pas en cours (10 blocs).
    step: Option<Vec3>,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Nobushi: goal, step);

pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    let bow = match m.nob.bow {
        Bow::Empty => 0,
        Bow::Charging(_) => CHARGING,
        Bow::Charged(_) | Bow::Ready => CHARGED,
    };
    (m.kind == mk::NOBUSHI).then(|| if m.nob.captain { CAPTAIN } else { 0 } | bow)
}

/// Un nobushi qui nait : son dokyu, et une chance sur seize d'etre chef (hors des bandes, qui choisissent le leur).
pub(crate) fn arm(m: &mut Mob, rng: &mut Rng) {
    m.hand = Some(Stack::new(items::DOKYU, 1));
    m.nob.captain = rng.d() < CAPTAIN_CHANCE;
}

/// Ce qu'il laisse : 0 a 2 fleches (plus 0 a Butin), et la hata s'il etait chef.
pub(crate) fn loot(m: &Mob, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let mut out = Vec::new();
    let n = rng.range(0, 3) + rng.range(0, looting + 1);
    if n > 0 {
        out.push(Stack::new(items::ARROW, n as u8));
    }
    if m.nob.captain {
        out.push(shared::nobori::omen_stack());
    }
    out
}

/// Le pas suivant d'une marche vers `goal` (LongDistancePatrolGoal.tick) : un point a cote du but (l'ecart au but
/// tourne d'un quart de tour, aux quatre dixiemes), et 10 blocs dans sa direction.
pub(crate) fn next_step(pos: Vec3, goal: Vec3) -> Vec3 {
    let off = Vec3::new(pos.x - goal.x, 0.0, pos.z - goal.z);
    // Vec3.yRot(90) : (x, z) devient (z, -x).
    let side = goal + Vec3::new(off.z, 0.0, -off.x) * 0.4;
    let dir = Vec3::new(side.x - pos.x, 0.0, side.z - pos.z).normalize_or_zero();
    pos + dir * 10.0
}

impl Server {
    /// La surface en (x, z) : la case libre au-dessus du plus haut bloc plein.
    fn surface(&self, x: f64, z: f64, or: f64) -> f64 {
        self.top_solid_any(x.floor() as i32, z.floor() as i32).map_or(or, |y| (y + 1) as f64)
    }

    /// Un but de marche, a 500 blocs a la ronde (PatrollingMonster.findPatrolTarget).
    fn patrol_goal(&mut self, from: Vec3) -> Vec3 {
        patrol_goal(&mut self.rng, from)
    }

    /// Un assaillant frappe (nobushi, sanzoku, onmyoji, shikigami) se retourne contre qui l'a frappe, et ceux de son
    /// espece a portee qui n'ont pas de cible avec lui (HurtByTargetGoal, setAlertOthers) ; un coup d'un des leurs ne
    /// compte pas.
    pub(crate) fn nobushi_struck(&mut self, mob: u32, foe: Foe) {
        if let Foe::Mob(by) = foe {
            if self.mobs.iter().any(|o| o.id == by && mk::raider(o.kind)) {
                return;
            }
        }
        let Some((at, kind)) = self.mobs.iter().find(|m| m.id == mob && mk::raider_friend(m.kind)).map(|m| (m.pos, m.kind)) else { return };
        // Les siens : ceux de son espece, a sa portee de suivi.
        let reach = mk::follow_range(kind);
        for o in self.mobs.iter_mut().filter(|o| o.kind == kind && o.hp > 0.0) {
            let d = o.pos - at;
            if o.id == mob || (o.nob.foe.is_none() && d.x.abs() <= reach && d.z.abs() <= reach && d.y.abs() <= 10.0) {
                o.nob.foe = Some(foe);
                o.nob.seen = 0;
            }
        }
    }

    /// PatrolSpawner : le compte a rebours, puis l'essai.
    pub(crate) fn patrol_spawner(&mut self) {
        if self.dim != shared::terre::JAPON || !self.spawning || self.rules.difficulty == shared::rules::PEACEFUL || !self.game.on(shared::gamerules::SPAWN_PATROLS) {
            return;
        }
        self.patrol_next -= 1;
        if self.patrol_next > 0 {
            return;
        }
        // Le jeu du delai (0 a 1 199 ticks) se tire du monde et de l'heure, sans toucher au hasard des creatures.
        let jitter = (self.world.seed as u64 ^ self.tick.wrapping_mul(0x9E37_79B9_7F4A_7C15)).wrapping_mul(0xBF58_476D_1CE4_E5B9) >> 33;
        self.patrol_next += 12_000 + (jitter % 1200) as i32;
        if self.day < 5 || self.sky_darken() >= 4 || self.rng.range(0, 5) != 0 {
            return;
        }
        let players: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == shared::terre::JAPON && c.mode != shared::rules::SPECTATOR).map(|c| Vec3::from(c.pos)).collect();
        if players.is_empty() {
            return;
        }
        let p = players[self.rng.range(0, players.len() as i32) as usize];
        self.spawn_patrol(p);
    }

    /// Une bande pres de `p` (PatrolSpawner.tick, apres le tirage) : renvoie combien ont ete tentes.
    pub(crate) fn spawn_patrol(&mut self, p: Vec3) -> usize {
        // Loin d'un village : ni bonsho a 48 blocs, ni villageois a 32.
        if self.nearest_bell(p, 48.0).is_some() || self.mobs.iter().any(|m| m.kind == mk::VILLAGER && m.pos.distance(p) < 32.0) {
            return 0;
        }
        let side = |srv: &mut Server| (24 + srv.rng.range(0, 24)) * if srv.rng.range(0, 2) == 0 { -1 } else { 1 };
        let (dx, dz) = (side(self), side(self));
        let (mut x, mut z) = (p.x.floor() as i32 + dx, p.z.floor() as i32 + dz);
        let loaded = |srv: &Server, x: i32, z: i32| [(-10, -10), (10, -10), (-10, 10), (10, 10)].iter().all(|(a, b)| srv.world.chunks.contains_key(&((x + a) >> 4, (z + b) >> 4)));
        if !loaded(self, x, z) {
            return 0;
        }
        let size = self.local_difficulty_at(p).ceil() as usize + 1;
        let mut count = 0;
        let mut band: Vec<u32> = Vec::new();
        for i in 0..size {
            count += 1;
            let placed = self.patrol_member(x, z, i == 0);
            match placed {
                Some(id) => band.push(id),
                None if i == 0 => break,
                None => {}
            }
            x += self.rng.range(0, 5) - self.rng.range(0, 5);
            z += self.rng.range(0, 5) - self.rng.range(0, 5);
        }
        count
    }

    /// Un nobushi de la bande, en (x, z) a la surface, si le sol s'y prete et que la lumiere des blocs ne passe pas 8.
    fn patrol_member(&mut self, x: i32, z: i32, leader: bool) -> Option<u32> {
        let top = self.top_solid_any(x, z)?;
        let (b, meta) = self.world.get([x, top, z])?;
        if !blocks::solid(b, meta) || blocks::foliage(b) {
            return None;
        }
        let free = (1..3).all(|k| self.world.get([x, top + k, z]).is_some_and(|(b, m)| !blocks::solid(b, m) && b != WATER && b != LAVA));
        if !free || self.block_lit([x, top + 1, z], 9) {
            return None;
        }
        let at = Vec3::new(x as f64 + 0.5, (top + 1) as f64, z as f64 + 0.5);
        let id = self.next_drop;
        self.spawn_mob(mk::NOBUSHI, at, 0.0, mk::max_hp(mk::NOBUSHI));
        let goal = leader.then(|| self.patrol_goal(at));
        let m = self.mobs.iter_mut().find(|m| m.id == id)?;
        m.nob.captain = leader;
        m.nob.leader = leader;
        m.nob.patrolling = true;
        m.nob.goal = goal;
        Some(id)
    }

    /// Une bande de nobushi, pour la photo : le chef et trois hommes, figes face a la camera.
    pub(crate) fn demo_nobushi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        for (i, (dx, dz)) in [(0.0, 5.0), (-1.7, 6.0), (1.7, 6.0), (3.6, 6.4)].into_iter().enumerate() {
            let at = Vec3::new(o[0] as f64 + 0.5 + dx, o[1] as f64, o[2] as f64 + dz);
            let id = self.next_drop;
            self.spawn_mob(mk::NOBUSHI, at, 0.0, mk::max_hp(mk::NOBUSHI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.nob.captain = i == 0 || i == 3;
                m.pet.kept = true;
                (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
                m.yaw = if i == 3 { 0.0 } else { std::f64::consts::PI };
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    fn patrol_goal(&mut self, from: Vec3) -> Vec3 {
        patrol_goal(&mut self.rng, from)
    }

    /// Le dokyu d'une creature (CrossbowAttack, RangedCrossbowAttackGoal) : il bande quand la cible est a portee, attend
    /// 20 a 39 ticks, puis tire la cible en vue.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn dokyu_tick(&mut self, m: &mut Mob, goal: Vec3, h: f64, flat: Vec3, sees: bool, far: bool, acts: &mut Vec<Act>) {
        m.nob.bow = match m.nob.bow {
            Bow::Empty if !far => {
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::DOKYU, pitch: 0 }));
                Bow::Charging(0)
            }
            Bow::Empty => Bow::Empty,
            // Charge rapide : 5 ticks de moins par niveau (CrossbowItem.getChargeDuration).
            Bow::Charging(t) if t + 1 >= CHARGE - 5 * m.hand.map_or(0, |st| st.ench.level(shared::ench::QUICK_CHARGE)) as i32 => {
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::DOKYU, pitch: 1 }));
                Bow::Charged(20 + self.rng.range(0, 20))
            }
            Bow::Charging(t) => Bow::Charging(t + 1),
            Bow::Charged(d) if d <= 1 => Bow::Ready,
            Bow::Charged(d) => Bow::Charged(d - 1),
            Bow::Ready if sees => {
                // Vise le tiers de sa hauteur, releve de 0,2 par bloc.
                let from = m.pos + Vec3::Y * 1.5;
                let mut aim = goal + Vec3::Y * h / 3.0 - from;
                aim.y += flat.length() * 0.2;
                let difficulty = self.srv.rules.difficulty;
                let spread = 0.0172275 * (14.0 - difficulty as f64 * 4.0).max(0.0);
                let noise = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * spread;
                acts.push(Act::Bolt(from, (aim.normalize_or_zero() + noise).normalize_or_zero() * BOLT_SPEED, m.id));
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::DOKYU, pitch: 2 }));
                Bow::Empty
            }
            Bow::Ready => Bow::Ready,
        };
    }

    /// Le nobushi : choisir sa cible, bander et tirer ; sinon marcher avec sa bande.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn nobushi_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        // Il ne fuit pas ; le joueur qui l'a frappe (designe ailleurs) devient sa cible.
        m.panic = 0.0;
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
        }
        let s = shown_state(m).unwrap_or(0);
        if s != m.nob.shown {
            m.nob.shown = s;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: s, metier: 0 }));
        }
        let eye = m.pos + Vec3::Y * 1.62;
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h)),
        };
        if m.nob.foe.is_some_and(|f| at(f).is_none_or(|(p, _)| p.distance(m.pos) > FOLLOW)) {
            m.nob.foe = None;
        }
        // Une cible, une fois sur dix : le joueur en vue, sinon un villageois ou le gyoshonin, sinon le Nio en vue.
        if m.nob.foe.is_none() && self.rng.range(0, 10) == 0 {
            let sees = |p: Vec3, h: f64| shared::path::sees(&self.srv.world, eye, p + Vec3::Y * h * 0.85);
            let near = |a: &Vec3, b: &Vec3| a.distance(m.pos).total_cmp(&b.distance(m.pos));
            let player = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) <= FOLLOW && sees(p.1, 1.8)).min_by(|a, b| near(&a.1, &b.1)).map(|p| Foe::Player(p.0));
            let mob = |kinds: &[shared::mobs::Espece], sight: bool| scene.bodies.iter().filter(|b| kinds.contains(&b.kind) && b.pos.distance(m.pos) <= FOLLOW && (!sight || sees(b.pos, b.h))).min_by(|a, b| near(&a.pos, &b.pos)).map(|b| Foe::Mob(b.id));
            // Le hors-la-loi fantome n'en veut qu'aux joueurs.
            let seul = m.de_pays();
            m.nob.foe = if seul { player } else { player.or_else(|| mob(&[mk::VILLAGER, mk::GYOSHONIN], false)).or_else(|| mob(&[mk::NIO], true)) };
            m.nob.seen = 0;
        }
        if let Some(foe) = m.nob.foe {
            let (goal, h) = at(foe)?;
            let sees = shared::path::sees(&self.srv.world, eye, goal + Vec3::Y * h * 0.85);
            if sees != (m.nob.seen > 0) {
                m.nob.seen = 0;
            }
            m.nob.seen += if sees { 1 } else { -1 };
            let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
            let dir = flat.normalize_or_zero();
            // Trop loin, ou a peine en vue, et sans attendre de tirer : il approche (a mi-pas s'il a commence a bander).
            let waiting = matches!(m.nob.bow, Bow::Charged(_));
            let far = (m.pos.distance_squared(goal) > RANGE * RANGE || m.nob.seen < 5) && !waiting;
            // Le hors-la-loi fantome recule quand on l'approche, tant qu'il y a un sol derriere lui.
            let recule = m.de_pays() && sees && flat.length() < 5.0 && {
                let derriere = cell(m.pos - dir * 0.9 - Vec3::Y * 0.5);
                self.srv.world.get(derriere).is_some_and(|(b, bm)| blocks::solid(b, bm)) && self.srv.world.get([derriere[0], derriere[1] + 1, derriere[2]]).is_some_and(|(b, bm)| !blocks::solid(b, bm))
            };
            let want = if recule {
                -dir * speed * mk::pace(0.9)
            } else if far {
                let k = if m.nob.bow == Bow::Empty { 1.0 } else { 0.5 };
                steer(&self.srv.world, m, goal, speed * mk::pace(k), self.srv.rules.difficulty, &mut self.rng, paths)
            } else {
                Vec3::ZERO
            };
            self.dokyu_tick(m, goal, h, flat, sees, far, acts);
            return Some((want, Some(dir)));
        }
        // Sans cible, il ne bande plus ; un dokyu deja bande le reste.
        if matches!(m.nob.bow, Bow::Charging(_)) {
            m.nob.bow = Bow::Empty;
        }
        m.nob.seen = 0;
        if m.raid.is_some() {
            return self.raid_walk(m, speed, paths);
        }
        self.patrol_step(m, scene, speed, paths)
    }

    /// La marche d'une bande (LongDistancePatrolGoal) : le chef tire son but et ses pas ; les siens prennent ses pas.
    fn patrol_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if !m.nob.patrolling {
            return None;
        }
        let mates: Vec<u32> = scene.bodies.iter().filter(|b| b.id != m.id && mk::raider(b.kind) && b.pos.distance(m.pos) <= BAND).map(|b| b.id).collect();
        // Un homme sans chef prend le pas que son chef lui a donne.
        if !m.nob.leader {
            if let Some((_, step)) = self.srv.patrol_marks.iter().filter(|(id, _)| mates.contains(id)).map(|(_, v)| *v).find(|v| v.0.distance(m.pos) <= BAND) {
                m.nob.goal = Some(step);
            }
        }
        let goal = m.nob.goal?;
        // Le pas en cours, tant qu'il n'est pas atteint.
        let done = m.nob.step.is_none_or(|s| Vec3::new(s.x - m.pos.x, 0.0, s.z - m.pos.z).length() < 1.5 || m.stuck > 2.0);
        if done {
            if mates.is_empty() {
                // Seul : il cesse de marcher.
                m.nob.patrolling = false;
                m.nob.step = None;
                let id = m.id;
                self.plus(move |s| {
                    s.patrol_marks.remove(&id);
                });
                return None;
            }
            if m.nob.leader && Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z).length() < 10.0 {
                m.nob.goal = Some(self.patrol_goal(m.pos));
                m.nob.step = None;
                return Some((Vec3::ZERO, None));
            }
            let next = next_step(m.pos, goal);
            let step = Vec3::new(next.x, self.surface(next.x, next.z, m.pos.y), next.z);
            m.nob.step = Some(step);
            m.stuck = 0.0;
            if m.nob.leader {
                let (id, at) = (m.id, m.pos);
                self.plus(move |s| {
                    s.patrol_marks.insert(id, (at, step));
                });
            }
        }
        let step = m.nob.step?;
        let k = if m.nob.leader { 0.595 } else { 0.7 };
        let want = steer(&self.srv.world, m, step, speed * mk::pace(k), self.srv.rules.difficulty, &mut self.rng, paths);
        Some((want, Some(Vec3::new(step.x - m.pos.x, 0.0, step.z - m.pos.z).normalize_or_zero())))
    }
}

fn patrol_goal(rng: &mut shared::util::Rng, from: Vec3) -> Vec3 {
    let dx = -PATROL_REACH + rng.range(0, 2 * PATROL_REACH);
    let dz = -PATROL_REACH + rng.range(0, 2 * PATROL_REACH);
    Vec3::new(from.x + dx as f64, from.y, from.z + dz as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -60..=60 {
            for dx in -60..=60 {
                for dy in -2..=40 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// D11h : le nobushi bande, attend, tire sur le joueur ; ses traits blessent aussi les villageois.
    #[test]
    fn the_nobushi_charges_waits_and_shoots() {
        let mut srv = Server::new(17, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 14.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::NOBUSHI, Vec3::new(8.5, y, 8.5), 0.0, 24.0);
        assert_eq!(mk::max_hp(mk::NOBUSHI), 24.0);
        let nob = |srv: &Server| srv.mobs.iter().find(|m| m.id == id).unwrap().nob;
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hand.map(|s| s.id), Some(items::DOKYU));
        // Il trouve sa cible, bande 25 ticks, attend de 20 a 39 ticks, puis tire.
        let mut seen = Vec::new();
        let mut shot = None;
        for t in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
            let b = nob(&srv).bow;
            if seen.last() != Some(&std::mem::discriminant(&b)) {
                seen.push(std::mem::discriminant(&b));
            }
            if srv.projs.iter().any(|p| p.kind == 0 && p.by == Some(id)) {
                shot = Some(t);
                break;
            }
        }
        let t = shot.expect("il tire");
        assert!(t >= 25 + 20, "{t}");
        assert!(seen.len() >= 4, "vide, bande, en attente, pret");
        let p = srv.projs.iter().find(|p| p.by == Some(id)).unwrap();
        assert!((p.vel.length() - BOLT_SPEED).abs() < 1.0);
        // Le trait touche le joueur.
        let hp = srv.clients[&1].hp;
        for _ in 0..40 {
            srv.tick_projs();
        }
        assert!(srv.clients[&1].hp < hp, "le joueur est touche");
        // Un chef : la hata tombe toujours.
        let mut rng = Rng::new(3);
        let mut m = srv.mobs.iter().find(|m| m.id == id).map(|m| m.nob).unwrap();
        m.captain = true;
        let mob = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        mob.nob = m;
        let drops = loot(mob, 0, &mut rng);
        assert!(drops.iter().any(shared::nobori::is_omen));
        assert!(drops.iter().all(|s| s.id != items::ARROW || s.n <= 2));
    }

    /// D11h : une bande nait loin des villages, le jour, et marche derriere son chef.
    #[test]
    fn a_band_spawns_and_marches_behind_its_captain() {
        let mut srv = Server::new(23, None);
        srv.rules.difficulty = shared::rules::HARD;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, y, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        // Avant le cinquieme jour, ou la nuit, rien.
        srv.time = 0.25;
        srv.day = 2;
        srv.patrol_next = 1;
        srv.patrol_spawner();
        assert!(srv.mobs.iter().all(|m| m.kind != mk::NOBUSHI));
        assert!(srv.patrol_next >= 12_000 && srv.patrol_next < 13_200);
        // Le cinquieme jour : une bande, de la taille de la difficulte locale.
        srv.day = 6;
        let mut n = 0;
        for _ in 0..40 {
            n = srv.spawn_patrol(Vec3::new(0.5, y, 0.5));
            if srv.mobs.iter().any(|m| m.kind == mk::NOBUSHI) {
                break;
            }
        }
        let band: Vec<&Mob> = srv.mobs.iter().filter(|m| m.kind == mk::NOBUSHI).collect();
        assert!(!band.is_empty(), "{n}");
        assert_eq!(n, srv.local_difficulty_at(Vec3::new(0.5, y, 0.5)).ceil() as usize + 1);
        assert_eq!(band.iter().filter(|m| m.nob.leader && m.nob.captain).count(), 1);
        assert!(band.iter().all(|m| m.nob.patrolling));
        for m in &band {
            let d = m.pos - Vec3::new(0.5, y, 0.5);
            assert!(d.x.abs() >= 16.0 && d.z.abs() >= 16.0, "{d}");
        }
        let leader = band.iter().find(|m| m.nob.leader).unwrap().id;
        let goal = band.iter().find(|m| m.nob.leader).unwrap().nob.goal.unwrap();
        // Le pas : 10 blocs, en biais vers le but.
        let from = Vec3::new(0.0, 0.0, 0.0);
        let s = next_step(from, Vec3::new(100.0, 0.0, 0.0));
        assert!((s.length() - 10.0).abs() < 1e-6 && s.x > 0.0 && s.z.abs() > 0.5);
        // Le chef marche ; les siens le suivent.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        let start = srv.mobs.iter().find(|m| m.id == leader).unwrap().pos;
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let now = srv.mobs.iter().find(|m| m.id == leader).unwrap().pos;
        assert!(Vec3::new(now.x - start.x, 0.0, now.z - start.z).length() > 4.0, "{start} {now}");
        assert!(goal.distance(now) < goal.distance(start) + 2.0);
        // Un nobushi seul cesse de marcher.
        srv.mobs.retain(|m| m.kind != mk::NOBUSHI || m.id == leader);
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.id == leader).is_some_and(|m| !m.nob.patrolling));
    }
}
