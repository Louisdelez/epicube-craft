//! Le makura-gaeshi, l'esprit des nuits sans sommeil (le Phantom de Minecraft 26.3, PhantomSpawner) :
//! - 20 PV, 0,9 bloc de large sur 0,5, un mort-vivant qui vole ; sa morsure fait 6 ; il brule au soleil ;
//! - il tourne autour d'un point d'ancrage, a 5 a 15 blocs de lui, de 8 blocs plus bas a 1 plus haut
//!   (PhantomCircleAroundAnchorGoal) ; tous les 60 ticks il cherche, a 16 blocs autour et 64 en hauteur, le joueur le
//!   plus haut qu'il voit (PhantomAttackPlayerTargetGoal) ;
//! - avec une proie, son ancrage monte a 20 a 39 blocs au-dessus d'elle ; il pique sur elle une demi-seconde apres
//!   l'avoir trouvee, puis toutes les 8 a 11 secondes ; il remonte des qu'il l'a mordue, heurte un mur ou est
//!   blesse (PhantomAttackStrategyGoal, PhantomSweepAttackGoal) ; un neko a 16 blocs de sa proie lui fait peur ;
//! - sans proie, son ancrage redescend a 10 a 29 blocs au-dessus du sol ;
//! - il vole vite quand il file droit (jusqu'a 1,8 bloc par tick), lentement quand il tourne (PhantomMoveControl) ;
//! - tue par un joueur, il laisse 0 ou 1 voile (plus 0 a 1 par niveau de Butin) ;
//! - il vient la nuit (ou sous l'orage) au-dessus de qui n'a pas dormi depuis plus de trois jours : toutes les 60 a
//!   119 secondes, pour chaque joueur a ciel ouvert au-dessus de la mer, si la difficulte locale bat un tirage de 0 a
//!   3, une chance de (repos - 72 000) sur repos ; 1 a (difficulte + 1) makura-gaeshi a 20 a 34 blocs au-dessus de lui,
//!   a 10 blocs pres (regle `spawn_phantoms`).
use super::*;

/// Le vol d'un makura-gaeshi.
#[derive(Clone, Copy, Default)]
pub(crate) struct Makura {
    /// Le point autour duquel il tourne.
    anchor: Option<Vec3>,
    /// Le point qu'il vise.
    point: Vec3,
    /// Il pique sur sa proie.
    swoop: bool,
    /// Les ticks avant le prochain pique.
    sweep: i32,
    /// Le cercle : rayon, hauteur, sens, angle ; vrai une fois le cercle choisi.
    distance: f64,
    height: f64,
    clockwise: f64,
    angle: f64,
    circling: bool,
    /// Sa vitesse, en blocs par tick.
    speed: f64,
    /// Les ticks avant de chercher une proie, avant de chercher un neko.
    scan: i32,
    cats: i32,
    scared: bool,
    /// Il a heurte un mur au tick d'avant.
    bumped: bool,
}
crate::coutures::suit!(Makura: anchor, point);

/// Le delai entre deux recherches de proie, et le premier pique.
const SCAN: i32 = 60;
const FIRST_SWEEP: i32 = 10;
/// Le demi-tour maximal par tick (4 degres).
const TURN: f64 = 4.0 * std::f64::consts::PI / 180.0;

/// Le voile qu'il laisse, tue par un joueur : 0 ou 1, plus 0 a 1 par niveau de Butin.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if !by_player {
        return vec![];
    }
    let n = rng.range(0, 2) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    (n > 0).then(|| Stack::new(items::YUREI_VEIL, n as u8)).into_iter().collect()
}

/// Rapproche `v` de `to` d'au plus `by`.
fn approach(v: f64, to: f64, by: f64) -> f64 {
    if v < to { (v + by).min(to) } else { (v - by).max(to) }
}

/// L'ecart d'angle, ramene entre -pi et pi.
fn wrap(a: f64) -> f64 {
    let t = std::f64::consts::TAU;
    (a + std::f64::consts::PI).rem_euclid(t) - std::f64::consts::PI
}

