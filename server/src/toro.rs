//! Le phare tōrō (les regles dans `shared::toro`) : le serveur le recense parmi les lieux des chunks charges, lit sa
//! pyramide et son faisceau toutes les quatre secondes, l'allume ou l'eteint, donne ses effets ; il ouvre sa
//! fenetre et y recoit le choix des pouvoirs contre un paiement.
use super::*;
use shared::effects as fx;
use shared::proto::sound;
use shared::toro;

impl Server {
    /// Le niveau de la pyramide sous le phare en `p`.
    pub(crate) fn toro_levels(&self, p: [i32; 3]) -> u8 {
        toro::levels(|q| self.world.get(q).map(|x| x.0), p)
    }

    /// Son faisceau monte-t-il jusqu'en haut du monde ?
    fn toro_beam(&self, p: [i32; 3]) -> bool {
        !toro::beam(|q| self.world.get(q).map(|x| x.0), p, self.world.haut(p[0], p[2])).is_empty()
    }

    /// Les phares des chunks charges : toutes les quatre secondes, chacun relit sa pyramide et son faisceau, s'allume
    /// ou s'eteint (avec son bruit), bourdonne allume, et donne ses effets (BeaconBlockEntity.tick).
    pub(crate) fn tick_toro(&mut self) {
        if self.tick % toro::PERIOD != 0 {
            return;
        }
        let list: Vec<[i32; 3]> = self.world.pois.values().flatten().copied().filter(|p| self.world.get(*p).is_some_and(|(b, _)| b == toro::TORO)).collect();
        for p in list {
            let Some((_, m)) = self.world.get(p) else { continue };
            let levels = self.toro_levels(p);
            let lit = levels > 0 && self.toro_beam(p);
            if lit != (m & toro::LIT != 0) {
                self.world.set(p, toro::TORO, m ^ toro::LIT);
                self.sound(p, sound::TORO, if lit { 0 } else { 1 });
            } else if lit {
                self.sound(p, sound::TORO, 2);
            }
            if lit {
                self.toro_give(p, levels, m);
            }
        }
    }

    /// Ses effets, aux joueurs a portee : de `range` blocs autour en largeur, de cette distance sous lui jusqu'en
    /// haut du monde (BeaconBlockEntity.applyEffects).
    fn toro_give(&mut self, p: [i32; 3], levels: u8, m: u8) {
        let fx_list = toro::effects(levels, m);
        if fx_list.is_empty() {
            return;
        }
        let r = toro::range(levels);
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
            .map(|(id, _)| *id)
            .collect();
        let ticks = toro::duration(levels);
        for id in near {
            // L'emaki de ceux qu'il baigne : un tōrō allume, et a pleine puissance (construct_beacon).
            self.emaki_event(id, shared::emaki::ev::BEACON);
            if levels >= 4 {
                self.emaki_event(id, shared::emaki::ev::FULL_BEACON);
            }
            for (kind, amp) in &fx_list {
                self.give_effect(id, fx::Effect::new(*kind, *amp, ticks));
            }
        }
    }

