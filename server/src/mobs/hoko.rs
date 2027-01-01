//! Les hoko, comme les lances de Minecraft 26.3 (PiercingWeapon, KineticWeapon, AttackRange, l'enchantement Lunge) :
//! - l'estoc (clic gauche) ne part qu'une fois l'arme revenue en garde ; il frappe, en ligne droite, tout ce qui se
//!   trouve entre 2 et 4,5 blocs de l'oeil (6,5 en creatif, plus loin d'autant qu'on avance), la boite des cibles
//!   elargie de 0,125 : 1 + le bonus de la matiere, l'enchantement et le recul ; un bloc plus proche que 2 l'arrete ;
//!   le hoko ne mine pas ;
//! - la charge (clic droit tenu, sans ralentir ni empecher de courir) : passe un delai, a chaque tick, ce qui est
//!   dans la ligne est desarconne, repousse ou blesse selon la vitesse du porteur le long de son regard et la
//!   vitesse relative a la cible, chacune dans sa fenetre de temps (voir `items::hoko_stats`) ; chaque cible au plus
//!   une fois toutes les 10 ticks ; degats = 1 + vitesse relative x multiplicateur, arrondi en dessous, plus
//!   l'enchantement ;
//! - l'Elan : apres chaque estoc, a pied, hors de l'eau, sans voler et avec plus de 6 de faim (sauf en creatif), le
//!   porteur est lance en avant de 0,458 bloc par tick et par niveau (le long de son regard, sans la hauteur), y
//!   laisse 4 de fatigue par niveau et un cran d'usure ;
//! - une creature armee d'un hoko (l'oni cavalier) charge comme SpearUseGoal : elle approche sa cible jusqu'a
//!   10 blocs, puis tient son hoko en charge le temps du delai et de la fenetre des degats ; pendant ce temps elle
//!   fonce sur sa cible, s'en ecarte a 6 ou 7 blocs (2 de plus en selle) des qu'elle passe a moins de 2, et revient ;
//!   la charge finie, elle se replie a 9 ou 11 blocs (100 ticks au plus) et recommence. En selle, sa monture va
//!   d'autant plus vite (1,4 pour le kusare-uma). Sa charge frappe de 1 a 2,25 blocs de l'oeil (la moitie de celle
//!   d'un joueur), avec des seuils de vitesse cinq fois moindres ; degats = son attaque de base + la vitesse
//!   relative x le multiplicateur.
use super::*;
use shared::ench::Ench;

/// Ce que vise un coup de hoko.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Cible {
    Mob(u32),
    Joueur(u32),
}

/// Une charge en cours : ticks depuis le debut, et les cibles touchees recemment (et quand).
#[derive(Default)]
pub(crate) struct Charge {
    pub t: u32,
    pub recent: Vec<(Cible, u64)>,
}

/// SpearUseGoal : la charge d'une creature armee d'un hoko.
#[derive(Clone, Debug, Default)]
pub(crate) struct SpearUse {
    /// Ticks de charge restants, une fois engagee (a 10 blocs de sa cible).
    pub engage: Option<u32>,
    /// Le hoko tenu en charge (startUsingItem), depuis `used` ticks.
    pub using: bool,
    pub used: u32,
    /// Ticks de repli, une fois la charge finie.
    pub flee: Option<u32>,
    /// Ou elle s'ecarte.
    pub away: Option<Vec3>,
}
crate::coutures::suit!(SpearUse: away);

/// SpearUseGoal(1, 1, 10, 2) de l'oni : il s'engage a 10 blocs, s'ecarte a moins de 2 ; replis de 6 a 7 blocs, de
/// 9 a 11 a la fin, 2 de plus en selle ; 100 ticks de repli au plus.
const SPEAR_APPROACH: f64 = 10.0;
const SPEAR_IN_RANGE: f64 = 2.0;
const SPEAR_FLEE_MAX: u32 = 100;
/// Ce qu'une creature garde de la portee d'un hoko (mob_factor), et des seuils de vitesse (actionFactor).
const MOB_REACH: f64 = 0.5;
const MOB_PACE: f64 = 0.2;

/// Un point ou s'ecarter (LandRandomPos.getPosAway) : de `lo` a `hi` blocs de la creature, a l'oppose de `from`,
/// a 90 degres pres.
fn away_point(at: Vec3, from: Vec3, lo: f64, hi: f64, rng: &mut Rng) -> Vec3 {
    let mut dir = Vec3::new(at.x - from.x, 0.0, at.z - from.z).normalize_or_zero();
    if dir == Vec3::ZERO {
        let a = rng.d() * std::f64::consts::TAU;
        dir = Vec3::new(a.sin(), 0.0, a.cos());
    }
    let turn = (rng.d() - 0.5) * std::f64::consts::FRAC_PI_2;
    let (s, c) = turn.sin_cos();
    let dir = Vec3::new(dir.x * c + dir.z * s, 0.0, dir.z * c - dir.x * s);
    at + dir * (lo + rng.d() * (hi - lo).max(0.0))
}

