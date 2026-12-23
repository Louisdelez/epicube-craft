//! Le kodama, l'esprit des yanagi (le Creaking de Minecraft 26.3, CreakingHeartBlockEntity) :
//! - le coeur de kodama eveille (la nuit, entre deux buches de yanagi) le fait naitre, toutes les secondes, si un
//!   joueur en survie est a 32 blocs et qu'il n'a pas deja le sien : cinq essais a 16 blocs autour et 8 en hauteur,
//!   sur un sol qui n'est pas du feuillage ;
//! - 1 PV, un pas de 0,4, 3 de coup ; il chasse les joueurs a 32 blocs ;
//! - **sous le regard** d'un joueur (a 32 blocs, a 60 degres de son axe, sans obstacle), il se fige : il ne bouge ni
//!   ne frappe plus ;
//! - lie a son coeur, il est **invulnerable** : frappe par un joueur (ou son tir), il tressaille, et l'urushi suinte
//!   sur deux ou trois buches de yanagi autour du coeur (une fois par 50 ticks) ;
//! - il tombe en poussiere, sans rien laisser, quand son coeur se brise, s'endort ou se deracine, ou quand il s'en
//!   eloigne de plus de 34 blocs ; on ne le tue qu'en brisant son coeur ;
//! - ne d'une commande, sans coeur, il meurt d'un coup.
use super::*;

/// Ce que porte le kodama.
#[derive(Clone, Copy, Default)]
pub(crate) struct Kodama {
    /// Son coeur (aucun : ne d'une commande).
    pub(crate) heart: Option<[i32; 3]>,
    /// Fige sous un regard.
    pub(crate) frozen: bool,
    /// Les ticks de son tressaillement (invulnerabilityAnimation).
    pub(crate) twitch: i32,
    /// Ce qu'en voient les joueurs.
    shown: i16,
}
crate::coutures::suit!(Kodama: heart);

/// L'etat montre : 1 fige, 2 il tressaille, 4 lie a un coeur (ses yeux luisent).
pub(crate) const FROZEN: i16 = 1;
pub(crate) const TWITCH: i16 = 2;
pub(crate) const BOUND: i16 = 4;

impl Kodama {
    fn state(&self) -> i16 {
        (if self.frozen { FROZEN } else { 0 }) | (if self.twitch > 0 { TWITCH } else { 0 }) | (if self.heart.is_some() { BOUND } else { 0 })
    }
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::KODAMA_MOB).then(|| m.kodama.state()).filter(|s| *s > 0)
}

/// Un kodama lie a son coeur ne prend aucun degat.
pub(crate) fn invulnerable(m: &Mob) -> bool {
    m.kind == mk::KODAMA_MOB && m.kodama.heart.is_some()
}

/// Un joueur (oeil, regard) le regarde-t-il (Creaking.isLookingAtMe : a 0,5 pres, vers ses yeux, ses pieds ou entre
/// les deux, sans obstacle) ?
fn watched(world: &World, eye: Vec3, look: Vec3, m: &Mob) -> bool {
    let (_, h) = m.dims();
    let top = m.pos.y + h * 0.85;
    [top, m.pos.y + 0.5, (top + m.pos.y) / 2.0].into_iter().any(|y| {
        let p = Vec3::new(m.pos.x, y, m.pos.z);
        let to = p - eye;
        let d = to.length();
        d > 0.0 && look.dot(to / d) > 0.5 && shared::path::sees(world, eye, p)
    })
}

