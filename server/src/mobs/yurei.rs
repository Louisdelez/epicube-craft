//! Le yurei (l'EnderMan de Minecraft 26.3), ce qui lui manquait :
//! - il emporte des blocs (EndermanTakeBlockGoal) : sans rien en main, une fois sur vingt ticks, il essaie une case
//!   tiree a 2 blocs autour de lui et jusqu'a 2 au-dessus de ses pieds ; si elle est de terre, d'herbe, de sable, de
//!   gravier, d'argile, de boue, de mousse, une fleur, un champignon, un cactus, une kabocha, une suika ou un explosif,
//!   et qu'il la voit, il l'arrache (pas sans la regle `mobGriefing`) ;
//! - il le repose (EndermanLeaveBlockGoal) : une fois sur 2 000 ticks, dans une case vide a un bloc autour de lui et
//!   jusqu'a un au-dessus, sur un sol plein (pas la roche-mere), la ou le bloc tient ; mort, il le laisse tomber ;
//! - frappe par une creature ou un joueur, il ne s'eclipse pas ; le feu, l'eau, la pluie le font s'eclipser neuf fois
//!   sur dix ;
//! - sa proie a plus de 16 blocs, il se teleporte vers elle toutes les 30 ticks (EnderMan.teleportTowards : a 16
//!   blocs de lui en direction de sa proie, a 4 blocs pres) ; fixe par elle a moins de 4 blocs, il s'eclipse ;
//! - fixe a 16 blocs ou moins, il ne bouge plus (EndermanFreezeWhenLookedAt) ; fache, il va 1,5 fois plus vite ;
//! - qui porte une kabocha sculptee sur la tete ne le fache pas du regard ;
//! - de jour, au soleil, il ne lache sa proie qu'apres l'avoir gardee 30 secondes.
use super::*;

/// Ce que porte le yurei en plus.
#[derive(Clone, Copy, Default)]
pub(crate) struct Yurei {
    /// Les ticks passes loin de sa proie, avant de se teleporter vers elle.
    pub(crate) tp_time: i32,
    /// Les ticks depuis qu'il a pris sa proie.
    pub(crate) held: i32,
}

/// Fache, son attribut passe de 0,3 a 0,45 : son pas, de (0,45 / 0,3)².
pub(crate) const ANGRY_SPEED: f64 = 2.25;

/// Les blocs qu'il emporte (le tag `enderman_holdable`).
pub(crate) fn holdable(b: B) -> bool {
    matches!(b, GRASS | DIRT | NE_TSUCHI | SAND | GRAVEL | NENDO | DORO | MOSS | FLOWER | SHIITAKE | BENITENGU | CACTUS | KABOCHA | CARVED_KABOCHA | SUIKA | EXPLOSIVE)
}

