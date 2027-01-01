//! Le kamaitachi, la belette du vent (le Breeze de Minecraft 26.3, BreezeAi) :
//! - 30 PV, 24 blocs de suivi ; il ne frappe pas : il **souffle** des rafales (BreezeWindCharge) sur sa proie a 4
//!   a 16 blocs, s'il la voit : il inspire 20 ticks, souffle a 0,7 bloc par tick (un jeu de |5 - 4 x difficulte|),
//!   puis attend 32 ticks ;
//! - il **bondit** (LongJump) : au sol, sa proie a 4 blocs ou plus, vers un point a 4 a 8 blocs d'elle, a 15 blocs
//!   au plus et 5 de haut ; il inspire 10 ticks, part sous un angle de 40 a 80 degres a 1,4 bloc par tick au plus,
//!   et se repose 10 ticks a l'atterrissage ;
//! - entre deux, il **glisse** (Slide) vers un point a 4 a 8 blocs de sa proie, ou s'en ecarte de trop pres ;
//! - les tirs **rebondissent** sur lui (fleches, lances, kunai, boules de neige, boules de feu : renvoyes a moitie
//!   de leur vitesse), sauf les fioles et les rafales ; il ne craint pas les chutes ;
//! - il laisse 1 a 2 manches de kama (plus 1 a 2 par niveau de Butin) et 10 points d'experience, tue par un joueur.
//!
//! La rafale (et le kazedama qu'on lance) n'abime rien : elle repousse tout ce qui est a deux fois son rayon (3 pour
//! le kamaitachi, 1,2 pour le kazedama ; recul x 0,6 et x 1,22), ouvre ou ferme les portes, trappes et kido qui
//! s'ouvrent a la main, bascule les leviers, enfonce les sceaux, mouche les bougies. Qui s'envole d'un kazedama ne
//! se blesse qu'en retombant plus bas que la rafale.
use super::*;

/// Ce que porte le kamaitachi.
#[derive(Clone, Copy, Default)]
pub(crate) struct Kama {
    /// Il inspire avant de souffler : les ticks qui restent.
    charge: i32,
    /// Le repos apres une rafale.
    cd: i32,
    /// Il inspire avant de bondir : les ticks qui restent, et ou il bondira.
    inhale: i32,
    goal: Option<Vec3>,
    /// En l'air d'un bond : son elan a l'horizontale, et depuis combien de ticks.
    leap: Option<Vec3>,
    air: i32,
    /// Le repos apres un bond.
    jump_cd: i32,
    /// Ou il glisse, et depuis combien de ticks.
    slide: Option<Vec3>,
    slide_t: i32,
    shown: i16,
}
crate::coutures::suit!(Kama: goal, leap, slide);

/// L'inspiration avant la rafale, le repos apres (Shoot).
pub(crate) const CHARGE: i32 = 20;
pub(crate) const COOLDOWN: i32 = 32;
/// La vitesse de la rafale : 0,7 bloc par tick.
const GUST_SPEED: f64 = 14.0;
/// L'inspiration avant le bond, le repos apres (LongJump).
const INHALE: i32 = 10;
const JUMP_CD: i32 = 10;
/// La vitesse la plus grande d'un bond : 1,4 bloc par tick.
const MAX_LEAP: f64 = 28.0;
/// L'etat montre : 1 il inspire pour souffler, 2 pour bondir, 4 en l'air.
pub(crate) const CHARGING: i16 = 1;
pub(crate) const INHALING: i16 = 2;
pub(crate) const LEAPING: i16 = 4;

/// Les genres de projectiles : le kazedama lance, la rafale du kamaitachi.
pub(crate) const KAZEDAMA: shared::mobs::Espece = 11;
pub(crate) const GUST: shared::mobs::Espece = 12;

impl Kama {
    fn state(&self) -> i16 {
        (if self.charge > 0 { CHARGING } else { 0 }) | (if self.inhale > 0 { INHALING } else { 0 }) | (if self.leap.is_some() { LEAPING } else { 0 })
    }
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::KAMAITACHI).then(|| m.kama.state()).filter(|s| *s > 0)
}

/// Le tir rebondit-il sur lui (Breeze.deflection : tout sauf les rafales ; les fioles passent) ?
pub(crate) fn deflects(m: &Mob, proj_kind: shared::mobs::Espece) -> bool {
    m.kind == mk::KAMAITACHI && !matches!(proj_kind, 5 | KAZEDAMA | GUST)
}

