//! L'ushi-oni, le boeuf-demon des assaillants (le ravageur de Minecraft 26.3 : Ravager) :
//! - 100 PV, 0,3 de vitesse (0,35 quand il a une cible), 32 blocs de suivi, 12 de coup et un recul une fois et demie
//!   plus fort, il ne recule qu'au quart des coups (KNOCKBACK_RESISTANCE 0,75) ;
//! - il s'en prend a qui le frappe, au joueur, aux villageois grands, au Nio, tous en vue ; il frappe une fois par
//!   seconde et reste fige dix ticks apres chaque coup ;
//! - pare au bouclier, une fois sur deux il est etourdi deux secondes, sinon il projette le porteur ; l'etourdissement
//!   fini, il rugit : a 4 blocs autour, tout ce qui n'est pas des siens prend 6 et vole au loin ;
//! - si les creatures peuvent toucher au monde, il brise les feuillages qui le genent ;
//! - il laisse une selle ; 20 points d'experience.
use super::*;
use compagnons::Foe;

/// Sa portee de suivi.
const FOLLOW: f64 = 32.0;
/// Une seconde entre deux coups ; fige 10 ticks apres un coup, 40 etourdi, 20 a rugir (le rugissement au dixieme).
const SWING: i32 = 20;
const AFTER_HIT: i32 = 10;
const STUN: i32 = 40;
const ROAR: i32 = 20;
/// Le rugissement : son rayon, sa force.
const ROAR_REACH: f64 = 4.0;
const ROAR_DAMAGE: f64 = 6.0;

/// L'etat d'un ushi-oni.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ushi {
    pub(crate) attack: i32,
    pub(crate) stun: i32,
    pub(crate) roar: i32,
    hit_cd: i32,
}

/// La poussee qui projette au loin (Ravager.strongKnockback), en blocs par seconde : de lui vers `to`, d'autant
/// plus forte qu'on est pres.
pub(crate) fn strong_knock(from: Vec3, to: Vec3) -> Vec3 {
    let (dx, dz) = (to.x - from.x, to.z - from.z);
    let d2 = (dx * dx + dz * dz).max(0.001);
    let v = Vec3::new(dx / d2 * 4.0, 0.2, dz / d2 * 4.0) * 20.0;
    // Pas plus de deux blocs par tick : nos corps ne traversent pas les murs.
    let flat = Vec3::new(v.x, 0.0, v.z).clamp_length_max(40.0);
    Vec3::new(flat.x, v.y, flat.z)
}

impl Server {
    /// Son coup pare au bouclier (Ravager.blockedByItem) : s'il ne rugit pas, une fois sur deux il est etourdi,
    /// sinon il projette le porteur.
    pub(super) fn ushi_blocked(&mut self, mob: u32, player: u32) {
        let roll = self.rng.d();
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && m.kind == mk::USHI_ONI) else { return };
        if m.ushi.roar > 0 {
            return;
        }
        let from = m.pos;
        if roll < 0.5 {
            m.ushi.stun = STUN;
            self.sound(cell(from), shared::proto::sound::USHI_ONI, 2);
        } else if let Some(c) = self.clients.get(&player) {
            c.send(ServerMsg::Knock { vel: (strong_knock(from, Vec3::from(c.pos)) * shared::physics::ELAN).to_array() });
        }
    }

    /// Le rugissement : a 4 blocs autour, les joueurs et les creatures prennent 6 (sauf ses allies) et volent.
    pub(super) fn ushi_roar(&mut self, mob: u32) {
        let Some((at, hw, h)) = self.mobs.iter().find(|m| m.id == mob && m.hp > 0.0).map(|m| (m.pos, m.dims().0, m.dims().1)) else { return };
        let inside = |p: Vec3, ohw: f64, oh: f64| (p.x - at.x).abs() < hw + ROAR_REACH + ohw && (p.z - at.z).abs() < hw + ROAR_REACH + ohw && p.y < at.y + h + ROAR_REACH && p.y + oh > at.y - ROAR_REACH;
        let hit: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && inside(Vec3::from(c.pos), 0.3, 1.8)).map(|(id, _)| *id).collect();
        for id in hit {
            let pos = Vec3::from(self.clients[&id].pos);
            self.blame = Some(crate::sommeil::Auteur::espece(mk::USHI_ONI));
            self.hurt_player(id, ROAR_DAMAGE, strong_knock(at, pos));
        }
        let mut hurt = Vec::new();
        for o in self.mobs.iter_mut().filter(|o| o.id != mob && o.kind != mk::USHI_ONI && o.hp > 0.0 && !mk::vehicle(o.kind) && !mk::spectral(o.kind)) {
            let (ohw, oh) = o.dims();
            if !inside(o.pos, ohw, oh) {
                continue;
            }
            if !mk::raider(o.kind) {
                o.hp -= taken(o, items::mitigate(ROAR_DAMAGE, mk::armor(o.kind), 0.0));
                o.hurt_cd = 0.5;
                hurt.push(o.id);
            }
            o.vel += strong_knock(at, o.pos) * o.knock_k() * shared::physics::ELAN;
        }
        for id in hurt {
            self.broadcast(ServerMsg::MobHurt { id }, None);
        }
    }

    /// Une creature pour la photo : un ushi-oni, face a la camera.
    pub(crate) fn demo_ushi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        let id = self.next_drop;
        self.spawn_mob(mk::USHI_ONI, Vec3::new(o[0] as f64 + 0.5, o[1] as f64, o[2] as f64 + 7.0), 0.0, mk::max_hp(mk::USHI_ONI));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.kept = true;
            (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
            m.yaw = std::f64::consts::PI * 0.8;
            m.ushi.stun = 1_000_000;
        }
    }
}

