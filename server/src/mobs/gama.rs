//! Le gama, la grenouille, et l'otamajakushi, son tetard (Frog, Tadpole et FrogspawnBlock de Minecraft 26.3 :
//! LongJumpToPreferredBlock, TryLaySpawnOnWaterNearLand, Tadpole.ageUp) :
//! - le gama : 10 PV, 0,5 x 0,5 ; il nait dans les marais, par 2 a 5, sur l'herbe ou la boue ; sa robe vient du
//!   climat ou il a grandi : chaude (dunes, bambouseraie, terres volcaniques), froide (neiges, Alpes) ou temperee ;
//! - a terre, il saute : tous les 100 a 140 ticks, vers un lotus a 4 blocs alentour et 2 de haut ou de bas s'il en
//!   voit un, sinon vers un sol libre ; il amortit 5 blocs de chute de plus que les autres creatures ;
//! - le mochi (la boule de slime) l'attire et le fait s'accoupler : pas de petit, mais l'un des deux porte son frai ;
//!   il cherche a 8 blocs une source d'eau libre au-dessus et bordee de terre, et y pond ;
//! - le frai eclot en 3 600 a 12 000 ticks : 2 a 5 otamajakushi ; sans eau dessous, il disparait ; il ne se prend
//!   jamais, meme au Toucher de soie ;
//! - l'otamajakushi : 6 PV, 0,4 x 0,3 ; il nage comme un poisson (sans fuir les joueurs), suit le mochi tenu, et
//!   hors de l'eau il se tord et meurt ; il devient gama en 24 000 ticks (le mochi lui en retire un dixieme), et
//!   prend la robe du climat ou il grandit ; le seau d'eau le prend avec son age ;
//! - mort, le gama ne laisse que 1 a 3 points d'experience, l'otamajakushi rien.
use super::*;
use shared::mobs::gama as gv;

/// Les bruits du gama et de son frai (`sound::GAMA`).
pub const S_LAY: u8 = 0;
pub const S_HATCH: u8 = 1;
pub const S_GROW: u8 = 2;
pub const S_JUMP: u8 = 3;
pub const S_TONGUE: u8 = 4;
pub const S_EAT: u8 = 5;

/// La langue : portee (ShootTongue, 1,75 bloc), ticks avant d'avaler, repos apres un repas, portee de la chasse.
const TONGUE_REACH: f64 = 1.75;
const TONGUE_TICKS: i32 = 6;
const HUNT_REST: i32 = 40;
const HUNT_RANGE: f64 = 10.0;

/// Ce qui fait d'un gama un gama.
#[derive(Clone, Debug, Default)]
pub(crate) struct Gama {
    /// Il porte son frai, et la source d'eau ou il va le pondre.
    pub(crate) pregnant: bool,
    nest: Option<[i32; 3]>,
    nest_cd: i32,
    /// Repos avant le prochain saut ; en l'air, apres un saut.
    jump_cd: i32,
    leaping: bool,
    pub(crate) shown: i16,
    /// La proie visee (un petit nuppeppo ou yogan-nuppeppo), ou elle est, la langue en route, le repos.
    prey: Option<(u32, Vec3)>,
    tongue: i32,
    hunt_cd: i32,
    /// Sur la proie : la robe du gama qui l'avale (son butin en depend).
    pub(crate) eaten_by: Option<u8>,
}
crate::coutures::suit!(Gama: nest, prey);

/// Ce que mange le gama (Frog.canEat, l'etiquette `frog_food`) : un nuppeppo ou un yogan-nuppeppo de la plus petite
/// taille.
fn edible(m: &Mob) -> bool {
    mk::nuppe_kind(m.kind) && m.size <= 1 && m.hp > 0.0
}

/// Ce que laisse une proie avalee : le nuppeppo une boule de mochi, le yogan-nuppeppo le gama-tōrō de la robe du gama.
pub(crate) fn eaten_loot(kind: shared::mobs::Espece, variant: u8) -> Vec<Stack> {
    match kind {
        mk::YOGAN_NUPPE => vec![Stack::new(shared::tsuika::froglight_of(variant) as items::Id, 1)],
        _ => vec![Stack::new(items::MOCHI, 1)],
    }
}

/// La robe d'un gama qui grandit en (x, z) : celle du climat (FrogVariant).
pub(crate) fn climate(seed: shared::gen::Seed, x: i32, z: i32) -> u8 {
    use shared::gen::Biome;
    match shared::gen::column(seed, x, z).1 {
        Biome::Desert | Biome::Bamboo | Biome::Volcano => gv::WARM,
        Biome::Snow | Biome::Mountain => gv::COLD,
        _ => gv::TEMPERATE,
    }
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::GAMA).then(|| m.pet.variant.min(gv::COLD) as i16)
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.gama.shown).then(|| {
        m.gama.shown = s;
        s
    })
}

