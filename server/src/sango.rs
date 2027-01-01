//! Les coraux sango cote serveur (D15a ; les regles dans `shared::sango`) : l'appui qui manque, le corail a sec qui
//! blanchit trois a cinq secondes plus tard (CoralBlock.tick, BaseCoralPlantTypeBlock.tryScheduleDieTick), la pose
//! dans l'eau ou au mur, la casse qui laisse l'eau.
use super::*;
use shared::blocks::B;
use shared::sango::{self, Coral, Form};

impl Server {
    /// Le corail touche-t-il l'eau ?
    fn sango_wet(&self, c: Coral, p: [i32; 3]) -> bool {
        sango::touches_water(c, p, |q| self.world.get(q).map_or(WATER, |x| x.0))
    }

    /// Un corail dont un voisin (ou lui-meme) vient de changer : sans appui il disparait sans rien laisser (l'eau
    /// reste) ; vivant et a sec, il blanchira dans 60 a 99 ticks si l'eau ne revient pas.
    pub(crate) fn sango_react(&mut self, p: [i32; 3], b: B, m: u8) {
        let Some(c) = sango::of(b, m) else { return };
        if let Some(s) = sango::support(c, p) {
            if !self.world.get(s).is_none_or(|(u, um)| blocks::massive(u, um)) {
                self.world.set(p, if c.wet { WATER } else { AIR }, 0);
                return;
            }
        }
        if !c.dead && !self.sango_wet(c, p) {
            let delay = 60 + self.rng.range(0, 40) as u64;
            self.world.schedule(p, b, delay, 0);
        }
    }

    /// Le tick planifie d'un corail : toujours a sec, il blanchit.
    pub(crate) fn sango_tick(&mut self, p: [i32; 3], b: B, m: u8) {
        let Some(c) = sango::of(b, m) else { return };
        if !c.dead && !self.sango_wet(c, p) {
            let (nb, nm) = sango::place(sango::bleached(c));
            self.world.set(p, nb, nm);
        }
    }

    /// Casse le corail que porte l'eau en `p` : l'eau reste ; au Toucher de soie, le corail.
    pub(crate) fn cut_sango(&mut self, p: [i32; 3], harvest: bool) {
        let Some((b, m)) = self.world.get(p) else { return };
        self.world.set(p, WATER, 0);
        if harvest && self.game.on(shared::gamerules::BLOCK_DROPS) {
            let ench = self.dig_ench;
            let loot = items::drops_by(b, m, &mut self.rng, ench, self.dig_tool);
            for st in loot {
                self.drop_at_block(p, st);
            }
        }
    }

    /// La meta d'un corail qu'on pose : l'eventail s'accroche au mur vise, ou se pose au sol.
    pub(crate) fn sango_meta(nb: B, normal: [i32; 3]) -> u8 {
        if sango::of(nb, 0).is_some_and(|c| c.form == Form::Fan) && normal[1] == 0 {
            shared::signal::DIRS4.iter().position(|d| *d == normal).map_or(0, |k| k as u8 + 1)
        } else {
            0
        }
    }

    /// Un corail ou un eventail pose dans une source d'eau : l'eau le porte (et le garde en vie).
    pub(crate) fn place_wet_sango(&mut self, cell: [i32; 3], nb: B, meta: u8) -> bool {
        let Some(c) = sango::of(nb, meta).filter(|c| c.form != Form::Block) else { return false };
        if !self.world.get(cell).is_some_and(shared::liquide::pleine) {
            return false;
        }
        let (b, m) = sango::place(Coral { wet: true, ..c });
        self.world.set(cell, b, m)
    }

