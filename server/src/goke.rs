//! L'etalement de la sasayaki-goke cote serveur (D15h ; les regles dans `shared::goke`) : une haha-goke recueille
//! l'experience des morts proches et la lance en charges qui courent sur la mousse (SculkCatalystBlockEntity,
//! SculkSpreader.ChargeCursor, SculkBlock, SculkVeinBlock).
use super::*;
use shared::goke::{self, Cursor, SUJI};
use shared::hotaru::{self, bit};
use shared::sasayaki::{GOKE, HAHA, MIMI, SAKEBI};
use shared::signal::{add, neg, DIRS6};

impl Server {
    /// Une mort de `xp` points en `at` : la haha-goke la plus proche, a huit blocs au plus, la recueille (elle
    /// eclot, l'experience ne tombe pas). Vrai si une haha-goke l'a prise.
    pub(crate) fn goke_bloom(&mut self, at: Vec3, xp: u32) -> bool {
        if xp == 0 {
            return false;
        }
        let here = [at.x.floor() as i32, (at.y + 0.5).floor() as i32, at.z.floor() as i32];
        let r = goke::RANGE as i32;
        let mut best: Option<([i32; 3], f64)> = None;
        for dx in -r..=r {
            for dy in -r..=r {
                for dz in -r..=r {
                    let q = [here[0] + dx, here[1] + dy, here[2] + dz];
                    if self.world.get(q).map(|x| x.0) != Some(HAHA) {
                        continue;
                    }
                    let c = [q[0] as f64 + 0.5, q[1] as f64 + 0.5, q[2] as f64 + 0.5];
                    let d = ((c[0] - at.x as f64).powi(2) + (c[1] - at.y as f64).powi(2) + (c[2] - at.z as f64).powi(2)).sqrt();
                    if d <= goke::RANGE && best.is_none_or(|b| d < b.1) {
                        best = Some((q, d));
                    }
                }
            }
        }
        let Some((cat, _)) = best else { return false };
        let list = self.goke.entry((self.dim, cat)).or_default();
        for c in goke::charges(here, xp) {
            if list.len() < goke::MAX_CURSORS {
                list.push(c);
            }
        }
        self.sound(cat, shared::proto::sound::GOKE, 1);
        true
    }

    /// Un tic des charges en route dans ce monde : chacune fait un pas ; celles d'une haha-goke disparue
    /// s'eteignent ; celles qui se retrouvent dans la meme case s'additionnent (SculkSpreader.updateCursors).
    pub(crate) fn tick_goke(&mut self) {
        if self.goke.is_empty() {
            return;
        }
        let keys: Vec<(shared::terre::Terre, [i32; 3])> = self.goke.keys().copied().filter(|k| k.0 == self.dim).collect();
        for key in keys {
            if self.world.get(key.1).map(|x| x.0) != Some(HAHA) {
                self.goke.remove(&key);
                continue;
            }
            let mut list = self.goke.remove(&key).unwrap_or_default();
            for c in list.iter_mut() {
                self.goke_step(c, key.1);
            }
            let mut merged: Vec<Cursor> = Vec::new();
            for c in list.into_iter().filter(|c| c.charge > 0 && self.world.get(c.pos).is_some()) {
                match merged.iter_mut().find(|m| m.pos == c.pos) {
                    Some(m) => m.charge = (m.charge + c.charge).min(goke::MAX_CHARGE),
                    None => merged.push(c),
                }
            }
            if !merged.is_empty() {
                self.goke.insert(key, merged);
            }
        }
    }

