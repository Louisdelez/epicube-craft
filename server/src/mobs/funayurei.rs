//! Le funayurei, le fantome des noyes (Drowned de Minecraft 26.3) : un oni de l'eau (la classe Zombie) qui
//! - nait avec une lance yari une fois sur seize (6,25 %), une canne a peche (3,75 %), jamais d'armure, et une fois
//!   sur trente-trois une coquille d'omugai qui tombe toujours a sa mort (populateDefaultEquipmentSlots,
//!   finalizeSpawn) ; il ne lache jamais son yari que pour un yari moins use, et ne prend jamais de coquille ;
//! - ne s'en prend, de jour, qu'a qui est dans l'eau ; la nuit, a tous (okTarget) ;
//! - nage vers sa cible quand elle est dans l'eau, sinon coule et marche au fond (wantsToSwim) ;
//! - arme d'un yari, le lance a 10 blocs toutes les deux secondes, sans plus s'approcher des qu'il voit sa cible
//!   depuis un quart de seconde (DrownedTridentAttackGoal) : 8 de degats, a la vitesse d'une fleche ;
//! - de jour, hors de l'eau, retourne a l'eau (dix essais a 10 blocs) ; la nuit, remonte vers la surface puis va a
//!   la plage la plus proche (8 blocs) (DrownedGoToWaterGoal, DrownedSwimUpGoal, DrownedGoToBeachGoal) ;
//! - nait dans l'eau profonde (5 blocs sous la mer), dans le noir, une fois sur quarante ; ses renforts de meme ;
//! - laisse de la chair putride, et une fois sur neuf environ (11 %, 2 % de plus par niveau de Butin) un lingot
//!   d'akagane quand un joueur l'abat.
use super::*;

/// La portee de son lancer (RangedAttackGoal : 10 blocs) et son rythme (40 ticks).
const THROW_RANGE: f64 = 10.0;
const THROW_TICKS: i32 = 40;

/// Ce que porte le funayurei de plus qu'un oni.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Funa {
    /// La coquille d'omugai dans l'autre main : elle tombe toujours.
    pub(crate) shell: bool,
    /// Le tir : depuis combien de ticks il voit sa cible, et le compte avant le prochain lancer (None : pas commence).
    pub(crate) see: i32,
    pub(crate) throw: Option<i32>,
    /// L'eau ou la plage qu'il rejoint, et l'attente avant d'en chercher une autre.
    pub(crate) goal: Option<Vec3>,
    pub(crate) goal_cd: i32,
}
crate::coutures::suit!(Funa: goal);

/// Le niveau de la mer : il remonte jusqu'a 2 blocs dessous, va a la plage depuis 3 blocs dessous.
fn sea(w: &crate::world::World) -> f64 {
    w.graine().sea() as f64
}

impl Server {
    /// Le yari (10 sur 16) ou la canne a peche (6 sur 16), une fois sur dix (Drowned.populateDefaultEquipmentSlots).
    pub(super) fn funa_weapon(&mut self) -> Option<Stack> {
        if self.rng.d() > 0.9 {
            let i = self.rng.range(0, 16);
            Some(Stack::new(if i < 10 { items::YARI } else { items::FISHING_ROD }, 1))
        } else {
            None
        }
    }

    /// Un corps de hauteur `h` est dans l'eau (aux pieds ou aux yeux).
    pub(crate) fn wet_body(&self, at: Vec3, h: f64) -> bool {
        [0.1, h * 0.85].iter().any(|dy| self.world.get(cell(at + Vec3::Y * *dy)).is_some_and(|(b, _)| b == WATER))
    }

    /// Drowned.okTarget : de jour, il ne s'en prend qu'a qui est dans l'eau.
    pub(super) fn funa_ok(&self, day: bool, at: Vec3) -> bool {
        !day || self.wet_body(at, 1.8)
    }

