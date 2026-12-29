//! Les chariots qui portent un bloc et la fune a malle, comme MinecartChest, MinecartHopper, MinecartTNT,
//! MinecartFurnace et ChestBoat de Minecraft 26.3.
//!
//! - Le daihachi a malle et la fune a malle portent un coffre de 27 cases, le daihachi-entonnoir une tremie de
//!   5 cases : un clic droit les ouvre (la fune a malle prend d'abord un passager, sauf accroupi, ou si elle est
//!   pleine ou noyee). Charges, ils roulent moins loin : leur frein vaut 0,98 par tick, plus un millieme par cran
//!   de vide de la balance onmyo (0,995 a vide). Brises, ils lachent leur objet et tout leur contenu, par
//!   poignees de 10 a 30.
//! - Le daihachi-entonnoir avale, a chaque tick, un objet du conteneur juste au-dessus de lui ; s'il n'y en a pas,
//!   les objets au sol qui le touchent (a 0,25 bloc pres) ou qui sont au-dessus de lui, autant qu'il en tient.
//!   Un rail d'eveil alimente l'arrete, un rail d'eveil eteint le remet en marche. Les tremies et les lanceurs le
//!   remplissent et le vident comme un coffre, lui comme les autres.
//! - Le daihachi a poudre s'amorce sur un rail d'eveil alimente (meche de 80 ticks). Il saute aussi s'il heurte un
//!   bloc lance a plus de 0,1 bloc par tick, s'il tombe de 3 blocs ou plus ; le feu, la lave, une explosion qui le
//!   brisent, ou un coup qui le brise pendant qu'il roule, l'amorcent (meche de 0 a 38 ticks). Puissance 4, plus
//!   jusqu'a 1,5 fois sa vitesse en blocs par tick (5 au plus) ; les rails et les blocs qui les portent resistent.
//! - Le kikansha prend 3 600 ticks de charbon par morceau (32 000 au plus) ; tant qu'il en a, il file a 4 blocs
//!   par seconde, a l'oppose de celui qui l'a charge, puis suit la voie ; sans charbon il freine de 6 % par tick.
//! - La lave use les vehicules de 40 par tick, chaque flamme qu'ils touchent de 10 : ils brulent vite.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;

/// Le charbon d'un kikansha : 3 600 ticks par morceau, 32 000 au plus.
pub(crate) const COAL_TICKS: i32 = 3600;
pub(crate) const FUEL_MAX: i32 = 32_000;
/// Meche du daihachi a poudre amorce par un rail d'eveil.
pub(crate) const FUSE: i32 = 80;
/// Vitesse de pointe du kikansha, en blocs par seconde.
const ENGINE_TOP: f64 = 4.0;
/// Celle de la locomotive du Pacifique.
const PACIFIQUE_TOP: f64 = 7.0;

/// La cle d'un vehicule a coffre parmi les conteneurs a renvoyer (`cont_dirty`) : hors de toute case du monde.
pub(crate) fn cargo_key(v: u32) -> [i32; 3] {
    [i32::MIN, v as i32, i32::MIN]
}

/// Ce qui arrive a un chariot pendant son tick.
#[derive(Default, Debug)]
pub(crate) struct CartEvents {
    /// Un rail d'eveil alimente fait descendre son passager.
    pub eject: bool,
    /// G17 : le meirei-guruma sur un rail d'eveil alimente lance sa commande.
    pub command: bool,
    /// La meche vient de s'allumer.
    pub primed: bool,
    /// Le daihachi a poudre saute, de cette puissance.
    pub blast: Option<f64>,
}

/// Le frein et la vitesse de pointe d'un chariot (getSlowdownFactor, getMaxSpeed, MinecartFurnace) ; `top` : la
/// vitesse de pointe de la regle `vitesse_max_chariot` (8 blocs par seconde d'origine).
/// G22 : dans l'eau, la vitesse de pointe tombe de moitie (OldMinecartBehavior.getMaxSpeed : 0,2 au lieu de 0,4) ;
/// celle du kikansha passe de 0,5 a 0,75 fois la pointe mouillee.
fn roll_of(world: &World, m: &crate::mobs::Mob, ridden: bool, top: f64) -> crate::rails::Roll {
    use crate::rails::Roll;
    let wet = world.get([m.pos.x.floor() as i32, (m.pos.y + 0.1).floor() as i32, m.pos.z.floor() as i32]).is_some_and(|(b, _)| b == WATER);
    let top = if wet { top / 2.0 } else { top };
    match m.kind {
        mk::CHEST_CART | mk::HOPPER_CART => {
            let full = world.cargo.get(&m.id).map_or(0, |s| shared::signal::fullness(s)).min(15);
            Roll { drag: 0.98 + (15 - full) as f64 * 0.001, top, engine: false, wet }
        }
        mk::LOCO_PACIFIQUE => {
            let engine = m.ride.fuel > 0 && m.ride.push.length_squared() > 1e-7;
            Roll { drag: if engine { 1.0 } else { 0.98 * 0.96 }, top: if wet { PACIFIQUE_TOP * 0.5 } else { PACIFIQUE_TOP.min(top) }, engine, wet }
        }
        // L'express des cimes : la meme allure en montee, voir `cart_tick`.
        mk::EXPRESS_CIMES => {
            let engine = m.ride.fuel > 0 && m.ride.push.length_squared() > 1e-7;
            Roll { drag: if engine { 1.0 } else { 0.98 * 0.96 }, top: if wet { PACIFIQUE_TOP * 0.5 } else { PACIFIQUE_TOP.min(top) }, engine, wet }
        }
        mk::FURNACE_CART => {
            let engine = m.ride.fuel > 0 && m.ride.push.length_squared() > 1e-7;
            Roll { drag: if engine { 1.0 } else { 0.98 * 0.96 }, top: if wet { ENGINE_TOP * 0.75 } else { ENGINE_TOP }, engine, wet }
        }
        _ => Roll { drag: if ridden { 0.997 } else { 0.96 }, top, engine: false, wet },
    }
}