    /// Le phare ouvert : son niveau et ses pouvoirs, pour sa fenetre.
    pub(crate) fn toro_state(&mut self, id: u32, p: [i32; 3]) {
        let levels = self.toro_levels(p);
        let m = self.world.get(p).map_or(0, |x| x.1);
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::ToroState { levels, meta: m & !toro::LIT });
        }
    }

    /// Le choix des pouvoirs, au phare ouvert : il faut un paiement dans sa case et un choix permis par sa pyramide ;
    /// le paiement part, le phare prend ses pouvoirs, la fenetre se ferme (BeaconMenu.updateEffects).
    pub(crate) fn toro_choose(&mut self, id: u32, primary: Option<u8>, secondary: u8) {
        let Some(c) = self.clients.get(&id) else { return };
        let Win::Toro(p) = c.window else { return };
        let paid = c.craft[0].is_some_and(|st| toro::payment(st.id));
        let Some((b, m)) = self.world.get(p) else { return };
        if b != toro::TORO || !paid || !toro::valid(self.toro_levels(p), primary, secondary) {
            return;
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.craft[0] = c.craft[0].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
            c.inv_dirty = true;
        }
        self.world.set(p, toro::TORO, toro::meta(primary, secondary) | (m & toro::LIT));
        if m & toro::LIT != 0 {
            self.sound(p, sound::TORO, 3);
        }
        self.close_window(id);
    }

    /// Des phares pour la photo : une pyramide de quatre etages (fer, or, koban, diamant, tamahagane) au faisceau
    /// blanc, et deux plus petites sous des parois shoji teintes ; a la tombee du jour.
    pub(crate) fn demo_toro(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 12];
        for z in -14..=14 {
            for x in -16..=16 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..60 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let kinds = [blocks::IRON_BLOCK, blocks::GOLD_BLOCK, toro::KOBAN_BLOCK, blocks::DIAMOND_BLOCK, toro::TAMAHAGANE_BLOCK];
        let pyramid = |srv: &mut Server, c: [i32; 3], n: i32, glass: Option<u8>| {
            for k in 1..=n {
                for dx in -k..=k {
                    for dz in -k..=k {
                        let b = kinds[((dx.abs() + dz.abs() + k) % 5) as usize];
                        srv.world.set([c[0] + dx, c[1] + n - k, c[2] + dz], b, 0);
                    }
                }
            }
            let at = [c[0], c[1] + n, c[2]];
            srv.world.set(at, toro::TORO, toro::meta(Some(fx::SPEED), 0) | toro::LIT);
            if let Some(g) = glass {
                srv.world.set([at[0], at[1] + 1, at[2]], shared::dyes::glass(g), 0);
            }
        };
        pyramid(self, o, 4, None);
        pyramid(self, [o[0] - 7, o[1], o[2] - 5], 1, Some(shared::dyes::RED));
        pyramid(self, [o[0] + 7, o[1], o[2] - 5], 2, Some(shared::dyes::LIGHT_BLUE));
        self.world.updates.clear();
        self.time = 11600.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn join(srv: &mut Server, at: [f64; 3]) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    fn effect(srv: &Server, kind: fx::Kind) -> Option<(u8, i32)> {
        srv.clients[&1].effects.list.iter().find(|e| e.kind == kind).map(|e| (e.amp, e.ticks))
    }

    /// D13h : le phare sur une pyramide s'allume sous le ciel libre ; sa fenetre prend un paiement, un seul ; le
    /// choix des pouvoirs le paie et donne ses effets aux joueurs a portee ; un bloc plein au-dessus l'eteint.
    #[test]
    fn the_toro_lights_and_gives_its_powers() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        let rx = join(&mut srv, [0.5, y as f64 + 2.0, 3.5]);
        // Une pyramide de deux etages, le phare dessus.
        for k in 1..=2 {
            for dx in -k..=k {
                for dz in -k..=k {
                    srv.world.set([dx, y + 2 - k, dz], if k == 1 { toro::KOBAN_BLOCK } else { blocks::IRON_BLOCK }, 0);
                }
            }
        }
        for dy in 2..80 {
            for dz in -1..=4 {
                srv.world.set([0, y + dy, dz], AIR, 0);
            }
        }
        let at = [0, y + 2, 0];
        srv.world.set(at, toro::TORO, 0);
        assert!(srv.world.pois.values().flatten().any(|p| *p == at), "le phare est recense");
        assert_eq!(srv.toro_levels(at), 2);
        srv.tick = toro::PERIOD;
        srv.tick_toro();
        assert!(srv.world.get(at).is_some_and(|(_, m)| m & toro::LIT != 0), "il s'allume");
        assert_eq!(effect(&srv, fx::SPEED), None, "sans pouvoir, il ne donne rien");
        // Sa fenetre : un paiement, un seul.
        srv.on_msg(1, ClientMsg::Use { target: Some((at, [0, y + 3, 0])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].window, Win::Toro(at));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::ToroState { levels: 2, meta: 0 })));
        srv.clients.get_mut(&1).unwrap().cursor = Some(Stack::new(items::COAL, 5));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Craft(0), right: false, shift: false });
        assert_eq!(srv.clients[&1].craft[0], None, "pas de charbon");
        srv.clients.get_mut(&1).unwrap().cursor = Some(Stack::new(items::KOBAN, 5));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Craft(0), right: false, shift: false });
        assert_eq!((srv.clients[&1].craft[0], srv.clients[&1].cursor), (Some(Stack::new(items::KOBAN, 1)), Some(Stack::new(items::KOBAN, 4))));
        // La force veut trois etages : refusee ; la regeneration en second, quatre.
        srv.on_msg(1, ClientMsg::Toro { primary: Some(fx::STRENGTH), secondary: 0 });
        srv.on_msg(1, ClientMsg::Toro { primary: Some(fx::SPEED), secondary: toro::REGEN });
        assert_eq!(srv.clients[&1].window, Win::Toro(at));
        srv.on_msg(1, ClientMsg::Toro { primary: Some(fx::HASTE), secondary: 0 });
        assert_eq!(srv.clients[&1].window, Win::None, "la fenetre se ferme");
        assert_eq!(srv.world.get(at).map(|(_, m)| toro::primary(m)), Some(Some(fx::HASTE)));
        assert!(!srv.clients[&1].inv.iter().flatten().any(|st| st.id == items::KOBAN && st.n == 5), "le koban est paye");
        // Les effets, toutes les quatre secondes : celerite, quatorze secondes au deuxieme etage.
        srv.tick = 2 * toro::PERIOD;
        srv.tick_toro();
        assert_eq!(effect(&srv, fx::HASTE), Some((0, toro::duration(2))));
        // Trop loin, rien.
        srv.clients.get_mut(&1).unwrap().effects.list.clear();
        srv.clients.get_mut(&1).unwrap().pos = [40.5, y as f64, 0.5];
        srv.tick = 3 * toro::PERIOD;
        srv.tick_toro();
        assert_eq!(effect(&srv, fx::HASTE), None);
        // Une paroi shoji teinte laisse passer le faisceau ; une pierre l'eteint.
        srv.world.set([0, y + 10, 0], shared::dyes::glass(shared::dyes::RED), 0);
        srv.tick = 4 * toro::PERIOD;
        srv.tick_toro();
        assert!(srv.world.get(at).is_some_and(|(_, m)| m & toro::LIT != 0));
        srv.world.set([0, y + 20, 0], blocks::STONE, 0);
        srv.tick = 5 * toro::PERIOD;
        srv.tick_toro();
        assert!(srv.world.get(at).is_some_and(|(_, m)| m & toro::LIT == 0), "il s'eteint");
        assert_eq!(srv.world.get(at).map(|(_, m)| toro::primary(m)), Some(Some(fx::HASTE)), "il garde ses pouvoirs");
    }
}
