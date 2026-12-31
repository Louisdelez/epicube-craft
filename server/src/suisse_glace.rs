//! Les glaces des glaciers (lot A7 du plan Suisse) :
//! - le pont de neige jete sur une crevasse cede sous le pied d'un joueur, avec la neige qui le prolonge : on tombe
//!   dans la crevasse. Qui vole, le spectateur et le mort ne pesent rien ;
//! - la glace bleue de glacier fond au chaud : pres d'une lumiere vive (onze ou plus), comme la glace, ou dans un monde
//!   chaud ou elle s'evapore. Elle conserve les aliments : c'est decrit au plan, pas encore programme.
use crate::Server;
use shared::apport::PONT_NEIGE;
use shared::blocks::*;

/// Jusqu'ou un pont de neige cede autour du pas.
const PORTEE: i32 = 3;

impl Server {
    /// Le joueur `id` se tient en `pos` : s'il pese sur un pont de neige, le pont cede.
    pub(crate) fn pont_de_neige(&mut self, id: u32, pos: [f64; 3]) {
        let pese = self.clients.get(&id).is_some_and(|c| !c.dead && !c.fly && c.mode != shared::rules::SPECTATOR);
        if !pese {
            return;
        }
        let (x, z, y) = (pos[0].floor() as i32, pos[2].floor() as i32, (pos[1] - 0.2).floor() as i32);
        // Sous les pieds, ou sous la couche de neige posee dessus.
        if let Some(p) = [y, y - 1].into_iter().map(|y| [x, y, z]).find(|p| self.world.get(*p).is_some_and(|(b, _)| b == PONT_NEIGE)) {
            self.ceder(p);
        }
    }

    /// Le pont de neige cede en `p`, et toute la neige du pont qui le touche, a `PORTEE` blocs au plus.
    pub(crate) fn ceder(&mut self, p: [i32; 3]) {
        let mut file = vec![p];
        while let Some(q) = file.pop() {
            if self.world.get(q).map(|x| x.0) != Some(PONT_NEIGE) {
                continue;
            }
            self.world.set(q, AIR, 0);
            let dessus = [q[0], q[1] + 1, q[2]];
            if self.world.get(dessus).is_some_and(|(b, _)| b == SNOW_LAYER) {
                self.world.set(dessus, AIR, 0);
            }
            for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
                let n = [q[0] + d[0], q[1], q[2] + d[1]];
                if (n[0] - p[0]).abs() <= PORTEE && (n[2] - p[2]).abs() <= PORTEE {
                    file.push(n);
                }
            }
        }
    }

    /// Un tick au hasard sur la glace bleue de glacier : au chaud, elle fond.
    pub(crate) fn fond_glace_glacier(&mut self, p: [i32; 3]) {
        if (shared::terre::chaud(self.dim) || self.block_lit(p, 11)) && self.arrive(shared::temps::GLACE_DE_GLACIER) {
            self.melt_ice(p);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server};
    use shared::apport::{GLACE_GLACIER, PONT_NEIGE};
    use shared::blocks::*;
    use std::sync::mpsc;

    /// Une crevasse de six blocs, couverte d'un pont de neige de trois de long, entre deux bords de glace.
    fn crevasse() -> Server {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for x in 2..14 {
            for z in 2..14 {
                for y in 290..=300 {
                    srv.world.set([x, y, z], GLACE_GLACIER, 0);
                }
                for y in 301..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        for x in 2..14 {
            for z in 7..10 {
                for y in 295..=300 {
                    srv.world.set([x, y, z], AIR, 0);
                }
                srv.world.set([x, 300, z], PONT_NEIGE, 0);
            }
        }
        srv
    }

    /// A7 : un pont de neige cede sous le pied d'un joueur, et il tombe dans la crevasse ; un pont ou personne ne
    /// marche tient.
    #[test]
    fn un_pont_de_neige_cede() {
        let mut srv = crevasse();
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 4.5]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        srv.on_pos(1, [8.5, 301.0, 4.5], 0.0, 0.0, true);
        assert_eq!(srv.world.get([8, 300, 8]).map(|x| x.0), Some(PONT_NEIGE), "un pont ou personne ne marche tient");
        // Un pas sur le pont.
        srv.on_pos(1, [8.5, 301.0, 7.5], 0.0, 0.0, true);
        assert_eq!(srv.world.get([8, 300, 7]).map(|x| x.0), Some(AIR), "le pont ne cede pas");
        assert_eq!(srv.world.get([8, 300, 9]).map(|x| x.0), Some(AIR), "le pont cede tout autour du pas");
        assert_eq!(srv.world.get([8, 299, 8]).map(|x| x.0), Some(AIR), "la crevasse est la, dessous");
        // Plus loin que la portee, le pont tient encore.
        assert_eq!(srv.world.get([13, 300, 8]).map(|x| x.0), Some(PONT_NEIGE));
        // Qui vole ne pese rien.
        srv.clients.get_mut(&1).unwrap().fly = true;
        srv.pont_de_neige(1, [13.5, 301.0, 8.5]);
        assert_eq!(srv.world.get([13, 300, 8]).map(|x| x.0), Some(PONT_NEIGE));
    }

    /// La glace bleue de glacier fond pres d'une lumiere vive, et tient dans le noir.
    #[test]
    fn la_glace_de_glacier_fond_au_chaud() {
        let mut srv = Server::new(7, None);
        srv.temps.hasard = Some(1e9);
        srv.world.ensure((0, 0));
        assert!(crate::sim::ticks_randomly(GLACE_GLACIER));
        let p = [8, 200, 8];
        for dy in -2..=2 {
            for dz in -2..=2 {
                for dx in -2..=2 {
                    srv.world.set([p[0] + dx, p[1] + dy, p[2] + dz], STONE, 0);
                }
            }
        }
        srv.world.set(p, GLACE_GLACIER, 0);
        srv.fond_glace_glacier(p);
        assert_eq!(srv.world.get(p).map(|x| x.0), Some(GLACE_GLACIER), "dans le noir, elle tient");
        srv.world.set([p[0] + 1, p[1], p[2]], LANTERN, 0);
        srv.fond_glace_glacier(p);
        assert_ne!(srv.world.get(p).map(|x| x.0), Some(GLACE_GLACIER), "pres d'une lumiere, elle fond");
    }
}
