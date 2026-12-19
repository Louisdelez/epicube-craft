//! G19 : le kitsune-tsuki (l'Illusioner de Minecraft 26.3, voir `shared::kyojin`) : sa cible, ses deux sorts, son arc.
//! - sa cible : celui qui le frappe (sauf un assaillant), sinon le joueur en vue à 18 blocs (oublié passé 300 ticks
//!   hors de vue), sinon un villageois, le gyoshonin ou le Nio ;
//! - ses sorts (SpellcasterUseSpellGoal) : une seconde de préparation immobile, tourné vers sa cible, puis l'effet ;
//!   le miroir d'abord (s'il n'est pas invisible), la cécité ensuite (difficulté locale au-delà de 2, jamais deux
//!   fois de suite la même cible) ;
//! - son arc (RangedBowAttackGoal 0,5, 20 ticks, 15 blocs) : il approche à mi-pas tant qu'il est loin ou ne voit
//!   pas sa cible ; à portée, il tourne autour, bande une seconde, tire, attend une seconde.
use super::*;
use compagnons::Foe;
use shared::kyojin as kj;

impl crate::tour::Tour<'_> {
    /// Le kitsune-tsuki : ce qu'il veut faire ce tick (son pas, son regard).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn kitsune_tsuki_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.panic = 0.0;
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
            m.nob.seen = 0;
        }
        let (_, mh) = m.dims();
        let eye = m.pos + Vec3::Y * mh * 0.85;
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h)),
        };
        let follow = mk::sheet(m.kind).follow;
        if let Some(f) = m.nob.foe {
            match at(f) {
                Some((p, _)) if p.distance(m.pos) > follow => m.nob.foe = None,
                Some(_) => {}
                None => m.nob.foe = None,
            }
        }
        if m.nob.foe.is_none() {
            m.nob.foe = self.raider_pick(m, scene, players, follow, false);
            m.nob.seen = 0;
        }
        self.tsuki_show(m, acts);
        let Some(foe) = m.nob.foe else {
            m.fuse = 0.0;
            return None;
        };
        let (goal, h) = at(foe)?;
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        // Un sort en cours : immobile, tourné vers sa cible.
        if m.ill.cast > 0 {
            m.ill.cast -= 1;
            if m.ill.warm > 0 {
                m.ill.warm -= 1;
                if m.ill.warm == 0 {
                    self.tsuki_cast(m, foe);
                }
            }
            if m.ill.cast <= 0 {
                m.ill.spell = onmyoji::Spell::None;
            }
            return Some((Vec3::ZERO, Some(dir)));
        }
        // Un sort à commencer : le miroir, puis la cécité.
        let now = self.srv.tick;
        let key = match foe {
            Foe::Player(p) | Foe::Mob(p) => p,
        };
        let spell = if now >= m.ill.next[0] && !m.fx.has(shared::effects::INVISIBILITY) {
            m.ill.next[0] = now + kj::MIRROR.1;
            Some((onmyoji::Spell::Mirror, kj::MIRROR.0))
        } else if now >= m.ill.next[1] && m.ill.wololo != Some(key) && self.local_difficulty_at(m.pos) > 2.0 {
            m.ill.next[1] = now + kj::BLIND.1;
            m.ill.wololo = Some(key);
            Some((onmyoji::Spell::Blind, kj::BLIND.0))
        } else {
            None
        };
        if let Some((s, warm)) = spell {
            m.ill.spell = s;
            (m.ill.warm, m.ill.cast) = (warm, 20);
            m.fuse = 0.0;
            self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 0);
            self.tsuki_show(m, acts);
            return Some((Vec3::ZERO, Some(dir)));
        }
        // L'arc.
        let seen = shared::path::sees(&self.srv.world, eye, goal + Vec3::Y * h * 0.85);
        if seen != (m.nob.seen > 0) {
            m.nob.seen = 0;
        }
        m.nob.seen += if seen { 1 } else { -1 };
        let dist = flat.length();
        let want = if dist > kj::BOW_RANGE || m.nob.seen < 20 {
            steer(&self.srv.world, m, goal, speed * mk::pace(0.5), self.srv.rules.difficulty, &mut self.rng, paths)
        } else {
            // Il tourne autour de sa cible, change de sens trois fois sur dix par seconde, recule sous 11,25 blocs.
            m.phase_t -= DT;
            if m.phase_t <= 0.0 {
                m.phase_t = 1.0;
                if self.rng.d() < 0.3 {
                    m.phase ^= 1;
                }
            }
            let side = Vec3::new(dir.z, 0.0, -dir.x) * if m.phase == 0 { 1.0 } else { -1.0 };
            let back = if dist < kj::BOW_RANGE * 0.75 { -dir } else { Vec3::ZERO };
            (back + side * 0.5).normalize_or_zero() * speed * mk::pace(0.5)
        };
        if seen && dist <= kj::BOW_RANGE {
            m.fuse += DT;
            if m.fuse >= 1.0 && m.atk_cd <= 0.0 {
                m.fuse = 0.0;
                m.atk_cd = kj::BOW_TICKS as f64 * DT;
                let difficulty = self.srv.rules.difficulty;
                let from = m.pos + Vec3::Y * 1.5;
                let mut aim = goal + Vec3::Y * h / 3.0 - from;
                aim.y += dist * 0.2;
                let spread = 0.0172275 * (14.0 - difficulty as f64 * 4.0).max(0.0);
                let noise = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * spread;
                let base = bushi::arrow_base(&mut self.rng, difficulty);
                acts.push(Act::Arrow(from, (aim.normalize_or_zero() + noise).normalize_or_zero() * 32.0, base, None, m.id, m.hand.map_or(shared::ench::Ench::NONE, |st| st.ench)));
            }
        } else {
            m.fuse = 0.0;
        }
        Some((want, Some(dir)))
    }

    /// Le sort, la préparation finie : il devient invisible, ou aveugle sa cible.
    fn tsuki_cast(&mut self, m: &mut Mob, foe: Foe) {
        use shared::effects::{self as fx, Effect};
        match m.ill.spell {
            onmyoji::Spell::Mirror => {
                m.fx.add(Effect::new(fx::INVISIBILITY, 0, kj::INVISIBLE_TICKS));
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 1);
            }
            onmyoji::Spell::Blind => {
                match foe {
                    Foe::Player(p) => self.give_effect(p, Effect::new(fx::BLINDNESS, 0, kj::BLIND_TICKS)),
                    Foe::Mob(id) => self.mob_take_effect(id, Effect::new(fx::BLINDNESS, 0, kj::BLIND_TICKS)),
                }
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 2);
            }
            _ => {}
        }
    }

    /// Ce que les joueurs voient de lui : invisible (ses doubles), en train de jeter un sort.
    fn tsuki_show(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        let mut s = 0;
        if m.fx.has(shared::effects::INVISIBILITY) {
            s |= kj::SHOWN_INVISIBLE;
        }
        if m.ill.cast > 0 {
            s |= kj::SHOWN_CASTING;
        }
        if s != m.nob.shown {
            m.nob.shown = s;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: s, metier: 0 }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le kitsune-tsuki vise le joueur, devient invisible par son miroir, l'aveugle en difficile, puis tire à l'arc.
    #[test]
    fn the_illusioner_mirrors_blinds_and_shoots() {
        let mut srv = Server::new(41, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        let y = super::super::sanzoku::tests::ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 18.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let mob = srv.next_drop;
        srv.spawn_mob(kj::KITSUNE_TSUKI, Vec3::new(8.5, y, 8.5), 0.0, mk::max_hp(kj::KITSUNE_TSUKI));
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == mob) {
            m.target = Some(1);
        }
        let mut arrows = 0;
        for _ in 0..300 {
            srv.tick += 1;
            srv.tick_mobs();
            let c = srv.clients.get_mut(&1).unwrap();
            (c.pos, c.hp) = ([8.5, y, 18.5], 20.0);
            arrows = arrows.max(srv.projs.iter().filter(|p| p.kind == 0).count());
        }
        let m = srv.mobs.iter().find(|m| m.id == mob).expect("toujours la");
        assert!(m.fx.has(shared::effects::INVISIBILITY), "le miroir l'a rendu invisible");
        assert!(srv.clients[&1].effects.has(shared::effects::BLINDNESS), "sa cible est aveugle");
        assert!(arrows > 0, "il a tire");
    }

    /// Le daidarabotchi ne bouge ni ne frappe ; le noroi-guruma fait naitre ce que dit sa stele ; le wara-ningyo garde
    /// son profil, sa pose et sa description.
    #[test]
    fn the_giant_the_spawner_cart_and_the_mannequin() {
        let mut srv = Server::new(43, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = super::super::sanzoku::tests::ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 10.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let giant = srv.next_drop;
        srv.spawn_mob(kj::DAIDARABOTCHI, Vec3::new(8.5, y, 8.5), 0.0, mk::max_hp(kj::DAIDARABOTCHI));
        let cart = srv.next_drop;
        srv.spawn_mob(kj::NOROI_GURUMA, Vec3::new(14.5, y, 8.5), 0.0, mk::max_hp(kj::NOROI_GURUMA));
        srv.kazari_write(cart, &serde_json::json!({"SpawnData": {"entity": {"id": format!("minecraft:{}", shared::commands::mob_word(mk::SKELETON))}}})).unwrap();
        let doll = srv.next_drop;
        srv.spawn_mob(kj::WARA_NINGYO, Vec3::new(4.5, y, 8.5), 0.0, mk::max_hp(kj::WARA_NINGYO));
        srv.kazari_write(doll, &serde_json::json!({"profile": {"name": "Kenji"}, "pose": "crouching", "immovable": true, "description": "Gardien"})).unwrap();
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.tick % 20 == 0 {
                srv.spawning = true;
                srv.spawn_cycle();
                srv.spawning = false;
            }
            let c = srv.clients.get_mut(&1).unwrap();
            (c.pos, c.hp) = ([8.5, y, 10.5], 20.0);
        }
        let g = srv.mobs.iter().find(|m| m.id == giant).expect("le geant");
        assert!(Vec3::new(g.pos.x - 8.5, 0.0, g.pos.z - 8.5).length() < 0.1, "il n'a pas bouge");
        assert!(g.target.is_none());
        assert!(srv.clients[&1].hp >= 20.0, "il n'a pas frappe");
        assert!(srv.mobs.iter().any(|m| m.kind == mk::SKELETON), "la stele roulante a fait naitre un squelette");
        let m = srv.mobs.iter().find(|m| m.id == doll).expect("le wara-ningyo");
        let mut v = serde_json::json!({});
        Server::kazari_read(m, &mut v);
        assert_eq!((v["profile"].as_str(), v["pose"].as_str(), v["immovable"].as_bool(), v["description"].as_str()), (Some("Kenji"), Some("crouching"), Some(true), Some("Gardien")));
        let mut w = serde_json::json!({});
        Server::kazari_read(srv.mobs.iter().find(|m| m.id == cart).unwrap(), &mut w);
        assert_eq!(w["SpawnData"]["entity"]["id"].as_str(), Some(shared::commands::mob_word(mk::SKELETON)));
    }
}
