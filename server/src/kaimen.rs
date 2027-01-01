//! Le kaimen cote serveur (D15c ; les regles dans `shared::kaimen`) : il boit l'eau qui le touche
//! (SpongeBlock.tryAbsorbWater), gorge d'eau il seche a Yomi (WetSpongeBlock.onPlace).
use super::*;
use shared::blocks::B;
use shared::kaimen::{self, KAIMEN, NURE};

impl Server {
    /// Un kaimen dont un voisin (ou lui-meme) vient de changer.
    pub(crate) fn kaimen_react(&mut self, p: [i32; 3], b: B) {
        if b == KAIMEN {
            let get = |q: [i32; 3]| self.world.liquid(q).map_or(AIR, |x| x.0);
            if kaimen::touches_water(p, get) {
                self.kaimen_absorb(p);
            }
        } else if b == NURE && shared::terre::chaud(self.dim) {
            // A Yomi, l'eau s'evapore d'un coup.
            self.world.set(p, KAIMEN, 0);
            self.sound(p, shared::proto::sound::KAIMEN, 1);
        }
    }

    /// Le kaimen en `p` boit l'eau autour de lui et se gorge d'eau. Le kombu et l'amamo bus tombent (le kombu laisse
    /// sa piece), le corail sango reste a sec. Vrai s'il a bu.
    pub(crate) fn kaimen_absorb(&mut self, p: [i32; 3]) -> bool {
        let get = |q: [i32; 3]| self.world.liquid(q).map_or(AIR, |x| x.0);
        let cells = kaimen::absorb(p, get);
        if cells.is_empty() {
            return false;
        }
        let drops = self.game.on(shared::gamerules::BLOCK_DROPS);
        // Une eponge d'un metre cube en tient neuf cents litres, pas un etang.
        const TIENT: f64 = 0.9;
        let mut bu = 0.0;
        for q in cells {
            if bu > TIENT - 0.01 {
                break;
            }
            // L'eau gardee dans un bloc se boit aussi (voir `shared::mizu`).
            if self.world.set_wet(q, false) {
                bu += TIENT;
                continue;
            }
            let Some((b, m)) = self.world.get(q) else { continue };
            if let Some(c) = shared::sango::of(b, m).filter(|c| c.wet) {
                let (nb, nm) = shared::sango::place(shared::sango::Coral { wet: false, ..c });
                self.world.set(q, nb, nm);
                bu += TIENT;
                continue;
            }
            if blocks::is_kelp(b, m) {
                self.world.set(q, AIR, 0);
                bu += TIENT;
                if drops {
                    self.drop_at_block(q, Stack::new(blocks::KOMBU as items::Id, 1));
                }
                continue;
            }
            bu += self.world.puiser(q, WATER, TIENT - bu);
        }
        if bu < 0.01 {
            return false;
        }
        self.world.set(p, NURE, 0);
        self.sound(p, shared::proto::sound::KAIMEN, 0);
        true
    }

    /// EPICUBE_DEMO=kaimen : un bassin de deux de fond garni de kombu, un kaimen pose a son bord qui l'a bu (il n'en
    /// reste que ce qui etait hors de sa portee) ; un kaimen sec a cote, un four ou seche un kaimen gorge d'eau.
    pub(crate) fn demo_kaimen(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -4..=20 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let pool = (-10..=10).contains(&x) && (4..=18).contains(&z);
                self.world.set([p[0], p[1] - 2, p[2]], blocks::SAND, 0);
                for dy in 0..2 {
                    self.world.set([p[0], p[1] - dy, p[2]], if pool { WATER } else { blocks::SAND }, if pool && dy == 1 && (x + z) % 3 == 0 { blocks::KELP + 5 } else { 0 });
                }
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        self.world.set([o[0], o[1] - 1, o[2] + 3], KAIMEN, 0);
        self.world.set([o[0] - 3, o[1], o[2] + 2], KAIMEN, 0);
        self.world.set([o[0] + 3, o[1], o[2] + 2], FURNACE, 0);
        self.time = 5000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15c : le kaimen pose contre l'eau en boit neuf cents litres ; sans
    /// eau il reste sec ; a Yomi, le kaimen gorge d'eau seche ; au four, il seche et remplit le seau.
    #[test]
    fn the_kaimen_soaks_and_dries() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, 199, z], blocks::STONE, 0);
                srv.world.set([x, 200, z], blocks::STONE, 0);
            }
        }
        // Un bassin de 3 x 3 dans la pierre.
        for x in 5..8 {
            for z in 5..8 {
                srv.world.set([x, 200, z], WATER, 0);
            }
        }
        srv.run_updates(5);
        // L'eau du bassin, et celle que le remous a jetee sur ses bords.
        let eau = |srv: &Server, l: std::ops::Range<i32>| l.clone().flat_map(|x| l.clone().flat_map(move |z| [[x, 200, z], [x, 201, z]])).map(|p| srv.world.profondeur(p)).sum::<f64>();
        srv.world.set([8, 200, 6], KAIMEN, 0);
        srv.run_updates(1);
        assert_eq!(srv.world.get([8, 200, 6]), Some((NURE, 0)));
        srv.run_updates(600);
        // (Tant que l'eau bouge, le monde ne la montre qu'a deux centimetres pres.)
        srv.world.eaux_au_net();
        let (reste, partout) = (eau(&srv, 5..8), eau(&srv, 0..16));
        let du = 9.0 * shared::liquide::RASE - 0.9;
        assert!((partout - du).abs() < 0.03 && reste > du - 0.2, "{reste} m3 dans le bassin, {partout} en tout, {du} attendus");
        // Sans eau, il reste sec.
        srv.world.set([2, 201, 2], KAIMEN, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get([2, 201, 2]), Some((KAIMEN, 0)));
        // A Yomi, le kaimen gorge d'eau seche.
        srv.dim = 1;
        srv.world.set([3, 201, 3], NURE, 0);
        srv.run_updates(1);
        assert_eq!(srv.world.get([3, 201, 3]), Some((KAIMEN, 0)));
        srv.dim = 0;
        // Au four, tiede : il seche.
        assert_eq!(shared::cuisson::de(NURE as items::Id).map(|c| c.sort), Some(KAIMEN as items::Id));
    }
}
