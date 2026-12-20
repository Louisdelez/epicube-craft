//! Le wanyudo, la roue enflammee des forteresses de Yomi (le blaze de Minecraft 26.3 : Blaze, BlazeAttackGoal,
//! SmallFireball) :
//! - 20 PV, 6 au contact, 0,23 de vitesse, 48 blocs de suivi ; ni le feu ni la lave ne le blessent ; l'eau et la
//!   pluie le blessent d'un point par demi-seconde ; la boule de neige, de 3 ;
//! - il marche, mais tombe lentement (sa chute perd 40 % par tick) ; toutes les 5 s il se choisit un ecart de hauteur
//!   (0,5 + 3 x une gaussienne), et tant que les yeux de sa cible sont plus haut que les siens plus cet ecart, il
//!   monte (vers 0,3 bloc par tick) ;
//! - a moins de 2 blocs de sa cible, en vue, il frappe une fois par seconde et va sur elle ; en vue a portee de
//!   suivi, il s'embrase 3 s, crache trois petites boules de feu a 0,3 s d'ecart, puis se repose 5 s ; perdue de vue
//!   depuis moins de 5 ticks, il va vers elle ;
//! - la petite boule part du milieu de son corps, un demi-bloc plus haut, a 0,1 bloc par tick, prend 0,1 d'elan par
//!   tick et en perd 5 % ; son jeu grandit avec la racine de la distance ; elle blesse de 5 et met le feu 5 s (pas a
//!   qui ne craint pas le feu) ; contre un bloc, elle allume un feu si les creatures touchent au monde ;
//! - tue par un joueur, il laisse 0 a 1 cristal de braise (plus 0 a 1 par niveau de Butin) ; 10 d'experience ;
//! - il nait dans les pieces des forteresses (10, par deux ou trois), a toute lumiere.
use super::*;

/// La hauteur de ses yeux.
const EYE: f64 = 1.53;
/// L'elan de sa montee : vers 0,3 bloc par tick, de 30 % par tick.
const RISE: f64 = 6.0;
/// Le jeu de son tir, par racine de bloc.
const SPREAD: f64 = 2.297 * 0.5;

/// L'etat d'un wanyudo : sa salve (BlazeAttackGoal), son ecart de hauteur, et s'il est embrase.
#[derive(Clone, Copy, Default)]
pub(crate) struct Wanyudo {
    step: i32,
    time: i32,
    last_seen: i32,
    offset: f64,
    offset_t: i32,
    pub(crate) charged: bool,
    shown: i16,
}

/// Son etat visible : 1 quand il est embrase.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::BRAISIER && m.wanyudo.charged).then_some(1)
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::BRAISIER {
        return None;
    }
    let s = shown_state(m).unwrap_or(0);
    (s != m.wanyudo.shown).then(|| {
        m.wanyudo.shown = s;
        s
    })
}

/// Ce qu'il laisse, tue par un joueur : 0 a 1 baton de braise, plus 0 a 1 par niveau de Butin.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if !by_player {
        return Vec::new();
    }
    let n = rng.range(0, 2) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    (n > 0).then(|| Stack::new(items::HONOO_BO, n as u8)).into_iter().collect()
}

/// Une gaussienne (Box-Muller).
fn gauss(rng: &mut Rng) -> f64 {
    let u = rng.d().max(1e-12);
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * rng.d()).cos()
}

impl Server {
    /// Une petite boule de feu de wanyudo.
    pub(super) fn wanyudo_ember(&mut self, pos: Vec3, vel: Vec3, by: u32) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind: 1 }, None);
        let tireur = self.auteur(by);
        self.projs.push(Proj { id, pos, vel, age: 0.0, kind: 1, dmg: 5.0, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(by), tireur });
    }
}

