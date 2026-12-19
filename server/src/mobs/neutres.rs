//! G11 : les creatures neutres et deux regles de jeu (NeutralMob de Minecraft 26.3) :
//! - `pardon_des_morts` (forgiveDeadPlayers) : un joueur qui meurt est pardonne de toutes les neutres qui lui en
//!   voulaient ; coupee, elles gardent leur rancune et le reprennent en chasse quand il revient a portee ;
//! - `colere_universelle` (universalAnger) : une neutre provoquee s'en prend a tous les joueurs, le plus proche
//!   d'abord, tant que dure sa colere (20 a 39 s sans cible).
//!
//! Et `perles_perdues_a_la_mort` (enderPearlsVanishOnDeath) : les perles qu'un joueur a lancees disparaissent a sa
//! mort ; `entassement_max` (maxEntityCramming, LivingEntity.pushEntities) : un corps que chevauchent au moins autant
//! d'autres corps (les passagers mis a part) prend 6 points une fois sur quatre.
use super::*;

/// La colere contre tous dure de 400 a 780 ticks une fois la cible perdue (PERSISTENT_ANGER_TIME, 20 a 39 s).
pub(crate) const ANGER_ALL: (u32, u32) = (400, 780);

/// Les creatures neutres (NeutralMob) : mitsubachi, okami, higuma, nio, yurei, gaki.
pub(crate) fn neutral(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::BEE | mk::OKAMI | mk::HIGUMA | mk::HIGUMA_STANDING | mk::NIO | mk::SHADE | mk::GAKI)
}

/// La duree de la colere contre tous d'une creature provoquee (au hasard de son numero).
pub(crate) fn anger_all_ticks(id: u32) -> u32 {
    ANGER_ALL.0 + (id.wrapping_mul(2_654_435_761) >> 7) % (ANGER_ALL.1 - ANGER_ALL.0 + 1)
}

impl Server {
    /// Une neutre frappee par un joueur : sous la regle `colere_universelle`, elle en veut a tous (le coup d'un
    /// joueur, `mobs.rs`, fait de meme sans passer par ici).
    #[cfg(test)]
    pub(crate) fn provoked(&self, m: &mut Mob) {
        if neutral(m.kind) && self.game.on(shared::gamerules::UNIVERSAL_ANGER) {
            m.anger_all = anger_all_ticks(m.id);
        }
    }

    /// La mort d'un joueur : les neutres lui pardonnent (ou gardent leur rancune), ses perles disparaissent.
    pub(crate) fn neutrals_see_death(&mut self, pid: u32) {
        let forgive = self.game.on(shared::gamerules::FORGIVE_DEAD_PLAYERS);
        for m in self.mobs.iter_mut().filter(|m| neutral(m.kind)) {
            let held = m.target == Some(pid) || m.grudge == Some(pid) || (m.kind == mk::OKAMI && m.pet.anger_at == Some(pid));
            if !held {
                continue;
            }
            if forgive {
                m.target = None;
                m.grudge = None;
                m.anger_all = 0;
                m.path.clear();
                if m.kind == mk::BEE {
                    m.bee.anger = 0.0;
                }
                if m.kind == mk::OKAMI {
                    m.pet.anger = 0;
                    m.pet.anger_at = None;
                }
                if m.kind == mk::GAKI {
                    m.gaki = gaki::Gaki::default();
                }
            } else if m.target == Some(pid) {
                m.grudge = Some(pid);
            }
        }
        if self.game.on(shared::gamerules::PEARLS_VANISH_ON_DEATH) {
            self.projs.retain(|p| !(p.kind == 8 && p.owner == Some(pid)));
        }
    }

    /// Chaque tick, pour une neutre : la rancune qui reprend un joueur revenu, la colere contre tous qui prend le plus
    /// proche quand la cible manque.
    pub(super) fn neutral_rules(&self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)]) {
        if !neutral(m.kind) || (m.kind == mk::OKAMI && m.pet.owner.is_some()) {
            return;
        }
        let range = m.follow_range();
        let near = |id: u32| players.iter().any(|p| p.0 == id && !p.3 && p.1.distance(m.pos) <= range);
        let present = m.target.is_some_and(near);
        if !present {
            if let Some(g) = m.grudge.filter(|g| near(*g)) {
                m.target = Some(g);
                m.grudge = None;
                if m.kind == mk::BEE {
                    Self::provoke_bee(m, g, (m.id as f64 * 0.618).fract());
                }
                return;
            }
        }
        if m.anger_all == 0 {
            return;
        }
        if present {
            m.anger_all = anger_all_ticks(m.id);
            return;
        }
        m.anger_all -= 1;
        let pos = m.pos;
        let nearest = players.iter().filter(|p| !p.3 && p.1.distance(pos) <= range).min_by(|a, b| a.1.distance(pos).total_cmp(&b.1.distance(pos)));
        if let Some(&(pid, ..)) = nearest {
            m.target = Some(pid);
            if m.kind == mk::BEE && m.bee.anger <= 0.0 && !m.bee.stung {
                Self::provoke_bee(m, pid, (m.id as f64 * 0.618).fract());
            }
            if m.kind == mk::OKAMI {
                m.pet.anger_at = Some(pid);
                m.pet.anger = m.pet.anger.max(anger_all_ticks(m.id) as i32);
            }
        }
    }
}

