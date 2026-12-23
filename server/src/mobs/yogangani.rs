//! Le yōgan-gani, le crabe de lave de Yomi (l'arpenteur de Minecraft 26.3 : Strider, StriderGoToLavaGoal) :
//! - 20 PV, 0,9 x 1,7, 0,175 de vitesse ; le feu et la lave ne le blessent pas, l'eau et la pluie si (un point par
//!   demi-seconde) ;
//! - il marche sur la lave (une source de lave sans lave au-dessus le porte a mi-hauteur) et remonte s'il y plonge ;
//! - hors de la lave (ni dedans, ni dessus), il grelotte : son pas perd 34 %, et il cherche la lave a 8 blocs (2 en
//!   hauteur) pour y retourner ;
//! - le reishi le fait suivre (a 1,4) et s'accoupler ; selle, on le monte, et le reishi au bout d'un baton le mene :
//!   0,55 de son pas (0,35 s'il grelotte), un coup de baton l'emballe (le baton s'use d'un cran) ;
//! - un sur trente nait avec un gaki en selle, le reishi au bout d'un baton a la main ; sinon un sur dix porte un petit ;
//!   dans un groupe, les suivants naissent petits une fois sur deux ;
//! - il laisse 2 a 5 ficelles (plus 0 a 1 par niveau de Butin) et sa selle ; il nait dans toutes les contrees de Yomi
//!   (60, par un ou deux), dans la lave a ciel ouvert, avec les animaux (toutes les 400 ticks).
use super::*;

/// La lave qu'il cherche, a 8 blocs (2 en hauteur).
const SEEK: i32 = 8;

/// L'etat d'un yōgan-gani.
#[derive(Clone, Copy, Default)]
pub(crate) struct Gani {
    /// Il grelotte, hors de la lave.
    pub(crate) cold: bool,
    scan: i32,
    /// La lave qu'il rejoint.
    goal: Option<Vec3>,
}
crate::coutures::suit!(Gani: goal);

fn lava(world: &World, p: [i32; 3]) -> bool {
    world.get(p).is_some_and(|(b, _)| b == LAVA)
}

/// Au chaud : dans la lave, ou dessus (Strider.tick : STRIDER_WARM_BLOCKS sous lui, ou de la lave autour).
pub(crate) fn warm(world: &World, pos: Vec3) -> bool {
    lava(world, cell(pos + Vec3::Y * 0.05)) || lava(world, cell(pos - Vec3::Y * 0.1))
}

/// La surface de lave qui le porte : une source sans lave au-dessus, a mi-hauteur de sa case
/// (LiquidBlock.getCollisionShape avec canStandOnFluid : la forme STABLE_SHAPE).
fn floor_at(world: &World, pos: Vec3) -> Option<f64> {
    let c = cell(pos);
    [c, [c[0], c[1] - 1, c[2]]].into_iter().find_map(|p| {
        let source = world.get(p).is_some_and(|(b, m)| b == LAVA && blocks::fluid_source(b, m));
        let top = p[1] as f64 + 0.5;
        (source && !lava(world, [p[0], p[1] + 1, p[2]]) && pos.y <= top + 1e-3 && pos.y > top - 0.6).then_some(top)
    })
}

/// Apres son pas : la lave le porte (Strider.floatStrider). Vrai s'il s'y tient.
pub(crate) fn stand(world: &World, m: &mut Mob) -> bool {
    if m.vel.y > 1e-6 {
        return false;
    }
    let Some(top) = floor_at(world, m.pos) else { return false };
    m.pos.y = top;
    m.vel.y = 0.0;
    true
}

