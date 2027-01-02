//! Les chariots qui portent un bloc et la fune a malle, comme MinecartChest, MinecartHopper, MinecartTNT,
//! MinecartFurnace et ChestBoat de Minecraft 26.3.
//!
//! - Le daihachi a malle et la fune a malle portent un coffre de 27 cases, le daihachi-entonnoir une tremie de
//!   5 cases : un clic droit les ouvre (la fune a malle prend d'abord un passager, sauf accroupi, ou si elle est
//!   pleine ou noyee). Charges, ils sont plus longs a lancer, et roulent plus loin. Brises, ils lachent leur objet et
//!   tout leur contenu, par poignees de 10 a 30.
//! - Le daihachi-entonnoir avale, a chaque tick, un objet du conteneur juste au-dessus de lui ; s'il n'y en a pas,
//!   les objets au sol qui le touchent (a 0,25 bloc pres) ou qui sont au-dessus de lui, autant qu'il en tient.
//!   Un rail d'eveil alimente l'arrete, un rail d'eveil eteint le remet en marche. Les tremies et les lanceurs le
//!   remplissent et le vident comme un coffre, lui comme les autres.
//! - Le daihachi a poudre s'amorce sur un rail d'eveil alimente (meche de 80 ticks). Il saute aussi s'il heurte un
//!   bloc lance a plus de 0,1 bloc par tick, s'il tombe de 3 blocs ou plus ; le feu, la lave, une explosion qui le
//!   brisent, ou un coup qui le brise pendant qu'il roule, l'amorcent (meche de 0 a 38 ticks). Puissance 4, plus
//!   jusqu'a 1,5 fois sa vitesse en blocs par tick (5 au plus) ; les rails et les blocs qui les portent resistent.
//! - Le kikansha est une petite machine a vapeur : un kilowatt, un kilo de charbon toutes les vingt-cinq minutes. Il
//!   part a l'oppose de celui qui l'a charge, puis suit la voie. Ses roues ne tiennent qu'a un quart de son poids : lance,
//!   il passe une bosse, mais il ne gravit pas une pente ; il y faut la cremaillere de l'express des cimes.
//! - La lave use les vehicules de 40 par tick, chaque flamme qu'ils touchent de 10 : ils brulent vite.
use super::*;
use shared::blocks::*;
use shared::mobs as mk;

/// Une petite machine a vapeur rend un vingtieme de ce qu'elle brule ; son coffre tient huit heures et vingt minutes de feu (ticks).
const RENDEMENT: f64 = 0.05;
pub(crate) const FUEL_MAX: i32 = 600_000;
/// Meche du daihachi a poudre amorce par un rail d'eveil.
pub(crate) const FUSE: i32 = 80;
/// La machine d'un chariot a vapeur : sa puissance (W), sa vitesse de pointe (m/s), et si elle mord dans une cremaillere (elle donne alors
/// toute sa force des un metre vingt par seconde).
fn machine(k: shared::mobs::Espece) -> Option<(f64, f64, bool)> {
    Some(match k {
        mk::FURNACE_CART => (1000.0, 4.0, false),
        mk::LOCO_PACIFIQUE => (3000.0, 7.0, false),
        mk::EXPRESS_CIMES => (12_000.0, 7.0, true),
        _ => return None,
    })
}

/// Ce que donne un kilo de ceci dans une chaudiere (J) : charbon, charbon de bois, bois, tourbe ; rien si cela ne s'y jette pas.
fn au_kilo(de: &Stack) -> Option<f64> {
    use shared::apport as ap;
    if matches!(de.id, items::LAVA_BUCKET | ap::PETROLE | ap::GAZ_NATUREL) {
        return None;
    }
    let j = shared::craft::fuel(de.id) * shared::craft::FOYER / shared::pesee::kilos(de);
    (j > 8e6).then_some(j)
}

/// Ce que pese un chariot avec sa charge et ses gens (kg).
pub(crate) fn poids(world: &World, m: &crate::mobs::Mob) -> f64 {
    let charge = world.cargo.get(&m.id).map_or(0.0, |l| shared::rangement::kilos(l));
    shared::foule::vide(m.kind) + charge + shared::physics::HOMME * m.ride.seats.len() as f64
}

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
    /// Sa machine ne gravit pas la pente.
    pub patine: bool,
}

