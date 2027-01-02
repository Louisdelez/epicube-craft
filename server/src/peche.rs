//! La peche a la ligne :
//! - la canne lance un flotteur, que la pesanteur et l'air ramenent ; il flotte sur l'eau, se pose sur un bloc ou
//!   s'accroche a une creature ;
//! - sur l'eau, un poisson mord en moyenne au bout de quarante-deux minutes du monde (`temps::TOUCHE`), un peu plus tot
//!   sous la pluie, plus tard a couvert ; il s'approche, puis mord une a deux secondes : le flotteur plonge ;
//! - sur la Terre, ce qui mord vit la : un des poissons que l'on a vus dans cette riviere, ce lac ou cette mer
//!   (`planete::especes`, `planete::faune`), tant que la peche n'a pas vide les lieux (voir `gibier`). Rien ne mord dans une
//!   flaque ni dans un trou qu'on vient de remplir. Une fois sur douze, l'hamecon ne tenait qu'une branche ou une algue ;
//! - ferrer pendant la touche remonte la prise, et la canne s'use d'un cran ; une creature accrochee est tiree vers le
//!   pecheur (5 crans d'usure), un flotteur pose au sol 2. Sur la Terre, une bete lourde casse la ligne ;
//! - la ligne casse aussi si le pecheur s'eloigne a plus de 32 blocs, et se releve s'il range sa canne.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;
use shared::usa::dits::dit;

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
    /// Sur la Terre, le poisson qui vient.
    prise: Option<mk::Espece>,
    /// Ce qui a ete envoyé aux joueurs : position, touche.
    sent: (Vec3, bool),
}

/// Les ticks avant que quelque chose approche : en moyenne quarante-deux minutes du monde ; une ligne amorcee les raccourcit.
fn attente(rng: &mut Rng, echelle: f64, lure: i32) -> i32 {
    let part = (rng.range(100, 601) - lure * 100).max(20) as f64 / 350.0;
    ((part * shared::temps::TOUCHE / echelle / DT) as i32).max(20)
}

/// Une fois sur douze, l'hamecon ne tient pas un poisson.
const ACCROC: f64 = 1.0 / 12.0;
/// Ce qu'une ligne tire sans casser (kg).
const TIENT: f64 = 15.0;

/// Ce qu'un poisson sorti de l'eau donne a manger.
fn chair(e: mk::Espece) -> shared::items::Id {
    if let Some(b) = shared::betes::fiche(e).and_then(|f| f.butin.first()) {
        return b.0;
    }
    match mk::base(e) {
        mk::SAKE => items::RAW_SAKE,
        mk::NETTAIGYO => items::NETTAIGYO,
        mk::FUGU => items::FUGU,
        _ => items::RAW_FISH,
    }
}

impl Server {
    /// Des poissons vivent-ils dans cette eau ? Il leur faut une eau que la nature a faite, pas une flaque ni un trou rempli.
    fn eau_vivante(&self, p: [i32; 3]) -> bool {
        let cases = (0..98).filter(|k| {
            let q = [p[0] + 2 * (k % 7) - 6, p[1] - k / 49, p[2] + 2 * (k / 7 % 7) - 6];
            self.world.get(q).is_some_and(|(b, m)| b == WATER && shared::liquide::naturel(b, m))
        });
        cases.count() >= 10
    }

    /// Le poisson qui vient mordre, sur la vraie Terre : un de ceux qui vivent dans cette eau, s'il en reste.
    fn qui_mord(&mut self, p: [i32; 3]) -> Option<mk::Espece> {
        let e = self.eau_vivante(p).then(|| self.poisson_du_lieu(p[0], p[1], p[2])).flatten()?;
        (self.gibier_nait(e, p[0] as f64, p[2] as f64) && !self.se_cache(e, p)).then_some(e)
    }

