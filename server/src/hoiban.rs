//! L'orientation (les regles dans `shared::hoiban`) : le serveur dit a chaque client le point d'apparition et le lieu
//! de sa derniere mort (ses aiguilles s'en servent), aimante le hōi-ban frotte contre une jishaku-ishi, et affole
//! celui dont la pierre a disparu.
use super::*;
use shared::hoiban;

impl Server {
    /// Chaque seconde, le point d'apparition et le lieu de la derniere mort, a qui ne les a pas encore.
    pub(crate) fn tell_bearings(&mut self) {
        let spawn = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for c in self.clients.values_mut().filter(|c| c.ready) {
            let rive = self.portails.proche(c.dim, c.pos).map(|x| x.0);
            let now = (spawn, c.death, rive);
            if c.bearings != Some(now) {
                c.bearings = Some(now);
                c.send(ServerMsg::Bearings { spawn, terre: self.naissance, death: c.death, rive });
            }
        }
    }

    /// Le clic droit d'un hōi-ban sur une jishaku-ishi : il s'y aimante (un seul, s'il y en a une pile, qui va dans le
    /// sac ou tombe a terre). Vrai s'il a servi.
    pub(crate) fn hoiban_use(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) -> bool {
        let Some((pos, _)) = target.filter(|(p, _)| self.in_reach(id, *p)) else { return false };
        if self.world.get(pos).map(|x| x.0) != Some(hoiban::JISHAKU) {
            return false;
        }
        let dim = self.dim;
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|s| s.id == items::HOIBAN) else { return false };
        let (art, plus) = hoiban::lodestone_art(pos, dim);
        let one = Stack { n: 1, art, plus, ..st };
        c.inv_dirty = true;
        if st.n > 1 {
            // Une pile : un seul s'aimante (en creatif, les autres restent tels quels aussi).
            if c.mode != shared::rules::CREATIVE {
                c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
            }
            self.give(id, one);
        } else {
            c.inv[c.sel] = Some(one);
        }
        self.sound(pos, shared::proto::sound::HOIBAN, 0);
        self.emaki_event(id, shared::emaki::ev::LODESTONE);
        true
    }

    /// L'orientation pour la photo : une jishaku-ishi devant, a droite (le hōi-ban de la main y est aimante), des
    /// cristaux de roche, en plein jour.
    pub(crate) fn demo_hoiban(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=10 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::STONE, 0);
                for dy in 0..6 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        self.world.set([o[0] + 6, o[1], o[2] + 6], hoiban::JISHAKU, 0);
        for (dx, dz) in [(-3, 5), (-2, 6), (2, 7)] {
            self.world.set([o[0] + dx, o[1], o[2] + dz], blocks::CRYSTAL, 0);
        }
        self.time = 4000.0 / 24000.0;
    }

    /// Chaque seconde, dans ce monde : le hōi-ban dont la jishaku-ishi (dans ce monde, dans un chunk charge) a disparu
    /// s'affole (LodestoneTracker.tick).
    pub(crate) fn check_lodestones(&mut self) {
        let dim = self.dim;
        let world = &self.world;
        for c in self.clients.values_mut().filter(|c| c.ready && c.dim == dim) {
            let mut changed = false;
            for slot in c.inv.iter_mut().chain(std::iter::once(&mut c.offhand)) {
                let Some(st) = slot.as_mut().filter(|s| s.id == items::HOIBAN) else { continue };
                let Some((p, d, true)) = hoiban::lodestone_of(st.art, st.plus) else { continue };
                if d == dim && world.get(p).is_some_and(|(b, _)| b != hoiban::JISHAKU) {
                    st.art = hoiban::lost(st.art);
                    changed = true;
                }
            }
            if changed {
                c.inv_dirty = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D14a : le hōi-ban s'aimante (un seul d'une pile), s'affole quand sa pierre disparait ; la mort est notee, et
    /// gardee dans la sauvegarde ; le client recoit ses reperes.
    #[test]
    fn the_hoiban_locks_and_loses_its_lodestone() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 200.0, 8.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(items::HOIBAN, 3));
        srv.clients.insert(1, c);
        let stone = [8, 199, 10];
        srv.world.set(stone, shared::hoiban::JISHAKU, 0);
        assert!(srv.hoiban_use(1, Some((stone, [0, 1, 0]))));
        let c = &srv.clients[&1];
        assert_eq!(c.inv[0].map(|s| s.n), Some(2));
        let locked = c.inv.iter().flatten().find(|s| s.art != 0).copied().unwrap();
        assert_eq!(shared::hoiban::lodestone_of(locked.art, locked.plus), Some((stone, 0, true)));
        assert_eq!(items::label(&locked), "Hōi-ban aimanté");
        // Pas sur un autre bloc.
        assert!(!srv.hoiban_use(1, Some(([8, 199, 8], [0, 1, 0]))));
        // La pierre s'en va : il s'affole.
        srv.world.set(stone, AIR, 0);
        srv.check_lodestones();
        let lost = srv.clients[&1].inv.iter().flatten().find(|s| s.art != 0).copied().unwrap();
        assert_eq!(shared::hoiban::lodestone_of(lost.art, lost.plus), Some((stone, 0, false)));
        // Les reperes : envoyes une fois, puis de nouveau quand on meurt.
        srv.tell_bearings();
        srv.tell_bearings();
        let n = |rx: &std::sync::mpsc::Receiver<ServerMsg>| rx.try_iter().filter(|m| matches!(m, ServerMsg::Bearings { .. })).count();
        assert_eq!(n(&rx), 1);
        srv.kill(1);
        assert_eq!(srv.clients[&1].death, Some([8, 200, 8, 0]));
        srv.tell_bearings();
        assert_eq!(n(&rx), 1);
        // La sauvegarde garde le lieu de la mort.
        let mut save = PlayerSave::base([0.0; 3], 20.0, 20.0, Vec::new(), None, 0, 0);
        save.death = Some([1, 2, 3, 1]);
        assert_eq!(read_player(&encode_player(&save).unwrap()).and_then(|p| p.death), Some([1, 2, 3, 1]));
    }
}