/// La poussee d'un corps sur un chariot (AbstractMinecart.push) : de `cart` vers `body`, 0,05 bloc par tick au plus.
fn shove(cart: Vec3, body: Vec3) -> Option<Vec3> {
    let (mut xa, mut za) = (body.x - cart.x, body.z - cart.z);
    let dd = xa * xa + za * za;
    if dd < 1.0e-4 {
        return None;
    }
    let dd = dd.sqrt();
    let pow = (1.0 / dd).min(1.0);
    xa = xa / dd * pow * 0.05;
    za = za / dd * pow * 0.05;
    Some(Vec3::new(xa, 0.0, za))
}

impl Server {
    /// G22 : les corps qui touchent un chariot le poussent (LivingEntity.pushEntities, AbstractMinecart.push) : lui
    /// recule de la poussee, une creature d'un quart ; deux chariots qui se touchent dans l'axe de la voie mettent
    /// leur vitesse en commun (pushOtherMinecart : le kikansha entraine l'autre).
    pub(crate) fn cart_push(&mut self) {
        let carts: Vec<usize> = (0..self.mobs.len()).filter(|&i| mk::is_cart(self.mobs[i].kind) && self.mobs[i].hp > 0.0 && !self.mobs[i].dead).collect();
        if carts.is_empty() {
            return;
        }
        const HW: f64 = 0.49;
        const H: f64 = 0.7;
        let touch = |a: Vec3, ahw: f64, ah: f64, b: Vec3, bhw: f64, bh: f64| (a.x - b.x).abs() < ahw + bhw && (a.z - b.z).abs() < ahw + bhw && a.y < b.y + bh && b.y < a.y + ah;
        let dim = self.dim;
        let walkers: Vec<(Vec3, Option<u32>)> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == dim && c.mode != shared::rules::SPECTATOR).map(|c| (Vec3::from(c.pos), c.riding)).collect();
        for &ci in &carts {
            let (cid, cp) = (self.mobs[ci].id, self.mobs[ci].pos);
            // Les joueurs : seul le chariot bouge (le joueur se pousse lui-meme, chez lui).
            for (p, riding) in &walkers {
                if *riding != Some(cid) && touch(cp, HW, H, *p, 0.3, 1.8) {
                    if let Some(s) = shove(cp, *p) {
                        self.mobs[ci].vel -= s / DT;
                    }
                }
            }
            // Les creatures vivantes : chacun sa part.
            for j in 0..self.mobs.len() {
                let o = &self.mobs[j];
                if j == ci || o.hp <= 0.0 || o.dead || mk::vehicle(o.kind) || mk::spectral(o.kind) || o.seat.is_some() || o.kind == mk::REISEKI {
                    continue;
                }
                let (hw, h) = o.dims();
                if !touch(cp, HW, H, o.pos, hw, h) {
                    continue;
                }
                if let Some(s) = shove(cp, o.pos) {
                    self.mobs[ci].vel -= s / DT;
                    let k = self.mobs[j].knock_k();
                    self.mobs[j].vel += s / 4.0 / DT * if k > 0.0 { 1.0 } else { 0.0 };
                }
            }
        }
        // Chariot contre chariot, a 0,2 bloc pres (OldMinecartBehavior.pushAndPickupEntities).
        for &a in &carts {
            for &b in &carts {
                if a == b {
                    continue;
                }
                let (pa, pb) = (self.mobs[a].pos, self.mobs[b].pos);
                if !touch(pa, HW + 0.2, H, pb, HW, H) {
                    continue;
                }
                // b.push(a) : b recule, a avance (pushOtherMinecart, vu de b).
                let Some(x) = shove(pb, pa) else { continue };
                let dir = Vec3::new(pa.x - pb.x, 0.0, pa.z - pb.z).normalize_or_zero();
                let yaw = self.mobs[b].yaw;
                let facing = Vec3::new(yaw.sin(), 0.0, yaw.cos());
                if dir.dot(facing).abs() < 0.8 {
                    continue;
                }
                let (vb, va) = (self.mobs[b].vel * DT, self.mobs[a].vel * DT);
                let flat = |v: Vec3| Vec3::new(v.x, 0.0, v.z);
                let (fa, fb) = (mk::a_vapeur(self.mobs[a].kind), mk::a_vapeur(self.mobs[b].kind));
                let (nb, na) = if fa && !fb {
                    (Vec3::new(vb.x * 0.2, vb.y, vb.z * 0.2) + flat(va) - x, Vec3::new(va.x * 0.95, va.y, va.z * 0.95))
                } else if fb && !fa {
                    (Vec3::new(vb.x * 0.95, vb.y, vb.z * 0.95), Vec3::new(va.x * 0.2, va.y, va.z * 0.2) + flat(vb) + x)
                } else {
                    let avg = flat(va + vb) / 2.0;
                    (Vec3::new(vb.x * 0.2, vb.y, vb.z * 0.2) + avg - x, Vec3::new(va.x * 0.2, va.y, va.z * 0.2) + avg + x)
                };
                self.mobs[b].vel = nb / DT;
                self.mobs[a].vel = na / DT;
            }
        }
    }
}

