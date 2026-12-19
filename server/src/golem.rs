//! La kabocha sculptee, tete des golems (CarvedPumpkinBlock) ; le golem d'akagane viendra la chercher.
use super::*;
use shared::blocks;
use shared::signal::{index4, DIRS4};

impl Server {
    /// Les cisailles sculptent la kabocha visee en `pos` (par la face qui donne sur `place`) : le visage se tourne
    /// vers cette face, ou vers le joueur s'il vise le dessus ou le dessous ; quatre graines tombent devant
    /// (PumpkinBlock.useItemOn) ; les cisailles s'usent d'un cran (pas en creatif).
    pub(crate) fn carve_kabocha(&mut self, id: u32, pos: [i32; 3], place: [i32; 3]) {
        let face = [place[0] - pos[0], place[1] - pos[1], place[2] - pos[2]];
        let Some(c) = self.clients.get(&id) else { return };
        let look = [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()];
        let dir = if face[1] != 0 || face == [0, 0, 0] { index4([-look[0], 0.0, -look[2]]) } else { index4([face[0] as f64, 0.0, face[2] as f64]) };
        let d = DIRS4[dir as usize];
        self.world.set(pos, blocks::CARVED_KABOCHA, dir);
        let at = Vec3::new(pos[0] as f64 + 0.5 + d[0] as f64 * 0.65, pos[1] as f64 + 0.1, pos[2] as f64 + 0.5 + d[2] as f64 * 0.65);
        // 0,05 bloc par tick vers l'avant, un peu de hasard, et 0,05 vers le haut.
        let vel = Vec3::new(d[0] as f64 + self.rng.d() * 0.4, 1.0, d[2] as f64 + self.rng.d() * 0.4);
        self.spawn_drop(at, vel, Stack::new(items::KABOCHA_SEEDS, 4), 0.5);
        self.sound(pos, shared::proto::sound::LEASH, 3);
        let roll = self.rng.d();
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.wear(1, roll);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;
    use std::sync::mpsc;

    /// Les cisailles sur une kabocha : sculptee, tournee vers la face visee, quatre graines ; la kabocha-chochin
    /// eclaire ; posee, la kabocha sculptee regarde le joueur.
    #[test]
    fn kabocha_is_carved_with_shears() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 3.5]);
        cl.ready = true;
        cl.yaw = std::f64::consts::PI;
        cl.inv[0] = Some(Stack::new(items::SHEARS, 1));
        srv.clients.insert(1, cl);
        let k = [c[0], c[1] + 1, c[2]];
        srv.world.set(k, KABOCHA, 0);
        // La face +z, du cote du joueur.
        srv.use_item(1, Some((k, [k[0], k[1], k[2] + 1])));
        assert_eq!(srv.world.get(k), Some((CARVED_KABOCHA, 2)));
        assert_eq!(srv.drops.iter().map(|d| (d.stack.id, d.stack.n)).collect::<Vec<_>>(), vec![(items::KABOCHA_SEEDS, 4)]);
        assert_eq!(tile(CARVED_KABOCHA, 2, 4), t::KABOCHA_FACE);
        assert_eq!(tile(CARVED_KABOCHA, 2, 0), t::KABOCHA_SIDE);
        // Par le dessus : le visage vers le joueur (il regarde vers -z, le visage vers +z).
        let k2 = [c[0] + 2, c[1] + 1, c[2]];
        srv.world.set(k2, KABOCHA, 0);
        srv.use_item(1, Some((k2, [k2[0], k2[1] + 1, k2[2]])));
        assert_eq!(srv.world.get(k2), Some((CARVED_KABOCHA, 2)));
        // Posee, la kabocha-chochin regarde le joueur et eclaire de 15.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(KABOCHA_LANTERN as shared::items::Id, 1));
        let on = [c[0] - 2, c[1] + 1, c[2]];
        srv.use_item(1, Some(([on[0], on[1] - 1, on[2]], on)));
        assert_eq!(srv.world.get(on), Some((KABOCHA_LANTERN, 2)));
        assert_eq!(emit(KABOCHA_LANTERN, 2), 15);
    }

    /// Le tansu d'akagane s'ouvre, garde ses 27 cases quand il verdit, et la tremie le remplit.
    #[test]
    fn copper_chest_keeps_its_contents() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let p = [8, 300, 8];
        srv.world.set(p, COPPER_CHEST, 0);
        srv.world.chests.insert(p, vec![None; 27]);
        srv.world.chests.get_mut(&p).unwrap()[0] = Some(Stack::new(items::KABOCHA_SEEDS, 3));
        srv.world.set(p, COPPER_CHEST + 1, 0);
        assert_eq!(srv.world.chests.get(&p).and_then(|v| v[0]).map(|s| s.n), Some(3));
        assert!(is_chest(COPPER_CHEST + 7) && !is_chest(COPPER_BLOCK));
        assert_eq!(container_slots(COPPER_CHEST), 27);
        // Il s'ouvre, sauf sous un bloc plein (comme tout coffre) ; un tansu pose dessus ne le bloque pas.
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 2.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let side = [p[0], p[1], p[2] + 1];
        srv.world.set([p[0], p[1] + 1, p[2]], STONE, 0);
        srv.use_item(1, Some((p, side)));
        assert!(matches!(srv.clients[&1].window, Win::None), "une pierre dessus le garde ferme");
        srv.world.set([p[0], p[1] + 1, p[2]], CHEST, 0);
        srv.use_item(1, Some((p, side)));
        assert!(matches!(srv.clients[&1].window, Win::Chest(q) if q == p));
    }
}