/// Ce qu'il laisse, tue par un joueur : 1 a 2 manches de kama, plus 1 a 2 par niveau de Butin.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if !by_player {
        return vec![];
    }
    let n = rng.range(1, 3) + (0..looting).map(|_| rng.range(1, 3)).sum::<i32>();
    vec![Stack::new(items::KAMA_E, n as u8)]
}

/// L'elan d'un bond de `from` a `to` (LongJumpUtil.calculateJumpVectorForAngle) : le premier angle de 40 a 80 degres
/// qui y porte a 1,4 bloc par tick au plus, sous une pesanteur de 28 blocs par seconde au carre.
pub(crate) fn leap_vector(from: Vec3, to: Vec3) -> Option<Vec3> {
    let flat = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let (d, h) = (flat.length(), to.y - from.y);
    if !(0.5..=15.0).contains(&d) || h > 5.0 {
        return None;
    }
    let dir = flat / d;
    [40.0f64, 55.0, 60.0, 75.0, 80.0].into_iter().find_map(|deg| {
        let a = deg.to_radians();
        let under = 2.0 * a.cos().powi(2) * (d * a.tan() - h);
        if under <= 0.0 {
            return None;
        }
        let v = (28.0 * d * d / under).sqrt();
        (v <= MAX_LEAP).then(|| dir * a.cos() * v + Vec3::Y * a.sin() * v)
    })
}

impl Server {
    /// Une rafale eclate en `at` : celle d'un kazedama (`gust` faux) ou d'un kamaitachi. Elle n'abime rien et ne blesse
    /// pas : elle repousse, et fait jouer les portes, les leviers, les sceaux et les bougies (WindCharge.explode).
    pub(crate) fn wind_burst(&mut self, at: Vec3, gust: bool) {
        let (r, knock) = if gust { (3.0, 0.6) } else { (1.2, 1.22) };
        self.wind_blast(at, r, knock, gust, !gust);
    }

    /// Une rafale de rayon `r` et de recul `knock` : celle d'un kazedama, d'un kamaitachi (`gust`), de qui meurt
    /// charge de vent (voir `kusuri`), du tetsubo a Rafale (voir `mains`). `floor` : celle d'un kazedama, sous
    /// laquelle seule on se blesse en retombant.
    pub(crate) fn wind_blast(&mut self, at: Vec3, r: f64, knock: f64, gust: bool, floor: bool) {
        self.sound(cell(at), shared::proto::sound::WIND, gust as u8);
        let diameter = 2.0 * r;
        let ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::SPECTATOR).map(|(id, _)| *id).collect();
        for id in ids {
            let c = &self.clients[&id];
            let p = Vec3::from(c.pos);
            let dist = p.distance(at) / diameter;
            if dist > 1.0 {
                continue;
            }
            let impact = (1.0 - dist) * exposure(&self.world, at, p, 0.3, 1.8);
            if impact <= 0.0 {
                continue;
            }
            let steady = c.worn(shared::ench::BLAST_PROTECTION) as f64;
            let dir = (p + Vec3::Y * 1.62 - at).normalize_or_zero();
            let push = dir * impact * knock * 20.0 * shared::physics::ELAN * (1.0 - 0.15 * steady).max(0.0);
            let c = self.clients.get_mut(&id).unwrap();
            let vel = c.known + push;
            if floor {
                // Envole par un kazedama : il ne se blessera qu'en retombant sous la rafale.
                c.wind_floor = Some(at.y);
            }
            c.fall_peak = c.pos[1];
            c.send(ServerMsg::Knock { vel: vel.to_array() });
        }
        for i in 0..self.mobs.len() {
            let (pos, kind) = (self.mobs[i].pos, self.mobs[i].kind);
            if mk::vehicle(kind) || self.mobs[i].seat.is_some() {
                continue;
            }
            let dist = pos.distance(at) / diameter;
            if dist > 1.0 {
                continue;
            }
            let (hw, h) = self.mobs[i].dims();
            let impact = (1.0 - dist) * exposure(&self.world, at, pos, hw, h);
            let m = &mut self.mobs[i];
            m.vel += (pos + Vec3::Y * h * 0.85 - at).normalize_or_zero() * impact * knock * 20.0 * shared::physics::ELAN;
            m.on_ground = false;
        }
        // Les blocs que la rafale atteint (ses rayons traversent tout : 1,33 bloc par point de puissance, celle-ci
        // tiree de 0,7 a 1,3 fois le rayon).
        let c = cell(at);
        let reach = (r * 1.75).ceil() as i32;
        let mut cells = Vec::new();
        for dy in -reach..=reach {
            for dz in -reach..=reach {
                for dx in -reach..=reach {
                    let q = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let centre = Vec3::new(q[0] as f64 + 0.5, q[1] as f64 + 0.5, q[2] as f64 + 0.5);
                    if centre.distance(at) <= r * (0.7 + self.rng.d() * 0.6) / 0.75 {
                        cells.push(q);
                    }
                }
            }
        }
        for q in cells {
            self.wind_touch(q);
        }
    }

    /// La rafale touche la case `q` (onExplosionHit avec TRIGGER_BLOCK).
    fn wind_touch(&mut self, q: [i32; 3]) {
        let Some((b, bm)) = self.world.get(q) else { return };
        match blocks::shape(b) {
            // La porte bascule par sa moitie basse ; la trappe, le kido aussi ; le fer reste ferme.
            blocks::Shape::Door if blocks::opens_by_hand(b) && bm & blocks::DOOR_UPPER == 0 => self.toggle_door(q, b, bm),
            blocks::Shape::Trapdoor if blocks::opens_by_hand(b) => self.toggle_door(q, b, bm),
            blocks::Shape::Gate => {
                let m = bm ^ blocks::DOOR_OPEN;
                self.world.set(q, b, m);
                self.door_sound(q, b, m & blocks::DOOR_OPEN != 0);
            }
            _ if b == LEVER => {
                self.sound(q, shared::proto::sound::LEVER, 0);
                self.world.set(q, b, bm ^ 1);
            }
            _ if blocks::is_button(b) => self.press_button(q, bm),
            _ if blocks::is_candle(b) || b == shared::kagami::KAGAMI_ROSOKU => {
                self.snuff_candle(q);
            }
            _ => {}
        }
    }
}

