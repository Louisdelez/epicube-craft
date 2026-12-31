//! L'umigame, la tortue de mer (Turtle de Minecraft 26.3 : TurtleGoHomeGoal, TurtleLayEggGoal, TurtleBreedGoal,
//! TurtleGoToWaterGoal, TurtleTravelGoal, TurtleEggBlock) :
//! - 30 PV, 1,2 x 0,4 ; lente a terre, vive dans l'eau, ou elle ne remonte pas a la surface et ne se noie pas ;
//! - elle nait sur le sable des plages (par 2 a 5, un petit sur vingt) et retient sa plage natale, sa maison ;
//! - l'amamo l'attire (a 1,1 de son pas) et la fait s'accoupler : pas de petit, mais l'une des deux porte ses
//!   oeufs ; elle rentre chez elle, cherche a 9 blocs de sa maison un sable libre au-dessus, y creuse 200 ticks et
//!   y pond un a quatre oeufs ;
//! - loin de chez elle (a plus de 64 blocs), une chance sur 700 par tick de rentrer, jusqu'a 7 blocs de sa maison ;
//! - a terre, elle cherche l'eau a 16 blocs ; dans l'eau, elle file vers un point au hasard a 16 blocs ;
//! - les oeufs se fendent deux fois puis eclosent, sur le sable seulement : a chaque tick aleatoire avant l'aube
//!   (de 21 062 a 21 904), une chance sur 500 le reste du temps ; chaque oeuf donne un petit dont la maison est la ;
//! - qui se pose sur des oeufs en ecrase un une fois sur trois, qui y marche une fois sur cent par tick (pas en se
//!   baissant ; une creature seulement si la regle des degats des creatures le permet ; jamais une umigame) ;
//! - le petit qui grandit laisse une ecaille ; morte, elle laisse 0 a 2 amamo (un de plus par niveau de Butin) ;
//!   1 a 3 points d'experience.
use super::*;
use shared::mobs::umigame as st;
use shared::umigame as egg;

/// Les bruits de l'umigame et de ses oeufs (`sound::UMIGAME`).
pub const S_LAY: u8 = 0;
pub const S_CRACK: u8 = 1;
pub const S_HATCH: u8 = 2;
pub const S_BREAK: u8 = 3;
pub const S_DIG: u8 = 4;
/// Elle creuse 200 ticks avant de pondre.
const LAY_TICKS: i32 = 200;
/// Elle pond a 9 blocs de sa maison au plus ; elle s'arrete de rentrer a 7 ; elle rentre de plus de 64.
const NEST_RANGE: f64 = 9.0;
const HOME_NEAR: f64 = 7.0;
const HOME_FAR: f64 = 64.0;
/// Son pas dans l'eau, en parts de son pas a terre.
pub(super) const SWIM: f64 = 3.0;
/// L'heure ou les oeufs se fendent a chaque tick aleatoire (21 062 a 21 904 ticks d'un jour de 24 000).
const DAWN: std::ops::Range<f64> = (21_062.0 / 24_000.0)..(21_904.0 / 24_000.0);

/// Ce qui fait d'une umigame une tortue.
#[derive(Clone, Debug, Default)]
pub(crate) struct Umigame {
    /// Sa plage natale.
    pub(crate) home: Vec3,
    /// Elle porte ses oeufs.
    pub(crate) egg: bool,
    /// Elle rentre chez elle.
    going_home: bool,
    /// Le sable ou elle pond, et les ticks passes a creuser.
    nest: Option<[i32; 3]>,
    dig: i32,
    /// L'eau qu'elle cherche a terre, le point ou elle file dans l'eau, et les ticks avant d'en choisir d'autres.
    goal: Option<Vec3>,
    goal_cd: i32,
    goal_t: i32,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Umigame: home, nest, goal);

impl Umigame {
    pub(crate) fn at_home(home: Vec3) -> Self {
        Umigame { home, ..Default::default() }
    }
}

/// Le butin d'une umigame : 0 a 2 amamo, un de plus au plus par niveau de Butin.
pub(super) fn loot(looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let n = rng.range(0, 3) + rng.range(0, looting + 1);
    if n > 0 {
        vec![Stack::new(AMAMO, n as u8)]
    } else {
        vec![]
    }
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::UMIGAME).then(|| if m.umigame.egg { st::EGG } else { 0 } | if m.umigame.dig > 0 { st::DIGGING } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.umigame.shown).then(|| {
        m.umigame.shown = s;
        s
    })
}

/// Le sable : la ou les oeufs eclosent et ou elle pond.
fn sandy(b: B) -> bool {
    matches!(b, SAND | AKASUNA)
}