/// Puissance du daihachi a poudre qui saute (MinecartTNT.explode) : 4, plus jusqu'a 1,5 fois la racine de
/// `speed_sq` (une vitesse en blocs par tick, au carre ; 5 au plus).
pub(crate) fn tnt_power(speed_sq: f64, rng: &mut Rng) -> f64 {
    4.0 + rng.d() * 1.5 * speed_sq.max(0.0).sqrt().min(5.0)
}

/// Un tick de chariot : les rails (ou la chute), le rail d'eveil, la meche, le charbon. `look` : la poussee du
/// passager ; `ridden` : il a un passager.
pub(crate) fn cart_tick(world: &World, m: &mut crate::mobs::Mob, look: Option<Vec3>, ridden: bool, top: f64, rng: &mut Rng) -> CartEvents {
    let mut ev = CartEvents::default();
    let ridden = ridden || !m.ride.seats.is_empty();
    let roll = roll_of(world, m, ridden, top);
    let steer = if roll.engine { Some(m.ride.push.normalize()) } else { look };
    let mut loose = m.ride.loose;
    let moved = crate::rails::cart_step(world, &mut m.pos, &mut m.vel, &mut m.yaw, steer, roll, &mut loose);
    m.ride.loose = loose;
    // Sa cremaillere mord : la pente ne lui prend rien.
    if m.kind == mk::EXPRESS_CIMES && roll.engine {
        let v = Vec3::new(m.vel.x, 0.0, m.vel.z);
        if v.length() > 0.3 {
            let voulu = (v.length() + 0.4).min(roll.top).max(v.length());
            m.vel = v / v.length() * voulu + Vec3::Y * m.vel.y;
        }
    }
    let flat = Vec3::new(m.vel.x, 0.0, m.vel.z);
    // Le kikansha suit la voie : sa poussee prend le sens ou il roule.
    if mk::a_vapeur(m.kind) && m.ride.push.length_squared() > 1e-4 && (flat * DT).length_squared() > 0.001 {
        m.ride.push = flat.normalize() * m.ride.push.length();
    }
    // Le rail d'eveil : alimente, il fait descendre le passager, arrete l'entonnoir, amorce la poudre ; eteint, il
    // remet l'entonnoir en marche.
    let under = [m.pos.x.floor() as i32, (m.pos.y + 0.1).floor() as i32, m.pos.z.floor() as i32];
    if let Some((ACTIVATOR_RAIL, bm)) = world.get(under) {
        let powered = bm & 8 != 0;
        match m.kind {
            mk::CART if powered => ev.eject = true,
            mk::GURUMA if powered => ev.command = true,
            mk::HOPPER_CART => m.ride.off = powered,
            mk::TNT_CART if powered && m.ride.fuse.is_none() => {
                m.ride.fuse = Some(FUSE);
                ev.primed = true;
            }
            _ => {}
        }
    }
    if m.kind == mk::TNT_CART {
        match m.ride.fuse {
            Some(f) if f > 0 => m.ride.fuse = Some(f - 1),
            Some(_) => ev.blast = Some(tnt_power((flat * DT).length_squared(), rng)),
            None => {}
        }
        if ev.blast.is_none() {
            let crash = moved.crash * DT;
            if crash >= 0.1 {
                ev.blast = Some(tnt_power(crash * crash, rng));
            } else if moved.landed >= 3.0 {
                let d = moved.landed / 10.0;
                ev.blast = Some(tnt_power(d * d, rng));
            }
        }
    }
    if mk::a_vapeur(m.kind) {
        if m.ride.fuel > 0 {
            m.ride.fuel -= 1;
        }
        if m.ride.fuel <= 0 {
            m.ride.push = Vec3::ZERO;
        }
    }
    ev
}

/// L'etat visible d'un vehicule : le kikansha allume (1) ou non (0), la meche du daihachi a poudre (-1 : eteinte).
pub(crate) fn shown_state(m: &crate::mobs::Mob) -> Option<i16> {
    match m.kind {
        mk::FURNACE_CART | mk::LOCO_PACIFIQUE | mk::EXPRESS_CIMES => Some((m.ride.fuel > 0) as i16),
        mk::TNT_CART => Some(m.ride.fuse.map_or(-1, |f| f.min(i16::MAX as i32) as i16)),
        _ => None,
    }
}

/// L'etat visible, s'il vient de changer (le kikansha s'allume ou s'eteint, la meche s'allume).
pub(crate) fn state_change(m: &mut crate::mobs::Mob) -> Option<i16> {
    let key = match m.kind {
        mk::FURNACE_CART | mk::LOCO_PACIFIQUE | mk::EXPRESS_CIMES => (m.ride.fuel > 0) as i16,
        mk::TNT_CART => m.ride.fuse.is_some() as i16,
        _ => return None,
    };
    if key == m.ride.shown {
        return None;
    }
    m.ride.shown = key;
    shown_state(m)
}