    /// EPICUBE_DEMO=sango : un bassin peu profond garni de coraux et d'eventails ; a son bord, des blocs vivants
    /// qui trempent, des eventails accroches dans l'eau ; plus loin, a sec, des blocs, coraux et eventails blanchis.
    pub(crate) fn demo_sango(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -4..=17 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let pool = (-5..=5).contains(&x) && (3..=9).contains(&z);
                self.world.set([p[0], p[1] - 1, p[2]], blocks::SAND, 0);
                self.world.set(p, if pool { WATER } else { blocks::SAND }, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let at = |x: i32, y: i32, z: i32| [o[0] + x, o[1] + y, o[2] + z];
        for color in 0..sango::COLORS {
            let x = -4 + 2 * color as i32;
            // Dans le bassin : un corail, un eventail au sol.
            let (b, m) = sango::place(Coral { form: Form::Plant, color, dead: false, wall: None, wet: true });
            self.world.set(at(x, -1, 4), b, m);
            let (b, m) = sango::place(Coral { form: Form::Fan, color, dead: false, wall: None, wet: true });
            self.world.set(at(x, -1, 6), b, m);
            // Au bord, un bloc vivant qui trempe, un eventail accroche du cote de l'eau.
            self.world.set(at(x, -1, 10), sango::block(Form::Block, color, false), 0);
            let (b, m) = sango::place(Coral { form: Form::Fan, color, dead: false, wall: Some(3), wet: true });
            self.world.set(at(x, -1, 9), b, m);
            // A sec : le bloc blanchi, son corail dessus ; un eventail blanchi au flanc.
            self.world.set(at(x, 0, 12), sango::block(Form::Block, color, true), 0);
            self.world.set(at(x, 1, 12), sango::block(Form::Plant, color, true), 0);
            let (b, m) = sango::place(Coral { form: Form::Fan, color, dead: true, wall: Some(3), wet: false });
            self.world.set(at(x, 0, 11), b, m);
        }
        self.time = 5000.0 / 24000.0;
    }

    /// EPICUBE_DEMO=ryugu : les pierres de Ryugu sous toutes leurs formes, en rang, et des lanternes de Ryugu, la
    /// nuit.
    pub(crate) fn demo_ryugu(&mut self) {
        use shared::ishi::{self, RYUGU, RYUGU_BRIQUES, RYUGU_SOMBRE};
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -4..=10 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, ishi::block(RYUGU_SOMBRE), 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let forms: Vec<B> = [RYUGU, RYUGU_BRIQUES, RYUGU_SOMBRE].iter().flat_map(|f| [ishi::BLOCK, ishi::SLAB, ishi::STAIRS, ishi::WALL].into_iter().filter_map(move |k| ishi::id(*f, k))).collect();
        for (k, b) in forms.iter().enumerate() {
            self.world.set([o[0] + 5 - k as i32, o[1], o[2] + 5], *b, 0);
        }
        for x in [-6, -2, 2, 6] {
            self.world.set([o[0] + x, o[1], o[2] + 3], shared::ryugu::TORO, 0);
        }
        for x in -5..=5 {
            self.world.set([o[0] + x, o[1] + 1, o[2] + 6], ishi::block(RYUGU_BRIQUES), 0);
            self.world.set([o[0] + x, o[1], o[2] + 6], ishi::block(RYUGU), 0);
        }
        self.world.set([o[0], o[1] + 2, o[2] + 6], shared::ryugu::TORO, 0);
        self.time = 0.62;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15a : un bloc a sec blanchit, un bloc qui trempe vit ; l'eventail sans mur disparait (l'eau reste) ; on
    /// le pose dans l'eau ; casse, il laisse l'eau et ne rend rien sans Toucher de soie.
    #[test]
    fn the_sango_bleach_out_of_water() {
        let mut srv = Server::new(7, None);
        for x in -3..=3 {
            for z in -3..=3 {
                srv.world.ensure((x >> 4, z >> 4));
                srv.world.set([x, 199, z], blocks::STONE, 0);
            }
        }
        let dry = [1, 200, 0];
        let soaked = [-2, 200, 0];
        srv.world.set(dry, sango::block(Form::Block, 0, false), 0);
        srv.world.set(soaked, sango::block(Form::Block, 1, false), 0);
        // L'eau dessus, enfermee.
        for q in [[-1, 201, 0], [-3, 201, 0], [-2, 201, 1], [-2, 201, -1], [-2, 202, 0]] {
            srv.world.set(q, blocks::STONE, 0);
        }
        srv.world.set([-2, 201, 0], WATER, 0);
        srv.run_updates(50);
        assert_eq!(srv.world.get(dry), Some((sango::block(Form::Block, 0, false), 0)), "pas encore");
        srv.run_updates(60);
        assert_eq!(srv.world.get(dry), Some((sango::block(Form::Block, 0, true), 0)), "blanchi");
        assert_eq!(srv.world.get(soaked).map(|x| x.0), Some(sango::block(Form::Block, 1, false)), "il trempe");
        // Un eventail dans l'eau, accroche a un mur.
        let wall = [0, 200, 3];
        srv.world.set(wall, blocks::STONE, 0);
        let fan = Coral { form: Form::Fan, color: 2, dead: false, wall: Some(2), wet: true };
        let at = [0, 200, 4];
        let (b, m) = sango::place(fan);
        srv.world.set(at, b, m);
        for q in [[-1, 200, 4], [1, 200, 4], [0, 200, 5], [0, 199, 4]] {
            srv.world.set(q, blocks::STONE, 0);
        }
        srv.run_updates(120);
        assert_eq!(srv.world.get(at), Some((b, m)), "dans l'eau, il vit");
        srv.world.set(wall, AIR, 0);
        srv.run_updates(2);
        assert_eq!(srv.world.get(at).map(|x| x.0), Some(WATER));
        assert!(srv.world.get(at).is_some_and(|(b, m)| sango::of(b, m).is_none()), "sans mur, il part ; l'eau reste");
        // Pose dans une source, puis casse sans Toucher de soie.
        let cell = [2, 200, 2];
        srv.world.set(cell, WATER, 0);
        assert!(srv.place_wet_sango(cell, sango::block(Form::Plant, 4, false), 0));
        assert!(srv.world.get(cell).is_some_and(|(b, m)| sango::is_wet(b, m)));
        srv.cut_sango(cell, true);
        assert_eq!(srv.world.get(cell), Some((WATER, 0)));
        assert!(srv.drops.is_empty());
        // La face visee oriente l'eventail.
        assert_eq!(Server::sango_meta(sango::block(Form::Fan, 0, false), [0, 0, -1]), 4);
        assert_eq!(Server::sango_meta(sango::block(Form::Fan, 0, false), [0, 1, 0]), 0);
        assert_eq!(Server::sango_meta(sango::block(Form::Plant, 0, false), [1, 0, 0]), 0);
    }
}
