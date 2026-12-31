//! Les concretions cote serveur (D15f ; les regles dans `shared::shonyu`) : leur appui et leur epaisseur a chaque
//! changement voisin, leur chute (PointedDripstoneBlock.tick et spawnFallingStalactite), leur pousse.
use super::*;
use shared::blocks::{B, STALACTITE};
use shared::shonyu::{self, SHONYU};
use shared::signal::add;

impl Server {
    /// Une concretion dont un voisin a change : sans appui, elle tombe (celle qui pend, deux ticks plus tard) ou
    /// casse (celle qui se dresse, au tick suivant) ; sinon son epaisseur suit ses voisines.
    pub(crate) fn shonyu_react(&mut self, p: [i32; 3], m: u8) {
        let down = shonyu::down(m);
        let kind = self.world.get(p).map_or(STALACTITE, |x| x.0);
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
        let Some(support) = self.world.get(add(p, [0, if down { 1 } else { -1 }, 0])) else { return };
        if !shonyu::holds(down, support) {
            self.world.schedule(p, kind, if down { 2 } else { 1 }, 0);
            return;
        }
        let merge = shonyu::thickness(m) == shonyu::TIP_MERGE;
        let th = shonyu::thickness_at(p, down, merge, get);
        if th != shonyu::thickness(m) {
            self.world.set(p, kind, shonyu::meta(down, th));
        }
    }

    /// Le tick d'une concretion qui a perdu son appui : celle qui se dresse casse ; celle qui pend tombe, avec tout
    /// ce qui pend sous elle, et sa pointe blessera ce qu'elle ecrase.
    pub(crate) fn shonyu_unsupported(&mut self, p: [i32; 3], m: u8) {
        let down = shonyu::down(m);
        let Some(support) = self.world.get(add(p, [0, if down { 1 } else { -1 }, 0])) else { return };
        if shonyu::holds(down, support) {
            return;
        }
        if !down {
            self.break_block(p, true);
            return;
        }
        let mut q = p;
        let mut len = 0;
        while let Some(s) = self.world.get(q).filter(|s| shonyu::pointed(*s, true)) {
            len += 1;
            let tip = shonyu::is_tip(s, true);
            let hurt = if tip { shonyu::hurt_per_block(len) } else { 0.0 };
            self.start_fall_hurting(q, s.0, s.1, hurt);
            if tip {
                break;
            }
            q = add(q, [0, -1, 0]);
        }
    }

    /// La pousse d'une concretion qui pend en `p` (une chance sur 88 par tic, voir `shonyu::growth`).
    pub(crate) fn shonyu_grow(&mut self, p: [i32; 3]) {
        if !self.arrive(shared::temps::STALACTITE) {
            return;
        }
        let coin = self.rng.range(0, 2) == 0;
        let cells = shonyu::growth(p, coin, |q| self.world.get(q).unwrap_or((AIR, 0)));
        for (q, m) in cells {
            self.world.set(q, STALACTITE, m);
        }
    }

