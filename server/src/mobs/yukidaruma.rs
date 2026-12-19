//! Le yuki-daruma, le bonhomme de neige qui s'eveille (le snow golem de Minecraft 26.3 : SnowGolem, RangedAttackGoal,
//! Snowball) :
//! - 4 PV ; il vise les monstres a 10 blocs qu'il voit et leur lance une boule de neige par seconde (sans degats, sauf
//!   3 au wanyudo) ; un oni touche s'en prend a lui ;
//! - il laisse une trainee de neige sous ses pas (regle `mobGriefing`) ;
//! - il fond dans les dunes, les terres volcaniques et a Yomi, et sous l'eau ou la pluie (1 PV a chaque fois) ;
//! - les cisailles lui otent sa kabocha (qui tombe) ; il laisse 0 a 15 boules de neige ;
//! - deux blocs de neige coiffes d'une kabocha sculptee l'eveillent.
use super::*;

/// La portee de ses lancers (RangedAttackGoal, 10 blocs).
const RANGE: f64 = 10.0;
/// Entre deux lancers.
const THROW: i32 = 20;
/// La vitesse d'une boule de neige : 1,6 bloc par tick.
const SPEED: f64 = 32.0;
/// L'etat montre : sans sa kabocha.
pub(crate) const BARE: i16 = 1;

/// Ce que fait un yuki-daruma.
#[derive(Clone, Copy, Default)]
pub(crate) struct Daruma {
    /// Sans sa kabocha (Shearable).
    pub(crate) bare: bool,
    pub(crate) foe: Option<u32>,
    pub(crate) cd: i32,
    /// Ticks depuis qu'il voit sa cible.
    seen: i32,
    shown: i16,
}

pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::YUKI_DARUMA).then(|| if m.daruma.bare { BARE } else { 0 })
}

/// Ce qu'il laisse : 0 a 15 boules de neige.
pub(crate) fn loot(rng: &mut Rng) -> Vec<Stack> {
    let n = rng.range(0, 16) as u8;
    (n > 0).then(|| Stack::new(items::SNOWBALL, n)).into_iter().collect()
}

impl Server {
    /// Fond-il la (BiomeTags.SNOW_GOLEM_MELTS) ? Dans les dunes, les terres volcaniques, a Yomi.
    pub(crate) fn melts_snow(&self, p: Vec3) -> bool {
        if shared::terre::chaud(self.dim) {
            return true;
        }
        shared::terre::jour(self.dim) && matches!(shared::gen::column(self.world.graine(), p.x.floor() as i32, p.z.floor() as i32).1, shared::gen::Biome::Desert | shared::gen::Biome::Volcano)
    }

    /// Les cisailles lui otent sa kabocha sculptee, qui tombe de sa tete (SnowGolem.shear).
    pub(crate) fn daruma_shear(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.dead || c.inv[c.sel].map(|s| s.id) != Some(items::SHEARS) {
            return false;
        }
        let eye = c.eye();
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::YUKI_DARUMA && m.hp > 0.0) else { return false };
        if m.daruma.bare || eye.distance(m.pos) > 6.0 {
            return false;
        }
        m.daruma.bare = true;
        m.pet.variant = 1;
        let at = m.pos + Vec3::Y * 1.7;
        self.spawn_drop(at, Vec3::Y * 2.0, Stack::new(CARVED_KABOCHA as shared::items::Id, 1), 0.5);
        self.wear_held(id);
        self.sound(cell(at), shared::proto::sound::YUKI_DARUMA, 1);
        true
    }

    /// Une kabocha sculptee posee sur deux blocs de neige : un yuki-daruma s'eveille.
    pub(crate) fn try_daruma(&mut self, top: [i32; 3]) -> bool {
        let body = [top[0], top[1] - 1, top[2]];
        let base = [top[0], top[1] - 2, top[2]];
        let snow = |p: [i32; 3]| self.world.get(p).is_some_and(|(b, _)| b == SNOW_BLOCK);
        if !snow(body) || !snow(base) {
            return false;
        }
        for p in [top, body, base] {
            self.world.set(p, AIR, 0);
        }
        self.spawn_mob(mk::YUKI_DARUMA, Vec3::new(base[0] as f64 + 0.5, base[1] as f64 + 0.05, base[2] as f64 + 0.5), 0.0, mk::max_hp(mk::YUKI_DARUMA));
        self.sound(body, shared::proto::sound::YUKI_DARUMA, 2);
        true
    }

    /// La demonstration « daruma » : deux yuki-daruma sur la neige, l'un sans sa kabocha.
    pub(crate) fn demo_daruma(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -12i32..=12 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { SNOW } else { AIR }, 0);
                }
            }
        }
        self.time = 6000.0 / 24000.0;
        for k in 0..2 {
            let id = self.next_drop;
            self.spawn_mob(mk::YUKI_DARUMA, Vec3::new(o[0] as f64 + 1.7 - 2.4 * k as f64, o[1] as f64, o[2] as f64 + 4.5), 0.0, 4.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI;
                (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
                m.daruma.bare = k == 1;
            }
        }
        self.world.updates.clear();
    }
}