impl Server {
    /// Clic droit sur un vehicule : on en descend si l'on y est ; sinon on y monte, on ouvre son coffre, on charge
    /// le kikansha.
    pub(crate) fn vehicle_use(&mut self, id: u32, v: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if c.riding == Some(v) {
            // La nuit, on s'etend sous la bache du chariot.
            let dormir = self.sleep_time() && self.mobs.iter().any(|m| m.id == v && m.kind == mk::CHARIOT);
            self.set_ride(id, None);
            if dormir {
                self.sous_la_bache(id);
            }
            return;
        }
        let Some(m) = self.mobs.iter().find(|m| m.id == v && m.hp > 0.0) else { return };
        if c.dead || c.eye().distance(m.pos) > mk::portee(m.kind) {
            return;
        }
        match m.kind {
            mk::CHEST_CART | mk::HOPPER_CART => self.open_cargo(id, v),
            mk::FURNACE_CART | mk::LOCO_PACIFIQUE | mk::EXPRESS_CIMES => self.feed_engine(id, v),
            mk::TNT_CART | mk::NOROI_GURUMA => {}
            // G17 : le meirei-guruma ouvre son ecran au createur.
            mk::GURUMA => {
                if self.meirei_allowed(id) {
                    let data = m.meirei.as_deref().cloned().unwrap_or_default().encode();
                    if let Some(c) = self.clients.get(&id) {
                        c.send(ServerMsg::EditMeirei { pos: None, cart: Some(v), data, mode: shared::meirei::IMPULSE, cond: false });
                    }
                }
            }
            // La fune a malle : on y prend place s'il en reste une, sans etre accroupi ; sinon on ouvre sa malle.
            mk::CHEST_BOAT | mk::CHARIOT | mk::VAPEUR | mk::POSTALE => {
                if c.sneaking || !crate::bateau::room(m) {
                    self.open_cargo(id, v);
                } else {
                    self.ride_toggle(id, v);
                }
            }
            _ => self.ride_toggle(id, v),
        }
    }

    /// Ouvre le coffre (ou la tremie) d'un vehicule.
    fn open_cargo(&mut self, id: u32, v: u32) {
        let Some(kind) = self.mobs.iter().find(|m| m.id == v).map(|m| m.kind) else { return };
        let n = mk::cargo_slots(kind);
        self.world.cargo.entry(v).or_insert_with(|| vec![None; n]).resize(n, None);
        self.open_window(id, Win::Cart(v));
    }

    /// Clic droit sur le kikansha : un charbon tenu en main lui donne 3 600 ticks (s'il reste de la place sous les
    /// 32 000) ; s'il en a, il part a l'oppose du joueur.
    fn feed_engine(&mut self, id: u32, v: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { return };
        let me = Vec3::from(c.pos);
        let creative = c.mode == shared::rules::CREATIVE;
        let hand = if c.inv[c.sel].is_some_and(|st| st.id == items::COAL) {
            Some(&mut c.inv[c.sel])
        } else if c.offhand.is_some_and(|st| st.id == items::COAL) {
            Some(&mut c.offhand)
        } else {
            None
        };
        if let Some(slot) = hand {
            if m.ride.fuel + COAL_TICKS <= FUEL_MAX {
                if !creative {
                    *slot = slot.and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    c.inv_dirty = true;
                }
                m.ride.fuel += COAL_TICKS;
            }
        }
        if m.ride.fuel > 0 {
            m.ride.push = Vec3::new(m.pos.x - me.x, 0.0, m.pos.z - me.z);
        }
    }

    /// Le vehicule a coffre dont la boite touche la case `c`, s'il y en a un.
    pub(crate) fn cargo_at(&self, c: [i32; 3]) -> Option<u32> {
        let (x, y, z) = (c[0] as f64, c[1] as f64, c[2] as f64);
        self.mobs
            .iter()
            .find(|m| {
                let (hw, h) = m.dims();
                m.hp > 0.0
                    && mk::cargo_slots(m.kind) > 0
                    && m.pos.x - hw < x + 1.0
                    && m.pos.x + hw > x
                    && m.pos.z - hw < z + 1.0
                    && m.pos.z + hw > z
                    && m.pos.y < y + 1.0
                    && m.pos.y + h > y
            })
            .map(|m| m.id)
    }

    /// Range un objet dans le vehicule a coffre qui touche la case `c`. Vrai si c'est fait.
    pub(crate) fn cargo_insert(&mut self, c: [i32; 3], st: Stack) -> bool {
        let Some(v) = self.cargo_at(c) else { return false };
        let done = self.world.cargo.get_mut(&v).is_some_and(|slots| add_to(slots, st).is_none());
        if done {
            self.cont_dirty.insert(cargo_key(v));
        }
        done
    }

    /// Le vehicule disparu lache tout ce qu'il portait (Containers.dropContents), sauf s'il est tombe dans le vide.
    pub(crate) fn spill_cargo(&mut self, v: u32, at: Vec3) {
        let Some(slots) = self.world.cargo.remove(&v) else { return };
        if at.y < shared::terre::sous_tout(self.dim, 10.0) {
            return;
        }
        for st in slots.into_iter().flatten() {
            let mut st = st;
            while st.n > 0 {
                let k = (self.rng.range(10, 31) as u8).min(st.n);
                st.n -= k;
                let pos = Vec3::new(at.x.floor() + 0.125 + self.rng.d() * 0.75, at.y + self.rng.d() * 0.75, at.z.floor() + 0.125 + self.rng.d() * 0.75);
                let mut tri = |a: f64| (a + 0.11485 * (self.rng.d() - self.rng.d())) * 20.0;
                let vel = Vec3::new(tri(0.0), tri(0.2), tri(0.0));
                self.spawn_drop(pos, vel, Stack { n: k, ..st }, 0.5);
            }
        }
    }

