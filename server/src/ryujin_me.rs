//! L'Œil de Ryūjin et le daiza (les regles dans `shared::jingu`) : lance a la surface d'un monde de la generation 2,
//! l'oeil file vers le Chika-jingū le plus proche et retombe en objet quatre fois sur cinq (EnderEyeItem, EyeOfEnder) ;
//! pose sur un daiza vide, il s'y loge, et la porte de lune s'ouvre quand les douze daiza d'un anneau ont leur oeil.
use super::*;
use shared::jingu;

/// Le genre de projectile que voit le client : sa course est renvoyee tous les deux ticks.
pub(crate) const KIND: shared::mobs::Espece = 20;

/// Un oeil en vol.
pub(crate) struct Eye {
    id: u32,
    pos: [f64; 3],
    /// En blocs par tick.
    vel: [f64; 3],
    target: [f64; 3],
    age: u32,
    /// Il retombe en objet (quatre fois sur cinq) ; sinon il se brise.
    survive: bool,
}

impl Server {
    /// Lance l'oeil tenu vers le sanctuaire le plus proche. Faux s'il n'y en a pas (hors de la surface, ou dans un
    /// monde de la generation 1) : l'oeil reste en main.
    pub(crate) fn throw_eye(&mut self, id: u32) -> bool {
        let seed = self.world.graine();
        if self.dim != shared::terre::JAPON || !seed.deep() {
            return false;
        }
        let Some(c) = self.clients.get(&id).filter(|c| !c.dead && c.held() == Some(jingu::RYUJIN_ME)) else { return false };
        let from = [c.pos[0], c.pos[1] + 0.9, c.pos[2]];
        let Some(home) = nearest_jingu(seed, from[0], from[2]) else { return false };
        let target = jingu::aim(from, home);
        let survive = self.rng.range(0, 5) > 0;
        let c = self.clients.get_mut(&id).unwrap();
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = c.inv[c.sel].filter(|s| s.n > 1).map(|s| Stack { n: s.n - 1, ..s });
            c.inv_dirty = true;
        }
        let eid = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::ProjSpawn { id: eid, pos: from, vel: [0.0; 3], kind: KIND }, None);
        self.sound(cell(from), shared::proto::sound::JINGU, 2);
        self.eyes.push(Eye { id: eid, pos: from, vel: [0.0; 3], target, age: 0, survive });
        true
    }

    /// Les yeux volent ; au bout de quatre secondes, ils retombent ou se brisent.
    pub(crate) fn tick_eyes(&mut self) {
        let (mut done, mut moved) = (Vec::new(), Vec::new());
        for e in self.eyes.iter_mut() {
            jingu::fly(&mut e.pos, &mut e.vel, e.target);
            e.age += 1;
            if e.age > jingu::FLIGHT {
                done.push(e.id);
            } else if e.age % 2 == 0 {
                let vel = [e.vel[0] * TPS as f64, e.vel[1] * TPS as f64, e.vel[2] * TPS as f64];
                moved.push(ServerMsg::ProjSpawn { id: e.id, pos: e.pos, vel, kind: KIND });
            }
        }
        for msg in moved {
            self.broadcast(msg, None);
        }
        for id in done {
            let Some(i) = self.eyes.iter().position(|e| e.id == id) else { continue };
            let e = self.eyes.remove(i);
            self.broadcast(ServerMsg::ProjRemove { id }, None);
            if e.survive {
                self.sound(cell(e.pos), shared::proto::sound::JINGU, 4);
                self.spawn_drop(Vec3::from(e.pos), Vec3::ZERO, Stack::new(jingu::RYUJIN_ME, 1), 0.0);
            } else {
                self.sound(cell(e.pos), shared::proto::sound::JINGU, 3);
            }
        }
    }

    /// L'oeil tenu se loge dans un daiza vide ; l'anneau complet, la porte de lune s'ouvre (EnderEyeItem.useOn).
    pub(crate) fn daiza_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        if jingu::has_eye(m) || self.clients.get(&id).and_then(|c| c.held()) != Some(jingu::RYUJIN_ME) {
            return false;
        }
        let c = self.clients.get_mut(&id).unwrap();
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = c.inv[c.sel].filter(|s| s.n > 1).map(|s| Stack { n: s.n - 1, ..s });
            c.inv_dirty = true;
        }
        self.world.set(pos, jingu::DAIZA, m | jingu::EYE);
        self.sound(pos, shared::proto::sound::JINGU, 0);
        if let Some(center) = jingu::portal_center(|p| self.world.get(p), pos) {
            for p in jingu::portal_cells(center) {
                self.world.set(p, blocks::ZENITH_PORTAL, shared::ryujin::OPENED);
            }
            // Le bruit de la porte qui s'ouvre s'entend partout (END_PORTAL_SPAWN, global ; regle `sons_pour_tous`).
            self.global_sound(center, shared::proto::sound::JINGU, 1);
        }
        true
    }
}

