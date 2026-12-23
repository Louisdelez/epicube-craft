//! Les grands sangliers de Yomi (Minecraft 26.3 : Hoglin, Zoglin, HoglinBase, HoglinAi) :
//! - le yama-inoshishi (le hoglin) : 40 PV, 1,4 x 1,4, 0,3 de vitesse, 6 d'attaque ; adulte, il fonce sur le joueur
//!   le plus proche qu'il voit a 16 blocs ; il frappe toutes les deux secondes de 3 a 8 (la moitie de son attaque,
//!   plus 0 a 5) et projette sa victime en l'air (HoglinBase.throwTarget) ; le petit ne frappe que d'un demi-point,
//!   sans projeter, et n'attaque pas ;
//! - frappe, l'adulte s'en prend a qui l'a frappe et y entraine les adultes qui le voient ; le petit s'enfuit ;
//! - il fuit le voile d'un portail de Yomi, le champignon asagi (en pot aussi) et le tōrō de rappel a 8 blocs (4 en
//!   hauteur), et n'attaque pas tant qu'il en est pres (hoglin_repellents) ;
//! - le lycoris rouge (le champignon carmin) le fait suivre et s'accoupler ; un sur cinq nait petit ;
//! - hors de Yomi, au bout de 15 s, il se change en tatari-gami (Hoglin.finishConversion) ;
//! - il laisse 2 a 4 viandes (cuites s'il brulait) et 0 a 1 cuir, plus 0 a 1 par niveau de Butin chacun ; le petit,
//!   rien ; il nait dans le bois de higanbana (9, par trois ou quatre), a toute lumiere ;
//! - le tatari-gami (le zoglin), le sanglier maudit : memes PV, meme coup, mais il s'en prend a tout ce qui vit et
//!   qu'il voit a 16 blocs, joueurs et creatures, sauf les siens et la lanterne hantee ; le petit aussi attaque ;
//!   c'est un mort-vivant ; il laisse 1 a 3 chairs avariees (plus 0 a 1 par niveau de Butin).
use super::*;
use compagnons::Foe;

/// Deux secondes entre deux coups (MeleeAttack.create(40)).
const HIT_CD: i32 = 40;
/// Hors de Yomi, sa conversion au bout de 300 ticks.
const CONVERT: i32 = 300;
/// Sa portee de vue.
const SIGHT: f64 = 16.0;

/// L'etat d'un yama-inoshishi ou d'un tatari-gami.
#[derive(Clone, Copy, Default)]
pub(crate) struct Inoshishi {
    /// Ticks passes hors de Yomi.
    pub(crate) away: i32,
    hit_cd: i32,
    scan: i32,
    /// Le voile de portail le plus proche, qu'il fuit.
    repel: Option<Vec3>,
}
crate::coutures::suit!(Inoshishi: repel);

/// Les deux sangliers de Yomi.
pub(crate) fn boar(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::YAMA_INOSHISHI | mk::TATARIGAMI)
}