    /// EPICUBE_DEMO=shonyu : une grotte de roche de shōnyū ; au plafond, des concretions d'une a quatre cases qui
    /// s'affinent, une soudee a celle qui monte du sol ; une source d'eau au-dessus d'une concretion goutte dans un
    /// kama ; au sol, des concretions dressees.
    pub(crate) fn demo_shonyu(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let set = |s: &mut Self, p: [i32; 3], b: B, m: u8| {
            s.world.set(p, b, m);
        };
        for z in -4..=14 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                set(self, p, SHONYU, 0);
                for dy in 0..7 {
                    set(self, [p[0], o[1] + dy, p[2]], AIR, 0);
                }
                // Le plafond, ouvert devant pour la lumiere.
                set(self, [p[0], o[1] + 7, p[2]], if z < 4 { AIR } else { SHONYU }, 0);
            }
        }
        let top = o[1] + 6;
        let hang = |s: &mut Self, x: i32, z: i32, n: usize| {
            for (k, th) in shonyu::column(n).into_iter().enumerate() {
                set(s, [o[0] + x, top - k as i32, o[2] + z], STALACTITE, shonyu::meta(true, th));
            }
        };
        let stand = |s: &mut Self, x: i32, z: i32, n: usize| {
            for (k, th) in shonyu::column(n).into_iter().enumerate() {
                set(s, [o[0] + x, o[1] + k as i32, o[2] + z], STALACTITE, shonyu::meta(false, th));
            }
        };
        for (x, n) in [(-6, 1), (-4, 2), (-2, 3), (0, 4)] {
            hang(self, x, 8, n);
        }
        for (x, n) in [(-5, 1), (-3, 2), (3, 3)] {
            stand(self, x, 6, n);
        }
        // Une colonne soudee : trois qui pendent, trois qui montent, pointes jointes.
        hang(self, 3, 9, 4);
        stand(self, 3, 9, 3);
        self.world.set([o[0] + 3, o[1] + 3, o[2] + 9], STALACTITE, shonyu::meta(true, shonyu::TIP_MERGE));
        self.world.set([o[0] + 3, o[1] + 2, o[2] + 9], STALACTITE, shonyu::meta(false, shonyu::TIP_MERGE));
        // Une source d'eau au-dessus d'une concretion, un kama dessous.
        self.world.set([o[0] + 6, o[1] + 8, o[2] + 8], WATER, 0);
        self.world.set([o[0] + 6, o[1] + 9, o[2] + 8], SHONYU, 0);
        hang(self, 6, 8, 2);
        self.world.set([o[0] + 6, o[1], o[2] + 8], blocks::KAMA, 0);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15f : posee, la concretion prend son sens et son epaisseur, et ses voisines s'ajustent ; sans appui, celle
    /// qui pend tombe tout entiere et sa pointe blesse, celle qui se dresse casse ; tomber sur une pointe dressee
    /// blesse deux fois plus ; sous une roche de shōnyū mouillee, elle pousse ; la boue seche en argile.
    #[test]
    fn the_shonyu_fall_and_grow() {
        let mut srv = Server::new(7, None);
        srv.temps.hasard = Some(shared::temps::STALACTITE / 50.0);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, 199, z], blocks::STONE, 0);
                for y in 200..215 {
                    srv.world.set([x, y, z], AIR, 0);
                }
                srv.world.set([x, 215, z], SHONYU, 0);
            }
        }
        // Un joueur pose trois concretions au plafond, en regardant en haut : elles s'affinent.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 205.0, 6.5]);
        cl.ready = true;
        cl.pitch = 1.2;
        cl.inv[cl.sel] = Some(Stack::new(STALACTITE as items::Id, 8));
        srv.clients.insert(1, cl);
        assert!(srv.place(1, [8, 215, 8], [8, 214, 8]));
        assert!(srv.place(1, [8, 214, 8], [8, 213, 8]));
        assert!(srv.place(1, [8, 213, 8], [8, 212, 8]));
        srv.run_updates(4);
        let th = |srv: &Server, y: i32| srv.world.get([8, y, 8]).map(|(b, m)| (b, shonyu::down(m), shonyu::thickness(m)));
        assert_eq!(th(&srv, 214), Some((STALACTITE, true, shonyu::BASE)));
        assert_eq!(th(&srv, 213), Some((STALACTITE, true, shonyu::FRUSTUM)));
        assert_eq!(th(&srv, 212), Some((STALACTITE, true, shonyu::TIP)));
        // Le plafond casse : elles tombent toutes, la pointe blesse le joueur dessous.
        srv.clients.get_mut(&1).unwrap().pos = [8.5, 200.0, 8.5];
        let hp = srv.clients[&1].hp;
        srv.world.set([8, 215, 8], AIR, 0);
        srv.run_updates(4);
        assert!((212..=214).all(|y| srv.world.get([8, y, 8]) == Some((AIR, 0))));
        assert_eq!(srv.world.falling.len(), 3);
        for _ in 0..80 {
            srv.tick_falling();
        }
        assert!(srv.world.falling.is_empty());
        assert!(srv.clients[&1].hp < hp, "la pointe blesse");
        assert!(srv.world.get([8, 200, 8]) != Some((STALACTITE, 0)), "elle ne se pose pas");
        assert!(srv.drops.iter().filter(|d| d.stack.id == STALACTITE as items::Id).count() >= 3);
        // Dressee sans appui, elle casse.
        srv.world.set([3, 200, 3], STALACTITE, shonyu::meta(false, shonyu::TIP));
        srv.world.set([3, 199, 3], AIR, 0);
        srv.run_updates(4);
        assert_eq!(srv.world.get([3, 200, 3]), Some((AIR, 0)));
        // La pousse : une concretion sous la roche mouillee s'allonge, ou en fait pousser une au sol.
        srv.world.set([12, 216, 12], WATER, 0);
        for y in 217..219 {
            srv.world.set([12, y, 12], blocks::STONE, 0);
        }
        srv.world.set([12, 214, 12], STALACTITE, shonyu::meta(true, shonyu::TIP));
        let before = (200..=214).filter(|y| srv.world.get([12, *y, 12]).is_some_and(|x| x.0 == STALACTITE)).count();
        for _ in 0..3000 {
            srv.shonyu_grow([12, 214, 12]);
        }
        srv.run_updates(4);
        let after = (200..=214).filter(|y| srv.world.get([12, *y, 12]).is_some_and(|x| x.0 == STALACTITE)).count();
        assert!(after > before, "elle pousse");
        // La boue au-dessus de la racine seche en argile.
        srv.world.set([4, 216, 4], blocks::DORO, 0);
        srv.world.set([4, 214, 4], STALACTITE, shonyu::meta(true, shonyu::TIP));
        for _ in 0..200 {
            srv.tick_stalactite([4, 214, 4], shonyu::meta(true, shonyu::TIP));
        }
        assert_eq!(srv.world.get([4, 216, 4]).map(|x| x.0), Some(blocks::NENDO));
        // Tomber sur une pointe dressee.
        assert_eq!(shonyu::spike(5.0, 0.0), 9.0);
    }
}