    /// Un pas d'une charge (ChargeCursor.update) : sur la mousse, des veines alentour ; sur une veine, la pierre
    /// qu'elle touche devient mousse ; ailleurs, des veines sur les faces pleines. Puis la charge s'use, et saute
    /// vers une case de mousse ou de veines voisine.
    fn goke_step(&mut self, c: &mut Cursor, cat: [i32; 3]) {
        if c.delay > 0 {
            c.delay -= 1;
            return;
        }
        let Some((b, _)) = self.world.get(c.pos) else {
            c.charge = 0;
            return;
        };
        let spread = match b {
            GOKE => self.goke_veins_around(c.pos),
            SUJI => false,
            _ => self.goke_veins_in(c.pos),
        };
        if spread {
            self.sound(c.pos, shared::proto::sound::GOKE, 0);
        }
        let b = self.world.get(c.pos).map_or(AIR, |x| x.0);
        c.charge = match b {
            GOKE => self.goke_use_on_moss(c, cat),
            SUJI => {
                if self.goke_convert(c.pos) {
                    c.charge - 1
                } else if self.rng.range(0, goke::DECAY_RATE) == 0 {
                    c.charge / 2
                } else {
                    c.charge
                }
            }
            _ if c.decay > 0 => c.charge,
            _ => 0,
        };
        if c.charge <= 0 {
            self.goke_discharged(c.pos);
            return;
        }
        if let Some(next) = self.goke_next(c.pos) {
            self.goke_discharged(c.pos);
            c.pos = next;
        }
        c.decay = if goke::carries(b) { 1 } else { c.decay.saturating_sub(1) };
        c.delay = 1;
    }

    /// La charge sur la mousse (SculkBlock.attemptUseCharge) : une fois sur dix, loin de la haha-goke, une pousse
    /// (un mimi-goke, ou un sakebi-goke une fois sur onze) au prix de dix ; sinon elle s'use un peu.
    fn goke_use_on_moss(&mut self, c: &Cursor, cat: [i32; 3]) -> i32 {
        let i = c.charge;
        if i == 0 || self.rng.range(0, goke::DECAY_RATE) != 0 {
            return i;
        }
        let d = (((c.pos[0] - cat[0]).pow(2) + (c.pos[1] - cat[1]).pow(2) + (c.pos[2] - cat[2]).pow(2)) as f64).sqrt();
        let close = d < goke::NO_GROWTH;
        if !close && self.goke_can_grow(c.pos) {
            if self.rng.range(0, goke::GROWTH_COST) < i {
                let up = add(c.pos, [0, 1, 0]);
                let g = if self.rng.range(0, goke::SHRIEKER_ODDS) == 0 { SAKEBI } else { MIMI };
                self.world.set(up, g, 0);
                self.sound(up, shared::proto::sound::GOKE, 2);
            }
            return (i - goke::GROWTH_COST).max(0);
        }
        if self.rng.range(0, goke::EXTRA_DECAY) != 0 {
            i
        } else {
            i - if close { 1 } else { goke::penalty(d, i) }
        }
    }

    /// Une pousse peut-elle naitre sur la mousse en `p` (SculkBlock.canPlaceGrowth) : de l'air ou de l'eau
    /// dessus, et pas plus de deux mimi-goke ou sakebi-goke alentour.
    fn goke_can_grow(&self, p: [i32; 3]) -> bool {
        let up = self.world.get(add(p, [0, 1, 0]));
        if !up.is_some_and(|(b, m)| b == AIR || (b == WATER && m == 0)) {
            return false;
        }
        let mut n = 0;
        for dx in -4..=4 {
            for dy in 0..=2 {
                for dz in -4..=4 {
                    if self.world.get([p[0] + dx, p[1] + dy, p[2] + dz]).is_some_and(|(b, _)| shared::sasayaki::is_sensor(b) || b == SAKEBI) {
                        n += 1;
                    }
                }
            }
        }
        n <= 2
    }

    /// Ajoute la face `f` a la case `q` si elle peut y tenir : de l'air, de l'eau calme ou une veine sans cette face.
    fn goke_vein(&mut self, q: [i32; 3], f: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get(q) else { return false };
        let base = match b {
            AIR => 0,
            WATER if m == 0 => 0,
            SUJI if m & bit(f) == 0 => m & hotaru::ALL,
            _ => return false,
        };
        let get = |p: [i32; 3]| self.world.get(p).unwrap_or((AIR, 0));
        if !goke::vein_face(get, q, f) || !hotaru::attach(&get, q, f) {
            return false;
        }
        self.world.set(q, SUJI, base | bit(f));
        true
    }

    /// Des veines sur les faces pleines de la case `p` elle-meme (le pas d'une charge hors de la mousse).
    fn goke_veins_in(&mut self, p: [i32; 3]) -> bool {
        let mut any = false;
        for d in DIRS6 {
            any |= self.goke_vein(p, d);
        }
        any
    }