    /// Ce que la ligne remonte : ce poisson, et l'eau en a un de moins ; ou une branche, une algue.
    fn prise_vraie(&mut self, id: u32, e: mk::Espece, at: Vec3) -> Stack {
        if self.rng.chance(ACCROC) {
            return Stack::new(if at.y <= 1.5 { KOMBU as shared::items::Id } else { items::STICK }, 1);
        }
        self.info(id, &dit("Au bout de la ligne : {}.", &[&mk::label(e)]));
        self.gibier_tue(id, e, at);
        Stack::new(chair(e), 1)
    }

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
        c.fishing = Some(Hook { pos: from, vel, state: HookState::Flying, wait: 0, approach: 0, nibble: 0, prise: None, sent: (Vec3::ZERO, false) });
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
                let mut catch = match h.prise {
                    Some(e) => self.prise_vraie(id, e, h.pos),
                    None => crate::farm::fishing_loot(&mut self.rng, luck),
                };
                // Les rivieres et les lacs d'un pays ont leurs poissons.
                let du_pays = self.nation_ici().map_or(&[][..], |n| n.nature.poissons);
                if h.prise.is_none() && !du_pays.is_empty() && matches!(catch.id, items::RAW_FISH | items::FUGU | items::NETTAIGYO) && !shared::gen::pays_at(self.world.graine(), h.pos.x.floor() as i32, h.pos.z.floor() as i32).is_ocean() {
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
                let terre = shared::terre::globe(self.dim);
                match self.mobs.iter_mut().find(|m| m.id == mob) {
                    Some(m) if terre && crate::gibier::poids(m.espece()) > TIENT => self.info(id, &dit("La ligne casse : c'est trop lourd.", &[])),
                    Some(m) => m.vel += (me - m.pos) * 0.1 * 20.0,
                    None => {}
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
                                if shared::terre::globe(dim) && !self.eau_vivante(cell) {
                                    self.info(id, &dit("Aucun poisson ne vit dans cette eau.", &[]));
                                }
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
                            if shared::terre::globe(dim) {
                                h.prise = self.qui_mord(cell);
                            }
                            if h.prise.is_some() || !shared::terre::globe(dim) {
                                h.approach = self.rng.range(20, 81);
                            } else {
                                h.wait = attente(&mut self.rng, self.game.echelle(), lure);
                            }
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

    /// Sur la Terre, on ne sort du Leman que ce qui y vit, et jamais un tresor ; la mer a d'autres poissons ; un trou rempli au seau n'en a
    /// aucun ; et une eau trop pechee se vide.
    #[test]
    fn sur_la_terre_on_prend_ce_qui_vit_la() {
        use shared::planete::{especes, faune, globe, milieu};
        use std::collections::HashSet;
        let mut srv = Server::new(7, None);
        let _rx = {
            let (tx, rx) = mpsc::channel();
            srv.clients.insert(1, Client::new(tx, [0.0; 3]));
            rx
        };
        srv.dim = shared::terre::GLOBE;
        let (lat, lon) = (46.45, 6.60);
        let (x, z) = globe::colonne_de(lat, lon);
        let p = [x.floor() as i32, 300, z.floor() as i32];
        let eau = |srv: &mut Server, m: u8| {
            for (dx, dz) in (-8..=8).flat_map(|a| (-8..=8).map(move |b| (a, b))) {
                srv.world.ensure(((p[0] + dx) >> 4, (p[2] + dz) >> 4));
                (0..3).for_each(|k| {
                    srv.world.set([p[0] + dx, p[1] - k, p[2] + dz], WATER, m);
                });
            }
        };
        eau(&mut srv, 0);
        let lac: HashSet<mk::Espece> = (0..600).filter_map(|_| srv.qui_mord(p)).collect();
        let mut noms: Vec<String> = lac.iter().map(|e| mk::label(*e)).collect();
        noms.sort();
        println!("le Leman : {}", noms.join(", "));
        let douces: HashSet<mk::Espece> =
            especes::naissances(lat, lon, especes::Vie::Poisson, false).iter().chain(&faune::eaux_de(milieu::EUROPE_OUEST, lat, lon, false).1).map(|n| n.0).collect();
        assert!(lac.len() > 3 && lac.is_subset(&douces) && lac.iter().all(|e| mk::is_fish(mk::base(*e))));
        // L'Atlantique, sous l'equateur.
        let (mx, mz) = globe::colonne_de(0.0, -30.0);
        let mer: HashSet<mk::Espece> = (0..600).filter_map(|_| srv.poisson_du_lieu(mx as i32, 0, mz as i32)).collect();
        assert!(mer.len() > 3 && mer.is_disjoint(&lac), "{:?}", mer.iter().map(|e| mk::label(*e)).collect::<Vec<_>>());
        // Ce qui sort : de la chair de poisson, une branche, une algue.
        let e = *lac.iter().min().unwrap();
        let la = Vec3::new(x, 300.0, z);
        for (at, accroc) in [(la, items::STICK), (Vec3::new(mx, 0.0, mz), KOMBU as shared::items::Id)] {
            let vus: HashSet<_> = (0..300).map(|_| srv.prise_vraie(1, e, at).id).collect();
            assert_eq!(vus, HashSet::from([chair(e), accroc]));
        }
        // Un trou qu'on vient de remplir.
        eau(&mut srv, shared::liquide::eau(100));
        assert!(!srv.eau_vivante(p) && srv.qui_mord(p).is_none());
        // Une region videe de cette espece n'en donne plus.
        eau(&mut srv, 0);
        assert!(srv.gibier(e, x, z) < 1.0, "l'eau en a moins");
        (0..crate::gibier::tetes(e).ceil() as u32).for_each(|_| srv.gibier_tue(1, e, la));
        assert!(srv.gibier(e, x, z) == 0.0 && (0..600).all(|_| srv.qui_mord(p) != Some(e)));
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