/// Un tick de SpearUseGoal pour la creature `m` qui vise `target` : renvoie la vitesse qu'elle veut (en selle, celle
/// que prend sa monture, a sa vitesse de marche pres). `mount` : sa monture (id, genre, vitesse).
#[allow(clippy::too_many_arguments)]
pub(super) fn spear_step(world: &World, m: &mut Mob, target: Vec3, speed: f64, mount: Option<(u32, shared::mobs::Espece, Vec3)>, difficulty: u8, rng: &mut Rng, paths: &mut u32) -> Vec3 {
    let tier = m.hand.and_then(|st| items::hoko(st.id)).unwrap_or(2);
    let k = items::hoko_stats(tier);
    // La charge dure le delai et la fenetre des degats, comptes en ticks de but (un sur deux).
    let span = (k.delay + k.damage.ticks).div_ceil(2) * 2;
    let pace = speed * mk::pace(mount.map_or(1.0, |(_, kind, _)| mk::charge_speed(kind)));
    let saddle = if mount.is_some() { 2.0 } else { 0.0 };
    let dist = m.pos.distance(target);
    let mut st = m.spear.take().unwrap_or_default();
    if st.using {
        st.used += 1;
    }
    if st.engage.is_none() {
        if dist > SPEAR_APPROACH {
            m.spear = Some(st);
            return super::steer(world, m, target, pace, difficulty, rng, paths);
        }
        (st.engage, st.using, st.used) = (Some(span), true, 0);
    }
    if let Some(e) = st.engage.filter(|e| *e > 0) {
        st.engage = Some(e - 1);
        if e == 1 {
            st.using = false;
            st.away = Some(away_point(m.pos, target, (9.0 + saddle - dist).max(0.0), (11.0 + saddle - dist).max(1.0), rng));
            st.flee = Some(1);
        }
    }
    if let Some(f) = st.flee.filter(|f| *f > 0) {
        st.flee = Some(f + 1);
        if f + 1 > SPEAR_FLEE_MAX {
            // Le repli a dure : le but s'acheve (et reprendra au tick suivant).
            return Vec3::ZERO;
        }
    }
    let want = match st.away {
        Some(to) => {
            let want = super::steer(world, m, to, pace, difficulty, rng, paths);
            let arrived = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).length() < 1.5 || m.stuck > 1.0;
            if arrived {
                if st.flee.is_some() {
                    return want;
                }
                st.away = None;
            }
            want
        }
        None => {
            let want = super::steer(world, m, target, pace, difficulty, rng, paths);
            if dist < SPEAR_IN_RANGE {
                st.away = Some(away_point(m.pos, target, 6.0 + saddle - dist, 7.0 + saddle - dist, rng));
            }
            want
        }
    };
    m.spear = Some(st);
    want
}

/// Le regard : yaw et pitch du joueur, en vecteur unitaire.
fn look(c: &Client) -> Vec3 {
    Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos())
}