    /// Drowned.checkDrownedSpawnRules : de l'eau la et dessous, le noir, une fois sur quarante, et 5 blocs au moins
    /// sous la mer.
    pub(crate) fn funa_spawn_rule(&mut self, p: [i32; 3]) -> bool {
        let wet = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == WATER);
        if !wet(p) || !wet([p[0], p[1] - 1, p[2]]) {
            return false;
        }
        let (hw, h) = mk::size(mk::FUNAYUREI);
        let pos = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        if overlaps(&self.world, pos, hw, h) || !self.dark_enough(p) {
            return false;
        }
        self.rng.range(0, 40) == 0 && (p[1] as f64) < sea(&self.world) - 5.0
    }
}

/// Drowned.canReplaceCurrentItem : jamais la coquille ; son yari, seulement pour un yari moins use ; un yari avant
/// tout le reste.
pub(crate) fn better_for_funa(new: &Stack, cur: Option<&Stack>) -> Option<bool> {
    if new.id == items::OMUGAI_KARA {
        return Some(false);
    }
    match cur {
        Some(c) if c.id == items::YARI => Some(new.id == items::YARI && new.dur > c.dur),
        _ if new.id == items::YARI => Some(true),
        _ => None,
    }
}

impl crate::tour::Tour<'_> {
    /// Vers sa cible : a la nage si elle est dans l'eau et lui aussi (wantsToSwim), sinon a pied, au fond.
    pub(super) fn funa_move(&mut self, m: &mut Mob, ppos: Vec3, speed: f64, paths: &mut u32) -> Vec3 {
        let (_, h) = m.dims();
        if self.wet_body(m.pos, h) && self.wet_body(ppos, 1.8) {
            m.path.clear();
            return (ppos + Vec3::Y * 0.5 - m.pos).normalize_or_zero() * speed;
        }
        steer(&self.srv.world, m, ppos, speed, self.srv.rules.difficulty, &mut self.rng, paths)
    }

    /// DrownedTridentAttackGoal (RangedAttackGoal 1,0, 40, 10) : il approche tant qu'il est a plus de 10 blocs ou ne
    /// voit pas sa cible depuis 5 ticks, et lance son yari tous les 40 ticks s'il la voit. Renvoie sa vitesse voulue.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn funa_throw(&mut self, m: &mut Mob, ppos: Vec3, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Vec3 {
        let (_, h) = m.dims();
        let eye = m.pos + Vec3::Y * h * 0.85;
        let seen = shared::path::sees(&self.srv.world, eye, ppos + Vec3::Y * 1.62);
        m.funa.see = if seen { m.funa.see + 1 } else { 0 };
        let d = m.pos.distance(ppos);
        let want = if d <= THROW_RANGE && m.funa.see >= 5 {
            m.path.clear();
            Vec3::ZERO
        } else {
            self.funa_move(m, ppos, speed, paths)
        };
        let t = m.funa.throw.unwrap_or(-1) - 1;
        m.funa.throw = Some(if t == 0 {
            if seen {
                // Le yari part des yeux, vise le tiers de la hauteur, a la vitesse ou un bras le jette.
                let from = eye - Vec3::Y * 0.1;
                let elan = shared::jet::bras(shared::jet::de(2).map_or(2.0, |j| j.kg));
                let aim = shared::jet::vise(2, from, ppos + Vec3::Y * 0.6, elan);
                let spread = 0.0172275 * (14.0 - difficulty as f64 * 4.0).max(0.0);
                let noise = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * spread;
                acts.push(Act::Lance(from, (aim + noise).normalize_or_zero() * elan, m.id));
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::BETE, pitch: shared::proto::sound::BETE_FUNAYUREI_LANCE }));
                THROW_TICKS
            } else {
                0
            }
        } else if t < 0 {
            THROW_TICKS
        } else {
            t
        });
        want
    }

    /// Sans cible : de jour, hors de l'eau, il y retourne ; la nuit, dans l'eau, il remonte puis va a la plage.
    pub(super) fn funa_idle(&mut self, m: &mut Mob, speed: f64, day: bool, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let (hw, h) = m.dims();
        let wet = self.wet_body(m.pos, h);
        let reached = m.funa.goal.is_some_and(|g| Vec3::new(g.x - m.pos.x, 0.0, g.z - m.pos.z).length() < 1.0 && m.pos.y > g.y - 0.5 && m.pos.y < g.y + 1.5);
        if reached {
            m.funa.goal = None;
        }
        m.funa.goal_cd -= 1;
        if day {
            // DrownedGoToWaterGoal : dix essais, a 10 blocs autour, de 5 dessous a 2 dessus.
            if wet {
                m.funa.goal = None;
                return None;
            }
            if m.funa.goal.is_none() && m.funa.goal_cd <= 0 {
                m.funa.goal_cd = 20;
                let c = cell(m.pos);
                for _ in 0..10 {
                    let p = [c[0] + self.rng.range(0, 20) - 10, c[1] + 2 - self.rng.range(0, 8), c[2] + self.rng.range(0, 20) - 10];
                    if self.srv.world.get(p).is_some_and(|(b, _)| b == WATER) {
                        m.funa.goal = Some(Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5));
                        break;
                    }
                }
            }
            let g = m.funa.goal?;
            let dir = Vec3::new(g.x - m.pos.x, 0.0, g.z - m.pos.z).normalize_or_zero();
            return Some((steer(&self.srv.world, m, g, speed, self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)));
        }
        if !wet {
            m.funa.goal = None;
            return None;
        }
        // DrownedSwimUpGoal : plus de 2 blocs sous la mer, il remonte.
        if m.pos.y < sea(&self.srv.world) - 2.0 {
            return Some((Vec3::Y * speed, None));
        }
        // DrownedGoToBeachGoal : depuis 3 blocs sous la mer, la terre la plus proche a 8 blocs (2 en hauteur), un sol
        // plein sous deux blocs d'air.
        if m.funa.goal.is_none() && m.funa.goal_cd <= 0 {
            let c = cell(m.pos);
            let mut best: Option<(Vec3, f64)> = None;
            for dy in -2..=2 {
                for dz in -8..=8 {
                    for dx in -8..=8 {
                        let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                        let land = self.srv.world.get(p).is_some_and(|(b, bm)| blocks::full_block(b, bm)) && (1..=2).all(|k| self.srv.world.get([p[0], p[1] + k, p[2]]).is_some_and(|(b, _)| b == AIR));
                        let top = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 1.0, p[2] as f64 + 0.5);
                        let d = top.distance(m.pos);
                        if land && best.is_none_or(|b| d < b.1) {
                            best = Some((top, d));
                        }
                    }
                }
            }
            m.funa.goal = best.map(|b| b.0);
            m.funa.goal_cd = if best.is_some() { 20 } else { 200 + self.rng.range(0, 200) };
        }
        let g = m.funa.goal?;
        // Il nage vers la rive (searchingForLand), et monte dessus.
        let to = g + Vec3::Y * 0.2 - m.pos;
        if Vec3::new(to.x, 0.0, to.z).length() < hw + 0.8 && to.y > 0.3 {
            m.leap = true;
        }
        Some((to.normalize_or_zero() * speed, Some(Vec3::new(to.x, 0.0, to.z).normalize_or_zero())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool(srv: &mut Server) {
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let sea = srv.world.graine().sea();
        // Un bassin de 12 blocs de fond, une rive de pierre a l'est, le ciel degage au-dessus.
        for dz in -12..=12 {
            for dx in -12..=20 {
                let shore = dx > 8;
                for y in sea - 14..=sea + 30 {
                    let b = if y < sea - 12 || (shore && y <= sea) {
                        STONE
                    } else if y <= sea && !shore {
                        WATER
                    } else {
                        AIR
                    };
                    srv.world.set([8 + dx, y, 8 + dz], b, 0);
                }
            }
        }
    }

    /// D10e : l'equipement, la cible de jour, la nage, le lancer, la plage, et l'oni qui devient funayurei.
    #[test]
    fn the_funayurei_swims_throws_and_seeks_the_shore() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        pool(&mut srv);
        let sea = srv.world.graine().sea() as f64;
        // L'equipement : 6,25 % de yari, 3,75 % de canne, jamais d'armure, 3 % de coquille.
        let (mut yari, mut rods, mut shells) = (0, 0, 0);
        for _ in 0..2000 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::FUNAYUREI, Vec3::new(8.5, sea - 6.0, 8.5), 0.0, 20.0);
            srv.monster_finalize(id);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            yari += (m.hand.map(|s| s.id) == Some(items::YARI)) as u32;
            rods += (m.hand.map(|s| s.id) == Some(items::FISHING_ROD)) as u32;
            shells += m.funa.shell as u32;
            assert!(m.head.is_none() && m.wear.iter().all(|w| w.is_none()), "jamais d'armure");
            srv.mobs.retain(|m| m.id != id);
        }
        assert!((80..180).contains(&yari), "yari {yari}");
        assert!((40..115).contains(&rods), "cannes {rods}");
        assert!((30..95).contains(&shells), "coquilles {shells}");
        // Son yari : seulement pour un yari moins use ; jamais de coquille.
        let mut worn = Stack::new(items::YARI, 1);
        worn.dur = 10;
        assert_eq!(better_for_funa(&Stack::new(items::YARI, 1), Some(&worn)), Some(true));
        assert_eq!(better_for_funa(&Stack::new(items::tool_id(items::SWORD, 4), 1), Some(&worn)), Some(false));
        assert_eq!(better_for_funa(&Stack::new(items::OMUGAI_KARA, 1), None), Some(false));
        // De jour, il ne vise qu'un joueur dans l'eau ; la nuit, tous.
        assert!(srv.funa_ok(true, Vec3::new(8.5, sea - 3.0, 8.5)));
        assert!(!srv.funa_ok(true, Vec3::new(18.5, sea + 1.0, 8.5)));
        assert!(srv.funa_ok(false, Vec3::new(18.5, sea + 1.0, 8.5)));
        // La nuit, au fond, il remonte vers la surface, puis va a la rive.
        srv.time = 0.75;
        let id = srv.next_drop;
        srv.spawn_mob(mk::FUNAYUREI, Vec3::new(8.5, sea - 9.0, 8.5), 0.0, 20.0);
        let mut climbed = false;
        for _ in 0..1200 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            climbed |= m.pos.y > sea - 3.0;
            if m.pos.x > 17.0 && m.pos.y > sea + 0.5 {
                break;
            }
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(climbed, "il remonte");
        assert!(m.pos.x > 16.0 && m.pos.y > sea + 0.5, "sur la rive : {:?}", m.pos);
        srv.mobs.clear();
        // Le lancer : arme d'un yari, il le lance sur le joueur qui nage a 8 blocs, toutes les deux secondes.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, sea - 3.0, 16.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::FUNAYUREI, Vec3::new(8.5, sea - 3.0, 8.5), 0.0, 20.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        (m.hand, m.target) = (Some(Stack::new(items::YARI, 1)), Some(1));
        let mut i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut m = srv.mobs.swap_remove(i);
        let (mut acts, mut paths, mut throws) = (Vec::new(), 8, Vec::new());
        for t in 0..200 {
            let n = acts.len();
            srv.en_tour(0, |t| t.funa_throw(&mut m, Vec3::new(8.5, sea - 3.0, 16.5), 2.4, shared::rules::HARD, &mut paths, &mut acts));
            if acts.len() > n {
                throws.push(t);
            }
        }
        assert_eq!(throws, vec![40, 80, 120, 160], "toutes les 40 ticks");
        assert!(matches!(acts[0], Act::Lance(_, v, _) if v.z > 12.0));
        srv.mobs.push(m);
        // L'oni noye devient funayurei : 600 + 300 ticks les yeux sous l'eau (au 901e, son compte partant de 0).
        srv.mobs.clear();
        let id = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(8.5, sea - 6.0, 8.5), 0.0, 20.0);
        i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut z = srv.mobs.swap_remove(i);
        for _ in 0..900 {
            srv.en_tour(0, |t| t.oni_drown_step(&mut z, &mut acts));
        }
        assert_eq!(z.kind, mk::ZOMBIE);
        srv.en_tour(0, |t| t.oni_drown_step(&mut z, &mut acts));
        assert_eq!(z.kind, mk::FUNAYUREI);
        // La naissance : dans l'eau profonde seulement.
        assert!(!(0..400).any(|_| srv.funa_spawn_rule([8, sea as i32 - 2, 8])), "trop pres de la surface");
        assert!(!(0..400).any(|_| srv.funa_spawn_rule([18, sea as i32 + 1, 8])), "a sec");
    }
}
