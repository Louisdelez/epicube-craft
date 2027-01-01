//! L'osanshouo, la salamandre des mares souterraines (Axolotl de Minecraft 26.3 : Axolotl, AxolotlAi, PlayDead,
//! AxolotlAttackablesSensor, ValidatePlayDead) :
//! - 14 PV, 0,75 x 0,42, morsure de 2 ; cinq robes : rose, brune, doree, cyan, et la bleue, qui ne nait que d'un
//!   accouplement (une fois sur 1 200 ; sinon le petit prend la robe d'un parent) ;
//! - il nait dans l'eau des grottes moussues, au-dessus de l'argile (a moins de 5 blocs dessous), par 4 a 6 ;
//! - hors de l'eau et de la pluie, il tient 6 000 ticks, puis perd 2 points toutes les secondes ; a terre, il
//!   marche lentement vers l'eau a 8 blocs ;
//! - il chasse dans l'eau, a 8 blocs, l'ika, la hotaru-ika, les poissons et l'otamajakushi ; apres avoir tue une
//!   proie, il ne chasse plus pendant 2 minutes ;
//! - blesse dans l'eau, il fait le mort une fois sur trois (si un tirage de 0 a 2 est sous le degat, ou s'il avait
//!   moins de la moitie de sa vie) : 10 secondes immobile, avec la regeneration I ;
//! - le joueur qui tue une creature qu'un osanshouo combat recoit la regeneration I (100 ticks de plus par
//!   osanshouo, 2 400 au plus) et perd sa fatigue ;
//! - il s'accouple au seau de nettaigyo (on garde le seau d'eau), et le petit grandit d'un dixieme du temps qui reste
//!   a chaque seau ; il suit a 10 blocs qui tient un seau de nettaigyo ;
//! - le seau d'eau le prend, avec sa robe, son age et sa vie ; relache d'un seau, il ne s'en va plus ;
//! - mort, rien ; 1 a 3 points d'experience.
use super::*;
use mk::osanshouo as st;

/// Les bruits de l'osanshouo (`sound::OSANSHOUO`).
pub const S_IDLE: u8 = 0;
pub const S_BITE: u8 = 1;
pub const S_DEAD: u8 = 2;
pub const S_EAT: u8 = 3;

/// L'air hors de l'eau (Axolotl.AXOLOTL_TOTAL_AIR_SUPPLY).
pub const MAX_AIR: i32 = 6000;
/// Il fait le mort 200 ticks (PlayDead).
pub const PLAY_DEAD: i32 = 200;
/// Le repos de chasse apres une proie tuee (2 minutes).
pub const HUNT_REST: i32 = 2400;
/// La portee de la chasse (AxolotlAttackablesSensor).
const HUNT_RANGE: f64 = 8.0;
/// Ses allures, en fractions de sa vitesse (6 blocs par seconde) : nage 5,0, chasse 7,2, tentation 5,0 (dans l'eau,
/// 200 × 0,1·k × k), a terre 0,25 (44,05 × (0,5 × 0,15)²).
const SWIM: f64 = 5.0 / 6.0;
const CHASE: f64 = 7.2 / 6.0;
const TEMPT: f64 = 5.0 / 6.0;
const WALK: f64 = 0.25 / 6.0;

#[derive(Clone, Debug)]
pub(crate) struct Osanshouo {
    pub(crate) air: i32,
    /// Il fait le mort encore tant de ticks.
    pub(crate) dead_t: i32,
    pub(crate) hunt_cd: i32,
    /// La creature qu'il combat.
    pub(crate) prey: Option<u32>,
    pub(crate) seen_hp: f64,
    regen_t: i32,
    want: Vec3,
    shown: i16,
}
crate::coutures::suit!(Osanshouo: want);

impl Default for Osanshouo {
    fn default() -> Self {
        Osanshouo { air: MAX_AIR, dead_t: 0, hunt_cd: 0, prey: None, seen_hp: -1.0, regen_t: 0, want: Vec3::ZERO, shown: 0 }
    }
}