/// Comment roule un chariot : son poids, sa machine ; `top` : la vitesse de pointe de la regle `vitesse_max_chariot` (8 metres par seconde
/// d'origine).
fn roll_of(world: &World, m: &crate::mobs::Mob, top: f64) -> crate::rails::Roll {
    use crate::rails::Roll;
    let wet = world.get([m.pos.x.floor() as i32, (m.pos.y + 0.1).floor() as i32, m.pos.z.floor() as i32]).is_some_and(|(b, _)| b == WATER);
    let kg = poids(world, m);
    let feu = m.ride.fuel > 0 && m.ride.push.length_squared() > 1e-7;
    match machine(m.kind) {
        Some((watts, pointe, dents)) => {
            let tient = if dents { watts / 1.2 } else { crate::rails::ADHERE * shared::physics::G * kg };
            Roll { kg: kg + m.ride.traine, top: pointe.min(top), watts: if feu { watts } else { 0.0 }, tient, wet }
        }
        None => Roll { kg, top, watts: 0.0, tient: 0.0, wet },
    }
}

/// Ce que l'on pousse un chariot (N), la ou l'on s'y appuie : toute sa force des que le corps s'y enfonce d'une largeur de main.
fn appui(cart: Vec3, p: Vec3, large: f64, force: f64) -> Vec3 {
    let d = Vec3::new(cart.x - p.x, 0.0, cart.z - p.z);
    let creux = large - d.x.abs().max(d.z.abs());
    d.normalize_or_zero() * force * (creux / 0.1).clamp(0.0, 1.0)
}
/// Plus vite que la course, on ne pousse plus (m/s).
const COURSE: f64 = 5.0;
/// Ce que garde d'elan un choc entre deux chariots.
const REBOND: f64 = 0.3;

