//! La foule (voir `shared::foule`) : les betes et les vehicules ne se traversent plus. Un joueur ecarte ce qu'il touche ; lui, c'est son jeu
//! qui le pousse.
use super::*;
use crate::bateau::Status;
use shared::foule::{self, Place};
use shared::mobs as mk;

/// La place que tient une creature ou un vehicule ; rien s'il n'a pas de corps, s'il est assis dans un autre, ou si quelqu'un le porte.
fn place(m: &mobs::Mob) -> Option<Place> {
    if m.hp <= 0.0 || m.dead || m.seat.is_some() || m.mejiro.perch.is_some() || m.folk.asleep || m.ride.tenu || foule::sans_corps(m.kind) {
        return None;
    }
    // Les chariots sur rails ont leurs poussees a eux (voir `wagons::cart_push`).
    if mk::is_cart(m.kind) {
        return None;
    }
    let mut p = if mk::vehicle(m.kind) {
        let kg = m.ride.coque.map_or_else(|| foule::vide(m.kind) + shared::physics::HOMME * m.ride.seats.len() as f64, |c| c.masse());
        let pose = !matches!(m.ride.status, Status::InWater | Status::UnderWater | Status::UnderFlowing);
        Place::vehicule(m.kind, m.pos, m.yaw, kg, pose)?
    } else {
        Place::bete(m.espece(), m.pos, m.dims(), m.age < 0.0)
    };
    // Attelee, elle suit son chariot, qui la place.
    if m.leash.attele.is_some() {
        p.kg = f64::INFINITY;
    }
    Some(p)
}