impl crate::tour::Tour<'_> {
    /// Chaque tick : son ecart de hauteur, et sa montee vers les yeux de sa cible (Blaze.customServerAiStep).
    pub(super) fn wanyudo_rise(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)]) {
        m.wanyudo.offset_t -= 1;
        if m.wanyudo.offset_t <= 0 {
            m.wanyudo.offset_t = 100;
            m.wanyudo.offset = 0.5 + gauss(&mut self.rng) * 3.0;
        }
        let prey = m.target.and_then(|t| players.iter().find(|p| p.0 == t && !p.3));
        if prey.is_some_and(|p| p.1.y + 1.62 > m.pos.y + EYE + m.wanyudo.offset) {
            m.vel.y += (RISE - m.vel.y) * 0.3;
        }
        if prey.is_none() {
            (m.wanyudo.step, m.wanyudo.last_seen, m.wanyudo.charged) = (0, 0, false);
        }
    }

    /// Son combat (BlazeAttackGoal) : au contact il frappe, en vue il tire ses salves ; renvoie ou il veut aller.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn wanyudo_fight(&mut self, m: &mut Mob, pid: u32, at: Vec3, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Vec3 {
        m.wanyudo.time -= 1;
        let seen = shared::path::sees(&self.srv.world, m.pos + Vec3::Y * EYE, at + Vec3::Y * 1.62);
        m.wanyudo.last_seen = if seen { 0 } else { m.wanyudo.last_seen + 1 };
        let d = at.distance(m.pos);
        let toward = |t: &mut crate::tour::Tour, m: &mut Mob, paths: &mut u32| steer(&t.srv.world, m, at, speed, difficulty, &mut t.rng, paths);
        if d < 2.0 {
            if !seen {
                return toward(self, m, paths);
            }
            if m.wanyudo.time <= 0 {
                m.wanyudo.time = 20;
                let knock = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).normalize_or_zero() * 7.0 + Vec3::Y * 4.5;
                acts.push(Act::Hurt(pid, mk::melee(mk::BRAISIER), knock, m.id));
            }
            return toward(self, m, paths);
        }
        if d < m.follow_range() && seen {
            if m.wanyudo.time <= 0 {
                let w = &mut m.wanyudo;
                w.step += 1;
                if w.step == 1 {
                    w.time = 60;
                    w.charged = true;
                    self.sound(cell(m.pos), shared::proto::sound::WANYUDO, 0);
                } else if w.step <= 4 {
                    w.time = 6;
                } else {
                    w.time = 100;
                    w.step = 0;
                    w.charged = false;
                }
                if m.wanyudo.step > 1 {
                    let h = m.dims().1;
                    let mid = m.pos.y + h * 0.5;
                    let spread = d.sqrt() * SPREAD;
                    let mut tri = |mean: f64| mean + spread * (self.rng.d() - self.rng.d());
                    let dir = Vec3::new(tri(at.x - m.pos.x), at.y + 0.9 - mid, tri(at.z - m.pos.z)).normalize_or_zero();
                    acts.push(Act::Ember(Vec3::new(m.pos.x, mid + 0.5, m.pos.z), dir * okubi::ACCEL, m.id));
                    self.sound(cell(m.pos), shared::proto::sound::WANYUDO, 1);
                }
            }
            return Vec3::ZERO;
        }
        if m.wanyudo.last_seen < 5 {
            return toward(self, m, paths);
        }
        Vec3::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn tick(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_projs();
        }
    }

    /// D12d : le wanyudo s'embrase 3 s, crache trois boules a 6 ticks d'ecart, se repose 5 s ; il monte vers les yeux
    /// de qui est plus haut, retombe lentement ; ses boules accelerent, brulent, et epargnent qui ne craint pas le feu.
    #[test]
    fn the_wanyudo_charges_volleys_and_floats() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        assert_eq!((mk::max_hp(mk::BRAISIER), mk::melee(mk::BRAISIER), mk::follow_range(mk::BRAISIER)), (20.0, 6.0, 48.0));
        // Il retombe lentement : moins de 2,5 blocs par seconde.
        let id = srv.next_drop;
        srv.spawn_mob(mk::BRAISIER, Vec3::new(8.5, y + 12.0, 8.5), 0.0, 20.0);
        let mut fall = 0.0f64;
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
            fall = fall.min(srv.mobs.iter().find(|m| m.id == id).unwrap().vel.y);
        }
        assert!(fall > -2.6 && fall < -1.5, "{fall}");
        srv.mobs.clear();
        // Un joueur a 12 blocs, sur une tour : le wanyudo monte, s'embrase et tire ses salves.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y + 6.0, 20.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        for dz in 19..=21 {
            for dx in 7..=9 {
                for dy in 0..6 {
                    srv.world.set([dx, y as i32 + dy, dz], STONE, 0);
                }
            }
        }
        let id = srv.next_drop;
        srv.spawn_mob(mk::BRAISIER, Vec3::new(8.5, y, 8.5), 0.0, 20.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().target = Some(1);
        let (mut shots, mut lit, mut top) = (Vec::new(), None, y);
        for t in 0..260 {
            let before: Vec<u32> = srv.projs.iter().map(|p| p.id).collect();
            srv.tick += 1;
            srv.tick_mobs();
            srv.clients.get_mut(&1).unwrap().hp = 20.0;
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            top = top.max(m.pos.y);
            if m.wanyudo.charged && lit.is_none() {
                lit = Some(t);
            }
            for p in srv.projs.iter().filter(|p| p.kind == 1 && !before.contains(&p.id)) {
                assert!((p.vel.length() - 2.0).abs() < 1e-6 && p.by == Some(id));
                shots.push(t);
            }
            srv.projs.clear();
        }
        let lit = lit.expect("il s'embrase");
        assert!(shots.len() >= 3, "{shots:?}");
        assert_eq!(shots[0] - lit, 60, "trois secondes d'embrasement : {lit} {shots:?}");
        assert_eq!((shots[1] - shots[0], shots[2] - shots[1]), (6, 6), "{shots:?}");
        if shots.len() > 3 {
            assert!(shots[3] - shots[2] >= 100, "cinq secondes de repos : {shots:?}");
        }
        assert!(top > y + 2.0, "il monte vers sa cible : {}", top - y);
        // La petite boule accelere, blesse de 5 et brule ; elle epargne le gaki, qui ne craint pas le feu.
        srv.mobs.clear();
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 20.5];
        for dz in 19..=21 {
            for dx in 7..=9 {
                for dy in 0..6 {
                    srv.world.set([dx, y as i32 + dy, dz], AIR, 0);
                }
            }
        }
        srv.wanyudo_ember(Vec3::new(8.5, y + 0.9, 10.5), Vec3::Z * 2.0, 999);
        let mut speed = 0.0f64;
        for _ in 0..30 {
            tick(&mut srv, 1);
            speed = speed.max(srv.projs.first().map_or(0.0, |p| p.vel.length()));
            if srv.projs.is_empty() {
                break;
            }
        }
        assert!(speed > 10.0, "elle accelere : {speed}");
        assert!(srv.clients[&1].hp < 20.0 && srv.clients[&1].fire > 0, "elle blesse et brule");
        let g = srv.next_drop;
        srv.spawn_mob(mk::GAKI, Vec3::new(8.5, y, 14.5), 0.0, 20.0);
        srv.wanyudo_ember(Vec3::new(8.5, y + 0.9, 10.5), Vec3::Z * 2.0, 999);
        tick(&mut srv, 30);
        let gaki = srv.mobs.iter().find(|m| m.id == g).unwrap();
        assert_eq!((gaki.hp, gaki.fire), (20.0, 0));
        // Butin : rien sans joueur ; au plus un cristal, plus le Butin.
        let mut rng = Rng::new(9);
        assert!(loot(false, 3, &mut rng).is_empty());
        assert!((0..200).all(|_| loot(true, 0, &mut rng).iter().all(|s| s.id == items::HONOO_BO && s.n <= 1)));
    }
}
