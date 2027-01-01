//! La peche, comme FishingHook de Minecraft 26.3 :
//! - la canne lance un flotteur (0,6 bloc par tick dans le regard, un peu de jeu ; la pesanteur tire de 0,03,
//!   l'air freine de 8 % par tick) ; il flotte sur l'eau, se pose sur un bloc ou s'accroche a une creature ;
//! - sur l'eau, le poisson tarde 100 a 600 ticks (100 de moins par niveau d'Appat), deux fois plus vite une
//!   fois sur quatre sous la pluie, deux fois moins vite une fois sur deux a couvert ; il s'approche 20 a
//!   80 ticks, puis mord 20 a 40 ticks : le flotteur plonge ;
//! - ferrer pendant la touche remonte la prise (elle vole vers le pecheur), 1 a 6 points d'experience, la canne
//!   s'use d'un cran ; une creature accrochee est tiree vers lui (5 crans d'usure), un flotteur pose au sol 2 ;
//! - la ligne casse si le pecheur s'eloigne a plus de 32 blocs ou range sa canne.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum HookState {
    Flying,
    Water,
    Ground,
    /// Accroche a une creature.
    Caught(u32),
}

/// Le flotteur d'un pecheur.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Hook {
    pub pos: Vec3,
    pub vel: Vec3,
    pub state: HookState,
    /// Ticks avant que le poisson s'approche, puis qu'il morde, puis qu'il lache.
    pub wait: i32,
    pub approach: i32,
    pub nibble: i32,
    /// Ce qui a ete envoyé aux joueurs : position, touche.
    sent: (Vec3, bool),
}

/// Les ticks avant que quelque chose approche : en moyenne quarante-deux minutes du monde ; une ligne amorcee les raccourcit.
fn attente(rng: &mut Rng, echelle: f64, lure: i32) -> i32 {
    let part = (rng.range(100, 601) - lure * 100).max(20) as f64 / 350.0;
    ((part * shared::temps::TOUCHE / echelle / DT) as i32).max(20)
}

impl Server {
    /// Clic droit avec la canne : lancer le flotteur, ou ferrer s'il est deja a l'eau.
    pub(crate) fn rod_use(&mut self, id: u32) {
        let has_hook = self.clients.get(&id).is_some_and(|c| c.fishing.is_some());
        if has_hook {
            return self.reel(id);
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let from = c.eye() + dir * 0.3 - Vec3::Y * 0.2;
        let jitter = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * 0.0103365 * 20.0;
        let vel = dir * 12.0 + jitter;
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.fishing = Some(Hook { pos: from, vel, state: HookState::Flying, wait: 0, approach: 0, nibble: 0, sent: (Vec3::ZERO, false) });
        self.sound([from.x.floor() as i32, from.y.floor() as i32, from.z.floor() as i32], shared::proto::sound::BUTTON, 2);
    }

    /// Remonte la ligne : la prise s'il y a une touche, la creature accrochee, et l'usure de la canne.
    fn reel(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(h) = c.fishing.take() else { return };
        let me = Vec3::from(c.pos);
        let rod = c.inv[c.sel].filter(|st| st.id == items::FISHING_ROD).or(c.offhand.filter(|st| st.id == items::FISHING_ROD)).map_or(shared::ench::Ench::NONE, |st| st.ench);
        // La Chance ajoute, la Malchance retire (l'attribut luck).
        let lvl = |k| c.effects.amp(k).map_or(0, |a| a as i32 + 1);
        let luck = lvl(shared::effects::LUCK) - lvl(shared::effects::UNLUCK) + rod.level(shared::ench::LUCK_OF_THE_SEA) as i32 + c.attrs.value(shared::zokusei::LUCK, 0.0).round() as i32;
        self.broadcast(ServerMsg::Hook { id, pos: None, bite: false }, None);
        let wear = match h.state {
            HookState::Water if h.nibble > 0 => {
                let mut catch = crate::farm::fishing_loot(&mut self.rng, luck);
                // Les rivieres et les lacs d'un pays ont leurs poissons.
                let du_pays = self.nation_ici().map_or(&[][..], |n| n.nature.poissons);
                if !du_pays.is_empty() && matches!(catch.id, items::RAW_FISH | items::FUGU | items::NETTAIGYO) && !shared::gen::pays_at(self.world.graine(), h.pos.x.floor() as i32, h.pos.z.floor() as i32).is_ocean() {
                    catch = Stack::new(du_pays[self.rng.range(0, du_pays.len() as i32) as usize], 1);
                }
                self.peser_la_prise(id, &catch);
                // La prise vole vers le pecheur (0,1 de l'ecart par tick, un peu vers le haut).
                let d = me - h.pos;
                let vel = Vec3::new(d.x * 0.1, d.y * 0.1 + d.length().sqrt() * 0.08, d.z * 0.1) * 20.0;
                self.spawn_drop(h.pos, vel, catch, 0.0);
                self.stat(id, shared::kiroku::FISH_CAUGHT, 1);
                self.emaki_event(id, shared::emaki::ev::FISH);
                let xp = self.rng.range(1, 7) as u32;
                self.spawn_xp(me + Vec3::Y * 0.5, xp);
                1
            }
            HookState::Caught(mob) => {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                    m.vel += (me - m.pos) * 0.1 * 20.0;
                }
                5
            }
            HookState::Ground => 2,
            _ => 0,
        };
        for _ in 0..wear {
            self.wear_held_rod(id);
        }
    }

