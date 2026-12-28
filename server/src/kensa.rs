//! Le kensa et le shiken cote serveur (D17e ; les regles dans `shared::kensa`) : leurs ecrans, remettre et lancer une
//! epreuve, le battement de depart, le ki qui note, fait echouer ou reussir, la fin de la duree.
use super::*;
use shared::hinagata as hg;
use shared::kensa::{self as ks, Trial};
use shared::proto::chat;

/// Une epreuve en cours : son shiken, la boite de son modele, la mise en place et la duree qui restent.
pub struct Running {
    pub pos: [i32; 3],
    pub bbox: ([i32; 3], [i32; 3]),
    pub setup: u32,
    pub left: u32,
}

/// Ce que l'ecran du shiken demande.
pub const DO_RESET: u8 = 1;
pub const DO_RUN: u8 = 2;

fn within(p: [i32; 3], b: ([i32; 3], [i32; 3])) -> bool {
    (0..3).all(|a| p[a] >= b.0[a] && p[a] < b.1[a])
}

impl Server {
    fn creative(&self, id: u32) -> bool {
        self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE)
    }

    /// Un shiken pose : une epreuve vierge.
    pub(crate) fn shiken_placed(&mut self, cell: [i32; 3]) {
        self.world.set_text(cell, &Trial::default().encode());
    }

    /// Un clic droit sur un kensa ou un shiken, en creatif : son ecran s'ouvre.
    pub(crate) fn kensa_use(&mut self, id: u32, pos: [i32; 3], b: blocks::B) -> bool {
        let Some(c) = self.clients.get(&id).filter(|c| c.mode == shared::rules::CREATIVE) else { return false };
        c.send(if b == ks::KENSA { ServerMsg::EditKensa { pos } } else { ServerMsg::EditShiken { pos } });
        true
    }

    /// L'ecran du kensa : son mode et son message.
    pub(crate) fn kensa_msg(&mut self, id: u32, pos: [i32; 3], mode: u8, message: &str) {
        let Some((ks::KENSA, m)) = self.world.get(pos) else { return };
        if !self.creative(id) {
            return;
        }
        let mut msg = message.replace(['\n', '\r'], " ");
        msg.truncate(hg::MAX_NAME);
        self.world.set(pos, ks::KENSA, (m & !3) | (mode & 3));
        self.world.set_text(pos, &msg);
    }

    /// L'ecran du shiken : l'epreuve ; puis, s'il le faut, la remettre ou la lancer.
    pub(crate) fn shiken_msg(&mut self, id: u32, pos: [i32; 3], data: &str, action: u8) {
        if !self.creative(id) || self.world.get(pos).map(|x| x.0) != Some(ks::SHIKEN) {
            return;
        }
        let old = Trial::decode(self.world.text(pos).unwrap_or(""));
        let t = Trial { status: old.status, ..Trial::decode(data) };
        self.world.set_text(pos, &t.encode());
        let out = match action {
            DO_RESET => self.shiken_reset(pos).map(|_| format!("Épreuve « {} » remise en place", t.model)),
            DO_RUN => self.shiken_run(pos).map(|_| format!("Épreuve « {} » lancée", t.model)),
            _ => return,
        };
        match out {
            Ok(s) => self.tell(id, &s, chat::INFO),
            Err(s) => self.tell(id, &s, chat::ERROR),
        }
    }

    /// Remet le modele de l'epreuve (TestInstanceBlockEntity.resetTest) : la region videe (creatures comprises), puis
    /// le modele pose au-dessus du shiken, tourne. Rend sa boite.
    pub(crate) fn shiken_reset(&mut self, pos: [i32; 3]) -> Result<([i32; 3], [i32; 3]), String> {
        let t = Trial::decode(self.world.text(pos).unwrap_or(""));
        let Some(model) = hg::valid_name(&t.model).then(|| self.hinagata_model(&t.model)).flatten() else {
            return Err(format!("Le modèle « {} » n'existe pas", t.model));
        };
        let o = ks::origin(pos);
        let bbox = hg::placed_box(o, model.size, 0, t.rotation);
        self.trials.retain(|r| r.pos != pos);
        for x in bbox.0[0]..bbox.1[0] {
            for y in bbox.0[1]..bbox.1[1] {
                for z in bbox.0[2]..bbox.1[2] {
                    self.world.ensure((x >> 4, z >> 4));
                    self.world.chests.remove(&[x, y, z]);
                    self.world.set([x, y, z], AIR, 0);
                }
            }
        }
        self.mobs.retain(|m| !within([m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32], bbox));
        let mut rng = Rng::new(self.rng.next() as u64);
        self.model_place(&model, o, 0, t.rotation, 1.0, &mut rng, true);
        if let Some((_, m)) = self.world.get(pos) {
            self.world.set(pos, ks::SHIKEN, (m & !3) | ks::IDLE);
        }
        Ok(bbox)
    }

    /// Lance l'epreuve (TestInstanceBlockEntity.runTest) : remise en place, puis mise en place, puis depart.
    pub(crate) fn shiken_run(&mut self, pos: [i32; 3]) -> Result<(), String> {
        let bbox = self.shiken_reset(pos)?;
        let t = Trial::decode(self.world.text(pos).unwrap_or(""));
        self.trials.push(Running { pos, bbox, setup: t.setup_ticks, left: t.max_ticks });
        if let Some((_, m)) = self.world.get(pos) {
            self.world.set(pos, ks::SHIKEN, (m & !3) | ks::RUNNING);
        }
        if t.setup_ticks == 0 {
            self.shiken_start(bbox);
        }
        Ok(())
    }

    /// Le depart : chaque kensa de depart de la region bat.
    fn shiken_start(&mut self, bbox: ([i32; 3], [i32; 3])) {
        for x in bbox.0[0]..bbox.1[0] {
            for y in bbox.0[1]..bbox.1[1] {
                for z in bbox.0[2]..bbox.1[2] {
                    if let Some((ks::KENSA, m)) = self.world.get([x, y, z]) {
                        if ks::mode(m) == ks::START {
                            self.kensa_pulse([x, y, z], m);
                        }
                    }
                }
            }
        }
    }

    /// Chaque tick : la mise en place qui finit, la duree qui s'ecoule.
    pub(crate) fn tick_trials(&mut self) {
        let mut starts = Vec::new();
        let mut late = Vec::new();
        for r in &mut self.trials {
            if r.setup > 0 {
                r.setup -= 1;
                if r.setup == 0 {
                    starts.push(r.bbox);
                }
            } else {
                r.left = r.left.saturating_sub(1);
                if r.left == 0 {
                    late.push(r.pos);
                }
            }
        }
        for b in starts {
            self.shiken_start(b);
        }
        for p in late {
            self.shiken_finish(p, false, "Temps écoulé");
        }
    }

    /// Le ki arrive sur un kensa (TestBlock.neighborChanged) : il note son message, fait echouer ou reussir l'epreuve
    /// dont il est.
    pub(crate) fn kensa_trigger(&mut self, p: [i32; 3]) {
        let Some((ks::KENSA, m)) = self.world.get(p) else { return };
        let msg = self.world.text(p).unwrap_or("").to_string();
        let trial = self.trials.iter().find(|r| r.setup == 0 && within(p, r.bbox)).map(|r| r.pos);
        match ks::mode(m) {
            ks::LOG => self.announce(&format!("[Kensa] {msg}"), chat::INFO),
            ks::FAIL => {
                if let Some(t) = trial {
                    self.shiken_finish(t, false, if msg.is_empty() { "Échec" } else { &msg });
                }
            }
            ks::ACCEPT => {
                if let Some(t) = trial {
                    self.shiken_finish(t, true, &msg);
                }
            }
            _ => {}
        }
    }

    /// La fin d'une epreuve : son etat sur le shiken, et la nouvelle.
    fn shiken_finish(&mut self, pos: [i32; 3], passed: bool, why: &str) {
        if !self.trials.iter().any(|r| r.pos == pos) {
            return;
        }
        self.trials.retain(|r| r.pos != pos);
        let mut t = Trial::decode(self.world.text(pos).unwrap_or(""));
        t.status = why.to_string();
        self.world.set_text(pos, &t.encode());
        if let Some((ks::SHIKEN, m)) = self.world.get(pos) {
            self.world.set(pos, ks::SHIKEN, (m & !3) | if passed { ks::PASSED } else { ks::FAILED });
        }
        let line = if passed { format!("Épreuve « {} » réussie", t.model) } else { format!("Épreuve « {} » échouée : {why}", t.model) };
        self.announce(&line, if passed { chat::INFO } else { chat::ERROR });
        // G98 : la serie de /epreuve qui l'a lancee.
        self.test_done(pos, passed);
    }

    /// EPICUBE_DEMO=kensa : une epreuve gardee (un kensa de depart relie par un fil a un kensa de reussite), son
    /// shiken qui la lance ; un second shiken dont l'epreuve n'a pas de reussite, qui echoue a la fin de sa duree.
    pub(crate) fn demo_kensa(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -10..=10 {
            for dz in -2..=12 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::GRASS, 0);
                for y in 0..6 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], AIR, 0);
                }
            }
        }
        let (ok, ko) = demo_models();
        self.hinagata.insert("epicube:demo/reussite".into(), ok);
        self.hinagata.insert("epicube:demo/echec".into(), ko);
        let a = [o[0] - 4, o[1] - 1, o[2] + 9];
        self.world.set(a, ks::SHIKEN, 0);
        self.world.set_text(a, &Trial { model: "demo/reussite".into(), ..Default::default() }.encode());
        let _ = self.shiken_run(a);
        let b = [o[0] + 2, o[1] - 1, o[2] + 9];
        self.world.set(b, ks::SHIKEN, 0);
        self.world.set_text(b, &Trial { model: "demo/echec".into(), max_ticks: 40, ..Default::default() }.encode());
        let _ = self.shiken_run(b);
        self.time = 6000.0 / 24000.0;
    }
}