impl Server {
    /// Les corps qui se touchent s'ecartent, chaque tick.
    pub(crate) fn serrer(&mut self) {
        /// Un corps, et jusqu'ou il va d'ouest en est : ranges ainsi, chacun ne regarde que ses voisins.
        struct Un {
            qui: Option<usize>,
            germe: u32,
            p: Place,
            ouest: f64,
            est: f64,
        }
        let un = |qui: Option<usize>, germe: u32, p: Place| Un { qui, germe, p, ouest: p.pos.x - p.envergure(), est: p.pos.x + p.envergure() };
        let sim = self.simulated();
        let mut l: Vec<Un> = self.mobs.iter().enumerate().filter(|(_, m)| Self::lives_in(&sim, m.pos)).filter_map(|(i, m)| Some(un(Some(i), m.id, place(m)?))).collect();
        if l.is_empty() {
            return;
        }
        let muet = |nom: &str| self.ordres.teams.values().any(|t| t.members.contains(nom) && !foule::se_poussent(Some(("", t.collision)), None));
        for (id, c) in &self.clients {
            if c.ready && !c.dead && c.dim == self.dim && c.riding.is_none() && c.sleeping.is_none() && !c.fly && c.mode != shared::rules::SPECTATOR && !muet(&c.name) {
                l.push(un(None, *id, Place::debout(Vec3::from(c.pos), c.hw(), c.h(), shared::physics::HOMME)));
            }
        }
        l.sort_by(|a, b| a.ouest.total_cmp(&b.ouest).then(a.germe.cmp(&b.germe)));
        let mut va = vec![Vec3::ZERO; l.len()];
        for i in 0..l.len() {
            for j in i + 1..l.len() {
                if l[j].ouest >= l[i].est {
                    break;
                }
                let (a, b) = (&l[i], &l[j]);
                // Deux joueurs : chacun se pousse chez lui.
                if a.qui.is_none() && b.qui.is_none() {
                    continue;
                }
                let germe = a.germe ^ b.germe;
                let Some([da, db]) = foule::ecarter(&a.p, &b.p, germe, a.qui.is_none() || b.qui.is_none(), DT) else { continue };
                va[i] += da;
                va[j] += db;
                // Deux barques qui se heurtent partagent leur elan.
                if let (true, true, Some(x), Some(y), Some((sens, _))) = (a.p.dur, b.p.dur, a.qui, b.qui, foule::touche(&a.p, &b.p, germe)) {
                    if let Some([vx, vy]) = foule::heurt(&a.p, &b.p, sens, self.mobs[x].vel, self.mobs[y].vel) {
                        (self.mobs[x].vel, self.mobs[y].vel) = (vx, vy);
                    }
                }
            }
        }
        for (u, d) in l.iter().zip(va) {
            let Some(m) = u.qui.map(|i| &mut self.mobs[i]).filter(|_| d.length_squared() > 1e-10) else { continue };
            let (demi, haut) = m.dims();
            // Un mur l'arrete ; le long du mur, il glisse.
            for pas in [Vec3::X * d.x, Vec3::Z * d.z] {
                let la = m.pos + pas.clamp_length_max(0.45);
                if !shared::physics::d::overlaps(&self.world, la + Vec3::Y * 0.01, demi, haut - 0.02) {
                    m.pos = la;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn pose(srv: &mut Server, k: shared::mobs::Espece, p: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(k, p, 0.0, mk::max_hp(k));
        id
    }
    fn ou(srv: &Server, id: u32) -> Vec3 {
        srv.mobs.iter().find(|m| m.id == id).unwrap().pos
    }
    fn plat(a: Vec3, b: Vec3) -> f64 {
        (a.x - b.x).hypot(a.z - b.z)
    }

    /// Trois cerfs nes au meme endroit se degagent ; contre un mur, aucun n'entre dedans ; et un tas de cerfs ne s'envole pas.
    #[test]
    fn les_betes_ne_tiennent_pas_au_meme_endroit() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        // Un enclos de trois cases sur trois.
        for k in -1..=3 {
            for p in [[-1, k], [3, k], [k, -1], [k, 3]] {
                for h in 0..2 {
                    srv.world.set([p[0], y as i32 + h, p[1]], shared::blocks::STONE, 0);
                }
            }
        }
        let l: Vec<u32> = (0..3).map(|_| pose(&mut srv, mk::COW, Vec3::new(1.5, y, 1.5))).collect();
        for _ in 0..100 {
            srv.serrer();
        }
        let p: Vec<Vec3> = l.iter().map(|i| ou(&srv, *i)).collect();
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            assert!(plat(p[a], p[b]) > 1.8 * mk::size(mk::COW).0, "ils se degagent : {p:?}");
        }
        assert!(p.iter().all(|q| q.x > 0.4 && q.x < 2.6 && q.z > 0.4 && q.z < 2.6 && q.y == y), "et restent dans l'enclos : {p:?}");
    }

    /// Un joueur ecarte une grue de son pas ; un ours de deux cents kilos, bien moins ; et s'il vole, s'il est assis ou si son equipe ne se pousse pas, rien.
    #[test]
    fn un_joueur_ecarte_ce_qu_il_touche() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, y, 0.5]);
        c.ready = true;
        c.name = "moi".into();
        srv.clients.insert(1, c);
        let recule = |srv: &mut Server, k: shared::mobs::Espece| {
            let p = Vec3::new(0.9, y, 0.5);
            let id = pose(srv, k, p);
            srv.serrer();
            let d = ou(srv, id).x - p.x;
            srv.mobs.retain(|m| m.id != id);
            d
        };
        let (grue, ours) = (recule(&mut srv, mk::CHICKEN), recule(&mut srv, mk::HIGUMA));
        assert!(grue > 0.07 && ours > 0.0 && ours < 0.055, "la grue {grue}, l'ours {ours}");
        srv.clients.get_mut(&1).unwrap().fly = true;
        assert_eq!(recule(&mut srv, mk::CHICKEN), 0.0, "il vole");
        srv.clients.get_mut(&1).unwrap().fly = false;
        let t = crate::equipes::Team { members: ["moi".to_string()].into(), collision: 1, ..Default::default() };
        srv.ordres.teams.insert("calmes".into(), t);
        assert_eq!(recule(&mut srv, mk::CHICKEN), 0.0, "son equipe ne se pousse pas");
    }

    /// Deux barques posees au meme endroit sur l'eau se separent, et se cognent sans se traverser.
    #[test]
    fn deux_barques_ne_se_traversent_pas() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        for x in -12..12 {
            for z in -12..12 {
                srv.world.ensure((x >> 4, z >> 4));
                srv.world.set([x, y as i32 - 1, z], shared::blocks::STONE, 0);
                srv.world.set([x, y as i32, z], shared::blocks::WATER, 0);
            }
        }
        // (Un serveur sans personne s'endort.)
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y + 3.0, 8.5]);
        (c.ready, c.mode, c.fly) = (true, shared::rules::SPECTATOR, true);
        srv.clients.insert(1, c);
        let (a, b) = (pose(&mut srv, mk::BOAT, Vec3::new(0.5, y + 0.6, 0.5)), pose(&mut srv, mk::CANOE, Vec3::new(0.6, y + 0.6, 0.5)));
        for _ in 0..60 {
            srv.tick();
        }
        let (pa, pb) = (ou(&srv, a), ou(&srv, b));
        assert!(plat(pa, pb) > 0.9, "elles se degagent : {pa:?} {pb:?}");
        // Le canoe lance sur la barque ne passe pas au travers, et la met en mouvement.
        let v = Vec3::new(pa.x - pb.x, 0.0, pa.z - pb.z).normalize();
        srv.mobs.iter_mut().find(|m| m.id == b).unwrap().vel = v * 2.0;
        for _ in 0..40 {
            srv.tick();
            assert!(plat(ou(&srv, a), ou(&srv, b)) > 0.75, "{:?} {:?}", ou(&srv, a), ou(&srv, b));
        }
        assert!((ou(&srv, a) - pa).dot(v) > 0.05, "la barque a bouge : {:?}", ou(&srv, a) - pa);
    }
}