/// Les degats de l'entassement (cramming).
pub(crate) const CRAMMING: f64 = 6.0;

impl Server {
    /// L'entassement, chaque tick (LivingEntity.pushEntities) : `entassement_max` a 0 l'arrete.
    pub(crate) fn cram(&mut self) {
        let max = self.game.get(shared::gamerules::MAX_ENTITY_CRAMMING);
        if max <= 0 {
            return;
        }
        // Comme dans Minecraft (LivingEntity.pushEntities, dans le tick de l'entite) : seules les creatures qui vivent
        // ce tick (dans la distance de simulation) s'ecrasent ; les autres comptent parmi les corps qui les serrent,
        // s'ils sont assez pres : dans un chunk qui vit, ou juste a cote (un corps ne serre qu'a 2 blocs au plus).
        let sim = self.simulated();
        let around: Option<rustc_hash::FxHashSet<(i32, i32)>> = sim.as_ref().map(|k| k.iter().flat_map(|&(x, z)| (-1..=1).flat_map(move |dz| (-1..=1).map(move |dx| (x + dx, z + dz)))).collect());
        let near_life = |p: Vec3| around.as_ref().is_none_or(|k| k.contains(&((p.x.floor() as i32) >> 4, (p.z.floor() as i32) >> 4)));
        let seated: rustc_hash::FxHashSet<u32> = self.mobs.iter().flat_map(|m| m.ride.seats.iter()).filter_map(|s| if let crate::bateau::Seat::Mob(id) = s { Some(*id) } else { None }).collect();
        // Les boites des corps (creatures vivantes, hors passagers) : (centre au sol, demi-largeur, hauteur).
        let bodies: Vec<(u32, Vec3, f64, f64)> = self.mobs.iter().filter(|m| m.hp > 0.0 && !m.dead && near_life(m.pos) && !seated.contains(&m.id)).map(|m| {
            let (hw, h) = m.dims();
            (m.id, m.pos, hw, h)
        }).collect();
        // n° 120 : les corps ranges par carres de 8 blocs ; un corps regarde, comme avant, ceux dont la case (le bloc
        // sous ses pieds) est a 2 cases au plus de la sienne en x et en z, et s'arrete de compter a `max`.
        const CELL: i32 = 8;
        let foot = |p: Vec3| (p.x.floor() as i32, p.z.floor() as i32);
        let mut grid: rustc_hash::FxHashMap<(i32, i32), Vec<usize>> = Default::default();
        for (i, b) in bodies.iter().enumerate() {
            let (x, z) = foot(b.1);
            grid.entry((x.div_euclid(CELL), z.div_euclid(CELL))).or_default().push(i);
        }
        let touching = |at: Vec3, hw: f64, h: f64, me: Option<u32>| {
            let (cx, cz) = foot(at);
            let (gx0, gx1, gz0, gz1) = ((cx - 2).div_euclid(CELL), (cx + 2).div_euclid(CELL), (cz - 2).div_euclid(CELL), (cz + 2).div_euclid(CELL));
            // Moins de `max` corps dans les carres voisins : la limite ne peut pas etre atteinte.
            let near: usize = (gz0..=gz1).flat_map(|gz| (gx0..=gx1).map(move |gx| (gx, gz))).map(|k| grid.get(&k).map_or(0, |v| v.len())).sum();
            if (near as i32) < max {
                return 0;
            }
            let mut n = 0;
            for gz in gz0..=gz1 {
                for gx in gx0..=gx1 {
                    for &j in grid.get(&(gx, gz)).into_iter().flatten() {
                        let o = &bodies[j];
                        let (ox, oz) = foot(o.1);
                        if Some(o.0) == me || (ox - cx).abs() > 2 || (oz - cz).abs() > 2 {
                            continue;
                        }
                        let apart = (o.1.x - at.x).abs() >= o.2 + hw || (o.1.z - at.z).abs() >= o.2 + hw || o.1.y >= at.y + h || at.y >= o.1.y + o.3;
                        if !apart {
                            n += 1;
                            if n >= max {
                                return n;
                            }
                        }
                    }
                }
            }
            n
        };
        let mut hurt = Vec::new();
        for b in bodies.iter().filter(|b| Self::lives_in(&sim, b.1)) {
            if touching(b.1, b.2, b.3, Some(b.0)) >= max && self.rng.range(0, 4) == 0 {
                hurt.push(b.0);
            }
        }
        let crushed: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && c.riding.is_none() && !shared::rules::invulnerable(c.mode)).filter(|(_, c)| touching(Vec3::from(c.pos), 0.3, 1.8, None) >= max).map(|(id, _)| *id).collect();
        for id in hurt {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.hurt_cd <= 0.0) {
                m.hp -= CRAMMING;
                m.hurt_cd = 0.5;
                self.broadcast(ServerMsg::MobHurt { id }, None);
            }
        }
        for id in crushed {
            if self.rng.range(0, 4) == 0 {
                self.hurt(id, CRAMMING, crate::blessure::Dmg::Cramming, Vec3::ZERO, false, shared::proto::blow::PLAIN);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn player(srv: &mut Server, at: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
    }

    fn bee_after(srv: &mut Server, y: f64) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::BEE, Vec3::new(2.5, y + 1.0, 0.5), 0.0, mk::max_hp(mk::BEE));
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        Server::provoke_bee(m, 1, 0.5);
        id
    }

    #[test]
    fn the_dead_are_forgiven_or_not() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        player(&mut srv, [0.5, y, 0.5]);
        let id = bee_after(&mut srv, y);
        // Pardonne (par defaut) : la mort efface la colere.
        srv.neutrals_see_death(1);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.target, m.grudge, m.bee.anger), (None, None, 0.0));
        // Sans pardon : la rancune reste, et reprend le joueur revenu a portee.
        srv.game.set(shared::gamerules::FORGIVE_DEAD_PLAYERS, "false").unwrap();
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        Server::provoke_bee(m, 1, 0.5);
        srv.neutrals_see_death(1);
        let i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut m = srv.mobs.remove(i);
        assert_eq!(m.grudge, Some(1));
        m.target = None;
        srv.neutral_rules(&mut m, &[(1, Vec3::new(0.5, y, 0.5), None, false)]);
        assert_eq!((m.target, m.grudge), (Some(1), None));
        assert!(m.bee.anger > 0.0);
    }

    #[test]
    fn universal_anger_takes_the_nearest_player() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        player(&mut srv, [0.5, y, 0.5]);
        let id = bee_after(&mut srv, y);
        let i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut m = srv.mobs.remove(i);
        // Sans la regle : rien.
        srv.provoked(&mut m);
        assert_eq!(m.anger_all, 0);
        srv.game.set(shared::gamerules::UNIVERSAL_ANGER, "true").unwrap();
        srv.provoked(&mut m);
        assert!((ANGER_ALL.0..=ANGER_ALL.1).contains(&m.anger_all));
        // Le joueur 1 parti : le joueur 2, a portee, devient la cible.
        m.target = None;
        srv.neutral_rules(&mut m, &[(2, Vec3::new(6.5, y, 0.5), None, false), (3, Vec3::new(40.5, y, 0.5), None, false)]);
        assert_eq!(m.target, Some(2));
        // Les perles d'un mort disparaissent.
        assert!(srv.game.on(shared::gamerules::PEARLS_VANISH_ON_DEATH));
    }

    #[test]
    fn crammed_bodies_are_hurt() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        // Soixante tanuki sur la meme case : chacun en chevauche bien plus de vingt-quatre, meme quand certains meurent.
        for _ in 0..60 {
            srv.spawn_mob(mk::SHEEP, Vec3::new(0.5, y, 0.5), 0.0, mk::max_hp(mk::SHEEP));
        }
        for _ in 0..12 {
            srv.cram();
            srv.mobs.iter_mut().for_each(|m| m.hurt_cd = 0.0);
        }
        // Une fois sur quatre par tick : en douze ticks, presque tous sont touches.
        let hurt = srv.mobs.iter().filter(|m| m.hp < mk::max_hp(mk::SHEEP)).count();
        assert!(hurt >= 45, "{hurt} blesses sur 60");
        // A 0, la regle l'arrete ; a 100, ces voisins ne suffisent pas.
        let hp: Vec<f64> = srv.mobs.iter().map(|m| m.hp).collect();
        for v in ["0", "100"] {
            srv.game.set(shared::gamerules::MAX_ENTITY_CRAMMING, v).unwrap();
            for _ in 0..40 {
                srv.cram();
            }
            assert_eq!(srv.mobs.iter().map(|m| m.hp).collect::<Vec<_>>(), hp);
        }
    }
}
