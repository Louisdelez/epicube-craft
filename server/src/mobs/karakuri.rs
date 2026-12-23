//! Le karakuri, le golem d'akagane de Minecraft (CopperGolem, CopperGolemAi, TransportItemsBetweenContainers,
//! CarvedPumpkinBlock, CopperGolemStatueBlock) : une poupee mecanique d'akagane qui range.
//!
//! - Il nait d'une kabocha sculptee (ou d'une kabocha-chochin) posee sur un bloc d'akagane, de toute patine, cire
//!   ou non : la kabocha disparait, le bloc devient un tansu d'akagane de la meme patine, et le karakuri prend
//!   la patine du bloc.
//! - Les mains vides, il cherche le tansu d'akagane le plus proche (32 blocs autour, 8 en hauteur) ; les mains
//!   pleines, un tansu de bois ou a clochette vide, ou qui contient deja ce qu'il porte. Arrive, il ouvre le
//!   coffre trois secondes, puis prend jusqu'a 16 objets de la premiere case pleine, ou range ce qu'il tient
//!   (sur les piles pareilles, puis dans la premiere case vide). Il attend son tour si le coffre est ouvert ;
//!   apres dix coffres visites sans succes, ou sans coffre a portee, il se repose sept secondes (et flane).
//! - Il verdit d'une patine tous les 504 000 a 552 000 ticks ; rokusho, une chance sur 172 par tick, sur une case
//!   d'air, de se figer en statue, dans une pose au hasard. Le rayon de miel le cire, la hache retire la cire ou
//!   gratte une patine, la foudre lui en retire une. La main vide, on reprend ce qu'il tient : il le lance.
//! - La statue change de pose a chaque clic ; neuve et non ciree, la hache la ranime.
use super::*;
use shared::copper;
use shared::mobs::karakuri as kk;

/// Ticks d'ouverture d'un coffre avant d'y prendre ou d'y ranger (TARGET_INTERACTION_TIME).
const INTERACTION: u32 = 60;
/// Combien de temps il se souvient des coffres visites ou injoignables.
const MEMORY: u64 = 6000;
/// Repos quand il ne trouve rien a faire.
const IDLE_COOLDOWN: i32 = 140;
/// Objets pris a la fois.
const CARRY: u8 = 16;
/// Recherche : 32 blocs autour de lui, 8 en hauteur.
const SEARCH_H: i32 = 32;
const SEARCH_V: i32 = 8;
/// Patine : une etape tous les 504 000 a 552 000 ticks.
const WEATHER_FROM: i64 = 504_000;
const WEATHER_TO: i64 = 552_000;
/// Chance par tick, rokusho, de se figer en statue.
const STATUE_CHANCE: f32 = 0.0058;
/// La cire : il ne verdit plus. Pas encore de date : elle sera tiree au prochain tick.
pub(crate) const WAXED: i64 = -2;
pub(crate) const UNSET: i64 = -1;

#[derive(Clone, Copy, PartialEq, Default, Debug)]
enum Phase {
    #[default]
    Travelling,
    Queuing,
    Interacting,
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Karakuri {
    /// Patine : 0 neuf, 1 terni, 2 patine, 3 rokusho.
    pub(crate) age: u8,
    /// Ticks avant la prochaine patine (`UNSET`, `WAXED`, ou 0 une fois rokusho).
    pub(crate) weather: i64,
    /// Ce qu'il fait devant un coffre (`shared::mobs::karakuri`), et ce que les joueurs en ont vu.
    pub(crate) action: u8,
    shown: Option<i16>,
    target: Option<[i32; 3]>,
    phase: Phase,
    ticks: u32,
    /// Ce qu'il fera du coffre atteint (decide en arrivant).
    plan: u8,
    visited: Vec<[i32; 3]>,
    unreachable: Vec<[i32; 3]>,
    /// Jusqu'a quand il s'en souvient.
    memory_until: u64,
    /// Repos (TRANSPORT_ITEMS_COOLDOWN_TICKS).
    pub(crate) cooldown: i32,
    /// Le coffre qu'il tient ouvert.
    pub(crate) opened: Option<[i32; 3]>,
    /// Flanerie pendant le repos : ou il va, ou combien de ticks il ne fait rien.
    stroll: Option<Vec3>,
    stroll_t: i32,
    idle: i32,
    /// Le joueur qu'il regarde, et jusqu'a quand ; le prochain coup d'oeil.
    look: Option<(u32, i32)>,
    look_cd: i32,
    /// Le tour de tete qu'il fait au repos (son animation), toutes les 10 a 12 secondes.
    spin_cd: i32,
    /// G22 : le lycoris sur son antenne, don du Nio (OfferFlowerGoal) ; les cisailles le reprennent.
    pub(crate) flower: bool,
}
crate::coutures::suit!(Karakuri: target, visited, unreachable, opened, stroll);

impl Karakuri {
    pub(crate) fn new(rng: &mut Rng) -> Karakuri {
        Karakuri { weather: UNSET, cooldown: rng.range(60, 101), spin_cd: rng.range(200, 241), ..Default::default() }
    }

    pub(crate) fn waxed(&self) -> bool {
        self.weather == WAXED
    }

    fn state(&self) -> i16 {
        kk::pack(self.age, self.waxed(), self.action) | if self.flower { kk::FLOWER } else { 0 }
    }
}

/// L'etat a montrer aux joueurs qui arrivent.
pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::KARAKURI).then(|| m.karakuri.state())
}

