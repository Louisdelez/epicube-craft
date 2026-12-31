//! Le baku, la grande bete ancienne qui renifle et fouille la terre (Sniffer de Minecraft 26.3 : SnifferAi,
//! Sniffer.canDig, SnifferEggBlock) :
//! - 14 PV, 1,9 x 1,75, lent (0,1) ; les graines de kagaribibana l'attirent (a 1,25), le font s'accoupler et
//!   font grandir son petit ;
//! - adulte, a terre, hors de l'eau, sans laisse, sans panique, sans graine tenue ni partenaire : il cherche un
//!   coin de terre a 10 blocs alentour (terre, herbe, mousse, boue, racines boueuses, terre racineuse, terre
//!   grossiere, humus ; pas le mycelium), qu'il n'a pas deja fouille ; il y va, le museau (2,25 blocs devant lui)
//!   au-dessus, le renifle, le fouille, et en deterre une graine de kagaribibana ou une cosse d'utsubokazura, a
//!   chances egales ; puis il se releve, content, et ne cherche plus de 8 minutes ;
//! - il se souvient des 20 derniers coins qu'il a fouilles, et n'y revient pas ;
//! - deux baku ne font pas de petit : ils pondent un oeuf (l'objet), et 1 a 7 points d'experience ;
//! - l'oeuf pose se fend deux fois puis eclot en petit baku, qui grandit en 40 minutes : 20 minutes en tout, 10 sur
//!   la mousse (un tiers par degre, plus 0 a 15 secondes) ; il se reprend tel quel ;
//! - mort, il ne laisse rien ; 1 a 3 points d'experience.
use super::*;
use shared::blocks::BAKU_TAMAGO;
use shared::mobs::baku as st;

/// Les bruits du baku (`sound::BAKU`).
pub const S_SNIFF: u8 = 0;
pub const S_DIG: u8 = 1;
pub const S_FIND: u8 = 2;
pub const S_HAPPY: u8 = 3;
pub const S_LAY: u8 = 5;
pub const S_CRACK: u8 = 6;
pub const S_HATCH: u8 = 7;

/// Ce qu'il fait : rien, il va vers un coin de terre, il le renifle, il le fouille, il se releve.
const IDLE: u8 = 0;
const SEARCH: u8 = 1;
const SNIFF: u8 = 2;
const DIG: u8 = 3;
const RISE: u8 = 4;

/// Une fois sur 300 par tick, au repos, il se met a chercher.
const SEARCH_CHANCE: i32 = 300;
/// Il laisse tomber un coin qu'il n'a pas atteint en 15 secondes.
const SEARCH_TICKS: i32 = 300;
const SNIFF_TICKS: i32 = 80;
const DIG_TICKS: i32 = 120;
const RISE_TICKS: i32 = 40;
/// Apres une trouvaille : 8 minutes sans chercher.
pub(crate) const COOLDOWN: i32 = 9600;
/// Les coins dont il se souvient.
const EXPLORED: usize = 20;
/// Son museau, devant le centre de son corps.
const HEAD: f64 = 2.25;
/// Un degre de l'oeuf : 8 000 ticks, 4 000 sur la mousse, plus 0 a 300.
const EGG_STAGE: u64 = 8000;
const EGG_STAGE_MOSS: u64 = 4000;
/// Le petit baku grandit deux fois plus lentement que les autres.
pub(crate) const BABY_TIME: f64 = 2.0 * mk::BABY_TIME;

#[derive(Clone, Debug, Default)]
pub(crate) struct Baku {
    phase: u8,
    timer: i32,
    target: Option<[i32; 3]>,
    pub(crate) explored: Vec<[i32; 3]>,
    pub(crate) cooldown: i32,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Baku: target, explored);

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::BAKU).then(|| match m.baku.phase {
        SNIFF => st::SNIFFING,
        DIG => st::DIGGING,
        RISE => st::RISING,
        _ => 0,
    })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.baku.shown).then(|| {
        m.baku.shown = s;
        s
    })
}

/// La terre qu'un baku fouille (l'etiquette `sniffer_diggable_block`).
pub(crate) fn diggable(b: B) -> bool {
    matches!(b, GRASS | DIRT | MOSS | DORO | DORO_NE | HAIGOKE | NE_TSUCHI | ARETSUCHI | FUYODO)
}

