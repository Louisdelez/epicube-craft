//! Le kitsune, le renard roux des forets ou blanc des neiges (Fox de Minecraft 26.3 : Fox.SleepGoal,
//! FoxEatBerriesGoal, FoxSearchForItemsGoal, Fox.canEat, FoxDefendTrustedTargetGoal, Fox.createAttributes) :
//! - 10 PV, 0,6 x 0,7, vitesse 0,3, morsure de 2 (3 en difficile), chute sans mal jusqu'a 5 blocs ;
//! - le jour, a l'abri du ciel, sans orage, sans rien d'inquietant a 12 blocs (un joueur qui ne s'accroupit pas,
//!   une bete de proie), il s'endort ; il se reveille la nuit, a decouvert, quand on approche, quand on le frappe ;
//! - il fuit les joueurs a 16 blocs (sauf ceux qui s'accroupissent, et ceux en qui il a confiance), les okami
//!   sauvages et les higuma adultes a 8 ;
//! - il chasse (une chance sur dix par tick, a 32 blocs) la grue et l'usagi, puis le petit de l'umigame, puis les
//!   poissons ; le blanc commence par les poissons ; il bondit sur sa proie de 2 a 4 blocs ;
//! - il cueille les baies de kokemomo (a 16 blocs, un buisson d'age 2 ou 3) : une en gueule s'il a la gueule vide,
//!   les autres a terre, et le buisson revient a l'age 1 ;
//! - il ramasse ce qui traine (a 8 blocs, la gueule vide), et prefere la nourriture : il crache le reste pour elle ;
//!   il mange ce qu'il tient au bout de 30 secondes, et s'en soigne ;
//! - de temps en temps, au repos, il s'assied ;
//! - nourri de baies, il s'accouple ; le petit de deux kitsune nourris a confiance en qui les a nourris : il ne le
//!   fuit pas, et le defend contre les creatures qui le frappent ;
//! - il nait dans les forets de cedres (roux) et les neiges (blanc), par 2 a 4 ; un sur cinq tient deja quelque
//!   chose ;
//! - mort, il laisse ce qu'il tenait ; 1 a 3 points d'experience.
use super::*;
use shared::mobs::kitsune as st;

/// Les bruits du kitsune (`sound::KITSUNE`).
pub const S_SNORE: u8 = 1;
pub const S_EAT: u8 = 3;
pub const S_SPIT: u8 = 4;
pub const S_PICK: u8 = 5;
pub const S_SCREECH: u8 = 6;
pub const S_POUNCE: u8 = 7;

/// 30 secondes avant de manger ce qu'il tient.
const EAT_TICKS: i32 = 600;
/// Ce qui l'inquiete : a 12 blocs (6 de haut) ; un joueur accroupi, seulement tout pres.
const ALERT: f64 = 12.0;
const ALERT_SNEAK: f64 = 1.5;
/// Les joueurs qu'il fuit, a 16 blocs ; les okami sauvages et les higuma, a 8.
const FLEE_PLAYER: f64 = 16.0;
const FLEE_BEAST: f64 = 8.0;
/// Les baies : un buisson a 16 blocs (et 2 de haut) ; les objets a terre, a 8.
const BERRY_RANGE: i32 = 16;
const ITEM_RANGE: f64 = 8.0;

#[derive(Clone, Debug, Default)]
pub(crate) struct Kitsune {
    pub(crate) sleeping: bool,
    /// Ticks avant de pouvoir s'endormir (SleepGoal : 140 au plus).
    sleep_cd: i32,
    /// Ticks assis qui restent.
    pub(crate) sitting: i32,
    /// Les comptes (`owner_key`) en qui il a confiance : deux au plus.
    pub(crate) trusted: Vec<String>,
    /// Ticks passes a tenir de la nourriture.
    eat_t: i32,
    bush: Option<[i32; 3]>,
    berry_cd: i32,
    seek: Option<u32>,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Kitsune: bush);

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    if m.kind != mk::KITSUNE {
        return None;
    }
    let k = &m.kitsune;
    let flag = |on: bool, bit: i16| if on { bit } else { 0 };
    Some(flag(m.pet.variant == st::SNOW, st::WHITE) | flag(k.sleeping, st::SLEEPING) | flag(k.sitting > 0 && !k.sleeping, st::SITTING) | flag(m.pet.prey.is_some(), st::CROUCHING))
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.kitsune.shown).then(|| {
        m.kitsune.shown = s;
        s
    })
}