impl Server {
    /// Le point suivant du cercle : quinze degres plus loin.
    fn makura_next(m: &mut Mob) {
        let at = *m.makura.anchor.get_or_insert(Vec3::new(m.pos.x.floor(), m.pos.y.floor(), m.pos.z.floor()));
        let k = &mut m.makura;
        k.angle += k.clockwise * 15f64.to_radians();
        k.point = at + Vec3::new(k.distance * k.angle.cos(), -4.0 + k.height, k.distance * k.angle.sin());
    }

    /// La venue des makura-gaeshi (PhantomSpawner), a appeler a chaque tick du monde du dessus.
    pub(crate) fn makura_spawner(&mut self) {
        if self.dim != shared::terre::JAPON || !self.game.on(shared::gamerules::SPAWN_PHANTOMS) || self.rules.difficulty == shared::rules::PEACEFUL {
            return;
        }
        self.makura_tick -= 1;
        if self.makura_tick > 0 {
            return;
        }
        self.makura_tick += (60 + self.rng.range(0, 60)) * 20;
        if self.sky_darken() < 5 {
            return;
        }
        let tired: Vec<([i32; 3], u32)> = self
            .clients
            .values()
            .filter(|c| c.ready && !c.dead && c.dim == shared::terre::JAPON && c.mode != shared::rules::SPECTATOR)
            .map(|c| ([c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32], c.rest))
            .collect();
        for (p, rest) in tired {
            if p[1] < self.world.graine().sea() || self.top_solid(p[0], p[2]).is_some_and(|top| top >= p[1]) {
                continue;
            }
            if self.local_difficulty_at(Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) <= self.rng.d() * 3.0 {
                continue;
            }
            let rest = rest.max(1);
            if (self.rng.range(0, rest.min(i32::MAX as u32) as i32) as u32) < 72_000 {
                continue;
            }
            let at = [p[0] - 10 + self.rng.range(0, 21), p[1] + 20 + self.rng.range(0, 15), p[2] - 10 + self.rng.range(0, 21)];
            if self.world.get(at) != Some((AIR, 0)) {
                continue;
            }
            let n = 1 + self.rng.range(0, self.rules.difficulty as i32 + 1);
            for _ in 0..n {
                self.spawn_mob(mk::MAKURA, Vec3::new(at[0] as f64 + 0.5, at[1] as f64, at[2] as f64 + 0.5), 0.0, mk::max_hp(mk::MAKURA));
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de makura-gaeshi.
    pub(super) fn makura_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], day: bool, acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        // La proie : gardee tant qu'elle peut etre attaquee ; sinon, une recherche tous les 60 ticks.
        let had = m.target;
        m.target = m.target.filter(|t| players.iter().any(|p| p.0 == *t && !p.3));
        if m.target.is_none() {
            if m.makura.scan > 0 {
                m.makura.scan -= 1;
            } else {
                m.makura.scan = SCAN;
                let eye = m.pos + Vec3::Y * h * 0.5;
                let mut near: Vec<&(u32, Vec3, Option<shared::items::Id>, bool)> = players
                    .iter()
                    .filter(|p| !p.3 && (p.1.x - m.pos.x).abs() <= 16.0 + hw && (p.1.z - m.pos.z).abs() <= 16.0 + hw && (p.1.y - m.pos.y).abs() <= 64.0 + h)
                    .filter(|p| p.1.distance(m.pos) <= 64.0 && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62))
                    .collect();
                near.sort_by(|a, b| b.1.y.total_cmp(&a.1.y));
                m.target = near.first().map(|p| p.0);
            }
        }
        let prey = m.target.and_then(|t| players.iter().find(|p| p.0 == t)).map(|p| (p.0, p.1));
        // La strategie : une proie trouvee, un premier pique bientot ; perdue, l'ancrage redescend.
        match (had.is_some() && had == m.target, prey) {
            (false, Some((_, at))) => {
                (m.makura.sweep, m.makura.swoop, m.makura.circling) = (FIRST_SWEEP, false, false);
                m.makura.anchor = Some(self.makura_above(at));
            }
            (_, None) if had.is_some() => {
                m.makura.swoop = false;
                let a = m.makura.anchor.unwrap_or(m.pos);
                let (x, z) = (a.x.floor() as i32, a.z.floor() as i32);
                let ground = self.top_solid_any(x, z).map_or(a.y, |y| y as f64 + 1.0);
                m.makura.anchor = Some(Vec3::new(x as f64, ground + 10.0 + self.rng.range(0, 20) as f64, z as f64));
            }
            _ => {}
        }
        if let Some((_, at)) = prey {
            if !m.makura.swoop {
                m.makura.sweep -= 1;
                if m.makura.sweep <= 0 {
                    m.makura.swoop = true;
                    m.makura.circling = false;
                    m.makura.anchor = Some(self.makura_above(at));
                    m.makura.sweep = (8 + self.rng.range(0, 4)) * 20;
                    self.sound(cell(m.pos), shared::proto::sound::MAKURA, 1);
                }
            }
        }
        // Le pique : droit sur la proie ; un neko a 16 blocs d'elle l'en detourne (une recherche par seconde).
        if let (true, Some((pid, at))) = (m.makura.swoop, prey) {
            m.makura.cats -= 1;
            if m.makura.cats <= 0 {
                m.makura.cats = 20;
                m.makura.scared = self.srv.mobs.iter().any(|c| c.kind == mk::NEKO && c.hp > 0.0 && (c.pos.x - at.x).abs() <= 16.3 && (c.pos.z - at.z).abs() <= 16.3 && (c.pos.y - at.y).abs() <= 17.8);
            }
            if m.makura.scared {
                m.makura.swoop = false;
            } else {
                m.makura.point = at + Vec3::Y * 0.9;
                let touch = (m.pos.x - at.x).abs() < hw + 0.2 + 0.3 && (m.pos.z - at.z).abs() < hw + 0.2 + 0.3 && m.pos.y - 0.2 < at.y + 1.8 && m.pos.y + h + 0.2 > at.y;
                if touch {
                    let dir = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).normalize_or_zero();
                    acts.push(Act::Hurt(pid, m.melee(), dir * 7.0 + Vec3::Y * 4.5, m.id));
                    self.sound(cell(m.pos), shared::proto::sound::MAKURA, 2);
                    m.makura.swoop = false;
                } else if m.makura.bumped || m.hurt_cd > 0.0 {
                    m.makura.swoop = false;
                }
            }
        }
        if !m.makura.swoop {
            self.makura_circle(m);
        }
        self.makura_fly(m, hw, h);
        // Au soleil, il prend feu (8 s) ; il brule d'un point par seconde, l'eau et la pluie l'eteignent.
        let c = cell(m.pos);
        let head = [c[0], (m.pos.y + h * 0.85).floor() as i32, c[2]];
        let rain = self.precip_at(c) == crate::meteo::Precip::Rain;
        let wet = rain || self.srv.world.get(head).is_some_and(|(b, _)| b == WATER);
        if day && !wet && self.top_solid(c[0], c[2]).is_none_or(|top| top < head[1]) && self.rng.d() * 30.0 < 1.2 {
            m.fire = m.fire.max(160);
        }
        if m.fire > 0 {
            m.fire -= 1;
            if wet {
                m.fire = 0;
            } else if m.fire % 20 == 0 {
                let d = taken(m, 1.0);
                m.hp -= d;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
    }

    /// Un ancrage a 20 a 39 blocs au-dessus de la proie, jamais sous la mer.
    fn makura_above(&mut self, at: Vec3) -> Vec3 {
        let y = (at.y.floor() + 20.0 + self.rng.range(0, 20) as f64).max(self.srv.world.graine().sea() as f64 + 1.0);
        Vec3::new(at.x.floor(), y, at.z.floor())
    }

    /// Le cercle autour de l'ancrage : rayon, hauteur et sens changent de loin en loin.
    fn makura_circle(&mut self, m: &mut Mob) {
        let k = &mut m.makura;
        if !k.circling {
            k.circling = true;
            k.distance = 5.0 + self.rng.d() * 10.0;
            k.height = -4.0 + self.rng.d() * 9.0;
            k.clockwise = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            Server::makura_next(m);
            return;
        }
        if self.rng.range(0, 350) == 0 {
            k.height = -4.0 + self.rng.d() * 9.0;
        }
        if self.rng.range(0, 250) == 0 {
            k.distance += 1.0;
            if k.distance > 15.0 {
                k.distance = 5.0;
                k.clockwise = -k.clockwise;
            }
        }
        if self.rng.range(0, 450) == 0 {
            k.angle = self.rng.d() * std::f64::consts::TAU;
            Server::makura_next(m);
        }
        if m.makura.point.distance_squared(m.pos) < 16.0 {
            Server::makura_next(m);
        }
        let c = cell(m.pos);
        if m.makura.point.y < m.pos.y && self.srv.world.get([c[0], c[1] - 1, c[2]]).is_some_and(|(b, _)| b != AIR) {
            m.makura.height = m.makura.height.max(1.0);
            Server::makura_next(m);
        }
        if m.makura.point.y > m.pos.y && self.srv.world.get([c[0], c[1] + 1, c[2]]).is_some_and(|(b, _)| b != AIR) {
            m.makura.height = m.makura.height.min(-1.0);
            Server::makura_next(m);
        }
    }

    /// Le vol (PhantomMoveControl) : il tourne de 4 degres au plus par tick, file plus vite quand il va droit, et
    /// fait demi-tour contre un mur.
    fn makura_fly(&mut self, m: &mut Mob, hw: f64, h: f64) {
        let k = &mut m.makura;
        if k.speed <= 0.0 {
            k.speed = 0.1;
        }
        if k.bumped {
            m.yaw += std::f64::consts::PI;
            k.speed = 0.1;
        }
        let (mut dx, dy, mut dz) = (k.point.x - m.pos.x, k.point.y - m.pos.y, k.point.z - m.pos.z);
        let hd = (dx * dx + dz * dz).sqrt();
        if hd.abs() > 1e-5 {
            let f = 1.0 - (dy * 0.7).abs() / hd;
            dx *= f;
            dz *= f;
            let hd = (dx * dx + dz * dz).sqrt();
            let dist = (dx * dx + dz * dz + dy * dy).sqrt();
            let want = dx.atan2(dz);
            let before = m.yaw;
            m.yaw += wrap(want - m.yaw).clamp(-TURN, TURN);
            k.speed = if wrap(before - m.yaw).abs() < 3f64.to_radians() { approach(k.speed, 1.8, 0.005 * (1.8 / k.speed)) } else { approach(k.speed, 0.2, 0.025) };
            let pitch = dy.atan2(hd);
            let v = Vec3::new(k.speed * m.yaw.sin() * (dx / dist).abs(), k.speed * pitch.sin() * (dy / dist).abs(), k.speed * m.yaw.cos() * (dz / dist).abs());
            let dm = m.vel * DT;
            m.vel = (dm + (v - dm) * 0.2) / DT;
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.makura.bumped = r.hit_wall;
        m.vel *= 0.91;
        m.on_ground = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_numbers_and_its_veil() {
        assert_eq!((mk::max_hp(mk::MAKURA), mk::size(mk::MAKURA), mk::melee(mk::MAKURA)), (20.0, (0.45, 0.5), 6.0));
        assert!(mk::hostile(mk::MAKURA) && crate::undead(mk::MAKURA));
        let mut rng = Rng::new(9);
        assert!(loot(false, 3, &mut rng).is_empty());
        let n = 20_000;
        let got = (0..n).filter(|_| !loot(true, 0, &mut rng).is_empty()).count();
        assert!((got as f64 / n as f64 - 0.5).abs() < 0.015, "{got}");
        assert!((0..n).all(|_| loot(true, 1, &mut rng).iter().all(|st| st.n <= 2 && st.id == items::YUREI_VEIL)));
        assert_eq!((approach(0.1, 1.8, 0.5), approach(1.0, 0.2, 0.025), (wrap(2.5 * std::f64::consts::PI) - std::f64::consts::FRAC_PI_2).abs() < 1e-9), (0.6, 0.975, true));
    }
}

#[cfg(test)]
mod world_tests {
    use super::*;

    /// D10k : il ne vient qu'a qui n'a pas dormi depuis trois jours, la nuit ; il pique, mord et remonte ; un neko
    /// le detourne.
    #[test]
    fn the_makura_gaeshi_haunts_the_sleepless() {
        let mut srv = Server::new(21, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = srv.world.graine().sea() + 4;
        for dz in -40..=40 {
            for dx in -40..=40 {
                for dy in -2..=80 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, y as f64, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.time = 0.75;
        srv.day = 40;
        let count = |srv: &Server| srv.mobs.iter().filter(|m| m.kind == mk::MAKURA).count();
        // Repose : jamais.
        srv.clients.get_mut(&1).unwrap().rest = 70_000;
        for _ in 0..40 {
            srv.makura_tick = 0;
            srv.makura_spawner();
        }
        assert_eq!(count(&srv), 0);
        // Trois jours sans dormir... et le jour : jamais.
        srv.clients.get_mut(&1).unwrap().rest = 1_000_000;
        srv.time = 0.25;
        for _ in 0..40 {
            srv.makura_tick = 0;
            srv.makura_spawner();
        }
        assert_eq!(count(&srv), 0);
        // La nuit, il vient, de 20 a 34 blocs au-dessus.
        srv.time = 0.75;
        for _ in 0..40 {
            srv.makura_tick = 0;
            srv.makura_spawner();
        }
        assert!(count(&srv) > 0);
        assert!(srv.mobs.iter().all(|m| (20.0..35.0).contains(&(m.pos.y - y as f64))));
        // Le prochain essai attend une a deux minutes.
        srv.makura_tick = 0;
        srv.makura_spawner();
        assert!((1200..=2380).contains(&srv.makura_tick), "{}", srv.makura_tick);
        srv.mobs.clear();

        // Il trouve sa proie, pique et mord (6 points en difficile, plus le facteur de la difficulte).
        let id = srv.next_drop;
        srv.spawn_mob(mk::MAKURA, Vec3::new(4.5, y as f64 + 12.0, 0.5), 0.0, 20.0);
        let mut bitten = None;
        for t in 0..1200 {
            srv.tick_mobs();
            if srv.clients[&1].hp < 20.0 {
                bitten = Some(t);
                break;
            }
        }
        assert!(bitten.is_some(), "jamais mordu");
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(!m.makura.swoop && m.target == Some(1), "il remonte");
        srv.mobs.clear();

        // Un neko a 16 blocs de sa proie : il ne pique pas.
        srv.clients.get_mut(&1).unwrap().hp = 20.0;
        srv.spawn_mob(mk::NEKO, Vec3::new(3.5, y as f64, 3.5), 0.0, 10.0);
        srv.spawn_mob(mk::MAKURA, Vec3::new(4.5, y as f64 + 12.0, 0.5), 0.0, 20.0);
        for _ in 0..600 {
            srv.tick_mobs();
            if let Some(n) = srv.mobs.iter_mut().find(|m| m.kind == mk::NEKO) {
                n.pos = Vec3::new(3.5, y as f64, 3.5);
            }
        }
        assert_eq!(srv.clients[&1].hp, 20.0);
    }
}