fn cell(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

impl crate::tour::Tour<'_> {
    /// Le yuki-daruma : fondre, semer sa neige, viser un monstre et lui lancer ses boules.
    pub(super) fn daruma_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.panic = 0.0;
        m.daruma.cd -= 1;
        let s = shown_state(m).unwrap_or(0);
        if s != m.daruma.shown {
            m.daruma.shown = s;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: s, metier: 0 }));
        }
        // La chaleur, l'eau et la pluie le font fondre : 1 PV a chaque fois qu'il peut etre blesse.
        let feet = cell(m.pos);
        let wet = [0, 1].iter().any(|dy| self.srv.world.get([feet[0], feet[1] + dy, feet[2]]).is_some_and(|(b, _)| b == WATER)) || self.precip_at([feet[0], feet[1] + 1, feet[2]]) == crate::meteo::Precip::Rain;
        if (wet || self.melts_snow(m.pos)) && m.hurt_cd <= 0.0 && m.hp > 0.0 {
            m.hp -= 1.0;
            m.hurt_cd = 0.5;
            acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
        }
        // Sa trainee de neige : les quatre cases sous les coins de ses pieds, si l'air y est et que la neige y tient.
        if self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            for i in 0..4 {
                let x = (m.pos.x + ((i % 2) * 2 - 1) as f64 * 0.25).floor() as i32;
                let z = (m.pos.z + ((i / 2 % 2) * 2 - 1) as f64 * 0.25).floor() as i32;
                let p = [x, m.pos.y.floor() as i32, z];
                let below = self.srv.world.get([p[0], p[1] - 1, p[2]]).map(|x| x.0);
                if self.srv.world.get(p).is_some_and(|(b, _)| b == AIR) && below.is_some_and(|b| items::support_ok(SNOW_LAYER, b) && b != SNOW_LAYER) {
                    self.poser(p, SNOW_LAYER, 0);
                }
            }
        }
        // Sa cible : un monstre vivant a portee ; sinon, une fois sur dix, le plus proche qu'il voit.
        let eye = m.pos + Vec3::Y * 1.7;
        if m.daruma.foe.is_some_and(|f| scene.body(f).is_none_or(|b| b.pos.distance(m.pos) > RANGE * 1.5)) {
            m.daruma.foe = None;
        }
        if m.daruma.foe.is_none() && self.rng.range(0, 10) == 0 {
            m.daruma.foe = scene
                .bodies
                .iter()
                .filter(|b| mk::hostile(b.kind) && b.pos.distance(m.pos) <= RANGE && shared::path::sees(&self.srv.world, eye, b.pos + Vec3::Y * b.h * 0.85))
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| b.id);
            m.daruma.seen = 0;
        }
        let foe = scene.body(m.daruma.foe?)?;
        let target = foe.pos + Vec3::Y * foe.h * 0.85;
        let flat = Vec3::new(foe.pos.x - m.pos.x, 0.0, foe.pos.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let sees = shared::path::sees(&self.srv.world, eye, target);
        m.daruma.seen = if sees { m.daruma.seen + 1 } else { 0 };
        if sees && m.daruma.cd <= 0 && flat.length() <= RANGE {
            m.daruma.cd = THROW;
            // SnowGolem.performRangedAttack : vers ses yeux moins 1,1, un peu plus haut de loin ; dispersion 12.
            let aim = Vec3::new(target.x - eye.x, target.y - 1.1 - eye.y + flat.length() * 0.2, target.z - eye.z).normalize_or_zero();
            let spread = Vec3::new(self.rng.d() - 0.5, self.rng.d() - 0.5, self.rng.d() - 0.5) * 0.09;
            acts.push(Act::Snowball(eye + dir * 0.4, (aim + spread).normalize_or_zero() * SPEED, m.id));
            acts.push(Act::Send(ServerMsg::Sound { pos: feet, kind: shared::proto::sound::YUKI_DARUMA, pitch: 0 }));
        }
        // A portee et en vue depuis une seconde, il s'arrete ; sinon il s'approche (a 1,25 de son pas).
        if sees && flat.length() <= RANGE && m.daruma.seen >= 20 {
            return Some((Vec3::ZERO, Some(dir)));
        }
        Some((steer(&self.srv.world, m, foe.pos, speed * mk::pace(1.25), self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)))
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
        srv.weather.rain = false;
        (srv, y)
    }

    /// Deux blocs de neige et une kabocha : un yuki-daruma ; il seme sa neige, lance ses boules sur l'oni, et les
    /// cisailles lui otent sa kabocha.
    #[test]
    fn the_daruma_is_built_snows_and_pelts_monsters() {
        let (mut srv, y) = meadow();
        assert!(!srv.melts_snow(Vec3::new(5.5, y as f64, 5.5)), "une plaine, pas des dunes");
        srv.world.set([5, y, 5], SNOW_BLOCK, 0);
        srv.world.set([5, y + 1, 5], SNOW_BLOCK, 0);
        srv.world.set([5, y + 2, 5], CARVED_KABOCHA, 0);
        // Un seul bloc de neige ne suffit pas.
        srv.world.set([12, y, 12], SNOW_BLOCK, 0);
        srv.world.set([12, y + 1, 12], CARVED_KABOCHA, 0);
        assert!(!srv.try_daruma([12, y + 1, 12]));
        assert!(srv.try_daruma([5, y + 2, 5]));
        let d = srv.mobs.iter().find(|m| m.kind == mk::YUKI_DARUMA).expect("un yuki-daruma").id;
        assert!((0..3).all(|k| srv.world.get([5, y + k, 5]).unwrap().0 == AIR));
        srv.tick += 1;
        srv.tick_mobs();
        assert!(srv.world.get([5, y, 5]).unwrap().0 == SNOW_LAYER, "sa neige sous ses pieds");

        // Un oni a 7 blocs : des boules de neige partent vers lui.
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(5.5, y as f64, 12.5), 0.0, 20.0);
        let mut thrown = false;
        for _ in 0..80 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.projs.iter().any(|p| p.kind == 6 && p.by == Some(d)) {
                thrown = true;
                break;
            }
        }
        assert!(thrown, "il lance des boules de neige");

        // Les cisailles : la kabocha tombe, il reste nu ; une seconde fois, rien.
        let (tx, _rx) = std::sync::mpsc::channel();
        let pos = srv.mobs.iter().find(|m| m.id == d).unwrap().pos;
        let mut c = crate::Client::new(tx, [pos.x, pos.y, pos.z - 2.0]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(Stack::new(items::SHEARS, 1));
        c.sel = 0;
        srv.clients.insert(1, c);
        assert!(srv.daruma_shear(1, d));
        assert!(srv.mobs.iter().find(|m| m.id == d).unwrap().daruma.bare);
        assert!(srv.drops.iter().any(|x| x.stack.id == CARVED_KABOCHA as shared::items::Id));
        assert!(!srv.daruma_shear(1, d));
    }

    /// Dans l'eau, il fond.
    #[test]
    fn the_daruma_melts_in_water() {
        let (mut srv, y) = meadow();
        srv.world.set([5, y, 5], WATER, 0);
        let d = srv.next_drop;
        srv.spawn_mob(mk::YUKI_DARUMA, Vec3::new(5.5, y as f64, 5.5), 0.0, 4.0);
        for _ in 0..60 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.id == d).is_none_or(|m| m.hp < 4.0));
    }
}
