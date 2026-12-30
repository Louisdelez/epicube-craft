//! Le yagi, la chevre (Goat de Minecraft 26.3 : GoatAi, PrepareRamNearestTarget, RamTarget, LongJumpToRandomPos) :
//! - 10 PV, des Alpes ; le riz (le ble) l'attire (a 1,25 de son pas) et le fait s'accoupler ; deux sur cent
//!   naissent criards ;
//! - il charge : quand son repos est fini (600 a 6 000 ticks, 100 a 300 pour un criard), il choisit la plus proche
//!   des creatures qu'il voit (pas un yagi, pas un joueur en creatif ou spectateur), se place a 4 a 7 blocs d'elle
//!   (a 1,25 de son pas), baisse la tete 20 ticks, puis fonce a 3 fois son pas vers ou elle se tenait ; ce qu'il
//!   touche prend 2 points (1 d'un petit) et vole loin (2,5 de recul, 1 pour un petit) ;
//! - s'il fonce dans la pierre, un tronc ou un minerai de fer, de charbon ou d'akagane, il y laisse une corne, qui
//!   devient un horagai (l'un des quatre airs du yagi, des quatre du criard) ;
//! - il saute loin : tous les 600 a 1 200 ticks, d'un bond vers un point a 5 blocs alentour et 5 de haut ou de
//!   bas, qu'il atteint sans rien heurter ;
//! - il se trait au seau (le cerf aussi) : un seau de lait ;
//! - mort, il ne laisse rien ; 1 a 3 points d'experience.
use super::*;
use shared::mobs::yagi as st;

/// Les bruits du yagi (`sound::YAGI`) : il baisse la tete, il frappe, une corne se brise, il saute, on le trait.
pub const S_PREPARE: u8 = 0;
pub const S_RAM: u8 = 1;
pub const S_HORN: u8 = 2;
pub const S_JUMP: u8 = 3;
pub const S_MILK: u8 = 4;
/// La charge : de 4 a 7 blocs, 20 ticks tete baissee, 3 fois son pas, 200 ticks au plus.
const RAM_MIN: f64 = 4.0;
const RAM_MAX: f64 = 7.0;
const RAM_PREPARE: i32 = 20;
const RAM_SPEED: f64 = 3.0 * 3.0;
const RAM_LIMIT: i32 = 200;
/// Le grand saut : 5 blocs alentour, 5 de haut ou de bas ; 13 blocs par seconde d'elan au plus.
const JUMP_REACH: i32 = 5;
const JUMP_MAX_SPEED: f64 = 13.0;

/// Ou en est la charge.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ram {
    /// Il se place, puis baisse la tete (`t` ticks) : (cible, ticks).
    Prepare(Cible, i32),
    /// Il fonce vers ce point : (cible, point vise, direction, ticks).
    Charge(Cible, Vec3, Vec3, i32),
}
crate::coutures::suit!(Yagi: ram, leap);
impl crate::coutures::Suit for Ram {
    fn suit(&mut self, c: &crate::coutures::Couture) {
        if let Ram::Charge(_, point, dir, _) = self {
            point.suit(c);
            dir.suit(c);
        }
    }
}

/// Ce qu'il charge : un joueur, une creature.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cible {
    Player(u32),
    Mob(u32),
}

/// Ce qui fait d'un yagi une chevre.
#[derive(Clone, Debug, Default)]
pub(crate) struct Yagi {
    /// Ticks avant de pouvoir charger, et avant le prochain grand saut.
    pub(crate) ram_cd: i32,
    pub(crate) jump_cd: i32,
    ram: Option<Ram>,
    /// L'elan du grand saut en cours.
    leap: Option<Vec3>,
    /// L'etat montre aux joueurs.
    pub(crate) shown: i16,
}

impl Yagi {
    /// Un yagi neuf, et ses repos avant la premiere charge et le premier saut (GoatAi.initMemories).
    pub(crate) fn new(ram_cd: i32, jump_cd: i32) -> Self {
        Yagi { ram_cd, jump_cd, ..Default::default() }
    }
}

