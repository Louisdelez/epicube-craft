//! La lanterne hantee, le chochin-obake (le Creeper de Minecraft 26.3) :
//! - sa meche (Creeper.swell) monte d'un tick par tick tant qu'elle brule, redescend sinon ; a 30, elle saute ;
//! - elle s'allume a 3 blocs de sa cible (SwellGoal) et brule tant que la cible reste en vue a 7 blocs ou moins ;
//!   tant qu'elle brule, elle ne bouge plus ;
//! - le briquet tendu l'allume pour de bon (Creeper.mobInteract, CREEPER_IGNITERS) : elle sautera, cible ou non ;
//! - la foudre la charge (Creeper.thunderHit) : son souffle double (3, et 6 chargee) ;
//! - une chute lui allume la meche (Creeper.causeFallDamage) : 1,5 tick par bloc tombe, au plus 25 ;
//! - le souffle part de ses pieds, et n'abime rien sans la regle `mobGriefing`.
use super::*;

/// Ce que porte la lanterne hantee.
#[derive(Clone, Copy, Default)]
pub(crate) struct Chochin {
    /// La meche, en ticks (0 a 30).
    pub(crate) swell: i32,
    /// Allumee au briquet : elle sautera.
    pub(crate) ignited: bool,
    /// Chargee par la foudre.
    pub(crate) powered: bool,
    /// Le plus haut point de sa chute en cours.
    pub(crate) peak: f64,
    /// Ce qu'en voient les joueurs.
    shown: i16,
}

/// La meche entiere (Creeper.maxSwell).
pub(crate) const MAX_SWELL: i32 = 30;
/// Le souffle (Creeper.explosionRadius).
pub(crate) const RADIUS: f64 = 3.0;
/// L'etat montre : la meche (0 a 30), plus `POWERED` si elle est chargee.
pub(crate) const POWERED: i16 = 64;

impl Chochin {
    fn state(&self) -> i16 {
        self.swell as i16 | if self.powered { POWERED } else { 0 }
    }
}

/// L'etat a montrer a qui arrive.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::BOMBYX).then(|| m.chochin.state()).filter(|s| *s > 0)
}

/// La foudre la frappe : chargee.
pub(crate) fn struck(m: &mut Mob) {
    if m.kind == mk::BOMBYX {
        m.chochin.powered = true;
    }
}

impl Server {
    /// Le briquet tendu a une lanterne hantee : elle s'allume pour de bon, le briquet s'use.
    pub(crate) fn chochin_ignite(&mut self, id: u32, mob_id: u32) -> bool {
        if self.clients.get(&id).and_then(|c| c.held()) != Some(items::LIGHTER) {
            return false;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::BOMBYX && m.hp > 0.0) else { return false };
        if m.chochin.ignited {
            return false;
        }
        m.chochin.ignited = true;
        let at = cell(m.pos);
        self.sound(at, shared::proto::sound::CHOCHIN, 1);
        self.wear_held(id);
        true
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de lanterne hantee : sa chute, sa meche. Renvoie vrai si elle brule (elle ne bouge plus).
    pub(super) fn chochin_step(&mut self, m: &mut Mob, target: Option<(Vec3, f64)>, acts: &mut Vec<Act>) -> bool {
        if m.kind != mk::BOMBYX || m.hp <= 0.0 {
            return false;
        }
        // La chute : au sol, la hauteur tombee allume la meche.
        if m.on_ground {
            let fall = m.chochin.peak - m.pos.y;
            if fall > 0.0 {
                m.chochin.swell = (m.chochin.swell + (fall * 1.5) as i32).min(MAX_SWELL - 5);
            }
            m.chochin.peak = m.pos.y;
        } else {
            m.chochin.peak = m.chochin.peak.max(m.pos.y);
        }
        // Le sens de la meche (SwellGoal.tick) : allumee pour de bon, ou cible a 3 blocs puis en vue a 7.
        let lit = m.chochin.ignited
            || match target {
                Some((_, d)) if m.chochin.swell > 0 || d < 3.0 => d <= 7.0 && m.unseen == 0,
                _ => false,
            };
        if lit && m.chochin.swell == 0 {
            self.sound(cell(m.pos), shared::proto::sound::CHOCHIN, 0);
        }
        m.chochin.swell = (m.chochin.swell + if lit { 1 } else { -1 }).max(0);
        if m.chochin.swell >= MAX_SWELL {
            m.chochin.swell = MAX_SWELL;
            m.dead = true;
            if m.chochin.powered {
                acts.push(Act::Charged);
            }
            acts.push(Act::Explode(m.pos, RADIUS * if m.chochin.powered { 2.0 } else { 1.0 }));
            // G22 : ses effets restent en brume la ou elle a eclate.
            if !m.fx.list.is_empty() {
                acts.push(Act::EffectCloud(m.pos, m.fx.list.clone()));
            }
        }
        let state = m.chochin.state();
        if state != m.chochin.shown {
            m.chochin.shown = state;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
        }
        lit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -16..=24 {
            for dx in -16..=24 {
                for dy in -2..=24 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// D10m : la meche en ticks, le briquet, la foudre, la chute.
    #[test]
    fn the_lantern_lights_at_three_blocks_and_the_lighter_dooms_it() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        srv.time = 0.75;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 14.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        c.inv[0] = Some(Stack::new(items::LIGHTER, 1));
        c.sel = 0;
        srv.clients.insert(1, c);
        // Sans cible, la meche reste eteinte ; au briquet, elle saute 30 ticks plus tard, sans personne.
        let l = srv.next_drop;
        srv.spawn_mob(mk::BOMBYX, Vec3::new(4.5, y, 4.5), 0.0, 20.0);
        for _ in 0..10 {
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.id == l).map(|m| m.chochin.swell), Some(0));
        srv.mobs.iter_mut().find(|m| m.id == l).unwrap().fx.add(shared::effects::Effect::new(shared::effects::POISON, 0, 2000));
        assert!(srv.chochin_ignite(1, l));
        assert!(!srv.chochin_ignite(1, l), "deja allumee");
        for _ in 0..(MAX_SWELL - 1) {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().any(|m| m.id == l), "pas encore");
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != l), "elle a saute");
        // G22 : son effet reste en brume (2,5 blocs, 15 s, le quart de sa duree).
        let cloud = srv.world.clouds.last().expect("une brume");
        assert_eq!((cloud.radius, cloud.life, cloud.extra.len()), (2.5, 300, 1));
        assert_eq!(cloud.extra[0].kind, shared::effects::POISON);
        srv.world.clouds.clear();

        // La foudre la charge ; une chute de 10 blocs allume sa meche a 15.
        let l = srv.next_drop;
        srv.spawn_mob(mk::BOMBYX, Vec3::new(4.5, y + 10.0, 4.5), 0.0, 20.0);
        let mut lit = 0;
        for _ in 0..60 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == l).unwrap();
            if m.on_ground {
                srv.tick_mobs();
                lit = srv.mobs.iter().find(|m| m.id == l).unwrap().chochin.swell;
                break;
            }
        }
        assert!((13..=15).contains(&lit), "{lit}");
        srv.lightning([4, y as i32, 4]);
        let m = srv.mobs.iter().find(|m| m.id == l).unwrap();
        assert!(m.chochin.powered && shown_state(m).is_some_and(|s| s & POWERED != 0));
    }
}