/// Une source d'eau ou pondre : de l'air au-dessus, de la terre ferme a cote.
fn nest_spot(world: &World, p: [i32; 3]) -> bool {
    world.get(p).is_some_and(shared::liquide::pleine)
        && world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(b, _)| b == AIR)
        && [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|d| world.get([p[0] + d[0], p[1], p[2] + d[1]]).is_some_and(|(b, m)| blocks::solid(b, m) && b != WATER))
}

/// Un sol ou atterrir : du plein ou un lotus dessous, de l'air pour le corps.
fn landing(world: &World, p: [i32; 3]) -> Option<bool> {
    let air = |q: [i32; 3]| world.get(q).is_some_and(|(b, _)| b == AIR);
    if world.get(p).is_some_and(|(b, _)| b == LOTUS) && air([p[0], p[1] + 1, p[2]]) {
        return Some(true);
    }
    let floor = world.get([p[0], p[1] - 1, p[2]])?;
    (air(p) && air([p[0], p[1] + 1, p[2]]) && blocks::solid(floor.0, floor.1) && floor.0 != WATER).then_some(false)
}

impl Server {
    /// La chasse des gama (FrogAttackablesSensor, ShootTongue) : chacun vise le petit nuppeppo le plus proche a dix
    /// blocs, s'en approche, et a portee lui lance sa langue ; la proie est tiree vers lui, et six ticks plus tard il
    /// l'avale. Le yogan-nuppeppo avale laisse un gama-tōrō de la robe du gama (voir `eaten_loot`).
    pub(super) fn gama_hunt(&mut self) {
        let food: Vec<(u32, Vec3)> = self.mobs.iter().filter(|m| edible(m)).map(|m| (m.id, m.pos)).collect();
        let mut gulps: Vec<(u32, u32, u8)> = Vec::new();
        let mut pulls: Vec<(u32, Vec3)> = Vec::new();
        let mut sounds: Vec<([i32; 3], u8)> = Vec::new();
        for g in self.mobs.iter_mut().filter(|m| m.kind == mk::GAMA && m.hp > 0.0 && m.age >= 0.0) {
            g.gama.hunt_cd = (g.gama.hunt_cd - 1).max(0);
            // La proie suivie : ou elle est maintenant ; disparue ou trop loin, il l'oublie.
            g.gama.prey = g.gama.prey.and_then(|(id, _)| food.iter().find(|f| f.0 == id).copied()).filter(|f| f.1.distance(g.pos) <= HUNT_RANGE * 1.5);
            if g.gama.prey.is_none() {
                g.gama.tongue = 0;
                if g.gama.hunt_cd == 0 && !g.gama.pregnant && !g.gama.leaping {
                    g.gama.prey = food.iter().filter(|f| f.1.distance(g.pos) <= HUNT_RANGE).min_by(|a, b| a.1.distance(g.pos).total_cmp(&b.1.distance(g.pos))).copied();
                }
                continue;
            }
            let (id, at) = g.gama.prey.unwrap();
            if g.gama.tongue > 0 {
                g.gama.tongue -= 1;
                pulls.push((id, (g.pos - at).normalize_or_zero() * 15.0));
                if g.gama.tongue == 0 {
                    gulps.push((id, g.id, g.pet.variant));
                    sounds.push((cell(g.pos), S_EAT));
                    g.gama.prey = None;
                    g.gama.hunt_cd = HUNT_REST;
                }
            } else if g.pos.distance(at) < TONGUE_REACH {
                g.gama.tongue = TONGUE_TICKS;
                sounds.push((cell(g.pos), S_TONGUE));
            }
        }
        for (id, v) in pulls {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.vel = v;
            }
        }
        for (id, _, variant) in gulps {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.hp > 0.0) {
                m.gama.eaten_by = Some(variant);
                m.hp = 0.0;
            }
        }
        for (at, s) in sounds {
            self.sound(at, shared::proto::sound::GAMA, s);
        }
    }

    /// Le tick au hasard d'un frai : il se planifie son eclosion (s'il ne l'a deja), dans 3 600 a 12 000 ticks.
    pub(crate) fn tick_frogspawn(&mut self, p: [i32; 3]) {
        // Trois semaines, a quelques jours pres selon l'eau du lieu.
        let ecart = 0.85 + 0.3 * (shared::util::hash(p[0], p[1], p[2], 0x6A3A) % 1000) as f64 / 1000.0;
        if self.couve(p) >= shared::temps::FRAI * ecart {
            self.world.vecu.pontes.remove(&p);
            self.world.schedule(p, GAMA_TAMAGO, 1, 0);
        }
    }

    /// Le frai eclot : 2 a 5 otamajakushi dans l'eau dessous.
    pub(crate) fn hatch_frogspawn(&mut self, p: [i32; 3]) {
        if self.world.get(p).is_none_or(|(b, _)| b != GAMA_TAMAGO) {
            return;
        }
        self.world.set(p, AIR, 0);
        self.sound(p, shared::proto::sound::GAMA, S_HATCH);
        for _ in 0..self.rng.range(2, 6) {
            let at = Vec3::new(p[0] as f64 + 0.2 + self.rng.d() * 0.6, p[1] as f64 - 0.7, p[2] as f64 + 0.2 + self.rng.d() * 0.6);
            self.spawn_mob(mk::OTAMA, at, -mk::BABY_TIME, mk::max_hp(mk::OTAMA));
        }
    }

    /// EPICUBE_DEMO=gama : une mare devant le joueur, bordee d'herbe, des lotus ; trois gama, un de chaque robe,
    /// sur la berge ; du frai et des otamajakushi dans l'eau.
    pub(crate) fn demo_gama(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=14 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pond = x.abs() <= 5 && (6..=12).contains(&z);
                for dy in -5..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if pond => WATER,
                        -2 | -3 if pond => WATER,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
                if pond && (x * 7 + z * 3) % 5 == 0 {
                    self.world.set([p[0], o[1], p[1]], LOTUS, 0);
                }
            }
        }
        for (x, z) in [(-2, 9), (2, 10), (0, 8)] {
            self.world.set([o[0] + x, o[1], o[2] + z], GAMA_TAMAGO, 0);
        }
        self.world.updates.clear();
        for (k, variant) in [gv::TEMPERATE, gv::WARM, gv::COLD].into_iter().enumerate() {
            let id = self.next_drop;
            self.spawn_mob(mk::GAMA, Vec3::new(o[0] as f64 - 2.5 + 2.5 * k as f64, o[1] as f64, o[2] as f64 + 4.5), 0.0, 10.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = variant;
                m.yaw = std::f64::consts::PI;
                m.gama.jump_cd = 100_000;
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
            }
        }
        for k in 0..4 {
            self.spawn_mob(mk::OTAMA, Vec3::new(o[0] as f64 - 2.0 + 1.3 * k as f64, o[1] as f64 - 1.6, o[2] as f64 + 7.5), -mk::BABY_TIME, 6.0);
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de gama. Renvoie sa vitesse voulue et son regard quand il saute ou va pondre ; `busy` : un partenaire
    /// ou le mochi tenu l'appellent.
    pub(super) fn gama_step(&mut self, m: &mut Mob, speed: f64, paths: &mut u32, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        let wet = self.srv.world.get(cell(m.pos + Vec3::Y * 0.2)).is_some_and(|(b, _)| b == WATER);
        // En l'air, il garde son elan.
        if m.gama.leaping {
            if m.on_ground || wet {
                m.gama.leaping = false;
            } else {
                return Some((Vec3::new(m.vel.x, 0.0, m.vel.z), None));
            }
        }
        // Il porte son frai : il va le pondre sur une source d'eau bordee de terre.
        if m.gama.pregnant {
            let still = m.gama.nest.is_some_and(|n| nest_spot(&self.srv.world, n));
            if !still {
                m.gama.nest = None;
                m.gama.nest_cd -= 1;
                if m.gama.nest_cd <= 0 {
                    m.gama.nest_cd = 20;
                    let c = cell(m.pos);
                    let mut best: Option<([i32; 3], i32)> = None;
                    for dy in -2..=1 {
                        for dz in -8..=8 {
                            for dx in -8..=8 {
                                let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                                let d = dx * dx + dz * dz + dy * dy;
                                if best.is_none_or(|b| d < b.1) && nest_spot(&self.srv.world, p) {
                                    best = Some((p, d));
                                }
                            }
                        }
                    }
                    m.gama.nest = best.map(|b| b.0);
                }
            }
            if let Some(n) = m.gama.nest {
                let goal = Vec3::new(n[0] as f64 + 0.5, n[1] as f64 + 1.0, n[2] as f64 + 0.5);
                let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
                if flat.length() < 1.4 && (goal.y - m.pos.y).abs() < 1.6 {
                    let at = [n[0], n[1] + 1, n[2]];
                    self.poser(at, GAMA_TAMAGO, 0);
                    let due = 3600 + self.rng.range(0, 8401) as u64;
                    self.programmer(at, GAMA_TAMAGO, due, 0);
                    self.sound(at, shared::proto::sound::GAMA, S_LAY);
                    m.gama.pregnant = false;
                    m.gama.nest = None;
                    return Some((Vec3::ZERO, None));
                }
                let dir = flat.normalize_or_zero();
                return Some((steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)));
            }
        }
        if busy {
            return None;
        }
        // Il va vers sa proie, jusqu'a portee de langue.
        if let Some((_, at)) = m.gama.prey {
            let flat = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
            if m.gama.tongue > 0 || m.pos.distance(at) < TONGUE_REACH {
                return Some((Vec3::ZERO, Some(flat.normalize_or_zero())));
            }
            return Some((steer(&self.srv.world, m, at, speed, self.srv.rules.difficulty, &mut self.rng, paths), Some(flat.normalize_or_zero())));
        }
        if wet {
            return None;
        }
        // A terre, il saute : vers un lotus s'il en voit un, sinon vers un sol libre.
        m.gama.jump_cd -= 1;
        if m.gama.jump_cd > 0 || !m.on_ground {
            return None;
        }
        m.gama.jump_cd = 100 + self.rng.range(0, 41);
        let c = cell(m.pos);
        let mut pads = Vec::new();
        let mut ground = Vec::new();
        for dy in -2..=2 {
            for dz in -4..=4 {
                for dx in -4..=4 {
                    let d2 = dx * dx + dz * dz;
                    if d2 < 4 || d2 > 16 {
                        continue;
                    }
                    let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                    match landing(&self.srv.world, p) {
                        Some(true) => pads.push(p),
                        Some(false) => ground.push(p),
                        None => {}
                    }
                }
            }
        }
        let pick = if pads.is_empty() { &ground } else { &pads };
        if pick.is_empty() {
            return None;
        }
        let p = pick[self.rng.range(0, pick.len() as i32) as usize];
        let goal = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + if self.srv.world.get(p).is_some_and(|(b, _)| b == LOTUS) { 0.1 } else { 0.0 }, p[2] as f64 + 0.5);
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let d = flat.length();
        let t = 0.45 + 0.08 * d;
        let g = shared::physics::G;
        let vy = ((goal.y - m.pos.y) + 0.5 * g * t * t) / t;
        let vh = flat.normalize_or_zero() * (d / t);
        m.vel = Vec3::new(vh.x, vy, vh.z);
        m.gama.leaping = true;
        self.sound(c, shared::proto::sound::GAMA, S_JUMP);
        Some((Vec3::new(vh.x, 0.0, vh.z), Some(flat.normalize_or_zero())))
    }

    /// L'otamajakushi devient gama, a la robe du climat ou il a grandi (Tadpole.ageUp).
    pub(super) fn otama_grows_up(&mut self, m: &mut Mob) {
        let c = cell(m.pos);
        m.kind = mk::GAMA;
        m.pet.variant = climate(self.srv.world.graine(), c[0], c[2]);
        m.pet.kept = true;
        m.hp = mk::max_hp(mk::GAMA);
        m.vel = Vec3::ZERO;
        m.gama = Gama::default();
        self.sound(c, shared::proto::sound::GAMA, S_GROW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une mare de 5 x 5 (sources d'eau), bordee d'herbe.
    fn pond() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -12i32..=12 {
            for dx in -12i32..=12 {
                let water = dx.abs() <= 2 && dz.abs() <= 2;
                srv.world.set([8 + dx, 299, 8 + dz], if water { WATER } else { GRASS }, 0);
                srv.world.set([8 + dx, 298, 8 + dz], if water { WATER } else { DIRT }, 0);
                srv.world.set([8 + dx, 297, 8 + dz], DIRT, 0);
                for dy in 0..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 299, 8])
    }

    /// D9i : le frai eclot en otamajakushi, qui deviennent des gama a la robe du climat.
    #[test]
    fn frogspawn_hatches_and_tadpoles_grow_up() {
        let (mut srv, c) = pond();
        let at = [c[0], c[1] + 1, c[2]];
        srv.world.set(at, GAMA_TAMAGO, 0);
        srv.hatch_frogspawn(at);
        assert_eq!(srv.world.get(at).map(|x| x.0), Some(AIR));
        let tads: Vec<u32> = srv.mobs.iter().filter(|m| m.kind == mk::OTAMA).map(|m| m.id).collect();
        assert!((2..=5).contains(&tads.len()), "{} otamajakushi", tads.len());
        assert!(srv.mobs.iter().all(|m| m.age < 0.0));
        for m in srv.mobs.iter_mut() {
            m.vie.du = mk::BABY_TIME;
        }
        for _ in 0..10 {
            srv.tick_mobs();
        }
        let want = climate(srv.world.graine(), c[0], c[2]);
        for id in tads {
            let m = srv.mobs.iter().find(|m| m.id == id).expect("devenu gama");
            assert_eq!(m.kind, mk::GAMA);
            assert_eq!(m.pet.variant, want);
            assert_eq!(m.hp, 10.0);
        }
    }

    /// D9i : un gama qui porte son frai va le pondre sur la mare, et le frai sans eau dessous disparait.
    #[test]
    fn a_frog_lays_its_spawn_on_the_pond() {
        let (mut srv, c) = pond();
        let id = srv.next_drop;
        srv.spawn_mob(mk::GAMA, Vec3::new(c[0] as f64 + 6.5, 300.0, c[2] as f64 + 0.5), 0.0, 10.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().gama.pregnant = true;
        let mut laid = None;
        for _ in 0..600 {
            srv.tick_mobs();
            if !srv.mobs.iter().find(|m| m.id == id).unwrap().gama.pregnant {
                laid = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| [c[0] + dx, c[1] + 1, c[2] + dz])).find(|p| srv.world.get(*p).is_some_and(|(b, _)| b == GAMA_TAMAGO));
                break;
            }
        }
        let p = laid.expect("le frai est pondu sur la mare");
        assert_eq!(srv.world.get([p[0], p[1] - 1, p[2]]), Some((WATER, 0)));
        assert!(!shared::items::support_ok(GAMA_TAMAGO, GRASS));
        let mut rng = Rng::new(1);
        let silk = shared::ench::Ench::NONE.with(shared::ench::SILK_TOUCH, 1);
        assert!(shared::items::drops_with(GAMA_TAMAGO, 0, &mut rng, silk).is_empty(), "jamais au Toucher de soie");
    }

    /// G7 : le gama va au petit yogan-nuppeppo, lui lance sa langue et l'avale ; il en reste un gama-tōrō de sa robe.
    #[test]
    fn a_frog_eats_a_small_magma_cube() {
        let (mut srv, c) = pond();
        let frog = srv.next_drop;
        srv.spawn_mob(mk::GAMA, Vec3::new(c[0] as f64 - 6.5, 300.0, c[2] as f64 + 0.5), 0.0, 10.0);
        srv.mobs.iter_mut().find(|m| m.id == frog).unwrap().pet.variant = gv::COLD;
        let prey = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_NUPPE, Vec3::new(c[0] as f64 - 10.5, 300.0, c[2] as f64 + 4.5), 0.0, 1.0);
        let p = srv.mobs.iter_mut().find(|m| m.id == prey).unwrap();
        p.size = 1;
        p.hp = 1.0;
        for _ in 0..400 {
            if let Some(p) = srv.mobs.iter_mut().find(|m| m.id == prey) {
                // Il ne saute pas, pour l'attendre.
                p.vel.x = 0.0;
                p.vel.z = 0.0;
            }
            srv.tick_mobs();
            if !srv.mobs.iter().any(|m| m.id == prey && m.hp > 0.0) {
                break;
            }
        }
        assert!(!srv.mobs.iter().any(|m| m.id == prey && m.hp > 0.0), "avale");
        assert!(srv.tombes(shared::tsuika::GAMA_TORO as items::Id + 1) > 0, "un gama-tōrō vert");
        assert!(!srv.drops.iter().any(|d| d.stack.id == items::EMBER_CREAM));
        assert_eq!(eaten_loot(mk::NUPPEPPO, gv::WARM).first().map(|s| s.id), Some(items::MOCHI));
    }

    /// D9i : a terre, il saute vers le lotus ; il amortit 8 blocs de chute.
    #[test]
    fn a_frog_leaps_to_a_lotus() {
        let (mut srv, c) = pond();
        srv.world.set([c[0] - 2, c[1] + 1, c[2]], LOTUS, 0);
        let id = srv.next_drop;
        srv.spawn_mob(mk::GAMA, Vec3::new(c[0] as f64 - 5.5, 300.0, c[2] as f64 + 0.5), 0.0, 10.0);
        let mut up = false;
        for _ in 0..200 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            up |= m.vel.y > 3.0;
            if up && m.on_ground {
                break;
            }
        }
        assert!(up, "il a saute");
        assert_eq!(montures::fall_damage(mk::GAMA, 8.0, 1.0), 0.0);
        assert_eq!(montures::fall_damage(mk::GAMA, 10.0, 1.0), 2.0);
    }
}