/// La robe d'un yagi qui nait : ses deux cornes, et deux fois sur cent le cri.
pub(super) fn birth_state(rng: &mut Rng) -> u8 {
    let scream = if rng.d() < 0.02 { st::SCREAMING } else { 0 };
    (scream | st::LEFT_HORN | st::RIGHT_HORN) as u8
}

/// Le repos entre deux charges (TIME_BETWEEN_RAMS, TIME_BETWEEN_RAMS_SCREAMER).
pub(super) fn ram_rest(m: &Mob, rng: &mut Rng) -> i32 {
    if screaming(m) {
        rng.range(100, 301)
    } else {
        rng.range(600, 6001)
    }
}

/// La distance a plat.
fn flat(v: Vec3) -> f64 {
    Vec3::new(v.x, 0.0, v.z).length()
}

fn screaming(m: &Mob) -> bool {
    m.pet.variant as i16 & st::SCREAMING != 0
}

/// Ce qui brise une corne (`snaps_goat_horn`) : la pierre, les troncs, les minerais de fer, de charbon, d'akagane.
fn snaps_horn(b: B) -> bool {
    matches!(b, STONE | IRON_ORE | COAL_ORE | COPPER_ORE) || shared::woods::is_log(b)
}

/// Ce que les joueurs voient d'un yagi : ses cornes, son cri, sa tete baissee.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::YAGI).then(|| (m.pet.variant as i16 & 7) | if m.yagi.ram.is_some_and(|r| matches!(r, Ram::Prepare(_, t) if t > 0) || matches!(r, Ram::Charge(..))) { st::RAM } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.yagi.shown).then(|| {
        m.yagi.shown = s;
        s
    })
}

impl Server {
    /// Ou se tient ce que charge le yagi, s'il est encore la et chargeable.
    fn ram_target(&self, c: Cible, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], scene: &compagnons::Scene) -> Option<(Vec3, f64)> {
        match c {
            Cible::Player(p) => players.iter().find(|q| q.0 == p && !q.3).map(|q| (q.1, 0.3)),
            Cible::Mob(id) => scene.body(id).map(|b| (b.pos, b.hw)),
        }
    }

    /// Le coup de tete d'un yagi sur une creature : ses points, son recul ; un animal s'enfuit.
    pub(super) fn mob_rammed(&mut self, victim: u32, dmg: f64, knock: Vec3, by: u32) {
        let from = self.mobs.iter().find(|m| m.id == by).map(|m| m.pos);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0) else { return };
        if m.hurt_cd > 0.0 {
            return;
        }
        let d = super::taken(m, items::mitigate(dmg, m.armor_pts(), m.attrs.value(shared::zokusei::ARMOR_TOUGHNESS, 0.0)));
        m.hp -= d;
        m.hurt_cd = 0.5;
        m.vel += knock;
        if let Some(from) = from.filter(|_| !mk::hostile(m.kind)) {
            m.panic = 4.0;
            m.flee_from = from;
        }
        let at = cell(m.pos);
        self.broadcast(ServerMsg::MobHurt { id: victim }, None);
        self.sound(at, shared::proto::sound::YAGI, S_RAM);
    }

    /// Le seau sur un cerf ou un yagi adulte : il se remplit de lait (Cow.mobInteract, Goat.mobInteract). En creatif,
    /// le seau reste et le lait vient en plus, si l'on n'en a pas deja.
    pub(crate) fn milk_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && (m.skin == 0 || !shared::betes::toutes().any(|e| e == m.skin) || shared::ferme::traite(m.skin)) && matches!(m.kind, mk::COW | mk::YAGI | mk::KOKE_SHIKA) && m.age >= 0.0 && m.hp > 0.0) else { return false };
        let at = cell(m.pos);
        let pos = m.pos;
        let kind = m.kind;
        // Le lait d'une bete de pays garde l'etage ou on l'a trait (le lait d'alpage, B4 du plan de la Suisse).
        let lait = shared::ferme::lait(m.skin, at[1] - self.world.graine().sea());
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == items::BUCKET) else { return false };
        if c.dead || c.eye().distance(pos) > 6.0 {
            return false;
        }
        let milk = Stack::new(lait, 1);
        let creatif = c.mode == shared::rules::CREATIVE;
        // Le vrai pis : le seau ne se remplit que de ce qu'il contient (voir `etable`).
        if !creatif && self.traire(id, mob_id) == Some(false) {
            return true;
        }
        let Some(c) = self.clients.get_mut(&id) else { return false };
        if creatif {
            if !c.inv.iter().flatten().any(|s| s.id == lait) {
                let _ = items::add_to(&mut c.inv, milk);
            }
        } else if st.n == 1 {
            c.inv[c.sel] = Some(milk);
        } else {
            c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
            if let Some(rest) = items::add_to(&mut c.inv, milk) {
                self.give(id, rest);
            }
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv_dirty = true;
        }
        // Le cerf sika et le koke-shika ont leur traite ; le yagi la sienne.
        match kind {
            mk::COW => self.sound(at, shared::proto::sound::BETE, shared::proto::sound::BETE_TRAITE_CERF),
            mk::KOKE_SHIKA => self.sound(at, shared::proto::sound::BETE, shared::proto::sound::BETE_TRAITE_KOKE),
            _ => self.sound(at, shared::proto::sound::YAGI, S_MILK),
        }
        true
    }

    /// Le horagai sonne (InstrumentItem.use) : son air, entendu a 256 blocs ; puis il se tait sept secondes.
    pub(crate) fn horn_use(&mut self, id: u32) -> bool {
        let now = Instant::now();
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == items::HORAGAI) else { return false };
        if now < c.next_horn {
            return true;
        }
        c.next_horn = now + Duration::from_secs_f64(items::HORAGAI_REST);
        let at = c.pos;
        let tune = (st.art as u8).min(7);
        self.sound([at[0].floor() as i32, at[1].floor() as i32 + 1, at[2].floor() as i32], shared::proto::sound::HORN, tune);
        true
    }
}