    /// Les vehicules, chaque tick, apres leur mouvement : le daihachi-entonnoir avale, la lave et le feu les brulent.
    pub(crate) fn tick_wagons(&mut self) {
        let hoppers: Vec<(u32, Vec3)> = self.mobs.iter().filter(|m| m.kind == mk::HOPPER_CART && m.hp > 0.0 && !m.ride.off).map(|m| (m.id, m.pos)).collect();
        for (v, pos) in hoppers {
            self.cart_suck(v, pos);
        }
        let burning: Vec<(u32, f64)> = self
            .mobs
            .iter()
            .filter(|m| mk::vehicle(m.kind) && m.hp > 0.0)
            .filter_map(|m| {
                let (hw, h) = m.dims();
                let (mut lava, mut flames) = (false, 0);
                for x in (m.pos.x - hw).floor() as i32..=(m.pos.x + hw).floor() as i32 {
                    for y in m.pos.y.floor() as i32..=(m.pos.y + h).floor() as i32 {
                        for z in (m.pos.z - hw).floor() as i32..=(m.pos.z + hw).floor() as i32 {
                            match self.world.get([x, y, z]).map(|b| b.0) {
                                Some(LAVA) => lava = true,
                                Some(FIRE) => flames += 1,
                                _ => {}
                            }
                        }
                    }
                }
                let dmg = if lava { 4.0 } else { 0.0 } + flames as f64;
                (dmg > 0.0).then_some((m.id, dmg))
            })
            .collect();
        for (v, dmg) in burning {
            self.hurt_vehicle(v, dmg, false, true);
        }
    }

