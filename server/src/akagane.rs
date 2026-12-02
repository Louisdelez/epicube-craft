//! L'akagane ouvrage dans le monde (voir shared::copper) : la patine qui gagne au hasard des ticks, la cire du
//! rayon de miel, la hache qui retire la cire ou gratte la patine, la foudre qui nettoie le metal.
use super::*;
use shared::blocks::B;
use shared::copper;
use shared::signal::add;

impl Server {
    /// Un bloc d'akagane non cire essaie de passer a la patine suivante : une fois sur 17,6, et selon l'age des
    /// blocs d'akagane non cires a 4 pas au plus (ChangeOverTimeBlock de Minecraft). Il garde sa meta (sa
    /// position de demi-bloc ou de marche, l'etat de l'ampoule).
    pub(crate) fn tick_copper(&mut self, p: [i32; 3], b: B, m: u8, next: B) {
        if self.rng.f() >= copper::TICK_CHANCE {
            return;
        }
        let Some(own) = copper::weathering(b) else { return };
        let ages: Vec<u8> = copper::scan_offsets().filter_map(|d| self.world.get(add(p, d)).and_then(|(nb, _)| copper::weathering(nb))).collect();
        if let Some(c) = copper::chance(own, ages) {
            if self.rng.f() < c {
                self.world.set(p, next, m);
            }
        }
    }