impl Server {
    /// Vitrine (`EPICUBE_DEMO=yagi`) : un plateau de pierre devant le joueur, trois yagi (deux cornes, une seule,
    /// un petit), qui ne chargent pas encore.
    pub(crate) fn demo_yagi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if (x + z) % 5 == 0 => SNOW,
                        _ => STONE,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (k, x, age, horns) in [(0, -2.5, 0.0, st::LEFT_HORN | st::RIGHT_HORN), (1, 0.5, 0.0, st::RIGHT_HORN), (2, 3.0, -mk::BABY_TIME, st::LEFT_HORN | st::RIGHT_HORN)] {
            self.spawn_mob(mk::YAGI, Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + 5.5 + k as f64 * 0.3), age, 10.0);
            if let Some(m) = self.mobs.last_mut() {
                m.pet.variant = horns as u8;
                m.yaw = std::f64::consts::PI * 0.8;
                m.yagi.ram_cd = 100_000;
                m.yagi.jump_cd = 100_000;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de yagi, avant la vie animale commune : la charge, le grand saut. Renvoie sa vitesse voulue et son
    /// regard quand l'un l'emporte.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn yagi_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        // En l'air, le grand saut l'emporte.
        if let Some(v) = m.yagi.leap {
            if m.on_ground && m.vel.y <= 0.0 {
                m.yagi.leap = None;
            } else {
                return Some((v, Some(v.normalize_or_zero())));
            }
        }
        m.yagi.ram_cd -= 1;
        m.yagi.jump_cd -= 1;
        if busy {
            m.yagi.ram = None;
            return None;
        }
        if let Some(w) = self.ram_step(m, scene, players, speed, paths, acts) {
            return Some(w);
        }
        if m.yagi.jump_cd <= 0 && m.on_ground && m.panic <= 0.0 {
            m.yagi.jump_cd = self.rng.range(600, 1201);
            if let Some(v) = self.long_jump(m) {
                m.vel = v;
                let flat = Vec3::new(v.x, 0.0, v.z);
                m.yagi.leap = Some(flat);
                self.sound(cell(m.pos), shared::proto::sound::YAGI, S_JUMP);
                return Some((flat, Some(flat.normalize_or_zero())));
            }
        }
        None
    }

