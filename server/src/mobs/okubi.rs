//! L'okubi, la tete geante qui flotte dans Yomi (le ghast de Minecraft 26.3 : Ghast, LargeFireball) :
//! - 10 PV, 4 x 4 x 4, 100 blocs de suivi ; le feu et la lave ne le blessent pas ;
//! - il flotte au hasard (RandomFloatAroundGoal) : un point a 16 blocs au plus sur chaque axe, rechoisi une fois
//!   atteint (a moins d'un bloc), trop loin (plus de 60) ou barre ; toutes les 2 a 6 ticks, un elan de 0,1 bloc par
//!   tick vers lui si la voie est libre (GhastMoveControl) ; l'air le freine de 9 % par tick ;
//! - il prend pour cible le joueur le plus proche qu'il voit, a 4 blocs de hauteur au plus du sien, et le garde a
//!   portee tant qu'il ne l'a pas perdu de vue trois secondes ; il le regarde a 64 blocs, sinon il regarde ou il va ;
//! - a 64 blocs, en vue, il se charge : au dixieme tick il gemit (la bouche s'ouvre), au vingtieme il crache une grosse
//!   boule de feu depuis quatre blocs devant lui, puis attend deux secondes ;
//! - la boule va droit, prend 0,1 bloc par tick d'elan dans sa direction a chaque tick et en perd 5 % ; elle blesse de
//!   6 ce qu'elle touche puis explose (puissance 1, du feu si les creatures touchent au monde). Un coup de joueur la
//!   renvoie ou il regarde, a un bloc par tick, et elle devient la sienne : renvoyee sur un okubi, elle le tue ;
//! - il laisse 0 a 2 poudres de lanterne et 0 a 1 larme d'okubi (plus 0 a Butin chacune) ; 5 points d'experience ;
//! - il nait dans les landes de braise et la vallee des ames (50, par quatre) et les coulees de basalte (40, seul),
//!   une fois sur vingt seulement, a toute lumiere.
use super::*;

/// Le genre de sa boule de feu (un projectile).
pub(crate) const FIREBALL: shared::mobs::Espece = 13;
/// La puissance de l'explosion.
pub(crate) const POWER: f64 = 1.0;
/// Ce que blesse la boule de feu, de plein fouet.
pub(crate) const HIT: f64 = 6.0;
/// Renvoyee sur un okubi par un joueur : de quoi le tuer (Ghast.hurtServer, isReflectedFireball).
pub(crate) const RETURNED: f64 = 1000.0;
/// L'elan de la boule (0,1 bloc par tick, en blocs par seconde) et son inertie par tick.
pub(crate) const ACCEL: f64 = 2.0;
pub(crate) const INERTIA: f64 = 0.95;
/// Sa portee de tir, et le jeu de sa flanerie.
const SHOOT_RANGE: f64 = 64.0;
const ROAM: f64 = 16.0;
/// La portee du bras qui renvoie une boule.
pub(crate) const REACH: f64 = 3.0;
/// La hauteur de son oeil.
const EYE: f64 = 2.6;

/// L'etat d'un okubi : sa charge (de -40 a 20), sa flanerie.
#[derive(Clone, Copy, Default)]
pub(crate) struct Okubi {
    pub(crate) charge: i32,
    float: i32,
    wanted: Option<Vec3>,
    shown: i16,
}
crate::coutures::suit!(Okubi: wanted);

/// Son etat visible : 1 quand il va cracher (la bouche ouverte).
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::OKUBI && m.okubi.charge > 10).then_some(1)
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::OKUBI {
        return None;
    }
    let s = shown_state(m).unwrap_or(0);
    (s != m.okubi.shown).then(|| {
        m.okubi.shown = s;
        s
    })
}

/// Ce qu'il laisse : 0 a 2 poudres de lanterne, 0 a 1 larme, plus 0 a Butin chacune.
pub(crate) fn loot(looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let mut out = Vec::new();
    for (id, hi) in [(items::SPORE, 2), (items::YUREI_TEAR, 1)] {
        let n = rng.range(0, hi + 1) + rng.range(0, looting + 1);
        if n > 0 {
            out.push(Stack::new(id, n as u8));
        }
    }
    out
}

