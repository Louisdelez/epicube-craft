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
        for q in cells {
            // L'eau gardee dans un bloc se boit aussi (voir `shared::mizu`).
            if self.world.set_wet(q, false) {
                continue;
            }
            let Some((b, m)) = self.world.get(q) else { continue };
            if let Some(c) = shared::sango::of(b, m).filter(|c| c.wet) {
                let (nb, nm) = shared::sango::place(shared::sango::Coral { wet: false, ..c });
                self.world.set(q, nb, nm);
                continue;
            }
            self.world.set(q, AIR, 0);
            if blocks::is_kelp(b, m) && drops {
                self.drop_at_block(q, Stack::new(blocks::KOMBU as items::Id, 1));
            }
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
        self.world.furnaces.insert([o[0] + 3, o[1], o[2] + 2], crate::world::Furnace { input: Some(Stack::new(NURE as items::Id, 1)), fuel: Some(Stack::new(items::BUCKET, 1)), ..Default::default() });
        self.time = 5000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15c : le kaimen pose contre l'eau la boit et se gorge d'eau, le kombu tombe, le corail reste a sec ; sans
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
        // Un bassin de 3 x 3 dans la pierre, un kombu et un corail dedans.
        for x in 5..8 {
            for z in 5..8 {
                srv.world.set([x, 200, z], WATER, 0);
            }
        }
        srv.world.set([5, 200, 5], WATER, blocks::KELP + 3);
        let (cb, cm) = shared::sango::place(shared::sango::Coral { form: shared::sango::Form::Plant, color: 1, dead: false, wall: None, wet: true });
        srv.world.set([7, 200, 7], cb, cm);
        srv.run_updates(5);
        srv.world.set([8, 200, 6], KAIMEN, 0);
        srv.run_updates(1);
        assert_eq!(srv.world.get([8, 200, 6]), Some((NURE, 0)));
        assert!((5..8).all(|x| (5..8).all(|z| srv.world.get([x, 200, z]).is_some_and(|(b, _)| b != WATER))), "le bassin est bu");
        assert_eq!(srv.world.get([7, 200, 7]).map(|x| x.0), Some(shared::sango::block(shared::sango::Form::Plant, 1, false)));
        assert!(srv.drops.iter().any(|d| d.stack.id == blocks::KOMBU as items::Id));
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
        // Au four : sec, et le seau du combustible rempli.
        let f = [10, 201, 10];
        srv.world.set(f, FURNACE, 0);
        srv.world.furnaces.insert(f, crate::world::Furnace { input: Some(Stack::new(NURE as items::Id, 1)), fuel: Some(Stack::new(items::COAL, 1)), ..Default::default() });
        for _ in 0..(shared::temps::cuisson(NURE as items::Id) / 60.0) as usize + 2 {
            srv.ecouler(60.0);
            srv.tick_furnaces();
            if let Some(fu) = srv.world.furnaces.get_mut(&f) {
                if fu.fuel.is_none() {
                    fu.fuel = Some(Stack::new(items::BUCKET, 1));
                }
            }
        }
        let fu = &srv.world.furnaces[&f];
        assert_eq!(fu.output.map(|s| s.id), Some(KAIMEN as items::Id));
        assert_eq!(fu.fuel.map(|s| s.id), Some(items::WATER_BUCKET));
    }
}