impl Server {
    /// Les corps qui touchent un chariot le poussent : un homme de ses trente-cinq kilos de poussee, une bete de la moitie de son poids ; il
    /// bouscule celle qu'il rattrape. Deux chariots qui se heurtent dans l'axe de la voie partagent leur elan, selon ce qu'ils pesent.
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
            let cp = self.mobs[ci].pos;
            let kg = poids(&self.world, &self.mobs[ci]);
            let pousse = |v: &mut Vec3, n: Vec3| {
                if v.dot(n.normalize_or_zero()) < COURSE {
                    *v += n * (DT / kg);
                }
            };
            // Les joueurs : seul le chariot bouge (le joueur se pousse lui-meme, chez lui).
            for (p, riding) in &walkers {
                if riding.is_none() && touch(cp, HW, H, *p, 0.3, 1.8) {
                    pousse(&mut self.mobs[ci].vel, appui(cp, *p, HW + 0.3, shared::foule::POUSSEE));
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
                let (elle, op) = (crate::depouille::kilos(o), o.pos);
                pousse(&mut self.mobs[ci].vel, appui(cp, op, HW + hw, shared::foule::FROTTE * shared::physics::G * elle));
                // Il la rattrape : ils vont ensemble.
                let n = Vec3::new(op.x - cp.x, 0.0, op.z - cp.z).normalize_or_zero();
                let u = (self.mobs[ci].vel - self.mobs[j].vel).dot(n);
                if u > 0.0 && self.mobs[j].knock_k() > 0.0 {
                    let elan = n * u * kg * elle / (kg + elle);
                    self.mobs[ci].vel -= elan / kg;
                    self.mobs[j].vel += elan / elle;
                }
            }
        }
        // Chariot contre chariot, caisse contre caisse.
        for (k, &a) in carts.iter().enumerate() {
            for &b in &carts[k + 1..] {
                let (pa, pb) = (self.mobs[a].pos, self.mobs[b].pos);
                if !touch(pa, HW, H, pb, HW, H) {
                    continue;
                }
                let n = Vec3::new(pb.x - pa.x, 0.0, pb.z - pa.z);
                let (loin, n) = (n.length(), n.normalize_or_zero());
                let yaw = self.mobs[b].yaw;
                if n.dot(Vec3::new(yaw.sin(), 0.0, yaw.cos())).abs() < 0.8 {
                    continue;
                }
                let (ka, kb) = (poids(&self.world, &self.mobs[a]), poids(&self.world, &self.mobs[b]));
                // Ils se rapprochent : le choc les renvoie un peu ; et ils ne restent pas l'un dans l'autre.
                let u = (self.mobs[a].vel - self.mobs[b].vel).dot(n);
                let change = if u > 0.0 { u * (1.0 + REBOND) } else { 0.0 }.max(u + (2.0 * HW - loin) * 3.0);
                if change > 0.0 {
                    let elan = n * change * ka * kb / (ka + kb);
                    self.mobs[a].vel -= elan / ka;
                    self.mobs[b].vel += elan / kb;
                }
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
/// passager.
pub(crate) fn cart_tick(world: &World, m: &mut crate::mobs::Mob, look: Option<Vec3>, top: f64, rng: &mut Rng) -> CartEvents {
    let mut ev = CartEvents::default();
    let roll = roll_of(world, m, top);
    let steer = if roll.watts > 0.0 { Some(m.ride.push.normalize()) } else { look };
    let mut loose = m.ride.loose;
    let moved = crate::rails::cart_step(world, &mut m.pos, &mut m.vel, &mut m.yaw, steer, roll, &mut loose);
    m.ride.loose = loose;
    ev.patine = moved.patine;
    let flat = Vec3::new(m.vel.x, 0.0, m.vel.z);
    // Le kikansha suit la voie : sa poussee prend le sens ou il roule, sauf si la pente le fait reculer.
    if mk::a_vapeur(m.kind) && m.ride.push.length_squared() > 1e-4 && (flat * DT).length_squared() > 0.001 {
        let va = flat.normalize();
        if va.dot(m.ride.push.normalize()) > -0.5 {
            m.ride.push = va * m.ride.push.length();
        }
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
            mk::BROUETTE | mk::CHARRETTE => {
                if c.sneaking {
                    self.open_cargo(id, v);
                } else {
                    self.prendre_les_brancards(id, v);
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
        let l = self.world.cargo.entry(v).or_default();
        l.resize(l.len().max(n), None);
        self.open_window(id, Win::Cart(v));
    }

    /// Clic droit sur le kikansha : on y verse le charbon, le bois que l'on tient, autant qu'il en entre ; s'il en a, il part a l'oppose du
    /// joueur.
    fn feed_engine(&mut self, id: u32, v: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) else { return };
        let me = Vec3::from(c.pos);
        let creative = c.mode == shared::rules::CREATIVE;
        let Some((watts, ..)) = machine(m.kind) else { return };
        let brule = |st: &Option<Stack>| {
            let (de, kg) = shared::portage::matiere(st.as_ref()?);
            Some((de, kg, au_kilo(&de)? * RENDEMENT / watts / DT))
        };
        let sel = c.sel;
        let main = if let Some(x) = brule(&c.inv[sel]) { Some((x, &mut c.inv[sel])) } else { brule(&c.offhand).map(|x| (x, &mut c.offhand)) };
        if let Some(((de, kg, ticks), slot)) = main {
            let pris = kg.min((FUEL_MAX - m.ride.fuel) as f64 / ticks);
            if pris > 0.01 {
                if !creative {
                    *slot = shared::portage::morceau(&de, kg - pris);
                    c.inv_dirty = true;
                }
                m.ride.fuel = (m.ride.fuel + (pris * ticks).round() as i32).min(FUEL_MAX);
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
        self.entasser(v, st).is_none()
    }

    /// Charge le vehicule `v` de ce qui y tient ; rend le reste.
    fn entasser(&mut self, v: u32, st: Stack) -> Option<Stack> {
        let Some(d) = self.mobs.iter().find(|m| m.id == v).and_then(|m| shared::rangement::du_vehicule(m.kind)) else { return Some(st) };
        let Some(l) = self.world.cargo.get_mut(&v) else { return Some(st) };
        let reste = shared::rangement::ajouter(&d, l, st);
        if reste.map_or(0, |r| r.n) < st.n {
            self.cont_dirty.insert(cargo_key(v));
        }
        reste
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
        let above = [pos.x.floor() as i32, (pos.y + 1.5).floor() as i32, pos.z.floor() as i32];
        match self.hopper_source(above) {
            Some(Some(st)) => {
                if self.entasser(v, Stack { n: 1, ..st }).is_none() {
                    self.hopper_take(above, st);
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
                let left = self.entasser(v, st);
                if left.map_or(0, |l| l.n) < st.n {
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

    /// G22 : un sanglier contre le chariot le pousse le long de la voie ; deux chariots se passent leur elan, un plein en garde plus ; et l'eau
    /// le freine.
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
        assert!(mob(&srv, w).vel.x > 3.5 && mob(&srv, v).vel.x < 2.5, "l'autre part : {}", mob(&srv, w).vel);
        // Un chariot plein de pierres, lui, l'envoie devant et ne ralentit guere.
        let plein = cart(&mut srv, mk::CHEST_CART, 3.6);
        srv.world.cargo.get_mut(&plein).unwrap()[..4].fill(Some(Stack::new(items::IRON_INGOT, 64)));
        let (la, ici) = (mob(&srv, plein).pos + Vec3::X * 0.9, 6.0);
        for (i, p, x) in [(plein, None, ici), (v, Some(la), 0.0)] {
            let m = srv.mobs.iter_mut().find(|m| m.id == i).unwrap();
            (m.vel, m.pos) = (Vec3::X * x, p.unwrap_or(m.pos));
        }
        srv.cart_push();
        assert!(mob(&srv, v).vel.x > 6.0 && mob(&srv, plein).vel.x > 3.5, "{} {}", mob(&srv, v).vel, mob(&srv, plein).vel);
        // Dans l'eau, il est vite arrete.
        srv.world.set([12, 301, 8], WATER, 0);
        let freine = |srv: &mut Server, x: f64| {
            let m = srv.mobs.iter_mut().find(|m| m.id == w).unwrap();
            (m.pos, m.vel) = (Vec3::new(x, 301.0, 8.5), Vec3::X * 4.0);
            srv.tick_mobs();
            mob(srv, w).vel.x
        };
        let (sec, mouille) = (freine(&mut srv, 10.5), freine(&mut srv, 12.2));
        assert!(sec > 3.9 && mouille < 3.2, "{sec} {mouille}");
    }

    /// Un homme lance un chariot vide en deux pas ; plein de fer, il lui faut bien plus longtemps, mais il roule ensuite plus loin.
    #[test]
    fn un_chariot_plein_est_long_a_lancer() {
        let mut srv = track();
        srv.spawning = false;
        let v = cart(&mut srv, mk::CHEST_CART, 3.5);
        let _rx = player(&mut srv, 1, [2.95, 301.0, 8.5]);
        let pousse = |srv: &mut Server| {
            let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
            (m.pos, m.vel) = (Vec3::new(3.5, 301.0, 8.5), Vec3::ZERO);
            srv.cart_push();
            mob(srv, v).vel.x
        };
        let vide = pousse(&mut srv);
        assert!((0.15..0.3).contains(&vide), "trois cent cinquante newtons sur quatre-vingts kilos : {vide}");
        srv.world.cargo.get_mut(&v).unwrap()[0] = Some(Stack::new(items::IRON_INGOT, 64));
        let plein = pousse(&mut srv);
        assert!(plein > 0.0 && plein < 0.6 * vide, "{plein} {vide}");
    }

    fn cart(srv: &mut Server, kind: shared::mobs::Espece, x: f64) -> u32 {
        srv.spawn_vehicle(kind, Vec3::new(x, 301.0, 8.5), std::f64::consts::FRAC_PI_2).expect("chariot")
    }

    fn mob(srv: &Server, v: u32) -> &crate::mobs::Mob {
        srv.mobs.iter().find(|m| m.id == v).expect("vehicule")
    }

    #[test]
    fn derived_carts_are_crafted_and_carry_their_block() {
        for item in [items::CHEST_CART, items::HOPPER_CART, items::TNT_CART, items::FURNACE_CART, items::CHEST_FUNE] {
            assert!(shared::modeles::de(item).is_some());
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
        let empty = roll_of(&srv.world, mob(&srv, v), crate::rails::TOP_SPEED).kg;
        srv.vehicle_use(1, v);
        assert_eq!(srv.clients[&1].window, Win::Cart(v));
        // On y range une pile depuis l'inventaire, d'un clic avec Maj.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::DIAMOND, 64));
        srv.click(1, SlotRef::Inv(0), false, true);
        assert_eq!(srv.world.cargo[&v][0], Some(Stack::new(items::DIAMOND, 64)));
        assert!(srv.cont_dirty.contains(&cargo_key(v)));
        // Charge, il pese ce qu'il porte.
        let loaded = roll_of(&srv.world, mob(&srv, v), crate::rails::TOP_SPEED).kg;
        let dedans = 64.0 * shared::pesee::kilos(&Stack::new(items::DIAMOND, 1));
        assert!((empty - shared::foule::vide(mk::CHEST_CART)).abs() < 1e-9 && (loaded - empty - dedans).abs() < 1e-6, "{empty} {loaded}");
        // Il ne prend personne.
        srv.close_window(1);
        srv.ride_toggle(1, v);
        assert_eq!(srv.clients[&1].riding, None);
        // Brise : son objet et son contenu.
        srv.hurt_vehicle(v, 5.0, false, false);
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != v));
        assert!(!srv.world.cargo.contains_key(&v));
        assert_eq!(srv.tombes(items::CHEST_CART), 1);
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
        srv.world.chests.get_mut(&[4, 302, 8]).unwrap()[3] = Some(Stack::new(items::APPLE, 3));
        for _ in 0..2 {
            srv.tick_wagons();
        }
        assert_eq!(srv.world.chests[&[4, 302, 8]][3], Some(Stack::new(items::APPLE, 1)));
        assert_eq!(srv.world.cargo[&v][1], Some(Stack::new(items::APPLE, 2)));
        // Un rail d'eveil alimente l'arrete ; eteint, il repart.
        srv.world.set([4, 301, 8], ACTIVATOR_RAIL, 8);
        srv.tick_mobs();
        assert!(mob(&srv, v).ride.off);
        srv.tick_wagons();
        assert_eq!(srv.world.chests[&[4, 302, 8]][3], Some(Stack::new(items::APPLE, 1)), "arrete, il n'avale plus");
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
        assert_eq!(srv.tombes(items::TNT_CART), 1, "a l'arret, il redevient un objet");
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
        let charbon = Stack::new(items::COAL, 1);
        let main = |srv: &mut Server, kg: f64| srv.clients.get_mut(&1).unwrap().inv[0] = shared::portage::morceau(&charbon, kg);
        main(&mut srv, 4.0);
        srv.vehicle_use(1, v);
        // Quatre kilos de charbon : plus d'une heure et demie de feu.
        let feu = mob(&srv, v).ride.fuel;
        assert!((1.2..2.5).contains(&(feu as f64 * DT / 3600.0)), "{feu}");
        assert_eq!(srv.clients[&1].inv[0], None);
        // Le coffre est vite plein : le reste lui revient en main.
        main(&mut srv, 40.0);
        srv.vehicle_use(1, v);
        assert_eq!(mob(&srv, v).ride.fuel, FUEL_MAX);
        let reste = srv.clients[&1].inv[0].map(|s| shared::portage::matiere(&s).1).unwrap();
        assert!((15.0..30.0).contains(&reste), "{reste}");
        let mut vite = 0.0f64;
        for _ in 0..20 {
            srv.tick_mobs();
            vite = vite.max(mob(&srv, v).vel.x);
        }
        // Ses roues de fer ne tiennent qu'a un quart de son poids : il lui faut presque deux secondes pour prendre son allure.
        assert!((1.8..2.5).contains(&vite), "{vite}");
        for _ in 0..30 {
            srv.tick_mobs();
        }
        let m = mob(&srv, v);
        assert!(m.pos.x > 9.0 && (m.vel.x - 4.0).abs() < 0.05, "il file vers l'est a quatre metres par seconde : {:?} {:?}", m.pos, m.vel);
        assert_eq!(m.ride.fuel, FUEL_MAX - 50);
        // A court de charbon, il roule sur son elan, et ralentit peu a peu.
        srv.mobs.iter_mut().find(|m| m.id == v).unwrap().ride.fuel = 1;
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!((3.0..3.95).contains(&mob(&srv, v).vel.x), "{:?}", mob(&srv, v).vel);
    }

    /// Une machine dont les roues ne font que coller au rail ne gravit pas une pente d'un pour un ; celle a cremaillere, si.
    #[test]
    fn il_faut_une_cremaillere_pour_monter() {
        let monte = |k: shared::mobs::Espece| {
            let mut srv = track();
            for x in 9..16 {
                for y in 301..=(x - 8 + 300) {
                    srv.world.set([x, y, 8], STONE, 0);
                }
                srv.world.set([x, x - 8 + 301, 8], RAIL, 0);
            }
            for x in 7..16 {
                srv.fix_rails_around([x, 301 + (x - 8).max(0), 8]);
            }
            let v = cart(&mut srv, k, 6.5);
            let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
            (m.ride.fuel, m.ride.push) = (10_000, Vec3::X);
            let mut haut = 0.0f64;
            for _ in 0..160 {
                srv.tick_mobs();
                haut = haut.max(mob(&srv, v).pos.y - 301.0);
            }
            haut
        };
        let (colle, mord) = (monte(mk::FURNACE_CART), monte(mk::EXPRESS_CIMES));
        assert!(colle > 0.1 && colle < 2.0 && mord > 5.0, "{colle} {mord}");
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
        assert!(m.pos.x > 16.0 && m.pos.x < 19.5 && m.vel.length() < 0.05, "il quitte la voie et s'arrete sur le sol : {:?}", m.pos);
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
        assert_eq!(srv.tombes(items::CHEST_FUNE), 1);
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
