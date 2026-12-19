//! Le senzankō, le petit animal cuirasse des terres seches (Armadillo de Minecraft 26.3 : ArmadilloAi,
//! Armadillo.shouldHideInShell, Armadillo.hurtServer) :
//! - 12 PV, 0,7 x 0,65, vitesse 0,14 ; l'oeil de tsuchigumo l'attire (a 1,25), le fait s'accoupler et fait grandir
//!   son petit ;
//! - il se roule en boule quand on le frappe, quand un mort-vivant (oni, samourai squelette, hone-uma, kusare-uma)
//!   approche, ou un joueur qui court ou chevauche, dans sa boite grandie de 7 blocs en largeur et de 2 en hauteur ;
//!   pas dans l'eau, en l'air, en feu ni en laisse ; il se deroule apres 3 secondes sans menace, et tout de suite
//!   dans l'eau, dans le feu ou en laisse ;
//! - roule, il ne bouge plus et ne prend que la moitie des degats, moins un ;
//! - adulte, il perd une ecaille toutes les 5 a 10 minutes ;
//! - il nait dans les terres seches, a la lumiere, par 1 ou 2 ;
//! - mort, il ne laisse rien ; 1 a 3 points d'experience.
use super::*;
use shared::mobs::senzanko as st;

/// Les bruits du senzankō (`sound::SENZANKO`).
pub const S_ROLL: u8 = 0;
pub const S_UNROLL: u8 = 1;
pub const S_SCUTE: u8 = 2;

/// 3 secondes sans menace avant de se derouler.
const CALM_TICKS: i32 = 60;
/// Une ecaille toutes les 6 000 a 12 000 ticks.
const SCUTE_MIN: i32 = 6000;
const SCUTE_MAX: i32 = 12000;

#[derive(Clone, Debug, Default)]
pub(crate) struct Senzanko {
    pub(crate) rolled: bool,
    calm: i32,
    pub(crate) scute: i32,
    pub(crate) shown: i16,
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::SENZANKO).then(|| if m.senzanko.rolled { st::ROLLED } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.senzanko.shown).then(|| {
        m.senzanko.shown = s;
        s
    })
}

/// Les morts-vivants qui le font se rouler.
fn undead(kind: shared::mobs::Espece) -> bool {
    mk::bone_kind(kind) || matches!(kind, mk::ZOMBIE | mk::SUNA_ONI | mk::FUNAYUREI | mk::HONE_UMA | mk::KUSARE_UMA | mk::MIIRA_RAKUDA | mk::GAKI)
}

/// Les degats qu'il prend : roule, la moitie, moins un.
pub(crate) fn shell(m: &Mob, d: f64) -> f64 {
    if m.kind == mk::SENZANKO && m.senzanko.rolled {
        ((d - 1.0) / 2.0).max(0.0)
    } else {
        d
    }
}

fn in_water(world: &World, m: &Mob) -> bool {
    world.water(cell(m.pos + Vec3::Y * 0.2))
}

/// Il peut se rouler : a terre, au sec, pas en feu, pas en laisse.
fn can_roll(world: &World, m: &Mob) -> bool {
    m.on_ground && !in_water(world, m) && m.fire <= 0 && m.leash.head.is_none()
}

/// Frappe, il se roule au lieu de fuir, s'il le peut.
pub(super) fn rolls_instead(world: &World, m: &mut Mob) -> bool {
    if m.kind != mk::SENZANKO || !can_roll(world, m) {
        return false;
    }
    m.senzanko.rolled = true;
    m.senzanko.calm = 0;
    m.panic = 0.0;
    true
}

impl Server {
    /// EPICUBE_DEMO=senzanko : un coin de terre seche devant le joueur ; deux senzankō, l'un roule en boule, un
    /// petit ; des ecailles a terre.
    pub(crate) fn demo_senzanko(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if (x * 3 + z).rem_euclid(4) == 0 => AKASUNA,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, rolled, baby) in [(-1.2, 3.5, false, false), (1.2, 3.5, true, false), (0.0, 2.5, false, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::SENZANKO, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 12.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI * 1.1;
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
                m.senzanko.rolled = rolled;
                m.senzanko.calm = i32::MIN / 2;
                m.senzanko.scute = i32::MAX;
            }
        }
    }
}