/// Ce qu'il chasse (axolotl_hunt_targets).
pub(crate) fn hunted(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::IKA | mk::HOTARU_IKA) || mk::is_fish(kind) || always(kind)
}

/// Ceux qu'il attaque toujours, meme repu (axolotl_always_hostiles : le noye et les gardiens).
pub(crate) fn always(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::FUNAYUREI | mk::SHACHIHOKO | mk::O_SHACHIHOKO)
}

fn water(world: &World, p: Vec3) -> bool {
    world.get(cell(p)).is_some_and(|(b, _)| b == WATER)
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    if m.kind != mk::OSANSHOUO {
        return None;
    }
    Some((m.pet.variant % st::VARIANTS) as i16 | if m.osanshouo.dead_t > 0 { st::DEAD } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.osanshouo.shown).then(|| {
        m.osanshouo.shown = s;
        s
    })
}

/// Le seau garde sa robe (3 bits), son age de petit en secondes (11 bits) et sa vie en demi-points (5 bits).
pub(crate) fn bucket_art(m: &Mob) -> u64 {
    let age = (-m.age).max(0.0).ceil().min(2047.0) as u64;
    let hp = (m.hp * 2.0).round().clamp(1.0, 31.0) as u64;
    1 + ((m.pet.variant as u64 % 8) | age << 3 | hp << 14)
}

/// Ce que le seau rend : robe, age, vie.
pub(crate) fn from_bucket(art: u64) -> Option<(u8, f64, f64)> {
    let a = art.checked_sub(1)?;
    let hp = ((a >> 14) & 31) as f64 / 2.0;
    Some(((a & 7) as u8 % st::VARIANTS, -(((a >> 3) & 2047) as f64), if hp > 0.0 { hp } else { 14.0 }))
}

impl Server {
    /// Un joueur a tue la creature `victim` : chaque osanshouo qui la combattait lui donne 100 ticks de regeneration
    /// I (2 400 au plus), et lui ote sa fatigue (Axolotl.applySupportingEffects).
    pub(super) fn osanshouo_support(&mut self, victim: u32, who: u32) {
        let n = self.mobs.iter().filter(|m| m.kind == mk::OSANSHOUO && m.osanshouo.prey == Some(victim)).count();
        // L'osanshouo soigne qui a gagne le combat avec lui : exploit (EffectsChangedTrigger, source osanshouo).
        if n > 0 {
            self.emaki_due.push((who, shared::emaki::ev::KILL_AXOLOTL_TARGET));
        }
        for _ in 0..n {
            let Some(c) = self.clients.get(&who) else { return };
            let had = c.effects.get(shared::effects::REGENERATION).map(|e| (e.ticks, e.amp));
            if had.is_none_or(|(t, _)| (0..2400).contains(&t)) {
                let t = (100 + had.map_or(0, |e| e.0)).min(2400);
                if let Some(c) = self.clients.get_mut(&who) {
                    c.effects.remove(shared::effects::REGENERATION);
                }
                self.give_effect(who, shared::effects::Effect::new(shared::effects::REGENERATION, 0, t));
            }
            self.clear_effects(who, Some(shared::effects::MINING_FATIGUE));
        }
    }