    /// Le clic droit sur l'akagane ouvrage : le rayon de miel le cire (il ne vieillit plus), la hache retire la
    /// cire ou, sinon, gratte une patine (le HoneycombItem et la hache de Minecraft). Il faut pouvoir batir ; avec
    /// un bouclier dans l'autre main, la hache ne gratte qu'accroupi, pour laisser le bouclier se lever. Le rayon
    /// se consomme, la hache s'use d'un cran (rien en creatif). Renvoie vrai si l'objet a servi.
    pub(crate) fn work_copper(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        let Some((b, m)) = self.world.get(pos) else { return false };
        if copper::of(b).is_none() || !shared::rules::builds(c.mode) {
            return false;
        }
        let axe = matches!(items::tool(st.id), Some((items::AXE, _)));
        let (new, what) = if st.id == items::MITSURO {
            match copper::waxed(b) {
                Some(w) => (w, 0),
                None => return false,
            }
        } else if axe {
            if c.offhand.is_some_and(|o| o.id == items::SHIELD) && !c.sneaking {
                return false;
            }
            match (copper::unwaxed(b), copper::previous(b)) {
                (Some(u), _) => (u, 1),
                (None, Some(p)) => (p, 2),
                _ => return false,
            }
        } else {
            return false;
        };
        if !self.world.set(pos, new, m) {
            return false;
        }
        self.sound(pos, shared::proto::sound::COPPER, what);
        if axe {
            self.wear_held(id);
        } else if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
            c.inv_dirty = true;
        }
        true
    }

    /// La foudre frappe le bloc `struck` : de l'akagane non cire redevient neuf ; s'il est d'akagane (cire ou
    /// non), 3 a 5 chemins partent de lui, chacun de 1 a 8 pas : a chaque pas, l'un de dix blocs tires dans le
    /// cube de 3 x 3 x 3 autour, s'il est d'akagane non cire, perd une patine et devient le pas suivant
    /// (LightningBolt.clearCopperOnLightningStrike).
    pub(crate) fn lightning_cleans_copper(&mut self, struck: [i32; 3]) {
        let Some((b, m)) = self.world.get(struck) else { return };
        if copper::of(b).is_none() {
            return;
        }
        if let Some(f) = copper::first(b) {
            self.world.set(struck, f, m);
        }
        let walks = self.rng.range(3, 6);
        for _ in 0..walks {
            let steps = self.rng.range(1, 9);
            let mut at = struck;
            for _ in 0..steps {
                let mut found = None;
                for _ in 0..10 {
                    let q = [at[0] + self.rng.range(-1, 2), at[1] + self.rng.range(-1, 2), at[2] + self.rng.range(-1, 2)];
                    if let Some((qb, qm)) = self.world.get(q).filter(|(qb, _)| copper::weathering(*qb).is_some()) {
                        if let Some(prev) = copper::previous(qb) {
                            self.world.set(q, prev, qm);
                        }
                        found = Some(q);
                        break;
                    }
                }
                match found {
                    Some(q) => at = q,
                    None => break,
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;
    use std::sync::mpsc::{self, Receiver};

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> (u32, Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        (1, rx)
    }

    /// Un bloc seul finit rokusho, en passant par chaque patine ; un bloc cire ne bouge plus ; un voisin plus
    /// jeune retient les plus vieux.
    #[test]
    fn copper_weathers_step_by_step() {
        let (mut srv, c) = lab();
        let p = [c[0], c[1] + 1, c[2]];
        srv.world.set(p, CUT_COPPER_STAIRS, 5);
        let mut seen = vec![CUT_COPPER_STAIRS];
        for _ in 0..4000 {
            srv.random_tick(p);
            let (b, m) = srv.world.get(p).unwrap();
            assert_eq!(m, 5, "la marche garde son sens");
            if *seen.last().unwrap() != b {
                seen.push(b);
            }
        }
        assert_eq!(seen, [CUT_COPPER_STAIRS, CUT_COPPER_STAIRS + 1, CUT_COPPER_STAIRS + 2, CUT_COPPER_STAIRS + 3]);
        // Cire, il reste neuf.
        let waxed = copper::waxed(COPPER_BLOCK).unwrap();
        srv.world.set(p, waxed, 0);
        for _ in 0..4000 {
            srv.random_tick(p);
        }
        assert_eq!(srv.world.get(p).unwrap().0, waxed);
        // Un bloc neuf non cire a 4 pas retient un bloc terni ; a 5 pas, plus.
        let old = [c[0] + 1, c[1] + 1, c[2]];
        srv.world.set(p, COPPER_BLOCK, 0);
        srv.world.set(old, COPPER_BLOCK + 1, 0);
        for _ in 0..4000 {
            srv.random_tick(old);
        }
        assert_eq!(srv.world.get(old).unwrap().0, COPPER_BLOCK + 1);
        srv.world.set(p, AIR, 0);
        srv.world.set([old[0] + 5, old[1], old[2]], COPPER_BLOCK, 0);
        for _ in 0..4000 {
            srv.random_tick(old);
        }
        assert_eq!(srv.world.get(old).unwrap().0, COPPER_BLOCK + 3);
    }

    /// Le rayon de miel cire et se consomme ; la hache retire la cire, puis gratte la patine, et s'use ; rien
    /// sur un bloc neuf non cire, ni en aventure.
    #[test]
    fn honeycomb_waxes_and_axe_scrapes() {
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let p = [c[0] + 1, c[1] + 1, c[2]];
        let up = [p[0], p[1] + 1, p[2]];
        srv.world.set(p, CUT_COPPER_SLAB + 2, 1);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::MITSURO, 3));
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p), Some((CUT_COPPER_SLAB + 6, 1)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().n, 2);
        // Deja cire : le rayon ne sert plus.
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().n, 2);
        let axe = items::tool_id(items::AXE, 1);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(axe, 1));
        for want in [CUT_COPPER_SLAB + 2, CUT_COPPER_SLAB + 1, CUT_COPPER_SLAB] {
            srv.use_item(id, Some((p, up)));
            assert_eq!(srv.world.get(p), Some((want, 1)));
        }
        let worn = srv.clients[&id].inv[0].unwrap().dur;
        assert!(worn < items::max_dur(axe), "la hache s'use");
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p), Some((CUT_COPPER_SLAB, 1)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().dur, worn, "rien a gratter, rien d'use");
        let heard: Vec<(u8, u8)> = rx.try_iter().filter_map(|m| if let ServerMsg::Sound { kind, pitch, .. } = m { Some((kind, pitch)) } else { None }).collect();
        let copper_sounds: Vec<u8> = heard.iter().filter(|(k, _)| *k == shared::proto::sound::COPPER).map(|(_, p)| *p).collect();
        assert_eq!(copper_sounds, [0, 1, 2, 2]);
        // Un bouclier dans l'autre main : la hache ne gratte qu'accroupi.
        srv.world.set(p, COPPER_BLOCK + 3, 0);
        srv.clients.get_mut(&id).unwrap().offhand = Some(Stack::new(items::SHIELD, 1));
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p).unwrap().0, COPPER_BLOCK + 3);
        srv.clients.get_mut(&id).unwrap().sneaking = true;
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p).unwrap().0, COPPER_BLOCK + 2);
        // En aventure, on ne touche a rien.
        srv.clients.get_mut(&id).unwrap().mode = shared::rules::ADVENTURE;
        srv.use_item(id, Some((p, up)));
        assert_eq!(srv.world.get(p).unwrap().0, COPPER_BLOCK + 2);
    }

    /// La foudre remet a neuf le bloc frappe et nettoie l'akagane autour, jamais la cire.
    #[test]
    fn lightning_cleans_copper() {
        let (mut srv, c) = lab();
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.set([c[0] + dx, c[1] + 1, c[2] + dz], COPPER_BLOCK + 3, 0);
            }
        }
        let waxed = [c[0] + 1, c[1] + 1, c[2]];
        srv.world.set(waxed, COPPER_BLOCK + 7, 0);
        let struck = [c[0], c[1] + 1, c[2]];
        srv.lightning_cleans_copper(struck);
        assert_eq!(srv.world.get(struck).unwrap().0, COPPER_BLOCK);
        assert_eq!(srv.world.get(waxed).unwrap().0, COPPER_BLOCK + 7);
        let cleaned = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))).filter(|(dx, dz)| srv.world.get([c[0] + dx, c[1] + 1, c[2] + dz]).unwrap().0 < COPPER_BLOCK + 3).count();
        assert!(cleaned >= 2, "au moins un pas en plus du bloc frappe ({cleaned})");
        // Sur de la pierre, rien.
        srv.world.set(struck, STONE, 0);
        srv.lightning_cleans_copper(struck);
        assert_eq!(srv.world.get(struck).unwrap().0, STONE);
    }
}
