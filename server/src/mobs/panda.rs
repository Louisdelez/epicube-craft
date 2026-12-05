//! Le panda (Panda de Minecraft 26.3 : PandaSitGoal, PandaLieOnBackGoal, PandaRollGoal, PandaSneezeGoal,
//! PandaAvoidGoal, PandaAttackGoal, PandaHurtByTargetGoal, PandaBreedGoal) :
//! - 20 PV (10 pour le faible), vitesse 0,15 (0,07 pour le paresseux) ; des forets de bambou ; deux genes, et le
//!   caractere qui se montre (voir `shared::panda`) ;
//! - le bambou l'attire et le fait s'accoupler, s'il a du bambou (pas une pousse) a 3 blocs alentour et 1 de haut
//!   ou de bas ; le petit prend un gene de chaque parent, chacun mutant une fois sur 32 ;
//! - un adulte (pas l'inquiet) va chercher le bambou pose a 6 blocs, le prend dans sa gueule, s'assied, et une fois
//!   sur 80 par tick se met a le manger : passe 80 ticks, une fois sur 20, il l'avale (passe 100) et se releve ;
//! - le paresseux se couche sur le dos et ne se releve qu'une fois sur 200 par tick, puis attend 200 ticks ; le
//!   joueur et les petits se roulent en avant (une fois sur 200 par tick le joueur, sur 600 un petit), 32 ticks ;
//! - un petit eternue une fois sur 6 000 par tick (sur 500 le faible) : les adultes a 10 blocs sursautent, et une
//!   fois sur 700 il laisse un mochi ;
//! - l'inquiet fuit les joueurs a 8 blocs et les monstres a 4 (au double de son pas), et pendant l'orage s'assied et
//!   se cache les yeux ;
//! - frappe, il ne fuit pas : il rend un coup (2 points) ; le bagarreur poursuit qui l'a frappe (6 points) jusqu'a le
//!   perdre a 16 blocs, et les bagarreurs a 10 blocs s'y mettent ; jamais en paisible ;
//! - mort, il laisse un bambou (et ce qu'il tenait) ; 1 a 3 points d'experience.
use super::*;
use shared::panda as pg;

/// La roulade : 0,2 bloc par tick devant lui (0,1 pour un petit), soit 4 blocs par seconde.
const ROLL: f64 = 4.0;

/// Les bruits du panda (`sound::PANDA`) : il mange, il eternue, il gemit dans l'orage, il mord.
pub const S_EAT: u8 = 0;
pub const S_SNEEZE: u8 = 1;
pub const S_WHIMPER: u8 = 2;
pub const S_BITE: u8 = 3;

/// Ce qui fait d'un panda un panda.
#[derive(Clone, Debug, Default)]
pub(crate) struct Panda {
    /// Assis (bambou en gueule) ; il mange, depuis `eat` ticks ; repos avant de chercher du bambou de nouveau.
    sit: bool,
    eating: bool,
    eat: i32,
    sit_cd: i32,
    /// Le bambou pose qu'il va prendre.
    seek: Option<u32>,
    /// Couche sur le dos, et le repos avant de s'y remettre.
    lie: bool,
    lie_cd: i32,
    /// Il roule : ticks restants, et sa direction.
    roll: i32,
    roll_dir: Vec3,
    /// Il eternue : ticks restants.
    sneeze: i32,
    /// Qui il poursuit, et s'il s'acharne (le bagarreur) ou ne rend qu'un coup.
    pub(crate) anger: Option<(u32, bool)>,
    pub(crate) shown: i16,
}

/// Les genes d'un panda qui nait.
pub(super) fn birth_genes(rng: &mut Rng) -> u8 {
    let main = pg::random(rng.range(0, 16) as u32);
    pg::pack(main, pg::random(rng.range(0, 16) as u32))
}

/// Le caractere qui se montre.
pub(crate) fn temper(m: &Mob) -> u8 {
    pg::shown(pg::main(m.pet.variant), pg::hidden(m.pet.variant))
}

