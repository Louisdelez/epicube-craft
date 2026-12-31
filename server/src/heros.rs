//! Les objets de legende (lot O9). Chacun vient d'une seule quete, une fois par joueur, et ne s'use pas :
//! - le marteau de John Henry perce trois blocs sur trois (accroupi : un seul) ;
//! - la hache de Paul Bunyan abat n'importe quel arbre, d'Amerique ou du Japon, meme un sequoia geant ;
//! - le lasso de Pecos Bill attrape deux fois plus loin, et dissipe une tornade ;
//! - la besace de Johnny Appleseed seme en marchant ce que l'on porte : les graines sur la terre labouree, les pousses
//!   de pommier dans l'herbe ;
//! - le fer de la Baleine blanche se lance comme le harpon, plus loin, et ramene meme les geants.
use super::*;
use shared::apport as ap;
use shared::blocks::{AIR, DIRT, FARMLAND, GRASS};

/// Jusqu'ou le lasso de Pecos Bill atteint une tornade.
const TORNADE_PORTEE: f64 = 70.0;
/// L'ecart entre deux pommiers semes par la besace.
const VERGER: i32 = 6;

/// Les objets de legende, et la quete des contes qui donne chacun (le marteau et le fer viennent d'un combat).
pub(crate) const DES_CONTES: [(u8, shared::items::Id); 4] = [(1, ap::HACHE_BUNYAN), (2, ap::BESACE_JOHNNY), (3, ap::LASSO_PECOS), (crate::contes::POMME, ap::ARBALETE_TELL)];

impl Server {
    /// Qui a deja fini un conte recoit son objet de legende, meme s'il l'a fini avant qu'il existe.
    pub(crate) fn legendes_dues(&mut self) {
        for (id, _) in self.presents() {
            for (k, objet) in DES_CONTES {
                if self.quete_de(id, k).is_some_and(|q| q.fini) {
                    self.donner_legende(id, objet);
                }
            }
        }
    }

    /// Le marteau de John Henry vient de casser `b` en `pos` : les huit blocs autour, dans le plan du regard, tombent
    /// avec lui s'ils se cassent a la pioche et ne sont pas plus durs.
    pub(crate) fn percer(&mut self, id: u32, pos: [i32; 3], b: blocks::B, m: u8) {
        let Some(c) = self.clients.get(&id).filter(|c| !c.sneaking && c.held() == Some(ap::MARTEAU_HENRY)) else { return };
        if items::best_tool(b) != Some(items::PICK) {
            return;
        }
        let durete = items::hardness_at(b, m);
        let vue = [(c.yaw.sin() * c.pitch.cos()).abs(), c.pitch.sin().abs(), (c.yaw.cos() * c.pitch.cos()).abs()];
        let axe = (0..3).max_by(|a, b| vue[*a].total_cmp(&vue[*b])).unwrap_or(2);
        let (u, v) = ((axe + 1) % 3, (axe + 2) % 3);
        for k in (0..9).filter(|k| *k != 4) {
            let mut q = pos;
            q[u] += k % 3 - 1;
            q[v] += k / 3 - 1;
            let Some((x, xm)) = self.world.get(q) else { continue };
            let d = items::hardness_at(x, xm);
            if items::best_tool(x) != Some(items::PICK) || d < 0.0 || d > durete + 0.01 || blocks::is_store(x) || !self.may_build(id, q) || !self.mod_allows("break", id, q, x) {
                continue;
            }
            let recolte = items::can_harvest_at(x, xm, Some(ap::MARTEAU_HENRY));
            self.break_block(q, recolte);
            self.stat_item(id, x, shared::kiroku::MINED, 1);
            self.casse_pour_quete(id, x);
        }
    }

