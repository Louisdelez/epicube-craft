//! Les colonnes de bulles et les umi-hotaru cote serveur (D15e ; les regles dans `shared::awa` et
//! `shared::umihotaru`) : une source d'eau prend ou perd ses bulles selon son pied, et la colonne suit de case en
//! case (BubbleColumnBlock.updateColumn) ; la poudre d'os multiplie les umi-hotaru sur le corail.
use super::*;
use shared::signal::add;
use shared::awa::{self, ARDENT};
use shared::umihotaru::{self, UMIHOTARU};

impl Server {
    /// Une source d'eau dont un voisin vient de changer : elle bouillonne si son pied est du sable des ames, de la
    /// roche ardente ou une colonne, et redevient calme sinon. Le changement reveille la case du dessus, et la
    /// colonne monte ou s'eteint ainsi jusqu'a la surface.
    pub(crate) fn awa_react(&mut self, p: [i32; 3], m: u8) {
        if !awa::can_hold(WATER, m) {
            return;
        }
        let (below, below_m) = self.world.get(add(p, [0, -1, 0])).unwrap_or((AIR, 0));
        let want = awa::wanted(below, below_m);
        if want != m {
            self.world.set(p, WATER, want);
        }
    }

    /// La poudre d'os sur les umi-hotaru dans l'eau en `p` (sur un bloc de corail) : elles passent a quatre, et
    /// d'autres naissent sur les blocs de corail voisins.
    pub(crate) fn umihotaru_bonemeal(&mut self, p: [i32; 3]) {
        let world = &self.world;
        let sown = umihotaru::bonemeal(p, &mut self.rng, |q| world.get(q).unwrap_or((AIR, 0)));
        for (q, n) in sown {
            let (b, m) = umihotaru::place(n, true);
            self.world.set(q, b, m);
        }
        let (b, m) = umihotaru::place(4, true);
        self.world.set(p, b, m);
    }

