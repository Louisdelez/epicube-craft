//! Le mejiro, l'oiseau compagnon aux yeux cercles de blanc (Parrot de Minecraft 26.3 : Parrot.mobInteract,
//! Parrot.imitateNearbyMobs, LandOnOwnersShoulderGoal, FollowOwnerGoal, FollowMobGoal,
//! WaterAvoidingRandomFlyingGoal, Player.removeEntitiesOnShoulder) :
//! - 6 PV, 0,5 x 0,9 ; il vole, plane en tombant et ne craint pas les chutes ; il ne s'accouple pas ;
//! - cinq robes (rouge, bleue, verte, bleu clair, grise), tirees au hasard ; il nait dans la bambouseraie (la
//!   jungle de bambous : 40 sur 172 de ses animaux, ici 17 sur 75), par 1 ou 2, sur l'herbe, les feuilles ou le bois ;
//! - sauvage, les graines l'apprivoisent (une chance sur dix par graine) : le riz, la kabocha, la suika, le kabu,
//!   la kagaribibana, l'utsubo ; le biscuit au kakao le tue, apprivoise ou non ;
//! - son maitre le fait s'asseoir ou se relever (pas en vol) ; il suit son maitre des 5 blocs, jusqu'a 1, et le
//!   rejoint d'un bond au-dela de 12 ; il suit les autres creatures a 7 blocs, jusqu'a 3 ; sinon il vole d'arbre en
//!   arbre, et se pose souvent ;
//! - quand son corps touche celui de son maitre (au sol, pas en vol, pas dans l'eau, pas a cheval), il se pose sur
//!   son epaule, la gauche d'abord : il y est hors d'atteinte ; il s'envole quand son maitre tombe (plus d'un
//!   demi-bloc, un saut suffit), est blesse, entre dans l'eau, vole, plane, dort ou passe spectateur ; il ne s'y
//!   repose pas avant 5 secondes ;
//! - une fois sur 800 par tick, il imite la voix d'un monstre a 20 blocs ; tres rarement, celle d'un monstre qui
//!   n'est pas la ; jamais en paisible ;
//! - frappe, il s'envole plus haut ;
//! - mort, il laisse 1 ou 2 plumes ; 1 a 3 points d'experience.
use super::*;
use shared::mobs::mejiro as st;

/// Les bruits du mejiro (`sound::MEJIRO`).
pub const S_EAT: u8 = 1;
pub const S_FLAP: u8 = 2;
pub const S_LEAVE: u8 = 3;
pub const S_LAND: u8 = 4;
pub const S_COOKIE: u8 = 5;
/// 16 + genre : il imite la voix de ce monstre.
pub const S_IMITATE: u8 = 16;

/// 5 secondes avant de se reposer sur une epaule (ShoulderRidingEntity.canSitOnShoulder : 100 ticks).
const LAND_COOLDOWN: i32 = 100;
/// En vol : vers son maitre, ou au hasard (FlyingMoveControl : 4,44 × 0,4 de vitesse de vol × 1,0).
const FLY: f64 = 1.78;
const WANDER: f64 = 1.78;

#[derive(Clone, Debug, Default)]
pub(crate) struct Mejiro {
    /// Sur l'epaule de ce joueur : 0 la gauche, 1 la droite.
    pub(crate) perch: Option<(u32, usize)>,
    /// Les PV de son maitre au dernier tick : blesse, il le fait s'envoler.
    owner_hp: f64,
    pub(crate) cooldown: i32,
    goal: Option<Vec3>,
    pub(crate) flying: bool,
    follow: Option<u32>,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Mejiro: goal);

/// Les monstres dont il imite la voix (Parrot.MOB_SOUND_MAP) : pas le yurei (l'enderman) ni le gaki, mais le kusare-uma.
pub(crate) fn imitates(kind: shared::mobs::Espece) -> bool {
    (mk::hostile(kind) && !matches!(kind, mk::SHADE | mk::GAKI)) || kind == mk::KUSARE_UMA
}

