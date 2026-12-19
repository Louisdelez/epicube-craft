//! Le soufre des sources chaudes cote serveur (D15i ; les regles dans `shared::kanketsu`) : la pousse des iō-toge
//! sous l'iō-ishi, et les funki-ishi sous l'eau qui fument, somnolent et jaillissent.
use super::*;
use shared::kanketsu::{self as kk, Heat, ERUPTING, FUNKI, TOGE};

impl Server {
    /// La pousse d'une iō-toge qui pend (une chance sur 88 par tic, voir `kanketsu::growth`).
    pub(crate) fn toge_grow(&mut self, p: [i32; 3], m: u8) {
        if !shared::shonyu::down(m) || self.rng.d() >= shared::shonyu::GROW_CHANCE {
            return;
        }
        let coin = self.rng.range(0, 2) == 0;
        let cells = kk::growth(p, coin, |q| self.world.get(q).unwrap_or((AIR, 0)));
        for (q, m) in cells {
            self.world.set(q, TOGE, m);
        }
    }

    /// Une funki-ishi qu'un voisin ou le tic aleatoire reveille : sous l'eau, on la suit (elle somnole d'abord).
    pub(crate) fn funki_wake(&mut self, p: [i32; 3]) {
        let key = (self.dim, p);
        if self.funki.contains_key(&key) {
            return;
        }
        if let Some(h) = kk::depth(p, |q| self.world.get(q).unwrap_or((AIR, 0))) {
            let r = self.rng.d();
            self.funki.insert(key, kk::dormant_ticks(h, r));
        }
    }

    /// Un tick des funki-ishi suivies dans ce monde : le gaz a la surface (chaque seconde), puis la somnolence et
    /// le jet sur la roche ardente, le jet sans fin sur la lave ; ce que le jet porte.
    pub(crate) fn tick_funki(&mut self) {
        if self.funki.is_empty() {
            return;
        }
        let keys: Vec<(shared::terre::Terre, [i32; 3])> = self.funki.keys().copied().filter(|k| k.0 == self.dim).collect();
        for key in keys {
            let p = key.1;
            let Some((b, m)) = self.world.get(p) else { continue };
            let depth = kk::depth(p, |q| self.world.get(q).unwrap_or((AIR, 0)));
            let below = self.world.get([p[0], p[1] - 1, p[2]]).unwrap_or((AIR, 0));
            let (Some(h), FUNKI) = (depth, b) else {
                self.funki.remove(&key);
                if b == FUNKI && m & ERUPTING != 0 {
                    self.world.set(p, FUNKI, 0);
                }
                continue;
            };
            if self.tick % TPS as u64 == 0 {
                self.funki_gas(p, h);
            }
            let heat = kk::heat(below);
            let erupting = match heat {
                Heat::None => false,
                Heat::Continuous => {
                    if self.tick % (2 * TPS as u64) == 0 {
                        self.sound([p[0], p[1] + h, p[2]], shared::proto::sound::KANKETSU, 1);
                    }
                    true
                }
                Heat::Periodic => {
                    let left = self.funki.get_mut(&key).expect("suivie");
                    *left = left.saturating_sub(1);
                    let mut on = m & ERUPTING != 0;
                    if *left == 0 {
                        on = !on;
                        let r = self.rng.d();
                        *self.funki.get_mut(&key).expect("suivie") = if on { kk::erupt_ticks(h, r) } else { kk::dormant_ticks(h, r) };
                        if on {
                            self.sound([p[0], p[1] + h, p[2]], shared::proto::sound::KANKETSU, 0);
                        }
                    }
                    on
                }
            };
            let meta = if erupting { ERUPTING } else { 0 };
            if m != meta {
                self.world.set(p, FUNKI, meta);
            }
            if erupting {
                self.funki_lift(p, h);
            }
        }
    }