impl Server {
    /// Un yōgan-gani qui nait (Strider.finalizeSpawn) : un sur trente porte un gaki en selle, le reishi au bout d'un
    /// baton a la main ; sinon un sur dix porte un petit. Les suivants d'un groupe (`first` faux) sont petits une fois
    /// sur deux.
    pub(crate) fn gani_finalize(&mut self, id: u32, first: bool) {
        let Some(at) = self.mobs.iter().find(|m| m.id == id && m.kind == mk::YOGAN_GANI && m.age >= 0.0).map(|m| m.pos) else { return };
        if !first {
            if self.rng.d() < 0.5 {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.age = -mk::BABY_TIME;
                    let msg = Self::mob_msg(m);
                    self.broadcast(msg, None);
                }
            }
            return;
        }
        let rider = if self.rng.range(0, 30) == 0 {
            Some(mk::GAKI)
        } else if self.rng.range(0, 10) == 0 {
            Some(mk::YOGAN_GANI)
        } else {
            None
        };
        let Some(kind) = rider else { return };
        let r = self.next_drop;
        self.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == r) else { return };
        if kind == mk::GAKI {
            m.hand = Some(Stack { dur: items::max_dur(items::REISHI_STICK), ..Stack::new(items::REISHI_STICK, 1) });
            m.pet.kept = true;
            let gear = self.world.cargo.entry(id).or_insert_with(Vec::new);
            gear.resize(montures::gear_slots(mk::YOGAN_GANI, false, 0), None);
            gear[0] = Some(Stack::new(items::SADDLE, 1));
        } else {
            m.age = -mk::BABY_TIME;
        }
        m.seat = Some(id);
        let msg = Self::mob_msg(m);
        self.broadcast(msg, None);
        if let Some(g) = self.mobs.iter_mut().find(|g| g.id == id) {
            g.jockey = true;
            g.ride.seats.push(crate::bateau::Seat::Mob(r));
        }
    }

    /// Des yōgan-gani dans la lave a ciel ouvert d'un chunk de Yomi : par un ou deux, a plus de 24 blocs des joueurs
    /// (Strider.checkStriderSpawnRules : de la lave, et de l'air au-dessus de la colonne de lave).
    pub(crate) fn spawn_striders(&mut self, key: (i32, i32), players: &[Vec3], budget: &mut usize) -> usize {
        let x = key.0 * 16 + self.rng.range(0, 16);
        let z = key.1 * 16 + self.rng.range(0, 16);
        let Some(top) = self.world.column_find(x, z, |b, _| b != AIR) else { return 0 };
        let y = self.rng.range(1, top + 2);
        let group = self.rng.range(1, 3);
        let mut born = 0;
        let (mut px, mut pz) = (x, z);
        for k in 0..group {
            px += self.rng.range(0, 6) - self.rng.range(0, 6);
            pz += self.rng.range(0, 6) - self.rng.range(0, 6);
            if *budget == 0 {
                break;
            }
            *budget -= 1;
            if !lava(&self.world, [px, y, pz]) {
                continue;
            }
            let mut t = y;
            while lava(&self.world, [px, t + 1, pz]) {
                t += 1;
            }
            if !self.world.get([px, t + 1, pz]).is_some_and(|(b, _)| b == AIR) {
                continue;
            }
            let pos = Vec3::new(px as f64 + 0.5, t as f64 + 0.5, pz as f64 + 0.5);
            let near = players.iter().map(|p| p.distance(pos)).fold(f64::MAX, f64::min);
            if near <= 24.0 || near > 128.0 {
                continue;
            }
            let id = self.next_drop;
            let yaw = self.rng.d() * std::f64::consts::TAU;
            self.spawn_mob(mk::YOGAN_GANI, pos, yaw, mk::max_hp(mk::YOGAN_GANI));
            if self.mobs.iter().any(|m| m.id == id) {
                self.gani_finalize(id, k == 0);
                born += 1;
            }
        }
        born
    }

    /// La demo : un lac de lave bordé de roche de Yomi ; un yōgan-gani selle dessus, un autre portant son petit, et un
    /// troisieme qui grelotte sur la rive.
    pub(crate) fn demo_yogangani(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=16 {
            for x in -12i32..=12 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let shore = z < 3 || x.abs() > 8;
                for dy in -3..12 {
                    let b = if dy < -1 || (dy == -1 && shore) {
                        ABYSS_ROCK
                    } else if dy == -1 {
                        LAVA
                    } else {
                        AIR
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        let lake = o[1] as f64 - 0.5;
        let mut ids = Vec::new();
        for (x, y, z) in [(-2.4, lake, 8.0), (2.2, lake, 9.5), (-5.0, o[1] as f64, 1.5)] {
            let id = self.next_drop;
            self.spawn_mob(mk::YOGAN_GANI, Vec3::new(o[0] as f64 + x, y, o[2] as f64 + z), std::f64::consts::PI + 0.4, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
            }
            ids.push(id);
        }
        let gear = self.world.cargo.entry(ids[0]).or_insert_with(Vec::new);
        gear.resize(1, None);
        gear[0] = Some(Stack::new(items::SADDLE, 1));
        let kid = self.next_drop;
        let at = self.mobs.iter().find(|m| m.id == ids[1]).map(|m| m.pos).unwrap_or_default();
        self.spawn_mob(mk::YOGAN_GANI, at, 0.0, 20.0);
        if let Some(k) = self.mobs.iter_mut().find(|m| m.id == kid) {
            (k.age, k.seat, k.pet.kept) = (-mk::BABY_TIME, Some(ids[1]), true);
        }
        if let Some(g) = self.mobs.iter_mut().find(|m| m.id == ids[1]) {
            g.ride.seats.push(crate::bateau::Seat::Mob(kid));
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Avant ses buts : a-t-il chaud ? Il se met a grelotter, ou s'en remet ; son passager petit a chaud comme lui.
    pub(super) fn gani_tick(&mut self, m: &mut Mob, carrier_warm: Option<bool>) {
        let cold = !carrier_warm.unwrap_or_else(|| warm(&self.srv.world, m.pos));
        if cold != m.gani.cold {
            m.gani.cold = cold;
            self.sound(cell(m.pos), shared::proto::sound::GANI, if cold { 1 } else { 2 });
        }
    }

    /// StriderGoToLavaGoal : il grelotte, il cherche la lave a 8 blocs (2 en hauteur), toutes les secondes, et y va.
    pub(super) fn gani_seek(&mut self, m: &mut Mob, speed: f64) -> Option<(Vec3, Option<Vec3>)> {
        if !m.gani.cold {
            m.gani.goal = None;
            return None;
        }
        m.gani.scan -= 1;
        if m.gani.scan <= 0 {
            m.gani.scan = 20;
            let c = cell(m.pos);
            let mut best: Option<(f64, Vec3)> = None;
            for dy in -2..=2 {
                for dz in -SEEK..=SEEK {
                    for dx in -SEEK..=SEEK {
                        let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                        if lava(&self.srv.world, p) && self.srv.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(b, _)| b == AIR) {
                            let v = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                            let d = v.distance_squared(m.pos);
                            if best.is_none_or(|(bd, _)| d < bd) {
                                best = Some((d, v));
                            }
                        }
                    }
                }
            }
            m.gani.goal = best.map(|b| b.1);
        }
        let to = m.gani.goal?;
        let dir = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).normalize_or_zero();
        Some((dir * speed, Some(dir)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn tick(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// Un bassin de lave de 9 x 9 au milieu de la roche, au ras du sol.
    fn pool(srv: &mut Server, y: f64) {
        for z in 2..11 {
            for x in 2..11 {
                srv.world.set([x, y as i32 - 1, z], LAVA, 0);
            }
        }
        srv.world.updates.clear();
    }

    /// D12g : le yōgan-gani marche sur la lave sans s'y bruler ; hors d'elle il grelotte, plus lent, et y retourne ; la
    /// pluie et l'eau le blessent ; le reishi le nourrit ; il laisse ses ficelles.
    #[test]
    fn the_yogan_gani_walks_on_lava_and_shivers_off_it() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.dim = 1;
        let y = ground(&mut srv);
        pool(&mut srv, y);
        assert_eq!((mk::max_hp(mk::YOGAN_GANI), mk::size(mk::YOGAN_GANI)), (20.0, (0.45, 1.7)));
        assert!(mk::fire_immune(mk::YOGAN_GANI) && !mk::hostile(mk::YOGAN_GANI) && mk::stick_steed(mk::YOGAN_GANI));
        // Pose sur la lave, il y reste a mi-hauteur de la case, sans bruler, au chaud.
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_GANI, Vec3::new(6.5, y + 0.4, 6.5), 0.0, 20.0);
        tick(&mut srv, 60);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!((m.pos.y - (y - 0.5)).abs() < 0.05 && m.hp == 20.0 && !m.gani.cold, "{} {}", m.pos.y, m.hp);
        // Plonge au fond, il remonte.
        srv.world.set([6, y as i32 - 2, 6], LAVA, 0);
        srv.world.set([6, y as i32 - 3, 6], STONE, 0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pos = Vec3::new(6.5, y - 2.0, 6.5);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().wander = Vec3::ZERO;
        tick(&mut srv, 40);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.pos.y > y - 1.0, "{}", m.pos.y);
        srv.mobs.clear();
        // Sur la roche, il grelotte et retourne a la lave.
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_GANI, Vec3::new(6.5, y, 16.5), 0.0, 20.0);
        tick(&mut srv, 2);
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().gani.cold);
        let mut back = false;
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if !m.gani.cold {
                back = true;
                break;
            }
        }
        assert!(back, "il retourne a la lave");
        srv.mobs.clear();
        // L'eau le blesse.
        let id = srv.next_drop;
        srv.world.set([20, y as i32, 20], WATER, 0);
        srv.spawn_mob(mk::YOGAN_GANI, Vec3::new(20.5, y, 20.5), 0.0, 20.0);
        tick(&mut srv, 20);
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().hp < 20.0);
        // Le reishi le nourrit et l'appelle ; il laisse 2 a 5 ficelles.
        assert!(mk::food(mk::YOGAN_GANI, REISHI as shared::items::Id) && mk::tempts(mk::YOGAN_GANI, items::REISHI_STICK) && mk::saddleable(mk::YOGAN_GANI));
        let mut rng = Rng::new(5);
        for _ in 0..200 {
            let l = super::super::loot(mk::YOGAN_GANI, &mut rng);
            assert!(l.len() == 1 && l[0].id == items::STRING && (2..=5).contains(&l[0].n));
        }
    }

    /// D12g : selle, on le monte ; le reishi au bout d'un baton le mene sur la lave et l'emballe (un cran d'usure) ;
    /// un sur trente nait avec un gaki en selle.
    #[test]
    fn the_yogan_gani_carries_its_rider_across_lava() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.dim = 1;
        let y = ground(&mut srv);
        pool(&mut srv, y);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [3.5, y - 0.5, 3.0]);
        c.ready = true;
        c.dim = 1;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_GANI, Vec3::new(3.5, y - 0.5, 4.5), 0.0, 20.0);
        tick(&mut srv, 2);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.sel = 0;
            c.inv[0] = Some(Stack::new(items::SADDLE, 1));
        }
        srv.interact(1, id);
        assert!(montures::saddled(&srv.world, id));
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].riding, Some(id));
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv[0] = Some(Stack { dur: 100, ..Stack::new(items::REISHI_STICK, 1) });
            c.yaw = 0.0;
        }
        let start = srv.mobs.iter().find(|m| m.id == id).unwrap().pos;
        tick(&mut srv, 40);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.pos.z - start.z > 1.5 && (m.pos.y - (y - 0.5)).abs() < 0.05 && m.hp == 20.0, "{:?}", m.pos);
        assert!(srv.stick_boost(1));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(99));
        assert!(!srv.stick_boost(1), "deja emballe");
        // Le jockey : un gaki en selle, le reishi au bout d'un baton a la main.
        srv.clients.clear();
        srv.mobs.clear();
        let mut jockeys = 0;
        let mut kids = 0;
        for _ in 0..600 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::YOGAN_GANI, Vec3::new(6.5, y - 0.5, 6.5), 0.0, 20.0);
            srv.gani_finalize(id, true);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if let Some(crate::bateau::Seat::Mob(r)) = m.ride.seats.first() {
                let r = srv.mobs.iter().find(|x| x.id == *r).unwrap();
                if r.kind == mk::GAKI {
                    jockeys += 1;
                    assert!(montures::saddled(&srv.world, id) && r.hand.is_some_and(|s| s.id == items::REISHI_STICK));
                } else {
                    kids += 1;
                    assert!(r.kind == mk::YOGAN_GANI && r.age < 0.0);
                }
            }
            srv.mobs.clear();
        }
        assert!((8..40).contains(&jockeys) && (35..85).contains(&kids), "{jockeys} {kids}");
    }

    /// D12g : les yōgan-gani naissent par un ou deux sur les lacs de lave de Yomi, loin des joueurs.
    #[test]
    fn the_yogan_gani_is_born_on_lava_lakes() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.dim = 1;
        let y = ground(&mut srv);
        for z in 0..16 {
            for x in 0..16 {
                srv.world.set([x, y as i32 - 1, z], LAVA, 0);
            }
        }
        srv.world.updates.clear();
        let far = [Vec3::new(60.0, y, 60.0)];
        let mut born = 0;
        for _ in 0..600 {
            let mut budget = 8;
            born += srv.spawn_striders((0, 0), &far, &mut budget);
        }
        assert!(born > 0 && srv.mobs.iter().all(|m| m.kind == mk::YOGAN_GANI || m.kind == mk::GAKI));
        assert!(srv.mobs.iter().filter(|m| m.kind == mk::YOGAN_GANI && m.seat.is_none()).all(|m| (m.pos.y - (y - 0.5)).abs() < 0.6));
        // A moins de 24 blocs d'un joueur, rien ne nait.
        srv.mobs.clear();
        let near = [Vec3::new(8.0, y, 8.0)];
        for _ in 0..300 {
            let mut budget = 8;
            srv.spawn_striders((0, 0), &near, &mut budget);
        }
        assert!(srv.mobs.iter().all(|m| m.pos.distance(near[0]) > 23.0));
    }
}
