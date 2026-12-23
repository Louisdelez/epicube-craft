//! La komori, la chauve-souris (Bat de Minecraft 26.3 : Bat.customServerAiStep, Bat.checkBatSpawnRules) :
//! - 6 PV, 0,5 x 0,9 ; elle vole, ne tombe pas et ne craint pas les chutes ;
//! - en vol, elle file vers un point tire a 6 blocs alentour (de 2 en dessous a 3 au-dessus), et en change une
//!   fois sur 30 par tick, quand elle l'atteint ou quand il n'est plus libre ;
//! - une fois sur 100 par tick, sous un bloc plein, elle s'y suspend la tete en bas ; suspendue, elle tourne la
//!   tete une fois sur 200 par tick, et s'envole quand un joueur passe a 4 blocs (meme invisible) ou que son
//!   appui disparait ;
//! - elle nait dans le noir des grottes (lumiere 3 au plus, a l'abri du ciel), sur la pierre, par 8 au plus, avec
//!   un plafond de 15 pour 289 chunks ; elle s'en va comme un monstre ;
//! - elle ne laisse rien, ni experience.
use super::*;
use shared::mobs::komori as st;

/// Le bruit de son envol (`sound::KOMORI`).
pub const S_TAKEOFF: u8 = 0;

/// Ce qui fait d'une komori une komori.
#[derive(Clone, Debug, Default)]
pub(crate) struct Komori {
    pub(crate) hanging: bool,
    goal: Option<Vec3>,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Komori: goal);

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::KOMORI).then(|| if m.komori.hanging { st::HANGING } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.komori.shown).then(|| {
        m.komori.shown = s;
        s
    })
}

/// Un plafond ou se suspendre : un bloc plein.
fn ceiling(world: &World, p: [i32; 3]) -> bool {
    world.get(p).is_some_and(|(b, bm)| blocks::solid(b, bm) && opaque(b))
}

impl Server {
    /// Le noir des grottes ou nait une komori : lumiere 3 au plus, a l'abri du ciel, sur la pierre, de l'air pour
    /// son corps.
    pub(crate) fn bat_spot(&mut self, p: [i32; 3]) -> bool {
        let air = |q: [i32; 3], w: &World| w.get(q).is_some_and(|(b, _)| b == AIR);
        if !air(p, &self.world) || !air([p[0], p[1] + 1, p[2]], &self.world) {
            return false;
        }
        let floor = self.world.get([p[0], p[1] - 1, p[2]]).map(|x| x.0);
        if !floor.is_some_and(|b| matches!(b, STONE | SLATE) || shared::ishi::natural(b)) {
            return false;
        }
        let (sky, block) = self.light_levels(p, true, 0);
        sky < 15 && sky.max(block) <= 3
    }