    /// EPICUBE_DEMO=bulles : un bassin de cinq de fond, sur des blocs de corail, ou l'on se tient sous l'eau ;
    /// devant, une colonne qui monte (sur du sable des ames) et une qui tire au fond (sur de la roche ardente),
    /// entre elles des umi-hotaru qui luisent, une a quatre ; au bord, des umi-hotaru a sec, eteintes.
    pub(crate) fn demo_bulles(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let coral = shared::sango::block(shared::sango::Form::Block, 0, false);
        for z in -6..=16 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                let rim = x.abs() == 10 || z == -6 || z == 16;
                self.world.set([p[0], p[1] - 1, p[2]], blocks::SAND, 0);
                self.world.set(p, if rim { blocks::SAND } else { coral }, 0);
                for dy in 0..12 {
                    let b = if rim && dy < 5 { blocks::SAND } else if dy < 4 { WATER } else { AIR };
                    self.world.set([p[0], o[1] + dy, p[2]], b, 0);
                }
            }
        }
        // Les deux colonnes : leur pied, puis l'eau qui bouillonne au-dessus.
        for (x, foot, meta) in [(-3, blocks::SOUL_SAND, awa::UP), (3, ARDENT, awa::DOWN)] {
            self.world.set([o[0] + x, o[1] - 1, o[2] + 6], foot, 0);
            for dy in 0..4 {
                self.world.set([o[0] + x, o[1] + dy, o[2] + 6], WATER, meta);
            }
        }
        // Les umi-hotaru, de une a quatre, sur le corail.
        for (k, x) in [-1, 0, 1, 2].into_iter().enumerate() {
            let (b, m) = umihotaru::place(k as u8 + 1, true);
            self.world.set([o[0] + x - 1, o[1], o[2] + 4 + (k as i32 & 1)], b, m);
        }
        // A sec, sur le bord : des umi-hotaru eteintes.
        self.world.set([o[0] - 2, o[1] + 5, o[2] + 16], UMIHOTARU, 3);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15e : la colonne monte sur le sable des ames, descend sur la roche ardente, s'eteint sans son pied ; les
    /// umi-hotaru se posent dans l'eau, s'empilent, se cassent en laissant l'eau ; la poudre d'os sur le corail ;
    /// la roche ardente brule qui marche dessus, pas qui se baisse.
    #[test]
    fn the_bubbles_climb_and_the_umihotaru_glow() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for y in 195..=205 {
                    srv.world.set([x, y, z], blocks::STONE, 0);
                }
            }
        }
        // Un puits d'eau de cinq, sur du sable des ames.
        for y in 196..=200 {
            srv.world.set([4, y, 4], WATER, 0);
        }
        srv.run_updates(3);
        srv.world.set([4, 195, 4], blocks::SOUL_SAND, 0);
        srv.run_updates(10);
        assert!((196..=200).all(|y| srv.world.get([4, y, 4]) == Some((WATER, awa::UP))), "la colonne monte");
        // De la roche ardente a la place : elle tire au fond.
        srv.world.set([4, 195, 4], ARDENT, 0);
        srv.run_updates(10);
        assert!((196..=200).all(|y| srv.world.get([4, y, 4]) == Some((WATER, awa::DOWN))), "la colonne descend");
        // Sans son pied, elle s'eteint.
        srv.world.set([4, 195, 4], blocks::STONE, 0);
        srv.run_updates(10);
        assert!((196..=200).all(|y| srv.world.get([4, y, 4]) == Some((WATER, 0))), "la colonne s'eteint");

        // Un joueur pose des umi-hotaru dans l'eau, puis une de plus dessus.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [6.5, 201.0, 4.5]);
        cl.ready = true;
        cl.inv[cl.sel] = Some(Stack::new(UMIHOTARU as items::Id, 3));
        srv.clients.insert(1, cl);
        assert!(srv.place(1, [4, 195, 4], [4, 196, 4]));
        assert_eq!(srv.world.get([4, 196, 4]), Some(umihotaru::place(1, true)));
        assert!(srv.place(1, [4, 196, 4], [4, 197, 4]));
        assert_eq!(srv.world.get([4, 196, 4]), Some(umihotaru::place(2, true)));
        assert_eq!(shared::blocks::emit(WATER, srv.world.get([4, 196, 4]).unwrap().1), 9);
        // Cassees, elles laissent l'eau et rendent leur nombre.
        srv.break_block([4, 196, 4], true);
        assert_eq!(srv.world.get([4, 196, 4]), Some((WATER, 0)));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == UMIHOTARU as items::Id).map(|d| d.stack.n as u32).sum::<u32>(), 2);

        // La poudre d'os sur des umi-hotaru posees sur du corail, au milieu d'un bassin de corail.
        let coral = shared::sango::block(shared::sango::Form::Block, 2, false);
        for x in 8..=14 {
            for z in 8..=14 {
                srv.world.set([x, 199, z], coral, 0);
                srv.world.set([x, 200, z], WATER, 0);
                srv.world.set([x, 201, z], WATER, 0);
            }
        }
        let c = [11, 200, 11];
        let (b, m) = umihotaru::place(1, true);
        srv.world.set(c, b, m);
        for _ in 0..6 {
            srv.umihotaru_bonemeal(c);
        }
        assert_eq!(srv.world.get(c), Some(umihotaru::place(4, true)));
        let more = (8..=14).flat_map(|x| (8..=14).map(move |z| [x, 200, z])).filter(|q| *q != c && umihotaru::of(srv.world.get(*q).unwrap().0, srv.world.get(*q).unwrap().1).is_some()).count();
        assert!(more > 0, "d'autres naissent autour");

        // La roche ardente brule qui marche dessus, pas qui se baisse.
        srv.world.set([2, 205, 2], ARDENT, 0);
        let (tx, _rx2) = std::sync::mpsc::channel();
        let mut walker = Client::new(tx, [2.5, 206.0, 2.5]);
        walker.ready = true;
        walker.on_ground = true;
        srv.clients.insert(2, walker);
        let hp = srv.clients[&2].hp;
        srv.tick_survival();
        assert!(srv.clients[&2].hp < hp, "elle brule");
        let mut careful = srv.clients.remove(&2).unwrap();
        careful.hp = hp;
        careful.inv_t = 0.0;
        careful.sneaking = true;
        srv.clients.insert(2, careful);
        srv.tick_survival();
        assert_eq!(srv.clients[&2].hp, hp, "qui se baisse ne brule pas");
    }
}
