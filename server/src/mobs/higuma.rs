//! Le higuma, l'ours d'Hokkaido (PolarBear de Minecraft 26.3 : PolarBearMeleeAttackGoal,
//! PolarBearHurtByTargetGoal, PolarBearAttackPlayersGoal, PolarBearPanicGoal, FollowParentGoal) :
//! - 30 PV, 6 degats (4 en facile, 9 en difficile), 1,4 x 1,4, vitesse 0,25 ; 60 % de resistance au recul ; il nage
//!   aussi vite qu'il marche ;
//! - il nait dans les neiges, par 1 ou 2 : le second est toujours un ourson ; il ne s'accouple pas ;
//! - neutre : un adulte qui a un ourson a 8 blocs (4 de haut ou de bas) s'en prend aux joueurs a 10 blocs ; frappe,
//!   il s'en prend a son agresseur ; un ourson frappe (et pas tue) appelle les adultes a 20 blocs (10 de haut ou de
//!   bas) ; un adulte frappe pres d'un ourson, ceux a 10 blocs ;
//! - sa colere dure 20 a 39 secondes, et cesse quand il perd sa cible (a plus de 20 blocs) ;
//! - a deux portees de sa cible, il se dresse sur ses pattes arriere et gronde ; a portee, il frappe (une fois par
//!   seconde) et retombe sur ses quatre pattes ;
//! - l'ourson suit les adultes et fuit quand on le frappe (l'adulte, jamais) ;
//! - mort, il laisse 0 a 2 saba (trois fois sur quatre) ou sake, cuits s'il brule (un de plus au plus par niveau de
//!   Butin) ; 1 a 3 points d'experience ; l'ourson, rien.
use super::*;
use shared::mobs::higuma as st;

/// Les bruits du higuma (`sound::HIGUMA`) : il gronde, dresse.
pub const S_WARN: u8 = 0;

/// Ce qui fait d'un higuma un higuma.
#[derive(Clone, Debug, Default)]
pub(crate) struct Higuma {
    /// Le joueur qu'il poursuit, et les ticks de colere qui restent.
    pub(crate) anger: Option<u32>,
    pub(crate) anger_t: i32,
    /// Le kitsune qu'il chasse (NearestAttackableTargetGoal<Fox>).
    pub(crate) fox: Option<u32>,
    /// Dresse sur ses pattes arriere.
    pub(crate) standing: bool,
    pub(crate) shown: i16,
    /// Fige dans sa pose (la vitrine).
    pub(crate) still: bool,
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::HIGUMA).then(|| if m.higuma.standing { st::STANDING } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.higuma.shown).then(|| {
        m.higuma.shown = s;
        s
    })
}

/// Le butin : 0 a 2 saba (trois fois sur quatre) ou sake, cuits s'il brulait ; le Butin s'ajoute ensuite.
pub(super) fn loot(burning: bool, rng: &mut Rng) -> Vec<Stack> {
    let n = rng.range(0, 3);
    let id = match (rng.range(0, 4) < 3, burning) {
        (true, false) => items::RAW_FISH,
        (true, true) => items::COOKED_SABA,
        (false, false) => items::RAW_SAKE,
        (false, true) => items::COOKED_FISH,
    };
    if n > 0 {
        vec![Stack::new(id, n as u8)]
    } else {
        vec![]
    }
}

/// Le recul qu'il encaisse (60 % de resistance).
pub(crate) fn knock_taken(kind: shared::mobs::Espece) -> f64 {
    if kind == mk::HIGUMA {
        0.4
    } else if kind == mk::USHI_ONI {
        // L'ushi-oni ne recule qu'au quart (KNOCKBACK_RESISTANCE 0,75).
        0.25
    } else if matches!(kind, mk::YAMA_INOSHISHI | mk::TATARIGAMI) {
        // Les sangliers de Yomi : KNOCKBACK_RESISTANCE 0,6.
        0.4
    } else if matches!(kind, mk::NIO | mk::KURAONI) {
        // Le Nio et Kuraoni ne reculent jamais (KNOCKBACK_RESISTANCE 1).
        0.0
    } else {
        1.0
    }
}

/// Un ourson a 8 blocs alentour et 4 de haut ou de bas.
fn cub_near(scene: &compagnons::Scene, pos: Vec3) -> bool {
    scene.bodies.iter().any(|b| b.kind == mk::HIGUMA && b.baby && (b.pos.x - pos.x).abs() <= 8.0 && (b.pos.z - pos.z).abs() <= 8.0 && (b.pos.y - pos.y).abs() <= 4.0)
}