    /// Le lasso de Pecos Bill vers une tornade en vue : elle se defait, et souleve un instant qui l'a prise.
    pub(crate) fn dompter_la_tornade(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if !self.weather.thunder || !self.weather.rain || shared::terre::sol(self.dim).is_none() {
            return false;
        }
        let (oeil, yaw) = (c.eye(), c.yaw);
        let prise = shared::ciel::tornades(self.dim, self.world.graine(), oeil.x, oeil.z, TORNADE_PORTEE, self.day, self.time, self.echelle())
            .into_iter()
            .filter(|t| !self.tornades_domptees.contains(&t.grain))
            .find(|t| {
                let (dx, dz) = (t.x - oeil.x, t.z - oeil.z);
                // Le regard passe dans l'entonnoir, ou l'on est dedans.
                let devant = dx * yaw.sin() + dz * yaw.cos();
                let cote = (dx * yaw.cos() - dz * yaw.sin()).abs();
                dx.hypot(dz) < shared::ciel::PRISE || devant > 0.0 && cote < t.rayon(12.0) + 4.0
            });
        let Some(t) = prise else { return false };
        self.tornades_domptees.insert(t.grain);
        self.broadcast(ServerMsg::TornadeDomptee { grain: t.grain }, None);
        self.leash_sound(oeil, 0);
        self.sound([t.x as i32, oeil.y as i32, t.z as i32], shared::proto::sound::KANKETSU, 1);
        if let Some(c) = self.clients.get_mut(&id) {
            c.garde.elan(16.0);
            c.fall_peak = c.pos[1];
            c.send(ServerMsg::Knock { vel: [0.0, 16.0, 0.0] });
        }
        self.give_effect(id, shared::effects::Effect::new(shared::effects::SLOW_FALLING, 0, 160));
        self.info(id, &shared::usa::dits::dit("La tornade se défait, domptée", &[]));
        true
    }

