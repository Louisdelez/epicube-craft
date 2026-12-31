//! G10 : l'ittan-momen, le rouleau d'etoffe volant (HappyGhast, HappyGhastAi, DriedGhastBlock de Minecraft 26.3 ;
//! l'objet et le bloc sont dans `shared::momen`) :
//! - le hoshi-momen pose dans l'eau (ou rempli au seau) se regonfle d'un degre a chaque tick planifie (5 000 ticks,
//!   que replanifie son tick au hasard) ; au quatrieme, il eclot en petit ittan-momen tourne comme lui, et laisse son
//!   eau ; a sec, il perd un degre ;
//! - 20 PV ; il vole sans jamais tomber ; il se soigne d'un point toutes les 600 ticks, toutes les 20 sous la pluie ou
//!   dans les nuages ;
//! - le petit (0,2375 fois l'adulte) respire sous l'eau ; frappe, il fuit deux fois plus vite ; sinon il suit qui
//!   tient une boule de neige (a 16 blocs, jusqu'a 3), puis le joueur le plus proche (de 16 a 3 blocs), puis un adulte,
//!   et flotte au hasard ; la boule de neige le fait grandir d'un dixieme du temps qui reste ;
//! - l'adulte flotte au hasard a 16 blocs, pres du relief, sans quitter son domaine (64 blocs, 32 s'il porte un
//!   furoshiki, recentre a 16 de plus) ; il suit a 7 blocs qui tient une boule de neige ou, sans furoshiki, un
//!   furoshiki ; dans l'eau, il remonte ;
//! - un furoshiki tenu se pose d'un clic droit sur l'adulte ; les cisailles le reprennent s'il ne porte personne ; il
//!   tombe a sa mort ;
//! - harnache, un clic droit y fait monter (quatre places sur son dessus) ; le premier joueur assis le mene : il va
//!   ou regarde son cavalier (3,9 x 0,05 d'entree, la moitie a reculons ; la touche de saut le fait monter), se tourne
//!   de 8 % de l'ecart par tick ; descendu, on se retrouve sur son dessus ;
//! - un joueur debout sur lui (pas un passager) le tient immobile dix ticks de plus (aligne au quart de tour) : on
//!   peut y marcher et y batir ; il l'est aussi dix ticks apres qu'on en descend, et rien ne le mene alors.
use super::*;
use shared::momen;
use shared::proto::sound;

/// Les bruits de l'ittan-momen et de son rouleau (`sound::ITTAN`).
pub const S_PLACE: u8 = 0;
pub const S_PLACE_WET: u8 = 1;
pub const S_SWELL: u8 = 2;
pub const S_HATCH: u8 = 3;
pub const S_HARNESS: u8 = 4;
pub const S_GOGGLES_DOWN: u8 = 5;
pub const S_GOGGLES_UP: u8 = 6;
pub const S_EAT: u8 = 7;

/// Les dix ticks d'immobilite (MAX_STILL_TIMEOUT), qui ne decomptent qu'apres 60 ticks de vie.
pub const STILL: i32 = 10;
const GRACE: u64 = 60;
/// L'elan d'un battement, en blocs par tick (FLYING_SPEED x 5 / 3), et le frein de l'air par tick.
const FLY: f64 = 0.05 * 5.0 / 3.0;
const DRAG: f64 = 0.91;
/// L'entree d'un cavalier (3,9 x FLYING_SPEED).
const RIDDEN: f64 = 3.9 * 0.05;
/// La tentation de l'adulte (7 blocs) ; celle du petit et sa suite (16 blocs, jusqu'a 3).
const TEMPT_ADULT: f64 = 7.0;
const TEMPT_BABY: f64 = 16.0;
const CLOSE: f64 = 3.0;
/// L'allure du petit (blocs par seconde) : au hasard, tente, a la suite d'un adulte, paniquee.
const BABY_PACE: f64 = 1.2;
/// Les nuages : entre ces deux altitudes (voir le client, CLOUD_Y).
const CLOUDS: (f64, f64) = (250.0, 258.0);
/// G23 : sa reserve d'air (getMaxAirSupply).
const LUNGS: i32 = 300;

#[derive(Clone, Debug, Default)]
pub(crate) struct Ittan {
    /// Son furoshiki.
    pub(crate) harness: Option<Stack>,
    /// Ses ticks d'immobilite (serverStillTimeout).
    pub(crate) still: i32,
    /// Ses ticks de vie (tickCount).
    pub(crate) lived: u64,
    /// Le centre de son domaine.
    pub(crate) home: Option<Vec3>,
    /// Ou il flotte.
    want: Option<Vec3>,
    float_cd: i32,
    seen_hp: f64,
    panic: i32,
    /// Il portait quelqu'un au tick d'avant.
    carried: bool,
    /// G23 : l'air que l'adulte a perdu sous l'eau (le petit respire sous l'eau, l'adulte non : canBreatheUnderwater).
    pub(crate) spent: i32,
    pub(crate) shown: i16,
}
crate::coutures::suit!(Ittan: home, want);

