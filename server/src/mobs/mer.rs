//! Les creatures de la mer : l'ika et la hotaru-ika (le calmar et le calmar luisant de Minecraft 26.3 : Squid,
//! GlowSquid, SquidRandomMovementGoal, SquidFleeGoal, WaterAnimal.handleAirSupply) :
//! - l'ika nage au hasard : il tire une direction une fois sur cinquante par tick (et des qu'il n'en a pas, ou
//!   qu'il rentre dans l'eau), a 0,2 bloc par tick au plus, un peu vers le haut ou vers le bas ; il avance par
//!   a-coups, au rythme de ses bras : la poussee a la fin de leur battement, puis l'elan s'eteint (0,9 par tick) ;
//!   loin de tout joueur depuis cinq secondes, il se laisse flotter ;
//! - frappe, il crache son encre et fuit son agresseur s'il est a moins de dix blocs : 3 blocs par seconde (moins
//!   au-dela de cinq blocs) ;
//! - hors de l'eau, il tombe et se tord sans avancer ; il tient 300 ticks, puis perd 2 points par seconde ;
//! - la hotaru-ika luit, sauf pendant cent ticks apres un coup ;
//! - mort, l'ika laisse 1 a 3 poches d'encre sumi, la hotaru-ika 1 a 3 encres qui luisent (un de plus par niveau
//!   de Butin) ; comme un animal, 1 a 3 points d'experience.
use super::*;
use std::f64::consts::{PI, TAU};

/// L'air d'une creature de l'eau, en ticks (WaterAnimal.getMaxAirSupply).
pub const MAX_AIR: i32 = 300;
/// Les ticks sans luire d'une hotaru-ika frappee (GlowSquid.setDarkTicks).
pub const DARK_TICKS: i32 = 100;
/// La distance a laquelle l'ika fuit encore son agresseur (SquidFleeGoal : 10 blocs).
const FLEE_RANGE: f64 = 10.0;
/// L'etat visible d'une hotaru-ika qui ne luit pas.
pub const DARK: i16 = 1;

/// Ce qui fait nager un calmar.
#[derive(Clone, Debug)]
pub(crate) struct Swim {
    /// La nage voulue, en blocs par tick (le vecteur de SquidRandomMovementGoal).
    want: Vec3,
    /// La phase de ses bras (tentacleMovement), en radians, et ce qu'elle gagne par tick.
    phase: f64,
    rate: f64,
    /// L'elan : 1 a la fin de la poussee, il s'eteint ensuite.
    speed: f64,
    /// L'air qu'il lui reste hors de l'eau (ticks), jusqu'a -20.
    air: i32,
    /// Les ticks sans luire d'une hotaru-ika.
    pub(crate) dark: i32,
    /// Ses PV au tick precedent : un coup se lit a leur baisse.
    seen_hp: f64,
    /// Dans l'eau au tick precedent.
    was_wet: bool,
    /// Ce que les joueurs voient : eteinte ou non.
    shown_dark: bool,
}

impl Default for Swim {
    fn default() -> Self {
        Swim { want: Vec3::ZERO, phase: 0.0, rate: 0.15, speed: 0.0, air: MAX_AIR, dark: 0, seen_hp: -1.0, was_wet: false, shown_dark: false }
    }
}

/// Une case d'eau.
fn water(world: &World, p: Vec3) -> bool {
    world.get(cell(p)).is_some_and(|(b, _)| b == WATER)
}

/// L'etat visible d'une hotaru-ika, quand il change : eteinte (`DARK`) ou luisante (0).
pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::HOTARU_IKA {
        return None;
    }
    let dark = m.swim.dark > 0;
    (dark != m.swim.shown_dark).then(|| {
        m.swim.shown_dark = dark;
        if dark {
            DARK
        } else {
            0
        }
    })
}

/// L'etat visible d'une hotaru-ika pour un nouveau venu.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::HOTARU_IKA && m.swim.shown_dark).then_some(DARK)
}