    /// La besace de Johnny Appleseed, en main ou dans l'autre : chaque quart de seconde, une graine ou une pousse du sac
    /// tombe la ou l'on marche.
    pub(crate) fn semer_en_marchant(&mut self) {
        if self.tick % 5 != 2 {
            return;
        }
        let dim = self.dim;
        let semeurs: Vec<(u32, [i32; 3])> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && shared::rules::builds(c.mode) && (c.held() == Some(ap::BESACE_JOHNNY) || c.offhand.is_some_and(|s| s.id == ap::BESACE_JOHNNY)))
            .map(|(id, c)| (*id, [c.pos[0].floor() as i32, (c.pos[1] + 0.2).floor() as i32, c.pos[2].floor() as i32]))
            .collect();
        for (id, p) in semeurs {
            'cases: for k in 0..9 {
                let q = [p[0] + k % 3 - 1, p[1], p[2] + k / 3 - 1];
                let sol = [q[0], q[1] - 1, q[2]];
                if self.world.get(q).is_none_or(|x| x.0 != AIR) || !self.may_build(id, q) {
                    continue;
                }
                let terre = self.world.get(sol).map_or(AIR, |x| x.0);
                let verger = matches!(terre, GRASS | DIRT) && self.place_d_un_pommier(q);
                if terre != FARMLAND && !verger {
                    continue;
                }
                for case in 0..36 {
                    let Some(st) = self.clients.get(&id).and_then(|c| c.inv[case]) else { continue };
                    let Some(b) = items::place_block(st.id) else { continue };
                    let pommier = b == shared::woods::sapling(shared::woods::POMMIER);
                    let culture = ap::culture_de(b) || matches!(b, blocks::WHEAT | blocks::CARROT | blocks::SOY | blocks::KABU | blocks::STEM | blocks::SUIKA_STEM);
                    if if verger { !pommier } else { !culture || !self.crop_ok(q) || self.terre_refuse(q, b).is_some() } {
                        continue;
                    }
                    if !self.mod_allows("place", id, q, b) || !self.world.set(q, b, 0) {
                        break;
                    }
                    if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
                        c.inv[case] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                        c.inv_dirty = true;
                    }
                    self.plante_pour_quete(id, b);
                    self.sound(q, shared::proto::sound::BLOC, shared::proto::sound::BLOC_CUEILLETTE);
                    break 'cases;
                }
            }
        }
    }

    /// Un pommier a la place de grandir en `q` : le ciel au-dessus, et aucun autre arbre a cote.
    fn place_d_un_pommier(&self, q: [i32; 3]) -> bool {
        (1..7).all(|y| self.world.get([q[0], q[1] + y, q[2]]).is_some_and(|x| x.0 == AIR))
            && (-VERGER..=VERGER).all(|x| (-VERGER..=VERGER).all(|z| (-1..=2).all(|y| self.world.get([q[0] + x, q[1] + y, q[2] + z]).is_none_or(|(b, _)| shared::woods::sapling_of(b).is_none() && shared::woods::log_of(b).is_none()))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::items::Id;
    use shared::terre::{JAPON, USA};
    use shared::woods;

    fn pre(dim: shared::terre::Terre) -> (Server, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.enter(dim);
        for (x, z) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            srv.world.ensure((x, z));
        }
        for (x, z) in (-20..=20).flat_map(|a| (-20..=20).map(move |b| (a, b))) {
            srv.world.set([x, 300, z], GRASS, 0);
            for y in 301..=312 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.time = 0.25;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 301.0, 0.5]);
        (c.ready, c.dim, c.sel, c.yaw, c.pitch) = (true, dim, 0, 0.0, 0.0);
        srv.clients.insert(1, c);
        (srv, rx)
    }

    fn tient(srv: &mut Server, id: Id) {
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(id, 1));
    }

    /// Le marteau ouvre un trou de trois sur trois face a soi, epargne ce qui est plus dur et les rangements.
    #[test]
    fn le_marteau_perce_neuf_blocs() {
        let (mut srv, _rx) = pre(USA);
        tient(&mut srv, ap::MARTEAU_HENRY);
        let mur = |srv: &mut Server| {
            for (x, y, z) in (-1..=1).flat_map(|x| (301..=303).flat_map(move |y| (2..=3).map(move |z| (x, y, z)))) {
                srv.world.set([x, y, z], blocks::STONE, 0);
            }
        };
        mur(&mut srv);
        srv.world.set([1, 303, 2], blocks::OBSIDIAN, 0);
        srv.break_block([0, 302, 2], true);
        srv.percer(1, [0, 302, 2], blocks::STONE, 0);
        let reste = |srv: &Server, z: i32| (-1..=1).flat_map(|x| (301..=303).map(move |y| [x, y, z])).filter(|q| srv.world.get(*q).unwrap().0 != AIR).count();
        assert_eq!((reste(&srv, 2), reste(&srv, 3)), (1, 9), "l'obsidienne reste, et le rang de derriere");
        mur(&mut srv);
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        srv.break_block([0, 302, 2], true);
        srv.percer(1, [0, 302, 2], blocks::STONE, 0);
        assert_eq!(reste(&srv, 2), 8, "accroupi : un seul");
    }

    /// La hache abat un geant entier, et un arbre du Japon aussi, sans s'user.
    #[test]
    fn la_hache_abat_un_geant() {
        for e in [woods::SEQUOIA, woods::SUGI] {
            let (mut srv, _rx) = pre(if e == woods::SUGI { JAPON } else { USA });
            tient(&mut srv, ap::HACHE_BUNYAN);
            let (tronc, feuilles) = (woods::log(e), woods::leaves(e));
            for (x, y, z) in (0..4).flat_map(|x| (301..=311).flat_map(move |y| (2..6).map(move |z| (x, y, z)))) {
                srv.world.set([x, y, z], tronc, 0);
                srv.world.set([x, 312, z], feuilles, woods::LEAF_WILD);
            }
            srv.break_block([0, 301, 2], true);
            srv.abattre(1, [0, 301, 2], tronc);
            let debout = (0..4).flat_map(|x| (301..=311).flat_map(move |y| (2..6).map(move |z| [x, y, z]))).filter(|q| srv.world.get(*q).unwrap().0 == tronc).count();
            assert_eq!(debout, 0);
            assert!(srv.clients[&1].inv[0].is_some());
        }
    }

    /// La besace seme la terre labouree avec les graines du sac, et des pommiers bien ecartes dans l'herbe.
    #[test]
    fn la_besace_seme_en_marchant() {
        let (mut srv, _rx) = pre(USA);
        tient(&mut srv, ap::BESACE_JOHNNY);
        for (x, z) in (-1..=1).flat_map(|a| (-1..=1).map(move |b| (a, b))) {
            srv.world.set([x, 300, z], FARMLAND, 7);
        }
        srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(ap::GRAINS_BLE, 12));
        srv.clients.get_mut(&1).unwrap().inv[6] = Some(Stack::new(woods::sapling(woods::POMMIER) as Id, 8));
        let passe = |srv: &mut Server| {
            for _ in 0..60 {
                srv.tick += 1;
                srv.semer_en_marchant();
            }
        };
        passe(&mut srv);
        assert_eq!(srv.clients[&1].inv[5].map(|s| s.n), Some(3), "neuf graines en terre");
        assert_eq!(srv.clients[&1].inv[6].map(|s| s.n), Some(8));
        for x in 4..=18 {
            srv.clients.get_mut(&1).unwrap().pos = [x as f64 + 0.5, 301.0, 0.5];
            passe(&mut srv);
        }
        let n = 8 - srv.clients[&1].inv[6].map_or(0, |s| s.n);
        assert!((2..=4).contains(&n), "{n} pommiers en quinze pas");
    }

    /// Le lasso defait une tornade : elle n'enleve plus rien, et chacun l'apprend.
    #[test]
    fn le_lasso_dompte_une_tornade() {
        let (mut srv, rx) = pre(USA);
        tient(&mut srv, ap::LASSO_PECOS);
        (srv.weather.rain, srv.weather.thunder) = (true, true);
        let graine = srv.world.graine();
        let (jour, heure, t) = (0..12u64)
            .flat_map(|j| (48..140).map(move |k| (j, k as f64 / 240.0)))
            .find_map(|(j, h)| shared::ciel::tornades(USA, graine, -4600.0, 0.0, 1600.0, j, h, 144.0).into_iter().find(|t| t.force > 0.8).map(|t| (j, h, t)))
            .expect("une tornade dans les plaines");
        (srv.day, srv.time) = (jour, heure);
        let c = srv.clients.get_mut(&1).unwrap();
        (c.pos, c.yaw) = ([t.x, 301.0, t.z - 30.0], std::f64::consts::PI);
        assert!(!srv.dompter_la_tornade(1), "on lui tourne le dos");
        srv.clients.get_mut(&1).unwrap().yaw = 0.0;
        assert!(srv.dompter_la_tornade(1));
        assert!(srv.tornades_domptees.contains(&t.grain));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::TornadeDomptee { grain } if grain == t.grain)));
        assert!(!srv.dompter_la_tornade(1), "elle est deja defaite");
    }

    /// Un conte fini donne son objet, une seule fois, meme fini avant que l'objet existe.
    #[test]
    fn un_conte_fini_donne_son_objet() {
        let (mut srv, _rx) = pre(USA);
        let qui = srv.compte_de(1).unwrap();
        srv.vie.quetes.entry(qui).or_default().insert(1, crate::vie::Quete { fait: 64, fin: 0, fini: true });
        let combien = |srv: &Server| srv.clients[&1].inv.iter().flatten().filter(|s| s.id == ap::HACHE_BUNYAN).count();
        srv.legendes_dues();
        assert_eq!(combien(&srv), 1);
        srv.legendes_dues();
        assert_eq!(combien(&srv), 1, "jamais deux");
    }
}