/// Un tirage d'une loi normale (Box-Muller).
fn gauss(rng: &mut Rng) -> f64 {
    let (u, v) = (rng.d().max(1e-12), rng.d());
    (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos()
}

/// La part du corps de `pos` (demi-largeur `hw`, hauteur `h`) a decouvert depuis `centre` (Explosion.getSeenPercent).
pub(crate) fn exposure(world: &World, centre: Vec3, pos: Vec3, hw: f64, h: f64) -> f64 {
    let (sx, sy) = (1.0 / (hw * 2.0 * 2.0 + 1.0), 1.0 / (h * 2.0 + 1.0));
    let (ox, oz) = ((1.0 - (1.0 / sx).floor() * sx) / 2.0, (1.0 - (1.0 / sx).floor() * sx) / 2.0);
    let (mut hits, mut total) = (0, 0);
    let mut x = 0.0;
    while x <= 1.0 {
        let mut y = 0.0;
        while y <= 1.0 {
            let mut z = 0.0;
            while z <= 1.0 {
                let pt = Vec3::new(pos.x - hw + x * hw * 2.0 + ox, pos.y + y * h, pos.z - hw + z * hw * 2.0 + oz);
                if shared::path::sees(world, pt, centre) {
                    hits += 1;
                }
                total += 1;
                z += sx;
            }
            y += sy;
        }
        x += sx;
    }
    if total == 0 { 0.0 } else { hits as f64 / total as f64 }
}

impl crate::tour::Tour<'_> {
    /// Un tick de kamaitachi. Renvoie le pas voulu quand il le decide (en l'air, en inspirant, en glissant).
    pub(super) fn kama_step(&mut self, m: &mut Mob, target: Option<(Vec3, f64)>, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Option<Vec3> {
        if m.kind != mk::KAMAITACHI || m.hp <= 0.0 {
            return None;
        }
        let want = self.kama_decide(m, target, speed, difficulty, paths, acts);
        let state = m.kama.state();
        if state != m.kama.shown {
            m.kama.shown = state;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
        }
        want
    }

    fn kama_decide(&mut self, m: &mut Mob, target: Option<(Vec3, f64)>, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Option<Vec3> {
        let k = &mut m.kama;
        k.cd -= 1;
        // En l'air d'un bond : il garde son elan jusqu'au sol.
        if let Some(v) = k.leap {
            k.air += 1;
            if m.on_ground && k.air > 2 {
                k.leap = None;
                k.jump_cd = JUMP_CD;
                self.sound(cell(m.pos), shared::proto::sound::KAMAITACHI, 3);
                return Some(Vec3::ZERO);
            }
            return Some(v);
        }
        if m.on_ground {
            k.jump_cd -= 1;
        }
        let Some((ppos, dist)) = target else {
            (k.charge, k.inhale, k.slide) = (0, 0, None);
            return None;
        };
        let seen = m.unseen == 0;
        // Il inspire, puis souffle s'il la voit encore.
        if k.charge > 0 {
            k.charge -= 1;
            if k.charge == 0 {
                k.cd = COOLDOWN;
                if seen && dist <= 16.0 {
                    let from = m.pos + Vec3::Y * 1.2;
                    let aim = (ppos + Vec3::Y * 0.54 - from).normalize_or_zero();
                    let spread = 0.0075 * (5.0 - 4.0 * difficulty as f64).abs();
                    let noise = Vec3::new(gauss(&mut self.rng), gauss(&mut self.rng), gauss(&mut self.rng)) * spread;
                    acts.push(Act::Gust(from, (aim + noise).normalize_or_zero() * GUST_SPEED, m.id));
                    self.sound(cell(m.pos), shared::proto::sound::KAMAITACHI, 1);
                }
            }
            return Some(Vec3::ZERO);
        }
        // Il inspire, puis bondit.
        if k.inhale > 0 {
            k.inhale -= 1;
            if k.inhale == 0 {
                if let Some(v) = k.goal.take().and_then(|g| leap_vector(m.pos, g)) {
                    k.leap = Some(Vec3::new(v.x, 0.0, v.z));
                    k.air = 0;
                    m.vel = v;
                    m.on_ground = false;
                    self.sound(cell(m.pos), shared::proto::sound::KAMAITACHI, 2);
                    return Some(Vec3::new(v.x, 0.0, v.z));
                }
            }
            return Some(Vec3::ZERO);
        }
        // Souffler : la proie en vue, a 4 a 16 blocs.
        if k.cd <= 0 && seen && (4.0..=16.0).contains(&dist) {
            k.charge = CHARGE;
            k.slide = None;
            self.sound(cell(m.pos), shared::proto::sound::KAMAITACHI, 0);
            return Some(Vec3::ZERO);
        }
        // Bondir : au sol, a 4 blocs ou plus, vers un point a 4 a 8 blocs d'elle, sur un sol qui le porte.
        if m.on_ground && k.jump_cd <= 0 && dist >= 4.0 {
            let a = self.rng.d() * std::f64::consts::TAU;
            let r = 4.0 + self.rng.d() * 4.0;
            let (x, z) = ((ppos.x + a.cos() * r).floor() as i32, (ppos.z + a.sin() * r).floor() as i32);
            let y0 = ppos.y.floor() as i32;
            let spot = (y0 - 8..=y0 + 4).rev().find(|y| {
                let solid = |q: [i32; 3]| self.srv.world.get(q).is_some_and(|(b, bm)| blocks::solid(b, bm));
                let open = |q: [i32; 3]| self.srv.world.get(q).is_some_and(|(b, bm)| !blocks::solid(b, bm) && b != WATER && b != LAVA);
                solid([x, y - 1, z]) && open([x, *y, z]) && open([x, y + 1, z]) && self.srv.world.get([x, y - 1, z]).is_some_and(|(b, _)| b != FIRE && b != LAVA)
            });
            if let Some(y) = spot {
                let g = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
                let k = &mut m.kama;
                if leap_vector(m.pos, g).is_some() && shared::path::sees(&self.srv.world, m.pos + Vec3::Y * 1.2, g + Vec3::Y * 0.5) {
                    k.goal = Some(g);
                    k.inhale = INHALE;
                    k.slide = None;
                    return Some(Vec3::ZERO);
                }
            }
        }
        // Glisser : vers un point a 4 a 8 blocs d'elle (de trop pres, a l'oppose).
        let k = &mut m.kama;
        k.slide_t -= 1;
        let arrived = k.slide.is_none_or(|g| Vec3::new(g.x - m.pos.x, 0.0, g.z - m.pos.z).length() < 1.0);
        if arrived || k.slide_t <= 0 {
            let away = Vec3::new(m.pos.x - ppos.x, 0.0, m.pos.z - ppos.z).normalize_or_zero();
            let a = if dist < 4.0 { away.z.atan2(away.x) + (self.rng.d() - 0.5) * 1.5 } else { self.rng.d() * std::f64::consts::TAU };
            let r = 4.0 + self.rng.d() * 4.0;
            m.kama.slide = Some(Vec3::new(ppos.x + a.cos() * r, m.pos.y, ppos.z + a.sin() * r));
            m.kama.slide_t = 40;
        }
        let goal = m.kama.slide.unwrap_or(ppos);
        Some(steer(&self.srv.world, m, goal, speed * mk::pace(0.6), difficulty, &mut self.rng, paths))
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
        for dz in -16..=28 {
            for dx in -16..=28 {
                for dy in -2..=24 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    /// Le bond porte ou l'on vise, sous 1,4 bloc par tick.
    #[test]
    fn the_leap_lands_on_its_goal() {
        let from = Vec3::new(0.5, 70.0, 0.5);
        for to in [Vec3::new(8.5, 70.0, 3.5), Vec3::new(-12.5, 74.0, 2.5), Vec3::new(3.5, 66.0, -9.5)] {
            let v = leap_vector(from, to).expect("un bond");
            assert!(v.length() <= MAX_LEAP + 1e-9);
            let flat = Vec3::new(v.x, 0.0, v.z).length();
            let t = Vec3::new(to.x - from.x, 0.0, to.z - from.z).length() / flat;
            let y = from.y + v.y * t - 14.0 * t * t;
            assert!((y - to.y).abs() < 1e-6, "{y} {}", to.y);
        }
        assert!(leap_vector(from, Vec3::new(30.5, 70.0, 0.5)).is_none(), "trop loin");
        assert!(leap_vector(from, Vec3::new(4.5, 80.0, 0.5)).is_none(), "trop haut");
    }

    /// D10p : il souffle sur sa proie a 4 a 16 blocs ; les fleches rebondissent sur lui ; la rafale repousse, ouvre la
    /// fusuma et bascule le levier ; le kazedama envole sans blesser au retour ; le manche de kama.
    #[test]
    fn the_kamaitachi_blows_and_shrugs_off_arrows() {
        let mut srv = Server::new(47, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        srv.time = 0.75;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [4.5, y, 14.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let k = srv.next_drop;
        srv.spawn_mob(mk::KAMAITACHI, Vec3::new(4.5, y, 4.5), 0.0, 30.0);
        // Il inspire 20 ticks, puis souffle une rafale.
        let mut gust = false;
        for _ in 0..80 {
            srv.tick_mobs();
            srv.tick_projs();
            if srv.projs.iter().any(|p| p.kind == GUST) {
                gust = true;
                break;
            }
        }
        assert!(gust, "une rafale");
        // Entre deux rafales, il bondit autour de sa proie.
        let mut leapt = false;
        for _ in 0..200 {
            srv.tick_mobs();
            srv.projs.clear();
            leapt |= srv.mobs.iter().any(|m| m.id == k && m.kama.leap.is_some());
        }
        assert!(leapt, "un bond");
        // Une fleche du joueur rebondit sur lui : il ne perd rien.
        srv.projs.clear();
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        let mut back = false;
        for _ in 0..6 {
            let at = srv.mobs.iter().find(|m| m.id == k).unwrap().pos;
            srv.projs.clear();
            srv.spawn_shot(at + Vec3::new(0.0, 1.0, 0.9), Vec3::new(0.0, 0.0, -20.0), 0, 2.0, Some(1), None);
            srv.tick_projs();
            back |= srv.projs.iter().any(|p| p.kind == 0 && p.vel.z > 0.0 && p.owner.is_none());
        }
        let m = srv.mobs.iter().find(|m| m.id == k).unwrap();
        assert_eq!(m.hp, 30.0);
        assert!(back, "renvoyee");

        // La rafale d'un kazedama : la fusuma s'ouvre, le levier bascule, le joueur s'envole.
        let yi = y as i32;
        srv.world.set([10, yi, 4], blocks::DOOR, 0);
        srv.world.set([10, yi + 1, 4], blocks::DOOR, blocks::DOOR_UPPER);
        srv.world.set([11, yi, 5], LEVER, 0);
        let _ = rx.try_iter().count();
        let c = srv.clients.get_mut(&1).unwrap();
        c.pos = [10.5, y, 5.5];
        srv.wind_burst(Vec3::new(10.5, y + 0.1, 5.0), false);
        assert!(srv.world.get([10, yi, 4]).is_some_and(|(_, m)| m & blocks::DOOR_OPEN != 0), "la fusuma s'ouvre");
        assert!(srv.world.get([11, yi, 5]).is_some_and(|(_, m)| m & 1 != 0), "le levier bascule");
        let knock = rx.try_iter().find_map(|m| if let ServerMsg::Knock { vel } = m { Some(Vec3::from(vel)) } else { None }).expect("envole");
        assert!(knock.y > 5.0, "{knock}");
        assert_eq!(srv.clients[&1].wind_floor, Some(y + 0.1));

        // Le manche de kama : 1 a 2, plus par niveau de Butin ; quatre kazedama.
        let mut rng = Rng::new(3);
        for _ in 0..20 {
            let l = loot(true, 0, &mut rng);
            assert!((1..=2).contains(&l[0].n));
        }
        assert!(loot(false, 3, &mut rng).is_empty());
        assert!(shared::modeles::de(items::KAZEDAMA).is_some());
    }
}