/// Un coin a fouiller : de la terre, de l'air dessus.
fn dig_spot(world: &World, p: [i32; 3]) -> bool {
    world.get(p).is_some_and(|(b, _)| diggable(b)) && world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(b, _)| b == AIR)
}

impl Baku {
    /// Il cesse ce qu'il fait (une panique, une laisse, une graine tenue l'interrompent).
    pub(crate) fn stop(&mut self) {
        self.phase = IDLE;
        self.target = None;
    }

    fn remember(&mut self, p: [i32; 3]) {
        self.explored.push(p);
        if self.explored.len() > EXPLORED {
            self.explored.remove(0);
        }
    }
}

impl Server {
    /// Deux baku se sont accouples : l'un pond son oeuf, a terre (Sniffer.spawnChildFromBreeding).
    pub(super) fn baku_lays(&mut self, at: Vec3) {
        self.spawn_drop(at + Vec3::Y * 0.5, Vec3::ZERO, Stack::new(BAKU_TAMAGO as shared::items::Id, 1), 0.5);
        self.sound(cell(at), shared::proto::sound::BAKU, S_LAY);
    }

    /// Le delai d'un degre de l'oeuf : un tiers de 20 minutes, de 10 sur la mousse, plus 0 a 15 secondes.
    pub(crate) fn baku_egg_delay(&mut self, p: [i32; 3]) -> u64 {
        let moss = self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(b, _)| b == MOSS);
        (if moss { EGG_STAGE_MOSS } else { EGG_STAGE }) + self.rng.range(0, 301) as u64
    }

    /// Le tick au hasard d'un oeuf : il se planifie son prochain degre (s'il ne l'a deja).
    pub(crate) fn tick_baku_egg(&mut self, p: [i32; 3]) {
        let delay = shared::temps::conte(self.baku_egg_delay(p) as f64 * DT);
        if self.couve(p) >= delay {
            self.world.vecu.pontes.remove(&p);
            self.world.schedule(p, BAKU_TAMAGO, 1, 0);
        }
    }

    /// Un degre de l'oeuf : il se fend, ou eclot en petit baku.
    pub(crate) fn crack_baku_egg(&mut self, p: [i32; 3]) {
        let Some((BAKU_TAMAGO, m)) = self.world.get(p) else { return };
        let k = shared::blocks::baku_cracks(m);
        if k < 2 {
            self.world.set(p, BAKU_TAMAGO, k + 1);
            self.sound(p, shared::proto::sound::BAKU, S_CRACK);
            self.tick_baku_egg(p);
            return;
        }
        self.world.set(p, AIR, 0);
        self.sound(p, shared::proto::sound::BAKU, S_HATCH);
        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        self.spawn_mob(mk::BAKU, at, -BABY_TIME, mk::max_hp(mk::BAKU));
    }

    /// EPICUBE_DEMO=baku : un pre de terre et de mousse devant le joueur ; un baku debout, un autre qui fouille, un
    /// petit ; trois oeufs, entier, fendu, fendu deux fois.
    pub(crate) fn demo_baku(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=16 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if (x + z).rem_euclid(5) == 0 => MOSS,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        for (k, x) in [6, 7, 8].into_iter().enumerate() {
            self.world.set([o[0] + x, o[1], o[2] + 4], BAKU_TAMAGO, k as u8);
        }
        self.world.updates.clear();
        for (x, z, digging, baby) in [(-3.0, 8.0, false, false), (3.5, 8.5, true, false), (0.0, 5.0, false, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::BAKU, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if baby { -BABY_TIME } else { 0.0 }, 14.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = if digging { std::f64::consts::PI * 0.8 } else { std::f64::consts::PI * 1.2 };
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
                m.baku.cooldown = i32::MAX;
                if digging {
                    m.baku.phase = DIG;
                    m.baku.timer = i32::MAX;
                    let ahead = m.pos + Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()) * HEAD;
                    m.baku.target = Some([ahead.x.floor() as i32, o[1] - 1, ahead.z.floor() as i32]);
                }
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de baku ; `busy` : un partenaire, une graine tenue.
    pub(super) fn baku_step(&mut self, m: &mut Mob, speed: f64, paths: &mut u32, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        m.baku.cooldown = (m.baku.cooldown - 1).max(0);
        let wet = self.srv.world.get(cell(m.pos + Vec3::Y * 0.2)).is_some_and(|(b, _)| b == WATER);
        if m.age < 0.0 || wet || busy || m.leash.head.is_some() || (!m.on_ground && m.baku.phase <= SEARCH) {
            m.baku.stop();
            return None;
        }
        let target = m.baku.target.unwrap_or([0; 3]);
        let goal = Vec3::new(target[0] as f64 + 0.5, target[1] as f64 + 1.0, target[2] as f64 + 0.5);
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let face = Some(flat.normalize_or_zero()).filter(|d| d.length_squared() > 0.0);
        match m.baku.phase {
            SEARCH => {
                m.baku.timer -= 1;
                if m.baku.timer % 40 == 20 {
                    self.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_BAKU_CHERCHE);
                }
                if m.baku.timer <= 0 || !dig_spot(&self.srv.world, target) {
                    m.baku.stop();
                    return None;
                }
                // Le museau au-dessus du coin : il le renifle.
                if flat.length() <= HEAD + 0.3 {
                    m.baku.phase = SNIFF;
                    m.baku.timer = SNIFF_TICKS;
                    self.sound(cell(m.pos), shared::proto::sound::BAKU, S_SNIFF);
                    return Some((Vec3::ZERO, face));
                }
                let stand = goal - flat.normalize_or_zero() * HEAD;
                Some((steer(&self.srv.world, m, stand, speed, self.srv.rules.difficulty, &mut self.rng, paths), face))
            }
            SNIFF => {
                m.baku.timer -= 1;
                if m.baku.timer <= 0 {
                    m.baku.phase = DIG;
                    m.baku.timer = DIG_TICKS;
                    self.sound(cell(m.pos), shared::proto::sound::BAKU, S_DIG);
                }
                Some((Vec3::ZERO, face))
            }
            DIG => {
                m.baku.timer -= 1;
                if m.baku.timer % 40 == 20 {
                    self.sound(target, shared::proto::sound::BAKU, S_DIG);
                }
                if m.baku.timer <= 0 {
                    // La terre est toujours la, et neuve pour lui : une graine ancienne.
                    if dig_spot(&self.srv.world, target) && !m.baku.explored.contains(&target) {
                        let seed = if self.rng.chance(0.5) { items::KAGARI_TANE } else { items::UTSUBO_SAYA };
                        self.spawn_drop(goal + Vec3::Y * 0.1, Vec3::Y * 2.0 - flat.normalize_or_zero(), Stack::new(seed, 1), 0.5);
                        self.sound(target, shared::proto::sound::BAKU, S_FIND);
                        m.baku.remember(target);
                        m.baku.cooldown = COOLDOWN;
                    }
                    m.baku.phase = RISE;
                    m.baku.timer = RISE_TICKS;
                    self.sound(cell(m.pos), shared::proto::sound::BAKU, S_HAPPY);
                }
                Some((Vec3::ZERO, face))
            }
            RISE => {
                m.baku.timer -= 1;
                if m.baku.timer <= 0 {
                    m.baku.stop();
                }
                Some((Vec3::ZERO, face))
            }
            _ => {
                if m.baku.cooldown > 0 || self.rng.range(0, SEARCH_CHANCE) != 0 {
                    return None;
                }
                m.baku.target = self.dig_target(m);
                if m.baku.target.is_some() {
                    m.baku.phase = SEARCH;
                    m.baku.timer = SEARCH_TICKS;
                    // Il hume l'air : un coin a fouiller.
                    self.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_BAKU_HUME);
                }
                None
            }
        }
    }

    /// Un coin de terre a 10 blocs alentour, qu'il n'a pas encore fouille.
    fn dig_target(&mut self, m: &Mob) -> Option<[i32; 3]> {
        let c = cell(m.pos);
        for _ in 0..10 {
            let (dx, dz) = (self.rng.range(-10, 11), self.rng.range(-10, 11));
            for dy in (-4..=2).rev() {
                let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                if dig_spot(&self.srv.world, p) && !m.baku.explored.contains(&p) {
                    return Some(p);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meadow() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -16..=16 {
            for dx in -16..=16 {
                srv.world.set([8 + dx, 299, 8 + dz], GRASS, 0);
                for dy in 0..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn still(srv: &mut Server, id: u32) -> &mut Mob {
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.wander = Vec3::ZERO;
        m.timer = 1e9;
        m
    }

    /// D9l : il cherche un coin de terre, le renifle, le fouille et en deterre une graine ; puis 8 minutes de repos,
    /// et il ne revient pas au meme coin.
    #[test]
    fn a_baku_digs_up_a_seed() {
        let (mut srv, at) = meadow();
        let id = srv.next_drop;
        srv.spawn_mob(mk::BAKU, at, 0.0, 14.0);
        still(&mut srv, id);
        let mut dug = false;
        let mut seen = 0;
        for _ in 0..6000 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            seen |= m.baku.shown;
            if !m.baku.explored.is_empty() {
                dug = true;
                break;
            }
        }
        assert!(dug, "il a fouille");
        assert_eq!(seen & (st::SNIFFING | st::DIGGING), st::SNIFFING | st::DIGGING, "on l'a vu renifler et fouiller");
        assert!(srv.drops.iter().any(|d| matches!(d.stack.id, items::KAGARI_TANE | items::UTSUBO_SAYA)), "une graine ancienne");
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.baku.cooldown > COOLDOWN - 10, "le repos de 8 minutes");
        // Un coin deja fouille ne se fouille plus.
        let p = m.baku.explored[0];
        assert!(dig_spot(&srv.world, p));
        let mut b = Baku::default();
        for k in 0..25 {
            b.remember([k, 0, 0]);
        }
        assert_eq!(b.explored.len(), EXPLORED);
        assert_eq!(b.explored[0], [5, 0, 0], "les plus anciens s'oublient");
        assert!(diggable(MOSS) && diggable(FUYODO) && !diggable(KINSHI) && !diggable(SAND));
    }

    /// D9l : deux baku pondent un oeuf ; il se fend deux fois (plus vite sur la mousse) puis eclot en petit.
    #[test]
    fn eggs_are_laid_crack_and_hatch() {
        let (mut srv, at) = meadow();
        for dx in [0.0, 1.2] {
            let id = srv.next_drop;
            srv.spawn_mob(mk::BAKU, at + Vec3::X * dx, 0.0, 14.0);
            still(&mut srv, id).love = mk::LOVE_TIME;
        }
        for _ in 0..5 {
            srv.tick_mobs();
            srv.breed_cycle();
        }
        assert!(srv.drops.iter().any(|d| d.stack == Stack::new(BAKU_TAMAGO as shared::items::Id, 1)), "un oeuf pondu");
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::BAKU).count(), 2, "pas de petit");

        let c = [8, 300, 8];
        srv.world.set(c, BAKU_TAMAGO, 0);
        let d = srv.baku_egg_delay(c);
        assert!((8000..=8300).contains(&d), "{d}");
        srv.world.set([8, 299, 8], MOSS, 0);
        let d = srv.baku_egg_delay(c);
        assert!((4000..=4300).contains(&d), "sur la mousse : {d}");
        srv.crack_baku_egg(c);
        assert_eq!(srv.world.get(c), Some((BAKU_TAMAGO, 1)));
        srv.crack_baku_egg(c);
        assert_eq!(srv.world.get(c), Some((BAKU_TAMAGO, 2)));
        let before = srv.mobs.len();
        srv.crack_baku_egg(c);
        assert_eq!(srv.world.get(c).map(|x| x.0), Some(AIR));
        assert_eq!(srv.mobs.len(), before + 1);
        let baby = srv.mobs.last().unwrap();
        assert!(baby.kind == mk::BAKU && (baby.age + BABY_TIME).abs() < 1e-9, "un petit qui grandit en 40 minutes");
        let mut rng = Rng::new(3);
        assert_eq!(shared::items::drops(BAKU_TAMAGO, 2, &mut rng), vec![Stack::new(BAKU_TAMAGO as shared::items::Id, 1)], "il se reprend");
    }
}