impl Server {
    /// Un tick de calmar : ses bras, sa nage ou sa fuite dans l'eau, sa chute et son etouffement dehors.
    pub(super) fn squid_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<u16>, bool)], acts: &mut Vec<Act>) {
        let (hw, h) = mk::size(m.kind);
        let k = if m.age < 0.0 { 0.5 } else { 1.0 };
        let wet = water(&self.world, m.pos + Vec3::Y * (h * k * 0.5));
        let s = &mut m.swim;
        if s.seen_hp < 0.0 {
            s.seen_hp = m.hp;
        }
        // Frappe : l'encre, la lueur eteinte, la fuite (le coup a deja note d'ou il venait).
        if m.hp < s.seen_hp {
            s.dark = DARK_TICKS;
            if m.slayer.is_some() {
                let glow = (m.kind == mk::HOTARU_IKA) as u8;
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos + Vec3::Y * 0.4), kind: shared::proto::sound::INK, pitch: glow }));
                m.panic = 5.0;
            }
        }
        s.dark = (s.dark - 1).max(0);
        // Les bras battent : un nouveau rythme une fois sur dix, a chaque tour.
        s.phase += s.rate;
        if s.phase > TAU {
            s.phase -= TAU;
            if self.rng.range(0, 10) == 0 {
                s.rate = 1.0 / (self.rng.d() + 1.0) * 0.2;
            }
        }
        m.panic = (m.panic - DT).max(0.0);
        if wet {
            s.air = MAX_AIR;
            if s.phase < PI {
                if s.phase / PI > 0.75 {
                    s.speed = 1.0;
                }
            } else {
                s.speed *= 0.9;
            }
            // L'agresseur, la ou il est (ou d'ou il a frappe), s'il est encore a moins de dix blocs.
            let from = m.slayer.and_then(|(who, _)| players.iter().find(|p| p.0 == who).map(|p| p.1)).unwrap_or(m.flee_from);
            let gap = m.pos - from;
            if m.panic > 0.0 && gap.length() < FLEE_RANGE {
                let d = gap.length();
                let mut away = gap.normalize_or_zero();
                let pace = 3.0 - ((d - 5.0) / 5.0).max(0.0);
                if pace > 0.0 {
                    away *= pace;
                }
                s.want = away / 20.0;
            } else if m.quiet > 100 {
                s.want = Vec3::ZERO;
            } else if self.rng.range(0, 50) == 0 || !s.was_wet || s.want == Vec3::ZERO {
                let a = self.rng.d() * TAU;
                s.want = Vec3::new(a.cos() * 0.2, -0.1 + self.rng.d() * 0.2, a.sin() * 0.2);
            }
            m.vel = s.want * s.speed * 20.0;
            if s.want.x.abs() + s.want.z.abs() > 1e-6 {
                let goal = s.want.x.atan2(s.want.z);
                let turn = (goal - m.yaw + PI).rem_euclid(TAU) - PI;
                m.yaw += turn * 0.1;
            }
        } else {
            // Dehors : il tombe, sans avancer.
            m.vel = Vec3::new(0.0, (m.vel.y - 1.6) * 0.98, 0.0);
            s.air -= 1;
            if s.air <= -20 {
                s.air = 0;
                m.hp -= 2.0;
                s.dark = DARK_TICKS;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        s.was_wet = wet;
        s.seen_hp = m.hp;
        let r = move_body(&self.world, &mut m.pos, &mut m.vel, hw * k, h * k, 0.0, DT);
        m.on_ground = r.on_ground;
    }

    /// Vitrine (EPICUBE_DEMO=mer) : un bassin creuse devant le joueur, deux ika et deux hotaru-ika dedans.
    pub(crate) fn demo_mer(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pool = x.abs() <= 5 && (3..=10).contains(&z);
                for dy in -7..30 {
                    let b = if dy >= 0 {
                        AIR
                    } else if pool && dy >= -5 {
                        WATER
                    } else {
                        STONE
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (kind, x, z) in [(mk::IKA, -2.0, 6.0), (mk::IKA, 2.5, 8.5), (mk::HOTARU_IKA, 0.5, 5.0), (mk::HOTARU_IKA, -3.0, 8.5)] {
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64 - 3.5, o[2] as f64 + z), 0.0, 10.0);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un bassin d'eau de 9 x 9, profond de cinq, sous la mer : fond et bords de pierre.
    pub(crate) fn pool(srv: &mut Server) -> Vec3 {
        let sea = shared::chunk::SEA;
        srv.world.ensure((0, 0));
        for y in sea - 7..=sea + 40 {
            for z in 0..16 {
                for x in 0..16 {
                    let inside = (4..=12).contains(&x) && (4..=12).contains(&z) && y > sea - 7 && y <= sea;
                    let b = if inside { WATER } else if y > sea { AIR } else { STONE };
                    srv.world.set([x, y, z], b, 0);
                }
            }
        }
        Vec3::new(8.5, (sea - 4) as f64, 8.5)
    }

    fn ika(srv: &Server) -> &Mob {
        srv.mobs.iter().find(|m| mk::aquatic(m.kind)).unwrap()
    }

    /// D9a : l'ika nage dans son bassin sans en sortir ; frappe, il crache son encre et fuit ; a l'air, il tient
    /// 300 ticks puis perd 2 points par seconde, et laisse son encre ; la hotaru-ika s'eteint cent ticks.
    #[test]
    fn the_squid_swims_flees_and_chokes_on_air() {
        let mut srv = Server::new(7, None);
        let at = pool(&mut srv);
        srv.spawn_mob(mk::IKA, at, 0.0, 10.0);
        let mut moved = 0.0;
        let mut last = at;
        for _ in 0..400 {
            srv.tick_mobs();
            let p = ika(&srv).pos;
            moved += p.distance(last);
            last = p;
            assert!(water(&srv.world, p + Vec3::Y * 0.4), "il reste dans l'eau : {p:?}");
        }
        assert!(moved > 4.0, "il nage : {moved}");
        assert_eq!(ika(&srv).hp, 10.0);
        // Un joueur dans l'eau le frappe : l'encre, puis la fuite.
        let (tx, rx) = mpsc::channel();
        let p = ika(&srv).pos;
        let mut cl = Client::new(tx, [p.x - 1.5, p.y, p.z]);
        cl.ready = true;
        cl.last_hit -= std::time::Duration::from_secs(2);
        srv.clients.insert(1, cl);
        let id = ika(&srv).id;
        srv.attack(1, id);
        assert!(ika(&srv).hp < 10.0);
        srv.tick_mobs();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::INK, pitch: 0, .. })));
        let me = Vec3::from(srv.clients[&1].pos);
        let d0 = ika(&srv).pos.distance(me);
        for _ in 0..30 {
            srv.tick_mobs();
        }
        assert!(ika(&srv).pos.distance(me) > d0 + 0.5, "il fuit");
        // Pose au sec : 300 ticks d'air, puis 2 points par seconde.
        srv.clients.clear();
        let hp = ika(&srv).hp;
        let dry = Vec3::new(8.5, (shared::chunk::SEA + 1) as f64, 1.5);
        srv.mobs.iter_mut().for_each(|m| m.pos = dry);
        for _ in 0..315 {
            srv.tick_mobs();
        }
        assert_eq!(ika(&srv).hp, hp, "il tient sur son air");
        for _ in 0..10 {
            srv.tick_mobs();
        }
        assert_eq!(ika(&srv).hp, hp - 2.0);
        for _ in 0..200 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| !mk::aquatic(m.kind)), "il meurt a l'air");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::INK_SAC));
        // La hotaru-ika s'eteint quand on la frappe, puis se rallume.
        srv.spawn_mob(mk::HOTARU_IKA, at, 0.0, 10.0);
        srv.tick_mobs();
        srv.mobs.iter_mut().for_each(|m| m.hp -= 1.0);
        srv.tick_mobs();
        assert_eq!(shown_state(ika(&srv)), Some(DARK));
        for _ in 0..DARK_TICKS {
            srv.tick_mobs();
        }
        assert_eq!(shown_state(ika(&srv)), None);
    }
}