    /// Le seau de nettaigyo donne a un osanshouo : le petit grandit, l'adulte s'eprend ; on garde le seau d'eau.
    /// Vrai s'il a ete traite.
    pub(crate) fn osanshouo_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (creative, held, eye, key) = (c.mode == shared::rules::CREATIVE, c.held(), c.eye(), compagnons::owner_key(&c.account));
        if held != Some(items::NETTAIGYO_BUCKET) {
            return false;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::OSANSHOUO) else { return false };
        if eye.distance(m.pos) > 6.0 {
            return true;
        }
        if m.age < 0.0 {
            if m.age_lock {
                return true;
            }
            m.mange_et_grandit();
        } else if m.love > 0.0 || m.breed_cd > 0.0 {
            return true;
        } else {
            m.love = mk::LOVE_TIME;
            m.love_by = Some(key);
        }
        let at = m.pos;
        self.sound(cell(at), shared::proto::sound::OSANSHOUO, S_EAT);
        if !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                c.inv[c.sel] = Some(Stack::new(items::WATER_BUCKET, 1));
                c.inv_dirty = true;
            }
        }
        true
    }

    /// Le petit de deux osanshouo : une fois sur 1 200 la robe bleue, sinon celle de l'un des parents.
    pub(super) fn osanshouo_born(&mut self, id: u32, i: usize, j: usize) {
        let robe = if self.rng.range(0, 1200) == 0 {
            st::BLUE
        } else if self.rng.chance(0.5) {
            self.mobs[i].pet.variant
        } else {
            self.mobs[j].pet.variant
        };
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.variant = robe;
        }
    }

    /// EPICUBE_DEMO=osanshouo : une mare sur fond d'argile devant le joueur ; les cinq robes, dont un petit, et
    /// un saba a chasser.
    pub(crate) fn demo_osanshouo(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -7i32..=7 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pool = z >= 2 && x.abs() <= 6;
                for dy in -5..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if !pool => MOSS,
                        -1 if pool => WATER,
                        -2 if pool => NENDO,
                        _ => STONE,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (robe, x, z, baby) in [(0u8, -2.0, 1.0, false), (1, -1.5, 7.0, false), (2, 1.5, 5.0, false), (3, 4.0, 7.0, false), (4, 1.0, 1.0, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::OSANSHOUO, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64 + if z < 2.0 { 0.0 } else { -0.95 }, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 14.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = robe;
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI;
                m.osanshouo.hunt_cd = 1200;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'osanshouo.
    pub(super) fn osanshouo_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let k = if m.age < 0.0 { 0.5 } else { 1.0 };
        let (hw, h) = (hw * k, h * k);
        let wet = water(&self.srv.world, m.pos + Vec3::Y * (h * 0.5));
        let top = m.max_hp();
        let o = &mut m.osanshouo;
        o.hunt_cd -= 1;
        m.love -= DT;
        // Blesse dans l'eau par quelqu'un : il fait parfois le mort (Axolotl.hurtServer).
        if o.seen_hp < 0.0 {
            o.seen_hp = m.hp;
        }
        let dmg = o.seen_hp - m.hp;
        if dmg > 0.0 && m.hp > 0.0 && wet && o.dead_t <= 0 && self.rng.range(0, 3) == 0 && ((self.rng.range(0, 3) as f64) < dmg || o.seen_hp / top < 0.5) {
            o.dead_t = PLAY_DEAD;
            o.regen_t = 0;
            o.prey = None;
            self.sound(cell(m.pos), shared::proto::sound::OSANSHOUO, S_DEAD);
        }
        // L'air hors de l'eau et de la pluie (Axolotl.handleAirSupply).
        let rained = self.srv.weather.rain && self.light_levels(cell(m.pos + Vec3::Y * h), true, 0).0 >= 15;
        if wet || rained {
            o.air = MAX_AIR;
        } else {
            o.air -= 1;
            if o.air <= -20 {
                o.air = 0;
                m.hp -= 2.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        // Faire le mort : immobile au fond, la regeneration I (un point toutes les 50 ticks).
        if o.dead_t > 0 {
            o.dead_t -= 1;
            o.regen_t += 1;
            if o.regen_t % 50 == 0 {
                m.hp = (m.hp + 1.0).min(top);
            }
            o.seen_hp = m.hp;
            m.vel.x *= 0.8;
            m.vel.z *= 0.8;
            m.vel.y = if wet { (m.vel.y - 2.0 * DT).max(-1.0) } else { (m.vel.y - shared::physics::G * DT).max(-50.0) };
            let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
            m.on_ground = r.on_ground;
            return;
        }
        o.seen_hp = m.hp;
        if !wet {
            o.prey = None;
            self.osanshouo_ashore(m, hw, h);
            return;
        }
        let speed = mk::speed(m.kind);
        let mut goal: Option<(Vec3, f64)> = None;
        // La chasse : la proie la plus proche, dans l'eau, a 8 blocs.
        if m.osanshouo.prey.is_some_and(|p| scene.body(p).is_none_or(|b| b.pos.distance(m.pos) > HUNT_RANGE * 2.0 || !water(&self.srv.world, b.pos + Vec3::Y * 0.1))) {
            // Disparue pendant qu'il la combattait : il l'a tuee (ou un autre), il se repose de chasser.
            if m.osanshouo.prey.is_some_and(|p| scene.body(p).is_none()) {
                m.osanshouo.hunt_cd = HUNT_REST;
            }
            m.osanshouo.prey = None;
        }
        if m.osanshouo.prey.is_none() && self.rng.range(0, 10) == 0 {
            let rested = m.osanshouo.hunt_cd <= 0;
            m.osanshouo.prey = scene
                .bodies
                .iter()
                .filter(|b| (always(b.kind) || (rested && hunted(b.kind))) && b.pos.distance(m.pos) <= HUNT_RANGE && water(&self.srv.world, b.pos + Vec3::Y * 0.1))
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| b.id);
        }
        if let Some(b) = m.osanshouo.prey.and_then(|id| scene.body(id)) {
            let to = b.pos + Vec3::Y * (b.h * 0.5);
            let d = to - (m.pos + Vec3::Y * h * 0.5);
            if d.length() < hw * 2.0 + b.hw + 0.4 && m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                acts.push(Act::Bite(b.id, m.melee(), d.normalize_or_zero(), m.id));
                self.sound(cell(m.pos), shared::proto::sound::OSANSHOUO, S_BITE);
            }
            goal = Some((to, CHASE));
        }
        // L'amour : vers l'autre osanshouo pret, a 8 blocs.
        if goal.is_none() && m.love > 0.0 && m.age >= 0.0 {
            if let Some(b) = scene.bodies.iter().filter(|b| b.kind == mk::OSANSHOUO && b.id != m.id && !b.baby && b.pos.distance(m.pos) < 8.0).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos))) {
                goal = Some((b.pos, SWIM));
            }
        }
        // Le seau de nettaigyo, tenu a 10 blocs : il le suit.
        if goal.is_none() {
            let lure = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < 10.0 && scene.hands.get(&p.0).is_some_and(|h| h.0 == Some(items::NETTAIGYO_BUCKET) || h.1 == Some(items::NETTAIGYO_BUCKET))).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)));
            if let Some(p) = lure {
                if p.1.distance(m.pos) > 2.0 {
                    goal = Some((p.1 + Vec3::Y * 0.5, TEMPT));
                } else {
                    goal = Some((m.pos, 0.0));
                }
            }
        }
        if self.rng.range(0, 600) == 0 {
            self.sound(cell(m.pos), shared::proto::sound::OSANSHOUO, S_IDLE);
        }
        // Sinon, au hasard : un point d'eau a 8 blocs, ou il se repose un moment.
        let want = match goal {
            Some((to, pace)) => (to - m.pos).normalize_or_zero() * speed * pace,
            None => {
                if self.rng.range(0, 80) == 0 {
                    m.osanshouo.want = Vec3::ZERO;
                    if self.rng.chance(0.6) {
                        let c = cell(m.pos);
                        for _ in 0..10 {
                            let p = [c[0] + self.rng.range(-8, 9), c[1] + self.rng.range(-3, 4), c[2] + self.rng.range(-8, 9)];
                            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                            if water(&self.srv.world, at) {
                                m.osanshouo.want = (at - m.pos).normalize_or_zero() * speed * SWIM;
                                break;
                            }
                        }
                    }
                }
                m.osanshouo.want
            }
        };
        m.vel += (want - m.vel) * 0.1;
        if m.vel.x.abs() + m.vel.z.abs() > 0.2 {
            let goal = m.vel.x.atan2(m.vel.z);
            let turn = (goal - m.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m.yaw += turn * 0.25;
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.5, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall {
            m.osanshouo.want = Vec3::ZERO;
        }
    }

    /// A terre : il tombe, et marche lentement vers l'eau a 8 blocs (ou au hasard s'il n'en voit pas).
    fn osanshouo_ashore(&mut self, m: &mut Mob, hw: f64, h: f64) {
        if self.rng.range(0, 40) == 0 || m.osanshouo.want == Vec3::ZERO {
            let c = cell(m.pos);
            let mut best: Option<(Vec3, f64)> = None;
            for dz in -8..=8 {
                for dx in -8..=8 {
                    for dy in -3..=1 {
                        let p = Vec3::new((c[0] + dx) as f64 + 0.5, (c[1] + dy) as f64 + 0.5, (c[2] + dz) as f64 + 0.5);
                        let d = p.distance(m.pos);
                        if best.is_none_or(|b| d < b.1) && water(&self.srv.world, p) {
                            best = Some((p, d));
                        }
                    }
                }
            }
            m.osanshouo.want = match best {
                Some((p, _)) => Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z).normalize_or_zero(),
                None => {
                    let a = self.rng.d() * std::f64::consts::TAU;
                    Vec3::new(a.sin(), 0.0, a.cos())
                }
            };
        }
        let dir = m.osanshouo.want;
        let pace = mk::speed(m.kind) * WALK;
        m.vel.x = dir.x * pace;
        m.vel.z = dir.z * pace;
        m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
        if dir.length_squared() > 0.0 {
            m.yaw = dir.x.atan2(dir.z);
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.6, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall {
            m.osanshouo.want = Vec3::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Client;
    use std::sync::mpsc;

    /// Une mare d'eau sur l'argile, deux blocs de fond, au milieu d'une dalle de pierre.
    fn pond() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -12i32..=12 {
            for dx in -12i32..=12 {
                for dy in -4..=6 {
                    let rim = dx.abs() > 8 || dz.abs() > 8;
                    let b = if dy <= -4 {
                        STONE
                    } else if dy == -3 && !rim {
                        NENDO
                    } else if rim && dy < 0 {
                        STONE
                    } else if dy < 0 {
                        WATER
                    } else {
                        AIR
                    };
                    srv.world.set([8 + dx, 100 + dy, 8 + dz], b, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 97.2, 8.5))
    }

    fn fin(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    fn run(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// D9s : il chasse le saba et se repose ensuite ; blesse, il fait le mort et se soigne ; a sec, il se desseche.
    #[test]
    fn it_hunts_plays_dead_and_dries() {
        let (mut srv, at) = pond();
        let a = srv.next_drop;
        srv.spawn_mob(mk::OSANSHOUO, at, 0.0, 14.0);
        let fish = srv.next_drop;
        srv.spawn_mob(mk::SABA, at + Vec3::new(3.0, 0.5, 0.0), 0.0, 3.0);
        let mut chased = false;
        for _ in 0..600 {
            run(&mut srv, 1);
            chased |= fin(&srv, a).osanshouo.prey == Some(fish);
            if srv.mobs.iter().all(|m| m.id != fish) {
                break;
            }
        }
        assert!(chased, "il le prend en chasse");
        assert!(srv.mobs.iter().all(|m| m.id != fish), "il le tue");
        run(&mut srv, 2);
        assert!(fin(&srv, a).osanshouo.hunt_cd > HUNT_REST - 100, "il se repose de chasser");
        // Blesse, il finit par faire le mort.
        let mut dead = false;
        for _ in 0..80 {
            let m = srv.mobs.iter_mut().find(|m| m.id == a).unwrap();
            m.hp = 6.0;
            m.osanshouo.seen_hp = 6.0;
            m.hp -= 1.0;
            run(&mut srv, 1);
            if fin(&srv, a).osanshouo.dead_t > 0 {
                dead = true;
                break;
            }
        }
        assert!(dead, "il fait le mort");
        assert_eq!(shown_state(fin(&srv, a)).map(|s| s & st::DEAD), Some(st::DEAD));
        let hp = fin(&srv, a).hp;
        run(&mut srv, 120);
        assert!(fin(&srv, a).hp > hp, "il se soigne");
        run(&mut srv, 100);
        assert_eq!(fin(&srv, a).osanshouo.dead_t, 0);
        // Sur la pierre, a sec : l'air s'epuise, puis il perd 2 points par seconde.
        let m = srv.mobs.iter_mut().find(|m| m.id == a).unwrap();
        m.pos = Vec3::new(8.5 + 10.0, 100.0, 8.5);
        m.osanshouo.air = 5;
        let hp = m.hp;
        run(&mut srv, 30);
        assert_eq!(fin(&srv, a).hp, hp - 2.0, "il se desseche");
    }

    /// D9s : le seau de nettaigyo l'eprend et rend le seau d'eau ; le petit prend une robe de parent ; le seau
    /// d'eau le prend avec sa robe ; tuer sa proie soigne le joueur.
    #[test]
    fn breeds_buckets_and_supports_the_player() {
        let (mut srv, at) = pond();
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x, 100.0, at.z - 2.0]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let mut ids = Vec::new();
        for (dx, robe) in [(0.0, 2u8), (1.0, 2)] {
            let id = srv.next_drop;
            srv.spawn_mob(mk::OSANSHOUO, at + Vec3::new(dx, 0.0, 0.0), 0.0, 14.0);
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pet.variant = robe;
            ids.push(id);
        }
        for &id in &ids {
            srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::NETTAIGYO_BUCKET, 1));
            srv.interact(1, id);
            assert!(fin(&srv, id).love > 0.0, "eprise");
            assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::WATER_BUCKET), "on garde le seau d'eau");
        }
        let before = srv.mobs.len();
        for _ in 0..200 {
            run(&mut srv, 1);
            if srv.tick % 20 == 0 {
                srv.breed_cycle();
            }
        }
        srv.mettre_bas();
        assert_eq!(srv.mobs.len(), before + 1, "un petit");
        let baby = srv.mobs.iter().find(|m| m.kind == mk::OSANSHOUO && m.age < 0.0).unwrap();
        assert!(baby.pet.variant == 2 || baby.pet.variant == st::BLUE);
        // Le seau d'eau prend le petit, avec sa robe et son age, et le relache tel quel.
        let (bid, robe) = (baby.id, baby.pet.variant);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        srv.mobs.iter_mut().find(|m| m.id == bid).unwrap().pos = at + Vec3::new(0.0, 0.0, -1.5);
        srv.interact(1, bid);
        let bucket = srv.clients[&1].inv[0].unwrap();
        assert_eq!(bucket.id, items::OSANSHOUO_BUCKET);
        assert!(srv.mobs.iter().all(|m| m.id != bid));
        let new = srv.next_drop;
        srv.release_fish(bucket, cell(at));
        let back = fin(&srv, new);
        assert_eq!((back.kind, back.pet.variant, back.pet.kept), (mk::OSANSHOUO, robe, true));
        assert!(back.age < 0.0, "toujours petit");
        // Tuer la proie qu'il combat : la regeneration, et plus de fatigue.
        srv.give_effect(1, shared::effects::Effect::new(shared::effects::MINING_FATIGUE, 0, 600));
        srv.mobs.iter_mut().find(|m| m.id == ids[0]).unwrap().osanshouo.prey = Some(999);
        srv.mobs.iter_mut().find(|m| m.id == ids[1]).unwrap().osanshouo.prey = Some(999);
        srv.osanshouo_support(999, 1);
        let fx = &srv.clients[&1].effects;
        assert_eq!(fx.get(shared::effects::REGENERATION).map(|e| e.ticks), Some(200), "100 ticks par osanshouo");
        assert!(fx.get(shared::effects::MINING_FATIGUE).is_none());
    }
}