/// Ce qu'un kitsune nouveau-ne tient en gueule, une fois sur cinq : koban 5 %, patte d'usagi 10 %, peau d'usagi
/// 10 %, oeuf 15 %, riz 20 %, cuir 20 %, plume 20 %.
pub(crate) fn birth_item(rng: &mut Rng) -> Option<Stack> {
    if rng.range(0, 5) != 0 {
        return None;
    }
    let roll = rng.range(0, 100);
    let id = match roll {
        0..5 => items::KOBAN,
        5..15 => items::USAGI_FOOT,
        15..25 => items::USAGI_HIDE,
        25..40 => items::EGG,
        40..60 => items::WHEAT_ITEM,
        60..80 => items::LEATHER,
        _ => items::FEATHER,
    };
    Some(Stack::new(id, 1))
}

/// Ce que le kitsune chasse, par ordre de gout : 0 la grue et l'usagi, 1 le petit de l'umigame, 2 les poissons
/// (le blanc : les poissons d'abord).
fn prey_rank(variant: u8, kind: shared::mobs::Espece, baby: bool) -> Option<u8> {
    let r = match kind {
        mk::CHICKEN | mk::USAGI => 0,
        mk::UMIGAME if baby => 1,
        mk::SABA | mk::SAKE | mk::NETTAIGYO => 2,
        _ => return None,
    };
    Some(if variant == st::SNOW { (r + 1) % 3 } else { r })
}

fn edible(id: shared::items::Id) -> bool {
    items::food(id).is_some()
}