fn cell(p: [f64; 3]) -> [i32; 3] {
    [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32]
}

/// Le Chika-jingū le plus proche (ConcentricRingsStructurePlacement : tous les sanctuaires comptent, a toute distance) :
/// le milieu de son chunk de depart, a hauteur de son plancher.
pub(crate) fn nearest_jingu(seed: shared::gen::Seed, x: f64, z: f64) -> Option<[f64; 3]> {
    let rings = shared::haichi::rings(seed);
    let (cx, cz) = rings.iter().min_by(|a, b| {
        let d = |c: &(i32, i32)| (c.0 as f64 * 16.0 + 8.0 - x).powi(2) + (c.1 as f64 * 16.0 + 8.0 - z).powi(2);
        d(a).total_cmp(&d(b))
    })?;
    let (bx, bz) = (cx * 16 + 8, cz * 16 + 8);
    let y = shared::structures::layout_at(seed, shared::structures::JINGU_SET, *cx, *cz).map_or(seed.sea() - 40, |l| l.site.y);
    Some([bx as f64 + 0.5, y as f64, bz as f64 + 0.5])
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::jingu::{DAIZA, RYUJIN_ME};

    /// Un serveur de la generation 2 (ou 1) et un joueur.
    fn setup(gen: u8) -> (Server, u32, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(20251, None);
        srv.world.gen = gen;
        srv.world.ensure((0, 0));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 150.0, 0.5]);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        (srv, 1, rx)
    }

    /// E7a : un oeil lance file vers le Chika-jingū le plus proche (douze blocs dans sa direction, huit plus haut),
    /// retombe en objet ou se brise au bout de quatre secondes ; dans un monde de la generation 1, il reste en main.
    #[test]
    fn the_eye_of_ryujin_points_the_way() {
        let (mut srv, id, _rx) = setup(shared::gen::GEN);
        let seed = srv.world.graine();
        let home = nearest_jingu(seed, 0.0, 0.0).unwrap();
        assert!(home[0].hypot(home[2]) > 1200.0, "le premier anneau : {home:?}");
        let c = srv.clients.get_mut(&id).unwrap();
        c.mode = shared::rules::SURVIVAL;
        c.inv[c.sel] = Some(Stack::new(RYUJIN_ME, 2));
        let start = c.pos;
        assert!(srv.throw_eye(id));
        assert_eq!(srv.clients[&id].inv[srv.clients[&id].sel].map(|s| s.n), Some(1));
        let mut max_up = 0.0f64;
        let mut last = srv.eyes[0].pos;
        for _ in 0..jingu::FLIGHT {
            srv.tick_eyes();
            if let Some(e) = srv.eyes.first() {
                max_up = max_up.max(e.pos[1] - start[1]);
                last = e.pos;
            }
        }
        // Il est parti vers le sanctuaire, en montant.
        let (dx, dz) = (last[0] - start[0], last[2] - start[2]);
        let (hx, hz) = (home[0] - start[0], home[2] - start[2]);
        assert!(dx * hx + dz * hz > 0.0, "dans la bonne direction");
        assert!(dx.hypot(dz) > 2.0 && dx.hypot(dz) < 13.0, "{} blocs", dx.hypot(dz));
        assert!(max_up > 3.0, "il monte : {max_up}");
        srv.tick_eyes();
        assert!(srv.eyes.is_empty());
        // Quatre fois sur cinq il retombe : sur cent lancers, bien plus de la moitie.
        let mut back = 0;
        for _ in 0..100 {
            let c = srv.clients.get_mut(&id).unwrap();
            c.inv[c.sel] = Some(Stack::new(RYUJIN_ME, 1));
            let before = srv.drops.len();
            assert!(srv.throw_eye(id));
            for _ in 0..=jingu::FLIGHT {
                srv.tick_eyes();
            }
            back += (srv.drops.len() > before) as u32;
        }
        assert!((60..=95).contains(&back), "{back} yeux retombes");
        // La generation 1 n'a pas de sanctuaire : l'oeil reste en main.
        let (mut old, id, _rx2) = setup(1);
        let c = old.clients.get_mut(&id).unwrap();
        c.inv[c.sel] = Some(Stack::new(RYUJIN_ME, 1));
        assert!(!old.throw_eye(id));
        let _ = DAIZA;
    }

    /// E7a : douze yeux dans douze daiza tournes vers le centre ouvrent la porte de lune dans les neuf cases du milieu ;
    /// un daiza qui regarde ailleurs, ou un oeil qui manque, la laisse fermee ; un daiza garni ne prend pas d'oeil.
    #[test]
    fn twelve_eyes_open_the_moon_gate() {
        let (mut srv, id, _rx) = setup(shared::gen::GEN);
        let y = 150;
        let c0 = [3, y, 3];
        let ring = jingu::ring();
        for (o, f) in ring {
            srv.world.set([c0[0] + o[0], y, c0[2] + o[1]], DAIZA, jingu::meta(f, false));
        }
        // Un daiza de travers : rien ne s'ouvre.
        let (o0, f0) = ring[0];
        srv.world.set([c0[0] + o0[0], y, c0[2] + o0[1]], DAIZA, jingu::meta(f0 ^ 1, true));
        let c = srv.clients.get_mut(&id).unwrap();
        c.mode = shared::rules::SURVIVAL;
        c.inv[c.sel] = Some(Stack::new(RYUJIN_ME, 64));
        for (o, _) in &ring[1..] {
            assert!(srv.daiza_use(id, [c0[0] + o[0], y, c0[2] + o[1]], srv.world.get([c0[0] + o[0], y, c0[2] + o[1]]).unwrap().1));
        }
        assert_ne!(srv.world.get(c0).map(|b| b.0), Some(blocks::ZENITH_PORTAL));
        assert_eq!(srv.clients[&id].inv[srv.clients[&id].sel].map(|s| s.n), Some(64 - 11));
        // Garni, il refuse un autre oeil.
        let p1 = [c0[0] + ring[1].0[0], y, c0[2] + ring[1].0[1]];
        assert!(!srv.daiza_use(id, p1, srv.world.get(p1).unwrap().1));
        // Remis droit et vide, puis garni : la porte s'ouvre.
        let p0 = [c0[0] + o0[0], y, c0[2] + o0[1]];
        srv.world.set(p0, DAIZA, jingu::meta(f0, false));
        assert!(srv.daiza_use(id, p0, srv.world.get(p0).unwrap().1));
        for p in jingu::portal_cells(c0) {
            assert_eq!(srv.world.get(p), Some((blocks::ZENITH_PORTAL, shared::ryujin::OPENED)), "{p:?}");
        }
        assert_eq!(srv.world.get([c0[0] + 2, y, c0[2] + 2]).map(|b| b.0), Some(AIR), "les coins restent vides");
    }
}