/// L'etat a renvoyer s'il a change.
pub(crate) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::KARAKURI {
        return None;
    }
    let s = m.karakuri.state();
    (m.karakuri.shown != Some(s)).then(|| {
        m.karakuri.shown = Some(s);
        s
    })
}

/// La foudre qui le frappe lui retire une patine (et sa cire) ; neuf, rien (CopperGolem.thunderHit).
pub(crate) fn struck(m: &mut Mob) {
    if m.kind == mk::KARAKURI && m.karakuri.age > 0 {
        m.karakuri.age -= 1;
        m.karakuri.weather = UNSET;
    }
}

/// Un coffre ou il puise (les mains vides) : un tansu d'akagane ; ou il range : un tansu de bois ou a clochette.
fn wanted(b: B, carrying: bool) -> bool {
    if carrying {
        matches!(b, CHEST | TRAPPED_CHEST)
    } else {
        copper::form(b) == Some(copper::CHEST)
    }
}

/// Sa boite, posee en `at` (ses pieds), touche-t-elle celle du coffre `t` elargie de `d` (et d'un demi-bloc en
/// hauteur) ? Le coffre fait 14 seiziemes sur 14, et 14 de haut (ChestBlock).
fn within(at: Vec3, t: [i32; 3], d: f64) -> bool {
    let (hw, h) = mk::size(mk::KARAKURI);
    let o = [t[0] as f64, t[1] as f64, t[2] as f64];
    let lo = [o[0] + 0.0625 - d, o[1] - 0.5, o[2] + 0.0625 - d];
    let hi = [o[0] + 0.9375 + d, o[1] + 0.875 + 0.5, o[2] + 0.9375 + d];
    at.x - hw < hi[0] && at.x + hw > lo[0] && at.y < hi[1] && at.y + h > lo[1] && at.z - hw < hi[2] && at.z + hw > lo[2]
}

/// Voit-il au moins une face du coffre depuis `at` (ses pieds) ?
fn sees_side(world: &World, at: Vec3, t: [i32; 3]) -> bool {
    let (_, h) = mk::size(mk::KARAKURI);
    let eye = at + Vec3::Y * (h / 2.0);
    let center = Vec3::new(t[0] as f64 + 0.5, t[1] as f64 + 0.5, t[2] as f64 + 0.5);
    [[1.0, 0.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]]
        .iter()
        .any(|d| shared::path::sees(world, eye, center + Vec3::from(*d) * 0.55))
}

impl Server {
    /// Le coffre le plus proche qu'il veut, ni visite, ni injoignable, dans sa zone de recherche.
    fn karakuri_find(&self, m: &Mob) -> Option<[i32; 3]> {
        let c = cell(m.pos);
        let carrying = m.hand.is_some();
        let (y0, y1) = ((c[1] - SEARCH_V).max(self.world.plancher()), (c[1] + SEARCH_V).min(self.world.plafond() - 1));
        let mut best: Option<([i32; 3], f64)> = None;
        for cx in (c[0] - SEARCH_H) >> 4..=(c[0] + SEARCH_H) >> 4 {
            for cz in (c[2] - SEARCH_H) >> 4..=(c[2] + SEARCH_H) >> 4 {
                let Some(ch) = self.world.chunks.get(&(cx, cz)) else { continue };
                for y in y0..=y1 {
                    for lz in 0..16 {
                        let z = cz * 16 + lz;
                        if (z - c[2]).abs() > SEARCH_H {
                            continue;
                        }
                        for lx in 0..16 {
                            let x = cx * 16 + lx;
                            if (x - c[0]).abs() > SEARCH_H {
                                continue;
                            }
                            let Some((b, _)) = ch.c.at(lx as usize, y, lz as usize) else { continue };
                            if !wanted(b, carrying) {
                                continue;
                            }
                            let p = [x, y, z];
                            if m.karakuri.visited.contains(&p) || m.karakuri.unreachable.contains(&p) {
                                continue;
                            }
                            let d = Vec3::new(x as f64 + 0.5, y as f64 + 0.5, z as f64 + 0.5).distance_squared(m.pos);
                            if best.is_none_or(|(_, bd)| d < bd) {
                                best = Some((p, d));
                            }
                        }
                    }
                }
            }
        }
        best.map(|(p, _)| p)
    }