    /// La charge (PrepareRamNearestTarget, RamTarget).
    fn ram_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        if m.yagi.ram.is_none() {
            if m.yagi.ram_cd > 0 || m.panic > 0.0 || m.love > 0.0 {
                return None;
            }
            let eye = m.pos + Vec3::Y * 1.1;
            let seen = |p: Vec3, h: f64| shared::path::sees(&self.srv.world, eye, p + Vec3::Y * h * 0.8);
            let mut best: Option<(Cible, f64)> = None;
            for p in players.iter().filter(|p| !p.3) {
                let d = p.1.distance(m.pos);
                if d < 16.0 && best.is_none_or(|b| d < b.1) && seen(p.1, 1.8) {
                    best = Some((Cible::Player(p.0), d));
                }
            }
            for b in scene.bodies.iter().filter(|b| b.id != m.id && b.kind != mk::YAGI && !mk::vehicle(b.kind)) {
                let d = b.pos.distance(m.pos);
                if d < 16.0 && best.is_none_or(|x| d < x.1) && seen(b.pos, b.h) {
                    best = Some((Cible::Mob(b.id), d));
                }
            }
            let (c, _) = best?;
            m.yagi.ram = Some(Ram::Prepare(c, 0));
        }
        let ram = m.yagi.ram?;
        match ram {
            Ram::Prepare(c, t) => {
                let Some((at, _)) = self.ram_target(c, players, scene) else {
                    m.yagi.ram = None;
                    return None;
                };
                let to = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
                let d = to.length();
                let dir = to.normalize_or_zero();
                if t == 0 && !(RAM_MIN..=RAM_MAX).contains(&d) {
                    // Se placer a 4 a 7 blocs, dans l'axe.
                    if d > 16.0 {
                        m.yagi.ram = None;
                        return None;
                    }
                    let spot = at - dir * ((RAM_MIN + RAM_MAX) * 0.5);
                    let want = steer(&self.srv.world, m, Vec3::new(spot.x, m.pos.y, spot.z), speed * mk::pace(1.25), self.srv.rules.difficulty, &mut self.rng, paths);
                    return Some((want, Some(dir)));
                }
                if t == 0 {
                    self.sound(cell(m.pos), shared::proto::sound::YAGI, S_PREPARE);
                }
                if t + 1 >= RAM_PREPARE {
                    m.yagi.ram = Some(Ram::Charge(c, Vec3::new(at.x, m.pos.y, at.z), dir, 0));
                } else {
                    m.yagi.ram = Some(Ram::Prepare(c, t + 1));
                }
                Some((Vec3::ZERO, Some(dir)))
            }
            Ram::Charge(c, goal, dir, t) => {
                let hw = m.dims().0;
                let baby = m.age < 0.0;
                // Ce qu'il touche, la cible ou une autre creature.
                let hit_player = players.iter().find(|p| !p.3 && flat(p.1 - m.pos) < hw + 0.6 && (p.1.y - m.pos.y).abs() < 1.6).map(|p| p.0);
                let hit_mob = scene.bodies.iter().find(|b| b.id != m.id && b.kind != mk::YAGI && !mk::vehicle(b.kind) && flat(b.pos - m.pos) < hw + b.hw + 0.3 && (b.pos.y - m.pos.y).abs() < 1.3).map(|b| b.id);
                let (dmg, push) = if baby { (1.0, 1.0) } else { (mk::melee(mk::YAGI), 2.5) };
                // Le recul : la force du coup (ici l'elan du yagi lance) en blocs par tick, 0,4 vers le haut.
                let knock = dir * push * 17.5 + Vec3::Y * 8.0;
                if let Some(p) = hit_player {
                    acts.push(Act::Hurt(p, dmg, knock, m.id));
                } else if let Some(v) = hit_mob {
                    acts.push(Act::Ram(v, dmg, knock, m.id));
                }
                let ahead = cell(m.pos + dir * (hw + 0.4));
                let wall = [ahead, [ahead[0], ahead[1] + 1, ahead[2]]].into_iter().find_map(|q| self.srv.world.get(q).map(|x| x.0).filter(|b| blocks::solid(*b, 0)));
                let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
                let arrived = flat.length() < 0.6 || flat.dot(dir) < 0.0;
                if hit_player.is_some() || hit_mob.is_some() || wall.is_some() || arrived || t >= RAM_LIMIT {
                    if hit_player.is_some() || hit_mob.is_some() {
                        self.sound(cell(m.pos), shared::proto::sound::YAGI, S_RAM);
                    } else if wall.is_some_and(snaps_horn) && m.age >= 0.0 {
                        self.snap_horn(m, dir);
                    }
                    m.yagi.ram = None;
                    m.yagi.ram_cd = ram_rest(m, &mut self.rng);
                    return Some((Vec3::ZERO, Some(dir)));
                }
                let _ = c;
                m.yagi.ram = Some(Ram::Charge(c, goal, dir, t + 1));
                Some((dir * speed * RAM_SPEED, Some(dir)))
            }
        }
    }

    /// Une corne se brise contre ce qu'il a heurte (Goat.dropHorn) : l'une des deux qu'il a encore, au hasard ; elle
    /// tombe, horagai de l'un de ses quatre airs.
    fn snap_horn(&mut self, m: &mut Mob, dir: Vec3) {
        let v = m.pet.variant as i16;
        let horns: Vec<i16> = [st::LEFT_HORN, st::RIGHT_HORN].into_iter().filter(|h| v & h != 0).collect();
        if horns.is_empty() {
            return;
        }
        let h = horns[self.rng.range(0, horns.len() as i32) as usize];
        m.pet.variant = (v & !h) as u8;
        let tune = self.rng.range(0, 4) as u64 + if screaming(m) { 4 } else { 0 };
        let at = m.pos + Vec3::Y * 1.0;
        self.spawn_drop(at, -dir * 2.0 + Vec3::Y * 3.0, Stack { art: tune, ..Stack::new(items::HORAGAI, 1) }, 0.5);
        self.sound(cell(m.pos), shared::proto::sound::YAGI, S_HORN);
    }

    /// Le grand saut (LongJumpToRandomPos) : un point a 5 blocs alentour, ou il tient debout, qu'il atteint d'un
    /// bond sans rien heurter. Renvoie l'elan du saut.
    fn long_jump(&mut self, m: &Mob) -> Option<Vec3> {
        let (hw, h) = m.dims();
        let from = m.pos;
        let c = cell(from);
        // Les points ou il tiendrait debout (findJumpCandidates), puis vingt essais au hasard parmi eux.
        let mut spots = Vec::new();
        for dy in -JUMP_REACH..=JUMP_REACH {
            for dz in -JUMP_REACH..=JUMP_REACH {
                for dx in -JUMP_REACH..=JUMP_REACH {
                    if dx.abs() <= 1 && dz.abs() <= 1 {
                        continue;
                    }
                    let foot = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let below = self.srv.world.get([foot[0], foot[1] - 1, foot[2]]);
                    if below.is_some_and(|(b, bm)| blocks::solid(b, bm) && b != WATER && b != LAVA) && self.srv.world.get(foot).is_some_and(|(b, _)| b == AIR) {
                        spots.push(foot);
                    }
                }
            }
        }
        for _ in 0..20 {
            if spots.is_empty() {
                break;
            }
            let foot = spots.swap_remove(self.rng.range(0, spots.len() as i32) as usize);
            let to = Vec3::new(foot[0] as f64 + 0.5, foot[1] as f64, foot[2] as f64 + 0.5);
            if overlaps(&self.srv.world, to, hw, h) {
                continue;
            }
            // Le bond le moins vif qui y mene, sous la pesanteur du jeu (28 blocs par seconde par seconde).
            let d = to - from;
            let flat = Vec3::new(d.x, 0.0, d.z);
            let best = (4..=12)
                .map(|k| k as f64 * 0.1)
                .map(|t| (t, flat / t + Vec3::Y * (d.y / t + 14.0 * t)))
                .filter(|(_, v)| v.length() <= JUMP_MAX_SPEED && v.y > 0.0)
                .min_by(|a, b| a.1.length().total_cmp(&b.1.length()));
            let Some((t, v)) = best else { continue };
            // Rien sur sa trajectoire.
            let clear = (1..10).all(|i| {
                let s = t * i as f64 / 10.0;
                let p = from + Vec3::new(v.x * s, v.y * s - 14.0 * s * s, v.z * s);
                !overlaps(&self.srv.world, p + Vec3::Y * 0.05, hw * 0.9, h * 0.95)
            });
            if clear {
                return Some(v);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un plateau de pierre en altitude, dans un enclos de murs de pierre.
    fn plateau(srv: &mut Server) {
        for dz in -1..=2 {
            for dx in -1..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -4..36 {
            for x in -4..36 {
                srv.world.set([x, 299, z], STONE, 0);
                for y in 300..310 {
                    let wall = (x == -4 || x == 35 || z == -4 || z == 35) && y < 303;
                    srv.world.set([x, y, z], if wall { STONE } else { AIR }, 0);
                }
            }
        }
    }

    fn yagi(srv: &mut Server, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAGI, at, 0.0, mk::max_hp(mk::YAGI));
        id
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("le yagi")
    }

    /// D9e : son repos fini, il se place, baisse la tete et charge le joueur, qui vole.
    #[test]
    fn the_yagi_rams_the_player() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        plateau(&mut srv);
        let y = yagi(&mut srv, Vec3::new(10.5, 300.0, 16.5));
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [18.5, 300.0, 16.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        assert!(mob(&srv, y).yagi.ram_cd >= 600);
        srv.mobs.iter_mut().find(|m| m.id == y).unwrap().yagi.ram_cd = 0;
        srv.mobs.iter_mut().find(|m| m.id == y).unwrap().yagi.jump_cd = 100_000;
        let mut lowered = false;
        let mut hit = false;
        for _ in 0..200 {
            srv.tick_mobs();
            lowered |= mob(&srv, y).yagi.shown & st::RAM != 0;
            if srv.clients[&1].hp < 20.0 {
                hit = true;
                break;
            }
        }
        assert!(lowered, "il baisse la tete");
        assert!(hit, "il charge ({})", mob(&srv, y).pos);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::YAGI, pitch: S_PREPARE, .. })));
        assert!(mob(&srv, y).yagi.ram_cd >= 600, "puis il se repose");
    }

    /// D9e : lance contre la pierre, il y laisse une corne, qui tombe en horagai.
    #[test]
    fn the_yagi_snaps_a_horn_on_stone() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        plateau(&mut srv);
        let y = yagi(&mut srv, Vec3::new(10.5, 300.0, 16.5));
        let m = srv.mobs.iter_mut().find(|m| m.id == y).unwrap();
        m.yagi.ram = Some(Ram::Charge(Cible::Player(99), Vec3::new(-10.0, 300.0, 16.5), Vec3::new(-1.0, 0.0, 0.0), 0));
        m.yagi.jump_cd = 100_000;
        m.pet.variant = (st::LEFT_HORN | st::RIGHT_HORN) as u8;
        for _ in 0..100 {
            srv.tick_mobs();
            if mob(&srv, y).yagi.ram.is_none() {
                break;
            }
        }
        let horns = mob(&srv, y).pet.variant as i16 & (st::LEFT_HORN | st::RIGHT_HORN);
        assert!(horns == st::LEFT_HORN || horns == st::RIGHT_HORN, "une corne de moins : {horns}");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::HORAGAI && d.stack.art < 4));
    }

    /// D9e : il saute loin, la ou il tient debout.
    #[test]
    fn the_yagi_leaps() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        plateau(&mut srv);
        // Une marche de trois blocs a cote de lui.
        for z in 12..22 {
            for x in 13..17 {
                for y in 300..303 {
                    srv.world.set([x, y, z], STONE, 0);
                }
            }
        }
        let y = yagi(&mut srv, Vec3::new(10.5, 300.0, 16.5));
        let mut srv_m = srv.mobs.iter().find(|m| m.id == y).unwrap().pos;
        let mut jumped = None;
        for _ in 0..40 {
            let goat = srv.mobs.iter().position(|m| m.id == y).unwrap();
            let me = srv.mobs.remove(goat);
            let found = srv.en_tour(0, |t| t.long_jump(&me));
            srv.mobs.push(me);
            if let Some(v) = found {
                jumped = Some(v);
                break;
            }
        }
        let v = jumped.expect("un saut possible");
        assert!(v.length() <= JUMP_MAX_SPEED && v.y > 0.0);
        // Lance pour de bon, il retombe debout, ailleurs.
        let m = srv.mobs.iter_mut().find(|m| m.id == y).unwrap();
        m.yagi.jump_cd = 0;
        m.yagi.ram_cd = 100_000;
        for _ in 0..60 {
            srv.tick_mobs();
        }
        let now = mob(&srv, y).pos;
        assert!(now.distance(srv_m) > 1.5, "{srv_m} -> {now}");
        srv_m = now;
        assert!(srv.world.get(cell(srv_m - Vec3::Y * 0.5)).is_some_and(|(b, _)| b == STONE));
    }

    /// D9e : on le trait (le cerf aussi), le lait chasse les effets ; le horagai sonne puis se tait.
    #[test]
    fn milk_and_horagai() {
        let mut srv = Server::new(7, None);
        // (L'ancienne regle ; la vraie bete a ses essais dans `etable`.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.spawning = false;
        plateau(&mut srv);
        let y = yagi(&mut srv, Vec3::new(10.5, 300.0, 16.5));
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [12.0, 300.0, 16.5]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(items::BUCKET, 2));
        srv.clients.insert(1, cl);
        assert!(srv.milk_interact(1, y));
        let c = &srv.clients[&1];
        assert_eq!(c.inv[0].map(|s| (s.id, s.n)), Some((items::BUCKET, 1)));
        assert!(c.inv.iter().flatten().any(|s| s.id == items::MILK_BUCKET));
        // Boire le lait.
        srv.give_effect(1, shared::effects::Effect::new(shared::effects::POISON, 0, 400));
        let c = srv.clients.get_mut(&1).unwrap();
        let slot = c.inv.iter().position(|s| s.is_some_and(|s| s.id == items::MILK_BUCKET)).unwrap();
        c.sel = slot;
        assert!(srv.eat(1));
        let c = &srv.clients[&1];
        assert!(!c.effects.has(shared::effects::POISON));
        assert_eq!(c.inv[slot].map(|s| s.id), Some(items::BUCKET));
        // Un petit ne se trait pas.
        srv.mobs.iter_mut().find(|m| m.id == y).unwrap().age = -100.0;
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[c.sel] = Some(Stack::new(items::BUCKET, 1));
        assert!(!srv.milk_interact(1, y));
        // Le horagai : un air, puis sept secondes de silence.
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[c.sel] = Some(Stack { art: 6, ..Stack::new(items::HORAGAI, 1) });
        let _ = rx.try_iter().count();
        assert!(srv.horn_use(1));
        assert!(srv.horn_use(1));
        let tunes: Vec<u8> = rx.try_iter().filter_map(|m| if let ServerMsg::Sound { kind: shared::proto::sound::HORN, pitch, .. } = m { Some(pitch) } else { None }).collect();
        assert_eq!(tunes, vec![6]);
    }
}
