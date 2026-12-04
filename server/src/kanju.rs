//! Le kanju cote serveur (D15d ; les regles dans `shared::kanju`) : recense parmi les lieux des chunks charges, il
//! relit son cadre toutes les deux secondes, s'eveille ou s'endort, donne le pouvoir des marees, et frappe les
//! monstres de l'eau quand son cadre est complet (ConduitBlockEntity.serverTick).
use super::*;
use shared::effects as fx;
use shared::kanju::{self, ACTIVE, KANJU};
use shared::proto::sound;

impl Server {
    /// Dans l'eau ou sous la pluie (Entity.isInWaterOrRain) ?
    fn wet_or_rain(&self, pos: [f64; 3], h: f64) -> bool {
        let cell = |y: f64| [pos[0].floor() as i32, y.floor() as i32, pos[2].floor() as i32];
        let water = [pos[1], pos[1] + h * 0.5].iter().any(|y| self.world.get(cell(*y)).is_some_and(|(b, _)| b == WATER));
        water || self.precip_at(cell(pos[1] + h)) == meteo::Precip::Rain
    }

    /// Les kanju des chunks charges, toutes les deux secondes.
    pub(crate) fn tick_kanju(&mut self) {
        if self.tick % kanju::PERIOD != 0 {
            return;
        }
        let list: Vec<[i32; 3]> = self.world.pois.values().flatten().copied().filter(|p| self.world.get(*p).is_some_and(|(b, _)| b == KANJU)).collect();
        for p in list {
            let Some((_, m)) = self.world.get(p) else { continue };
            let n = kanju::frame_count(p, |q| self.world.get(q).unwrap_or((AIR, 0)));
            let active = n >= kanju::MIN_FRAME;
            if active != (m & ACTIVE != 0) {
                self.world.set(p, KANJU, m ^ ACTIVE);
                self.sound(p, sound::KANJU, if active { 0 } else { 1 });
            } else if active && self.tick % (kanju::PERIOD * 2) == 0 {
                self.sound(p, sound::KANJU, 3);
            }
            if active {
                self.kanju_give(p, n);
                if n >= kanju::FULL_FRAME {
                    self.kanju_hunt(p);
                }
            }
        }
    }

    /// Le pouvoir des marees aux joueurs dans l'eau ou sous la pluie, a portee, jusqu'en haut du monde.
    fn kanju_give(&mut self, p: [i32; 3], n: usize) {
        let r = kanju::range(n);
        let (x, y, z) = (p[0] as f64, p[1] as f64, p[2] as f64);
        let dim = self.dim;
        let near: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim)
            .filter(|(_, c)| {
                let [px, py, pz] = c.pos;
                px + 0.3 > x - r && px - 0.3 < x + 1.0 + r && pz + 0.3 > z - r && pz - 0.3 < z + 1.0 + r && py + 1.8 > y - r
            })
            .filter(|(_, c)| self.wet_or_rain(c.pos, 1.8))
            .map(|(id, _)| *id)
            .collect();
        for id in near {
            self.give_effect(id, fx::Effect::new(fx::CONDUIT_POWER, 0, kanju::POWER_TICKS));
        }
    }

    /// Le cadre complet : le monstre le plus proche, dans l'eau ou sous la pluie a huit blocs, prend quatre.
    fn kanju_hunt(&mut self, p: [i32; 3]) {
        let c = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        let r = kanju::HUNT_RANGE;
        let target = self
            .mobs
            .iter()
            .filter(|m| m.hp > 0.0 && shared::mobs::hostile(m.kind))
            .filter(|m| (m.pos.x - c.x).abs() <= r + 0.5 && (m.pos.y - c.y).abs() <= r + 0.5 && (m.pos.z - c.z).abs() <= r + 0.5)
            .filter(|m| self.wet_or_rain([m.pos.x, m.pos.y, m.pos.z], shared::mobs::size(m.kind).1))
            .min_by(|a, b| a.pos.distance(c).total_cmp(&b.pos.distance(c)))
            .map(|m| m.id);
        if let Some(id) = target {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.hp -= kanju::HUNT_DAMAGE;
            }
            self.broadcast(ServerMsg::MobHurt { id }, None);
            self.sound(p, sound::KANJU, 2);
        }
    }

    /// EPICUBE_DEMO=kanju : le kanju dans l'eau, au milieu de son cadre de pierre de Ryugu (ouvert devant) ; un
    /// kanju endormi a cote, hors de l'eau.
    pub(crate) fn demo_kanju(&mut self) {
        use shared::ishi::{self, RYUGU, RYUGU_BRIQUES};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let c = [o[0], o[1] + 2, o[2] + 7];
        for z in -4..=12 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, ishi::block(RYUGU_BRIQUES), 0);
                for dy in 0..9 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // L'eau autour du kanju (5 x 5 x 5), sans la deborder : on la pose, puis le cadre par-dessus.
        for dx in -2..=2 {
            for dy in -2..=2 {
                for dz in -2..=2 {
                    self.world.set([c[0] + dx, c[1] + dy, c[2] + dz], WATER, 0);
                }
            }
        }
        // Le cadre, sans la croix de devant (pour voir le kanju) : trente-trois pierres, il veille sans chasser.
        for d in kanju::frame().into_iter().filter(|d| d[2] != -2) {
            self.world.set([c[0] + d[0], c[1] + d[1], c[2] + d[2]], if d[1] == 0 && d[2] == 0 { shared::ryugu::TORO } else { ishi::block(RYUGU) }, 0);
        }
        self.world.set(c, KANJU, kanju::WET);
        self.world.set([o[0] - 4, o[1], o[2] + 3], KANJU, 0);
        self.time = 5000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15d : le kanju dans l'eau, son cadre de seize pierres, s'eveille et donne le pouvoir des marees au joueur dans
    /// l'eau ; une pierre de moins, il s'endort ; casse, il laisse son eau.
    #[test]
    fn the_kanju_wakes_and_gives_the_tide() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 200, 8];
        for dx in -3..=3 {
            for dy in -3..=3 {
                for dz in -3..=3 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], blocks::STONE, 0);
                }
            }
        }
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], WATER, 0);
                }
            }
        }
        let frame = kanju::frame();
        let stone = shared::ishi::block(shared::ishi::RYUGU);
        for d in frame.iter().take(16) {
            srv.world.set([c[0] + d[0], c[1] + d[1], c[2] + d[2]], stone, 0);
        }
        srv.world.set(c, KANJU, kanju::WET);
        // Un joueur dans l'eau, pres de lui.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 1.5, c[1] as f64, c[2] as f64 + 0.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.tick = kanju::PERIOD - 1;
        srv.tick += 1;
        srv.tick_kanju();
        assert_eq!(srv.world.get(c), Some((KANJU, kanju::WET | ACTIVE)));
        assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == fx::CONDUIT_POWER && e.ticks == kanju::POWER_TICKS));
        // Une pierre de moins : il s'endort.
        let d = frame[0];
        srv.world.set([c[0] + d[0], c[1] + d[1], c[2] + d[2]], blocks::STONE, 0);
        srv.tick += kanju::PERIOD;
        srv.tick_kanju();
        assert_eq!(srv.world.get(c), Some((KANJU, kanju::WET)));
        // Casse, il laisse son eau.
        srv.break_block(c, false);
        assert_eq!(srv.world.get(c), Some((WATER, 0)));
    }
}