impl Server {
    /// EPICUBE_DEMO=yoroi : le coin de terre seche ; trois okami apprivoises assis, en armure d'okami intacte, fendue,
    /// tres fendue ; un senzankō et ses ecailles.
    pub(crate) fn demo_yoroi(&mut self) {
        self.demo_senzanko();
        self.mobs.retain(|m| m.kind != mk::SENZANKO || m.age < 0.0);
        let o = [self.spawn[0].floor() as f64, self.spawn[1].floor() as f64, self.spawn[2].floor() as f64];
        for (x, dur) in [(-1.6, 64), (0.0, 40), (1.6, 12)] {
            let id = self.next_drop;
            self.spawn_mob(mk::OKAMI, Vec3::new(o[0] + x + 0.5, o[1], o[2] + 4.0), 0.0, 40.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.owner = Some("*".to_string());
                m.pet.sitting = true;
                m.pet.kept = true;
                m.pet.collar = 14;
                m.pet.yoroi = Some(Stack { dur, ..Stack::new(items::OKAMI_YOROI, 1) });
                m.yaw = std::f64::consts::PI;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de senzankō : ses ecailles, la menace, sa boule. `bodies` : les creatures alentour.
    pub(super) fn senzanko_step(&mut self, m: &mut Mob, bodies: &[(shared::mobs::Espece, Vec3)]) -> Option<(Vec3, Option<Vec3>)> {
        // Adulte, il perd une ecaille de temps en temps.
        if m.age >= 0.0 {
            if m.senzanko.scute <= 0 {
                m.senzanko.scute = self.rng.range(SCUTE_MIN, SCUTE_MAX + 1);
            } else {
                m.senzanko.scute -= 1;
                if m.senzanko.scute == 0 {
                    self.spawn_drop(m.pos + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(items::SENZANKO_UROKO, 1), 0.5);
                    self.sound(cell(m.pos), shared::proto::sound::SENZANKO, S_SCUTE);
                }
            }
        }
        let (hw, h) = m.dims();
        let near = |p: Vec3| (p.x - m.pos.x).abs() <= hw + 7.0 && (p.z - m.pos.z).abs() <= hw + 7.0 && p.y >= m.pos.y - 2.0 && p.y <= m.pos.y + h + 2.0;
        let threat = bodies.iter().any(|(k, p)| undead(*k) && near(*p))
            || self.srv.clients.values().any(|c| c.ready && !c.dead && c.dim == self.srv.dim && c.mode != shared::rules::SPECTATOR && (c.sprinting || c.riding.is_some()) && near(Vec3::from(c.pos)));
        if m.senzanko.rolled {
            if !can_roll(&self.srv.world, m) && (m.on_ground || in_water(&self.srv.world, m)) {
                m.senzanko.rolled = false;
            } else if threat {
                m.senzanko.calm = 0;
            } else {
                m.senzanko.calm += 1;
                if m.senzanko.calm >= CALM_TICKS {
                    m.senzanko.rolled = false;
                }
            }
            if !m.senzanko.rolled {
                self.sound(cell(m.pos), shared::proto::sound::SENZANKO, S_UNROLL);
                return None;
            }
            return Some((Vec3::ZERO, None));
        }
        if threat && can_roll(&self.srv.world, m) {
            m.senzanko.rolled = true;
            m.senzanko.calm = 0;
            self.sound(cell(m.pos), shared::proto::sound::SENZANKO, S_ROLL);
            return Some((Vec3::ZERO, None));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn field() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 299, 8 + dz], GRASS, 0);
                for dy in 0..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn calm(srv: &mut Server, id: u32) -> &mut Mob {
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.wander = Vec3::ZERO;
        m.timer = 1e9;
        m
    }

    /// D9m : un oni approche, il se roule ; il ne prend plus que la moitie des degats moins un ; 3 secondes apres le
    /// depart de l'oni, il se deroule. Un joueur qui court le fait se rouler, pas un joueur qui marche.
    #[test]
    fn it_rolls_up_and_unrolls() {
        let (mut srv, at) = field();
        let id = srv.next_drop;
        srv.spawn_mob(mk::SENZANKO, at, 0.0, 12.0);
        calm(&mut srv, id);
        for _ in 0..10 {
            srv.tick_mobs();
        }
        assert!(!srv.mobs.iter().find(|m| m.id == id).unwrap().senzanko.rolled);
        let oni = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, at + Vec3::new(6.0, 0.0, 0.0), 0.0, 20.0);
        srv.tick_mobs();
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.senzanko.rolled, "l'oni le fait se rouler");
        assert_eq!(m.senzanko.shown, st::ROLLED);
        assert_eq!(shell(m, 9.0), 4.0, "la moitie, moins un");
        assert_eq!(shell(m, 0.5), 0.0);
        srv.mobs.retain(|m| m.id != oni);
        for _ in 0..(CALM_TICKS - 1) {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().senzanko.rolled, "pas avant 3 secondes");
        srv.tick_mobs();
        assert!(!srv.mobs.iter().find(|m| m.id == id).unwrap().senzanko.rolled, "deroule");

        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 4.0, at.y, at.z]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        srv.tick_mobs();
        assert!(!srv.mobs.iter().find(|m| m.id == id).unwrap().senzanko.rolled, "un joueur qui marche");
        srv.clients.get_mut(&1).unwrap().sprinting = true;
        srv.tick_mobs();
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().senzanko.rolled, "un joueur qui court");
    }

    /// D9m : frappe, il se roule au lieu de fuir ; adulte, il perd une ecaille ; pas le petit.
    #[test]
    fn struck_it_rolls_and_sheds_scutes() {
        let (mut srv, at) = field();
        let id = srv.next_drop;
        srv.spawn_mob(mk::SENZANKO, at, 0.0, 12.0);
        let baby = srv.next_drop;
        srv.spawn_mob(mk::SENZANKO, at + Vec3::new(0.0, 0.0, 3.0), -mk::BABY_TIME, 12.0);
        for k in [id, baby] {
            calm(&mut srv, k);
        }
        for _ in 0..3 {
            srv.tick_mobs();
        }
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        assert!((SCUTE_MIN..=SCUTE_MAX).contains(&(m.senzanko.scute + 2)));
        m.senzanko.scute = 2;
        srv.mobs.iter_mut().find(|m| m.id == baby).unwrap().senzanko.scute = 2;
        for _ in 0..3 {
            srv.tick_mobs();
        }
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::SENZANKO_UROKO).count(), 1, "une ecaille, pas du petit");
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.panic = 4.0;
        srv.tick_mobs();
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.senzanko.rolled && m.panic <= 0.0, "roule au lieu de fuir");
    }
}