const IMITATED: [shared::mobs::Espece; 27] = [mk::KAMAITACHI, mk::KODAMA_MOB, mk::TSUKIMONO, mk::MAKURA, mk::ISHI_MUSHI, mk::TAMA_MUSHI, mk::ZOMBIE, mk::SUNA_ONI, mk::FUNAYUREI, mk::SKELETON, mk::YUKI_BUSHI, mk::DORO_BUSHI, mk::KARE_BUSHI, mk::NUPPEPPO, mk::YAMAUBA, mk::SPIDER, mk::BOMBYX, mk::BRAISIER, mk::WYRM, mk::KUSARE_UMA, mk::OKUBI, mk::YOGAN_NUPPE, mk::GASHADOKURO, mk::YAMA_INOSHISHI, mk::TATARIGAMI, mk::INOSHISHI_BITO, mk::INOSHISHI_MUSHA];

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    if m.kind != mk::MEJIRO {
        return None;
    }
    let b = &m.mejiro;
    let flag = |on: bool, bit: i16| if on { bit } else { 0 };
    Some((m.pet.variant % st::VARIANTS) as i16 | flag(b.flying && b.perch.is_none(), st::FLYING) | flag(b.perch.is_some(), st::PERCHED) | flag(m.pet.sitting, st::SITTING))
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.mejiro.shown).then(|| {
        m.mejiro.shown = s;
        s
    })
}

/// Ou se tient l'oiseau sur l'epaule d'un joueur (`side` : 0 la gauche, 1 la droite).
pub(crate) fn shoulder(pos: [f64; 3], yaw: f64, side: usize) -> Vec3 {
    let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let s = if side == 0 { -0.38 } else { 0.38 };
    Vec3::from(pos) + right * s + Vec3::Y * 1.38
}

impl Server {
    /// Les epaules occupees de chaque joueur, refaites au debut du tick des creatures.
    pub(crate) fn mejiro_shoulders(&mut self) {
        for c in self.clients.values_mut() {
            c.shoulders = [None; 2];
        }
        for m in self.mobs.iter().filter(|m| m.kind == mk::MEJIRO && m.hp > 0.0) {
            if let Some((pid, side)) = m.mejiro.perch {
                if let Some(c) = self.clients.get_mut(&pid) {
                    c.shoulders[side.min(1)] = Some(m.id);
                }
            }
        }
    }

    fn in_water_at(&self, p: Vec3) -> bool {
        self.world.liquid(cell(p)).is_some_and(|(b, _)| matches!(b, WATER | LAVA))
    }

    /// Le maitre le garde-t-il sur son epaule ? Sa place, s'il l'y garde.
    fn mejiro_held(&self, m: &Mob, pid: u32, side: usize) -> Option<(Vec3, f64)> {
        let c = self.clients.get(&pid)?;
        let pos = Vec3::from(c.pos);
        let keeps = c.ready
            && !c.dead
            && c.dim == self.dim
            && c.mode != shared::rules::SPECTATOR
            && !c.fly
            && !c.gliding
            && c.sleeping.is_none()
            && c.fall_peak - c.pos[1] <= 0.5
            && c.hp >= m.mejiro.owner_hp - 1e-9
            && !self.in_water_at(pos)
            && !self.in_water_at(pos + Vec3::Y);
        keeps.then(|| (shoulder(c.pos, c.yaw, side), c.hp))
    }

