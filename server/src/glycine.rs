//! La glycine celeste (le chorus de Minecraft 26.3 ; les regles dans `shared::glycine`) : le serveur relie les tiges
//! a leurs voisines, brise au tick suivant ce qui ne tient plus (la liane s'effondre de proche en proche), fait
//! pousser les boutons aux ticks au hasard ; et la photo.
use super::*;
use shared::blocks::B;
use shared::glycine::{self, BUD, STEM};

impl Server {
    /// Le bloc d'une case pour les regles de la glycine (None : un chunk qui n'est pas la).
    fn glycine_get(&self, q: [i32; 3]) -> Option<B> {
        self.world.get(q).map(|x| x.0)
    }

    /// La piece de liane en `p` tient-elle ? Tant qu'un voisin n'est pas charge, on la croit.
    pub(crate) fn glycine_holds(&self, p: [i32; 3], b: B) -> bool {
        let near = shared::signal::DIRS6.iter().map(|d| shared::signal::add(p, *d)).chain(shared::signal::DIRS4.iter().map(|d| shared::signal::add(p, [d[0], -1, d[2]])));
        if near.into_iter().any(|q| self.glycine_get(q).is_none()) {
            return true;
        }
        let get = |q: [i32; 3]| self.glycine_get(q).unwrap_or(AIR);
        if b == STEM {
            glycine::stem_survives(get, p)
        } else {
            glycine::bud_survives(get, p)
        }
    }

    /// Un voisin a change : la tige se relie a nouveau ; ce qui ne tient plus se brisera au tick suivant.
    pub(crate) fn glycine_update(&mut self, p: [i32; 3], b: B, m: u8) {
        if b == STEM && shared::signal::DIRS6.iter().all(|d| self.glycine_get(shared::signal::add(p, *d)).is_some()) {
            let n = glycine::connections(|q| self.glycine_get(q).unwrap_or(AIR), p);
            if n != m {
                self.world.set(p, b, n);
            }
        }
        if !self.glycine_holds(p, b) {
            self.world.schedule(p, b, 1, 0);
        }
    }

    /// Un tick au hasard d'un bouton : il monte, se ramifie ou fane (ChorusFlowerBlock.randomTick).
    pub(crate) fn glycine_grow(&mut self, p: [i32; 3], age: u8) {
        if age >= glycine::DEAD || !self.arrive(shared::temps::GLYCINE) {
            return;
        }
        let world = &self.world;
        let rng = &mut self.rng;
        let get = |q: [i32; 3]| world.get(q).map_or(blocks::STONE, |x| x.0);
        let plan = glycine::grow(get, p, age, world.plafond() - 1, &mut |n| rng.range(0, n.max(1) as i32) as u32);
        if plan.is_empty() {
            return;
        }
        for (q, b, m) in &plan {
            self.world.set(*q, *b, *m);
        }
        for (q, b, _) in &plan {
            if *b == STEM {
                let n = glycine::connections(|x| self.glycine_get(x).unwrap_or(AIR), *q);
                self.world.set(*q, STEM, n);
            }
        }
        let dead = plan.iter().any(|x| x.1 == BUD && x.2 >= glycine::DEAD);
        for (q, b, _) in &plan {
            if *b == BUD {
                self.sound(*q, shared::proto::sound::GLYCINE, dead as u8);
            }
        }
    }