/// Ce qu'ils laissent.
pub(crate) fn loot(kind: shared::mobs::Espece, fire: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let extra = |rng: &mut Rng| (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    let list = if kind == mk::TATARIGAMI {
        vec![(items::ROTTEN, rng.range(1, 4) + extra(rng))]
    } else {
        let meat = rng.range(2, 5) + extra(rng);
        let leather = rng.range(0, 2) + extra(rng);
        vec![(if fire { items::COOKED_MEAT } else { items::RAW_MEAT }, meat), (items::LEATHER, leather)]
    };
    list.into_iter().filter(|(_, n)| *n > 0).map(|(id, n)| Stack::new(id, n as u8)).collect()
}

/// Le coup (HoglinBase.hurtAndThrowTarget) : l'adulte frappe de la moitie de son attaque plus 0 a 5, le petit d'un
/// demi-point.
pub(crate) fn blow(baby: bool, rng: &mut Rng) -> f64 {
    if baby {
        0.5
    } else {
        let a = mk::melee(mk::YAMA_INOSHISHI);
        a / 2.0 + rng.range(0, a as i32) as f64
    }
}

/// La projection (HoglinBase.throwTarget), en blocs par seconde : vers l'avant, 0,2 a 0,7 bloc par tick, tourne de
/// -10 a 10 degres ; vers le haut, 0 a 0,5.
pub(crate) fn throw(dir: Vec3, resist: f64, rng: &mut Rng) -> Vec3 {
    let k = 1.0 - resist;
    if k <= 0.0 {
        return Vec3::ZERO;
    }
    let turn = ((rng.range(0, 21) - 10) as f64).to_radians();
    let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero() * k * (rng.d() * 0.5 + 0.2);
    let (s, c) = turn.sin_cos();
    let flat = Vec3::new(flat.x * c + flat.z * s, 0.0, flat.z * c - flat.x * s);
    (flat + Vec3::Y * k * rng.d() * 0.5) * 20.0
}

impl Server {
    /// Un yama-inoshishi qui nait : un sur cinq est un petit (Hoglin.finalizeSpawn).
    pub(crate) fn boar_finalize(&mut self, id: u32) {
        if self.rng.d() < 0.2 {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::YAMA_INOSHISHI) {
                m.age = -mk::BABY_TIME;
                let msg = Self::mob_msg(m);
                self.broadcast(msg, None);
            }
        }
    }

    /// Ce qu'il fuit le plus proche, a 8 blocs (4 en hauteur), cherche toutes les secondes : le voile d'un portail, le
    /// champignon asagi (en pot aussi), le tōrō de rappel.
    fn boar_repellent(&self, at: Vec3) -> Option<Vec3> {
        let c = cell(at);
        let mut best: Option<(f64, Vec3)> = None;
        for dy in -4..=4 {
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                    let repels = |(b, m): (blocks::B, u8)| {
                        (b == ABYSS_PORTAL && m & 2 != 0)
                            || b == shared::yomi::ASAGI_TAKE
                            || b == shared::tamashii::ANCHOR
                            || (b == shared::hachi::HACHI && shared::hachi::plant(m) == Some(shared::yomi::ASAGI_TAKE))
                    };
                    if self.world.get(p).is_some_and(repels) {
                        let v = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
                        let d = v.distance_squared(at);
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, v));
                        }
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// Un sanglier de Yomi frappe par un joueur (HoglinAi.wasHurtBy) : le petit s'enfuit 5 a 20 s, et les adultes qui
    /// le voient chargent ; l'adulte charge, et y entraine les adultes qui le voient.
    pub(crate) fn boar_struck(&mut self, mob_id: u32, player: u32) {
        let fair = self.clients.get(&player).is_some_and(|c| !c.dead && !shared::rules::invulnerable(c.mode));
        let Some(from) = self.clients.get(&player).map(|c| Vec3::from(c.pos)) else { return };
        let flee = self.rng.range(5, 21) as f64;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.hp > 0.0 && boar(m.kind)) else { return };
        let (kind, at) = (m.kind, m.pos);
        if kind == mk::YAMA_INOSHISHI && m.age < 0.0 {
            (m.panic, m.flee_from) = (flee, from);
        } else if fair {
            m.nob.foe = Some(Foe::Player(player));
        }
        if !fair || kind != mk::YAMA_INOSHISHI {
            return;
        }
        let eye = at + Vec3::Y * 1.2;
        let seen: Vec<u32> = self
            .mobs
            .iter()
            .filter(|o| o.id != mob_id && o.kind == mk::YAMA_INOSHISHI && o.age >= 0.0 && o.hp > 0.0 && o.pos.distance(at) <= SIGHT)
            .filter(|o| shared::path::sees(&self.world, eye, o.pos + Vec3::Y * 1.2))
            .map(|o| o.id)
            .collect();
        for o in self.mobs.iter_mut().filter(|o| seen.contains(&o.id)) {
            // Seulement s'il n'a pas plus pres a charger.
            let mine = match o.nob.foe {
                Some(Foe::Player(p)) => self.clients.get(&p).map(|c| c.loin_de(o.pos)),
                _ => None,
            };
            if mine.is_none_or(|d| d > from.distance(o.pos)) {
                o.nob.foe = Some(Foe::Player(player));
            }
        }
    }

    /// La demo : un yama-inoshishi, son petit et un tatari-gami sur la mousse pourpre du bois de higanbana.
    pub(crate) fn demo_inoshishi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..12 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { CRIMSON_MOSS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        for (x, z, kind, baby) in [(-2.2, 7.0, mk::YAMA_INOSHISHI, false), (0.4, 5.0, mk::YAMA_INOSHISHI, true), (2.6, 7.5, mk::TATARIGAMI, false)] {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + z), 0.0, mk::max_hp(kind));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI + 0.5;
                if baby {
                    m.age = -mk::BABY_TIME;
                }
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de sanglier de Yomi : sa conversion, sa cible, sa fuite, sa charge.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn boar_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let yama = m.kind == mk::YAMA_INOSHISHI;
        let baby = m.age < 0.0;
        m.ino.hit_cd -= 1;
        // Hors de Yomi, le yama-inoshishi devient tatari-gami.
        if yama && self.srv.dim != shared::terre::YOMI {
            m.ino.away += 1;
            if m.ino.away > CONVERT {
                m.kind = mk::TATARIGAMI;
                m.hp = m.max_hp();
                (m.target, m.nob.foe, m.panic, m.love) = (None, None, 0.0, 0.0);
                acts.push(Act::Send(Server::mob_msg(m)));
                self.sound(cell(m.pos), shared::proto::sound::INOSHISHI, 2);
                return None;
            }
        } else {
            m.ino.away = 0;
        }
        // Le petit qui a peur fuit (voir `boar_struck`).
        if m.panic > 0.0 {
            return None;
        }
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
        }
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8, 0.3)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h, b.hw)),
        };
        let range = m.follow_range();
        if m.nob.foe.is_some_and(|f| at(f).is_none_or(|(p, _, _)| p.distance(m.pos) > range * 2.0)) {
            m.nob.foe = None;
        }
        // Le voile d'un portail : il le fuit, et n'attaque pas.
        if yama {
            m.ino.scan -= 1;
            if m.ino.scan <= 0 {
                m.ino.scan = 20;
                m.ino.repel = self.boar_repellent(m.pos);
            }
            if let Some(r) = m.ino.repel {
                m.nob.foe = None;
                let away = Vec3::new(m.pos.x - r.x, 0.0, m.pos.z - r.z).normalize_or_zero();
                return Some((away * speed, Some(away)));
            }
        }
        // Le petit yama-inoshishi n'attaque pas.
        if yama && baby {
            m.nob.foe = None;
            return None;
        }
        let eye = m.pos + Vec3::Y * m.dims().1 * 0.85;
        if m.nob.foe.is_none() && self.rng.range(0, 10) == 0 {
            let sees = |p: Vec3, h: f64| shared::path::sees(&self.srv.world, eye, p + Vec3::Y * h * 0.85);
            let near = |a: &Vec3, b: &Vec3| a.distance(m.pos).total_cmp(&b.distance(m.pos));
            let player = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) <= SIGHT && sees(p.1, 1.8)).min_by(|a, b| near(&a.1, &b.1)).map(|p| (Foe::Player(p.0), p.1));
            // Le tatari-gami s'en prend aussi a toute creature, sauf les siens et la lanterne hantee.
            let mob = (!yama)
                .then(|| {
                    scene
                        .bodies
                        .iter()
                        .filter(|b| b.id != m.id && !matches!(b.kind, mk::TATARIGAMI | mk::BOMBYX) && !mk::spectral(b.kind) && !mk::vehicle(b.kind))
                        .filter(|b| b.pos.distance(m.pos) <= SIGHT && sees(b.pos, b.h))
                        .min_by(|a, b| near(&a.pos, &b.pos))
                        .map(|b| (Foe::Mob(b.id), b.pos))
                })
                .flatten();
            m.nob.foe = match (player, mob) {
                (Some(p), Some(b)) => Some(if p.1.distance(m.pos) <= b.1.distance(m.pos) { p.0 } else { b.0 }),
                (p, b) => p.or(b).map(|x| x.0),
            };
        }
        let foe = m.nob.foe?;
        let (goal, h, thw) = at(foe)?;
        let (hw, mh) = m.dims();
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let reach = flat.x.abs() < hw + thw + 0.8 && flat.z.abs() < hw + thw + 0.8 && goal.y < m.pos.y + mh && goal.y + h > m.pos.y;
        let want = if flat.length() > hw + thw + 0.3 { steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
        if reach && m.ino.hit_cd <= 0 && shared::path::sees(&self.srv.world, eye, goal + Vec3::Y * h * 0.85) {
            m.ino.hit_cd = HIT_CD;
            let dmg = blow(baby, &mut self.rng);
            let fling = if baby { Vec3::ZERO } else { throw(dir, 0.0, &mut self.rng) };
            let knock = dir * 7.0 + Vec3::Y * 4.5 + fling;
            acts.push(match foe {
                Foe::Player(p) => Act::Hurt(p, dmg, knock, m.id),
                Foe::Mob(v) => Act::Hack(v, dmg, knock, m.id),
            });
            self.sound(cell(m.pos), shared::proto::sound::INOSHISHI, if yama { 0 } else { 1 });
        }
        Some((want, Some(dir)))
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
        }
    }

    /// D12e : le yama-inoshishi charge le joueur, frappe de 3 a 8 toutes les deux secondes et le projette ; frappe,
    /// il entraine les siens ; le petit fuit ; le voile d'un portail le repousse ; hors de Yomi il devient tatari-gami.
    #[test]
    fn the_yama_inoshishi_charges_throws_and_turns() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.dim = 1;
        let y = ground(&mut srv);
        assert_eq!((mk::max_hp(mk::YAMA_INOSHISHI), mk::melee(mk::YAMA_INOSHISHI), mk::size(mk::YAMA_INOSHISHI)), (40.0, 6.0, (0.7, 1.4)));
        let mut rng = Rng::new(3);
        let hits: Vec<f64> = (0..3000).map(|_| blow(false, &mut rng)).collect();
        assert!(hits.iter().all(|d| (3.0..=8.0).contains(d)) && hits.contains(&3.0) && hits.contains(&8.0));
        assert_eq!(blow(true, &mut rng), 0.5);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 18.5]);
        c.ready = true;
        c.dim = 1;
        srv.clients.insert(1, c);
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(8.5, y, 6.5), 0.0, 40.0);
        let (mut times, mut lifted) = (Vec::new(), false);
        for t in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            let c = srv.clients.get_mut(&1).unwrap();
            c.inv_t = 0.0;
            if c.hp < 20.0 {
                assert!((3.0..=8.0).contains(&(20.0 - c.hp)), "{}", c.hp);
                times.push(t);
                c.hp = 20.0;
            }
            if times.len() >= 3 {
                break;
            }
        }
        lifted |= rx.try_iter().any(|m| matches!(m, ServerMsg::Knock { vel } if vel[1] > 4.6));
        assert!(times.len() >= 3 && times.windows(2).all(|w| w[1] - w[0] >= HIT_CD as usize), "{times:?}");
        assert!(lifted, "il projette sa victime");
        srv.mobs.clear();
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 30.5];
        // Frappe, il entraine l'adulte qui le voit ; le petit, lui, s'enfuit.
        let (a, b, kid) = (srv.next_drop, srv.next_drop + 1, srv.next_drop + 2);
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(4.5, y, 6.5), 0.0, 40.0);
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(10.5, y, 6.5), 0.0, 40.0);
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(14.5, y, 6.5), 0.0, 40.0);
        srv.mobs.iter_mut().find(|m| m.id == kid).unwrap().age = -mk::BABY_TIME;
        srv.boar_struck(a, 1);
        srv.boar_struck(kid, 1);
        let foe = |srv: &Server, id: u32| srv.mobs.iter().find(|m| m.id == id).unwrap().nob.foe;
        assert!(matches!(foe(&srv, a), Some(Foe::Player(1))) && matches!(foe(&srv, b), Some(Foe::Player(1))));
        assert!(foe(&srv, kid).is_none() && srv.mobs.iter().find(|m| m.id == kid).unwrap().panic >= 5.0);
        srv.mobs.clear();
        // Le voile d'un portail a 5 blocs : il s'en eloigne et ne charge pas.
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 12.5];
        srv.world.set([8, y as i32, 2], ABYSS_PORTAL, 2);
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(8.5, y, 6.5), 0.0, 40.0);
        tick(&mut srv, 40);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.pos.z > 7.5 && m.nob.foe.is_none(), "{:?}", m.pos);
        srv.world.set([8, y as i32, 2], AIR, 0);
        srv.mobs.clear();
        srv.clients.clear();
        // Hors de Yomi, au bout de 15 s, il devient tatari-gami.
        srv.dim = 0;
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(8.5, y, 6.5), 0.0, 40.0);
        tick(&mut srv, CONVERT as usize);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().kind, mk::YAMA_INOSHISHI);
        tick(&mut srv, 2);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().kind, mk::TATARIGAMI);
        srv.mobs.clear();
        // Le lycoris rouge le nourrit ; un sur cinq nait petit ; son butin.
        assert!(mk::food(mk::YAMA_INOSHISHI, FLOWER as shared::items::Id) && mk::mates(mk::YAMA_INOSHISHI, mk::YAMA_INOSHISHI) && !mk::food(mk::TATARIGAMI, FLOWER as shared::items::Id));
        let mut babies = 0;
        for _ in 0..1000 {
            let born = srv.next_drop;
            srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(8.5, y, 6.5), 0.0, 40.0);
            srv.monster_finalize(born);
            babies += srv.mobs.iter().find(|m| m.id == born).unwrap().age.is_sign_negative() as u32;
            srv.mobs.clear();
        }
        assert!((150..250).contains(&babies), "{babies}");
        let drops = loot(mk::YAMA_INOSHISHI, true, 0, &mut rng);
        assert!(drops.iter().any(|s| s.id == items::COOKED_MEAT && (2..=4).contains(&s.n)));
        assert!(loot(mk::TATARIGAMI, false, 0, &mut rng).iter().all(|s| s.id == items::ROTTEN && (1..=3).contains(&s.n)));
    }

    /// D12e : le tatari-gami s'en prend a toute creature qu'il voit, pas aux siens ni a la lanterne hantee.
    #[test]
    fn the_tatarigami_hates_all_that_lives() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        assert!(crate::undead(mk::TATARIGAMI) && !crate::undead(mk::YAMA_INOSHISHI));
        let t = srv.next_drop;
        srv.spawn_mob(mk::TATARIGAMI, Vec3::new(8.5, y, 6.5), 0.0, 40.0);
        srv.spawn_mob(mk::TATARIGAMI, Vec3::new(6.5, y, 6.5), 0.0, 40.0);
        srv.spawn_mob(mk::BOMBYX, Vec3::new(10.5, y, 6.5), 0.0, 20.0);
        let cow = srv.next_drop;
        srv.spawn_mob(mk::COW, Vec3::new(8.5, y, 14.5), 0.0, 10.0);
        let mut hurt = false;
        for _ in 0..300 {
            srv.tick += 1;
            srv.tick_mobs();
            hurt |= srv.mobs.iter().find(|m| m.id == cow).is_none_or(|m| m.hp < 10.0);
            if hurt {
                break;
            }
        }
        assert!(hurt, "le cerf est charge");
        let m = srv.mobs.iter().find(|m| m.id == t).unwrap();
        assert!(matches!(m.nob.foe, Some(Foe::Mob(c)) if c == cow));
    }
}