/// Les epreuves de la demonstration : un kensa de depart, un fil, un kensa de reussite ; ou un kensa de depart seul.
pub(crate) fn demo_models() -> (crate::hinagata::Model, crate::hinagata::Model) {
    let cell = |p: [i32; 3], b: blocks::B, m: u8, t: &str| (p, b, m, (!t.is_empty()).then(|| t.to_string()), None, 0u64);
    let floor = |cells: &mut Vec<_>| {
        for x in 0..3 {
            cells.push(cell([x, 0, 0], blocks::STONE, 0, ""));
        }
    };
    let mut ok = Vec::new();
    floor(&mut ok);
    ok.push(cell([0, 1, 0], ks::KENSA, ks::START, ""));
    ok.push(cell([1, 1, 0], shared::apport::TRINGLERIE, 0, ""));
    ok.push(cell([2, 1, 0], ks::KENSA, ks::ACCEPT, "le fil porte le ki"));
    let mut ko = Vec::new();
    floor(&mut ko);
    ko.push(cell([0, 1, 0], ks::KENSA, ks::START, ""));
    ko.push(cell([1, 1, 0], AIR, 0, ""));
    ko.push(cell([2, 1, 0], ks::KENSA, ks::ACCEPT, ""));
    let model = |cells| crate::hinagata::Model { size: [3, 2, 1], author: String::new(), cells, mobs: Vec::new() };
    (model(ok), model(ko))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D17e : l'epreuve dont le fil porte le ki du depart a la reussite reussit ; celle sans fil echoue a la fin de sa
    /// duree ; un kensa d'echec la fait echouer avec son message ; hors creatif, rien.
    #[test]
    fn the_trial_passes_or_fails() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 201.0, 8.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        let (ok, ko) = demo_models();
        srv.hinagata.insert("epicube:essai/ok".into(), ok);
        srv.hinagata.insert("epicube:essai/ko".into(), ko);
        let a = [2, 199, 2];
        srv.world.set(a, ks::SHIKEN, 0);
        srv.shiken_placed(a);
        let t = Trial { model: "essai/ok".into(), ..Default::default() };
        srv.shiken_msg(1, a, &t.encode(), DO_RUN);
        assert_eq!(srv.world.get(a).map(|x| x.1 & 3), Some(ks::RUNNING));
        assert_eq!(srv.world.get([2, 201, 2]).map(|x| x.0), Some(ks::KENSA));
        for _ in 0..10 {
            srv.tick_signal();
            srv.tick_trials();
        }
        assert_eq!(srv.world.get(a).map(|x| x.1 & 3), Some(ks::PASSED));
        // Sans fil : la duree s'ecoule.
        let b = [8, 199, 2];
        srv.world.set(b, ks::SHIKEN, 0);
        srv.world.set_text(b, &Trial { model: "essai/ko".into(), max_ticks: 5, ..Default::default() }.encode());
        assert!(srv.shiken_run(b).is_ok());
        for _ in 0..10 {
            srv.tick_signal();
            srv.tick_trials();
        }
        assert_eq!(srv.world.get(b).map(|x| x.1 & 3), Some(ks::FAILED));
        assert_eq!(Trial::decode(srv.world.text(b).unwrap()).status, "Temps écoulé");
        // Un kensa d'echec, ecrit a l'ecran, fait echouer avec son message.
        assert!(srv.shiken_run(b).is_ok());
        let fail = [9, 200, 2];
        srv.world.set(fail, ks::KENSA, 0);
        srv.kensa_msg(1, fail, ks::FAIL, "porte fermee");
        srv.kensa_trigger(fail);
        assert_eq!(Trial::decode(srv.world.text(b).unwrap()).status, "porte fermee");
        // Un modele inconnu ; hors creatif, rien.
        assert!(srv.shiken_run([20, 199, 20]).is_err());
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        assert!(!srv.kensa_use(1, a, ks::SHIKEN));
        srv.kensa_msg(1, fail, ks::LOG, "x");
        assert_eq!(srv.world.get(fail).map(|x| ks::mode(x.1)), Some(ks::FAIL));
    }
}