/// Le bloc `b` tient-il en `p` (BlockState.canSurvive, pour ceux qu'il porte) ?
fn survives(world: &World, b: B, p: [i32; 3]) -> bool {
    let below = world.get([p[0], p[1] - 1, p[2]]).map_or(AIR, |x| x.0);
    match b {
        FLOWER | SHIITAKE | BENITENGU => matches!(below, GRASS | DIRT | NE_TSUCHI | MOSS | FARMLAND),
        CACTUS => matches!(below, SAND | CACTUS) && [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().all(|d| world.get([p[0] + d[0], p[1], p[2] + d[1]]).is_none_or(|(n, nm)| !blocks::solid(n, nm))),
        _ => true,
    }
}

/// Le premier bloc que touche la ligne de `from` a `to` (BlockGetter.clip, a peu pres : par pas de 0,1 bloc).
fn first_hit(world: &World, from: Vec3, to: Vec3) -> Option<[i32; 3]> {
    let d = to - from;
    let n = (d.length() / 0.1).ceil().max(1.0) as i32;
    (0..=n).map(|k| cell(from + d * (k as f64 / n as f64))).find(|q| world.get(*q).is_some_and(|(b, _)| b != AIR))
}


/// Ce regard (oeil, direction) fixe-t-il la tete `head` (EnderMan.isLookingAtMe) ?
pub(crate) fn stares(world: &World, eye: Vec3, look: Vec3, head: Vec3) -> bool {
    let to = head - eye;
    let d = to.length();
    d > 0.0 && look.dot(to / d) > 1.0 - 0.025 / d && shared::path::sees(world, eye, head)
}

/// Le joueur porte-t-il une kabocha sculptee sur la tete (EnderMan.isLookingAtMe) ?
pub(crate) fn masked(c: &crate::Client) -> bool {
    c.armor[items::HEAD as usize].is_some_and(|st| st.id == CARVED_KABOCHA as shared::items::Id)
}

impl crate::tour::Tour<'_> {
    /// Le yurei emporte ou repose un bloc.
    pub(super) fn yurei_blocks(&mut self, m: &mut Mob) {
        if m.kind != mk::SHADE || m.hp <= 0.0 || !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        let base = cell(m.pos);
        match m.hand {
            None => {
                if self.rng.range(0, 20) != 0 {
                    return;
                }
                let p = [
                    (m.pos.x - 2.0 + self.rng.d() * 4.0).floor() as i32,
                    (m.pos.y + self.rng.d() * 3.0).floor() as i32,
                    (m.pos.z - 2.0 + self.rng.d() * 4.0).floor() as i32,
                ];
                let Some((b, _)) = self.srv.world.get(p) else { return };
                let from = Vec3::new(base[0] as f64 + 0.5, p[1] as f64 + 0.5, base[2] as f64 + 0.5);
                let to = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                if holdable(b) && !self.touche(p) && first_hit(&self.srv.world, from, to) == Some(p) {
                    self.poser(p, AIR, 0);
                    m.hand = Some(Stack::new(b as shared::items::Id, 1));
                }
            }
            Some(st) => {
                if self.rng.range(0, 2000) != 0 {
                    return;
                }
                let p = [
                    (m.pos.x - 1.0 + self.rng.d() * 2.0).floor() as i32,
                    (m.pos.y + self.rng.d() * 2.0).floor() as i32,
                    (m.pos.z - 1.0 + self.rng.d() * 2.0).floor() as i32,
                ];
                let b = st.id as B;
                let free = self.srv.world.get(p).is_some_and(|(x, _)| x == AIR);
                let floor = self.srv.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(x, xm)| x != AIR && x != BEDROCK && blocks::solid(x, xm) && shape(x) == Shape::Cube);
                // Personne d'autre que lui dans la case.
                let inside = |q: Vec3, hw: f64, h: f64| q.x + hw > p[0] as f64 && q.x - hw < p[0] as f64 + 1.0 && q.z + hw > p[2] as f64 && q.z - hw < p[2] as f64 + 1.0 && q.y + h > p[1] as f64 && q.y < p[1] as f64 + 1.0;
                let clear = !self.srv.mobs.iter().any(|o| o.hp > 0.0 && { let (ohw, oh) = o.dims(); inside(o.pos, ohw, oh) })
                    && !self.srv.clients.values().any(|c| c.ready && !c.dead && c.dim == self.srv.dim && inside(Vec3::from(c.pos), 0.3, 1.8));
                if free && floor && clear && !self.touche(p) && survives(&self.srv.world, b, p) {
                    self.poser(p, b, 0);
                    m.hand = None;
                }
            }
        }
    }

    /// Le regard sur le yurei, sa proie loin ou trop pres. Renvoie vrai s'il reste fige (fixe a 16 blocs ou moins).
    pub(super) fn yurei_step(&mut self, m: &mut Mob, prey: Option<(Vec3, bool)>) -> bool {
        if m.kind != mk::SHADE || m.hp <= 0.0 {
            return false;
        }
        let Some((at, staring)) = prey else {
            (m.yurei.tp_time, m.yurei.held) = (0, 0);
            return false;
        };
        m.yurei.held += 1;
        let d2 = at.distance_squared(m.pos);
        if staring {
            m.yurei.tp_time = 0;
            if d2 < 16.0 {
                self.shade_blink(m);
                return false;
            }
            return d2 <= 256.0;
        }
        if d2 > 256.0 {
            m.yurei.tp_time += 1;
            if m.yurei.tp_time >= 30 && self.yurei_towards(m, at) {
                m.yurei.tp_time = 0;
            }
        }
        false
    }

    /// EnderMan.teleportTowards : un point a 16 blocs de lui vers sa proie, a 4 blocs pres (8 en hauteur).
    fn yurei_towards(&mut self, m: &mut Mob, at: Vec3) -> bool {
        let (hw, h) = m.dims();
        let v = (Vec3::new(m.pos.x - at.x, m.pos.y + h * 0.5 - (at.y + 1.62), m.pos.z - at.z)).normalize_or_zero();
        let x = m.pos.x + (self.rng.d() - 0.5) * 8.0 - v.x * 16.0;
        let y = m.pos.y + self.rng.range(0, 16) as f64 - 8.0 - v.y * 16.0;
        let z = m.pos.z + (self.rng.d() - 0.5) * 8.0 - v.z * 16.0;
        // Il descend jusqu'au premier sol, hors de l'eau (EnderMan.teleport, LivingEntity.randomTeleport).
        let (cx, cz) = (x.floor() as i32, z.floor() as i32);
        let mut cy = y.floor() as i32;
        for _ in 0..64 {
            match self.srv.world.get([cx, cy - 1, cz]) {
                Some((b, bm)) if blocks::solid(b, bm) => break,
                Some(_) => cy -= 1,
                None => return false,
            }
        }
        let dest = Vec3::new(cx as f64 + 0.5, cy as f64, cz as f64 + 0.5);
        let dry = (0..3).all(|dy| self.srv.world.get([cx, cy + dy, cz]).is_some_and(|(b, _)| b != WATER && b != LAVA));
        let floor = self.srv.world.get([cx, cy - 1, cz]).is_some_and(|(b, bm)| blocks::solid(b, bm));
        if !dry || !floor || overlaps(&self.srv.world, dest, hw, h) {
            return false;
        }
        (m.pos, m.vel, m.tp_cd, m.seat) = (dest, Vec3::ZERO, 1.0, None);
        m.path.clear();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -40..=40 {
            for dx in -40..=40 {
                for dy in -2..=20 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { DIRT } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// D10n : il emporte la terre et la repose ; un coup ne l'eclipse pas ; loin, il se rapproche de sa proie.
    #[test]
    fn the_yurei_carries_earth_and_closes_in() {
        assert!(holdable(GRASS) && holdable(EXPLOSIVE) && !holdable(STONE));
        let mut srv = Server::new(41, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        srv.time = 0.75;
        // Un talus de terre a hauteur de ses pieds (il ne prend rien sous lui, comme dans Minecraft).
        let bank: Vec<[i32; 3]> = (-1..=1).map(|z| [2, y as i32, z]).collect();
        for p in &bank {
            srv.world.set(*p, DIRT, 0);
        }
        let id = srv.next_drop;
        srv.spawn_mob(mk::SHADE, Vec3::new(0.5, y, 0.5), 0.0, 40.0);
        // Une chance sur vingt par tick de tenter, et la case tiree au hasard dans 60 : une prise attendue en 500 ticks.
        let mut taken = false;
        for _ in 0..5000 {
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
                m.pos = Vec3::new(0.5, y, 0.5);
            }
            srv.tick_mobs();
            if srv.mobs.iter().any(|m| m.id == id && m.hand.is_some_and(|st| st.id == DIRT as shared::items::Id)) {
                taken = true;
                break;
            }
        }
        assert!(taken, "il a pris de la terre");
        let holes = bank.iter().filter(|p| srv.world.get(**p).is_some_and(|(b, _)| b == AIR)).count();
        assert_eq!(holes, 1);
        assert!((-2..=2).all(|x| (-2..=2).all(|z| srv.world.get([x, y as i32 - 1, z]).is_some_and(|(b, _)| b == DIRT))), "rien sous lui");
        // Sans la regle `mobGriefing`, il garde ce qu'il tient et ne prend rien.
        srv.game.set(shared::gamerules::MOB_GRIEFING, "faux").unwrap();
        let mut m = srv.mobs.iter().position(|m| m.id == id).map(|k| srv.mobs.swap_remove(k)).unwrap();
        for _ in 0..5000 {
            srv.en_tour(0, |t| t.yurei_blocks(&mut m));
        }
        assert!(m.hand.is_some());
        srv.game.set(shared::gamerules::MOB_GRIEFING, "vrai").unwrap();
        // Il repose son bloc, une fois sur 2 000 ticks, a cote de lui.
        let mut put = false;
        for _ in 0..40_000 {
            m.pos = Vec3::new(0.5, y, 0.5);
            srv.en_tour(0, |t| t.yurei_blocks(&mut m));
            if m.hand.is_none() {
                put = true;
                break;
            }
        }
        assert!(put, "il a repose la terre");
        // Loin de sa proie (40 blocs), il se teleporte vers elle.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [36.5, y, 0.5]);
        c.ready = true;
        // La kabocha sculptee sur la tete : son regard ne le fache pas.
        assert!(!masked(&c));
        c.armor[items::HEAD as usize] = Some(Stack::new(CARVED_KABOCHA as shared::items::Id, 1));
        assert!(masked(&c) && items::armor_slot_of(CARVED_KABOCHA) == Some(items::HEAD) && items::wear_slot(CARVED_KABOCHA).is_none());
        c.armor[items::HEAD as usize] = None;
        srv.clients.insert(1, c);
        (m.pos, m.target, m.hand) = (Vec3::new(-3.5, y, 0.5), Some(1), None);
        let start = m.pos.distance(Vec3::new(36.5, y, 0.5));
        for _ in 0..40 {
            srv.en_tour(0, |t| t.yurei_step(&mut m, Some((Vec3::new(36.5, y, 0.5), false))));
        }
        assert!(m.pos.distance(Vec3::new(36.5, y, 0.5)) < start - 8.0, "il s'est rapproche : {:?}", m.pos);
        // Fixe a 10 blocs, il se fige ; a 3 blocs, il s'eclipse.
        m.pos = Vec3::new(26.5, y, 0.5);
        assert!(srv.en_tour(0, |t| t.yurei_step(&mut m, Some((Vec3::new(36.5, y, 0.5), true)))));
        m.pos = Vec3::new(33.5, y, 0.5);
        assert!(!srv.en_tour(0, |t| t.yurei_step(&mut m, Some((Vec3::new(36.5, y, 0.5), true)))));
        assert!(m.pos.distance(Vec3::new(33.5, y, 0.5)) > 1.0, "eclipse");
    }
}