/// Ce qui attire l'ittan-momen : la boule de neige ; l'adulte sans furoshiki, le furoshiki aussi.
pub(crate) fn tempted_by(m: &Mob, item: Option<shared::items::Id>) -> bool {
    item.is_some_and(|id| id == items::SNOWBALL || (m.age >= 0.0 && m.ittan.harness.is_none() && momen::is_harness(id)))
}

/// Ce que les joueurs voient : la couleur du furoshiki, s'il est immobile, s'il porte quelqu'un.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::ITTAN_MOMEN).then(|| {
        use mk::ittan::*;
        let color = m.ittan.harness.and_then(|st| momen::harness_color(st.id)).map_or(0, |c| c as i16 + 1);
        color | if m.ittan.still > 0 { STILL } else { 0 } | if m.ride.seats.is_empty() { 0 } else { RIDDEN }
    })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.ittan.shown).then(|| {
        m.ittan.shown = s;
        s
    })
}

/// Le lacet arrondi au quart de tour (le regard de l'ittan-momen immobile, HappyGhastLookControl).
fn square(yaw: f64) -> f64 {
    let q = std::f64::consts::FRAC_PI_2;
    (yaw / q).round() * q
}

fn wrap(a: f64) -> f64 {
    (a + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI
}

impl Server {
    /// Un joueur se tient sur l'ittan-momen (scanPlayerAboveGhast) : au-dessus de son dessus, a un bloc de ses bords,
    /// sur une demi-hauteur ; pas ceux qui montent un ittan-momen.
    pub(crate) fn player_above(&self, m: &Mob) -> bool {
        let (hw, h) = m.dims();
        let top = m.pos.y + h;
        self.clients.values().any(|c| {
            let p = Vec3::from(c.pos);
            c.ready
                && !c.dead
                && c.dim == self.dim
                && c.mode != shared::rules::SPECTATOR
                && c.riding.is_none_or(|v| v != m.id && !self.mobs.iter().any(|o| o.id == v && o.kind == mk::ITTAN_MOMEN))
                && (p.x - m.pos.x).abs() <= hw + 1.0
                && (p.z - m.pos.z).abs() <= hw + 1.0
                && p.y >= top - 1e-5
                && p.y <= top + h * 0.5
        })
    }

    /// Il peut aller vers ce point (GhastMoveControl.canReach, prudent) : rien de solide dans sa boite a l'arrivee,
    /// elargie d'un bloc, ni sur le chemin.
    fn ittan_can_reach(&self, from: Vec3, travel: Vec3, hw: f64, h: f64) -> bool {
        let steps = (travel.length() / 2.0).ceil().max(1.0) as i32;
        (1..=steps).all(|k| {
            let at = from + travel * (k as f64 / steps as f64);
            let (lo, hi) = (cell(at - Vec3::new(hw + 1.0, 1.0, hw + 1.0)), cell(at + Vec3::new(hw + 1.0, h + 1.0, hw + 1.0)));
            let step = if k == steps { 1 } else { 2 };
            (lo[0]..=hi[0]).step_by(step).all(|x| (lo[1]..=hi[1]).step_by(step).all(|y| (lo[2]..=hi[2]).step_by(step).all(|z| self.world.get([x, y, z]).is_none_or(|(b, mm)| !shared::blocks::solid(b, mm)))))
        })
    }

    /// Le furoshiki, les cisailles, la boule de neige, la montee et la descente. Vrai si le geste lui revient.
    pub(crate) fn ittan_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::ITTAN_MOMEN && m.hp > 0.0) else { return false };
        if c.riding == Some(mob_id) {
            self.ittan_dismount(id, mob_id);
            return true;
        }
        let (hw, h) = m.dims();
        let center = m.pos + Vec3::Y * h * 0.5;
        if c.dead || (c.eye() - center).abs().max_element() > 6.0 + hw.max(h * 0.5) {
            return true;
        }
        let (held, sneaking, creative) = (c.held(), c.sneaking, c.mode == shared::rules::CREATIVE);
        let (baby, harness, carried, room) = (m.age < 0.0, m.ittan.harness.is_some(), !m.ride.seats.is_empty(), crate::bateau::room(m));
        let top = m.pos + Vec3::Y * h;
        // Le petit : la boule de neige le fait grandir (Animal.mobInteract : un dixieme du temps qui reste).
        if baby {
            if held == Some(items::SNOWBALL) && !m.age_lock {
                let at = cell(m.pos);
                self.ittan_take_held(id, creative);
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                    m.mange_et_grandit();
                }
                self.sound(at, sound::ITTAN, S_EAT);
            }
            return true;
        }
        // Le furoshiki tenu se pose (Equippable.harness, equipOnInteract).
        if let Some(st) = held.filter(|h| momen::is_harness(*h) && !harness) {
            self.ittan_take_held(id, creative);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
                m.ittan.harness = Some(Stack::new(st, 1));
            }
            self.sound(cell(top), sound::ITTAN, S_HARNESS);
            return true;
        }
        // Les cisailles le reprennent, s'il ne porte personne (Mob.attemptToShearEquipment).
        if held == Some(items::SHEARS) && harness && !carried {
            let st = self.mobs.iter_mut().find(|m| m.id == mob_id).and_then(|m| m.ittan.harness.take());
            if let Some(st) = st {
                self.spawn_drop(top, Vec3::Y * 2.0, st, 0.5);
                self.sound(cell(top), sound::BUTTON, 0);
                self.wear_held(id);
            }
            return true;
        }
        // Harnache, on y monte (pas en se baissant), s'il reste une des quatre places.
        if harness && !sneaking && room {
            self.set_ride(id, Some(mob_id));
        }
        true
    }

    /// Prend un objet de la main du joueur, sauf en creatif.
    fn ittan_take_held(&mut self, id: u32, creative: bool) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if creative {
            return;
        }
        if let Some(st) = c.inv[c.sel] {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            c.inv_dirty = true;
        }
    }

    /// On descend de l'ittan-momen : on se retrouve sur son dessus, au milieu (getDismountLocationForPassenger) ; il
    /// reste immobile dix ticks (removePassenger).
    pub(crate) fn ittan_dismount(&mut self, id: u32, mob_id: u32) {
        self.set_ride(id, None);
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) else { return };
        m.ittan.still = STILL;
        let (_, h) = m.dims();
        let pos = [m.pos.x, m.pos.y + h, m.pos.z];
        if let Some(c) = self.clients.get_mut(&id) {
            c.pos = pos;
            c.send(ServerMsg::Teleport { pos });
        }
    }

    /// Le hoshi-momen est pose (setPlacedBy) : dans l'eau, l'emaki « Bien hydrate ! », et son premier degre se
    /// planifie.
    pub(crate) fn roll_placed(&mut self, id: u32, p: [i32; 3]) {
        let wet = self.world.wet(p);
        self.sound(p, sound::ITTAN, if wet { S_PLACE_WET } else { S_PLACE });
        if wet {
            self.emaki_event(id, shared::emaki::ev::DRIED_GHAST_WET);
            self.world.schedule(p, momen::HOSHI_MOMEN, self.en_ticks(momen::HYDRATATION), 0);
        }
    }

    /// Le tick au hasard du rouleau : gorge d'eau, ou pas encore sec, il planifie son prochain degre (randomTick).
    pub(crate) fn tick_roll(&mut self, p: [i32; 3], m: u8) {
        if self.world.wet(p) || momen::hydration(m) > 0 {
            self.world.schedule(p, momen::HOSHI_MOMEN, self.en_ticks(momen::HYDRATATION), 0);
        }
    }

    /// Un degre du rouleau : gorge d'eau, il se regonfle, puis eclot ; a sec, il seche d'un degre.
    pub(crate) fn swell_roll(&mut self, p: [i32; 3]) {
        let Some((momen::HOSHI_MOMEN, meta)) = self.world.get(p) else { return };
        let (face, k) = (momen::facing(meta), momen::hydration(meta));
        if !self.world.wet(p) {
            if k > 0 {
                self.world.set(p, momen::HOSHI_MOMEN, momen::meta(face, k - 1));
            }
            return;
        }
        if k < momen::MAX_HYDRATION {
            self.world.set(p, momen::HOSHI_MOMEN, momen::meta(face, k + 1));
            self.sound(p, sound::ITTAN, S_SWELL);
            return;
        }
        // Il eclot : le bloc s'en va (son eau reste), un petit parait, tourne comme lui.
        self.world.set(p, AIR, 0);
        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        let id = self.next_drop;
        self.spawn_mob(mk::ITTAN_MOMEN, at, -mk::BABY_TIME, mk::max_hp(mk::ITTAN_MOMEN));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.yaw = momen::facing_yaw(face);
        }
        self.sound(p, sound::ITTAN, S_HATCH);
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'ittan-momen ; `rider` : le joueur assis a sa premiere place.
    pub(super) fn ittan_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, rider: Option<&montures::Rider>, acts: &mut Vec<Act>) {
        let baby = m.age < 0.0;
        let (hw, h) = m.dims();
        m.ittan.lived += 1;
        // Son soin : un point toutes les 600 ticks, toutes les 20 sous la pluie ou dans les nuages.
        if m.hp > 0.0 && m.hp < m.max_hp() {
            let fast = (CLOUDS.0..=CLOUDS.1).contains(&m.pos.y) || self.precip_at(cell(m.pos)) != crate::meteo::Precip::None;
            if m.ittan.lived.is_multiple_of(if fast { 20 } else { 600 }) {
                m.hp = (m.hp + 1.0).min(m.max_hp());
            }
        }
        // Frappe, le petit panique (AnimalPanic).
        if m.ittan.seen_hp <= 0.0 {
            m.ittan.seen_hp = m.hp;
        }
        if m.hp < m.ittan.seen_hp && baby {
            m.ittan.panic = 100;
        }
        m.ittan.seen_hp = m.hp;
        m.ittan.panic = (m.ittan.panic - 1).max(0);
        // G23 : l'adulte la tete sous l'eau perd son air (300 ticks), puis 2 points par seconde ; a l'air, il le
        // reprend, 4 par tick.
        if !baby && self.srv.world.water(cell(m.pos + Vec3::Y * (h * 0.65))) {
            m.ittan.spent += 1;
            if m.ittan.spent >= LUNGS + 20 {
                m.ittan.spent = LUNGS;
                m.hp -= 2.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        } else {
            m.ittan.spent = (m.ittan.spent - 4).max(0);
        }
        // Monte ou descendu : ses lunettes ; on s'y assied sans le bloquer, on en descend, il reste un peu immobile.
        let carried = !m.ride.seats.is_empty();
        if carried != m.ittan.carried {
            m.ittan.carried = carried;
            if carried {
                if !self.player_above(m) {
                    m.ittan.still = 0;
                } else {
                    m.ittan.still = m.ittan.still.min(STILL);
                }
                self.sound(cell(m.pos), sound::ITTAN, S_GOGGLES_DOWN);
            } else {
                m.ittan.still = STILL;
                m.ittan.home = None;
                self.sound(cell(m.pos), sound::ITTAN, S_GOGGLES_UP);
            }
        }
        // Immobile tant qu'un joueur se tient dessus (l'adulte seulement).
        if baby {
            m.ittan.still = 0;
        } else {
            if m.ittan.still > 0 && m.ittan.lived > GRACE {
                m.ittan.still -= 1;
            }
            if self.player_above(m) {
                m.ittan.still = STILL;
            }
        }
        // Son domaine (checkRestriction), s'il ne porte personne.
        if !carried && m.leash.to.is_none() {
            let r = if m.ittan.harness.is_some() || baby { 32.0 } else { 64.0 };
            if m.ittan.home.is_none_or(|c| c.distance(m.pos) > r + 16.0) {
                m.ittan.home = Some(m.pos);
            }
        }
        let wet = self.srv.world.water(cell(m.pos + Vec3::Y * (h * 0.5)));
        let mut v = m.vel * DT;
        if m.ittan.still > 0 {
            // Il s'arrete net et se range au quart de tour.
            m.vel = Vec3::ZERO;
            m.yaw = square(m.yaw);
            return;
        }
        let controlled = rider.filter(|_| !baby && m.ittan.harness.is_some());
        if let Some(r) = controlled {
            // Mene : la ou regarde le cavalier ; a reculons, moitie moins ; la touche de saut le fait monter.
            use shared::proto::steer::*;
            let axis = |a: u8, b: u8| (r.keys & a != 0) as i32 as f64 - (r.keys & b != 0) as i32 as f64;
            let strafe = axis(LEFT, RIGHT);
            let (mut fwd, mut up) = (0.0, 0.0);
            let z = axis(FORWARD, BACK);
            if z != 0.0 {
                let (mut f, mut u) = (r.pitch.cos(), r.pitch.sin());
                if z < 0.0 {
                    f *= -0.5;
                    u *= -0.5;
                }
                fwd = f;
                up = u;
            }
            if r.keys & UP != 0 {
                up += 0.5;
            }
            m.yaw += wrap(r.yaw - m.yaw) * 0.08;
            let ahead = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
            let left = Vec3::new(m.yaw.cos(), 0.0, -m.yaw.sin());
            let mut input = (left * strafe + Vec3::Y * up + ahead * fwd) * RIDDEN;
            if input.length() > 1.0 {
                input = input.normalize();
            }
            v += input * FLY;
        } else if baby {
            v = self.ittan_baby(m, scene, wet) * DT;
        } else {
            self.ittan_adult(m, scene, wet, hw, h, &mut v);
        }
        m.vel = v / DT;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall {
            m.ittan.want = None;
        }
        // L'air le freine (l'adulte et le mene ; le petit va a son allure).
        if !baby {
            m.vel *= DRAG;
        }
        if controlled.is_none() && m.vel.x.abs() + m.vel.z.abs() > 0.05 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        }
        let _ = acts;
    }

    /// L'adulte sans cavalier : il remonte de l'eau, suit qui le tente, flotte au hasard pres du relief.
    fn ittan_adult(&mut self, m: &mut Mob, scene: &compagnons::Scene, wet: bool, hw: f64, h: f64, v: &mut Vec3) {
        // Dans l'eau, il remonte (FloatGoal).
        if wet {
            v.y += 0.04;
        }
        let center = m.pos + Vec3::Y * h * 0.5;
        let lure = scene
            .poses
            .iter()
            .filter(|(id, _)| scene.hands.get(id).is_some_and(|h| tempted_by(m, h.0) || tempted_by(m, h.1)))
            .map(|(_, p)| p.0 + Vec3::Y * 1.6)
            .filter(|p| p.distance(center) < TEMPT_ADULT + hw)
            .min_by(|a, b| a.distance(center).total_cmp(&b.distance(center)));
        if let Some(p) = lure {
            m.ittan.want = (p.distance(center) > hw + 2.5).then_some(p - Vec3::Y * h * 0.5);
            m.yaw = (p.x - m.pos.x).atan2(p.z - m.pos.z);
        } else {
            let need = m.ittan.want.is_none_or(|w| {
                let d = w.distance_squared(m.pos);
                !(1.0..=3600.0).contains(&d)
            });
            if need && self.rng.range(0, 10) == 0 {
                m.ittan.want = Some(self.ittan_wander(m));
            }
        }
        let Some(w) = m.ittan.want else { return };
        m.ittan.float_cd -= 1;
        if m.ittan.float_cd <= 0 {
            m.ittan.float_cd += self.rng.range(2, 7);
            let travel = w - m.pos;
            if self.ittan_can_reach(m.pos, travel, hw, h) {
                *v += travel.normalize_or_zero() * FLY;
            } else {
                m.ittan.want = None;
            }
        }
    }

    /// Le point ou flotter (RandomFloatAroundGoal) : a 16 blocs au plus, dans son domaine, de l'air pres du relief
    /// (un bloc a moins de 16 dans l'un des six sens) ; au-dessus du relief, il redescend d'autant.
    fn ittan_wander(&mut self, m: &Mob) -> Vec3 {
        let r = if m.ittan.harness.is_some() { 32.0 } else { 64.0 };
        let mut last = m.pos;
        for _ in 0..64 {
            let t = m.pos + Vec3::new(self.rng.d() * 2.0 - 1.0, self.rng.d() * 2.0 - 1.0, self.rng.d() * 2.0 - 1.0) * 16.0;
            last = t;
            if m.ittan.home.is_some_and(|c| c.distance(t) > r) {
                continue;
            }
            let c = cell(t);
            if self.srv.world.get(c).is_none_or(|(b, _)| b != AIR) {
                continue;
            }
            let near = shared::signal::DIRS6.iter().any(|d| (1..16).any(|i| self.srv.world.get([c[0] + d[0] * i, c[1] + d[1] * i, c[2] + d[2] * i]).is_some_and(|(b, _)| b != AIR)));
            if near {
                return t;
            }
        }
        let c = cell(last);
        if let Some(top) = self.top_solid(c[0], c[2]) {
            if (top as f64) < last.y {
                last.y = m.pos.y - (m.pos.y - last.y).abs();
            }
        }
        last
    }

    /// Le petit : il fuit s'il a mal, suit la boule de neige, le joueur, un adulte, ou flotte au hasard ; sa vitesse
    /// voulue (blocs par seconde).
    fn ittan_baby(&mut self, m: &mut Mob, scene: &compagnons::Scene, wet: bool) -> Vec3 {
        let nearest = |f: &dyn Fn(u32) -> bool| scene.poses.iter().filter(|(id, _)| f(**id)).map(|(_, p)| p.0 + Vec3::Y * 1.2).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)));
        let goal: Option<(Vec3, f64)> = if m.ittan.panic > 0 {
            if m.ittan.want.is_none_or(|w| w.distance(m.pos) < 1.0) || self.rng.range(0, 40) == 0 {
                let a = self.rng.d() * std::f64::consts::TAU;
                m.ittan.want = Some(m.pos + Vec3::new(a.sin() * 8.0, self.rng.d() * 4.0 - 1.0, a.cos() * 8.0));
            }
            m.ittan.want.map(|w| (w, 2.0))
        } else if let Some(p) = nearest(&|id| scene.hands.get(&id).is_some_and(|h| tempted_by(m, h.0) || tempted_by(m, h.1))).filter(|p| p.distance(m.pos) < TEMPT_BABY) {
            (p.distance(m.pos) > CLOSE).then_some((p, 1.25))
        } else if let Some(p) = nearest(&|_| true).filter(|p| p.distance(m.pos) < TEMPT_BABY) {
            (p.distance(m.pos) > CLOSE).then_some((p, 1.1))
        } else if let Some(b) = scene.bodies.iter().filter(|b| b.kind == mk::ITTAN_MOMEN && !b.baby && b.id != m.id && b.pos.distance(m.pos) < TEMPT_BABY).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos))) {
            (b.pos.distance(m.pos) > CLOSE + b.hw).then_some((b.pos + Vec3::Y * b.h * 0.5, 1.1))
        } else {
            if m.ittan.want.is_none_or(|w| w.distance(m.pos) < 1.0) && self.rng.range(0, 120) == 0 {
                let a = self.rng.d() * std::f64::consts::TAU;
                let r = self.rng.d() * 10.0;
                m.ittan.want = Some(m.pos + Vec3::new(a.sin() * r, self.rng.d() * 6.0 - 3.0, a.cos() * r));
            }
            m.ittan.want.map(|w| (w, 1.0))
        };
        let mut want = match goal {
            Some((to, k)) => (to - m.pos).normalize_or_zero() * BABY_PACE * k,
            None => Vec3::ZERO,
        };
        // Dans l'eau, il remonte doucement (Swim).
        if wet {
            want.y = want.y.max(1.0);
        }
        m.vel + (want - m.vel) * 0.15
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Client;
    use shared::blocks::{GRASS, STONE, WATER};
    use std::sync::mpsc;

    fn sky() -> Server {
        let mut srv = Server::new(7, None);
        for cx in -2..=2 {
            for cz in -2..=2 {
                srv.world.ensure((cx, cz));
            }
        }
        for x in -24..=24 {
            for z in -24..=24 {
                srv.world.set([x, 200, z], GRASS, 0);
                for y in 201..240 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv
    }

    fn join(srv: &mut Server, id: u32, at: Vec3) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        srv.clients.insert(id, cl);
        rx
    }

    fn ittan(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// Le rouleau pose dans l'eau se regonfle de trois degres, puis eclot en petit tourne comme lui ; a sec, il seche.
    #[test]
    fn the_dried_roll_swells_and_hatches() {
        let mut srv = sky();
        let _rx = join(&mut srv, 1, Vec3::new(0.5, 201.0, -3.5));
        let at = [0, 201, 0];
        srv.world.set(at, WATER, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(momen::HOSHI_MOMEN as shared::items::Id, 1));
        assert!(srv.place(1, [0, 200, 0], at));
        let (b, meta) = srv.world.get(at).unwrap();
        assert_eq!(b, momen::HOSHI_MOMEN);
        assert!(srv.world.wet(at), "il garde l'eau");
        assert_eq!(momen::hydration(meta), 0);
        for k in 1..=3 {
            srv.swell_roll(at);
            assert_eq!(srv.world.get(at).map(|x| momen::hydration(x.1)), Some(k), "degre {k}");
        }
        let face = momen::facing(meta);
        srv.swell_roll(at);
        assert_eq!(srv.world.get(at), Some((WATER, 0)), "son eau reste");
        let baby = srv.mobs.iter().find(|m| m.kind == mk::ITTAN_MOMEN).expect("un petit");
        assert!(baby.age < 0.0);
        assert!((baby.yaw - momen::facing_yaw(face)).abs() < 1e-9);
        let (hw, h) = baby.dims();
        assert!((hw - 2.0 * momen::BABY_SCALE).abs() < 1e-9 && (h - 4.0 * momen::BABY_SCALE).abs() < 1e-9, "a peine plus grand qu'un bloc");
        // A sec, il seche d'un degre.
        let dry = [3, 201, 3];
        srv.world.set(dry, momen::HOSHI_MOMEN, momen::meta(0, 2));
        srv.swell_roll(dry);
        assert_eq!(srv.world.get(dry).map(|x| momen::hydration(x.1)), Some(1));
        // Le seau d'eau le remplit, comme les autres blocs qui gardent l'eau.
        assert!(shared::mizu::holds(momen::HOSHI_MOMEN, 0));
    }

    /// Le petit suit le joueur et grandit a la boule de neige ; l'adulte prend le furoshiki, porte quatre joueurs, va
    /// ou regarde son cavalier et monte a la touche de saut ; les cisailles reprennent le furoshiki.
    #[test]
    fn the_ittan_momen_grows_takes_its_harness_and_flies() {
        let mut srv = sky();
        let _rx = join(&mut srv, 1, Vec3::new(0.5, 201.0, 0.5));
        let id = srv.next_drop;
        srv.spawn_mob(mk::ITTAN_MOMEN, Vec3::new(10.5, 204.0, 0.5), -mk::BABY_TIME, 20.0);
        let start = ittan(&srv, id).pos.distance(Vec3::new(0.5, 201.0, 0.5));
        for _ in 0..100 {
            srv.tick_mobs();
        }
        let after = ittan(&srv, id).pos.distance(Vec3::new(0.5, 201.0, 0.5));
        assert!(after < start - 2.0, "le petit suit le joueur ({start} -> {after})");
        // La boule de neige le fait grandir.
        let age = ittan(&srv, id).age;
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::SNOWBALL, 4));
        srv.clients.get_mut(&1).unwrap().pos = (ittan(&srv, id).pos - Vec3::Y).to_array();
        srv.interact(1, id);
        assert!((ittan(&srv, id).age - age * 0.9).abs() < 1.0, "un dixieme de moins");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(3));

        // L'adulte : le furoshiki se pose, on y monte a quatre, pas a cinq.
        let big = srv.next_drop;
        srv.spawn_mob(mk::ITTAN_MOMEN, Vec3::new(0.5, 210.0, 10.5), 0.0, 20.0);
        let mut rxs = Vec::new();
        for p in 1..=5u32 {
            if p > 1 {
                rxs.push(join(&mut srv, p, Vec3::new(0.5, 209.0, 6.0)));
            }
            srv.clients.get_mut(&p).unwrap().pos = [0.5, 209.0, 6.0];
        }
        srv.interact(1, big);
        assert!(ittan(&srv, big).ride.seats.is_empty(), "pas sans furoshiki");
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(momen::harness(shared::dyes::RED), 1));
        srv.interact(1, big);
        assert_eq!(ittan(&srv, big).ittan.harness.map(|s| s.id), Some(momen::harness(shared::dyes::RED)));
        assert_eq!(srv.clients[&1].inv[0], None);
        for p in 1..=5u32 {
            srv.interact(p, big);
        }
        assert_eq!(ittan(&srv, big).ride.seats.len(), 4, "quatre places");
        assert_eq!(srv.clients[&5].riding, None);
        assert_eq!(shown_state(ittan(&srv, big)).map(|s| s & mk::ittan::HARNESS), Some(shared::dyes::RED as i16 + 1));
        // Le premier mene : il avance vers ou il regarde, puis monte a la touche de saut.
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.yaw = 0.0;
            c.pitch = 0.0;
            c.steer = shared::proto::steer::FORWARD;
        }
        let z0 = ittan(&srv, big).pos.z;
        for _ in 0..40 {
            srv.tick_mobs();
        }
        let z1 = ittan(&srv, big).pos.z;
        assert!(z1 > z0 + 3.0, "il avance ({z0} -> {z1})");
        let y1 = ittan(&srv, big).pos.y;
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::UP;
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert!(ittan(&srv, big).pos.y > y1 + 2.0, "il monte");
        // On descend : sur son dessus ; il reste immobile.
        srv.interact(1, big);
        assert_eq!(srv.clients[&1].riding, None);
        let m = ittan(&srv, big);
        assert!((srv.clients[&1].pos[1] - (m.pos.y + 4.0)).abs() < 1e-9, "sur son dessus");
        assert!(m.ittan.still > 0);
        // Les autres descendent ; les cisailles reprennent le furoshiki.
        for p in 2..=4u32 {
            srv.interact(p, big);
        }
        srv.clients.get_mut(&2).unwrap().inv[0] = Some(Stack::new(items::SHEARS, 1));
        srv.clients.get_mut(&2).unwrap().pos = (ittan(&srv, big).pos + Vec3::new(0.0, 0.0, -3.0)).to_array();
        srv.interact(2, big);
        assert!(ittan(&srv, big).ittan.harness.is_none());
        assert!(srv.drops.iter().any(|d| d.stack.id == momen::harness(shared::dyes::RED)));
    }

    /// Un joueur debout sur l'adulte le tient immobile ; il se soigne plus vite sous la pluie ; son furoshiki se garde.
    #[test]
    fn standing_on_it_holds_it_still() {
        let mut srv = sky();
        let id = srv.next_drop;
        srv.spawn_mob(mk::ITTAN_MOMEN, Vec3::new(0.5, 210.0, 0.5), 0.0, 20.0);
        let _rx = join(&mut srv, 1, Vec3::new(1.0, 214.0, 0.0));
        for _ in 0..80 {
            srv.tick_mobs();
        }
        let m = ittan(&srv, id);
        assert!(m.ittan.still > 0, "immobile");
        assert!(m.pos.distance(Vec3::new(0.5, 210.0, 0.5)) < 1e-6, "il ne bouge pas");
        assert!(shown_state(m).is_some_and(|s| s & mk::ittan::STILL != 0));
        // Le joueur s'en va : il repart dix ticks plus tard.
        srv.clients.get_mut(&1).unwrap().pos = [20.0, 201.0, 20.0];
        for _ in 0..12 {
            srv.tick_mobs();
        }
        assert_eq!(ittan(&srv, id).ittan.still, 0);
        // Dans les nuages, un point par seconde ; ailleurs, toutes les trente secondes.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.hp = 10.0;
        m.pos.y = 254.0;
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert!(ittan(&srv, id).hp >= 11.0, "soigne dans les nuages");
        // Le furoshiki se garde d'une session a l'autre.
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().ittan.harness = Some(Stack::new(momen::harness(3), 1));
        let saves = srv.mob_saves();
        let s = saves.iter().find(|s| s.kind == mk::ITTAN_MOMEN).unwrap();
        assert_eq!(s.gear.first().copied().flatten().map(|st| st.id), Some(momen::harness(3)));
        let _ = STONE;
    }

    /// G23 : l'adulte tenu sous l'eau se noie (300 ticks d'air, puis 2 points par seconde) ; le petit respire.
    #[test]
    fn the_adult_drowns_the_baby_breathes() {
        let mut srv = sky();
        let _rx = join(&mut srv, 1, Vec3::new(0.5, 201.0, -20.5));
        for x in -8i32..=8 {
            for z in -8i32..=8 {
                for y in 201..=214 {
                    let edge = x.abs() == 8 || z.abs() == 8 || y == 214;
                    srv.world.set([x, y, z], if edge { STONE } else { WATER }, 0);
                }
            }
        }
        let (a, b) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::ITTAN_MOMEN, Vec3::new(-3.0, 202.0, 0.5), 0.0, 20.0);
        srv.spawn_mob(mk::ITTAN_MOMEN, Vec3::new(4.0, 202.0, 0.5), 0.0, 20.0);
        srv.mobs.iter_mut().find(|m| m.id == b).unwrap().age = -100_000.0;
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(ittan(&srv, a).hp <= 18.0, "l'adulte se noie : {}", ittan(&srv, a).hp);
        assert_eq!(ittan(&srv, b).hp, 20.0, "le petit respire");
    }

    /// G23 : sa laisse tient jusqu'a 16 blocs et ne tire qu'au-dela de 10 ; la barque qu'il tient l'est par ses quatre
    /// coins : tiree droit, elle ne tourne pas ; de biais, elle se remet dans l'axe.
    #[test]
    fn its_leash_is_longer_and_four_cornered() {
        use crate::mobs::laisse::{quad, reach, spring_quad, Body};
        assert_eq!(reach(mk::ITTAN_MOMEN), (10.0, 16.0));
        assert_eq!(reach(mk::UMA), (6.0, 12.0));
        assert!(quad(mk::BOAT) && quad(mk::UMA) && quad(mk::BAKU) && !quad(mk::KAMOSHIKA) && !quad(mk::PIG));
        let ghast = Body { pos: Vec3::new(0.0, 210.0, 14.0), vel: Vec3::ZERO, w: 4.0, h: 4.0 };
        let boat = Body { pos: Vec3::new(0.0, 200.0, 0.0), vel: Vec3::ZERO, w: 1.375, h: 0.5625 };
        let (f, t) = spring_quad(&boat, 0.0, &ghast, 0.0, 6.0).expect("tiree");
        assert!(f.z > 0.0 && f.y > 0.0 && t.abs() < 1e-9, "{f:?} {t}");
        let (_, t) = spring_quad(&boat, 0.6, &ghast, 0.0, 6.0).unwrap();
        assert!(t < -1e-6, "elle se remet dans l'axe : {t}");
        let (_, t) = spring_quad(&boat, -0.6, &ghast, 0.0, 6.0).unwrap();
        assert!(t > 1e-6, "dans les deux sens : {t}");
        let mut srv = sky();
        let _rx = join(&mut srv, 1, Vec3::new(0.5, 201.0, 0.5));
        let g = srv.next_drop;
        srv.spawn_mob(mk::ITTAN_MOMEN, Vec3::new(0.5, 201.0, 13.0), 0.0, 20.0);
        let i = srv.mobs.iter().position(|m| m.id == g).unwrap();
        srv.tie(i, shared::proto::Tether::Player(1));
        srv.tick_leashes();
        assert!(srv.mobs[i].leash.to.is_some(), "a 13 blocs, la laisse tient");
        srv.mobs[i].pos.z = 19.0;
        srv.tick_leashes();
        assert!(srv.mobs[i].leash.to.is_none(), "au-dela de 16, elle casse");
    }
}