    /// Le clic droit sur un karakuri : la main vide reprend ce qu'il tient (il le lance vers le joueur) ; le
    /// rayon de miel le cire ; la hache retire la cire, ou gratte une patine. Vrai si quelque chose s'est passe.
    pub(crate) fn karakuri_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (held, me, creative, eye) = (c.inv[c.sel], Vec3::from(c.pos), c.mode == shared::rules::CREATIVE, (!c.dead).then(|| c.eye()));
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::KARAKURI) else { return false };
        if eye.is_none_or(|e| e.distance(m.pos) > 6.0) {
            return false;
        }
        let at = cell(m.pos);
        let axe = held.is_some_and(|st| matches!(items::tool(st.id), Some((items::AXE, _))));
        match held {
            None => {
                let Some(st) = m.hand.take() else { return false };
                let from = m.pos + Vec3::Y * (0.8125 - 0.3);
                let vel = (me - m.pos).normalize_or_zero() * 6.0;
                self.spawn_drop(from, vel, st, 0.5);
                true
            }
            // G22 : les cisailles reprennent le lycoris de son antenne (CopperGolem.shear), lache a 1,5 bloc.
            Some(st) if st.id == items::SHEARS && m.karakuri.flower => {
                m.karakuri.flower = false;
                let from = m.pos + Vec3::Y * 1.5;
                self.spawn_drop(from, Vec3::ZERO, Stack::new(blocks::FLOWER as shared::items::Id, 1), 0.5);
                self.wear_held(id);
                true
            }
            Some(st) if st.id == items::MITSURO && !m.karakuri.waxed() => {
                m.karakuri.weather = WAXED;
                if !creative {
                    if let Some(c) = self.clients.get_mut(&id) {
                        c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                        c.inv_dirty = true;
                    }
                }
                self.sound(at, shared::proto::sound::COPPER, 0);
                true
            }
            Some(_) if axe && m.karakuri.waxed() => {
                m.karakuri.weather = UNSET;
                self.sound(at, shared::proto::sound::COPPER, 1);
                self.wear_held(id);
                true
            }
            Some(_) if axe && m.karakuri.age > 0 => {
                m.karakuri.age -= 1;
                m.karakuri.weather = UNSET;
                self.sound(at, shared::proto::sound::COPPER, 2);
                self.wear_held(id);
                true
            }
            _ => false,
        }
    }

    /// Une kabocha sculptee vient d'etre posee en `top` : sur un bloc d'akagane, elle donne un karakuri ; le bloc
    /// devient un tansu d'akagane de la meme patine (CarvedPumpkinBlock.trySpawnGolem).
    pub(crate) fn try_karakuri(&mut self, top: [i32; 3]) {
        let below = [top[0], top[1] - 1, top[2]];
        let Some(c) = self.world.get(below).and_then(|(b, _)| copper::of(b)).filter(|c| c.form == copper::BLOCK) else { return };
        if !self.world.get(top).is_some_and(|(b, _)| matches!(b, CARVED_KABOCHA | KABOCHA_LANTERN)) {
            return;
        }
        self.world.set(top, AIR, 0);
        self.world.set(below, AIR, 0);
        let pos = Vec3::new(top[0] as f64 + 0.5, top[1] as f64 + 0.05, top[2] as f64 + 0.5);
        let id = self.next_drop;
        self.spawn_mob(mk::KARAKURI, pos, 0.0, mk::max_hp(mk::KARAKURI));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.karakuri.age = c.age;
            m.yaw = 0.0;
        }
        self.world.set(below, copper::id(copper::CHEST, c.age, c.waxed), 0);
        self.sound(top, shared::proto::sound::KARAKURI, 0);
    }

    /// Le clic sur une statue de karakuri : la hache ranime une statue neuve non ciree (et s'use) ; le rayon de
    /// miel cire une statue qui ne l'est pas, la hache gratte les autres (le jeu s'en charge ensuite) ; tout le
    /// reste la fait changer de pose. Vrai si la statue a servi.
    pub(crate) fn statue_use(&mut self, id: u32, pos: [i32; 3], b: B, m: u8) -> bool {
        let Some(c) = copper::of(b).filter(|c| c.form == copper::STATUE) else { return false };
        let held = self.clients.get(&id).and_then(|c| c.inv[c.sel]);
        let axe = held.is_some_and(|st| matches!(items::tool(st.id), Some((items::AXE, _))));
        if axe {
            if c.waxed || c.age > 0 {
                return false;
            }
            self.world.set(pos, AIR, 0);
            let d = shared::signal::DIRS4[(m & 3) as usize];
            let at = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5);
            let mob = self.next_drop;
            self.spawn_mob(mk::KARAKURI, at, 0.0, mk::max_hp(mk::KARAKURI));
            if let Some(g) = self.mobs.iter_mut().find(|g| g.id == mob) {
                g.yaw = (d[0] as f64).atan2(d[2] as f64);
            }
            self.wear_held(id);
            self.sound(pos, shared::proto::sound::KARAKURI, 0);
            return true;
        }
        if held.is_some_and(|st| st.id == items::MITSURO) && !c.waxed {
            return false;
        }
        let pose = (copper::statue_pose(m) + 1) % 4;
        self.world.set(pos, b, (m & 3) | pose << 2);
        self.world.signal_dirty = true;
        self.sound(pos, shared::proto::sound::KARAKURI, 7);
        true
    }
}