    /// Le gaz de la funki-ishi : la nausee (4 s, sans cesse rendue) pour qui se baigne a la surface, a trois blocs.
    fn funki_gas(&mut self, p: [i32; 3], h: i32) {
        let dim = self.dim;
        let world = &self.world;
        for c in self.clients.values_mut().filter(|c| c.ready && !c.dead && c.dim == dim) {
            let wet = [0.2, 1.62 * c.scale()].into_iter().any(|dy| {
                let q = [c.pos[0].floor() as i32, (c.pos[1] + dy).floor() as i32, c.pos[2].floor() as i32];
                kk::gassed(p, h, q) && world.get(q).is_some_and(|(b, _)| b == WATER)
            });
            if wet && c.effects.add(shared::effects::Effect::new(shared::effects::NAUSEA, 0, kk::NAUSEA_TICKS)) {
                c.effects_dirty = true;
            }
        }
    }

    /// Le jet porte les creatures et les objets de sa colonne jusqu'a son sommet (les joueurs, de leur cote).
    fn funki_lift(&mut self, p: [i32; 3], h: i32) {
        let top = kk::jet_top(p, h) as f64;
        let inside = |at: Vec3| at.x.floor() as i32 == p[0] && at.z.floor() as i32 == p[2] && at.y >= p[1] as f64 + 1.0 && at.y < top;
        let lift = kk::LIFT as f64;
        for m in self.mobs.iter_mut().filter(|m| inside(m.pos)) {
            m.vel.y = m.vel.y.max(lift);
        }
        for d in self.drops.iter_mut().filter(|d| inside(d.pos)) {
            d.vel.y = d.vel.y.max(lift);
        }
    }