impl Server {
    /// Un joueur est frappe par une creature : les kitsune qui ont confiance en lui, a 16 blocs, s'en prennent a
    /// elle (FoxDefendTrustedTargetGoal).
    pub(crate) fn kitsune_defend(&mut self, player: u32, foe: u32) {
        let Some(key) = self.clients.get(&player).map(|c| compagnons::owner_key(&c.account)) else { return };
        let Some(at) = self.mobs.iter().find(|m| m.id == foe && m.hp > 0.0 && m.kind != mk::KITSUNE).map(|m| m.pos) else { return };
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::KITSUNE && m.age >= 0.0 && m.kitsune.trusted.contains(&key) && m.pos.distance(at) <= 16.0) {
            m.pet.prey = Some(foe);
            m.kitsune.sleeping = false;
        }
    }

    /// Le petit de deux kitsune : la robe d'un parent (au hasard s'ils different), et la confiance de ceux qui ont
    /// nourri ses parents.
    pub(super) fn kitsune_born(&mut self, child: u32, a: usize, b: usize) {
        let (va, vb) = (self.mobs[a].pet.variant, self.mobs[b].pet.variant);
        let variant = if self.rng.chance(0.5) { va } else { vb };
        let mut trusted: Vec<String> = [self.mobs[a].love_by.clone(), self.mobs[b].love_by.clone()].into_iter().flatten().collect();
        trusted.dedup();
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == child) {
            m.pet.variant = variant;
            m.kitsune.trusted = trusted;
        }
    }

    /// EPICUBE_DEMO=kitsune : une clairiere de cedres devant le joueur ; un kitsune roux endormi, un blanc assis,
    /// un roux debout, un riz en gueule ; un buisson de kokemomo mur.
    pub(crate) fn demo_kitsune(&mut self) {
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
        self.world.set([o[0] + 4, o[1], o[2] + 10], KOKEMOMO, 3);
        // Un petit abri de planches sur quatre poteaux, pour le dormeur.
        for (x, z) in [(-5, 7), (-2, 7), (-5, 10), (-2, 10)] {
            for dy in 0..2 {
                self.world.set([o[0] + x, o[1] + dy, o[2] + z], LOG, 0);
            }
        }
        for z in 7..=10 {
            for x in -5..=-2 {
                self.world.set([o[0] + x, o[1] + 2, o[2] + z], PLANKS, 0);
            }
        }
        self.world.updates.clear();
        for (x, z, variant, pose) in [(-4.0, 8.0, st::RED, 1), (0.0, 8.0, st::SNOW, 2), (2.0, 7.0, st::RED, 0)] {
            let id = self.next_drop;
            self.spawn_mob(mk::KITSUNE, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), 0.0, 10.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = variant;
                m.yaw = std::f64::consts::PI;
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
                m.kitsune.sleeping = pose == 1;
                m.kitsune.sitting = if pose == 2 { i32::MAX } else { 0 };
                m.kitsune.berry_cd = i32::MAX;
                m.kitsune.trusted = vec!["*".to_string()];
                m.hand = (pose == 0).then(|| Stack::new(items::WHEAT_ITEM, 1));
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de kitsune ; `busy` : un partenaire l'appelle.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn kitsune_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, speed: f64, paths: &mut u32, acts: &mut Vec<Act>, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        m.kitsune.sitting -= 1;
        m.kitsune.berry_cd -= 1;
        m.kitsune.sleep_cd -= 1;
        // Ce qu'il tient : de la nourriture, il la mange au bout de 30 secondes, et s'en soigne.
        let held = m.hand.map(|s| s.id);
        if held.is_some_and(edible) && m.on_ground && m.pet.prey.is_none() && !m.kitsune.sleeping {
            m.kitsune.eat_t += 1;
            if m.kitsune.eat_t > EAT_TICKS {
                m.kitsune.eat_t = 0;
                let heal = held.and_then(items::food).unwrap_or(0.0);
                m.hp = (m.hp + heal).min(m.max_hp());
                m.hand = None;
                self.sound(cell(m.pos), shared::proto::sound::KITSUNE, S_EAT);
            }
        } else {
            m.kitsune.eat_t = 0;
        }
        let (keys, poses) = (&scene.keys, &scene.poses);
        // « * » : la confiance de tous (les demonstrations).
        let trusts = |pid: &u32| keys.get(pid).is_some_and(|key| m.kitsune.trusted.iter().any(|t| t == key || t == "*"));
        // Les joueurs alentour : leur place, accroupis ou non, en confiance ou non.
        let watchers: Vec<(Vec3, bool, bool)> = self
            .clients
            .iter()
            .filter(|(id, c)| c.ready && !c.dead && c.dim == self.srv.dim && !shared::rules::invulnerable(c.mode) && poses.contains_key(id))
            .map(|(id, c)| (Vec3::from(c.pos), c.sneaking, trusts(id)))
            .collect();
        let beasts: Vec<Vec3> = scene.bodies.iter().filter(|b| (b.kind == mk::OKAMI && !b.tame) || (b.kind == mk::HIGUMA && !b.baby)).map(|b| b.pos).collect();
        let near = |p: Vec3, r: f64| (p.x - m.pos.x).abs() <= r && (p.z - m.pos.z).abs() <= r && (p.y - m.pos.y).abs() <= 6.0;
        let alert = watchers.iter().any(|(p, sneak, trusted)| !trusted && near(*p, if *sneak { ALERT_SNEAK } else { ALERT }))
            || beasts.iter().any(|p| near(*p, ALERT))
            || scene.bodies.iter().any(|b| mk::hostile(b.kind) && near(b.pos, ALERT));
        // Le sommeil : le jour, a l'abri du ciel, sans orage, rien d'inquietant.
        let head = cell(m.pos + Vec3::Y * m.dims().1);
        // L'abri : la lumiere du ciel sous 15 (Level.canSeeSky). Elle ne vaut 15 que tombee tout droit, si bien que la
        // colonne au-dessus de sa tete suffit (n° 120 : la lumiere calculee autour d'elle etait la moitie du temps des
        // creatures, avec des centaines de kitsune ; test `le_ciel_plein_ne_tombe_que_tout_droit`).
        let sheltered = || self.sky_straight(head) < 15;
        let can_sleep = self.jour_en(m.pos) && !(self.srv.weather.rain && self.srv.weather.thunder) && !alert && m.on_ground && m.pet.prey.is_none() && m.leash.head.is_none() && sheltered();
        if m.kitsune.sleeping {
            if can_sleep {
                if self.rng.range(0, 200) == 0 {
                    self.sound(cell(m.pos), shared::proto::sound::KITSUNE, S_SNORE);
                }
                return Some((Vec3::ZERO, None));
            }
            m.kitsune.sleeping = false;
            m.kitsune.sleep_cd = self.rng.range(0, 141);
        } else if can_sleep && !busy && m.kitsune.sleep_cd <= 0 {
            m.kitsune.sleeping = true;
            m.kitsune.sitting = 0;
            return Some((Vec3::ZERO, None));
        }
        // La nuit, de loin en loin, il crie s'il n'y a personne a 16 blocs.
        if !self.jour_en(m.pos) && self.rng.range(0, 1200) == 0 && !watchers.iter().any(|w| w.0.distance(m.pos) < 16.0) {
            self.sound(cell(m.pos), shared::proto::sound::KITSUNE, S_SCREECH);
        }
        // Il fuit les joueurs (pas ceux qui s'accroupissent, ni ceux en qui il a confiance), les okami sauvages, les
        // higuma : a 1,6 fois son pas tout pres (7 blocs), 1,4 plus loin.
        let threat = watchers
            .iter()
            .filter(|(p, sneak, trusted)| !sneak && !trusted && p.distance(m.pos) < FLEE_PLAYER)
            .map(|w| w.0)
            .chain(beasts.iter().copied().filter(|p| p.distance(m.pos) < FLEE_BEAST))
            .min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)));
        if let Some(t) = threat.filter(|_| !busy) {
            m.kitsune.sitting = 0;
            let away = Vec3::new(m.pos.x - t.x, 0.0, m.pos.z - t.z).normalize_or_zero();
            let pace = if t.distance(m.pos) < 7.0 { 1.6 } else { 1.4 };
            return Some((away * speed * mk::pace(pace), Some(away)));
        }
        if busy {
            return None;
        }
        // La chasse : une chance sur dix par tick (pas assis) de choisir sa proie, la plus a son gout, puis la plus proche.
        if m.pet.prey.is_some_and(|p| scene.body(p).is_none_or(|b| b.pos.distance(m.pos) > mk::follow_range(m.kind))) {
            m.pet.prey = None;
        }
        if m.pet.prey.is_none() && m.age >= 0.0 && m.kitsune.sitting <= 0 && self.rng.range(0, 10) == 0 {
            let range = mk::follow_range(m.kind);
            m.pet.prey = scene
                .bodies
                .iter()
                .filter(|b| b.id != m.id && b.pos.distance(m.pos) <= range)
                .filter_map(|b| prey_rank(m.pet.variant, b.kind, b.baby).map(|r| (r, b)))
                .min_by(|a, b| a.0.cmp(&b.0).then(a.1.pos.distance(m.pos).total_cmp(&b.1.pos.distance(m.pos))))
                .map(|(_, b)| b.id);
        }
        if let Some(b) = m.pet.prey.and_then(|id| scene.body(id)) {
            m.kitsune.sitting = 0;
            let to = Vec3::new(b.pos.x - m.pos.x, 0.0, b.pos.z - m.pos.z);
            let flat = to.length();
            let dir = to.normalize_or_zero();
            // Il bondit sur sa proie, de 2 a 4 blocs.
            if m.on_ground && (2.0..4.0).contains(&flat) && self.rng.range(0, 5) == 0 {
                // (Le mulotage du renard : un metre de haut, quatre metres de long.)
                m.vel = dir * 4.4 + Vec3::Y * 4.4;
                self.sound(cell(m.pos), shared::proto::sound::KITSUNE, S_POUNCE);
            }
            let (hw, h) = m.dims();
            let reach = hw + b.hw + 0.83;
            let d = b.pos - m.pos;
            if d.x.abs() < reach && d.z.abs() < reach && d.y < h && d.y > -b.h && m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                let bite = if self.srv.rules.difficulty >= shared::rules::HARD { 3.0 } else { m.melee() };
                acts.push(Act::Bite(b.id, bite, dir, m.id));
            }
            // FoxMeleeAttackGoal : 1,2.
            let want = if flat > 0.5 { steer(&self.srv.world, m, b.pos, speed * mk::pace(1.2), self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
            return Some((want, Some(dir)));
        }
        // Les baies d'un buisson de kokemomo mur.
        if let Some(w) = self.kitsune_berries(m, speed, paths) {
            return Some(w);
        }
        // Ce qui traine a terre.
        if let Some(w) = self.kitsune_seek(m, speed, paths) {
            return Some(w);
        }
        // Assis un moment.
        if m.kitsune.sitting > 0 {
            return Some((Vec3::ZERO, None));
        }
        if m.on_ground && self.rng.range(0, 400) == 0 {
            m.kitsune.sitting = self.rng.range(100, 201);
        }
        None
    }

    /// FoxEatBerriesGoal : un buisson de kokemomo d'age 2 ou 3 a 16 blocs ; arrive, il cueille.
    fn kitsune_berries(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let ripe = |w: &World, p: [i32; 3]| w.get(p).is_some_and(|(b, bm)| b == KOKEMOMO && bm >= 2);
        if m.kitsune.bush.is_some_and(|p| !ripe(&self.srv.world, p)) {
            m.kitsune.bush = None;
        }
        if m.kitsune.bush.is_none() {
            if m.kitsune.berry_cd > 0 {
                return None;
            }
            m.kitsune.berry_cd = 200 + self.rng.range(0, 200);
            let c = cell(m.pos);
            // (Hors de leur saison, il n'y a pas de baies a chercher.)
            if self.srv.fruit_de_saison(c, KOKEMOMO, 3) < 2 {
                return None;
            }
            let mut best: Option<([i32; 3], i32)> = None;
            for dy in -2..=2 {
                for dz in -BERRY_RANGE..=BERRY_RANGE {
                    for dx in -BERRY_RANGE..=BERRY_RANGE {
                        let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                        let d = dx * dx + dz * dz + dy * dy;
                        if best.is_none_or(|b| d < b.1) && ripe(&self.srv.world, p) {
                            best = Some((p, d));
                        }
                    }
                }
            }
            m.kitsune.bush = best.map(|b| b.0);
        }
        let p = m.kitsune.bush?;
        let goal = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        if flat.length() < 1.2 && (goal.y - m.pos.y).abs() < 2.5 && !self.touche(p) {
            // Une baie en gueule s'il a la gueule vide ; les autres a terre ; le buisson revient a l'age 1.
            let age = self.srv.world.get(p).map_or(0, |x| x.1);
            let mut n = 1 + self.rng.range(0, 2) as u8 + (age == 3) as u8;
            if m.hand.is_none() {
                m.hand = Some(Stack::new(items::KOKEMOMO_MI, 1));
                n -= 1;
            }
            if n > 0 {
                self.drop_at_block(p, Stack::new(items::KOKEMOMO_MI, n));
            }
            self.poser(p, KOKEMOMO, 1);
            self.sound(p, shared::proto::sound::KITSUNE, S_PICK);
            m.kitsune.bush = None;
            return Some((Vec3::ZERO, Some(flat.normalize_or_zero())));
        }
        // FoxEatBerriesGoal : 1,2.
        Some((steer(&self.srv.world, m, goal, speed * mk::pace(1.2), self.srv.rules.difficulty, &mut self.rng, paths), Some(flat.normalize_or_zero())))
    }

    /// FoxSearchForItemsGoal et Fox.pickUpItem : la gueule vide, il va prendre ce qui traine a 8 blocs ; tenant
    /// autre chose que de la nourriture, il la crache pour de la nourriture.
    fn kitsune_seek(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return None;
        }
        let holding_food = m.hand.is_some_and(|s| edible(s.id));
        let empty = m.hand.is_none();
        if holding_food {
            m.kitsune.seek = None;
            return None;
        }
        let wants = |s: &Stack| empty || edible(s.id);
        let seek = m.kitsune.seek.and_then(|id| self.srv.drops.iter().find(|d| d.id == id && wants(&d.stack) && self.reste(d) > 0)).map(|d| (d.id, d.pos, Stack { n: self.reste(d), ..d.stack })).or_else(|| {
            if self.rng.range(0, 10) != 0 {
                return None;
            }
            self.srv.drops
                .iter()
                .filter(|d| d.delay <= 0.0 && wants(&d.stack) && self.reste(d) > 0 && (d.pos - m.pos).abs().max_element() <= ITEM_RANGE)
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|d| (d.id, d.pos, Stack { n: self.reste(d), ..d.stack }))
        });
        let Some((id, pos, stack)) = seek else {
            m.kitsune.seek = None;
            return None;
        };
        m.kitsune.seek = Some(id);
        if pos.distance(m.pos) < 1.4 {
            self.ramasser(id, pos, stack);
            if let Some(old) = m.hand.take() {
                self.spawn_drop(m.pos + Vec3::Y * 0.4, Vec3::Y * 2.0, old, 2.0);
                self.sound(cell(m.pos), shared::proto::sound::KITSUNE, S_SPIT);
            }
            m.hand = Some(Stack { n: 1, ..stack });
            m.kitsune.seek = None;
            return Some((Vec3::ZERO, None));
        }
        Some((steer(&self.srv.world, m, pos, speed, self.srv.rules.difficulty, &mut self.rng, paths), None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn glade() -> (Server, Vec3) {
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
                for dy in 0..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn calm(srv: &mut Server, id: u32) -> &mut Mob {
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.wander = Vec3::ZERO;
        m.timer = 1e9;
        m
    }

    fn fox(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// D9o : il chasse la grue, cueille un buisson mur, ramasse ce qui traine et prefere la nourriture.
    #[test]
    fn it_hunts_picks_berries_and_items() {
        let (mut srv, at) = glade();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KITSUNE, at, 0.0, 10.0);
        calm(&mut srv, id).hand = None;
        let crane = srv.next_drop;
        srv.spawn_mob(mk::CHICKEN, at + Vec3::new(5.0, 0.0, 0.0), 0.0, 4.0);
        calm(&mut srv, crane);
        let mut caught = false;
        for _ in 0..600 {
            srv.time = 0.6;
            srv.tick_mobs();
            if !srv.mobs.iter().any(|m| m.id == crane) {
                caught = true;
                break;
            }
        }
        assert!(caught, "la grue est prise");
        assert_eq!(prey_rank(st::SNOW, mk::SABA, false), Some(0), "le blanc prefere les poissons");
        assert_eq!(prey_rank(st::RED, mk::UMIGAME, false), None, "pas l'umigame adulte");
        // Le buisson mur.
        let at = fox(&srv, id).pos;
        let bush = [at.x.floor() as i32 + 4, 300, at.z.floor() as i32];
        srv.world.set([bush[0], 299, bush[2]], GRASS, 0);
        srv.world.set(bush, KOKEMOMO, 3);
        srv.drops.clear();
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().kitsune.berry_cd = 0;
        for _ in 0..200 {
            srv.time = 0.6;
            srv.tick_mobs();
            if srv.world.get(bush) == Some((KOKEMOMO, 1)) {
                break;
            }
        }
        assert_eq!(srv.world.get(bush), Some((KOKEMOMO, 1)), "cueilli");
        assert_eq!(fox(&srv, id).hand.map(|s| s.id), Some(items::KOKEMOMO_MI), "une baie en gueule");
        // Il la mange au bout de 30 secondes.
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hp = 5.0;
        for _ in 0..(EAT_TICKS + 2) {
            srv.time = 0.6;
            srv.tick_mobs();
        }
        assert!(fox(&srv, id).hand.is_none() && fox(&srv, id).hp > 5.0, "mangee, il s'en soigne");
        // Une plume a terre, puis un oeuf ; il les prend.
        srv.drops.clear();
        let p = fox(&srv, id).pos;
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hand = Some(Stack::new(items::FEATHER, 1));
        srv.spawn_drop(p + Vec3::new(2.0, 0.2, 0.0), Vec3::ZERO, Stack::new(items::RAW_FISH, 1), 0.0);
        for _ in 0..200 {
            srv.time = 0.6;
            srv.tick_mobs();
            srv.tick_drops();
        }
        assert_eq!(fox(&srv, id).hand.map(|s| s.id), Some(items::RAW_FISH), "la nourriture plutot que la plume");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::FEATHER), "la plume crachee");
    }

    /// D9o : le jour, a l'abri, il dort ; un joueur debout a 12 blocs le reveille, pas un joueur accroupi ; il fuit
    /// le joueur, pas celui en qui il a confiance.
    #[test]
    fn it_sleeps_by_day_and_flees_players() {
        let (mut srv, at) = glade();
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.set([8 + dx, 302, 8 + dz], PLANKS, 0);
            }
        }
        srv.world.updates.clear();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KITSUNE, at, 0.0, 10.0);
        calm(&mut srv, id).hand = None;
        srv.time = 0.25;
        assert!(srv.is_day());
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert!(fox(&srv, id).kitsune.sleeping, "il dort a l'abri");
        assert_eq!(fox(&srv, id).kitsune.shown & st::SLEEPING, st::SLEEPING);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 6.0, at.y, at.z]);
        cl.ready = true;
        cl.sneaking = true;
        srv.clients.insert(1, cl);
        srv.tick_mobs();
        assert!(fox(&srv, id).kitsune.sleeping, "accroupi, on ne le reveille pas");
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        srv.tick_mobs();
        assert!(!fox(&srv, id).kitsune.sleeping, "debout, si");
        let before = fox(&srv, id).pos.distance(at + Vec3::new(6.0, 0.0, 0.0));
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(fox(&srv, id).pos.distance(at + Vec3::new(6.0, 0.0, 0.0)) > before + 1.0, "il fuit");
        // En confiance : il ne fuit pas.
        let key = compagnons::owner_key(&srv.clients[&1].account);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.kitsune.trusted = vec![key];
        m.pos = at;
        m.vel = Vec3::ZERO;
        let before = fox(&srv, id).pos;
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(fox(&srv, id).pos.distance(before) < 1.0, "il ne fuit pas qui il connait");
        let mut rng = Rng::new(1);
        let held = (0..5000).filter(|_| birth_item(&mut rng).is_some()).count();
        assert!((850..1150).contains(&held), "un sur cinq tient quelque chose : {held}");
    }
}
