//! Les creatures dans la neige poudreuse (voir `shared::kori`) : le froid qui monte (et blesse a 140 ticks, cinq
//! fois plus les creatures de feu), le feu qu'elle eteint en fondant, et le samourai squelette qui, 140 ticks
//! dedans, devient 300 ticks plus tard un yuki-bushi (Skeleton.doFreezeConversion).
use super::*;
use shared::kori;

/// Le froid d'une creature.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Chill {
    /// Ticks de froid.
    pub(crate) frozen: u16,
    /// Ticks passes dans la neige (le samourai squelette), et le compte a rebours de sa conversion.
    inside: i32,
    convert: Option<i32>,
}

impl crate::tour::Tour<'_> {
    /// Un tick de la creature `m` face a la neige poudreuse ; vrai si elle y est.
    pub(super) fn powder_step(&mut self, m: &mut Mob, hw: f64, h: f64, acts: &mut Vec<Act>) -> bool {
        let at = kori::powder_at(|q| self.srv.world.get(q).map_or(AIR, |x| x.0), [m.pos.x, m.pos.y, m.pos.z], hw, h);
        let warm = kori::leather(m.head) || m.wear.iter().any(|s| kori::leather(*s));
        m.chill.frozen = kori::chill(m.chill.frozen, at.is_some(), !kori::frost_immune(m.kind) && !warm && m.hp > 0.0);
        if kori::frozen(m.chill.frozen) && self.srv.tick % kori::FREEZE_EVERY == 0 && m.hp > 0.0 {
            let d = if kori::frost_sensitive(m.kind) { kori::FREEZE_DAMAGE_HOT } else { kori::FREEZE_DAMAGE };
            m.hp -= taken(m, d);
            acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
        }
        // En feu, elle s'y eteint, et la neige fond si la regle des degats des creatures le permet.
        if let Some(q) = at.filter(|_| m.fire > 0) {
            m.fire = 0;
            if self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
                self.poser(q, AIR, 0);
            }
        }
        if m.kind == mk::SKELETON && m.hp > 0.0 {
            self.stray_step(m, at.is_some(), acts);
        }
        at.is_some()
    }

    fn stray_step(&mut self, m: &mut Mob, inside: bool, acts: &mut Vec<Act>) {
        if let Some(t) = m.chill.convert {
            if t <= 1 {
                m.kind = mk::YUKI_BUSHI;
                m.chill = Chill::default();
                (m.target, m.fire) = (None, 0);
                m.hp = m.max_hp();
                acts.push(Act::Send(Server::mob_msg(m)));
                m.shown_gear = (0, 0, [0; 3]);
            } else {
                m.chill.convert = Some(t - 1);
            }
            return;
        }
        if inside {
            m.chill.inside += 1;
            if m.chill.inside >= kori::STRAY_AFTER {
                m.chill.convert = Some(kori::STRAY_CONVERT);
            }
        } else {
            m.chill.inside = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::*;
    use shared::blocks::{AIR, KAMA, STONE};
    use shared::items::{self, Stack};
    use shared::kori::{self, KONAYUKI};
    use shared::mobs as mk;

    /// Un sol de pierre a y = 300, une fosse de neige poudreuse de deux blocs en (0..3, 301..303, 0..3).
    fn lab() -> Server {
        let mut srv = Server::new(7, None);
        for k in [(-1, -1), (-1, 0), (0, -1), (0, 0)] {
            srv.world.ensure(k);
        }
        for z in -8..8 {
            for x in -8..8 {
                srv.world.set([x, 300, z], STONE, 0);
                for y in 301..320 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        for z in 0..3 {
            for x in 0..3 {
                srv.world.set([x, 301, z], KONAYUKI, 0);
                srv.world.set([x, 302, z], KONAYUKI, 0);
            }
        }
        srv.time = 0.25;
        srv.weather = crate::meteo::Weather::default();
        srv
    }

    fn player(srv: &mut Server, at: [f64; 3]) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        srv.clients.insert(1, c);
        rx
    }

    /// E2e : dans la neige poudreuse, le joueur gele en 140 ticks puis perd un point toutes les 40 ; le cuir l'en
    /// garde ; en feu, il s'y eteint et elle fond ; y tomber ne blesse pas.
    #[test]
    fn players_freeze_in_powder_snow() {
        let mut srv = lab();
        let _rx = player(&mut srv, [1.5, 301.0, 1.5]);
        for _ in 0..139 {
            srv.tick_survival();
        }
        assert!(!kori::frozen(srv.clients[&1].frozen));
        let hp = srv.clients[&1].hp;
        for _ in 0..81 {
            srv.tick += 1;
            srv.tick_survival();
        }
        assert!(kori::frozen(srv.clients[&1].frozen));
        assert!(srv.clients[&1].hp < hp && srv.clients[&1].hp >= hp - 3.0, "{} -> {}", hp, srv.clients[&1].hp);
        // Dehors, le froid s'en va deux fois plus vite.
        srv.clients.get_mut(&1).unwrap().pos = [6.5, 301.0, 6.5];
        for _ in 0..70 {
            srv.tick_survival();
        }
        assert_eq!(srv.clients[&1].frozen, 0);
        // Une seule piece de cuir : pas de froid.
        let c = srv.clients.get_mut(&1).unwrap();
        (c.pos, c.armor[0]) = ([1.5, 301.0, 1.5], Some(Stack::new(items::ARMOR_BASE, 1)));
        for _ in 0..50 {
            srv.tick_survival();
        }
        assert_eq!(srv.clients[&1].frozen, 0);
        // En feu : il s'eteint, la case fond.
        srv.clients.get_mut(&1).unwrap().fire = 100;
        srv.tick_survival();
        assert_eq!(srv.clients[&1].fire, 0);
        assert_eq!(srv.world.get([1, 301, 1]).map(|x| x.0), Some(AIR));
        // Tomber de vingt blocs dans la neige poudreuse : rien.
        let hp = srv.clients[&1].hp;
        srv.clients.get_mut(&1).unwrap().fall_peak = 322.0;
        srv.on_pos(1, [0.5, 302.0, 0.5], 0.0, 0.0, false);
        srv.on_pos(1, [0.5, 301.0, 0.5], 0.0, 0.0, true);
        assert_eq!(srv.clients[&1].hp, hp);
    }

    /// E2e : le seau prend la neige poudreuse et la repose ; un kama plein de neige se vide dans un seau, et s'en
    /// remplit.
    #[test]
    fn powder_snow_goes_in_a_bucket() {
        let mut srv = lab();
        let _rx = player(&mut srv, [5.5, 301.0, 5.5]);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        assert!(srv.use_tool(1, [2, 302, 2], [2, 303, 2]));
        assert_eq!(srv.world.get([2, 302, 2]).map(|x| x.0), Some(AIR));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(kori::KONAYUKI_BUCKET));
        assert!(srv.use_tool(1, [5, 300, 5], [5, 301, 5]));
        assert_eq!(srv.world.get([5, 301, 5]).map(|x| x.0), Some(KONAYUKI));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::BUCKET));
        // Le kama.
        let k = [-5, 301, -5];
        srv.world.set(k, KAMA, crate::chaudron::kama_meta(crate::chaudron::KAMA_SNOW, 3));
        assert!(srv.kama_use(1, k, srv.world.get(k).unwrap().1));
        assert_eq!(srv.world.get(k), Some((KAMA, 0)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(kori::KONAYUKI_BUCKET));
        assert!(srv.kama_use(1, k, 0));
        assert_eq!(srv.world.get(k).map(|x| crate::chaudron::kama_kind(x.1)), Some(crate::chaudron::KAMA_SNOW));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::BUCKET));
    }

    /// E2e : les creatures y gelent (le wanyudo cinq fois plus), le yuki-bushi non ; le samourai squelette y devient
    /// yuki-bushi ; l'usagi tient sur le dessus.
    #[test]
    fn creatures_freeze_and_skeletons_turn_stray() {
        let mut srv = lab();
        // La nuit : le soleil ne les enflamme pas.
        srv.time = 0.75;
        srv.spawn_mob(mk::SKELETON, Vec3::new(1.5, 301.0, 1.5), 0.0, 20.0);
        srv.spawn_mob(mk::YUKI_BUSHI, Vec3::new(0.5, 301.0, 0.5), 0.0, 20.0);
        let ids: Vec<u32> = srv.mobs.iter().map(|m| m.id).collect();
        for _ in 0..(kori::STRAY_AFTER + kori::STRAY_CONVERT + 5) {
            srv.tick += 1;
            srv.tick_mobs();
            for m in srv.mobs.iter_mut() {
                m.pos.x = m.pos.x.clamp(0.4, 2.6);
                m.pos.z = m.pos.z.clamp(0.4, 2.6);
                m.target = None;
            }
        }
        let kind = |srv: &Server, id: u32| srv.mobs.iter().find(|m| m.id == id).map(|m| (m.kind, m.chill.frozen));
        assert_eq!(kind(&srv, ids[0]).map(|k| k.0), Some(mk::YUKI_BUSHI), "le samourai squelette a gele");
        assert_eq!(kind(&srv, ids[1]).map(|k| k.1), Some(0), "le yuki-bushi ne gele pas");
        // L'usagi reste sur la neige.
        let mut srv = lab();
        srv.spawn_mob(mk::USAGI, Vec3::new(1.5, 305.0, 1.5), 0.0, 3.0);
        for _ in 0..60 {
            srv.tick_mobs();
        }
        let y = srv.mobs[0].pos.y;
        assert!(y >= 302.9 || !(0.0..3.0).contains(&srv.mobs[0].pos.x), "l'usagi s'est enfonce : {y}");
    }
}