impl Server {
    /// La voie est-elle libre, bloc a bloc, jusqu'a son but ?
    fn okubi_can_reach(&self, from: Vec3, hw: f64, h: f64, dir: Vec3, steps: i32) -> bool {
        let mut p = from;
        for _ in 1..steps.min(64) {
            p += dir;
            if overlaps(&self.world, p, hw, h) {
                return false;
            }
        }
        true
    }

    /// Une boule de feu d'okubi.
    pub(crate) fn okubi_fireball(&mut self, pos: Vec3, vel: Vec3, by: u32) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::ProjSpawn { id, pos: pos.to_array(), vel: vel.to_array(), kind: FIREBALL }, None);
        let tireur = self.auteur(by);
        self.projs.push(Proj { id, pos, vel, age: 0.0, kind: FIREBALL, dmg: HIT, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(by), tireur });
    }

    /// Un coup dans le vide : la boule de feu d'un okubi (ou la rafale d'un kamaitachi) a portee du bras, sous le
    /// regard, repart ou il regarde a un bloc par tick (ProjectileDeflection.AIM_DEFLECT) et devient la sienne.
    pub(crate) fn deflect_fireball(&mut self, player: u32) -> bool {
        let Some(c) = self.clients.get(&player).filter(|c| !c.dead) else { return false };
        let eye = c.eye();
        let look = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let mut best: Option<(usize, f64)> = None;
        for (i, p) in self.projs.iter().enumerate().filter(|(_, p)| matches!(p.kind, FIREBALL | super::kamaitachi::GUST)) {
            let t = (p.pos - eye).dot(look);
            if !(0.0..=REACH + 0.5).contains(&t) || (eye + look * t).distance(p.pos) > 0.8 {
                continue;
            }
            if best.is_none_or(|(_, bt)| t < bt) {
                best = Some((i, t));
            }
        }
        let Some((i, _)) = best else { return false };
        let p = &mut self.projs[i];
        p.vel = look * 20.0;
        p.owner = Some(player);
        p.by = None;
        p.age = 0.0;
        let msg = ServerMsg::ProjSpawn { id: p.id, pos: p.pos.to_array(), vel: p.vel.to_array(), kind: p.kind };
        self.broadcast(msg, None);
        true
    }

    /// Un okubi pour la photo.
    pub(crate) fn demo_okubi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=16 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { ABYSS_ROCK } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        let id = self.next_drop;
        self.spawn_mob(mk::OKUBI, Vec3::new(o[0] as f64 + 0.5, o[1] as f64 + 0.6, o[2] as f64 + 13.0), 0.0, mk::max_hp(mk::OKUBI));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.kept = true;
            m.yaw = std::f64::consts::PI;
            m.okubi.float = 1_000_000;
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'okubi : sa cible, son tir, sa flanerie.
    pub(super) fn okubi_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let range = m.follow_range();
        let eye = m.pos + Vec3::Y * EYE;
        // La cible, gardee a portee tant qu'elle n'est pas perdue de vue trois secondes.
        if let Some(t) = m.target {
            match players.iter().find(|p| p.0 == t && !p.3 && p.1.distance(m.pos) <= range) {
                Some(p) => {
                    if shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62) {
                        m.unseen = 0;
                    } else {
                        m.unseen += 1;
                    }
                    if m.unseen > 60 {
                        m.target = None;
                    }
                }
                None => m.target = None,
            }
        }
        if m.target.is_none() && self.rng.range(0, 10) == 0 {
            m.target = players
                .iter()
                .filter(|p| !p.3 && p.1.distance(m.pos) <= range && (p.1.y - m.pos.y).abs() <= 4.0)
                .filter(|p| shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62))
                .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
                .map(|p| p.0);
            m.unseen = 0;
        }
        // Le tir (GhastShootFireballGoal).
        let prey = m.target.and_then(|t| players.iter().find(|p| p.0 == t)).map(|p| p.1);
        match prey {
            Some(at) if at.distance(m.pos) < SHOOT_RANGE && shared::path::sees(&self.srv.world, eye, at + Vec3::Y * 1.62) => {
                m.okubi.charge += 1;
                if m.okubi.charge == 10 {
                    self.sound(cell(eye), shared::proto::sound::OKUBI, 0);
                }
                if m.okubi.charge == 20 {
                    let view = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
                    let from = Vec3::new(m.pos.x + view.x * 4.0, m.pos.y + h * 0.5 + 0.5, m.pos.z + view.z * 4.0);
                    let dir = (at + Vec3::Y * 0.9 - from).normalize_or_zero();
                    acts.push(Act::Fireball(from, dir * ACCEL, m.id));
                    self.sound(cell(eye), shared::proto::sound::OKUBI, 1);
                    m.okubi.charge = -40;
                }
            }
            Some(_) if m.okubi.charge > 0 => m.okubi.charge -= 1,
            Some(_) => {}
            None => m.okubi.charge = 0,
        }
        // Le regard (GhastLookGoal) : sa proie a 64 blocs, sinon ou il va.
        match prey.filter(|at| at.distance(m.pos) < SHOOT_RANGE) {
            Some(at) => m.yaw = (at.x - m.pos.x).atan2(at.z - m.pos.z),
            None if m.vel.x.abs() + m.vel.z.abs() > 0.01 => m.yaw = m.vel.x.atan2(m.vel.z),
            None => {}
        }
        // La flanerie (RandomFloatAroundGoal, GhastMoveControl).
        if !m.okubi.wanted.is_some_and(|w| (1.0..=3600.0).contains(&w.distance_squared(m.pos))) {
            let mut r = || (self.rng.d() * 2.0 - 1.0) * ROAM;
            m.okubi.wanted = Some(m.pos + Vec3::new(r(), r(), r()));
        }
        if let Some(w) = m.okubi.wanted {
            m.okubi.float -= 1;
            if m.okubi.float < 0 {
                m.okubi.float += self.rng.range(0, 5) + 2;
                let delta = w - m.pos;
                let dir = delta.normalize_or_zero();
                if self.okubi_can_reach(m.pos, hw, h, dir, delta.length().ceil() as i32) {
                    m.vel += dir * ACCEL;
                } else {
                    m.okubi.wanted = None;
                }
            }
        }
        move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.vel *= 0.91;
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

    /// D12b : l'okubi flotte, vise un joueur a sa hauteur, gemit au dixieme tick, crache au vingtieme ; la boule
    /// accelere, blesse de 6 et explose.
    #[test]
    fn the_okubi_floats_charges_and_spits_a_blast() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 20.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        // Hors de portee de hauteur (14 blocs au-dessus) : il ne le prend pas pour cible.
        let id = srv.next_drop;
        srv.spawn_mob(mk::OKUBI, Vec3::new(8.5, y + 14.0, 0.5), 0.0, mk::max_hp(mk::OKUBI));
        assert_eq!(mk::max_hp(mk::OKUBI), 10.0);
        tick(&mut srv, 20);
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().target.is_none());
        // Il a flotte, sans tomber.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        assert!(m.pos.y > y + 8.0);
        // A sa hauteur : il le vise, se charge, crache.
        (m.pos, m.vel) = (Vec3::new(8.5, y, 0.5), Vec3::ZERO);
        m.okubi.wanted = Some(m.pos);
        m.okubi.float = 1_000_000;
        let mut shot = None;
        for t in 0..80 {
            tick(&mut srv, 1);
            if let Some(p) = srv.projs.iter().find(|p| p.kind == FIREBALL) {
                shot = Some((t, p.vel.length()));
                break;
            }
        }
        let (t, v0) = shot.expect("une boule de feu");
        assert!(t >= 19, "{t}");
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!(m.okubi.charge, -40);
        // La boule accelere.
        tick(&mut srv, 3);
        if let Some(p) = srv.projs.iter().find(|p| p.kind == FIREBALL) {
            assert!(p.vel.length() > v0 + 2.0, "{} {v0}", p.vel.length());
        }
        // Elle touche le joueur : 6 (en normale) et l'explosion.
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        let mut hp = 20.0;
        for _ in 0..80 {
            tick(&mut srv, 1);
            hp = srv.clients[&1].hp;
            if hp < 20.0 {
                break;
            }
        }
        assert!(hp <= 14.0, "{hp}");
    }

    /// G3 : une fleche qui croise la boule la renvoie dans sa direction et la fait sienne ; elle brise la balle d'une
    /// sazae-oni.
    #[test]
    fn an_arrow_returns_the_fireball_and_breaks_the_bullet() {
        let mut srv = Server::new(31, None);
        let y = ground(&mut srv) + 3.0;
        srv.okubi_fireball(Vec3::new(11.0, y, 0.5), Vec3::new(-4.0, 0.0, 0.0), 4242);
        srv.spawn_shot(Vec3::new(10.5, y, -6.0), Vec3::new(0.0, 0.0, 60.0), 0, 2.0, Some(7), None);
        for _ in 0..4 {
            srv.tick_projs();
        }
        let ball = srv.projs.iter().find(|p| p.kind == FIREBALL).expect("la boule vole encore");
        assert_eq!(ball.owner, Some(7));
        assert!(ball.vel.z > 15.0 && ball.vel.x.abs() < 1.0, "{}", ball.vel);
        assert!(!srv.projs.iter().any(|p| p.kind == 0), "la fleche s'y perd");
        srv.projs.clear();
        srv.projs.push(Proj { id: 90, pos: Vec3::new(0.5, y, 0.5), vel: Vec3::ZERO, age: 0.0, kind: super::super::sazae::BULLET, dmg: 4.0, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(4243), tireur: None });
        srv.spawn_shot(Vec3::new(0.5, y, -6.0), Vec3::new(0.0, 0.0, 60.0), 0, 2.0, Some(7), None);
        for _ in 0..4 {
            srv.tick_projs();
        }
        assert!(srv.projs.is_empty());
    }

    /// D12b : un coup renvoie la boule ou l'on regarde ; renvoyee sur l'okubi, elle le tue, et le joueur en a le
    /// butin et l'experience.
    #[test]
    fn a_returned_fireball_kills_the_okubi() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 10.5]);
        c.ready = true;
        // Il regarde vers -z (yaw = pi), a l'horizontale.
        (c.yaw, c.pitch) = (std::f64::consts::PI, 0.0);
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::OKUBI, Vec3::new(8.5, y - 0.5, -6.0), 0.0, mk::max_hp(mk::OKUBI));
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
            (m.okubi.wanted, m.okubi.float) = (Some(m.pos), 1_000_000);
        }
        // Une boule qui arrive droit sur lui, a deux blocs de son oeil.
        srv.okubi_fireball(Vec3::new(8.5, y + 1.62, 8.5), Vec3::new(0.0, 0.0, 10.0), id);
        assert!(srv.deflect_fireball(1));
        let p = srv.projs.iter().find(|p| p.kind == FIREBALL).unwrap();
        assert_eq!(p.owner, Some(1));
        assert!(p.vel.z < -19.0);
        let mut dead = false;
        for _ in 0..60 {
            tick(&mut srv, 1);
            if !srv.mobs.iter().any(|m| m.id == id) {
                dead = true;
                break;
            }
        }
        assert!(dead, "l'okubi meurt de sa boule renvoyee");
        // Le joueur l'a tue : l'experience lui revient.
        assert!(!srv.xp_due.is_empty());
        // Le butin : 0 a 2 poudres, 0 a 1 larme.
        let mut rng = Rng::new(9);
        for _ in 0..200 {
            for s in loot(0, &mut rng) {
                assert!((s.id == items::SPORE && s.n <= 2) || (s.id == items::YUREI_TEAR && s.n == 1));
            }
        }
    }
}