    /// Une usure de la canne tenue (dans l'une ou l'autre main).
    fn wear_held_rod(&mut self, id: u32) {
        let in_main = self.clients.get(&id).is_some_and(|c| c.held() == Some(items::FISHING_ROD));
        if in_main {
            self.wear_held(id);
        } else {
            self.with_offhand(id, |srv| srv.wear_held(id));
        }
    }

    /// Les flotteurs, a chaque tick.
    pub(crate) fn tick_hooks(&mut self) {
        let ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.fishing.is_some()).map(|(id, _)| *id).collect();
        // Chaque flotteur vit dans la dimension de son pecheur : apres la boucle des dimensions, le serveur est reste
        // dans la derniere (Takamagahara), et sans cela toute ligne lancee ailleurs etait annulee au tick suivant.
        let back = self.dim;
        for id in ids {
            let Some(dim) = self.clients.get(&id).map(|c| c.dim) else { continue };
            self.enter(dim);
            let Some(c) = self.clients.get(&id) else { continue };
            let rod = c.held() == Some(items::FISHING_ROD) || c.offhand.is_some_and(|s| s.id == items::FISHING_ROD);
            let me = Vec3::from(c.pos);
            let Some(mut h) = c.fishing else { continue };
            if c.dead || !rod || c.dim != self.dim || me.distance(h.pos) > 32.0 {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.fishing = None;
                }
                self.broadcast(ServerMsg::Hook { id, pos: None, bite: false }, None);
                continue;
            }
            let lure = c.inv[c.sel].filter(|st| st.id == items::FISHING_ROD).or(c.offhand).map_or(0, |st| st.ench.level(shared::ench::LURE) as i32);
            match h.state {
                HookState::Flying => {
                    h.vel *= 0.92;
                    h.vel.y -= shared::physics::G * DT;
                    let next = h.pos + h.vel * DT;
                    let cell = [next.x.floor() as i32, next.y.floor() as i32, next.z.floor() as i32];
                    let hit = self.mobs.iter().find(|m| {
                        let (hw, mh) = m.dims();
                        let d = next - m.pos;
                        !mk::vehicle(m.kind) && d.x.abs() < hw + 0.13 && d.z.abs() < hw + 0.13 && d.y > -0.13 && d.y < mh + 0.13
                    });
                    if let Some(m) = hit {
                        h.state = HookState::Caught(m.id);
                    } else {
                        match self.world.get(cell) {
                            Some((WATER, _)) => {
                                h.state = HookState::Water;
                                h.pos = Vec3::new(next.x, cell[1] as f64 + 0.9, next.z);
                                h.vel = Vec3::ZERO;
                                h.wait = attente(&mut self.rng, self.game.echelle(), lure);
                            }
                            Some((b, m)) if blocks::solid(b, m) => {
                                h.state = HookState::Ground;
                                h.vel = Vec3::ZERO;
                            }
                            None => {
                                h.state = HookState::Ground;
                                h.vel = Vec3::ZERO;
                            }
                            _ => h.pos = next,
                        }
                    }
                }
                HookState::Water => {
                    let cell = [h.pos.x.floor() as i32, (h.pos.y - 0.5).floor() as i32, h.pos.z.floor() as i32];
                    if !self.world.get(cell).is_some_and(|(b, _)| b == WATER) {
                        h.state = HookState::Flying;
                    } else if h.nibble > 0 {
                        h.nibble -= 1;
                        if h.nibble == 0 {
                            h.wait = attente(&mut self.rng, self.game.echelle(), lure);
                        }
                    } else if h.approach > 0 {
                        h.approach -= 1;
                        if h.approach == 0 {
                            h.nibble = self.rng.range(20, 41);
                            self.sound(cell, shared::proto::sound::SPLASH, 1);
                        }
                    } else {
                        let above = [cell[0], cell[1] + 1, cell[2]];
                        let mut step = 1;
                        if self.rng.d() < 0.25 && self.precip_at(above) == crate::meteo::Precip::Rain {
                            step += 1;
                        }
                        if self.rng.d() < 0.5 && self.top_solid(above[0], above[2]).is_some_and(|top| top >= above[1]) {
                            step -= 1;
                        }
                        h.wait -= step;
                        if h.wait <= 0 {
                            h.approach = self.rng.range(20, 81);
                        }
                    }
                }
                HookState::Caught(mob) => match self.mobs.iter().find(|m| m.id == mob) {
                    Some(m) => h.pos = m.pos + Vec3::Y * m.dims().1 * 0.8,
                    None => h.state = HookState::Flying,
                },
                HookState::Ground => {}
            }
            let bite = h.state == HookState::Water && h.nibble > 0;
            if h.pos.distance(h.sent.0) > 0.05 || bite != h.sent.1 {
                h.sent = (h.pos, bite);
                self.broadcast(ServerMsg::Hook { id, pos: Some(h.pos.to_array()), bite }, None);
            }
            if let Some(c) = self.clients.get_mut(&id) {
                if c.fishing.is_some() {
                    c.fishing = Some(h);
                }
            }
        }
        self.enter(back);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn hook_floats_bites_and_reels_in() {
        let mut srv = Server::new(7, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        // Un etang devant le pecheur, a ciel ouvert.
        for dz in -12..=12 {
            for dx in -12..=12 {
                let pond = dz >= 3;
                srv.world.set([8 + dx, 300, 8 + dz], if pond { WATER } else { STONE }, 0);
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [8.5, 301.0, 8.5]);
        c.ready = true;
        c.pitch = -0.2;
        c.inv[0] = Some(Stack { dur: items::max_dur(items::FISHING_ROD), ..Stack::new(items::FISHING_ROD, 1) });
        srv.clients.insert(1, c);
        srv.rod_use(1);
        for _ in 0..40 {
            srv.tick_hooks();
        }
        let h = srv.clients[&1].fishing.expect("flotteur");
        assert_eq!(h.state, HookState::Water, "le flotteur est a l'eau : {:?}", h.pos);
        assert!((100..=600).contains(&(h.wait + 40)) || h.wait <= 600);
        // On attend la touche.
        let mut bit = false;
        for _ in 0..800 {
            srv.tick_hooks();
            if srv.clients[&1].fishing.is_some_and(|h| h.nibble > 0) {
                bit = true;
                break;
            }
        }
        assert!(bit, "ca mord");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Hook { id: 1, bite: true, .. })));
        srv.rod_use(1);
        assert!(srv.clients[&1].fishing.is_none());
        assert_eq!(srv.drops.len(), 1, "la prise vole vers le pecheur");
        assert!(srv.drops[0].vel.z < 0.0);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(items::FISHING_ROD) - 1));
        // Ferrer trop tot : rien.
        srv.rod_use(1);
        for _ in 0..40 {
            srv.tick_hooks();
        }
        srv.rod_use(1);
        assert_eq!(srv.drops.len(), 1);
    }

    /// Le tick complet passe par les trois dimensions : un flotteur lance dans le monde normal reste a l'eau.
    #[test]
    fn hook_survives_a_full_tick_in_the_overworld() {
        let mut srv = Server::new(7, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 300, 8 + dz], if dz >= 3 { WATER } else { STONE }, 0);
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        let (tx, _rx) = mpsc::channel();
        let mut c = Client::new(tx, [8.5, 301.0, 8.5]);
        c.ready = true;
        c.pitch = -0.2;
        c.inv[0] = Some(Stack { dur: items::max_dur(items::FISHING_ROD), ..Stack::new(items::FISHING_ROD, 1) });
        srv.clients.insert(1, c);
        srv.rod_use(1);
        for _ in 0..40 {
            srv.tick();
        }
        let h = srv.clients[&1].fishing.expect("le flotteur n'est pas annule par le tick des autres dimensions");
        assert_eq!(h.state, HookState::Water);
    }
}