    /// EPICUBE_DEMO=kanketsu : une source chaude au pied d'une falaise d'iō-ishi ; trois funki-ishi sous un, deux
    /// et trois blocs d'eau, sur de la roche ardente (la plus profonde jaillit deja) ou sur la lave (sans fin) ;
    /// sous un surplomb d'iō-ishi, des iō-toge d'une a trois cases, une soudee a celle qui monte du sol.
    pub(crate) fn demo_kanketsu(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let io = kk::io_block();
        for z in -4..=16 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                for dy in -6..0 {
                    self.world.set([p[0], o[1] + dy, p[2]], io, 0);
                }
                for dy in 0..24 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // Le bassin : trois creux d'eau de profondeur 1, 2, 3 au-dessus d'une funki-ishi chacun.
        for (k, (x, depth, lava)) in [(-5, 1, false), (0, 2, true), (5, 3, false)].into_iter().enumerate() {
            let c = [o[0] + x, o[1] - 1, o[2] + 9];
            for dx in -2..=2 {
                for dz in -2..=2 {
                    for dy in 0..depth {
                        self.world.set([c[0] + dx, c[1] - dy, c[2] + dz], WATER, 0);
                    }
                }
            }
            let f = [c[0], c[1] - depth, c[2]];
            self.world.set(f, FUNKI, 0);
            self.world.set([f[0], f[1] - 1, f[2]], if lava { LAVA } else { shared::awa::ARDENT }, 0);
            self.funki_wake(f);
            // La plus profonde jaillit deja.
            if k == 2 {
                self.world.set(f, FUNKI, ERUPTING);
                self.funki.insert((self.dim, f), 2000);
            }
        }
        // Le surplomb d'iō-ishi, ses epines.
        let roof = o[1] + 6;
        for x in -9..=-3 {
            for z in 2..=5 {
                self.world.set([o[0] + x, roof, o[2] + z], io, 0);
            }
        }
        let column = |s: &mut Self, x: i32, z: i32, n: usize, down: bool| {
            for (k, th) in shared::shonyu::column(n).into_iter().enumerate() {
                let y = if down { roof - 1 - k as i32 } else { o[1] + k as i32 };
                s.world.set([o[0] + x, y, o[2] + z], TOGE, shared::shonyu::meta(down, th));
            }
        };
        column(self, -8, 3, 1, true);
        column(self, -7, 3, 2, true);
        column(self, -6, 3, 3, true);
        column(self, -4, 3, 3, true);
        column(self, -4, 3, 3, false);
        column(self, -8, 4, 2, false);
        self.world.set([o[0] - 4, roof - 3, o[2] + 3], TOGE, shared::shonyu::meta(true, shared::shonyu::TIP_MERGE));
        self.world.set([o[0] - 4, o[1] + 2, o[2] + 3], TOGE, shared::shonyu::meta(false, shared::shonyu::TIP_MERGE));
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15i : sous l'iō-ishi, l'iō-toge pousse jusqu'a trois cases ; sans appui elle tombe et blesse ; la funki-ishi
    /// sous l'eau, sur la roche ardente, somnole puis jaillit et porte ce qui est au-dessus ; sur la lave, elle
    /// jaillit sans fin ; a sec, rien ; le gaz donne la nausee a qui se baigne.
    #[test]
    fn the_sulfur_grows_and_erupts() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for y in 190..=215 {
                    srv.world.set([x, y, z], if y < 195 { blocks::STONE } else { AIR }, 0);
                }
                srv.world.set([x, 215, z], kk::io_block(), 0);
            }
        }
        // L'epine pousse sous l'iō-ishi, trois cases au plus.
        srv.world.set([3, 214, 3], TOGE, shared::shonyu::meta(true, shared::shonyu::TIP));
        for _ in 0..40000 {
            srv.toge_grow([3, 214, 3], shared::shonyu::meta(true, shared::shonyu::BASE));
            srv.run_updates(1);
        }
        let hanging = (205..=214).filter(|y| srv.world.get([3, *y, 3]).is_some_and(|(b, m)| b == TOGE && shared::shonyu::down(m))).count();
        assert_eq!(hanging, 3, "trois cases au plus");
        // Le geyser : deux blocs d'eau sur une funki-ishi posee sur la roche ardente.
        let f = [8, 196, 8];
        srv.world.set([8, 195, 8], shared::awa::ARDENT, 0);
        srv.world.set(f, FUNKI, 0);
        srv.world.set([8, 197, 8], WATER, 0);
        srv.world.set([8, 198, 8], WATER, 0);
        srv.funki_wake(f);
        assert!(srv.funki.contains_key(&(srv.dim, f)));
        let mut erupted = false;
        for _ in 0..1300 {
            srv.tick_funki();
            if srv.world.get(f) == Some((FUNKI, ERUPTING)) {
                erupted = true;
                break;
            }
        }
        assert!(erupted, "le geyser jaillit apres sa somnolence");
        srv.drops.push(Drop { id: 99, stack: Stack::new(items::IO, 1), pos: Vec3::new(8.5, 201.0, 8.5), vel: Vec3::ZERO, age: 0.0, delay: 0.0, hp: 5.0 });
        srv.tick_funki();
        assert!(srv.drops.last().is_some_and(|d| d.vel.y >= kk::LIFT as f64 - 0.01), "le jet porte les objets");
        // Le gaz : un joueur qui se baigne a la surface prend la nausee.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [10.5, 198.0, 8.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.world.set([10, 198, 8], WATER, 0);
        while srv.tick % TPS as u64 != 0 {
            srv.tick += 1;
        }
        srv.tick_funki();
        assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::NAUSEA));
        // Sur la lave, sans fin ; l'eau partie, plus rien.
        srv.world.set([8, 195, 8], LAVA, 0);
        for _ in 0..3000 {
            srv.tick_funki();
            assert_eq!(srv.world.get(f), Some((FUNKI, ERUPTING)));
        }
        srv.world.set([8, 197, 8], AIR, 0);
        srv.world.set([8, 198, 8], AIR, 0);
        srv.tick_funki();
        assert_eq!(srv.world.get(f), Some((FUNKI, 0)));
        assert!(srv.funki.is_empty());
    }
}