impl crate::tour::Tour<'_> {
    /// La patine qui passe, meme loin des joueurs (le temps du monde court pour lui comme dans Minecraft).
    pub(crate) fn karakuri_weather(&mut self, m: &mut Mob) {
        let k = &mut m.karakuri;
        match k.weather {
            WAXED => {}
            UNSET => k.weather = self.rng.range(WEATHER_FROM as i32, WEATHER_TO as i32 + 1) as i64,
            0 => {}
            _ => {
                k.weather -= 1;
                if k.weather == 0 && k.age < 3 {
                    k.age += 1;
                    k.weather = if k.age == 3 { 0 } else { self.rng.range(WEATHER_FROM as i32, WEATHER_TO as i32 + 1) as i64 };
                }
            }
        }
    }

    /// Un tick de karakuri : la statue qu'il devient, le rangement, le repos. Renvoie ou il veut aller et ou
    /// regarder ; None quand il a peur ou qu'on le mene en laisse (le reste du jeu s'en occupe).
    pub(crate) fn karakuri_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], busy: &[(u32, [i32; 3])], speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        // Rokusho et pas cire : il se fige parfois, sur une case d'air.
        let here = cell(m.pos);
        if m.karakuri.age == 3 && m.karakuri.weather >= 0 && self.srv.world.get(here).is_some_and(|(b, _)| b == AIR) && self.rng.f() <= STATUE_CHANCE {
            self.karakuri_to_statue(m, here);
            return Some((Vec3::ZERO, None));
        }
        let k = &mut m.karakuri;
        if k.memory_until <= self.srv.tick {
            k.visited.clear();
            k.unreachable.clear();
        }
        // Le tour de tete, au repos.
        if k.action == kk::IDLE {
            k.spin_cd -= 1;
            if k.spin_cd <= 0 {
                k.spin_cd = self.rng.range(200, 241);
                self.sound(here, shared::proto::sound::KARAKURI, 5);
            }
        }
        // La peur et la laisse arretent tout.
        if m.panic > 0.0 || m.leash.to.is_some() {
            self.karakuri_close(m);
            m.karakuri.phase = Phase::Travelling;
            m.karakuri.ticks = 0;
            return None;
        }
        if m.karakuri.cooldown > 0 {
            m.karakuri.cooldown -= 1;
            return Some(self.karakuri_rest(m, players, speed, paths));
        }
        // La cible : encore bonne, ou une autre ; sinon le repos.
        if !self.karakuri_target_ok(m) {
            self.karakuri_drop_target(m);
            match self.karakuri_find(m) {
                Some(t) => {
                    m.karakuri.target = Some(t);
                    self.karakuri_travel(m);
                    let k = &mut m.karakuri;
                    k.visited.push(t);
                    if k.visited.len() > 10 {
                        self.karakuri_cooldown(m);
                    } else {
                        k.memory_until = self.srv.tick + MEMORY;
                    }
                }
                None => self.karakuri_cooldown(m),
            }
            return Some((Vec3::ZERO, None));
        }
        let t = m.karakuri.target.unwrap_or(here);
        let goal = Vec3::new(t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5);
        let toward = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z).normalize_or_zero();
        let other = busy.iter().any(|(id, p)| *id != m.id && *p == t) || self.srv.clients.values().any(|c| c.dim == self.srv.dim && c.window == Win::Chest(t));
        let mut want = Vec3::ZERO;
        if m.karakuri.phase == Phase::Queuing && !other {
            m.karakuri.phase = Phase::Travelling;
        }
        if m.karakuri.phase == Phase::Travelling {
            let range = if m.path.is_empty() && m.path_goal.distance(goal) < 0.01 { 1.0 } else { 0.5 };
            if within(m.pos, t, 3.0) && other {
                m.karakuri.phase = Phase::Queuing;
                m.path.clear();
            } else if within(m.pos, t, range) {
                // Arrive : ce qu'il fera est decide maintenant.
                let content = self.srv.world.chests.get(&t).cloned().unwrap_or_default();
                m.karakuri.plan = match m.hand {
                    None if content.iter().any(|s| s.is_some()) => kk::GETTING,
                    None => kk::GETTING_NONE,
                    Some(st) if content.iter().all(|s| s.is_none()) || content.iter().flatten().any(|s| s.id == st.id) => kk::DROPPING,
                    Some(_) => kk::DROPPING_NONE,
                };
                m.karakuri.phase = Phase::Interacting;
                m.path.clear();
            } else {
                want = steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths);
            }
        }
        if m.karakuri.phase == Phase::Interacting {
            if !within(m.pos, t, 2.0) {
                self.karakuri_travel(m);
            } else {
                m.karakuri.ticks += 1;
                let ticks = m.karakuri.ticks;
                want = Vec3::ZERO;
                if ticks == 1 {
                    // Il ouvre le coffre : le couvercle grince, s'il etait ferme.
                    if !other {
                        let tone = self.chest_tone(t);
                        self.sound(t, shared::proto::sound::CHEST_OPEN, tone);
                    }
                    m.karakuri.opened = Some(t);
                    m.karakuri.action = m.karakuri.plan;
                }
                if ticks == 9 {
                    self.sound(here, shared::proto::sound::KARAKURI, m.karakuri.plan);
                }
                if ticks >= INTERACTION {
                    self.karakuri_close(m);
                    self.karakuri_exchange(m, t);
                    self.karakuri_travel(m);
                }
            }
        }
        Some((want, Some(toward)))
    }

    /// Le repos : il flane a deux blocs, ou ne fait rien un moment, et regarde parfois un joueur a 6 blocs.
    fn karakuri_rest(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32) -> (Vec3, Option<Vec3>) {
        let k = &mut m.karakuri;
        k.look_cd -= 1;
        if k.look_cd <= 0 {
            k.look_cd = self.rng.range(40, 81);
            k.look = players
                .iter()
                .filter(|p| !p.3 && p.1.distance(m.pos) <= 6.0)
                .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
                .map(|p| (p.0, self.rng.range(45, 91)));
        }
        let mut face = None;
        if let Some((pid, t)) = k.look {
            match players.iter().find(|p| p.0 == pid).filter(|_| t > 0) {
                Some(p) => {
                    face = Some(Vec3::new(p.1.x - m.pos.x, 0.0, p.1.z - m.pos.z).normalize_or_zero());
                    k.look = Some((pid, t - 1));
                }
                None => k.look = None,
            }
        }
        if let Some(dest) = m.karakuri.stroll {
            m.karakuri.stroll_t -= 1;
            let flat = Vec3::new(dest.x - m.pos.x, 0.0, dest.z - m.pos.z).length();
            if flat < 0.5 || m.karakuri.stroll_t <= 0 || m.stuck > 2.0 {
                m.karakuri.stroll = None;
                m.path.clear();
            } else {
                return (steer(&self.srv.world, m, dest, speed, self.srv.rules.difficulty, &mut self.rng, paths), None);
            }
        }
        if m.karakuri.idle > 0 {
            m.karakuri.idle -= 1;
            return (Vec3::ZERO, face);
        }
        // RandomStroll a 2 blocs (2 en hauteur), ou DoNothing de 30 a 60 ticks, une chance sur deux.
        if self.rng.chance(0.5) {
            let c = cell(m.pos);
            for _ in 0..10 {
                let q = [c[0] + self.rng.range(-2, 3), c[1] + self.rng.range(-2, 3), c[2] + self.rng.range(-2, 3)];
                let get = |p: [i32; 3]| self.srv.world.get(p).unwrap_or((AIR, 0));
                let (fb, fm) = get(q);
                let (ub, um) = get([q[0], q[1] - 1, q[2]]);
                if !blocks::solid(fb, fm) && !blocks::solid(get([q[0], q[1] + 1, q[2]]).0, 0) && blocks::solid(ub, um) && fb != WATER && fb != LAVA {
                    m.karakuri.stroll = Some(Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5));
                    m.karakuri.stroll_t = 200;
                    m.path.clear();
                    m.path_cd = 0;
                    break;
                }
            }
        } else {
            m.karakuri.idle = self.rng.range(30, 61);
        }
        (Vec3::ZERO, face)
    }

    /// La cible tient-elle encore : le bon genre de coffre, pas bloque, et joignable tant qu'il y marche
    /// (TransportItemsBetweenContainers.hasValidTarget) ? Sinon, une cible injoignable est notee.
    fn karakuri_target_ok(&mut self, m: &mut Mob) -> bool {
        let Some(t) = m.karakuri.target else { return false };
        let ok = self.srv.world.get(t).is_some_and(|(b, _)| wanted(b, m.hand.is_some())) && !self.chest_blocked(t);
        if !ok {
            return false;
        }
        if m.karakuri.phase != Phase::Travelling {
            return true;
        }
        let goal = Vec3::new(t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5);
        // Pas encore de chemin pour elle : on verra.
        if m.path_goal.distance(goal) > 0.01 {
            return true;
        }
        let end = m.path.last().copied().unwrap_or(m.pos);
        let range = if m.path.is_empty() { 1.0 } else { 0.5 };
        let reach = within(end, t, range) && sees_side(&self.srv.world, end, t);
        // Sans chemin qui mene au coffre, et coince : injoignable.
        if reach || (m.path.is_empty() && m.stuck < 2.0) {
            return true;
        }
        let k = &mut m.karakuri;
        k.visited.retain(|p| *p != t);
        k.unreachable.push(t);
        if k.unreachable.len() > 50 {
            self.karakuri_cooldown(m);
        } else {
            k.memory_until = self.srv.tick + MEMORY;
        }
        false
    }

    /// Il repart (onStartTravelling) : plus rien d'ouvert, il ne fait plus rien de special.
    fn karakuri_travel(&mut self, m: &mut Mob) {
        self.karakuri_close(m);
        let k = &mut m.karakuri;
        k.phase = Phase::Travelling;
        k.action = kk::IDLE;
        k.ticks = 0;
    }

    /// Il oublie sa cible (stopTargetingCurrentTarget).
    fn karakuri_drop_target(&mut self, m: &mut Mob) {
        m.karakuri.ticks = 0;
        m.karakuri.target = None;
        m.path.clear();
        m.path_goal = Vec3::splat(f64::MAX);
        m.path_cd = 0;
    }

    /// Le repos de sept secondes, et la memoire effacee.
    fn karakuri_cooldown(&mut self, m: &mut Mob) {
        self.karakuri_drop_target(m);
        let k = &mut m.karakuri;
        k.cooldown = IDLE_COOLDOWN;
        k.visited.clear();
        k.unreachable.clear();
    }

    /// Il referme le coffre qu'il tient ouvert : le couvercle retombe, si personne d'autre ne l'a ouvert.
    fn karakuri_close(&mut self, m: &mut Mob) {
        if let Some(t) = m.karakuri.opened.take() {
            let still = self.srv.mobs.iter().any(|o| o.karakuri.opened == Some(t)) || self.srv.clients.values().any(|c| c.dim == self.srv.dim && c.window == Win::Chest(t));
            if !still {
                let tone = self.chest_tone(t);
                self.sound(t, shared::proto::sound::CHEST_CLOSE, tone);
            }
        }
        m.karakuri.action = kk::IDLE;
    }

    /// Au bout des trois secondes : il prend (la premiere case pleine, 16 au plus) ou range (sur les piles
    /// pareilles, puis dans la premiere case vide) ; apres un succes il oublie ses visites.
    fn karakuri_exchange(&mut self, m: &mut Mob, t: [i32; 3]) {
        // Le coffre tel que les karakuri d'avant l'ont laisse ce tick ; il est range apres la boucle.
        let mut slots = self.part.coffres.get(&t).or_else(|| self.srv.world.chests.get(&t)).cloned().unwrap_or_else(|| vec![None; 27]);
        let mut done = false;
        match m.hand {
            None => {
                if let Some(slot) = slots.iter_mut().find(|s| s.is_some()) {
                    let st = slot.unwrap_or_else(|| Stack::new(0, 0));
                    let n = st.n.min(CARRY);
                    m.hand = Some(Stack { n, ..st });
                    *slot = (st.n > n).then_some(Stack { n: st.n - n, ..st });
                    done = true;
                }
            }
            Some(st) => {
                let fits = slots.iter().all(|s| s.is_none()) || slots.iter().flatten().any(|s| s.id == st.id);
                if fits {
                    // Les piles pareilles d'abord, puis la premiere case vide.
                    let mut left = st;
                    for s in slots.iter_mut().flatten().filter(|s| crate::mains::same(s, &st)) {
                        let add = items::max_stack(s.id).saturating_sub(s.n).min(left.n);
                        s.n += add;
                        left.n -= add;
                    }
                    if left.n > 0 {
                        if let Some(slot) = slots.iter_mut().find(|s| s.is_none()) {
                            *slot = Some(left);
                            left.n = 0;
                        }
                    }
                    m.hand = (left.n > 0).then_some(left);
                    done = m.hand.is_none();
                }
            }
        }
        self.part.coffres.insert(t, slots.clone());
        self.plus(move |s| {
            s.world.chests.insert(t, slots);
        });
        self.circuits();
        if done {
            self.karakuri_drop_target(m);
            m.karakuri.visited.clear();
            m.karakuri.unreachable.clear();
        } else {
            self.karakuri_drop_target(m);
        }
    }

    /// Rokusho, il se fige en statue la ou il est, tourne comme lui, dans une pose au hasard ; ce qu'il tenait
    /// tombe.
    fn karakuri_to_statue(&mut self, m: &mut Mob, at: [i32; 3]) {
        let facing = shared::signal::index4([m.yaw.sin(), 0.0, m.yaw.cos()]);
        let pose = self.rng.range(0, 4) as u8;
        self.poser(at, copper::id(copper::STATUE, 3, false), facing | pose << 2);
        if let Some(st) = m.hand.take() {
            self.spawn_drop(m.pos + Vec3::Y * 0.4, Vec3::ZERO, st, 0.5);
        }
        self.karakuri_close(m);
        self.sound(at, shared::proto::sound::KARAKURI, 6);
        m.dead = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn yard() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        srv.world.ensure((-1, 0));
        srv.world.ensure((0, -1));
        srv.world.ensure((-1, -1));
        let c = [8, 300, 8];
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    fn golem(srv: &Server) -> &Mob {
        srv.mobs.iter().find(|m| m.kind == mk::KARAKURI).expect("un karakuri")
    }

    /// Une kabocha sculptee posee sur un bloc d'akagane terni : un karakuri terni, et un tansu d'akagane terni
    /// a la place du bloc ; sur de la pierre, rien.
    #[test]
    fn kabocha_on_copper_wakes_a_karakuri() {
        let (mut srv, c) = yard();
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 4.5]);
        let base = [c[0], c[1] + 1, c[2]];
        srv.world.set(base, COPPER_BLOCK + 5, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(CARVED_KABOCHA as shared::items::Id, 2));
        srv.use_item(1, Some((base, [base[0], base[1] + 1, base[2]])));
        assert_eq!(srv.world.get(base), Some((copper::id(copper::CHEST, 1, true), 0)));
        assert_eq!(srv.world.get([base[0], base[1] + 1, base[2]]).map(|x| x.0), Some(AIR));
        let g = golem(&srv);
        assert_eq!((g.karakuri.age, g.karakuri.waxed(), g.hp), (1, false, 12.0));
        assert!((g.pos.y - (base[1] as f64 + 1.05)).abs() < 1e-9);
        // Sur de la pierre, la kabocha reste une kabocha.
        let stone = [c[0] + 3, c[1] + 1, c[2]];
        srv.world.set(stone, STONE, 0);
        srv.use_item(1, Some((stone, [stone[0], stone[1] + 1, stone[2]])));
        assert_eq!(srv.world.get([stone[0], stone[1] + 1, stone[2]]).map(|x| x.0), Some(CARVED_KABOCHA));
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::KARAKURI).count(), 1);
    }

    /// Il prend 16 objets dans le tansu d'akagane et les range dans le tansu de bois qui en contient deja ;
    /// il attend trois secondes devant chaque coffre.
    #[test]
    fn karakuri_carries_from_copper_to_wood() {
        let (mut srv, c) = yard();
        let src = [c[0] + 3, c[1] + 1, c[2]];
        let dst = [c[0] - 4, c[1] + 1, c[2] + 2];
        let other = [c[0] - 4, c[1] + 1, c[2] - 3];
        srv.world.set(src, COPPER_CHEST, 0);
        srv.world.set(dst, CHEST, 0);
        srv.world.set(other, CHEST, 0);
        let mut slots = vec![None; 27];
        slots[4] = Some(Stack::new(items::KABOCHA_SEEDS, 40));
        srv.world.chests.insert(src, slots);
        // Le tansu le plus proche contient autre chose : il ira au second, qui a deja des graines.
        let mut near = vec![None; 27];
        near[0] = Some(Stack::new(items::STRING, 1));
        srv.world.chests.insert(other, near);
        let mut far = vec![None; 27];
        far[2] = Some(Stack::new(items::KABOCHA_SEEDS, 60));
        srv.world.chests.insert(dst, far);
        srv.spawn_mob(mk::KARAKURI, Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 12.0);
        let mut took = None;
        for t in 0..2400 {
            srv.tick_mobs();
            srv.tick += 1;
            if took.is_none() && golem(&srv).hand.is_some() {
                took = Some(t);
                assert_eq!(golem(&srv).hand.map(|s| (s.id, s.n)), Some((items::KABOCHA_SEEDS, 16)));
                assert_eq!(srv.world.chests[&src][4].map(|s| s.n), Some(24));
            }
            if took.is_some() && golem(&srv).hand.is_none() {
                break;
            }
        }
        assert!(took.is_some(), "il a pris dans le tansu d'akagane");
        assert!(golem(&srv).hand.is_none(), "il a tout range");
        let d = &srv.world.chests[&dst];
        assert_eq!(d[2].map(|s| s.n), Some(64));
        assert_eq!(d[0].map(|s| (s.id, s.n)), Some((items::KABOCHA_SEEDS, 12)));
        assert_eq!(srv.world.chests[&other][0].map(|s| s.n), Some(1), "rien dans le coffre qui ne s'y pretait pas");
    }

    /// La patine passe avec les ticks ; rokusho, il se fige en statue ; la hache ranime une statue neuve ; la
    /// statue change de pose et la balance lit sa pose.
    #[test]
    fn karakuri_weathers_into_a_statue_and_back() {
        let (mut srv, c) = yard();
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 3.5]);
        srv.spawn_mob(mk::KARAKURI, Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 12.0);
        let i = srv.mobs.iter().position(|m| m.kind == mk::KARAKURI).unwrap();
        // Le temps passe : au premier tick, la prochaine patine est tiree, puis elle tombe a zero.
        let mut m = srv.mobs.remove(i);
        srv.en_tour(0, |t| t.karakuri_weather(&mut m));
        assert!((WEATHER_FROM..=WEATHER_TO).contains(&m.karakuri.weather));
        m.karakuri.weather = 1;
        srv.en_tour(0, |t| t.karakuri_weather(&mut m));
        assert_eq!((m.karakuri.age, m.karakuri.weather >= WEATHER_FROM), (1, true));
        m.karakuri.age = 2;
        m.karakuri.weather = 1;
        srv.en_tour(0, |t| t.karakuri_weather(&mut m));
        assert_eq!((m.karakuri.age, m.karakuri.weather), (3, 0));
        m.hand = Some(Stack::new(items::STRING, 3));
        srv.mobs.push(m);
        for _ in 0..4000 {
            srv.tick_mobs();
            if !srv.mobs.iter().any(|m| m.kind == mk::KARAKURI) {
                break;
            }
        }
        assert!(!srv.mobs.iter().any(|m| m.kind == mk::KARAKURI), "fige en statue");
        let statue = (c[1] - 2..c[1] + 4).flat_map(|y| (-3..=3).flat_map(move |dz| (-3..=3).map(move |dx| [c[0] + dx, y, c[2] + dz]))).find(|p| srv.world.get(*p).is_some_and(|(b, _)| copper::form(b) == Some(copper::STATUE))).expect("une statue");
        let (b, m) = srv.world.get(statue).unwrap();
        assert_eq!(b, copper::id(copper::STATUE, 3, false));
        assert!(srv.drops.iter().any(|d| d.stack.id == items::STRING), "ce qu'il tenait tombe");
        // La main vide : une autre pose ; la balance lit pose + 1.
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        assert!(srv.statue_use(1, statue, b, m));
        let m2 = srv.world.get(statue).unwrap().1;
        assert_eq!((copper::statue_pose(m2), m2 & 3), ((copper::statue_pose(m) + 1) % 4, m & 3));
        // Rokusho, la hache ne la ranime pas : elle la gratte (le jeu s'en charge).
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::AXE, 1), 1));
        assert!(!srv.statue_use(1, statue, b, m2));
        // Neuve, la hache la ranime.
        srv.world.set(statue, COPPER_STATUE, m2);
        assert!(srv.statue_use(1, statue, COPPER_STATUE, m2));
        assert_eq!(srv.world.get(statue).map(|x| x.0), Some(AIR));
        assert_eq!(golem(&srv).karakuri.age, 0);
    }

    /// Les mains pleines, il attend son tour devant le coffre qu'un joueur a ouvert, puis range.
    #[test]
    fn karakuri_queues_while_a_player_looks_inside() {
        let (mut srv, c) = yard();
        let _rx = player(&mut srv, [c[0] as f64 + 6.5, c[1] as f64 + 1.0, c[2] as f64 + 6.5]);
        let chest = [c[0] + 3, c[1] + 1, c[2]];
        srv.world.set(chest, CHEST, 0);
        srv.world.chests.insert(chest, vec![None; 27]);
        srv.clients.get_mut(&1).unwrap().window = Win::Chest(chest);
        srv.spawn_mob(mk::KARAKURI, Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 12.0);
        srv.mobs.iter_mut().for_each(|m| {
            m.hand = Some(Stack::new(items::STRING, 7));
            m.karakuri.cooldown = 0;
        });
        for _ in 0..400 {
            srv.tick_mobs();
            srv.tick += 1;
        }
        assert!(golem(&srv).hand.is_some(), "il attend");
        assert!(within(golem(&srv).pos, chest, 3.0), "pres du coffre");
        srv.clients.get_mut(&1).unwrap().window = Win::None;
        for _ in 0..400 {
            srv.tick_mobs();
            srv.tick += 1;
        }
        assert!(golem(&srv).hand.is_none());
        assert_eq!(srv.world.chests[&chest][0].map(|s| (s.id, s.n)), Some((items::STRING, 7)));
    }

    /// Sa patine, sa cire et ce qu'il porte passent les redemarrages.
    #[test]
    fn karakuri_is_saved() {
        let (mut srv, c) = yard();
        srv.spawn_mob(mk::KARAKURI, Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 12.0);
        srv.mobs.iter_mut().for_each(|m| {
            m.hand = Some(Stack::new(items::STRING, 3));
            m.karakuri.age = 2;
            m.karakuri.weather = 1234;
        });
        let saves = srv.mob_saves();
        let (mut other, _) = yard();
        for s in saves {
            other.restore_mob(s);
        }
        let g = golem(&other);
        assert_eq!((g.karakuri.age, g.karakuri.weather, g.hand.map(|s| s.n)), (2, 1234, Some(3)));
        other.mobs.iter_mut().for_each(|m| m.karakuri.weather = WAXED);
        let saves = other.mob_saves();
        let (mut third, _) = yard();
        for s in saves {
            third.restore_mob(s);
        }
        assert!(golem(&third).karakuri.waxed());
    }

    /// La main vide reprend ce qu'il tient ; le rayon de miel le cire (il ne verdit plus), la hache retire la
    /// cire puis gratte une patine ; la foudre lui en retire une.
    #[test]
    fn karakuri_is_waxed_scraped_and_struck() {
        let (mut srv, c) = yard();
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 2.5]);
        srv.spawn_mob(mk::KARAKURI, Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 12.0);
        let id = golem(&srv).id;
        let g = |srv: &mut Server| srv.mobs.iter_mut().find(|m| m.id == id).unwrap() as *mut Mob;
        unsafe {
            (*g(&mut srv)).hand = Some(Stack::new(items::STRING, 5));
            (*g(&mut srv)).karakuri.age = 2;
        }
        srv.interact(1, id);
        assert!(golem(&srv).hand.is_none());
        assert!(srv.drops.iter().any(|d| d.stack.id == items::STRING && d.stack.n == 5));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::MITSURO, 2));
        srv.interact(1, id);
        assert!(golem(&srv).karakuri.waxed());
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        let mut m = srv.mobs.remove(0);
        srv.en_tour(0, |t| t.karakuri_weather(&mut m));
        assert_eq!(m.karakuri.weather, WAXED, "cire, il ne verdit plus");
        srv.mobs.push(m);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::AXE, 1), 1));
        srv.interact(1, id);
        assert_eq!((golem(&srv).karakuri.waxed(), golem(&srv).karakuri.age), (false, 2));
        srv.interact(1, id);
        assert_eq!(golem(&srv).karakuri.age, 1);
        struck(unsafe { &mut *g(&mut srv) });
        assert_eq!(golem(&srv).karakuri.age, 0);
        struck(unsafe { &mut *g(&mut srv) });
        assert_eq!(golem(&srv).karakuri.age, 0);
        // A sa mort : 1 a 3 lingots d'akagane.
        assert!(loot(mk::KARAKURI, &mut srv.rng).iter().all(|s| s.id == items::COPPER_INGOT && (1..=3).contains(&s.n)));
    }

    /// G22 : le Nio qui lui tend son lycoris 400 ticks le lui pose sur l'antenne ; il passe les redemarrages ; les
    /// cisailles le reprennent. Le Nio laisse bien des lycoris.
    #[test]
    fn the_nio_gives_the_karakuri_a_flower() {
        let (mut srv, c) = yard();
        srv.spawning = false;
        srv.time = 0.3;
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 3.5]);
        srv.spawn_mob(mk::KARAKURI, Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 12.0);
        let nio = srv.next_drop;
        srv.spawn_mob(mk::NIO, Vec3::new(c[0] as f64 + 3.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5), 0.0, 100.0);
        let g = golem(&srv).id;
        let n = srv.mobs.iter_mut().find(|m| m.id == nio).unwrap();
        n.nio.flower = 3;
        n.nio.gift = Some(g);
        for _ in 0..4 {
            srv.tick_mobs();
        }
        assert!(golem(&srv).karakuri.flower, "le lycoris est sur son antenne");
        assert!(golem(&srv).karakuri.state() & kk::FLOWER != 0);
        let saves = srv.mob_saves();
        let (mut other, _) = yard();
        for s in saves {
            other.restore_mob(s);
        }
        assert!(golem(&other).karakuri.flower, "garde au redemarrage");
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.inv[0] = Some(Stack::new(items::SHEARS, 1));
        cl.sel = 0;
        let before = srv.drops.len();
        assert!(srv.karakuri_interact(1, g));
        assert!(!golem(&srv).karakuri.flower);
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == blocks::FLOWER as shared::items::Id));
        let mut rng = Rng::new(3);
        assert!((0..30).flat_map(|_| crate::mobs::nio::loot(&mut rng)).any(|s| s.id == blocks::FLOWER as shared::items::Id));
    }
}