    /// EPICUBE_DEMO=komori : une grotte basse devant le joueur, eclairee pres de lui ; des komori suspendues au
    /// plafond, d'autres en vol.
    pub(crate) fn demo_komori(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        0..=3 => AIR,
                        -1 => STONE,
                        _ if dy < 0 => STONE,
                        4 if z >= 0 => STONE,
                        _ => AIR,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (k, (x, z, hang)) in [(-3.0, 8.0, true), (-1.0, 9.0, true), (2.0, 7.0, true), (4.0, 10.0, true), (0.0, 6.0, false), (3.0, 5.0, false)].into_iter().enumerate() {
            let id = self.next_drop;
            let y = if hang { o[1] as f64 + 4.0 - 0.9 } else { o[1] as f64 + 1.6 + 0.3 * k as f64 };
            self.spawn_mob(mk::KOMORI, Vec3::new(o[0] as f64 + x + 0.5, y, o[2] as f64 + z + 0.5), 0.0, 6.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.komori.hanging = hang;
                m.yaw = std::f64::consts::PI;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de komori.
    pub(super) fn komori_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)]) {
        let (hw, h) = m.dims();
        let top = cell(m.pos + Vec3::Y * (h + 0.05));
        if m.komori.hanging {
            let near = players.iter().any(|p| p.1.distance(m.pos) < 4.0);
            if !ceiling(&self.srv.world, top) || near {
                m.komori.hanging = false;
                self.sound(cell(m.pos), shared::proto::sound::KOMORI, S_TAKEOFF);
            } else {
                if self.rng.range(0, 200) == 0 {
                    m.yaw = self.rng.d() * std::f64::consts::TAU;
                }
                m.vel = Vec3::ZERO;
                m.pos.y = top[1] as f64 - h;
                return;
            }
        }
        // Son but : libre, pas encore atteint ; une fois sur trente, un autre.
        let free = |w: &World, g: Vec3| w.get(cell(g)).is_some_and(|(b, _)| b == AIR) && w.get(cell(g + Vec3::Y)).is_some_and(|(b, _)| b == AIR);
        let stale = match m.komori.goal {
            None => true,
            Some(g) => !free(&self.srv.world, g) || g.distance(m.pos) < 2.0 || self.rng.range(0, 30) == 0,
        };
        if stale {
            let c = cell(m.pos);
            let r = |rng: &mut Rng| rng.range(0, 7) - rng.range(0, 7);
            let (dx, dz) = (r(&mut self.rng), r(&mut self.rng));
            let dy = self.rng.range(0, 6) - 2;
            m.komori.goal = Some(Vec3::new((c[0] + dx) as f64 + 0.5, (c[1] + dy) as f64 + 0.1, (c[2] + dz) as f64 + 0.5));
        }
        let g = m.komori.goal.unwrap_or(m.pos);
        let d = g - m.pos;
        let sign = |x: f64| if x.abs() < 0.05 { 0.0 } else { x.signum() };
        let want = Vec3::new(sign(d.x) * 4.0, sign(d.y) * 3.0, sign(d.z) * 4.0);
        m.vel += (want - m.vel) * 0.1;
        move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        if m.vel.x.abs() + m.vel.z.abs() > 0.05 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        }
        // Sous un bloc plein, une fois sur cent : elle s'y suspend.
        let top = cell(m.pos + Vec3::Y * (h + 0.05));
        if self.rng.range(0, 100) == 0 && ceiling(&self.srv.world, top) {
            m.komori.hanging = true;
            m.vel = Vec3::ZERO;
            m.pos.y = top[1] as f64 - h;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Une grotte fermee : sol et plafond de pierre, 4 blocs de haut, dans le noir.
    fn cave() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -10i32..=10 {
            for dx in -10i32..=10 {
                for dy in -2..=8 {
                    let wall = dx.abs() == 10 || dz.abs() == 10 || dy <= 0 || dy >= 5;
                    srv.world.set([8 + dx, 40 + dy, 8 + dz], if wall { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 41, 8])
    }

    /// D9j : suspendue, elle reste ; un joueur a 4 blocs l'envole ; elle vole sans tomber.
    #[test]
    fn a_bat_hangs_and_wakes() {
        let (mut srv, c) = cave();
        let id = srv.next_drop;
        srv.spawn_mob(mk::KOMORI, Vec3::new(c[0] as f64 + 0.5, 45.0 - 0.9, c[2] as f64 + 0.5), 0.0, 6.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().komori.hanging = true;
        for _ in 0..100 {
            srv.tick_mobs();
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.komori.hanging && (m.pos.y - 44.1).abs() < 1e-6, "suspendue ({})", m.pos);
        assert_eq!(m.komori.shown, st::HANGING);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 2.5, 41.0, c[2] as f64 + 0.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.tick_mobs();
        assert!(!srv.mobs.iter().find(|m| m.id == id).unwrap().komori.hanging, "le joueur l'a reveillee");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::KOMORI, pitch: S_TAKEOFF, .. })));
        srv.clients.remove(&1);
        let mut low: f64 = 99.0;
        for _ in 0..400 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if !m.komori.hanging {
                low = low.min(m.pos.y);
            }
        }
        assert!(srv.mobs.iter().any(|m| m.id == id), "elle vit encore");
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.hp == 6.0, "pas de chute");
        assert!(low >= 41.0, "elle vole ({low})");
    }

    /// D9j : elle nait dans le noir, pas a la lumiere.
    #[test]
    fn bats_need_the_dark() {
        let (mut srv, c) = cave();
        assert!(srv.bat_spot([c[0], c[1], c[2]]));
        srv.world.set([c[0] + 1, c[1], c[2]], TORCH, 0);
        assert!(!srv.bat_spot([c[0], c[1], c[2]]), "pres d'une torche");
        assert!(!srv.bat_spot([c[0], c[1] + 3, c[2]]), "pas de sol de pierre");
    }
}