    /// La glycine pour la photo : un sol de pierre celeste ; trois arbres pousses d'un coup, et des boutons en vie.
    pub(crate) fn demo_glycine(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 8];
        for z in -10..=10 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::ZENITH_STONE, 0);
                for dy in 0..30 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (k, dx) in [-7, 0, 7].into_iter().enumerate() {
            let root = [o[0] + dx, o[1], o[2] + 3];
            let mut s = 977 + k as u64 * 31;
            let mut rng = |n: u32| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((s >> 33) as u32) % n.max(1)
            };
            let world = &self.world;
            let plan = glycine::tree(|q| world.get(q).map_or(AIR, |x| x.0), root, 5, world.plafond() - 1, &mut rng);
            for (q, b, m) in plan {
                self.world.set(q, b, m);
            }
        }
        // Des boutons en vie, de jeunes pousses devant.
        for (dx, age) in [(-3, 0), (3, 2)] {
            let p = [o[0] + dx, o[1], o[2] - 3];
            self.world.set(p, STEM, 0);
            self.world.set([p[0], p[1] + 1, p[2]], BUD, age);
            let n = glycine::connections(|q| self.glycine_get(q).unwrap_or(AIR), p);
            self.world.set(p, STEM, n);
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D13p : un bouton pose sur la pierre celeste pousse en liane ; casser le pied fait s'effondrer la liane,
    /// qui rend des peches ; la tige se relie a ses voisines ; une fleche casse le bouton.
    #[test]
    fn the_glycine_grows_and_collapses() {
        let mut srv = Server::new(7, None);
        srv.temps.hasard = Some(shared::temps::GLYCINE / 5.0);
        srv.world.ensure((0, 0));
        let o = [8, 200, 8];
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, o[1] - 1, z], blocks::ZENITH_STONE, 0);
            }
        }
        srv.world.set(o, BUD, 0);
        // Quelques centaines de ticks au hasard sur le bouton et ses pousses.
        for _ in 0..400 {
            let buds: Vec<[i32; 3]> = (0..16).flat_map(|x| (0..16).flat_map(move |z| (o[1]..o[1] + 40).map(move |y| [x, y, z]))).filter(|q| srv.world.get(*q).is_some_and(|(b, m)| b == BUD && m < glycine::DEAD)).collect();
            if buds.is_empty() {
                break;
            }
            for q in buds {
                srv.random_tick(q);
            }
            srv.run_updates(2);
        }
        let count = |srv: &Server, b: B| (0..16).flat_map(|x| (0..16).flat_map(move |z| (o[1]..o[1] + 40).map(move |y| [x, y, z]))).filter(|q| srv.world.get(*q).is_some_and(|x| x.0 == b)).count();
        let stems = count(&srv, STEM);
        assert!(stems >= 3 && count(&srv, BUD) >= 1, "{stems} tiges");
        // Toutes les tiges sont reliees comme il faut, et tiennent.
        for x in 0..16 {
            for z in 0..16 {
                for y in o[1]..o[1] + 40 {
                    if let Some((STEM, m)) = srv.world.get([x, y, z]) {
                        assert_eq!(m, glycine::connections(|q| srv.glycine_get(q).unwrap_or(AIR), [x, y, z]));
                        assert!(srv.glycine_holds([x, y, z], STEM));
                    }
                }
            }
        }
        assert_eq!(srv.world.get(o).map(|x| x.0), Some(STEM), "le pied est devenu tige");
        // On casse le pied : toute la liane s'effondre.
        srv.break_block(o, true);
        srv.run_updates(60);
        assert_eq!(count(&srv, STEM) + count(&srv, BUD), 0, "la liane s'est effondree");
        // Une tige posee de cote sur une tige portee se relie a elle.
        srv.world.set(o, STEM, 0);
        srv.world.set([o[0] + 1, o[1], o[2]], STEM, 0);
        srv.run_updates(3);
        assert_eq!(srv.world.get(o).map(|x| x.1), Some(1 << 0 | 1 << 3));
        assert_eq!(srv.world.get([o[0] + 1, o[1], o[2]]).map(|x| x.1), Some(1 << 1 | 1 << 3), "posee sur la pierre aussi");
        // Une fleche casse un bouton.
        srv.world.set([o[0], o[1] + 1, o[2]], BUD, 3);
        srv.run_updates(3);
        srv.spawn_shot_crit(Vec3::new(o[0] as f64 + 0.5, o[1] as f64 + 1.5, o[2] as f64 - 3.0), Vec3::new(0.0, 0.0, 40.0), 0, 2.0, false, None, None);
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert_eq!(srv.world.get([o[0], o[1] + 1, o[2]]).map(|x| x.0), Some(AIR), "la fleche a casse le bouton");
    }
}