pub(super) fn shown_state(m: &Mob, scared: bool) -> Option<i16> {
    (m.kind == mk::PANDA).then(|| {
        let p = &m.panda;
        let flag = |on: bool, f: i16| if on { f } else { 0 };
        temper(m) as i16 | flag(p.sit, pg::SIT) | flag(p.eating, pg::EAT) | flag(p.lie, pg::LIE) | flag(p.roll > 0, pg::ROLL) | flag(p.sneeze > 0, pg::SNEEZE) | flag(scared, pg::SCARED)
    })
}

pub(super) fn state_change(m: &mut Mob, scared: bool) -> Option<i16> {
    let s = shown_state(m, scared)?;
    (s != m.panda.shown).then(|| {
        m.panda.shown = s;
        s
    })
}

impl Server {
    /// L'inquiet a peur pendant l'orage.
    pub(super) fn panda_scared(&self, m: &Mob) -> bool {
        m.kind == mk::PANDA && temper(m) == pg::WORRIED && self.weather.thunder && self.dim == 0
    }

    /// Du bambou (pas une pousse) a 3 blocs alentour et 1 de haut ou de bas : le panda peut s'accoupler.
    pub(super) fn panda_has_bamboo(&self, pos: Vec3) -> bool {
        let c = cell(pos);
        (-1..=1).any(|dy| (-3..=3).any(|dz| (-3..=3).any(|dx| self.world.get([c[0] + dx, c[1] + dy, c[2] + dz]).is_some_and(|(b, _)| b == BAMBOO))))
    }