impl Server {
    /// Le coeur eveille en `p` fait naitre son kodama, s'il n'en a pas (CreakingHeartBlockEntity.spawnProtector).
    pub(crate) fn kodama_guard(&mut self, p: [i32; 3]) {
        if self.mobs.iter().any(|m| m.kind == mk::KODAMA_MOB && m.kodama.heart == Some(p)) {
            return;
        }
        let on = self.spawning && self.game.on(shared::gamerules::SPAWN_MOBS) && self.game.on(shared::gamerules::SPAWN_MONSTERS);
        if !on || self.rules.difficulty == shared::rules::PEACEFUL || self.dim != shared::terre::JAPON {
            return;
        }
        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        let watcher = self.clients.values().any(|c| c.ready && !c.dead && c.dim == self.dim && !shared::rules::invulnerable(c.mode) && c.loin_de(at) <= 32.0);
        if !watcher {
            return;
        }
        for _ in 0..5 {
            let (x, z) = (p[0] + self.rng.range(-16, 17), p[2] + self.rng.range(-16, 17));
            // Du haut vers le bas, la premiere case sur un sol qui n'est pas du feuillage (ON_TOP_OF_COLLIDER_NO_LEAVES).
            let spot = (p[1] - 8..=p[1] + 8).rev().find(|y| {
                let below = self.world.get([x, y - 1, z]);
                let here = self.world.get([x, *y, z]);
                below.is_some_and(|(b, bm)| blocks::solid(b, bm) && !blocks::foliage(b)) && here.is_some_and(|(b, bm)| !blocks::solid(b, bm) && b != WATER && b != LAVA)
            });
            let Some(y) = spot else { continue };
            let pos = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
            if !self.fits(mk::KODAMA_MOB, pos) {
                continue;
            }
            let id = self.next_drop;
            self.spawn_mob(mk::KODAMA_MOB, pos, 0.0, mk::max_hp(mk::KODAMA_MOB));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.kodama.heart = Some(p);
                m.pet.kept = true;
            }
            self.sound(cell(pos), shared::proto::sound::KODAMA, 0);
            return;
        }
    }

    /// Un joueur frappe un kodama lie a son coeur : il tressaille, et l'urushi suinte autour du coeur
    /// (CreakingHeartBlockEntity.creakingHurt : 2 ou 3 amas, puis 50 ticks de repos).
    pub(crate) fn kodama_struck(&mut self, mob_id: u32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && invulnerable(m)) else { return };
        m.kodama.twitch = 8;
        let Some(heart) = m.kodama.heart else { return };
        let ready = self.kodama_rest.get(&heart).is_none_or(|t| *t <= self.tick);
        let at = cell(m.pos);
        self.sound(at, shared::proto::sound::KODAMA, 1);
        if !ready {
            return;
        }
        self.kodama_rest.insert(heart, self.tick + 50);
        for _ in 0..self.rng.range(2, 4) {
            let world = &self.world;
            let get = |q: [i32; 3]| world.get(q).unwrap_or((AIR, 0));
            let Some((q, meta)) = shared::kodama::spread_resin(&get, heart, &mut self.rng) else { break };
            self.world.set(q, URUSHI_KAI, meta);
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de kodama : son coeur, le regard des joueurs. Renvoie vrai s'il est fige.
    pub(super) fn kodama_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) -> bool {
        if m.kind != mk::KODAMA_MOB || m.hp <= 0.0 {
            return false;
        }
        if let Some(h) = m.kodama.heart {
            let beats = self.srv.world.get(h).is_some_and(|(b, bm)| b == KODAMA && shared::kodama::state(bm) == shared::kodama::AWAKE);
            let near = Vec3::new(h[0] as f64 + 0.5, h[1] as f64 + 0.5, h[2] as f64 + 0.5).distance(m.pos) <= 34.0;
            if !beats || !near {
                // Il tombe en poussiere, sans rien laisser ; son coeur ne donne plus rien au kanshi.
                if self.srv.kodama_out.get(&h).is_some_and(|s| *s > 0) {
                    self.circuits();
                }
                self.plus(move |s| {
                    s.kodama_out.remove(&h);
                });
                m.dead = true;
                self.sound(cell(m.pos), shared::proto::sound::KODAMA, 2);
                return true;
            }
            // Invulnerable : rien ne l'entame.
            m.hp = mk::max_hp(mk::KODAMA_MOB);
            // Son coeur donne au kanshi 15 moins sa distance sur 32 blocs.
            let foot = Vec3::new(h[0] as f64 + 0.5, h[1] as f64, h[2] as f64 + 0.5);
            let s = 15 - ((foot.distance(m.pos).clamp(0.0, 32.0) / 32.0) * 15.0).floor() as u8;
            if self.srv.kodama_out.get(&h) != Some(&s) {
                self.circuits();
                self.plus(move |srv| {
                    srv.kodama_out.insert(h, s);
                });
            }
        }
        m.kodama.twitch = (m.kodama.twitch - 1).max(0);
        let range = m.follow_range();
        let me = &*m;
        m.kodama.frozen = self.srv.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.srv.dim && c.mode != shared::rules::SPECTATOR).any(|c| {
            let eye = c.eye();
            let look = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
            eye.distance(me.pos) <= range && watched(&self.srv.world, eye, look, me)
        });
        if m.kodama.frozen {
            // Fige, il ne frappe pas non plus.
            m.atk_cd = m.atk_cd.max(DT);
        }
        let state = m.kodama.state();
        if state != m.kodama.shown {
            m.kodama.shown = state;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
        }
        m.kodama.frozen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un yanagi : un tronc de buches, le coeur au milieu, sur une prairie de pierre.
    fn grove(srv: &mut Server) -> ([i32; 3], f64) {
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -24..=24 {
            for dx in -24..=24 {
                for dy in -2..=20 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        let log = shared::woods::log(shared::woods::YANAGI);
        for dy in 0..6 {
            srv.world.set([0, y + dy, 0], log, 0);
        }
        let heart = [0, y + 2, 0];
        srv.world.set(heart, KODAMA, shared::kodama::with_state(0, shared::kodama::AWAKE));
        srv.world.updates.clear();
        (heart, y as f64)
    }

    /// D10o : le coeur eveille fait naitre son kodama ; fixe, il se fige ; frappe, il ne meurt pas et l'urushi suinte ;
    /// le coeur brise, il tombe en poussiere.
    #[test]
    fn the_kodama_guards_its_heart() {
        let mut srv = Server::new(43, None);
        srv.rules.difficulty = shared::rules::NORMAL;
        let (heart, y) = grove(&mut srv);
        srv.time = 0.75;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [10.5, y, 10.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.kodama_guard(heart);
        let k = srv.mobs.iter().find(|m| m.kind == mk::KODAMA_MOB).map(|m| m.id).expect("un kodama");
        srv.kodama_guard(heart);
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::KODAMA_MOB).count(), 1, "un seul par coeur");
        // Le joueur le regarde : il se fige.
        let at = srv.mobs.iter().find(|m| m.id == k).unwrap().pos;
        let c = srv.clients.get_mut(&1).unwrap();
        let to = (at + Vec3::Y * 1.3 - c.eye()).normalize();
        (c.yaw, c.pitch) = (to.x.atan2(to.z), to.y.asin());
        srv.tick_mobs();
        assert!(srv.mobs.iter().find(|m| m.id == k).unwrap().kodama.frozen);
        // Il se detourne : le kodama bouge de nouveau.
        let c = srv.clients.get_mut(&1).unwrap();
        c.yaw += std::f64::consts::PI;
        srv.tick_mobs();
        assert!(!srv.mobs.iter().find(|m| m.id == k).unwrap().kodama.frozen);
        // Frappe, il ne meurt pas, et l'urushi suinte sur le tronc.
        let m = srv.mobs.iter_mut().find(|m| m.id == k).unwrap();
        m.pos = Vec3::new(10.5, y, 9.0);
        m.hurt_cd = 0.0;
        srv.clients.get_mut(&1).unwrap().last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        srv.attack(1, k);
        let m = srv.mobs.iter().find(|m| m.id == k).unwrap();
        assert!(m.hp > 0.0 && m.kodama.twitch > 0);
        let resin = (-3..=3).flat_map(|x| (-3..=8).flat_map(move |dy| (-3..=3).map(move |z| [x, y as i32 + dy, z]))).filter(|p| srv.world.get(*p).is_some_and(|(b, _)| b == URUSHI_KAI)).count();
        assert!((2..=3).contains(&resin), "{resin} amas");
        // Le coeur brise : il tombe en poussiere, sans rien laisser.
        let drops = srv.drops.len();
        srv.world.set(heart, AIR, 0);
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != k));
        assert_eq!(srv.drops.len(), drops);
        // Ne d'une commande, sans coeur : un coup le tue.
        let f = srv.next_drop;
        srv.spawn_mob(mk::KODAMA_MOB, Vec3::new(10.5, y, 9.0), 0.0, 1.0);
        srv.clients.get_mut(&1).unwrap().last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        srv.attack(1, f);
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != f));
    }
}