impl Server {
    fn at(&self, p: [i32; 3]) -> (B, u8) {
        self.world.get(p).unwrap_or((AIR, 0))
    }

    fn wet(&self, pos: Vec3) -> bool {
        self.world.water(cell(pos + Vec3::Y * 0.2))
    }

    /// Un sable ou pondre : du sable, libre au-dessus.
    fn nest_ok(&self, p: [i32; 3]) -> bool {
        sandy(self.at(p).0) && self.at([p[0], p[1] + 1, p[2]]).0 == AIR
    }

    /// Le sable libre le plus proche, a 9 blocs de la maison et a 2 de haut ou de bas.
    fn find_nest(&self, pos: Vec3, home: Vec3) -> Option<[i32; 3]> {
        let c = cell(pos);
        let mut best: Option<([i32; 3], f64)> = None;
        for dy in -2..=1 {
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5);
                    if Vec3::new(at.x - home.x, 0.0, at.z - home.z).length() > NEST_RANGE || !self.nest_ok(p) {
                        continue;
                    }
                    let d = at.distance(pos);
                    if best.is_none_or(|b| d < b.1) {
                        best = Some((p, d));
                    }
                }
            }
        }
        best.map(|b| b.0)
    }

    /// L'eau la plus proche, a 16 blocs alentour et 3 de haut ou de bas.
    fn near_water(&self, pos: Vec3) -> Option<Vec3> {
        let c = cell(pos);
        let mut best: Option<(Vec3, f64)> = None;
        for dy in -3..=3 {
            for dz in -16..=16 {
                for dx in -16..=16 {
                    let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if self.at(p).0 != WATER {
                        continue;
                    }
                    let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
                    let d = at.distance(pos);
                    if best.is_none_or(|b| d < b.1) {
                        best = Some((at, d));
                    }
                }
            }
        }
        best.map(|b| b.0)
    }

    /// Les oeufs au tick aleatoire : sur le sable, ils se fendent (toujours avant l'aube, une fois sur 500 sinon),
    /// puis eclosent en autant de petits.
    pub(crate) fn tick_turtle_egg(&mut self, p: [i32; 3], _m: u8) {
        if !sandy(self.at([p[0], p[1] - 1, p[2]]).0) {
            return;
        }
        // Cinquante-cinq jours sous le sable, en trois ages.
        for _ in 0..self.crans(shared::temps::OEUF_DE_TORTUE, 3) {
            match self.at(p) {
                (UMIGAME_TAMAGO, m) => self.oeuf_de_tortue_craque(p, m),
                _ => return,
            }
        }
    }

    pub(crate) fn oeuf_de_tortue_craque(&mut self, p: [i32; 3], m: u8) {
        let h = egg::hatch(m);
        if h < egg::HATCH_MAX {
            self.world.set(p, UMIGAME_TAMAGO, egg::meta(egg::eggs(m), h + 1));
            self.sound(p, shared::proto::sound::UMIGAME, S_CRACK);
            return;
        }
        self.world.set(p, AIR, 0);
        self.sound(p, shared::proto::sound::UMIGAME, S_HATCH);
        let home = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        for k in 0..egg::eggs(m) {
            let id = self.next_drop;
            let at = home + Vec3::new(0.3 * k as f64 - 0.45, 0.0, 0.0);
            self.spawn_mob(mk::UMIGAME, at, -mk::BABY_TIME, mk::max_hp(mk::UMIGAME));
            if let Some(b) = self.mobs.iter_mut().find(|b| b.id == id) {
                b.umigame.home = home;
            }
        }
    }

    /// Quelqu'un se tient sur des oeufs (`fall` : il vient de s'y poser) : un oeuf s'ecrase une fois sur cent par
    /// tick, une fois sur trois a la chute. `player` : un joueur (il les ecrase toujours) ; sinon une creature, si la
    /// regle des degats des creatures le permet.
    pub(crate) fn step_on_eggs(&mut self, p: [i32; 3], fall: bool, player: bool) {
        let Some((UMIGAME_TAMAGO, m)) = self.world.get(p) else { return };
        if !player && !self.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        if self.rng.range(0, if fall { 3 } else { 100 }) != 0 {
            return;
        }
        let n = egg::eggs(m);
        if n > 1 {
            self.world.set(p, UMIGAME_TAMAGO, egg::meta(n - 1, egg::hatch(m)));
        } else {
            self.world.set(p, AIR, 0);
        }
        self.sound(p, shared::proto::sound::UMIGAME, S_BREAK);
    }

    /// EPICUBE_DEMO=umigame : une plage devant le joueur, quatre umigame (dont une qui porte ses oeufs) et un
    /// petit, des nids de un a quatre oeufs a chaque degre, de l'amamo dans l'eau.
    pub(crate) fn demo_umigame(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 1, self.spawn[2].floor() as i32 + 3];
        for dz in -1..12 {
            for dx in -8i32..=8 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                let sea = dz >= 6;
                for dy in -3..=4 {
                    let b = match (sea, dy) {
                        (_, -3) => STONE,
                        (true, -2) => SAND,
                        (true, -1 | 0) => WATER,
                        (false, ..=0) => SAND,
                        _ => AIR,
                    };
                    self.world.set([o[0] + dx, o[1] + dy, o[2] + dz], b, 0);
                }
                if sea && (dx + dz) % 3 == 0 {
                    let tall = (dx * 7 + dz) % 4 == 0;
                    self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], WATER, if tall { AMAMO_LOW } else { AMAMO_SHORT });
                    if tall {
                        self.world.set([o[0] + dx, o[1], o[2] + dz], WATER, AMAMO_HIGH);
                    }
                }
            }
        }
        for (k, (n, h)) in [(1, 0), (2, 1), (3, 2), (4, 0)].into_iter().enumerate() {
            self.world.set([o[0] - 4 + 2 * k as i32, o[1] + 1, o[2] + 1], UMIGAME_TAMAGO, egg::meta(n, h));
        }
        let home = Vec3::new(o[0] as f64 + 0.5, o[1] as f64 + 1.0, o[2] as f64 + 0.5);
        for (k, (dx, dz, baby, eggs)) in [(-3.0, 3.5, false, false), (0.0, 3.5, false, true), (3.0, 3.5, false, false), (1.5, 2.5, true, false), (-1.0, 8.0, false, false)].into_iter().enumerate() {
            let id = self.next_drop;
            let at = Vec3::new(o[0] as f64 + 0.5 + dx, o[1] as f64 + if k == 4 { 0.0 } else { 1.0 }, o[2] as f64 + dz);
            self.spawn_mob(mk::UMIGAME, at, if baby { -mk::BABY_TIME } else { 0.0 }, mk::max_hp(mk::UMIGAME));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.umigame = Umigame { egg: eggs, ..Umigame::at_home(home) };
                m.yaw = std::f64::consts::PI;
                m.umigame.goal_cd = 100_000;
            }
        }
        self.world.updates.clear();
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'umigame. Renvoie sa vitesse voulue (avec sa part verticale, dans l'eau) et son regard quand l'un
    /// de ses buts l'emporte ; `busy` : un partenaire ou l'amamo tenu l'appellent.
    pub(super) fn umigame_step(&mut self, m: &mut Mob, speed: f64, paths: &mut u32, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        let wet = self.wet(m.pos);
        let home = m.umigame.home;
        let flat_home = Vec3::new(home.x - m.pos.x, 0.0, home.z - m.pos.z).length();
        // Elle porte ses oeufs : pres de chez elle, elle cherche un sable, y va et y creuse.
        if m.umigame.egg && m.age >= 0.0 {
            if flat_home < NEST_RANGE && !wet {
                if m.umigame.nest.is_none_or(|p| !self.nest_ok(p)) {
                    m.umigame.nest = self.find_nest(m.pos, home);
                }
                if let Some(p) = m.umigame.nest {
                    let goal = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5);
                    if Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z).length() < 0.8 && (m.pos.y - goal.y).abs() < 1.0 {
                        let u = &mut m.umigame;
                        u.dig += 1;
                        if u.dig % 20 == 1 {
                            self.sound(cell(m.pos), shared::proto::sound::UMIGAME, S_DIG);
                        }
                        if u.dig > LAY_TICKS {
                            u.dig = 0;
                            u.egg = false;
                            u.nest = None;
                            m.love = 0.0;
                            m.breed_cd = m.breed_cd.max(30.0);
                            let n = 1 + self.rng.range(0, 4) as u8;
                            let at = [p[0], p[1] + 1, p[2]];
                            self.poser(at, UMIGAME_TAMAGO, egg::meta(n, 0));
                            self.sound(at, shared::proto::sound::UMIGAME, S_LAY);
                        }
                        return Some((Vec3::ZERO, None));
                    }
                    m.umigame.dig = 0;
                    return Some((steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths), None));
                }
            }
            m.umigame.dig = 0;
            return Some(self.toward(m, home, speed, wet, paths));
        }
        m.umigame.dig = 0;
        if busy {
            return None;
        }
        // Loin de chez elle, il lui prend parfois de rentrer.
        let u = &mut m.umigame;
        if !u.going_home && m.age >= 0.0 && flat_home > HOME_FAR && self.rng.range(0, 700) == 0 {
            u.going_home = true;
        }
        if u.going_home {
            if flat_home < HOME_NEAR {
                u.going_home = false;
            } else {
                return Some(self.toward(m, home, speed, wet, paths));
            }
        }
        // A terre, l'eau la plus proche ; dans l'eau, un point au hasard.
        let u = &mut m.umigame;
        u.goal_t += 1;
        u.goal_cd -= 1;
        if u.goal.is_some_and(|g| g.distance(m.pos) < 1.2 || u.goal_t > 1200 || (!wet && self.at(cell(g)).0 != WATER)) {
            u.goal = None;
        }
        if u.goal.is_some_and(|_| wet) && m.umigame.goal_t > 0 && !self.wet(m.umigame.goal.unwrap_or(m.pos)) {
            m.umigame.goal = None;
        }
        if m.umigame.goal.is_none() && m.umigame.goal_cd <= 0 {
            m.umigame.goal_cd = if wet { 100 + self.rng.range(0, 100) } else { 200 + self.rng.range(0, 200) };
            m.umigame.goal_t = 0;
            m.umigame.goal = if wet { self.swim_spot(m.pos) } else { self.near_water(m.pos) };
        }
        let goal = m.umigame.goal?;
        Some(self.toward(m, goal, speed, wet, paths))
    }

    /// Aller vers `goal` : a la nage tout droit (en montant ou descendant), a pied par le chemin.
    fn toward(&mut self, m: &mut Mob, goal: Vec3, speed: f64, wet: bool, paths: &mut u32) -> (Vec3, Option<Vec3>) {
        if wet {
            let d = (goal - m.pos).normalize_or_zero();
            let flat = Vec3::new(d.x, 0.0, d.z).normalize_or_zero();
            let pace = speed * SWIM * if m.age < 0.0 { 0.5 } else { 1.0 };
            (Vec3::new(d.x, d.y.clamp(-0.5, 0.5), d.z) * pace, (flat.length_squared() > 0.0).then_some(flat))
        } else {
            (steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths), None)
        }
    }

    /// Un point d'eau au hasard, a 16 blocs alentour et 3 de haut ou de bas (dix essais).
    fn swim_spot(&mut self, pos: Vec3) -> Option<Vec3> {
        let c = cell(pos);
        (0..10).find_map(|_| {
            let p = [c[0] + self.rng.range(-16, 17), c[1] + self.rng.range(-3, 4), c[2] + self.rng.range(-16, 17)];
            (self.at(p).0 == WATER).then(|| Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.3, p[2] as f64 + 0.5))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn beach() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -10..=10 {
            for dx in -10..=10 {
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                srv.world.set([8 + dx, 300, 8 + dz], SAND, 0);
                for dy in 1..=12 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn turtles(srv: &Server) -> Vec<&Mob> {
        srv.mobs.iter().filter(|m| m.kind == mk::UMIGAME).collect()
    }

    #[test]
    fn eggs_crack_and_hatch_on_sand_only() {
        let (mut srv, c) = beach();
        srv.world.set(c, UMIGAME_TAMAGO, egg::meta(3, 0));
        // Ils se fendent d'age en age, en deux mois ou presque.
        srv.temps.hasard = Some(shared::temps::JOUR);
        let (mut jours, mut age) = (0, 0);
        while let Some((UMIGAME_TAMAGO, m)) = srv.world.get(c) {
            assert!(egg::hatch(m) >= age && egg::eggs(m) == 3);
            age = egg::hatch(m);
            srv.tick_turtle_egg(c, m);
            jours += 1;
        }
        assert!((10..=200).contains(&jours), "{jours} jours");
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
        let babies = turtles(&srv);
        assert_eq!(babies.len(), 3);
        assert!(babies.iter().all(|b| b.age < 0.0 && b.umigame.home.distance(Vec3::new(8.5, 301.0, 8.5)) < 1e-9));
        // D'une minute a l'autre, presque jamais ; sur la pierre, jamais.
        srv.temps.hasard = Some(shared::temps::COUP);
        let q = [c[0] + 2, c[1], c[2]];
        srv.world.set(q, UMIGAME_TAMAGO, egg::meta(1, 0));
        let cracked = (0..100).filter(|_| {
            srv.world.set(q, UMIGAME_TAMAGO, egg::meta(1, 0));
            srv.tick_turtle_egg(q, egg::meta(1, 0));
            srv.world.get(q) != Some((UMIGAME_TAMAGO, egg::meta(1, 0)))
        }).count();
        assert!(cracked <= 3, "{cracked}");
        srv.temps.hasard = Some(1e9);
        srv.world.set([q[0], q[1] - 1, q[2]], STONE, 0);
        srv.world.set(q, UMIGAME_TAMAGO, egg::meta(1, 0));
        srv.tick_turtle_egg(q, egg::meta(1, 0));
        assert_eq!(srv.world.get(q), Some((UMIGAME_TAMAGO, egg::meta(1, 0))));
    }

    #[test]
    fn eggs_are_trampled() {
        let (mut srv, c) = beach();
        srv.world.set(c, UMIGAME_TAMAGO, egg::meta(4, 1));
        for _ in 0..30 {
            srv.step_on_eggs(c, true, true);
        }
        let left = srv.world.get(c).map_or(0, |(b, m)| if b == UMIGAME_TAMAGO { egg::eggs(m) } else { 0 });
        assert!(left < 4, "a la chute, un oeuf sur trois s'ecrase");
        // Les creatures ne les ecrasent pas sans la regle des degats des creatures.
        srv.game.set(shared::gamerules::MOB_GRIEFING, "faux").unwrap();
        srv.world.set(c, UMIGAME_TAMAGO, egg::meta(4, 1));
        for _ in 0..60 {
            srv.step_on_eggs(c, true, false);
        }
        assert_eq!(srv.world.get(c), Some((UMIGAME_TAMAGO, egg::meta(4, 1))));
        // Seul le Toucher de soie les rend, tous ensemble.
        let mut rng = Rng::new(3);
        assert!(shared::items::drops(UMIGAME_TAMAGO, egg::meta(3, 0), &mut rng).is_empty());
        let silk = shared::ench::Ench::NONE.with(shared::ench::SILK_TOUCH, 1);
        assert_eq!(shared::items::drops_with(UMIGAME_TAMAGO, egg::meta(3, 0), &mut rng, silk), vec![Stack::new(UMIGAME_TAMAGO, 3)]);
    }

    #[test]
    fn a_turtle_with_eggs_goes_home_and_lays() {
        let (mut srv, c) = beach();
        let home = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let id = srv.next_drop;
        srv.spawn_mob(mk::UMIGAME, home + Vec3::new(6.0, 0.0, 0.0), 0.0, 30.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
            m.umigame = Umigame { egg: true, ..Umigame::at_home(home) };
        }
        for _ in 0..600 {
            srv.tick_mobs();
            if srv.mobs.iter().any(|m| m.id == id && !m.umigame.egg) {
                break;
            }
        }
        assert!(srv.mobs.iter().any(|m| m.id == id && !m.umigame.egg), "elle a pondu");
        let nests: Vec<u8> = (-9..=9).flat_map(|dz| (-9..=9).map(move |dx| [c[0] + dx, c[1], c[2] + dz])).filter_map(|p| srv.world.get(p).filter(|x| x.0 == UMIGAME_TAMAGO).map(|x| egg::eggs(x.1))).collect();
        assert_eq!(nests.len(), 1);
        assert!((1..=4).contains(&nests[0]));
    }

    #[test]
    fn breeding_gives_eggs_not_babies() {
        let (mut srv, c) = beach();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        srv.spawn_mob(mk::UMIGAME, at, 0.0, 30.0);
        srv.spawn_mob(mk::UMIGAME, at + Vec3::new(1.0, 0.0, 0.0), 0.0, 30.0);
        for m in srv.mobs.iter_mut() {
            m.love = 30.0;
        }
        for _ in 0..4 {
            srv.breed_cycle();
        }
        assert_eq!(turtles(&srv).len(), 2, "pas de petit");
        assert_eq!(turtles(&srv).iter().filter(|m| m.umigame.egg).count(), 1, "l'une porte ses oeufs");
        // Le petit qui grandit laisse une ecaille ; la carapace de kappa se fait de cinq.
        let s = shared::items::UMIGAME_UROKO;
        let g = [Some(s), Some(s), Some(s), Some(s), None, Some(s), None, None, None];
        let g: Vec<Slot> = g.iter().map(|s| s.map(|id| Stack::new(id, 1))).collect();
        assert_eq!(shared::craft::result(&g).map(|st| st.id), Some(shared::items::KAPPA_SHELL));
        assert_eq!(shared::items::max_dur(shared::items::KAPPA_SHELL), 275);
        assert_eq!(shared::items::armor_points(shared::items::KAPPA_SHELL), 2.0);
        assert_eq!(shared::items::wear_slot(shared::items::KAPPA_SHELL), Some(shared::items::HEAD));
        assert_eq!(shared::ench::enchantability(shared::items::KAPPA_SHELL), 9);
    }
}