    /// Un joueur frappe un panda : il rend un coup ; le bagarreur s'acharne, et ses pareils a 10 blocs avec lui.
    pub(crate) fn panda_struck(&mut self, mob_id: u32, player: u32) {
        if self.rules.difficulty == shared::rules::PEACEFUL {
            return;
        }
        let Some((pos, alive)) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::PANDA).map(|m| (m.pos, m.hp > 0.0)) else { return };
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::PANDA && m.hp > 0.0) {
            let fierce = temper(m) == pg::AGGRESSIVE;
            if m.id == mob_id {
                m.panda.anger = Some((player, fierce));
                m.panda.lie = false;
                m.panda.sit = false;
                m.panda.eating = false;
            } else if alive && fierce && m.pos.distance(pos) < 10.0 && m.panda.anger.is_none() {
                m.panda.anger = Some((player, true));
            }
        }
    }

    /// Un tick de panda. Renvoie sa vitesse voulue et son regard quand l'un de ses gestes l'emporte ; `busy` : un
    /// partenaire ou le bambou tenu l'appellent.
    pub(super) fn panda_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<u16>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        let t = temper(m);
        let speed = if t == pg::LAZY { speed * mk::pace(0.07 / 0.15) } else { speed };
        let wet = self.world.get(cell(m.pos + Vec3::Y * 0.3)).is_some_and(|(b, _)| b == WATER);
        let p = &mut m.panda;
        p.sit_cd -= 1;
        p.lie_cd -= 1;
        // L'eternuement d'un petit.
        if p.sneeze > 0 {
            p.sneeze -= 1;
            if p.sneeze == 0 {
                self.sound(cell(m.pos), shared::proto::sound::PANDA, S_SNEEZE);
                if self.rng.range(0, 700) == 0 {
                    acts.push(Act::Drop(m.pos + Vec3::Y * 0.3, Stack::new(items::MOCHI, 1)));
                }
                acts.push(Act::Startle(m.pos));
            }
        } else if m.age < 0.0 && self.rng.range(0, if t == pg::WEAK { 500 } else { 6000 }) == 0 {
            p.sneeze = 20;
        }
        // Celui qu'il poursuit.
        if let Some((pid, fierce)) = m.panda.anger {
            let target = players.iter().find(|q| q.0 == pid && !q.3).map(|q| q.1).filter(|q| q.distance(m.pos) < 16.0);
            let Some(to) = target else {
                m.panda.anger = None;
                return None;
            };
            let flat = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z);
            let dir = flat.normalize_or_zero();
            let (hw, _) = m.dims();
            if flat.length() < hw + 1.0 && (to.y - m.pos.y).abs() < 1.8 {
                if m.atk_cd <= 0.0 {
                    m.atk_cd = 1.0;
                    acts.push(Act::Hurt(pid, if fierce { 6.0 } else { 2.0 }, dir * 7.0 + Vec3::Y * 4.5, m.id));
                    self.sound(cell(m.pos), shared::proto::sound::PANDA, S_BITE);
                    if !fierce {
                        m.panda.anger = None;
                    }
                }
                return Some((Vec3::ZERO, Some(dir)));
            }
            return Some((steer(&self.world, m, to, speed * mk::pace(1.2), self.rules.difficulty, &mut self.rng, paths), Some(dir)));
        }
        // L'inquiet dans l'orage : il s'assied et se cache les yeux.
        if self.panda_scared(m) {
            if self.rng.range(0, 200) == 0 {
                self.sound(cell(m.pos), shared::proto::sound::PANDA, S_WHIMPER);
            }
            return Some((Vec3::ZERO, None));
        }
        // L'inquiet fuit les joueurs a 8 blocs, les monstres a 4.
        if t == pg::WORRIED {
            let player = players.iter().filter(|q| !q.3 && q.1.distance(m.pos) < 8.0).map(|q| q.1).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)));
            let monster = scene.bodies.iter().filter(|b| mk::hostile(b.kind) && b.kind != mk::WYRM && b.pos.distance(m.pos) < 4.0).map(|b| b.pos).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)));
            if let Some(from) = player.into_iter().chain(monster).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos))) {
                let away = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
                let p = &mut m.panda;
                (p.sit, p.eating, p.lie) = (false, false, false);
                return Some((away * speed * mk::pace(2.0), Some(away)));
            }
        }
        // Il roule en avant.
        let p = &mut m.panda;
        if p.roll > 0 {
            p.roll -= 1;
            return Some((p.roll_dir * if m.age < 0.0 { ROLL / 2.0 } else { ROLL }, Some(p.roll_dir)));
        }
        if busy {
            (p.sit, p.eating, p.lie) = (false, false, false);
            return None;
        }
        // Le paresseux, couche sur le dos.
        if p.lie {
            if wet || self.rng.range(0, 200) == 0 {
                p.lie = false;
                p.lie_cd = 200;
            }
            return Some((Vec3::ZERO, None));
        }
        if t == pg::LAZY && !wet && !p.sit && p.lie_cd <= 0 && m.on_ground {
            p.lie = true;
            return Some((Vec3::ZERO, None));
        }
        // Assis, le bambou en gueule : il finit par le manger, puis se releve.
        if p.sit {
            if wet || m.hand.is_none() || self.rng.range(0, 2000) == 0 || (t != pg::LAZY && self.rng.range(0, 600) == 0 && !p.eating) {
                (p.sit, p.eating) = (false, false);
                p.sit_cd = self.rng.range(0, 1200);
                return None;
            }
            if !p.eating && self.rng.range(0, 80) == 1 {
                p.eating = true;
            }
            if p.eating {
                p.eat += 1;
                if p.eat % 10 == 1 {
                    self.sound(cell(m.pos), shared::proto::sound::PANDA, S_EAT);
                }
                if p.eat > 80 && self.rng.range(0, 20) == 1 {
                    if p.eat > 100 {
                        m.hand = None;
                        p.sit = false;
                        p.eat = 0;
                        p.sit_cd = self.rng.range(0, 1200);
                    }
                    p.eating = false;
                }
            }
            return Some((Vec3::ZERO, None));
        }
        // Le joueur et les petits se roulent.
        if (t == pg::PLAYFUL || m.age < 0.0) && m.on_ground && !wet && self.rng.range(0, if m.age < 0.0 { 600 } else { 200 }) == 0 {
            let a = m.yaw;
            p.roll = 32;
            p.roll_dir = Vec3::new(a.sin(), 0.0, a.cos());
            return Some((p.roll_dir * if m.age < 0.0 { ROLL / 2.0 } else { ROLL }, Some(p.roll_dir)));
        }
        // Un adulte (pas l'inquiet) cherche le bambou pose a 6 blocs, le prend, et s'assied pour le manger.
        if m.age >= 0.0 && t != pg::WORRIED && !wet && p.sit_cd <= 0 {
            if m.hand.is_some() {
                p.sit = true;
                return Some((Vec3::ZERO, None));
            }
            let seek = p.seek.and_then(|id| self.drops.iter().find(|d| d.id == id)).or_else(|| {
                self.drops.iter().filter(|d| d.stack.id == BAMBOO && d.delay <= 0.0 && (d.pos - m.pos).abs().max_element() <= 6.0).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
            });
            if let Some(d) = seek.map(|d| (d.id, d.pos, d.stack)) {
                m.panda.seek = Some(d.0);
                if d.1.distance(m.pos) < 1.4 {
                    self.drops.retain(|x| x.id != d.0);
                    self.broadcast(ServerMsg::DropRemove { id: d.0 }, None);
                    if d.2.n > 1 {
                        self.spawn_drop(d.1, Vec3::ZERO, Stack { n: d.2.n - 1, ..d.2 }, 0.5);
                    }
                    m.hand = Some(Stack { n: 1, ..d.2 });
                    m.panda.seek = None;
                    m.panda.sit = true;
                    return Some((Vec3::ZERO, None));
                }
                return Some((steer(&self.world, m, d.1, speed, self.rules.difficulty, &mut self.rng, paths), None));
            }
            m.panda.seek = None;
        }
        None
    }

    /// Un eternuement : les pandas adultes a 10 blocs sursautent.
    pub(super) fn panda_startle(&mut self, at: Vec3) {
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::PANDA && m.age >= 0.0 && m.on_ground && m.pos.distance(at) < 10.0) {
            m.vel.y = 8.4;
        }
    }

    /// EPICUBE_DEMO=panda : dans un bosquet de bambou, les sept caracteres (le brun et le faible, de genes doubles),
    /// un panda assis qui mange, un paresseux couche, un petit.
    pub(crate) fn demo_panda(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -10i32..=10 {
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
                if z >= 11 && (x * 3 + z) % 2 == 0 {
                    for dy in 0..(5 + (x.abs() % 4)) {
                        self.world.set([p[0], o[1] + dy, p[1]], BAMBOO, shared::blocks::bamboo_meta(false, shared::blocks::BAMBOO_LARGE, false));
                    }
                }
            }
        }
        self.world.updates.clear();
        let genes = [(pg::NORMAL, pg::NORMAL), (pg::LAZY, pg::NORMAL), (pg::WORRIED, pg::NORMAL), (pg::PLAYFUL, pg::NORMAL), (pg::BROWN, pg::BROWN), (pg::WEAK, pg::WEAK), (pg::AGGRESSIVE, pg::NORMAL)];
        for (k, (a, b)) in genes.into_iter().enumerate() {
            let id = self.next_drop;
            self.spawn_mob(mk::PANDA, Vec3::new(o[0] as f64 - 7.5 + 2.5 * k as f64, o[1] as f64, o[2] as f64 + 6.5), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = pg::pack(a, b);
                m.yaw = std::f64::consts::PI;
                m.panda.sit_cd = 100_000;
                m.panda.lie_cd = 100_000;
                m.hp = m.max_hp();
            }
        }
        for (x, sit, lie, baby) in [(-3.0, true, false, false), (0.0, false, true, false), (3.0, false, false, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::PANDA, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + 9.5), if baby { -mk::BABY_TIME } else { 0.0 }, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = pg::pack(if lie { pg::LAZY } else { pg::NORMAL }, pg::NORMAL);
                m.yaw = std::f64::consts::PI;
                m.panda.sit = sit;
                m.panda.lie = lie;
                if sit {
                    m.hand = Some(Stack::new(BAMBOO, 1));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grove() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -10..=10 {
            for dx in -10..=10 {
                srv.world.set([8 + dx, 300, 8 + dz], GRASS, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 301.0, 8.5))
    }

    #[test]
    fn a_panda_picks_up_bamboo_and_eats_it() {
        let (mut srv, at) = grove();
        let id = srv.next_drop;
        srv.spawn_mob(mk::PANDA, at, 0.0, 20.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.variant = pg::pack(pg::NORMAL, pg::NORMAL);
        }
        srv.spawn_drop(at + Vec3::new(3.0, 0.2, 0.0), Vec3::ZERO, Stack::new(BAMBOO, 3), 0.0);
        let mut ate = false;
        for _ in 0..4000 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if m.hand.is_some() {
                assert!(m.panda.sit || m.panda.eating || m.hand.is_some());
            }
            if m.hand.is_none() && srv.drops.iter().map(|d| d.stack.n).sum::<u8>() == 2 {
                ate = true;
                break;
            }
        }
        assert!(ate, "il a pris un bambou, laisse les deux autres, et l'a mange");
    }

    #[test]
    fn genes_show_and_hit_back() {
        let (mut srv, at) = grove();
        let id = srv.next_drop;
        srv.spawn_mob(mk::PANDA, at, 0.0, 20.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pet.variant = pg::pack(pg::WEAK, pg::WEAK);
        assert_eq!(temper(m), pg::WEAK);
        assert_eq!(m.max_hp(), 10.0);
        m.pet.variant = pg::pack(pg::WEAK, pg::NORMAL);
        assert_eq!(temper(m), pg::NORMAL);
        assert_eq!(m.max_hp(), 20.0);
        m.pet.variant = pg::pack(pg::AGGRESSIVE, pg::BROWN);
        // Un bagarreur frappe s'acharne ; un commun a cote ne bouge pas, un bagarreur a cote s'y met.
        let other = srv.next_drop;
        srv.spawn_mob(mk::PANDA, at + Vec3::new(4.0, 0.0, 0.0), 0.0, 20.0);
        let third = srv.next_drop;
        srv.spawn_mob(mk::PANDA, at + Vec3::new(-4.0, 0.0, 0.0), 0.0, 20.0);
        for m in srv.mobs.iter_mut() {
            if m.id == other {
                m.pet.variant = pg::pack(pg::NORMAL, pg::NORMAL);
            }
            if m.id == third {
                m.pet.variant = pg::pack(pg::AGGRESSIVE, pg::AGGRESSIVE);
            }
        }
        srv.panda_struck(id, 1);
        let anger = |srv: &Server, k: u32| srv.mobs.iter().find(|m| m.id == k).unwrap().panda.anger;
        assert_eq!(anger(&srv, id), Some((1, true)));
        assert_eq!(anger(&srv, other), None);
        assert_eq!(anger(&srv, third), Some((1, true)));
        // Le petit prend un gene de chaque parent.
        let mut rng = Rng::new(9);
        let v = pg::child(pg::pack(pg::BROWN, pg::BROWN), pg::pack(pg::BROWN, pg::BROWN), |n| rng.range(0, n as i32) as u32);
        assert!(pg::main(v) == pg::BROWN || pg::hidden(v) == pg::BROWN);
        // Sans bambou alentour, pas d'accouplement.
        assert!(!srv.panda_has_bamboo(at));
        srv.world.set([9, 301, 9], BAMBOO, 0);
        assert!(srv.panda_has_bamboo(at));
    }
}
