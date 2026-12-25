//! Les pieges des donjons de la Suisse (lot G16 de son plan ; leurs murs sont dans `shared::suisse::donjons`). Rien ne
//! se retient : ce qui est pose dans le monde dit ou l'on en est.
//! - La mine de sel : qui entre dans la chambre du tresor fait monter l'eau ; sorti, elle redescend.
//! - La mine d'or du col : le gravier du plafond tombe sur qui passe sans regarder. Accroupi, on ne reveille rien.
//! - Le chateau du reitre : la cloche de la rive baisse le pont-levis.
//! - La manufacture arretee : trois rouages remettent la grande horloge en marche ; la grille se leve.
//! - Le coeur du glacier : le froid prend, partout ou n'eclaire aucune flamme.
use super::*;
use glam::DVec3 as Vec3;
use shared::apport as ap;
use shared::blocks::{AIR, GRAVEL, WATER};
use shared::proto::sound as son;
use shared::suisse::donjons as dj;
use shared::terre::SUISSE;
use shared::usa::dits::dit;

/// L'eau de la mine monte d'un bloc en tant de ticks, et redescend deux fois plus vite.
const MONTE: u64 = 200;
const DESCEND: u64 = 100;
const ROUAGES: u8 = 3;

type Boite = ([i32; 3], [i32; 3]);

fn dans(b: &Boite, p: Vec3) -> bool {
    let q = [p.x.floor() as i32, (p.y + 0.2).floor() as i32, p.z.floor() as i32];
    (0..3).all(|k| (b.0[k]..=b.1[k]).contains(&q[k]))
}

fn cases(b: Boite) -> impl Iterator<Item = [i32; 3]> {
    (b.0[1]..=b.1[1]).flat_map(move |y| (b.0[2]..=b.1[2]).flat_map(move |z| (b.0[0]..=b.1[0]).map(move |x| [x, y, z])))
}

impl Server {
    /// Chaque tick, en Suisse.
    pub(crate) fn tick_donjons_suisses(&mut self) {
        if self.tick % 10 != 6 {
            return;
        }
        let seed = self.world.graine();
        let joueurs: Vec<(u32, Vec3)> = self.presents().into_iter().filter(|(id, _)| self.clients.get(id).is_some_and(|c| !c.dead && shared::rules::touches(c.mode))).collect();
        let mut geles = HashSet::new();
        let mut mines: Vec<Boite> = Vec::new();
        for (id, p) in &joueurs {
            let Some(v) = dj::autour(seed, p.x as i32, p.z as i32, p.x as i32, p.z as i32).into_iter().next() else { continue };
            match dj::rang(&v) {
                Some(dj::SEL) => {
                    let (zones, tresor) = dj::zones_du_sel(&v);
                    if !mines.contains(&tresor) {
                        mines.push(tresor);
                        self.eau_du_sel(&zones, &tresor, &joueurs);
                    }
                }
                Some(dj::COL) => self.plafond_du_col(*id, *p),
                Some(dj::COEUR) if p.y < v.site[1] as f64 - 2.0 => {
                    let feu = self.clients.get(id).is_some_and(|c| [c.held(), c.offhand.map(|s| s.id)].iter().flatten().any(|h| *h == blocks::TORCH as items::Id || *h == blocks::LANTERN as items::Id));
                    let q = [p.x.floor() as i32, (p.y + 0.5).floor() as i32, p.z.floor() as i32];
                    if !feu && !self.block_lit(q, 9) {
                        geles.insert(*id);
                        if !self.liens.geles.contains(id) {
                            self.info(*id, &dit("Le froid vous prend. Une torche en main, ou une flamme tout près, le tient à distance.", &[]));
                        }
                    }
                }
                _ => {}
            }
        }
        self.liens.geles = geles;
    }

    /// L'eau salee monte d'un etage, ou redescend.
    fn eau_du_sel(&mut self, zones: &[Boite; 3], tresor: &Boite, joueurs: &[(u32, Vec3)]) {
        let etage = |s: &Server, y: i32, quoi: shared::blocks::B| zones.iter().filter(|b| (b.0[1]..=b.1[1]).contains(&y)).flat_map(|b| cases(([b.0[0], y, b.0[2]], [b.1[0], y, b.1[2]]))).filter(|q| s.world.get(*q).is_some_and(|c| c.0 == quoi)).collect::<Vec<_>>();
        let (bas, haut) = (zones.iter().map(|b| b.0[1]).min().unwrap_or(0), zones.iter().map(|b| b.1[1]).max().unwrap_or(0));
        // Le plus haut etage de la chambre deja noye.
        let noye = |s: &Server, y: i32| cases(([tresor.0[0], y, tresor.0[2]], [tresor.1[0], y, tresor.1[2]])).any(|q| s.world.get(q).is_some_and(|c| c.0 == WATER && c.1 == 0));
        let niveau = (bas..=haut).rev().find(|y| noye(self, *y));
        let dedans = joueurs.iter().any(|(_, p)| dans(tresor, *p));
        let pres = joueurs.iter().any(|(_, p)| zones.iter().any(|b| dans(b, *p)));
        if dedans && self.tick / 10 % (MONTE / 10) == 0 {
            let y = niveau.map_or(bas, |n| n + 1);
            if y > haut {
                return;
            }
            for q in etage(self, y, AIR) {
                self.world.set(q, WATER, 0);
            }
            self.sound(tresor.0, son::AWA, 1);
            if niveau.is_none() {
                for (id, _) in joueurs.iter().filter(|(_, p)| dans(tresor, *p)) {
                    self.info(*id, &dit("Un verrou a cédé derrière le mur. L'eau salée monte !", &[]));
                }
            }
        } else if !pres && self.tick / 10 % (DESCEND / 10) == 0 {
            if let Some(y) = niveau {
                for q in etage(self, y, WATER) {
                    self.world.set(q, AIR, 0);
                }
            }
        }
    }

