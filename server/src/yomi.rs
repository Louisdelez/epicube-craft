//! Ce qui vit sur les blocs de Yomi (E8a, voir `shared::yomi`) : les mousses qui redeviennent roche sous un bloc qui
//! cache la lumiere ; l'engrais sur les champignons (le champignon geant, quatre fois sur dix), sur les mousses (leur
//! vegetation) et sur la roche voisine d'une mousse (elle en prend la couleur) ; les lianes qui poussent, leur bout
//! et leur corps.
use super::*;
use shared::blocks::*;
use shared::yomi::{self as y};

impl Server {
    /// Lit ou pose un bloc pour les fonctions de `shared::yomi` (les places non chargees se lisent pleines).
    fn yomi_world(&mut self) -> (impl FnMut([i32; 3], Option<(B, u8)>) -> B + '_, &mut shared::util::Rng) {
        let world = &mut self.world;
        let f = move |p: [i32; 3], set: Option<(B, u8)>| match set {
            Some((b, m)) => {
                if world.get(p).is_some() {
                    world.set(p, b, m);
                }
                b
            }
            None => world.get(p).map_or(BEDROCK, |x| x.0),
        };
        (f, &mut self.rng)
    }

    /// La mousse de Yomi au tick aleatoire (NyliumBlock.randomTick) : sous un bloc qui arrete la lumiere, elle
    /// redevient roche de Yomi.
    pub(crate) fn tick_nylium(&mut self, p: [i32; 3]) {
        if self.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(a, _)| opacity(a) >= 15) {
            self.world.set(p, ABYSS_ROCK, 0);
        }
    }

    /// Le bout d'une liane de Yomi au tick aleatoire (GrowingPlantHeadBlock.randomTick) : avant 25, une fois sur
    /// dix, il pousse d'une case dans l'air devant lui, un age de plus ; derriere, il devient corps.
    pub(crate) fn tick_yomi_vine(&mut self, p: [i32; 3], b: B, m: u8) {
        if m >= y::VINE_MAX_AGE || !self.arrive(shared::temps::conte(shared::temps::COUP / y::VINE_GROW)) {
            return;
        }
        let next = [p[0], p[1] + y::vine_dir(b), p[2]];
        if next[1] >= 0 && next[1] < H as i32 && self.world.get(next).is_some_and(|x| x.0 == AIR) {
            self.world.set(next, b, m + 1);
            self.world.set(p, y::vine_body(b), 0);
        }
    }

    /// Une liane de Yomi dont un voisin change : sans appui, elle casse ; son bout devient corps quand elle pousse
    /// devant, et le corps redevient bout, d'un age au hasard, quand plus rien ne le prolonge (GrowingPlantBlock).
    pub(crate) fn yomi_vine_react(&mut self, p: [i32; 3], b: B) {
        let d = y::vine_dir(b);
        let back = [p[0], p[1] - d, p[2]];
        if self.world.get(back).is_some_and(|(u, um)| !y::vine_holds(b, u, um)) {
            self.break_block(p, true);
            return;
        }
        if let Some((ahead, _)) = self.world.get([p[0], p[1] + d, p[2]]) {
            let want = y::vine_shape(b, ahead);
            if want != b {
                let age = if want == y::vine_head(b) { self.rng.range(0, y::VINE_MAX_AGE as i32) as u8 } else { 0 };
                self.world.set(p, want, age);
            }
        }
    }

    /// L'engrais sur un bloc de Yomi ; None si ce n'en est pas un, sinon s'il a pris.
    pub(crate) fn yomi_fertilize(&mut self, p: [i32; 3], b: B, m: u8) -> Option<bool> {
        Some(match b {
            // Le champignon sur sa mousse : geant quatre fois sur dix (FungusBlock).
            y::KURENAI_TAKE | y::ASAGI_TAKE => {
                if !self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|x| x.0 == y::fungus_nylium(b)) {
                    return Some(false);
                }
                if self.rng.f() < 0.4 {
                    let (mut w, rng) = self.yomi_world();
                    y::huge_fungus(&mut w, rng, p, b, true, H as i32);
                }
                true
            }
            // La mousse sous l'air se couvre de sa vegetation ; l'asagi, de pousses aussi, et de nejire-zuru une fois
            // sur huit (NyliumBlock.performBonemeal).
            _ if y::is_nylium(b) => {
                let above = [p[0], p[1] + 1, p[2]];
                if !self.world.get(above).is_some_and(|x| x.0 == AIR) {
                    return Some(false);
                }
                let warped = b == y::ASAGI_KOKE;
                let twist = warped && self.rng.range(0, 8) == 0;
                let (mut w, rng) = self.yomi_world();
                y::vegetation(&mut w, rng, above, warped, false, 3, 1);
                if warped {
                    y::vegetation(&mut w, rng, above, true, true, 3, 1);
                    if twist {
                        y::twisting(&mut w, rng, above, 3, 1, 2);
                    }
                }
                true
            }
            // La roche de Yomi sous l'air, voisine d'une mousse, en prend la couleur (NetherrackBlock).
            ABYSS_ROCK => {
                if !self.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|x| opacity(x.0) == 0) {
                    return Some(false);
                }
                let mut around = Vec::new();
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        for dz in -1..=1 {
                            if let Some((n, _)) = self.world.get([p[0] + dx, p[1] + dy, p[2] + dz]) {
                                around.push(n);
                            }
                        }
                    }
                }
                let Some(moss) = y::netherrack_bonemeal(&around, &mut self.rng) else { return Some(false) };
                self.world.set(p, moss, 0);
                true
            }
            // La liane s'allonge de plusieurs blocs d'un coup, un age de plus chacun (GrowingPlantHeadBlock).
            _ if y::is_vine(b) => {
                let d = y::vine_dir(b);
                let mut head = p;
                while self.world.get(head).is_some_and(|x| y::is_vine(x.0) && y::vine_head(x.0) == y::vine_head(b)) {
                    head[1] += d;
                }
                head[1] -= d;
                let Some((hb, hm)) = self.world.get(head) else { return Some(false) };
                let first = [head[0], head[1] + d, head[2]];
                if hb != y::vine_head(b) || !self.world.get(first).is_some_and(|x| x.0 == AIR) {
                    return Some(false);
                }
                let mut age = hm.max(m);
                let n = y::vine_bonemeal(&mut self.rng);
                let mut tip = head;
                for _ in 0..n {
                    let next = [tip[0], tip[1] + d, tip[2]];
                    if next[1] < 0 || next[1] >= H as i32 || !self.world.get(next).is_some_and(|x| x.0 == AIR) {
                        break;
                    }
                    age = (age + 1).min(y::VINE_MAX_AGE);
                    self.world.set(tip, y::vine_body(b), 0);
                    self.world.set(next, y::vine_head(b), age);
                    tip = next;
                }
                true
            }
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        let c = [8, 301, 8];
        for x in -6..=6 {
            for z in -6..=6 {
                for y in 0..30 {
                    srv.world.set([c[0] + x, c[1] + y, c[2] + z], AIR, 0);
                }
                srv.world.set([c[0] + x, c[1] - 1, c[2] + z], ABYSS_ROCK, 0);
            }
        }
        (srv, c)
    }

    /// E8a : l'engrais fait le champignon geant sur sa mousse ; la mousse se couvre ; la roche prend la mousse ; la
    /// mousse couverte redevient roche ; les lianes poussent et changent de forme.
    #[test]
    fn yomi_grows_with_bone_meal() {
        let (mut srv, c) = lab();
        let below = [c[0], c[1] - 1, c[2]];
        srv.world.set(below, y::ASAGI_KOKE, 0);
        srv.world.set(c, y::ASAGI_TAKE, 0);
        let mut grown = false;
        for _ in 0..40 {
            assert_eq!(srv.yomi_fertilize(c, y::ASAGI_TAKE, 0), Some(true));
            if srv.world.get(c).map(|x| x.0) != Some(y::ASAGI_TAKE) {
                grown = true;
                break;
            }
        }
        assert!(grown, "le champignon devient geant");
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(shared::woods::log(shared::woods::ASAGI)));
        // Sur la mauvaise mousse, l'engrais ne prend pas.
        let (mut srv, c) = lab();
        srv.world.set([c[0], c[1] - 1, c[2]], CRIMSON_MOSS, 0);
        srv.world.set(c, y::ASAGI_TAKE, 0);
        assert_eq!(srv.yomi_fertilize(c, y::ASAGI_TAKE, 0), Some(false));
        // La mousse pourpre se couvre de racines ; la roche voisine prend la mousse.
        assert_eq!(srv.yomi_fertilize([c[0] + 3, c[1] - 1, c[2]], ABYSS_ROCK, 0), Some(false));
        srv.world.set(c, AIR, 0);
        for x in -3..=3 {
            for z in -3..=3 {
                srv.world.set([c[0] + x, c[1] - 1, c[2] + z], CRIMSON_MOSS, 0);
            }
        }
        assert_eq!(srv.yomi_fertilize([c[0], c[1] - 1, c[2]], CRIMSON_MOSS, 0), Some(true));
        let plants = (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z))).filter(|(x, z)| srv.world.get([c[0] + x, c[1], c[2] + z]).is_some_and(|b| y::is_floor_plant(b.0))).count();
        assert!(plants > 0);
        let side = [c[0] + 4, c[1] - 1, c[2]];
        srv.world.set([side[0], side[1] + 1, side[2]], AIR, 0);
        assert_eq!(srv.yomi_fertilize(side, ABYSS_ROCK, 0), Some(true));
        assert_eq!(srv.world.get(side).map(|x| x.0), Some(CRIMSON_MOSS));
        srv.world.set([side[0], side[1] + 1, side[2]], STONE, 0);
        srv.tick_nylium(side);
        assert_eq!(srv.world.get(side).map(|x| x.0), Some(ABYSS_ROCK));
        // Une shidare sous un bloc de reishi : l'engrais l'allonge, le bout descend, le corps suit.
        let top = [c[0] - 3, c[1] + 10, c[2]];
        srv.world.set(top, y::KOBU, 0);
        let v = [top[0], top[1] - 1, top[2]];
        srv.world.set(v, y::SHIDARE, 0);
        assert_eq!(srv.yomi_fertilize(v, y::SHIDARE, 0), Some(true));
        assert_eq!(srv.world.get(v).map(|x| x.0), Some(y::SHIDARE_PLANT));
        assert_eq!(srv.world.get([v[0], v[1] - 1, v[2]]).map(|x| x.0).filter(|b| y::is_vine(*b)).is_some(), true);
        // Un bout jeune pousse un jour d'un cran vers le bas.
        let w = [c[0] + 4, c[1] + 10, c[2]];
        srv.world.set([w[0], w[1] + 1, w[2]], y::KOBU, 0);
        srv.world.set(w, y::SHIDARE, 0);
        for _ in 0..200 {
            srv.tick_yomi_vine(w, y::SHIDARE, 0);
        }
        assert_eq!(srv.world.get(w).map(|x| x.0), Some(y::SHIDARE_PLANT));
        assert_eq!(srv.world.get([w[0], w[1] - 1, w[2]]), Some((y::SHIDARE, 1)));
    }
}