    /// Des veines autour d'une case de mousse (MultifaceSpreader.spreadAll) : sur chaque face a l'air, elles
    /// gagnent la pierre voisine du meme plan, ou la paroi qui borde cette face.
    fn goke_veins_around(&mut self, p: [i32; 3]) -> bool {
        let mut any = false;
        for d in DIRS6 {
            if self.world.get(add(p, d)).is_none_or(|(b, _)| blocks::opaque(b)) {
                continue;
            }
            for e in DIRS6 {
                if (0..3).any(|a| d[a] != 0 && e[a] != 0) {
                    continue;
                }
                // Sur le meme plan (la pierre voisine), sinon autour du coin (la paroi qui borde la case a l'air).
                any |= self.goke_vein(add(add(p, d), e), neg(d)) || self.goke_vein(add(p, d), e);
            }
        }
        any
    }

    /// Une veine change en mousse la premiere pierre qu'elle touche (SculkVeinBlock.attemptPlaceSculk) ; la mousse
    /// nouvelle s'entoure de veines et les veines qui la touchent la quittent.
    fn goke_convert(&mut self, p: [i32; 3]) -> bool {
        let Some((SUJI, m)) = self.world.get(p) else { return false };
        for d in DIRS6 {
            if m & bit(d) == 0 {
                continue;
            }
            let q = add(p, d);
            if !self.world.get(q).is_some_and(|(b, _)| goke::replaceable(b)) {
                continue;
            }
            self.world.set(q, GOKE, 0);
            self.sound(q, shared::proto::sound::GOKE, 0);
            self.goke_veins_around(q);
            for e in DIRS6 {
                let n = add(q, e);
                if let Some((SUJI, nm)) = self.world.get(n) {
                    let left = nm & hotaru::ALL & !bit(neg(e));
                    self.world.set(n, if left == 0 { AIR } else { SUJI }, left);
                }
            }
            return true;
        }
        false
    }

    /// Une charge quitte une veine (SculkVeinBlock.onDischarged) : les faces posees sur la mousse s'en vont.
    fn goke_discharged(&mut self, p: [i32; 3]) {
        let Some((SUJI, m)) = self.world.get(p) else { return };
        let mut left = m & hotaru::ALL;
        for d in DIRS6 {
            if left & bit(d) != 0 && self.world.get(add(p, d)).map(|x| x.0) == Some(GOKE) {
                left &= !bit(d);
            }
        }
        if left != m & hotaru::ALL {
            self.world.set(p, if left == 0 { AIR } else { SUJI }, left);
        }
    }

    /// Ou saute la charge (ChargeCursor.getValidMovementPos) : une des dix-huit voisines, au hasard, de mousse ou
    /// de veines, sans pierre en travers ; de preference une veine qui touche une pierre a gagner.
    fn goke_next(&mut self, p: [i32; 3]) -> Option<[i32; 3]> {
        let mut moves = goke::moves();
        for i in (1..moves.len()).rev() {
            let j = self.rng.range(0, i as i32 + 1) as usize;
            moves.swap(i, j);
        }
        let mut target = None;
        for v in moves {
            let q = add(p, v);
            let Some((b, m)) = self.world.get(q) else { continue };
            if !goke::carries(b) || !self.goke_unobstructed(p, v) {
                continue;
            }
            target = Some(q);
            if b == SUJI && DIRS6.iter().any(|d| m & bit(*d) != 0 && self.world.get(add(q, *d)).is_some_and(|(x, _)| goke::replaceable(x))) {
                break;
            }
        }
        target
    }

    /// Un pas en biais passe-t-il : une des deux cases du coin n'a pas de face pleine qui barre
    /// (ChargeCursor.isMovementUnobstructed).
    fn goke_unobstructed(&self, p: [i32; 3], v: [i32; 3]) -> bool {
        if v[0].abs() + v[1].abs() + v[2].abs() == 1 {
            return true;
        }
        (0..3).filter(|a| v[*a] != 0).any(|a| {
            let mut s = [0; 3];
            s[a] = v[a];
            !self.world.get(add(p, s)).is_none_or(|(b, _)| blocks::opaque(b))
        })
    }