/// Ou le segment `a` -> `b` entre-t-il dans la boite `lo`..`hi` (de 0 a 1), s'il y entre.
fn enters(a: Vec3, b: Vec3, lo: Vec3, hi: Vec3) -> Option<f64> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for k in 0..3 {
        let (o, v, l, h) = (a[k], d[k], lo[k], hi[k]);
        if v.abs() < 1e-12 {
            if o < l || o > h {
                return None;
            }
            continue;
        }
        let (mut u, mut w) = ((l - o) / v, (h - o) / v);
        if u > w {
            std::mem::swap(&mut u, &mut w);
        }
        t0 = t0.max(u);
        t1 = t1.min(w);
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

impl Server {
    /// La vitesse d'un joueur, en blocs par seconde (KineticWeapon.getMotion) : celle de sa monture s'il en a une.
    pub(crate) fn motion_of(&self, id: u32) -> Vec3 {
        let Some(c) = self.clients.get(&id) else { return Vec3::ZERO };
        match c.riding.and_then(|v| self.mobs.iter().find(|m| m.id == v)) {
            Some(m) => m.vel,
            None => c.known,
        }
    }

    fn motion(&self, t: Cible) -> Vec3 {
        match t {
            Cible::Joueur(p) => self.motion_of(p),
            Cible::Mob(id) => self.mobs.iter().find(|m| m.id == id).map_or(Vec3::ZERO, |m| m.vel),
        }
    }

    /// Ce que touche la ligne d'un hoko (ProjectileUtil.getHitEntitiesAlong) : de `min` a `max` blocs de l'oeil,
    /// prolongee de l'avancee du tick ; rien si un bloc plein se dresse avant `min`.
    pub(crate) fn hoko_line(&self, id: u32) -> Vec<Cible> {
        let Some(c) = self.clients.get(&id) else { return Vec::new() };
        let (min, max, creative_max) = items::HOKO_REACH;
        let max = if c.mode == shared::rules::CREATIVE { creative_max } else { max };
        let dir = look(c);
        let eye = c.eye();
        let ahead = (self.motion_of(id).dot(dir) / TPS as f64).max(0.0);
        let mut len = max + ahead;
        // Le premier bloc qui arrete le corps, pas a pas.
        let mut s = 0.0;
        while s < len {
            let p = eye + dir * s;
            let cell = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
            if self.world.get(cell).is_some_and(|(b, m)| blocks::solid(b, m)) {
                if s < min {
                    return Vec::new();
                }
                len = s;
                break;
            }
            s += 0.05;
        }
        let (from, to) = (eye + dir * min, eye + dir * len);
        let e = items::HOKO_MARGIN;
        let mut hits = Vec::new();
        let rode = c.riding;
        for m in self.mobs.iter().filter(|m| m.hp > 0.0 && Some(m.id) != rode && m.seat.is_none_or(|v| Some(v) != rode)) {
            let (hw, h) = m.dims();
            let lo = m.pos - Vec3::new(hw + e, e, hw + e);
            let hi = m.pos + Vec3::new(hw + e, h + e, hw + e);
            if let Some(t) = enters(from, to, lo, hi) {
                hits.push((t, Cible::Mob(m.id)));
            }
        }
        let pvp = self.pvp && self.game.on(shared::gamerules::PVP);
        for (&p, o) in self.clients.iter() {
            if p == id || !pvp || !o.ready || o.dead || o.dim != c.dim || o.mode == shared::rules::SPECTATOR || (rode.is_some() && o.riding == rode) {
                continue;
            }
            let h = if o.sneaking { 1.5 } else { 1.8 };
            let at = Vec3::from(o.pos);
            if let Some(t) = enters(from, to, at - Vec3::new(0.3 + e, e, 0.3 + e), at + Vec3::new(0.3 + e, h + e, 0.3 + e)) {
                hits.push((t, Cible::Joueur(p)));
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        hits.into_iter().map(|(_, t)| t).collect()
    }

    /// Estoc (le coup d'un PiercingWeapon) : refuse tant que l'arme n'est pas revenue en garde (a 5 ticks pres).
    pub(crate) fn stab(&mut self, id: u32) {
        let now = Instant::now();
        let Some(c) = self.clients.get_mut(&id) else { return };
        let held = c.held();
        if c.dead || c.mode == shared::rules::SPECTATOR || c.blocking || held.and_then(items::hoko).is_none() {
            return;
        }
        let w = items::weapon(held);
        let elapsed = now.duration_since(c.last_hit).as_secs_f64();
        if (elapsed + 5.0 / TPS as f64) * w.speed < 1.0 {
            return;
        }
        let power = items::charge(elapsed, w.speed);
        let ench = c.inv[c.sel].map_or(Ench::NONE, |st| st.ench);
        let base = (w.dmg + c.effects.melee_bonus() + c.attrs.delta(shared::zokusei::ATTACK_DAMAGE, 1.0)).max(0.0) * power;
        c.last_hit = now;
        for t in self.hoko_line(id) {
            self.stab_one(id, t, base, true, true, false, ench);
        }
        self.lunge(id, held, ench);
    }

    /// Un coup de hoko porte a `t` (LivingEntity.stabAttack) : `amount` avant l'enchantement ; blesse, repousse,
    /// desarconne selon ce qui est demande. Renvoie si la cible en a ete affectee.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn stab_one(&mut self, id: u32, t: Cible, amount: f64, hurt: bool, knock: bool, dismount: bool, ench: Ench) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let from = Vec3::from(c.pos);
        let creative = c.mode == shared::rules::CREATIVE;
        let push = 7.0 + 6.0 * ench.level(shared::ench::KNOCKBACK) as f64;
        let mut affected = knock;
        let mut dealt = false;
        match t {
            Cible::Mob(mob) => {
                if self.mobs.iter().any(|m| m.id == mob && mk::vehicle(m.kind)) {
                    if hurt {
                        self.hurt_vehicle(mob, amount, creative, false);
                        affected = true;
                    }
                } else {
                    let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) else { return false };
                    let (armor, tough) = montures::defense(&self.world, m);
                    if hurt && m.hurt_cd <= 0.0 {
                        let dmg = amount + crate::sharp(ench) + crate::bonus_vs(ench, m.kind);
                        let d = super::taken(m, items::mitigate(dmg, armor, tough));
                        m.hp -= d;
                        m.hurt_cd = 0.35;
                        m.slayer = Some((id, ench.level(shared::ench::LOOTING)));
                        if mk::rears(m.kind) && self.rng.range(0, 3) == 0 {
                            m.steed.rear = 20;
                            m.steed.eat = 0;
                        }
                        if m.kind != mk::OKAMI {
                            m.panic = 4.0;
                            m.flee_from = from;
                        }
                        if m.kind == mk::BEE {
                            Self::provoke_bee(m, id, (m.id as f64 * 0.618).fract());
                        }
                        if m.kind == mk::SHADE {
                            m.target = Some(id);
                        }
                        let fire = ench.level(shared::ench::FIRE_ASPECT) as i32;
                        if fire > 0 && m.kind != mk::BRAISIER {
                            m.fire = m.fire.max(80 * fire);
                        }
                        let bane = ench.level(shared::ench::BANE_OF_ARTHROPODS) as f64;
                        if bane > 0.0 && crate::arthropod(m.kind) {
                            m.fx.add(shared::effects::Effect::new(shared::effects::SLOWNESS, 3, (20.0 * (1.5 + self.rng.d() * 0.5 * (bane - 1.0))) as i32));
                        }
                        dealt = true;
                    }
                    if knock {
                        let away = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
                        m.vel += (away * push + Vec3::Y * 5.0) * shared::physics::ELAN;
                    }
                    let seat = m.seat;
                    if dismount && seat.is_some() {
                        m.seat = None;
                        if let Some(v) = self.mobs.iter_mut().find(|v| Some(v.id) == seat) {
                            v.ride.seats.retain(|s| *s != crate::bateau::Seat::Mob(mob));
                        }
                        affected = true;
                    }
                    if dealt {
                        self.broadcast(ServerMsg::MobHurt { id: mob }, None);
                        self.villager_hurt(mob, id);
                        self.nio_struck(mob, compagnons::Foe::Player(id));
                        self.trader_struck(mob, compagnons::Foe::Player(id));
                        self.pet_struck(mob, compagnons::Foe::Player(id));
                        self.pets_rally(id, compagnons::Foe::Mob(mob));
                        self.steed_struck(mob, compagnons::Foe::Player(id));
                    }
                }
            }
            Cible::Joueur(p) => {
                let Some(v) = self.clients.get(&p) else { return false };
                let at = Vec3::from(v.pos);
                let away = Vec3::new(at.x - from.x, 0.0, at.z - from.z).normalize_or_zero();
                let lift = if v.on_ground { 4.5 } else { 1.2 };
                let kick = if knock { away * push + Vec3::Y * lift } else { Vec3::ZERO };
                if hurt {
                    self.blame = self.clients.get(&id).map(|c| crate::sommeil::Auteur::joueur(&c.name));
                    self.breach = ench.level(shared::ench::BREACH);
                    let struck = self.strike(p, amount + crate::sharp(ench), kick, false, shared::proto::blow::PLAIN);
                    self.breach = 0;
                    dealt = struck == Struck::Hurt;
                    let fire = ench.level(shared::ench::FIRE_ASPECT) as i32;
                    if let Some(v) = self.clients.get_mut(&p).filter(|_| dealt && fire > 0) {
                        v.set_fire(80 * fire);
                    }
                } else if knock {
                    if let Some(v) = self.clients.get_mut(&p) {
                        let kick = kick * shared::physics::ELAN;
                        v.garde.elan(kick.length());
                        v.send(ServerMsg::Knock { vel: kick.to_array() });
                    }
                }
                if dismount && self.clients.get(&p).is_some_and(|v| v.riding.is_some()) {
                    self.set_ride(p, None);
                    affected = true;
                }
            }
        }
        affected |= dealt;
        if affected {
            let roll = self.rng.d();
            if let Some(c) = self.clients.get_mut(&id) {
                c.exhaustion += 0.1;
                if dealt {
                    c.wear(1, roll);
                }
            }
        }
        affected
    }

    /// L'Elan (Lunge, apres un estoc) : vers l'avant du regard, sans la hauteur.
    pub(crate) fn lunge(&mut self, id: u32, held: Option<shared::items::Id>, ench: Ench) {
        let level = ench.level(shared::ench::LUNGE) as f64;
        let motion = self.motion_of(id);
        let Some(c) = self.clients.get_mut(&id) else { return };
        if level <= 0.0 || held.and_then(items::hoko).is_none() && held != Some(items::NAGINATA) {
            return;
        }
        let feet = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32];
        let wet = self.world.get(feet).is_some_and(|(b, _)| b == WATER);
        let creative = c.mode == shared::rules::CREATIVE;
        if c.riding.is_some() || c.gliding || wet || !(creative || c.hunger >= 7.0) {
            return;
        }
        let dir = look(c);
        let impulse = Vec3::new(dir.x, 0.0, dir.z) * (0.458 * level * TPS as f64);
        let roll = self.rng.d();
        c.wear(1, roll);
        if !creative {
            c.exhaustion += 4.0 * level;
        }
        let vel = motion + impulse;
        c.garde.elan(vel.length());
        c.send(ServerMsg::Knock { vel: vel.to_array() });
    }

    /// Clic droit tenu ou relache avec un hoko en main.
    pub(crate) fn hold_charge(&mut self, id: u32, on: bool) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let on = on && !c.dead && c.mode != shared::rules::SPECTATOR && c.held().and_then(items::hoko).is_some();
        if on == c.charge.is_some() {
            return;
        }
        c.charge = on.then(Charge::default);
        self.act(id, if on { act::CHARGE } else { act::UNCHARGE });
    }

    /// Les charges en cours, a chaque tick (ItemStack.onUseTick, KineticWeapon.damageEntities).
    pub(crate) fn tick_charges(&mut self) {
        let dim = self.world.dim;
        let ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.charge.is_some() && c.dim == dim).map(|(id, _)| *id).collect();
        for id in ids {
            let Some(c) = self.clients.get_mut(&id) else { continue };
            let Some(tier) = c.held().and_then(items::hoko).filter(|_| !c.dead) else {
                c.charge = None;
                self.act(id, act::UNCHARGE);
                continue;
            };
            let k = items::hoko_stats(tier);
            let ench = c.inv[c.sel].map_or(Ench::NONE, |st| st.ench);
            let dir = look(c);
            let Some(ch) = c.charge.as_mut() else { continue };
            ch.t += 1;
            if ch.t < k.delay {
                continue;
            }
            let used = ch.t - k.delay;
            let now = self.tick;
            ch.recent.retain(|(_, at)| now - at < items::HOKO_CONTACT as u64);
            let speed = self.motion_of(id).dot(dir);
            for t in self.hoko_line(id) {
                let Some(ch) = self.clients.get_mut(&id).and_then(|c| c.charge.as_mut()) else { break };
                if ch.recent.iter().any(|(r, _)| *r == t) {
                    continue;
                }
                ch.recent.push((t, now));
                let rel = (speed - self.motion(t).dot(dir)).max(0.0);
                let dismount = used <= k.dismount.ticks && speed >= k.dismount.speed;
                let knock = used <= k.knock.ticks && speed >= k.knock.speed;
                let hurt = used <= k.damage.ticks && rel >= k.damage.speed;
                if dismount || knock || hurt {
                    // La force du bras seule (la valeur de base de l'attaque), plus la vitesse relative.
                    let amount = 1.0 + (rel * k.mult).floor();
                    self.stab_one(id, t, amount, hurt, knock, dismount, ench);
                }
            }
        }
    }
}