    /// Le daihachi-entonnoir avale : un objet du conteneur au-dessus de lui, ou, s'il n'y en a pas, une pile posee
    /// contre lui ou au-dessus (MinecartHopper.suckInItems).
    fn cart_suck(&mut self, v: u32, pos: Vec3) {
        let room = |slots: &[Slot], id: shared::items::Id| slots.iter().any(|s| s.is_none_or(|x| x.id == id && x.n < items::max_stack(id)));
        let above = [pos.x.floor() as i32, (pos.y + 1.5).floor() as i32, pos.z.floor() as i32];
        match self.hopper_source(above) {
            Some(Some(st)) => {
                if self.world.cargo.get(&v).is_some_and(|c| room(c, st.id)) {
                    self.hopper_take(above, st);
                    if let Some(c) = self.world.cargo.get_mut(&v) {
                        add_to(c, Stack { n: 1, ..st });
                    }
                    self.cont_dirty.insert(cargo_key(v));
                }
            }
            Some(None) => {}
            None => {
                let (hw, h) = mk::size(mk::HOPPER_CART);
                // Une pile au sol : une boite de 0,25 de cote.
                let touches = |p: Vec3| {
                    let near = (p.x - pos.x).abs() < hw + 0.25 + 0.125 && (p.z - pos.z).abs() < hw + 0.25 + 0.125 && p.y + 0.25 > pos.y && p.y < pos.y + h;
                    let over = (p.x - pos.x).abs() < 0.5 + 0.125 && (p.z - pos.z).abs() < 0.5 + 0.125 && p.y + 0.25 > pos.y + 0.6875 && p.y < pos.y + 2.0;
                    near || over
                };
                let Some(i) = self.drops.iter().position(|d| touches(d.pos)) else { return };
                let st = self.drops[i].stack;
                let left = self.world.cargo.get_mut(&v).and_then(|c| add_to(c, st));
                if left.map_or(0, |l| l.n) < st.n {
                    self.cont_dirty.insert(cargo_key(v));
                    match left {
                        Some(l) => self.drops[i].stack = l,
                        None => {
                            let gone = self.drops.remove(i);
                            self.broadcast(ServerMsg::DropRemove { id: gone.id }, None);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Une voie droite d'est en ouest a y = 301, sur un sol de pierre, de x = 0 a 15.
    fn track() -> Server {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -4..20 {
            for x in -4..20 {
                srv.world.set([x, 300, z], STONE, 0);
                for y in 301..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        for x in 0..16 {
            srv.world.set([x, 301, 8], RAIL, 0);
            srv.fix_rails_around([x, 301, 8]);
        }
        srv.world.updates.clear();
        srv
    }

    fn player(srv: &mut Server, id: u32, pos: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        srv.clients.insert(id, c);
        rx
    }

    /// G22 : un cochon contre le chariot le pousse le long de la voie ; deux chariots se passent leur elan ; dans
    /// l'eau, la pointe tombe de moitie.
    #[test]
    fn carts_are_pushed_and_slowed_by_water() {
        let mut srv = track();
        srv.spawning = false;
        let v = cart(&mut srv, mk::CART, 4.5);
        let pig = srv.next_drop;
        srv.spawn_mob(mk::PIG, Vec3::new(4.0, 301.0, 8.9), 0.0, 10.0);
        for _ in 0..20 {
            srv.mobs.iter_mut().find(|m| m.id == pig).unwrap().pos = mob(&srv, v).pos + Vec3::new(-0.5, 0.0, 0.4);
            srv.cart_push();
            srv.tick_mobs();
        }
        assert!(mob(&srv, v).pos.x > 4.6, "pousse vers +x : {}", mob(&srv, v).pos.x);
        assert!((mob(&srv, v).pos.z - 8.5).abs() < 0.01, "il reste sur la voie");
        // Un chariot lance rattrape l'autre : ils partagent leur elan.
        srv.mobs.retain(|m| m.id != pig);
        let w = cart(&mut srv, mk::CART, 9.5);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().pos = Vec3::new(8.6, 301.0, 8.5);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().vel = Vec3::new(6.0, 0.0, 0.0);
        srv.mobs.iter_mut().find(|m| m.id == w).unwrap().vel = Vec3::ZERO;
        srv.cart_push();
        assert!(mob(&srv, w).vel.x > 1.0, "l'autre part : {}", mob(&srv, w).vel);
        // Dans l'eau : la pointe de moitie.
        srv.world.set([12, 301, 8], WATER, 0);
        let m = srv.mobs.iter_mut().find(|m| m.id == w).unwrap();
        m.pos = Vec3::new(12.5, 301.0, 8.5);
        let roll = roll_of(&srv.world, mob(&srv, w), false, 8.0);
        assert!(roll.wet && roll.top == 4.0);
    }

    fn cart(srv: &mut Server, kind: shared::mobs::Espece, x: f64) -> u32 {
        srv.spawn_vehicle(kind, Vec3::new(x, 301.0, 8.5), std::f64::consts::FRAC_PI_2).expect("chariot")
    }

    fn mob(srv: &Server, v: u32) -> &crate::mobs::Mob {
        srv.mobs.iter().find(|m| m.id == v).expect("vehicule")
    }

    #[test]
    fn derived_carts_are_crafted_and_carry_their_block() {
        let grid = |a: shared::items::Id, b: shared::items::Id, at: usize| {
            let mut g = [None; 9];
            g[at] = Some(Stack::new(a, 1));
            g[8 - at] = Some(Stack::new(b, 1));
            g
        };
        for (block, vehicle, item) in [
            (CHEST as shared::items::Id, items::CART, items::CHEST_CART),
            (HOPPER as shared::items::Id, items::CART, items::HOPPER_CART),
            (EXPLOSIVE as shared::items::Id, items::CART, items::TNT_CART),
            (FURNACE as shared::items::Id, items::CART, items::FURNACE_CART),
            (CHEST as shared::items::Id, items::FUNE, items::CHEST_FUNE),
        ] {
            // Sans forme : n'importe ou dans la grille.
            for at in [0, 2, 3] {
                assert_eq!(shared::craft::result(&grid(block, vehicle, at)).map(|s| s.id), Some(item));
            }
            let kind = mk::vehicle_of_item(item).expect("un vehicule");
            assert_eq!(mk::vehicle_item(kind), Some(item));
            assert_eq!(items::max_stack(item), 1);
        }
        assert_eq!(mk::cargo_slots(mk::CHEST_CART), 27);
        assert_eq!(mk::cargo_slots(mk::HOPPER_CART), 5);
        assert_eq!(mk::seats(mk::CHEST_CART), 0);
        assert_eq!(mk::seats(mk::CHEST_BOAT), 1);
        assert!(shared::craft::fuel(items::CHEST_FUNE) > shared::craft::fuel(shared::blocks::CHEST as shared::items::Id));
    }

    #[test]
    fn chest_cart_opens_rolls_heavier_and_spills_when_broken() {
        let mut srv = track();
        let v = cart(&mut srv, mk::CHEST_CART, 2.5);
        let _rx = player(&mut srv, 1, [2.5, 301.0, 10.0]);
        let empty = roll_of(&srv.world, mob(&srv, v), false, crate::rails::TOP_SPEED).drag;
        srv.vehicle_use(1, v);
        assert_eq!(srv.clients[&1].window, Win::Cart(v));
        // On y range une pile depuis l'inventaire, d'un clic avec Maj.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::DIAMOND, 64));
        srv.click(1, SlotRef::Inv(0), false, true);
        assert_eq!(srv.world.cargo[&v][0], Some(Stack::new(items::DIAMOND, 64)));
        assert!(srv.cont_dirty.contains(&cargo_key(v)));
        // Vide ou charge : le frein n'est pas le meme.
        let loaded = roll_of(&srv.world, mob(&srv, v), false, crate::rails::TOP_SPEED).drag;
        assert!((empty - 0.995).abs() < 1e-9 && loaded < empty, "{empty} {loaded}");
        // Il ne prend personne.
        srv.close_window(1);
        srv.ride_toggle(1, v);
        assert_eq!(srv.clients[&1].riding, None);
        // Brise : son objet et son contenu.
        srv.hurt_vehicle(v, 5.0, false, false);
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != v));
        assert!(!srv.world.cargo.contains_key(&v));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::CHEST_CART).count(), 1);
        let diamonds: u32 = srv.drops.iter().filter(|d| d.stack.id == items::DIAMOND).map(|d| d.stack.n as u32).sum();
        assert_eq!(diamonds, 64, "tout le contenu tombe, en plusieurs poignees");
        assert!(srv.drops.iter().filter(|d| d.stack.id == items::DIAMOND).count() >= 3);
    }

    #[test]
    fn hopper_cart_sucks_items_and_hoppers_feed_and_drain_carts() {
        let mut srv = track();
        let v = cart(&mut srv, mk::HOPPER_CART, 4.5);
        // Une pile posee contre lui.
        srv.spawn_drop(Vec3::new(5.1, 301.1, 8.5), Vec3::ZERO, Stack::new(items::STRING, 12), 0.0);
        srv.tick_wagons();
        assert_eq!(srv.world.cargo[&v][0], Some(Stack::new(items::STRING, 12)));
        assert!(srv.drops.is_empty());
        // Un coffre au-dessus : un objet par tick.
        srv.world.set([4, 302, 8], CHEST, 0);
        srv.world.chests.insert([4, 302, 8], vec![None; 27]);
        srv.world.chests.get_mut(&[4, 302, 8]).unwrap()[3] = Some(Stack::new(items::COAL, 3));
        for _ in 0..2 {
            srv.tick_wagons();
        }
        assert_eq!(srv.world.chests[&[4, 302, 8]][3], Some(Stack::new(items::COAL, 1)));
        assert_eq!(srv.world.cargo[&v][1], Some(Stack::new(items::COAL, 2)));
        // Un rail d'eveil alimente l'arrete ; eteint, il repart.
        srv.world.set([4, 301, 8], ACTIVATOR_RAIL, 8);
        srv.tick_mobs();
        assert!(mob(&srv, v).ride.off);
        srv.tick_wagons();
        assert_eq!(srv.world.chests[&[4, 302, 8]][3], Some(Stack::new(items::COAL, 1)), "arrete, il n'avale plus");
        srv.world.set([4, 301, 8], ACTIVATOR_RAIL, 0);
        srv.tick_mobs();
        assert!(!mob(&srv, v).ride.off);

        // Une tremie sous la voie vide un daihachi a malle ; une autre, au-dessus, le remplit.
        let mut srv = track();
        let v = cart(&mut srv, mk::CHEST_CART, 6.5);
        srv.world.cargo.get_mut(&v).unwrap()[0] = Some(Stack::new(items::BONE, 2));
        srv.world.set([6, 300, 8], HOPPER, 0);
        srv.fit_container([6, 300, 8], HOPPER);
        srv.world.set([6, 303, 8], HOPPER, 3);
        srv.fit_container([6, 303, 8], HOPPER);
        srv.world.chests.get_mut(&[6, 303, 8]).unwrap()[0] = Some(Stack::new(items::FEATHER, 1));
        // Deux tremies l'une sur l'autre versent vers le bas (meta 3), jusque dans la case du chariot.
        srv.world.set([6, 302, 8], HOPPER, 3);
        srv.fit_container([6, 302, 8], HOPPER);
        srv.world.signal.insert([6, 300, 8]);
        srv.world.signal.insert([6, 302, 8]);
        srv.world.signal.insert([6, 303, 8]);
        for _ in 0..4 {
            srv.tick_hoppers();
        }
        let below = &srv.world.chests[&[6, 300, 8]];
        assert!(below.iter().flatten().any(|s| s.id == items::BONE), "la tremie du dessous vide le chariot");
        // La plume est descendue dans le chariot (et la tremie du dessous a pu la reprendre).
        let feather = |s: &[Slot]| s.iter().flatten().any(|s| s.id == items::FEATHER);
        assert!(feather(&srv.world.cargo[&v]) || feather(below), "celles du dessus le remplissent");
        assert!(!feather(&srv.world.chests[&[6, 303, 8]]) && !feather(&srv.world.chests[&[6, 302, 8]]));
    }

    #[test]
    fn tnt_cart_primes_on_a_live_wake_rail_and_blows_up() {
        let mut srv = track();
        srv.world.set([10, 301, 8], ACTIVATOR_RAIL, 8);
        let v = cart(&mut srv, mk::TNT_CART, 8.5);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().vel = Vec3::new(3.0, 0.0, 0.0);
        let rx = {
            let (tx, rx) = mpsc::channel();
            let mut c = Client::new(tx, [0.5, 301.0, 0.5]);
            c.ready = true;
            srv.clients.insert(1, c);
            rx
        };
        let mut primed_at = None;
        for t in 0..200 {
            srv.tick_mobs();
            if primed_at.is_none() && srv.mobs.iter().any(|m| m.id == v && m.ride.fuse.is_some()) {
                primed_at = Some(t);
            }
            if srv.mobs.iter().all(|m| m.id != v) {
                let t0 = primed_at.expect("amorce avant de sauter");
                assert!((80..=82).contains(&(t - t0)), "quatre secondes de meche : {}", t - t0);
                assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if id == v && state > 0)));
                // Les rails et ce qui les porte ont resiste.
                assert_eq!(srv.world.get([10, 301, 8]).map(|b| b.0), Some(ACTIVATOR_RAIL));
                return;
            }
        }
        panic!("le daihachi a poudre n'a pas saute");
    }

    #[test]
    fn tnt_cart_breaks_whole_at_rest_but_primes_when_struck_by_fire_or_rolling() {
        let mut srv = track();
        let v = cart(&mut srv, mk::TNT_CART, 3.5);
        srv.hurt_vehicle(v, 5.0, false, false);
        srv.tick_mobs();
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::TNT_CART).count(), 1, "a l'arret, il redevient un objet");
        let v = cart(&mut srv, mk::TNT_CART, 6.5);
        srv.hurt_vehicle(v, 5.0, false, true);
        let fuse = mob(&srv, v).ride.fuse.expect("le feu l'amorce");
        assert!((0..39).contains(&fuse));
        // Un coup qui le brise quand il roule l'amorce aussi.
        let w = cart(&mut srv, mk::TNT_CART, 12.5);
        srv.mobs.iter_mut().find(|m| m.id == w).unwrap().vel = Vec3::new(4.0, 0.0, 0.0);
        srv.hurt_vehicle(w, 5.0, false, false);
        assert!(mob(&srv, w).ride.fuse.is_some());
        // Lance contre un mur : il saute aussitot.
        let mut srv = track();
        srv.world.set([16, 301, 8], STONE, 0);
        let v = cart(&mut srv, mk::TNT_CART, 13.5);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().vel = Vec3::new(7.0, 0.0, 0.0);
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| m.id != v), "il saute contre le mur");
    }

    #[test]
    fn furnace_cart_burns_coal_and_pushes_away_from_the_player() {
        let mut srv = track();
        let v = cart(&mut srv, mk::FURNACE_CART, 5.5);
        let _rx = player(&mut srv, 1, [3.6, 301.0, 8.5]);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::COAL, 20));
        for _ in 0..10 {
            srv.vehicle_use(1, v);
        }
        // 3 600 ticks par charbon, 32 000 au plus : huit charbons.
        assert_eq!(mob(&srv, v).ride.fuel, 8 * COAL_TICKS);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(12));
        for _ in 0..30 {
            srv.tick_mobs();
        }
        let m = mob(&srv, v);
        assert!(m.pos.x > 7.0 && (m.vel.x - 4.0).abs() < 1e-6, "il file vers l'est a 4 blocs par seconde : {:?} {:?}", m.pos, m.vel);
        assert_eq!(m.ride.fuel, 8 * COAL_TICKS - 30);
        // A court de charbon, il s'arrete vite (6 % de frein par tick).
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().ride.fuel = 1;
        for _ in 0..90 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, v).vel.length() < 0.05, "{:?}", mob(&srv, v).vel);
    }

    #[test]
    fn carts_derail_at_the_end_of_the_track_and_fall_off_broken_rails() {
        let mut srv = track();
        let v = cart(&mut srv, mk::CHEST_CART, 13.5);
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().vel = Vec3::new(6.0, 0.0, 0.0);
        for _ in 0..40 {
            srv.tick_mobs();
        }
        let m = mob(&srv, v);
        assert!(m.pos.x > 16.0 && m.pos.x < 18.0 && m.vel.length() < 0.05, "il quitte la voie et s'arrete sur le sol : {:?}", m.pos);
        // Une voie en l'air dont on retire le rail : le chariot tombe.
        let mut srv = track();
        srv.world.set([2, 304, 2], RAIL, 0);
        let v = srv.spawn_vehicle(mk::CART, Vec3::new(2.5, 304.0, 2.5), 0.0).unwrap();
        srv.tick_mobs();
        assert!((mob(&srv, v).pos.y - 304.0).abs() < 1e-9);
        srv.world.set([2, 304, 2], AIR, 0);
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!((mob(&srv, v).pos.y - 301.0).abs() < 1e-6, "pose sur le sol : {:?}", mob(&srv, v).pos);
    }

    #[test]
    fn chest_boat_seats_one_and_opens_its_chest_otherwise() {
        let mut srv = track();
        for x in 0..6 {
            for z in 0..6 {
                srv.world.set([x, 300, z], WATER, 0);
            }
        }
        let b = srv.spawn_vehicle(mk::CHEST_BOAT, Vec3::new(2.5, 300.6, 2.5), 0.0).unwrap();
        let _a = player(&mut srv, 1, [2.5, 301.0, 4.0]);
        let _b = player(&mut srv, 2, [2.5, 301.0, 1.0]);
        srv.vehicle_use(1, b);
        assert_eq!(srv.clients[&1].riding, Some(b));
        // Pleine : le second ouvre la malle.
        srv.vehicle_use(2, b);
        assert_eq!(srv.clients[&2].riding, None);
        assert_eq!(srv.clients[&2].window, Win::Cart(b));
        // Le passager seul est 0,15 bloc en avant.
        let off = mk::seat_offset(mk::CHEST_BOAT, 0.0, 0, 1, true, false);
        assert!((off[2] - 0.15).abs() < 1e-9);
        // Brisee : la fune a malle et ce qu'elle portait.
        srv.world.cargo.get_mut(&b).unwrap()[5] = Some(Stack::new(items::ARROW, 7));
        srv.hurt_vehicle(b, 5.0, false, false);
        srv.tick_mobs();
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::CHEST_FUNE).count(), 1);
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::ARROW).map(|d| d.stack.n).sum::<u8>(), 7);
    }

    #[test]
    fn lava_and_fire_burn_vehicles() {
        let mut srv = track();
        let v = cart(&mut srv, mk::CART, 2.5);
        srv.world.set([2, 301, 9], LAVA, 0);
        srv.world.set([2, 302, 8], LAVA, 0);
        for _ in 0..3 {
            srv.tick_wagons();
        }
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != v), "la lave le brule en deux ticks");
    }

    #[test]
    fn vehicles_with_cargo_survive_a_restart() {
        let mut srv = track();
        let v = cart(&mut srv, mk::CHEST_CART, 2.5);
        srv.world.cargo.get_mut(&v).unwrap()[26] = Some(Stack::new(items::DIAMOND, 5));
        let f = cart(&mut srv, mk::FURNACE_CART, 9.5);
        srv.mobs.iter_mut().find(|m| m.id == f).unwrap().ride.fuel = 777;
        let saves = srv.mob_saves();
        let mut srv = track();
        for s in saves {
            srv.restore_mob(s);
        }
        let c = srv.mobs.iter().find(|m| m.kind == mk::CHEST_CART).expect("le daihachi a malle");
        assert_eq!(srv.world.cargo[&c.id][26], Some(Stack::new(items::DIAMOND, 5)));
        assert!((c.yaw - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert_eq!(srv.mobs.iter().find(|m| m.kind == mk::FURNACE_CART).map(|m| m.ride.fuel), Some(777));
    }
}