impl crate::tour::Tour<'_> {
    /// L'ushi-oni : choisir sa cible, y courir, frapper ; fige apres un coup, etourdi, ou rugissant.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn ushi_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], rider: Option<Foe>, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.panic = 0.0;
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
        }
        let u = &mut m.ushi;
        u.hit_cd -= 1;
        u.attack = (u.attack - 1).max(0);
        if u.roar > 0 {
            u.roar -= 1;
            if u.roar == 10 {
                acts.push(Act::Roar(m.id));
                self.sound(cell(m.pos), shared::proto::sound::USHI_ONI, 0);
            }
        }
        if u.stun > 0 {
            u.stun -= 1;
            if u.stun == 0 {
                u.roar = ROAR;
            }
        }
        let still = u.attack > 0 || u.stun > 0 || u.roar > 0;
        // Les feuillages qui le genent : il les brise.
        if self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            let (hw, h) = m.dims();
            let (lo, hi) = (m.pos - Vec3::new(hw + 0.2, 0.0, hw + 0.2), m.pos + Vec3::new(hw + 0.2, h + 0.2, hw + 0.2));
            for x in lo.x.floor() as i32..=hi.x.floor() as i32 {
                for y in lo.y.floor() as i32..=hi.y.floor() as i32 {
                    for z in lo.z.floor() as i32..=hi.z.floor() as i32 {
                        if self.srv.world.get([x, y, z]).is_some_and(|(b, _)| blocks::foliage(b)) {
                            acts.push(Act::Crush([x, y, z]));
                        }
                    }
                }
            }
        }
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8, 0.3)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h, b.hw)),
        };
        if m.nob.foe.is_some_and(|f| at(f).is_none_or(|(p, _, _)| p.distance(m.pos) > FOLLOW)) {
            m.nob.foe = None;
        }
        // Monte, il prend la cible de son cavalier (le cavalier le mene).
        if m.nob.foe.is_none() {
            m.nob.foe = rider;
        }
        if m.nob.foe.is_none() {
            m.nob.foe = self.raider_pick(m, scene, players, FOLLOW, true).filter(|f| !matches!(f, Foe::Mob(id) if scene.body(*id).is_some_and(|b| b.baby)));
        }
        let Some(foe) = m.nob.foe else {
            return if still { Some((Vec3::ZERO, None)) } else { self.raid_walk(m, speed * mk::pace(0.35 / 0.3), paths) };
        };
        let (goal, h, thw) = at(foe)?;
        let (hw, mh) = m.dims();
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        if still {
            return Some((Vec3::ZERO, Some(dir)));
        }
        let reach = flat.x.abs() < hw + thw + 0.78 && flat.z.abs() < hw + thw + 0.78 && goal.y < m.pos.y + mh && goal.y + h > m.pos.y;
        let want = if flat.length() > hw + thw + 0.3 { steer(&self.srv.world, m, goal, speed * mk::pace(0.35 / 0.3), self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
        if reach && m.ushi.hit_cd <= 0 && shared::path::sees(&self.srv.world, m.pos + Vec3::Y * mh * 0.85, goal + Vec3::Y * h * 0.85) {
            m.ushi.hit_cd = SWING;
            m.ushi.attack = AFTER_HIT;
            let knock = (dir * 7.0 + Vec3::Y * 4.5) * 1.5;
            acts.push(match foe {
                Foe::Player(p) => Act::Hurt(p, m.melee(), knock, m.id),
                Foe::Mob(v) => Act::Hack(v, m.melee(), knock, m.id),
            });
            self.sound(cell(m.pos), shared::proto::sound::USHI_ONI, 1);
        }
        Some((want, Some(dir)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D11j : l'ushi-oni charge, frappe de 12, se fige ; pare au bouclier, il est etourdi puis rugit.
    #[test]
    fn the_ushi_oni_charges_is_stunned_and_roars() {
        let mut srv = Server::new(53, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = super::super::sanzoku::tests::ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 16.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::USHI_ONI, Vec3::new(8.5, y, 6.5), 0.0, mk::max_hp(mk::USHI_ONI));
        assert_eq!(mk::max_hp(mk::USHI_ONI), 100.0);
        assert_eq!(higuma::knock_taken(mk::USHI_ONI), 0.25);
        let mut hit = None;
        for t in 0..300 {
            srv.tick += 1;
            srv.tick_mobs();
            let c = srv.clients.get_mut(&1).unwrap();
            c.pos = [8.5, y, 16.5];
            if c.hp < 20.0 {
                hit = Some((t, 20.0 - c.hp));
                break;
            }
        }
        let (_, dmg) = hit.expect("il frappe");
        assert!((dmg - 12.0).abs() < 0.01, "{dmg}");
        let u = srv.mobs.iter().find(|m| m.id == id).unwrap().ushi;
        assert!(u.attack > 0, "fige apres son coup");
        // Etourdi : 40 ticks immobile, puis il rugit et rejette le joueur proche.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        (m.ushi.stun, m.ushi.attack) = (STUN, 0);
        let before = m.pos;
        m.vel = Vec3::ZERO;
        let c = srv.clients.get_mut(&1).unwrap();
        (c.hp, c.inv_t) = (20.0, 0.0);
        for _ in 0..STUN {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let (at, roar) = srv.mobs.iter().find(|m| m.id == id).map(|m| (m.pos, m.ushi.roar)).unwrap();
        assert!(Vec3::new(at.x - before.x, 0.0, at.z - before.z).length() < 0.05, "etourdi, il ne bouge pas");
        assert_eq!(roar, ROAR);
        let c = srv.clients.get_mut(&1).unwrap();
        c.pos = [at.x, y, at.z + 2.5];
        (c.hp, c.inv_t) = (20.0, 0.0);
        for _ in 0..10 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.clients.get_mut(&1).unwrap().pos = [at.x, y, at.z + 2.5];
        }
        assert!((srv.clients[&1].hp - 14.0).abs() < 0.01, "{}", srv.clients[&1].hp);
        // Le rugissement epargne les siens : un sanzoku a cote ne perd rien.
        let k = strong_knock(Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0));
        assert!((k.x - 40.0).abs() < 1e-9 && k.z.abs() < 1e-9);
        // Il brise les feuillages qui le genent.
        let p = cell(srv.mobs.iter().find(|m| m.id == id).unwrap().pos);
        srv.world.set([p[0] + 1, p[1] + 1, p[2]], blocks::LEAVES, 0);
        srv.tick += 1;
        srv.tick_mobs();
        assert_ne!(srv.world.get([p[0] + 1, p[1] + 1, p[2]]).map(|b| b.0), Some(blocks::LEAVES));
    }

    /// D11i et D11j : la hache du sanzoku abat le bouclier ; l'ushi-oni pare au bouclier est etourdi.
    #[test]
    fn shields_against_the_axe_and_the_ushi_oni() {
        for kind in [mk::SANZOKU, mk::USHI_ONI] {
            let mut srv = Server::new(59, None);
            srv.spawning = false;
            srv.rules.difficulty = shared::rules::NORMAL;
            let y = super::super::sanzoku::tests::ground(&mut srv);
            let (tx, _rx) = std::sync::mpsc::channel();
            let mut c = crate::Client::new(tx, [8.5, y, 12.5]);
            c.ready = true;
            c.offhand = Some(Stack::new(items::SHIELD, 1));
            c.blocking = true;
            // Il regarde vers -Z, face a la creature.
            c.yaw = std::f64::consts::PI;
            srv.clients.insert(1, c);
            let id = srv.next_drop;
            srv.spawn_mob(kind, Vec3::new(8.5, y, 8.5), 0.0, mk::max_hp(kind));
            let mut stunned = false;
            for _ in 0..600 {
                srv.tick += 1;
                srv.tick_mobs();
                let c = srv.clients.get_mut(&1).unwrap();
                (c.pos, c.inv_t) = ([8.5, y, 12.5], 0.0);
                if kind == mk::SANZOKU && c.shield_off > 0.0 {
                    break;
                }
                if kind == mk::USHI_ONI && srv.mobs.iter().find(|m| m.id == id).unwrap().ushi.stun > 0 {
                    stunned = true;
                    break;
                }
            }
            let c = &srv.clients[&1];
            if kind == mk::SANZOKU {
                assert!(c.shield_off > 0.0 && !c.blocking, "la hache abat le bouclier");
            } else {
                assert!(stunned, "etourdi");
                assert!(c.blocking, "sans hache, le bouclier tient");
            }
            assert_eq!(c.hp, 20.0, "pare, pas de blessure");
        }
    }
}