impl Server {
    /// Un joueur frappe un higuma : l'adulte s'en prend a lui ; un ourson frappe appelle les adultes a 20 blocs, un
    /// adulte frappe pres d'un ourson ceux a 10 blocs.
    pub(crate) fn higuma_struck(&mut self, mob_id: u32, player: u32) {
        let Some((pos, baby, alive)) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::HIGUMA).map(|m| (m.pos, m.age < 0.0, m.hp > 0.0)) else { return };
        let cub = self.mobs.iter().any(|m| m.kind == mk::HIGUMA && m.age < 0.0 && m.id != mob_id && (m.pos.x - pos.x).abs() <= 8.0 && (m.pos.z - pos.z).abs() <= 8.0 && (m.pos.y - pos.y).abs() <= 4.0);
        let (reach, up) = if baby { (20.0, 10.0) } else if cub { (10.0, 10.0) } else { (0.0, 0.0) };
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::HIGUMA && m.age >= 0.0 && m.hp > 0.0) {
            let called = alive && (m.pos.x - pos.x).abs() <= reach && (m.pos.z - pos.z).abs() <= reach && (m.pos.y - pos.y).abs() <= up;
            if m.id == mob_id || called {
                m.higuma.anger = Some(player);
                m.higuma.anger_t = 400 + self.rng.range(0, 380);
            }
        }
    }

    /// EPICUBE_DEMO=higuma : une plaine de neige devant le joueur, deux adultes (l'un fige, dresse) a plus de 10 blocs,
    /// et deux oursons.
    pub(crate) fn demo_higuma(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 => SNOW,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, baby, stand) in [(-3.0, 11.5, false, false), (3.0, 12.5, false, true), (-1.0, 9.5, true, false), (5.0, 10.0, true, false)] {
            let id = self.next_drop;
            self.spawn_mob(mk::HIGUMA, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 30.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI;
                m.higuma.standing = stand;
                m.higuma.still = stand;
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de higuma adulte. Renvoie sa vitesse voulue et son regard quand il poursuit quelqu'un.
    pub(super) fn higuma_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        if m.age < 0.0 {
            return None;
        }
        if m.higuma.still {
            return Some((Vec3::ZERO, None));
        }
        let b = &mut m.higuma;
        b.anger_t -= 1;
        if b.anger_t <= 0 {
            b.anger = None;
        }
        // Un ourson tout pres : il s'en prend au joueur le plus proche a 10 blocs.
        if b.anger.is_none() && cub_near(scene, m.pos) {
            let near = players.iter().filter(|q| !q.3 && q.1.distance(m.pos) < 10.0).min_by(|a, c| a.1.distance(m.pos).total_cmp(&c.1.distance(m.pos)));
            if let Some(q) = near {
                b.anger = Some(q.0);
                b.anger_t = 400 + self.rng.range(0, 380);
            }
        }
        let Some(pid) = m.higuma.anger else {
            m.higuma.standing = false;
            return self.higuma_hunt(m, scene, speed, paths, acts);
        };
        let Some(to) = players.iter().find(|q| q.0 == pid && !q.3).map(|q| q.1).filter(|q| q.distance(m.pos) < 20.0) else {
            m.higuma.anger = None;
            m.higuma.standing = false;
            return None;
        };
        let flat = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let (hw, _) = m.dims();
        let reach = hw + 1.0;
        let level = (to.y - m.pos.y).abs() < 2.0;
        if flat.length() < reach && level {
            if m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                m.higuma.standing = false;
                acts.push(Act::Hurt(pid, mk::melee(mk::HIGUMA), dir * 7.0 + Vec3::Y * 4.5, m.id));
            }
        } else if flat.length() < reach * 2.0 && level {
            // A deux portees : il se dresse et gronde, puis frappe.
            if !m.higuma.standing && m.atk_cd <= 0.5 {
                m.higuma.standing = true;
                self.sound(cell(m.pos), shared::proto::sound::HIGUMA, S_WARN);
            }
        } else {
            m.higuma.standing = false;
        }
        Some((steer(&self.srv.world, m, to, speed * mk::pace(1.25), self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)))
    }

    /// Sans joueur a poursuivre, l'adulte chasse le kitsune : une chance sur dix par tick de choisir le plus proche
    /// a 20 blocs ; a portee, il le frappe une fois par seconde.
    fn higuma_hunt(&mut self, m: &mut Mob, scene: &compagnons::Scene, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let range = mk::follow_range(m.kind);
        if m.higuma.fox.is_some_and(|f| scene.body(f).is_none_or(|b| b.pos.distance(m.pos) > range)) {
            m.higuma.fox = None;
        }
        if m.higuma.fox.is_none() && self.rng.range(0, 10) == 0 {
            m.higuma.fox = scene.bodies.iter().filter(|b| b.kind == mk::KITSUNE && b.pos.distance(m.pos) <= range).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos))).map(|b| b.id);
        }
        let b = m.higuma.fox.and_then(|f| scene.body(f))?;
        let flat = Vec3::new(b.pos.x - m.pos.x, 0.0, b.pos.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let reach = m.dims().0 + b.hw + 0.83;
        if flat.length() < reach && (b.pos.y - m.pos.y).abs() < 2.0 && m.atk_cd <= 0.0 {
            m.atk_cd = 1.0;
            acts.push(Act::Bite(b.id, mk::melee(mk::HIGUMA), dir, m.id));
        }
        Some((steer(&self.srv.world, m, b.pos, speed * mk::pace(1.25), self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn snowfield() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -20..=20 {
            for dx in -20..=20 {
                srv.world.set([8 + dx, 299, 8 + dz], SNOW, 0);
                for dy in 0..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn bear(srv: &mut Server, at: Vec3, baby: bool) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::HIGUMA, at, if baby { -mk::BABY_TIME } else { 0.0 }, 30.0);
        id
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("le higuma")
    }

    /// D9h : un adulte seul laisse passer le joueur ; avec un ourson tout pres, il se dresse, gronde et frappe.
    #[test]
    fn a_bear_with_a_cub_mauls_the_player() {
        let (mut srv, at) = snowfield();
        let a = bear(&mut srv, at, false);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 6.0, at.y, at.z]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert_eq!(srv.clients[&1].hp, 20.0, "seul, il est neutre");
        assert!(mob(&srv, a).higuma.anger.is_none());
        // Il a pu s'eloigner en flanant (le champ de neige est suspendu) : il revient pres de l'endroit de l'ourson.
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == a) {
            (m.pos, m.vel) = (at, Vec3::ZERO);
        }
        bear(&mut srv, at + Vec3::new(-2.0, 0.0, 0.0), true);
        let mut stood = false;
        let mut hit = false;
        for _ in 0..400 {
            srv.tick_mobs();
            stood |= mob(&srv, a).higuma.shown & st::STANDING != 0;
            if srv.clients[&1].hp < 20.0 {
                hit = true;
                break;
            }
        }
        assert!(hit, "il frappe ({})", mob(&srv, a).pos);
        assert!(stood, "il s'est dresse");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::HIGUMA, pitch: S_WARN, .. })));
    }

    /// D9h : un ourson frappe appelle les adultes a 20 blocs, pas au-dela ; un adulte frappe seul ne se fache que lui.
    #[test]
    fn a_struck_cub_calls_the_adults() {
        let (mut srv, at) = snowfield();
        let cub = bear(&mut srv, at, true);
        let near = bear(&mut srv, at + Vec3::new(15.0, 0.0, 0.0), false);
        let far = bear(&mut srv, at + Vec3::new(-19.0, 0.0, 12.0), false);
        let other = bear(&mut srv, at + Vec3::new(0.0, 0.0, 30.0), false);
        srv.higuma_struck(cub, 1);
        assert_eq!(mob(&srv, near).higuma.anger, Some(1));
        assert_eq!(mob(&srv, far).higuma.anger, Some(1));
        assert_eq!(mob(&srv, other).higuma.anger, None);
        assert_eq!(mob(&srv, cub).higuma.anger, None, "l'ourson ne s'en prend a personne");
        srv.higuma_struck(other, 2);
        assert_eq!(mob(&srv, other).higuma.anger, Some(2));
        assert_eq!(mob(&srv, near).higuma.anger, Some(1));
        let t = mob(&srv, other).higuma.anger_t;
        assert!((400..780).contains(&t), "20 a 39 secondes de colere");
    }

    /// D9h : son butin, du poisson, cuit s'il brule.
    #[test]
    fn the_bear_drops_fish() {
        let mut rng = Rng::new(3);
        let (mut saba, mut sake, mut none) = (0, 0, 0);
        for _ in 0..4000 {
            match loot(false, &mut rng).first().map(|s| s.id) {
                Some(items::RAW_FISH) => saba += 1,
                Some(items::RAW_SAKE) => sake += 1,
                None => none += 1,
                _ => panic!("autre chose"),
            }
        }
        assert!(saba > 2 * sake && sake > 0 && none > 1000, "{saba} {sake} {none}");
        assert!(loot(true, &mut rng).iter().chain(loot(true, &mut rng).iter()).all(|s| matches!(s.id, items::COOKED_SABA | items::COOKED_FISH)));
        assert_eq!(knock_taken(mk::HIGUMA), 0.4);
    }
}