    /// EPICUBE_DEMO=goke : une salle de pierre, une haha-goke au milieu et de la mousse autour ; des charges y
    /// courent deja (l'experience de quelques morts), qui ont couvert le sol de mousse, de veines et de pousses.
    pub(crate) fn demo_goke(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -4..=18 {
            for x in -12..=12 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                for dy in -3..0 {
                    self.world.set([p[0], o[1] + dy, p[2]], blocks::STONE, 0);
                }
                for dy in 0..10 {
                    let wall = z == 18 || x.abs() == 12;
                    self.world.set([p[0], o[1] + dy, p[2]], if wall && dy < 4 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        let cat = [o[0], o[1] - 1, o[2] + 9];
        self.world.set(cat, HAHA, 0);
        for dx in -1..=1 {
            for dz in -1..=1 {
                self.world.set([cat[0] + dx, cat[1], cat[2] + dz], if dx == 0 && dz == 0 { HAHA } else { GOKE }, 0);
            }
        }
        // Des morts tout autour, a quelques pas : chacune lance ses charges.
        for (k, (dx, dz)) in [(3, 0), (-3, 2), (0, -3), (2, 4), (-4, -2), (5, -1)].into_iter().enumerate() {
            self.goke_bloom(Vec3::new((cat[0] + dx) as f64 + 0.5, cat[1] as f64 + 1.0, (cat[2] + dz) as f64 + 0.5), 300);
            for _ in 0..300 + 100 * k {
                self.tick_goke();
            }
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15h : une mort pres d'une haha-goke ne donne pas d'experience ; ses charges changent le sol de pierre en
    /// mousse, posent des veines et font pousser des mimi-goke loin d'elle ; sans haha-goke, l'experience tombe.
    #[test]
    fn the_goke_spreads_from_a_death() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        srv.world.ensure((-1, 0));
        srv.world.ensure((0, -1));
        srv.world.ensure((-1, -1));
        for x in -16..16 {
            for z in -16..16 {
                for y in 196..=210 {
                    srv.world.set([x, y, z], if y < 200 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        let cat = [0, 199, 0];
        srv.world.set(cat, HAHA, 0);
        // Trop loin : rien.
        assert!(!srv.goke_bloom(Vec3::new(12.5, 200.0, 0.5), 50));
        assert!(srv.goke_bloom(Vec3::new(2.5, 200.0, 0.5), 400));
        assert_eq!(srv.goke.values().map(|l| l.len()).sum::<usize>(), 1);
        for _ in 0..3000 {
            srv.tick_goke();
        }
        let mut moss = 0;
        let mut growths = 0;
        let mut veins = 0;
        for x in -16..16 {
            for z in -16..16 {
                match srv.world.get([x, 199, z]).map(|b| b.0) {
                    Some(GOKE) => moss += 1,
                    _ => {}
                }
                match srv.world.get([x, 200, z]).map(|b| b.0) {
                    Some(b) if b == MIMI || b == SAKEBI => growths += 1,
                    Some(SUJI) => veins += 1,
                    _ => {}
                }
            }
        }
        assert!(moss >= 20, "mousse : {moss}");
        assert!(veins >= 1, "veines : {veins}");
        assert!(growths >= 1, "pousses : {growths}");
        assert!((-3..=3).all(|x| (-3..=3).all(|z| srv.world.get([x, 200, z]).is_none_or(|b| b.0 != MIMI && b.0 != SAKEBI))), "rien ne pousse pres de la haha-goke");
        // Les sakebi-goke nes de la mousse n'appellent pas Kuraoni.
        for x in -16..16 {
            for z in -16..16 {
                if let Some((SAKEBI, m)) = srv.world.get([x, 200, z]) {
                    assert_eq!(m & shared::sasayaki::SUMMON, 0);
                }
            }
        }
        // La haha-goke partie, les charges s'eteignent.
        srv.goke_bloom(Vec3::new(1.5, 200.0, 0.5), 100);
        srv.world.set(cat, blocks::STONE, 0);
        srv.tick_goke();
        assert!(srv.goke.is_empty());
    }
}