    /// Le gravier au-dessus de qui marche : il grince, puis il tombe.
    fn plafond_du_col(&mut self, id: u32, p: Vec3) {
        if self.clients.get(&id).is_none_or(|c| c.sneaking) {
            return;
        }
        let o = [p.x.floor() as i32, (p.y + 0.2).floor() as i32, p.z.floor() as i32];
        let au_dessus = (3..=4).map(|h| [o[0], o[1] + h, o[2]]).find(|q| self.world.get(*q).is_some_and(|b| b.0 == GRAVEL) && self.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|b| b.0 == AIR));
        let Some(q) = au_dessus else { return };
        self.broadcast(ServerMsg::Particles { kind: 14, pos: [q[0] as f64 + 0.5, q[1] as f64 - 0.1, q[2] as f64 + 0.5], delta: [0.4, 0.0, 0.4], speed: 0.01, count: 6 }, None);
        if self.rng.chance(0.3) {
            // Toute la croute lache d'un coup, un bloc autour.
            for (x, z) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                let r = [q[0] + x, q[1], q[2] + z];
                if self.world.get(r).is_some_and(|b| b.0 == GRAVEL) && self.world.get([r[0], r[1] - 1, r[2]]).is_some_and(|b| b.0 == AIR) {
                    self.start_fall_hurting(r, GRAVEL, 0, 2.0);
                }
            }
            self.sound(q, son::BETE, son::BETE_FEND);
        }
    }

    /// La cloche qu'on touche : celle d'un chateau baisse son pont. La cloche sonne de toute facon.
    pub(crate) fn sonner_le_pont(&mut self, id: u32, pos: [i32; 3]) {
        if self.dim != SUISSE {
            return;
        }
        let Some(v) = dj::ici(self.world.graine(), dj::REITRE, pos[0], pos[2]) else { return };
        let (cloche, leve, baisse) = dj::pont_levis(&v);
        if cloche != pos {
            return;
        }
        let bois = shared::woods::planks(shared::woods::EPICEA);
        let mut bouge = false;
        for q in cases(leve) {
            if self.world.get(q).is_some_and(|b| b.0 != AIR) {
                self.world.set(q, AIR, 0);
                bouge = true;
            }
        }
        if !bouge {
            return;
        }
        for q in cases(baisse) {
            self.world.set(q, bois, 0);
        }
        self.sound(leve.0, son::BETE, son::BETE_MARTEAU);
        self.info(id, &dit("Les chaînes crient, le pont-levis tombe en travers de la douve.", &[]));
    }

    /// La grande horloge : trois rouages la remettent en marche.
    pub(crate) fn remonter_la_grande_horloge(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get(pos) else { return false };
        let marche = m >> 2 & 1 == 1;
        if !marche {
            let Some(c) = self.clients.get_mut(&id) else { return false };
            let creatif = c.mode == shared::rules::CREATIVE;
            let assez = c.inv[c.sel].is_some_and(|s| s.id == ap::ROUAGE && s.n >= ROUAGES);
            if !assez {
                self.info(id, &dit("Elle s'est arrêtée il y a longtemps. Il lui manque trois rouages.", &[]));
                return true;
            }
            if !creatif {
                c.inv[c.sel] = c.inv[c.sel].and_then(|s| (s.n > ROUAGES).then_some(Stack { n: s.n - ROUAGES, ..s }));
                c.inv_dirty = true;
            }
            self.world.set(pos, b, m | 4);
            self.sound(pos, son::BONSHO, 0);
        }
        let v = (self.dim == SUISSE).then(|| dj::ici(self.world.graine(), dj::MANUFACTURE, pos[0], pos[2])).flatten();
        let Some((_, grille)) = v.map(|v| dj::grande_horloge(&v)).filter(|h| h.0 == pos) else {
            if marche {
                let (h, mn) = shared::suisse::horlogerie::heure(self.time);
                self.info(id, &shared::suisse::horlogerie::dire(h, mn));
            }
            return true;
        };
        let mut levee = false;
        for q in cases(grille) {
            if self.world.get(q).is_some_and(|b| b.0 != AIR) {
                self.world.set(q, AIR, 0);
                levee = true;
            }
        }
        if levee {
            self.sound(grille.0, son::BETE, son::BETE_MARTEAU);
            self.info(id, &dit("Tic. Tac. Toute la manufacture se remet à battre, et la grille se lève.", &[]));
        }
        if self.donner_legende(id, ap::CLEF_HORLOGER) {
            self.info(id, &dit("Une clef pendait au balancier. Elle est à vous.", &[]));
        }
        true
    }
}