    /// Clic droit sur un mejiro (Parrot.mobInteract). Vrai s'il a ete traite.
    pub(crate) fn mejiro_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (key, creative, item) = (compagnons::owner_key(&c.account), c.mode == shared::rules::CREATIVE, c.held());
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::MEJIRO) else { return false };
        if m.mejiro.perch.is_some() {
            return true;
        }
        let (at, tame, flying) = (m.pos, m.pet.owner.is_some(), m.mejiro.flying);
        let mine = m.pet.owner.as_deref() == Some(key.as_str());
        let seed = item.is_some_and(|h| mk::food(mk::MEJIRO, h));
        let eat = if item == Some(items::KUKKI) {
            // Le biscuit au kakao le tue.
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                m.hp = 0.0;
                m.slayer = Some((id, 0));
            }
            self.broadcast(ServerMsg::MobHurt { id: mob_id }, None);
            self.sound(cell(at), shared::proto::sound::MEJIRO, S_COOKIE);
            true
        } else if seed && !tame {
            // Une graine : une chance sur dix de l'apprivoiser.
            self.sound(cell(at), shared::proto::sound::MEJIRO, S_EAT);
            let won = self.rng.range(0, 10) == 0;
            if won {
                self.tame_pet_mob(mob_id, key);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.pet.sitting = false;
                }
            }
            self.info(id, if won { "Le mejiro vous a adopté" } else { "Le mejiro picore la graine" });
            true
        } else if tame && mine && !flying {
            // Son maitre le fait s'asseoir ou se relever.
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                m.pet.sitting = !m.pet.sitting;
                m.pet.following = false;
                m.mejiro.goal = None;
            }
            return true;
        } else {
            return false;
        };
        if eat && !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                if let Some(st) = c.inv[c.sel] {
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                    c.inv_dirty = true;
                }
            }
        }
        true
    }

    /// EPICUBE_DEMO=mejiro : une clairiere devant le joueur ; les cinq robes, assises, l'une sur une souche, une qui
    /// s'envole.
    pub(crate) fn demo_mejiro(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.set([o[0] + 2, o[1], o[2] + 5], LOG, 0);
        self.world.updates.clear();
        for (v, (x, y, z)) in [(-3.0, 0.0, 5.0), (-1.5, 0.0, 6.0), (2.0, 1.0, 5.0), (0.0, 2.2, 6.0), (3.5, 0.0, 6.5)].into_iter().enumerate() {
            let id = self.next_drop;
            self.spawn_mob(mk::MEJIRO, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64 + y, o[2] as f64 + z + 0.5), 0.0, 6.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.variant = v as u8;
                m.yaw = std::f64::consts::PI;
                m.pet.owner = Some("*".to_string());
                m.pet.sitting = v != 3;
                m.mejiro.flying = v == 3;
                m.mejiro.goal = (v == 3).then(|| m.pos + Vec3::new(1.0, 5.0, 4.0));
                m.mejiro.cooldown = i32::MAX;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// LandOnOwnersShoulderGoal : son corps touche celui de son maitre, au sol ; une epaule libre, la gauche d'abord.
    fn mejiro_lands(&mut self, m: &mut Mob, oid: u32) -> bool {
        if m.pet.sitting || m.leash.to.is_some() || m.mejiro.cooldown > 0 {
            return false;
        }
        let (hw, h) = m.dims();
        let Some(c) = self.srv.clients.get(&oid) else { return false };
        let p = Vec3::from(c.pos);
        if !c.ready || c.dead || !c.on_ground || c.fly || c.mode == shared::rules::SPECTATOR || c.riding.is_some() || c.sleeping.is_some() || self.in_water_at(p) {
            return false;
        }
        let touch = (m.pos.x - p.x).abs() < hw + 0.3 && (m.pos.z - p.z).abs() < hw + 0.3 && m.pos.y < p.y + 1.8 && m.pos.y + h > p.y;
        if !touch {
            return false;
        }
        let Some(side) = (0..c.shoulders.len()).find(|i| c.shoulders[*i].is_none() && !self.part.epaules.contains(&(oid, *i))) else { return false };
        let (hp, at) = (c.hp, shoulder(c.pos, c.yaw, side));
        self.part.epaules.insert((oid, side));
        let id = m.id;
        self.plus(move |s| {
            if let Some(c) = s.clients.get_mut(&oid) {
                c.shoulders[side] = Some(id);
            }
        });
        m.mejiro.perch = Some((oid, side));
        m.mejiro.owner_hp = hp;
        m.mejiro.goal = None;
        m.mejiro.flying = false;
        m.pet.following = false;
        m.pos = at;
        m.vel = Vec3::ZERO;
        self.sound(cell(at), shared::proto::sound::MEJIRO, S_LAND);
        true
    }

    /// Parrot.imitateNearbyMobs et getAmbient : la voix d'un monstre proche, rarement celle d'un absent.
    fn mejiro_imitate(&mut self, m: &Mob, scene: &compagnons::Scene) {
        if self.srv.rules.difficulty == shared::rules::PEACEFUL {
            return;
        }
        let kind = if self.rng.range(0, 800) == 0 {
            let near: Vec<shared::mobs::Espece> = scene.bodies.iter().filter(|b| imitates(b.kind) && b.pos.distance(m.pos) <= 20.0).map(|b| b.kind).collect();
            (!near.is_empty()).then(|| near[self.rng.range(0, near.len() as i32) as usize])
        } else if self.rng.range(0, 100_000) == 0 {
            Some(IMITATED[self.rng.range(0, IMITATED.len() as i32) as usize])
        } else {
            None
        };
        if let Some(k) = kind {
            self.sound(cell(m.pos), shared::proto::sound::MEJIRO, u8::try_from(k).map_or(0, |k| S_IMITATE + k));
        }
    }

    /// Un lieu ou voler : la cime d'un arbre a 8 blocs si l'on en trouve une, sinon un point au-dessus du sol.
    fn mejiro_spot(&mut self, at: Vec3) -> Option<Vec3> {
        let c = cell(at);
        let mut plain = None;
        for _ in 0..10 {
            let (x, z) = (c[0] + self.rng.range(-8, 9), c[2] + self.rng.range(-8, 9));
            for y in (c[1] - 6..=c[1] + 6).rev() {
                let Some((b, bm)) = self.srv.world.get([x, y, z]) else { break };
                if b == AIR {
                    continue;
                }
                if matches!(b, WATER | LAVA) || !blocks::solid(b, bm) {
                    break;
                }
                let top = Vec3::new(x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5);
                if shared::woods::is_leaves(b) || shared::woods::is_log(b) {
                    return Some(top);
                }
                if plain.is_none() {
                    plain = Some(top + Vec3::Y * self.rng.range(0, 4) as f64);
                }
                break;
            }
        }
        plain
    }

    /// Un tick de mejiro.
    pub(super) fn mejiro_step(&mut self, m: &mut Mob, scene: &compagnons::Scene) {
        let (hw, h) = m.dims();
        m.mejiro.cooldown -= 1;
        self.mejiro_imitate(m, scene);
        // Sur l'epaule : il y reste tant que son maitre l'y garde.
        if let Some((pid, side)) = m.mejiro.perch {
            if let Some((at, hp)) = self.mejiro_held(m, pid, side) {
                m.mejiro.owner_hp = hp;
                m.pos = at;
                m.vel = Vec3::ZERO;
                m.on_ground = false;
                m.yaw = self.srv.clients.get(&pid).map_or(m.yaw, |c| c.yaw);
                return;
            }
            m.mejiro.perch = None;
            m.mejiro.cooldown = LAND_COOLDOWN;
            m.mejiro.flying = true;
            self.plus(move |s| {
                if let Some(c) = s.clients.get_mut(&pid) {
                    c.shoulders[side.min(1)] = None;
                }
            });
            self.sound(cell(m.pos), shared::proto::sound::MEJIRO, S_LEAVE);
        }
        let owner = m.pet.owner.as_ref().and_then(|k| scene.owners.get(k)).map(|o| (o.id, o.pos));
        let mut want: Option<(Vec3, f64)> = None;
        if m.panic > 0.0 {
            // Frappe : il s'envole plus haut, loin de qui l'a frappe.
            m.panic -= DT;
            if m.mejiro.goal.is_none_or(|g| g.y < m.pos.y) {
                let away = Vec3::new(m.pos.x - m.flee_from.x, 0.0, m.pos.z - m.flee_from.z).normalize_or_zero();
                m.mejiro.goal = Some(m.pos + away * 5.0 + Vec3::Y * 4.0);
            }
            m.pet.sitting = false;
        } else if !m.pet.sitting {
            if let Some((oid, opos)) = owner {
                if self.mejiro_lands(m, oid) {
                    return;
                }
                // FollowOwnerGoal (1, 5, 1) : des 5 blocs jusqu'a 1 ; au-dela de 12, d'un bond.
                let d = opos.distance(m.pos);
                if !m.pet.following && d > 5.0 && m.leash.to.is_none() {
                    m.pet.following = true;
                }
                if m.pet.following {
                    if d < 1.0 {
                        m.pet.following = false;
                    } else if d > 12.0 {
                        if compagnons::leap_to(&self.srv.world, m, opos, &mut self.rng) {
                            m.vel = Vec3::ZERO;
                        }
                    } else {
                        want = Some((opos + Vec3::Y * 0.5, FLY));
                        m.mejiro.goal = None;
                    }
                }
            }
            // FollowMobGoal (1, 3, 7) : une autre creature a 7 blocs, jusqu'a 3.
            if want.is_none() {
                if m.mejiro.follow.is_some_and(|f| scene.body(f).is_none_or(|b| b.pos.distance(m.pos) > 7.0)) {
                    m.mejiro.follow = None;
                }
                if m.mejiro.follow.is_none() && self.rng.range(0, 40) == 0 {
                    m.mejiro.follow = scene
                        .bodies
                        .iter()
                        .filter(|b| b.id != m.id && b.kind != mk::MEJIRO && b.pos.distance(m.pos) <= 7.0)
                        .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                        .map(|b| b.id);
                }
                if let Some(b) = m.mejiro.follow.and_then(|f| scene.body(f)) {
                    if b.pos.distance(m.pos) > 3.0 {
                        want = Some((b.pos + Vec3::Y * b.h, WANDER));
                        m.mejiro.goal = None;
                    }
                }
            }
            // Sinon, de temps en temps, il s'envole vers un arbre.
            if want.is_none() && m.mejiro.goal.is_none() && m.on_ground && self.rng.range(0, 120) == 0 {
                m.mejiro.goal = self.mejiro_spot(m.pos);
            }
        } else {
            m.mejiro.goal = None;
        }
        if m.mejiro.goal.is_some_and(|g| g.distance(m.pos) < 0.8) {
            m.mejiro.goal = None;
        }
        let target = want.or(m.mejiro.goal.map(|g| (g, WANDER)));
        if let Some((t, speed)) = target {
            let d = t - m.pos;
            let v = if d.length() < 0.6 { Vec3::ZERO } else { d.normalize_or_zero() * speed };
            m.vel += (v - m.vel) * 0.15;
            m.mejiro.flying = true;
            if self.rng.range(0, 30) == 0 {
                self.sound(cell(m.pos), shared::proto::sound::MEJIRO, S_FLAP);
            }
        } else {
            // Il plane en tombant.
            m.vel.x *= 0.8;
            m.vel.z *= 0.8;
            m.vel.y = (m.vel.y - 9.8 * DT).max(-1.8);
        }
        // Il fuit l'eau vers le haut.
        if self.in_water_at(m.pos) {
            m.vel.y = m.vel.y.max(2.0);
        }
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        if m.on_ground && target.is_none() {
            m.mejiro.flying = false;
        }
        if r.hit_wall && m.mejiro.goal.is_some() && self.rng.range(0, 20) == 0 {
            m.mejiro.goal = None;
        }
        if m.vel.x.abs() + m.vel.z.abs() > 0.1 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        } else if let Some((_, opos)) = owner.filter(|_| !m.pet.sitting) {
            let d = opos - m.pos;
            if d.length() < 8.0 && d.length() > 0.1 {
                m.yaw = d.x.atan2(d.z);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn glade() -> (Server, Vec3) {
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
                for dy in 0..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn bird(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// D9p : les graines l'apprivoisent (une sur dix), le biscuit le tue ; il ne tombe pas, il plane.
    #[test]
    fn seeds_tame_and_cookies_kill() {
        let (mut srv, at) = glade();
        let id = srv.next_drop;
        srv.spawn_mob(mk::MEJIRO, at + Vec3::Y * 6.0, 0.0, 6.0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 1.5, at.y, at.z]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(items::SEEDS, 64));
        cl.inv[1] = Some(Stack::new(items::KUKKI, 1));
        srv.clients.insert(1, cl);
        srv.clients.get_mut(&1).unwrap().pos = [at.x + 30.0, at.y, at.z];
        for _ in 0..200 {
            srv.tick_mobs();
        }
        let m = bird(&srv, id);
        assert_eq!(m.hp, 6.0, "pas de mal en tombant");
        assert!(m.on_ground || m.mejiro.flying, "pose ou en vol");
        srv.clients.get_mut(&1).unwrap().pos = [m.pos.x + 1.5, m.pos.y, m.pos.z];
        let mut fed = 0;
        while bird(&srv, id).pet.owner.is_none() && fed < 64 {
            srv.interact(1, id);
            fed += 1;
        }
        assert!(bird(&srv, id).pet.owner.is_some(), "apprivoise apres {fed} graines");
        assert!(!bird(&srv, id).pet.sitting, "il ne s'assied pas en etant apprivoise");
        assert!(bird(&srv, id).love <= 0.0, "il ne s'accouple pas");
        srv.clients.get_mut(&1).unwrap().sel = 1;
        srv.interact(1, id);
        srv.tick_mobs();
        assert!(!srv.mobs.iter().any(|m| m.id == id), "le biscuit l'a tue");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::FEATHER), "une plume");
    }

    /// D9p : il se pose sur l'epaule de son maitre qui le touche, y est hors d'atteinte, et s'envole quand son
    /// maitre saute ; il ne s'y repose pas tout de suite.
    #[test]
    fn it_rides_the_shoulder() {
        let (mut srv, at) = glade();
        let id = srv.next_drop;
        srv.spawn_mob(mk::MEJIRO, at, 0.0, 6.0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x, at.y, at.z]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        let key = compagnons::owner_key(&srv.clients[&1].account);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pet.owner = Some(key);
        m.mejiro.cooldown = 0;
        srv.tick_mobs();
        let m = bird(&srv, id);
        assert_eq!(m.mejiro.perch, Some((1, 0)), "sur l'epaule gauche");
        assert_eq!(m.mejiro.shown & st::PERCHED, st::PERCHED);
        assert!(m.pos.y > at.y + 1.2);
        // Hors d'atteinte.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        let d = taken(m, 5.0);
        assert_eq!(d, 0.0, "pas de mal sur l'epaule");
        // Il suit son maitre qui marche.
        srv.clients.get_mut(&1).unwrap().pos = [at.x + 2.0, at.y, at.z];
        srv.tick_mobs();
        assert!((bird(&srv, id).pos.x - (at.x + 2.0)).abs() < 0.5);
        // Le maitre saute : il s'envole.
        let c = srv.clients.get_mut(&1).unwrap();
        c.on_ground = false;
        c.fall_peak = c.pos[1] + 1.2;
        srv.tick_mobs();
        assert_eq!(bird(&srv, id).mejiro.perch, None, "envole");
        assert!(bird(&srv, id).mejiro.cooldown > 90);
        assert!(srv.clients[&1].shoulders.iter().all(|s| s.is_none()));
    }
}