impl Server {
    /// La charge d'une creature armee d'un hoko, a chaque tick (KineticWeapon.damageEntities pour une creature) :
    /// sa ligne va de 1 a 2,25 blocs de son oeil vers sa cible ; sa vitesse est celle de sa monture.
    pub(crate) fn mob_charge(&mut self, id: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == id && m.hp > 0.0) else { return };
        let Some(tier) = m.hand.and_then(|st| items::hoko(st.id)) else { return };
        let Some(used) = m.spear.as_ref().filter(|s| s.using).map(|s| s.used) else { return };
        let k = items::hoko_stats(tier);
        if used < k.delay {
            return;
        }
        let used = used - k.delay;
        let eye = m.pos + Vec3::Y * m.dims().1 * 0.85;
        let aim = m.target.and_then(|t| self.clients.get(&t)).map(|c| c.eye());
        let dir = aim.map(|a| (a - eye).normalize_or_zero()).filter(|d| *d != Vec3::ZERO).unwrap_or(Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()));
        let ride = m.seat;
        let motion = ride.and_then(|v| self.mobs.iter().find(|o| o.id == v)).map_or(m.vel, |v| v.vel);
        let speed = motion.dot(dir);
        let (min, max, _) = items::HOKO_REACH;
        let (min, max) = (min * MOB_REACH, max * MOB_REACH + (speed / TPS as f64).max(0.0));
        // Le premier bloc qui arrete le corps.
        let mut len = max;
        let mut s = 0.0;
        while s < len {
            let p = eye + dir * s;
            if self.world.get([p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]).is_some_and(|(b, bm)| blocks::solid(b, bm)) {
                if s < min {
                    return;
                }
                len = s;
                break;
            }
            s += 0.05;
        }
        let (from, to) = (eye + dir * min, eye + dir * len);
        let e = items::HOKO_MARGIN;
        let mut hits = Vec::new();
        for o in self.mobs.iter().filter(|o| o.hp > 0.0 && o.id != id && Some(o.id) != ride && (ride.is_none() || o.seat != ride)) {
            let (hw, h) = o.dims();
            if let Some(t) = enters(from, to, o.pos - Vec3::new(hw + e, e, hw + e), o.pos + Vec3::new(hw + e, h + e, hw + e)) {
                hits.push((t, Cible::Mob(o.id)));
            }
        }
        for (&p, c) in self.clients.iter() {
            if !c.ready || c.dead || c.dim != self.dim || shared::rules::invulnerable(c.mode) {
                continue;
            }
            let h = if c.sneaking { 1.5 } else { 1.8 };
            let at = Vec3::from(c.pos);
            if let Some(t) = enters(from, to, at - Vec3::new(0.3 + e, e, 0.3 + e), at + Vec3::new(0.3 + e, h + e, 0.3 + e)) {
                hits.push((t, Cible::Joueur(p)));
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        let now = self.tick;
        let base = mk::melee(self.mobs.iter().find(|m| m.id == id).map_or(mk::ZOMBIE, |m| m.kind));
        for (_, t) in hits {
            let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
            m.stabbed.retain(|(_, at)| now - at < items::HOKO_CONTACT as u64);
            if m.stabbed.iter().any(|(r, _)| *r == t) {
                continue;
            }
            m.stabbed.push((t, now));
            let rel = (speed - self.motion(t).dot(dir)).max(0.0);
            let dismount = used <= k.dismount.ticks && speed >= k.dismount.speed * MOB_PACE;
            let knock = used <= k.knock.ticks && speed >= k.knock.speed * MOB_PACE;
            let hurt = used <= k.damage.ticks && rel >= k.damage.speed * MOB_PACE;
            if dismount || knock || hurt {
                self.mob_stab_one(id, t, base + (rel * k.mult).floor(), hurt, knock, dismount);
            }
        }
    }

    /// Un coup de hoko porte par une creature (LivingEntity.stabAttack) : blesse, repousse, desarconne.
    fn mob_stab_one(&mut self, id: u32, t: Cible, amount: f64, hurt: bool, knock: bool, dismount: bool) {
        let Some(a) = self.mobs.iter().find(|m| m.id == id) else { return };
        let (from, auteur) = (a.pos, crate::sommeil::Auteur::creature(a));
        match t {
            Cible::Joueur(p) => {
                let Some(c) = self.clients.get(&p) else { return };
                let away = Vec3::new(c.pos[0] - from.x, 0.0, c.pos[2] - from.z).normalize_or_zero();
                let kick = if knock { away * 7.0 + Vec3::Y * 4.5 } else { Vec3::ZERO };
                if hurt {
                    self.blame = Some(auteur);
                    self.hurt_player(p, amount, kick);
                } else if knock {
                    if let Some(c) = self.clients.get_mut(&p) {
                        let kick = kick * shared::physics::ELAN;
                        c.garde.elan(kick.length());
                        c.send(ServerMsg::Knock { vel: kick.to_array() });
                    }
                }
                if dismount && self.clients.get(&p).is_some_and(|c| c.riding.is_some()) {
                    self.set_ride(p, None);
                }
            }
            Cible::Mob(o) => {
                if self.mobs.iter().any(|m| m.id == o && mk::vehicle(m.kind)) {
                    if hurt {
                        self.hurt_vehicle(o, amount, false, false);
                    }
                    return;
                }
                let Some(m) = self.mobs.iter_mut().find(|m| m.id == o) else { return };
                let (armor, tough) = montures::defense(&self.world, m);
                let mut dealt = false;
                if hurt && m.hurt_cd <= 0.0 {
                    let d = super::taken(m, items::mitigate(amount, armor, tough));
                    m.hp -= d;
                    m.hurt_cd = 0.35;
                    if !mk::hostile(m.kind) && m.kind != mk::OKAMI {
                        m.panic = 4.0;
                        m.flee_from = from;
                    }
                    dealt = true;
                }
                if knock {
                    let away = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
                    m.vel += (away * 7.0 + Vec3::Y * 5.0) * shared::physics::ELAN;
                }
                let seat = m.seat;
                if dismount && seat.is_some() {
                    m.seat = None;
                    if let Some(v) = self.mobs.iter_mut().find(|v| Some(v.id) == seat) {
                        v.ride.seats.retain(|s| *s != crate::bateau::Seat::Mob(o));
                    }
                }
                if dealt {
                    self.broadcast(ServerMsg::MobHurt { id: o }, None);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un pre plat, un joueur au milieu qui regarde vers +z.
    fn flat_server() -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -20..20 {
            for x in -20..20 {
                srv.world.set([x, 299, z], GRASS, 0);
                for y in 300..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.spawning = false;
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        (srv, rx)
    }

    fn armed(srv: &mut Server, id: shared::items::Id) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[0] = Some(Stack { dur: items::max_dur(id), ..Stack::new(id, 1) });
        c.sel = 0;
        // Un peu vers le bas : a l'horizontale, l'oeil (1,62) passe au-dessus d'un tanuki (1,3 de haut).
        (c.yaw, c.pitch) = (0.0, -0.25);
    }

    fn tanuki_at(srv: &mut Server, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::SHEEP, at, 0.0, mk::max_hp(mk::SHEEP));
        id
    }

    fn hp(srv: &Server, id: u32) -> f64 {
        srv.mobs.iter().find(|m| m.id == id).map_or(0.0, |m| m.hp)
    }

    #[test]
    fn hoko_stats_follow_minecraft() {
        let iron = items::hoko_stats(2);
        assert_eq!((iron.delay, iron.dismount.ticks, iron.knock.ticks, iron.damage.ticks), (12, 50, 135, 225));
        let wood = items::hoko_stats(0);
        assert_eq!((wood.delay, wood.dismount.ticks, wood.knock.ticks, wood.damage.ticks), (15, 100, 200, 300));
        assert_eq!(items::weapon(Some(items::HOKO_WOOD)).dmg, 1.0);
        assert_eq!(items::weapon(Some(items::HOKO_TAMAHAGANE)).dmg, 5.0);
        assert!((items::weapon(Some(items::HOKO_IRON)).speed - 1.0 / 0.95).abs() < 1e-9);
        assert_eq!(items::max_dur(items::HOKO_DIAMOND), 1561);
        assert_eq!(items::repair_item(items::HOKO_STONE), Some(blocks::COBBLE as shared::items::Id));
        assert!(shared::ench::fits(shared::ench::LUNGE, items::HOKO_IRON) && shared::ench::fits(shared::ench::SHARPNESS, items::HOKO_IRON));
        assert!(shared::ench::fits(shared::ench::KNOCKBACK, items::HOKO_IRON) && !shared::ench::fits(shared::ench::SWEEPING, items::HOKO_IRON));
        assert_eq!(shared::ench::enchantability(items::HOKO_STONE), 5);
        // Son schema : une pointe de fer sur un manche de bois.
        assert!([items::STICK, items::IRON_INGOT].iter().all(|x| shared::modeles::demande(items::HOKO_IRON, *x)));
    }

    #[test]
    fn stab_pierces_everything_in_line() {
        let (mut srv, _) = flat_server();
        armed(&mut srv, items::HOKO_IRON);
        let p = Vec3::from(srv.clients[&1].pos);
        // Trop pres (moins de 2 blocs), puis deux tanuki en ligne a 3 et 4 blocs, un troisieme hors de portee.
        let near = tanuki_at(&mut srv, p + Vec3::new(0.0, 0.0, 0.8));
        let a = tanuki_at(&mut srv, p + Vec3::new(0.0, 0.0, 3.0));
        let b = tanuki_at(&mut srv, p + Vec3::new(0.0, 0.0, 4.2));
        let far = tanuki_at(&mut srv, p + Vec3::new(0.0, 0.0, 6.5));
        for m in srv.mobs.iter_mut() {
            m.pos.y = p.y;
        }
        let before = [near, a, b, far].map(|m| hp(&srv, m));
        srv.clients.get_mut(&1).unwrap().last_hit = Instant::now() - std::time::Duration::from_secs(2);
        srv.stab(1);
        let after = [near, a, b, far].map(|m| hp(&srv, m));
        assert_eq!(after[0], before[0], "trop pres");
        assert_eq!(after[1], before[1] - 3.0, "fer : 1 + 2");
        assert_eq!(after[2], before[2] - 3.0, "le coup traverse");
        assert_eq!(after[3], before[3], "trop loin");
        // L'arme n'est pas revenue en garde : rien.
        srv.mobs.iter_mut().for_each(|m| m.hurt_cd = 0.0);
        srv.stab(1);
        assert_eq!(hp(&srv, a), after[1], "pas en garde");
        assert_eq!(srv.clients[&1].inv[0].unwrap().dur, items::max_dur(items::HOKO_IRON) - 2, "un cran par cible");
    }

    #[test]
    fn lunge_throws_forward_and_tires() {
        let (mut srv, rx) = flat_server();
        armed(&mut srv, items::HOKO_IRON);
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[0].as_mut().unwrap().ench = Ench::NONE.with(shared::ench::LUNGE, 2);
        c.last_hit = Instant::now() - std::time::Duration::from_secs(2);
        c.hunger = 20.0;
        while rx.try_recv().is_ok() {}
        srv.stab(1);
        let knock = std::iter::from_fn(|| rx.try_recv().ok()).find_map(|m| match m {
            ServerMsg::Knock { vel } => Some(vel),
            _ => None,
        });
        let vel = knock.expect("elan");
        // Le regard baisse de 0,25 : l'elan n'en garde que le cosinus.
        assert!((vel[2] - 0.458 * 2.0 * 20.0 * 0.25f64.cos()).abs() < 1e-6 && vel[0].abs() < 1e-9, "{vel:?}");
        assert!((srv.clients[&1].exhaustion - 8.0).abs() < 1e-9);
        // Le ventre presque vide : plus d'elan.
        let c = srv.clients.get_mut(&1).unwrap();
        c.hunger = 6.0;
        c.last_hit = Instant::now() - std::time::Duration::from_secs(2);
        while rx.try_recv().is_ok() {}
        srv.stab(1);
        assert!(!std::iter::from_fn(|| rx.try_recv().ok()).any(|m| matches!(m, ServerMsg::Knock { .. })));
    }

    #[test]
    fn charge_needs_speed_and_hits_once_per_window() {
        let (mut srv, _) = flat_server();
        armed(&mut srv, items::HOKO_IRON);
        let p = Vec3::from(srv.clients[&1].pos);
        let a = tanuki_at(&mut srv, p + Vec3::new(0.0, 0.0, 3.0));
        // Robuste, pour survivre a plusieurs coups.
        srv.mobs.iter_mut().for_each(|m| (m.pos.y, m.vel, m.hp) = (p.y, Vec3::ZERO, 30.0));
        let full = hp(&srv, a);
        srv.hold_charge(1, true);
        // Immobile : la charge ne fait rien.
        for _ in 0..30 {
            srv.clients.get_mut(&1).unwrap().known = Vec3::ZERO;
            srv.tick_charges();
            srv.mobs.iter_mut().find(|m| m.id == a).unwrap().pos = p + Vec3::new(0.0, 0.0, 3.0);
            srv.tick += 1;
        }
        assert_eq!(hp(&srv, a), full, "sans vitesse, rien");
        // En courant vers lui a 8 blocs par seconde (7,75 le long du regard) : 1 + plancher(7,75 x 0,95) = 8 degats,
        // puis 10 ticks de repit. Il a ete vise au dernier tick immobile : on attend que ce souvenir passe.
        srv.tick += 10;
        srv.mobs.iter_mut().for_each(|m| m.hurt_cd = 0.0);
        srv.clients.get_mut(&1).unwrap().known = Vec3::new(0.0, 0.0, 8.0);
        srv.tick_charges();
        assert_eq!(hp(&srv, a), full - 8.0);
        srv.mobs.iter_mut().for_each(|m| m.hurt_cd = 0.0);
        srv.tick += 1;
        srv.tick_charges();
        assert_eq!(hp(&srv, a), full - 8.0, "une fois par 10 ticks");
        // Passee la fenetre des degats (225 ticks pour le fer), plus rien.
        srv.clients.get_mut(&1).unwrap().charge.as_mut().unwrap().t = 12 + 226;
        srv.tick += 20;
        srv.mobs.iter_mut().for_each(|m| m.hurt_cd = 0.0);
        srv.tick_charges();
        assert_eq!(hp(&srv, a), full - 8.0, "fenetre close");
        srv.hold_charge(1, false);
        assert!(srv.clients[&1].charge.is_none());
    }
}
