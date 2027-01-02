//! La barque (fune) et les places des vehicules, comme AbstractBoat, AbstractMinecart et Entity de Minecraft 26.3.
//!
//! La barque flotte :
//! - a la surface, l'eau la porte : la poussee vaut ce qui est immerge sur sa hauteur, fois 0,0615, et tout se
//!   freine d'un quart ; elle s'y pose 0,37 bloc sous la ligne de flottaison. L'eau et l'air la freinent de
//!   10 % par tick, la terre de 40 % (la glace de 2 % : on y file a 40 blocs par seconde, le mochi de 20 %) ;
//! - sous l'eau, elle remonte lentement (0,01) en se freinant de 55 % ; sous une eau qui coule, a peine ;
//!   60 ticks sous l'eau, et elle rejette ses passagers ; le courant la pousse de 0,014 bloc par tick ;
//! - tombee dans l'eau, elle se pose aussitot a la surface ; une chute sur la terre ne fait pas de mal a ses
//!   passagers, sauf si elle etait deja posee au sol quand elle a touche (c'est rare).
//!
//! Le conducteur est son premier passager, s'il est un joueur : avancer ajoute 0,04 bloc par tick dans son axe
//! (8 blocs par seconde au plus sur l'eau, 2 sur la terre), reculer en retire 0,005 ; gauche et droite ajoutent
//! un degre par tick a sa rotation, qui se freine comme l'elan, et tourner sur place avance de 0,005.
//!
//! Places : une dans le chariot, deux dans la barque (le conducteur devant, a 0,2 bloc du centre, l'autre
//! derriere, a 0,6). Une creature qui touche une barque sans conducteur y monte, si elle est moins large qu'elle
//! (pas la tsuchigumo) ; un chariot lance a plus de 2 blocs par seconde ramasse de meme celle qu'il heurte.
//!
//! Un coup ajoute dix fois ses degats a l'usure du vehicule, qui baisse d'un point par tick : au-dela de 40, il
//! se brise et redevient un objet. En creatif, il disparait d'un coup, sans rien laisser.
//!
//! G41 : au sommet d'une colonne de bulles, sous l'air, la barque attend 60 ticks, puis la colonne montante la jette
//! en l'air (0,6 bloc par tick), le remous rejette ses passagers et l'entraine au fond (-0,7) ; noyee dans la
//! colonne, elle est portee comme tout corps (0,06 par tick jusqu'a 0,7, ou tiree de 0,03 jusqu'a -0,3).
use super::*;
use shared::blocks::*;
use shared::mobs as mk;
use shared::physics::d::{move_body, overlaps};

/// Ou en est la barque (AbstractBoat.Status).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) enum Status {
    #[default]
    InAir,
    InWater,
    UnderWater,
    UnderFlowing,
    OnLand,
}

/// Un passager.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Seat {
    Player(u32),
    Mob(u32),
}

/// Ce que porte un vehicule.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ride {
    /// Passagers, dans l'ordre ou ils sont montes : le premier conduit.
    pub seats: Vec<Seat>,
    /// Rotation en cours, en degres par tick (deltaRotation).
    pub spin: f64,
    pub status: Status,
    /// Usure : dix fois les degats recus, moins un point par tick.
    pub damage: f64,
    /// Ticks passes sous l'eau.
    under: u32,
    /// Le courant de la mer sous elle, en blocs par seconde : rien quand elle est vide, comme a l'amarre.
    pub mer: [f64; 2],
    /// Hauteur de chute, et dernier deplacement vertical (en blocs par tick).
    fall: f64,
    last_dy: f64,
    /// Une brouette, une charrette que quelqu'un tient.
    pub tenu: bool,
    /// Un chariot hors des rails : pose au sol, ou en train de tomber.
    pub(crate) loose: crate::rails::Loose,
    /// Kikansha : ticks de charbon qui restent, et sa poussee (horizontale ; sa longueur ne compte pas).
    pub fuel: i32,
    pub push: Vec3,
    /// Daihachi a poudre : ticks avant l'explosion, une fois la meche allumee.
    pub fuse: Option<i32>,
    /// Daihachi-entonnoir arrete par un rail d'eveil alimente.
    pub off: bool,
    /// Etat visible deja dit aux joueurs (voir `wagons::shown_state`).
    pub(crate) shown: i16,
    /// G41 : ticks avant que la colonne de bulles agisse (bubbleTime), son sens (vers le bas), et si la barque est
    /// au-dessus d'une colonne a ce tick.
    bubble: i32,
    /// La voie que suit un train (voir `horaires`).
    pub(crate) convoi: Option<crate::horaires::Convoi>,
    bubble_down: bool,
    pub(crate) above_awa: bool,
    /// Une luge (M9) : elle file sur la neige et la glace.
    pub(crate) luge: bool,
}
crate::coutures::suit!(Ride: push);

/// Demi-largeur et hauteur de la barque.
const HW: f64 = 0.6875;
const H: f64 = 0.5625;

/// Hauteur de l'eau dans une case (FluidState.getHeight), et si c'est une source : 1 sous une autre eau, sinon
/// sa quantite (8 pour une source ou une chute) sur 9.
fn water_at(world: &World, c: [i32; 3]) -> Option<(f64, bool)> {
    let (b, m) = world.get(c)?;
    // (Une mare de petrole la porte aussi ; une nappe sur l'eau, c'est l'eau qui la porte.)
    if b != WATER && (b != shared::liquide::BRUT || shared::liquide::creux(world, c[0], c[1], c[2]) > 0.0) {
        return None;
    }
    let full = world.get([c[0], c[1] + 1, c[2]]).is_some_and(|(a, _)| a == b);
    let h = shared::liquide::hauteur(b, m);
    // Un filet ne porte rien ; une eau mesuree porte autant qu'une autre, si elle est assez profonde.
    (h > 0.0).then_some((if full { 1.0 } else { h }, blocks::fluid_source(b, m) || shared::liquide::mesure(b, m)))
}

/// Les colonnes que couvre la barque.
fn columns(pos: Vec3) -> impl Iterator<Item = (i32, i32)> {
    let (x0, x1) = ((pos.x - HW).floor() as i32, (pos.x + HW).ceil() as i32);
    let (z0, z1) = ((pos.z - HW).floor() as i32, (pos.z + HW).ceil() as i32);
    (x0..x1).flat_map(move |x| (z0..z1).map(move |z| (x, z)))
}

/// Glissance d'un bloc (Block.getFriction) : 0,98 pour la glace, 0,8 pour le mochi (le bloc de slime), 0,6 sinon.
pub(crate) fn friction(b: B) -> f64 {
    shared::blocks::friction(b) as f64
}

/// La luge sur la neige ou la glace, au centre : elle file (voir `suisse::ski`).
fn glisse_de_luge(world: &World, pos: Vec3) -> Option<f64> {
    let (x, z) = (pos.x.floor() as i32, pos.z.floor() as i32);
    [pos.y - 0.01, pos.y + 0.05].into_iter().find_map(|y| world.get([x, y.floor() as i32, z]).and_then(|(b, _)| shared::suisse::ski::luge(b)))
}

/// Frottement du sol juste sous la barque (getGroundFriction) : la moyenne de ce qu'elle touche, 0 si rien.
fn ground_friction(world: &World, pos: Vec3) -> f64 {
    let y = (pos.y - 0.001).floor() as i32;
    let (mut sum, mut n) = (0.0, 0);
    for (x, z) in columns(pos) {
        let Some((b, m)) = world.get([x, y, z]) else { continue };
        if !blocks::solid(b, m) {
            continue;
        }
        let top = blocks::boxes(b, m, true, |_, _| AIR).iter().map(|bx| bx[4] as f64).fold(0.0, f64::max);
        if y as f64 + top >= pos.y - 0.002 {
            sum += friction(b);
            n += 1;
        }
    }
    if n == 0 {
        0.0
    } else {
        sum / n as f64
    }
}

/// Ou en est la barque (getStatus) : sous l'eau, dans l'eau (avec la hauteur de la surface), posee (avec le
/// frottement du sol), ou en l'air.
fn status(world: &World, pos: Vec3) -> (Status, f64, f64) {
    let top = pos.y + H + 0.001;
    let mut under = false;
    for (x, z) in columns(pos) {
        for y in (pos.y + H).floor() as i32..top.ceil() as i32 {
            if let Some((fh, src)) = water_at(world, [x, y, z]) {
                if top < y as f64 + fh {
                    if !src {
                        return (Status::UnderFlowing, 0.0, 0.0);
                    }
                    under = true;
                }
            }
        }
    }
    if under {
        return (Status::UnderWater, 0.0, 0.0);
    }
    let (mut level, mut wet) = (f64::MIN, false);
    for (x, z) in columns(pos) {
        for y in pos.y.floor() as i32..(pos.y + 0.001).ceil() as i32 {
            if let Some((fh, _)) = water_at(world, [x, y, z]) {
                let f = y as f64 + fh;
                level = level.max(f);
                wet |= pos.y < f;
            }
        }
    }
    if wet {
        return (Status::InWater, level, 0.0);
    }
    let fr = ground_friction(world, pos);
    if fr > 0.0 {
        (Status::OnLand, 0.0, fr)
    } else {
        (Status::InAir, 0.0, 0.0)
    }
}

/// La surface de l'eau au-dessus du haut de la barque (getWaterLevelAbove), en cherchant aussi loin qu'elle vient
/// de tomber.
fn water_above(world: &World, pos: Vec3, last_dy: f64) -> f64 {
    let (y0, y1) = ((pos.y + H).floor() as i32, (pos.y + H - last_dy).ceil() as i32);
    'up: for y in y0..y1 {
        let mut f: f64 = 0.0;
        for (x, z) in columns(pos) {
            if let Some((fh, _)) = water_at(world, [x, y, z]) {
                f = f.max(fh);
            }
            if f >= 1.0 {
                continue 'up;
            }
        }
        return y as f64 + f;
    }
    (y1 + 1) as f64
}

/// Le courant sous la barque : la moyenne des sens de l'eau qu'elle touche, ramenee a 0,014 bloc par tick.
fn current(world: &World, pos: Vec3) -> Vec3 {
    let (mut sum, mut n) = (Vec3::ZERO, 0);
    for (x, z) in columns(pos) {
        for y in pos.y.floor() as i32..(pos.y + H).ceil() as i32 {
            if water_at(world, [x, y, z]).is_some_and(|(fh, _)| y as f64 + fh > pos.y) {
                n += 1;
                sum += shared::physics::fluid_flow(world, x, y, z);
            }
        }
    }
    sum / n.max(1) as f64 * 0.014
}

/// Un tick de barque (floatBoat, controlBoat, puis le deplacement). `keys` : les touches du conducteur, s'il y en
/// a un. Renvoie la chute que les passagers encaissent (en points) et s'il faut les rejeter.
pub(crate) fn boat_step(world: &World, pos: &mut Vec3, vel: &mut Vec3, yaw: &mut f64, r: &mut Ride, keys: Option<u8>, elan: f64) -> (f64, bool) {
    let old = r.status;
    let (st, level, fr) = status(world, *pos);
    r.status = st;
    r.under = if matches!(st, Status::UnderWater | Status::UnderFlowing) { r.under + 1 } else { 0 };
    let eject = r.under >= 60;
    // En blocs par tick, comme les chiffres de Minecraft.
    let mut d = *vel * DT;
    if st != Status::InAir && st != Status::OnLand {
        d += current(world, *pos);
        // Freinee de neuf dixiemes a chaque tick, elle finit a la vitesse de la mer.
        d += Vec3::new(r.mer[0], 0.0, r.mer[1]) * (DT / 9.0);
    }
    if old == Status::InAir && st != Status::InAir && st != Status::OnLand {
        // Tombee dans l'eau : elle se pose a la surface.
        pos.y = water_above(world, *pos, r.last_dy) - H + 0.101;
        d.y = 0.0;
        r.last_dy = 0.0;
        r.status = Status::InWater;
    } else {
        let (mut gravity, mut buoy) = (-shared::physics::G * DT * DT, 0.0);
        let keep = match st {
            Status::InWater => {
                buoy = (level - pos.y) / H;
                0.9
            }
            Status::UnderFlowing => {
                gravity = -7.0e-4;
                0.9
            }
            Status::UnderWater => {
                buoy = 0.01;
                0.45
            }
            Status::InAir => 0.9,
            Status::OnLand if r.luge => glisse_de_luge(world, *pos).unwrap_or(fr),
            Status::OnLand => fr,
        };
        d = Vec3::new(d.x * keep, d.y + gravity, d.z * keep);
        r.spin *= keep;
        if buoy > 0.0 {
            d.y = (d.y + buoy * (shared::physics::G * DT * DT / 0.65)) * 0.75;
        }
    }
    // G41 : la colonne de bulles sous la barque (BubbleColumnBlock.entityInside, AbstractBoat.tickBubbleColumn).
    let (mut above, mut inside) = (None, None);
    for (x, z) in columns(*pos) {
        for y in pos.y.floor() as i32..(pos.y + H).ceil() as i32 {
            if let Some(up) = world.get([x, y, z]).and_then(|(b, m)| shared::awa::column(b, m)) {
                if world.get([x, y + 1, z]).is_some_and(|(b, _)| b == AIR) {
                    above = Some(!up);
                } else {
                    inside = Some(!up);
                }
            }
        }
    }
    match above {
        Some(down) => {
            r.bubble_down = down;
            if r.bubble == 0 {
                r.bubble = 60;
            }
        }
        None => r.bubble = 0,
    }
    r.above_awa = above.is_some();
    let mut sunk = false;
    if r.bubble > 0 {
        r.bubble -= 1;
        if r.bubble == 0 {
            if r.bubble_down {
                d.y -= 0.7;
                sunk = true;
            } else {
                d.y = 0.6;
            }
        }
    }
    if above.is_none() {
        match inside {
            Some(true) => d.y = (d.y - 0.03).max(-0.3),
            Some(false) => d.y = (d.y + 0.06).min(0.7),
            None => {}
        }
    }
    if let Some(k) = keys {
        use shared::proto::steer::*;
        let (up, down, left, right) = (k & FORWARD != 0, k & BACK != 0, k & LEFT != 0, k & RIGHT != 0);
        let mut f = 0.0;
        if left {
            r.spin -= 1.0;
        }
        if right {
            r.spin += 1.0;
        }
        if right != left && !up && !down {
            f += 0.005;
        }
        // Notre lacet tourne dans l'autre sens que celui de Minecraft.
        *yaw -= r.spin.to_radians();
        if up {
            f += elan;
        }
        if down {
            f -= 0.005;
        }
        d += Vec3::new(yaw.sin(), 0.0, yaw.cos()) * f;
    }
    *vel = d / DT;
    let y0 = pos.y;
    let res = move_body(world, pos, vel, HW, H, 0.0, DT);
    let dy = pos.y - y0;
    r.last_dy = vel.y * DT;
    // La chute (checkFallDamage) : comptee hors de l'eau, encaissee par les passagers si la barque etait deja
    // posee en touchant le sol.
    let mut hurt = 0.0;
    if res.on_ground {
        if r.fall > 3.0 && r.status == Status::OnLand {
            hurt = (r.fall - 3.0).ceil();
        }
        r.fall = 0.0;
    } else if dy < 0.0 && water_at(world, [pos.x.floor() as i32, pos.y.floor() as i32 - 1, pos.z.floor() as i32]).is_none() {
        r.fall -= dy;
    }
    (hurt, eject || sunk)
}

/// Reste-t-il une place (canAddPassenger) ? Pas dans une barque noyee.
pub(crate) fn room(m: &crate::mobs::Mob) -> bool {
    m.ride.seats.len() < mk::seats(m.kind) && !matches!(m.ride.status, Status::UnderWater | Status::UnderFlowing)
}

impl Server {
    /// Clic droit sur un vehicule : y monter s'il reste une place (on en descend par le meme geste ou avec Maj).
    pub(crate) fn ride_toggle(&mut self, id: u32, vehicle: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if c.riding == Some(vehicle) {
            self.set_ride(id, None);
            return self.sur_le_quai(id, vehicle);
        }
        let Some(m) = self.mobs.iter().find(|m| m.id == vehicle && m.hp > 0.0) else { return };
        if c.dead || c.sneaking || c.eye().distance(m.pos) > mk::portee(m.kind) || !room(m) {
            return;
        }
        if !self.embarquer(id, vehicle) {
            return;
        }
        self.set_ride(id, Some(vehicle));
    }

    /// Assied le joueur dans `vehicle`, ou l'en fait descendre (None), et le dit a tout le monde.
    pub(crate) fn set_ride(&mut self, id: u32, vehicle: Option<u32>) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let old = c.riding;
        if old == vehicle {
            return;
        }
        c.riding = vehicle;
        c.steer = 0;
        c.send(ServerMsg::Ride { id: vehicle });
        if let Some(o) = old {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == o) {
                m.ride.seats.retain(|s| *s != Seat::Player(id));
            }
            self.announce_seats(o);
        }
        match vehicle {
            Some(v) => {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) {
                    m.ride.seats.push(Seat::Player(id));
                }
                self.announce_seats(v);
                self.emaki_boarded(v);
            }
            None => self.broadcast(ServerMsg::Seat { id, vehicle: None, seat: 0, of: 0 }, None),
        }
    }

    /// L'emaki de ceux qui montent : un yogan-gani (ride_strider), une barque ou un yagi a pris place
    /// (ride_a_boat_with_a_goat).
    pub(crate) fn emaki_boarded(&mut self, v: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == v) else { return };
        let players: Vec<u32> = m.ride.seats.iter().filter_map(|s| if let Seat::Player(p) = s { Some(*p) } else { None }).collect();
        let goat = m.ride.seats.iter().any(|s| matches!(s, Seat::Mob(g) if self.mobs.iter().any(|x| x.id == *g && x.kind == mk::YAGI)));
        let feat = match m.kind {
            mk::YOGAN_GANI => Some(shared::emaki::ev::RIDE_STRIDER),
            mk::BOAT | mk::CHEST_BOAT if goat => Some(shared::emaki::ev::BOAT_GOAT),
            _ => None,
        };
        if let Some(f) = feat {
            for p in players {
                self.emaki_event(p, f);
            }
        }
    }

    /// Redit a tous la place de chaque joueur assis dans ce vehicule.
    pub(crate) fn announce_seats(&mut self, v: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == v) else { return };
        let of = m.ride.seats.len() as u8;
        let msgs: Vec<ServerMsg> = m
            .ride
            .seats
            .iter()
            .enumerate()
            .filter_map(|(k, s)| match s {
                Seat::Player(p) => Some(ServerMsg::Seat { id: *p, vehicle: Some(v), seat: k as u8, of }),
                Seat::Mob(_) => None,
            })
            .collect();
        for msg in msgs {
            self.broadcast(msg, None);
        }
    }

    /// Ce que le nouveau venu doit savoir des joueurs deja assis.
    pub(crate) fn seat_msgs(&self) -> Vec<ServerMsg> {
        self.mobs
            .iter()
            .flat_map(|m| {
                let of = m.ride.seats.len() as u8;
                m.ride.seats.iter().enumerate().filter_map(move |(k, s)| match s {
                    Seat::Player(p) => Some(ServerMsg::Seat { id: *p, vehicle: Some(m.id), seat: k as u8, of }),
                    Seat::Mob(_) => None,
                })
            })
            .collect()
    }

    /// Tous les passagers descendent (rail d'eveil, barque qui coule, vehicule brise).
    pub(crate) fn unseat_all(&mut self, v: u32) {
        let players: Vec<u32> = self.clients.iter().filter(|(_, c)| c.riding == Some(v)).map(|(id, _)| *id).collect();
        for p in players {
            self.set_ride(p, None);
        }
        for m in self.mobs.iter_mut() {
            if m.seat == Some(v) {
                m.seat = None;
            }
            if m.id == v {
                m.ride.seats.clear();
            }
        }
    }

    /// Un coup sur un vehicule : dix fois ses degats s'ajoutent a son usure ; au-dela de 40, ou d'un coup en creatif,
    /// il se brise (et redevient un objet, sauf en creatif ; son contenu tombe a terre). `fiery` : le feu, la lave ou
    /// une explosion, qui amorcent le daihachi a poudre au lieu de le briser ; il s'amorce aussi brise en roulant.
    pub(crate) fn hurt_vehicle(&mut self, v: u32, amount: f64, creative: bool, fiery: bool) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && mk::vehicle(m.kind) && !mk::a_horaire(m.kind) && m.hp > 0.0) else { return };
        m.ride.damage += amount * 10.0;
        let broken = creative || m.ride.damage > 40.0;
        let (kind, at, wood) = (m.kind, m.pos + Vec3::Y * 0.3, m.essence());
        // VehicleEntity.destroy : le daihachi a poudre que le feu touche, ou qui roule, s'amorce (meche de 0 a 38
        // ticks) au lieu de redevenir un objet.
        let rolling = (m.vel.x * m.vel.x + m.vel.z * m.vel.z) * DT * DT >= 0.01;
        if broken && !creative && kind == mk::TNT_CART && (fiery || rolling) {
            if m.ride.fuse.is_none() {
                m.ride.fuse = Some(self.rng.range(0, 20) + self.rng.range(0, 20));
            }
            self.broadcast(ServerMsg::MobHurt { id: v }, None);
            return;
        }
        if broken {
            m.hp = 0.0;
        }
        self.broadcast(ServerMsg::MobHurt { id: v }, None);
        if broken {
            self.unseat_all(v);
            if !creative && self.game.on(shared::gamerules::ENTITY_DROPS) {
                // Une barque redevient la fune de son essence.
                if let Some(item) = mk::boat_item(kind, wood).or_else(|| mk::vehicle_item(kind)) {
                    self.spawn_drop(at, Vec3::Y * 2.0, Stack::new(item, 1), 0.5);
                }
            }
        }
    }

    /// Fait naitre un vehicule (barque, chariot...), tourne vers `yaw`. Renvoie son numero.
    pub(crate) fn spawn_vehicle(&mut self, kind: shared::mobs::Espece, pos: Vec3, yaw: f64) -> Option<u32> {
        let id = self.next_drop;
        self.spawn_mob(kind, pos, 0.0, 1.0);
        let m = self.mobs.iter_mut().find(|m| m.id == id)?;
        m.yaw = yaw;
        self.broadcast(ServerMsg::MobPos { id, pos: pos.to_array(), yaw }, None);
        Some(id)
    }

    /// Donne a une barque le bois de son essence : garde dans `steed.temper` (voir `Mob::essence`), il se voit par son etat et decide de
    /// l'objet qu'elle redevient.
    pub(crate) fn set_boat_wood(&mut self, v: u32, essence: shared::woods::Essence) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && mk::is_boat(m.kind)) else { return };
        m.steed.temper = shared::mobs::flotte(essence) as i32;
        // La barque ne passe pas par l'etat que les creatures annoncent chaque tick : on le dit ici.
        let state = m.steed.temper as i16;
        m.pet.shown = state;
        self.broadcast(ServerMsg::MobState { id: v, state, metier: 0 }, None);
    }

    /// Aide au developpement (EPICUBE_DEMO=barques) : un bassin, la fune de chaque essence au premier rang, sa fune
    /// a malle au second ; le joueur les regarde de la rive, du haut d'un pilier.
    pub(crate) fn demo_boats(&mut self) {
        use shared::blocks::{AIR, GRASS, STONE, WATER};
        use shared::woods;
        let o = [self.spawn[0].floor() as i32 - 9, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -8..=18 {
            for x in -6..=24 {
                let p = [o[0] + x, o[1] - 2, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, STONE, 0);
                self.world.set([p[0], o[1] - 1, p[2]], if z >= 0 { WATER } else { GRASS }, 0);
                for dy in 0..10 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for e in 0..woods::ALL {
            let x = o[0] as f64 + 1.0 + e as f64 * 1.8;
            for (dz, kind) in [(5.0, mk::BOAT), (9.0, mk::CHEST_BOAT)] {
                if let Some(v) = self.spawn_vehicle(kind, Vec3::new(x, o[1] as f64, o[2] as f64 + dz), 0.0) {
                    self.set_boat_wood(v, e);
                }
            }
        }
        for dy in 0..4 {
            self.world.set([o[0] + 9, o[1] + dy, o[2] - 4], woods::planks(woods::HINOKI), 0);
        }
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 9.5, o[1] as f64 + 4.0, o[2] as f64 - 3.5];
    }

    /// Fait naitre une barque, tournee vers `yaw`. Renvoie son numero.
    #[cfg(test)]
    pub(crate) fn spawn_boat(&mut self, pos: Vec3, yaw: f64) -> Option<u32> {
        self.spawn_vehicle(mk::BOAT, pos, yaw)
    }

    /// Clic droit avec une fune (BoatItem) : elle se pose la ou l'on vise, sur l'eau ou sur un bloc, tournee comme
    /// le joueur, s'il y a la place. Vrai si elle est posee.
    pub(crate) fn place_boat(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (eye, yaw) = (c.eye(), c.yaw);
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let Some(at) = aim_water_or_block(&self.world, eye, dir, 5.0) else { return false };
        // On ne la pose pas sur soi ni sur un autre vehicule ou une creature qu'on a dans l'oeil.
        let (hw, h) = c.held().and_then(mk::vehicle_of_item).filter(|k| !mk::is_boat(*k)).map_or((HW, H), mk::size);
        if overlaps(&self.world, at, hw - 0.1, h - 0.1) {
            return false;
        }
        let creative = c.mode == shared::rules::CREATIVE;
        let kind = c.held().and_then(mk::vehicle_of_item).filter(|k| mk::is_boat(*k) || matches!(*k, mk::CHARIOT | mk::MONTGOLFIERE) || mk::a_bras(*k)).unwrap_or(mk::BOAT);
        let wood = c.held().and_then(items::fune_of).map_or(shared::woods::HINOKI, |f| f.0);
        if let Some(v) = self.spawn_vehicle(kind, at, yaw) {
            self.set_boat_wood(v, wood);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
            }
            c.inv_dirty = true;
        }
        true
    }

    /// Chaque tick, apres les creatures : qui est encore assis, qui monte, et les creatures assises suivent leur
    /// vehicule.
    pub(crate) fn tick_seats(&mut self) {
        // Les passagers partis (morts, deconnectes, descendus, teleportes) perdent leur place.
        // La poule d'un jockey porte son petit oni.
        let vehicles: Vec<usize> = (0..self.mobs.len()).filter(|&i| mk::rideable(self.mobs[i].kind) || self.mobs[i].jockey).collect();
        let mut changed = Vec::new();
        for &i in &vehicles {
            let v = self.mobs[i].id;
            let seats = std::mem::take(&mut self.mobs[i].ride.seats);
            let before = seats.len();
            let kept: Vec<Seat> = seats
                .into_iter()
                .filter(|s| match *s {
                    Seat::Player(p) => self.clients.get(&p).is_some_and(|c| c.riding == Some(v) && !c.dead && c.dim == self.dim),
                    Seat::Mob(x) => self.mobs.iter().any(|o| o.id == x && o.seat == Some(v) && o.hp > 0.0),
                })
                .collect();
            if kept.len() != before {
                changed.push(v);
            }
            // G23 : le marcassin (ou le petit) que plus personne ne chevauche redevient une bete comme les autres.
            if kept.is_empty() && (self.mobs[i].kind == mk::YAMA_INOSHISHI || mk::piglin_kind(self.mobs[i].kind)) {
                self.mobs[i].jockey = false;
            }
            self.mobs[i].ride.seats = kept;
        }
        // Un joueur mort, ou dont le vehicule a disparu, descend.
        let stray: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.riding.is_some_and(|v| c.dead || !(self.mobs.iter().any(|m| m.id == v && m.hp > 0.0) || self.engin(v).is_some())))
            .map(|(id, _)| *id)
            .collect();
        for p in stray {
            self.set_ride(p, None);
        }
        let seated: HashSet<u32> = vehicles.iter().flat_map(|&i| self.mobs[i].ride.seats.iter().filter_map(|s| if let Seat::Mob(x) = s { Some(*x) } else { None }).collect::<Vec<_>>()).collect();
        for m in self.mobs.iter_mut() {
            if m.seat.is_some() && !seated.contains(&m.id) {
                m.seat = None;
            }
        }
        for v in changed {
            self.announce_seats(v);
        }
        // Les creatures qui montent : dans une barque sans conducteur, dans un chariot lance qui les heurte.
        let mut boarded_in = Vec::new();
        for &i in &vehicles {
            let (v, kind, pos, vel) = (self.mobs[i].id, self.mobs[i].kind, self.mobs[i].pos, self.mobs[i].vel);
            // Une monture ne prend que son cavalier.
            if !mk::vehicle(kind) {
                continue;
            }
            let seats = &self.mobs[i].ride.seats;
            let room = if room(&self.mobs[i]) { mk::seats(kind) - seats.len() } else { 0 };
            let driven = matches!(seats.first(), Some(Seat::Player(_)));
            let can = match kind {
                k if mk::is_boat(k) => !driven,
                k if mk::d_amerique(k) => false,
                _ => Vec3::new(vel.x, 0.0, vel.z).length() * DT > 0.1,
            };
            if room == 0 || !can || self.mobs[i].hp <= 0.0 {
                continue;
            }
            let (vhw, vh) = mk::size(kind);
            let takers: Vec<usize> = (0..self.mobs.len())
                .filter(|&j| {
                    let o = &self.mobs[j];
                    if o.id == v || mk::vehicle(o.kind) || o.seat.is_some() || !o.ride.seats.is_empty() || o.hp <= 0.0 || o.kind == mk::WYRM {
                        return false;
                    }
                    let (ohw, oh) = o.dims();
                    if mk::is_boat(kind) && ohw >= vhw {
                        return false;
                    }
                    (o.pos.x - pos.x).abs() < ohw + vhw + 0.2 && (o.pos.z - pos.z).abs() < ohw + vhw + 0.2 && o.pos.y < pos.y + vh - 0.01 && o.pos.y + oh > pos.y + 0.01
                })
                .take(room)
                .collect();
            let boarded = !takers.is_empty();
            for j in takers {
                let x = self.mobs[j].id;
                self.mobs[j].seat = Some(v);
                self.mobs[i].ride.seats.push(Seat::Mob(x));
            }
            if boarded {
                boarded_in.push(v);
            }
        }
        // Les joueurs deja assis changent de place quand une creature monte.
        for v in boarded_in {
            self.announce_seats(v);
            self.emaki_boarded(v);
        }
        // Les creatures assises suivent leur vehicule.
        for &i in &vehicles {
            let (kind, pos, yaw) = (self.mobs[i].kind, self.mobs[i].pos, self.mobs[i].yaw);
            // G23 : le petit inoshishi-bito perche sur le dos du marcassin ou sur la tete d'un autre petit.
            let perch = (kind == mk::YAMA_INOSHISHI || mk::piglin_kind(kind)).then(|| self.mobs[i].dims().1 * if kind == mk::YAMA_INOSHISHI { 0.85 } else { 0.95 });
            let seats = self.mobs[i].ride.seats.clone();
            let n = seats.len();
            for (k, s) in seats.iter().enumerate() {
                if let Seat::Mob(x) = s {
                    if let Some(o) = self.mobs.iter_mut().find(|o| o.id == *x) {
                        o.pos = pos + perch.map_or(Vec3::from(mk::seat_offset(kind, yaw, k, n, false, !mk::hostile(o.kind))), |y| Vec3::Y * y);
                        o.vel = Vec3::ZERO;
                    }
                }
            }
        }
    }
}

/// Le premier point vise, a moins de `max` blocs, sur de l'eau (de toute hauteur) ou sur un bloc solide (sa boite
/// de collision, sans y entrer), comme ClipContext.Fluid.ANY.
fn aim_water_or_block(world: &World, eye: Vec3, dir: Vec3, max: f64) -> Option<Vec3> {
    let steps = (max / 0.02) as i32;
    for k in 0..=steps {
        let p = eye + dir * (k as f64 * 0.02);
        let c = [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32];
        if water_at(world, c).is_some_and(|(fh, _)| p.y <= c[1] as f64 + fh) {
            return Some(p);
        }
        let Some((b, m)) = world.get(c) else { return None };
        if blocks::solid(b, m) {
            let inside = blocks::boxes(b, m, true, |_, _| AIR).iter().any(|bx| {
                let q = [p.x - c[0] as f64, p.y - c[1] as f64, p.z - c[2] as f64];
                (0..3).all(|a| q[a] >= bx[a] as f64 && q[a] <= bx[a + 3] as f64)
            });
            if inside {
                // Le point d'avant, juste hors du bloc : dedans, la barque chevaucherait le sol et ne se poserait pas.
                return Some(eye + dir * ((k - 1).max(0) as f64 * 0.02));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un bassin d'eau calme de 3 blocs de fond (surface a y = 301), bordes de pierre ; le sol de `floor` sur
    /// une bande a z = 30.
    fn pond(floor: B) -> Server {
        let mut srv = Server::new(7, None);
        for dz in -3..=4 {
            for dx in -3..=4 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -40..=60 {
            for x in -40..=60 {
                srv.world.set([x, 297, z], STONE, 0);
                for y in 298..=300 {
                    srv.world.set([x, y, z], if z < 20 { WATER } else { floor }, 0);
                }
                for y in 301..=310 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv
    }

    fn rider(srv: &mut Server, id: u32, at: Vec3) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, at.to_array());
        c.ready = true;
        srv.clients.insert(id, c);
        rx
    }

    fn boat(srv: &Server, id: u32) -> &crate::mobs::Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("barque")
    }

    fn run(srv: &mut Server, ticks: usize) {
        for _ in 0..ticks {
            srv.tick_mobs();
            srv.tick_seats();
        }
    }

    #[test]
    fn boat_settles_on_still_water() {
        let mut srv = pond(STONE);
        let b = srv.spawn_boat(Vec3::new(0.5, 303.0, 0.5), 0.0).unwrap();
        run(&mut srv, 120);
        let m = boat(&srv, b);
        assert_eq!(m.ride.status, Status::InWater);
        // La surface est a 301 - 1/9 ; la barque s'y pose 0,366 plus bas (0,65 x sa hauteur).
        let surface = 300.0 + 8.0 / 9.0;
        assert!((m.pos.y - (surface - 0.65 * H)).abs() < 0.03, "posee a {}", m.pos.y);
        assert!(m.vel.length() < 0.05, "immobile : {:?}", m.vel);
    }

    #[test]
    fn driver_paddles_turns_and_boat_slides_on_ice() {
        let mut srv = pond(STONE);
        let b = srv.spawn_boat(Vec3::new(0.5, 300.6, -30.0), 0.0).unwrap();
        let _rx = rider(&mut srv, 1, Vec3::new(0.5, 301.0, -30.0));
        srv.ride_toggle(1, b);
        assert_eq!(srv.clients[&1].riding, Some(b));
        assert_eq!(boat(&srv, b).ride.seats, vec![Seat::Player(1)]);
        // Tout droit : 0,04 par tick, freine de 10 % : 0,4 bloc par tick, 8 blocs par seconde.
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        run(&mut srv, 30);
        let v = boat(&srv, b).vel;
        assert!(v.z > 7.0 && v.z < 8.05 && v.x.abs() < 0.1, "8 blocs par seconde vers l'avant : {v:?}");
        // A gauche : le lacet grandit (notre sens), de moins d'un degre par tick... qui s'accumule.
        let yaw = boat(&srv, b).yaw;
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::LEFT;
        run(&mut srv, 10);
        let turned = boat(&srv, b).yaw - yaw;
        assert!(turned > 0.3 && turned < 1.0, "tourne a gauche : {turned}");
        // Sur la glace, la meme barque file a plus de 20 blocs par seconde en 50 ticks ; sur la pierre, a 2.
        let mut ice = pond(ICE);
        let b = ice.spawn_boat(Vec3::new(0.5, 301.0, 22.5), std::f64::consts::FRAC_PI_2).unwrap();
        let _rx = rider(&mut ice, 1, Vec3::new(0.5, 301.0, 22.5));
        ice.ride_toggle(1, b);
        ice.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        run(&mut ice, 50);
        assert_eq!(boat(&ice, b).ride.status, Status::OnLand);
        assert!(boat(&ice, b).vel.x > 20.0, "sur la glace : {:?}", boat(&ice, b).vel);
        let mut land = pond(STONE);
        let b = land.spawn_boat(Vec3::new(0.5, 301.0, 22.5), std::f64::consts::FRAC_PI_2).unwrap();
        let _rx = rider(&mut land, 1, Vec3::new(0.5, 301.0, 22.5));
        land.ride_toggle(1, b);
        land.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        run(&mut land, 50);
        let v = boat(&land, b).vel.x;
        assert!(v > 1.8 && v < 2.05, "sur la pierre : {v}");
    }

    #[test]
    fn seats_mobs_and_sinking() {
        let mut srv = pond(STONE);
        let b = srv.spawn_boat(Vec3::new(0.5, 300.6, 0.5), 0.0).unwrap();
        run(&mut srv, 20);
        // Un tanuki qui la touche y monte ; la tsuchigumo, trop large, non.
        srv.spawn_mob(mk::SHEEP, Vec3::new(1.6, 300.6, 0.5), 0.0, 8.0);
        srv.spawn_mob(mk::SPIDER, Vec3::new(-0.8, 300.6, 0.5), 0.0, 16.0);
        let (sheep, spider) = (srv.mobs[srv.mobs.len() - 2].id, srv.mobs[srv.mobs.len() - 1].id);
        srv.tick_seats();
        assert_eq!(boat(&srv, b).ride.seats, vec![Seat::Mob(sheep)]);
        assert!(srv.mobs.iter().find(|m| m.id == spider).unwrap().seat.is_none());
        // Il suit la barque ; un joueur prend la seconde place, derriere, et ne conduit pas.
        let _rx = rider(&mut srv, 1, Vec3::new(0.5, 301.0, 0.5));
        srv.ride_toggle(1, b);
        assert_eq!(boat(&srv, b).ride.seats, vec![Seat::Mob(sheep), Seat::Player(1)]);
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        run(&mut srv, 20);
        assert!(boat(&srv, b).vel.length() < 0.5, "le tanuki devant : personne ne conduit");
        let s = srv.mobs.iter().find(|m| m.id == sheep).unwrap();
        assert!(s.pos.distance(boat(&srv, b).pos) < 0.6);
        // Pleine : un deuxieme joueur ne monte pas.
        let _rx2 = rider(&mut srv, 2, Vec3::new(0.5, 301.0, 0.5));
        srv.ride_toggle(2, b);
        assert_eq!(srv.clients[&2].riding, None);
        // Le meme geste fait descendre.
        srv.ride_toggle(1, b);
        assert_eq!(srv.clients[&1].riding, None);
        assert_eq!(boat(&srv, b).ride.seats, vec![Seat::Mob(sheep)]);
        // Noyee sous l'eau : 60 ticks, et elle rejette ses passagers.
        for x in -2..=2 {
            for z in -2..=2 {
                srv.world.set([x, 301, z], WATER, 0);
                srv.world.set([x, 302, z], WATER, 0);
            }
        }
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == b) {
            m.pos.y = 298.0;
        }
        run(&mut srv, 70);
        assert!(srv.mobs.iter().find(|m| m.id == sheep).unwrap().seat.is_none(), "rejete");
        assert!(boat(&srv, b).ride.seats.is_empty());
    }

    /// G41 : au-dessus d'une colonne montante, la barque est jetee en l'air au bout de 60 ticks ; au-dessus d'un
    /// remous, elle rejette son passager et coule.
    #[test]
    fn bubble_columns_toss_and_swallow_boats() {
        for up in [true, false] {
            let mut srv = pond(STONE);
            for z in -1..=1 {
                for x in -1..=1 {
                    for y in 298..=300 {
                        srv.world.set([x, y, z], WATER, if up { shared::awa::UP } else { shared::awa::DOWN });
                    }
                }
            }
            let v = srv.spawn_boat(Vec3::new(0.5, 300.6, 0.5), 0.0).unwrap();
            let _rx = rider(&mut srv, 1, Vec3::new(0.5, 301.0, 0.5));
            srv.ride_toggle(1, v);
            assert!(srv.clients[&1].riding == Some(v));
            run(&mut srv, 30);
            assert!(boat(&srv, v).ride.above_awa, "au sommet de la colonne");
            let y0 = boat(&srv, v).pos.y;
            let mut peak = y0;
            for _ in 0..40 {
                run(&mut srv, 1);
                peak = if up { peak.max(boat(&srv, v).pos.y) } else { peak.min(boat(&srv, v).pos.y) };
            }
            if up {
                assert!(peak > y0 + 1.0, "jetee en l'air : {y0} -> {peak}");
                assert!(srv.clients[&1].riding == Some(v));
            } else {
                assert!(peak < y0 - 0.3, "entrainee au fond : {y0} -> {peak}");
                assert!(srv.clients[&1].riding.is_none(), "le passager est rejete");
            }
        }
    }

    #[test]
    fn blows_wear_the_boat_until_it_breaks() {
        let mut srv = pond(STONE);
        let b = srv.spawn_boat(Vec3::new(0.5, 300.6, 0.5), 0.0).unwrap();
        // Quatre coups de poing d'un coup : 40, pas plus de 40.
        for _ in 0..4 {
            srv.hurt_vehicle(b, 1.0, false, false);
        }
        assert!(boat(&srv, b).hp > 0.0);
        // Elle se remet d'un point par tick ; il faut depasser 40 pour la briser.
        run(&mut srv, 5);
        assert!((boat(&srv, b).ride.damage - 35.0).abs() < 1e-9);
        srv.hurt_vehicle(b, 0.5, false, false);
        assert!(boat(&srv, b).hp > 0.0);
        srv.hurt_vehicle(b, 0.1, false, false);
        assert!(boat(&srv, b).hp <= 0.0, "brisee");
        assert_eq!(srv.tombes(items::FUNE), 1);
        // En creatif, d'un coup, sans rien laisser.
        let b = srv.spawn_boat(Vec3::new(4.5, 300.6, 0.5), 0.0).unwrap();
        srv.hurt_vehicle(b, 0.2, true, false);
        assert!(boat(&srv, b).hp <= 0.0);
        assert_eq!(srv.tombes(items::FUNE), 1);
    }

    #[test]
    fn boat_item_lands_on_water_where_one_looks() {
        let mut srv = pond(STONE);
        let _rx = rider(&mut srv, 1, Vec3::new(0.5, 302.0, 22.5));
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.yaw = std::f64::consts::PI;
            c.pitch = -0.6;
            c.inv[0] = Some(Stack::new(items::FUNE, 1));
        }
        assert!(srv.place_boat(1));
        let m = srv.mobs.iter().find(|m| m.kind == mk::BOAT).expect("posee");
        assert!(m.pos.z < 20.0 && (m.pos.y - (300.0 + 8.0 / 9.0)).abs() < 0.05, "sur l'eau : {:?}", m.pos);
        assert!((m.yaw - std::f64::consts::PI).abs() < 1e-9, "tournee comme le joueur");
        assert!(srv.clients[&1].inv[0].is_none());
        // Regarder le ciel : rien.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::FUNE, 1));
        srv.clients.get_mut(&1).unwrap().pitch = 1.2;
        assert!(!srv.place_boat(1));
    }

    #[test]
    fn each_wood_has_its_boat() {
        use shared::woods;
        let mut srv = pond(STONE);
        let rx = rider(&mut srv, 1, Vec3::new(0.5, 302.0, 22.5));
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.yaw = std::f64::consts::PI;
            c.pitch = -0.6;
            c.inv[0] = Some(Stack::new(items::fune(woods::SUGI), 1));
        }
        assert!(srv.place_boat(1));
        let b = srv.mobs.iter().find(|m| m.kind == mk::BOAT).expect("posee").id;
        assert_eq!(boat(&srv, b).essence(), woods::SUGI);
        let sugi = woods::SUGI as i16;
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if id == b && state == sugi)), "son bois se voit");
        assert!(srv.mob_msgs().iter().any(|m| matches!(m, ServerMsg::MobState { id, state, .. } if *id == b && *state == sugi)), "un nouveau venu aussi");
        // Brisee, elle rend la fune de son bois, pas celle de hinoki.
        srv.hurt_vehicle(b, 5.0, false, false);
        assert!(boat(&srv, b).hp <= 0.0);
        assert_eq!((srv.tombes(items::fune(woods::SUGI)), srv.tombes(items::FUNE)), (1, 0));
        run(&mut srv, 2);
        // La fune a malle d'une autre essence : une barque a malle de ce bois.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::chest_fune(woods::SAKURA), 1));
        assert!(srv.place_boat(1));
        let c = srv.mobs.iter().find(|m| m.kind == mk::CHEST_BOAT).expect("a malle").id;
        assert_eq!(boat(&srv, c).essence(), woods::SAKURA);
        // Enregistree puis relue, elle garde son bois.
        let saved = srv.mob_saves().into_iter().find(|s| s.kind == mk::CHEST_BOAT).expect("enregistree");
        assert_eq!(saved.temper, woods::SAKURA as i32);
        srv.mobs.retain(|m| m.id != c);
        srv.restore_mob(saved);
        let back = srv.mobs.iter().find(|m| m.kind == mk::CHEST_BOAT).expect("relue").id;
        assert_eq!(boat(&srv, back).essence(), woods::SAKURA);
        srv.hurt_vehicle(back, 5.0, false, false);
        assert_eq!(srv.tombes(items::chest_fune(woods::SAKURA)), 1);
        // La fune de hinoki reste celle d'avant, sans etat a annoncer.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::FUNE, 1));
        assert!(srv.place_boat(1));
        let h = srv.mobs.iter().filter(|m| m.kind == mk::BOAT && m.hp > 0.0).last().expect("de hinoki").id;
        assert_eq!(boat(&srv, h).essence(), woods::HINOKI);
        assert!(!srv.mob_msgs().iter().any(|m| matches!(m, ServerMsg::MobState { id, .. } if *id == h)));
        // Le lanceur lance la barque du bois qu'on lui donne.
        let p = [10, 301, 20];
        srv.world.set(p, DISPENSER, 5);
        srv.world.chests.insert(p, vec![None; 9]);
        srv.world.chests.get_mut(&p).unwrap()[4] = Some(Stack::new(items::chest_fune(woods::KAEDE), 1));
        srv.dispense(p, 5);
        assert!(srv.mobs.iter().any(|m| m.kind == mk::CHEST_BOAT && m.essence() == woods::KAEDE && m.hp > 0.0), "lancee");
    }

    #[test]
    fn dispenser_launches_a_boat_onto_water() {
        let mut srv = pond(STONE);
        // Un lanceur sur la rive, tourne vers l'eau (-Z) : la case devant est vide, l'eau est dessous.
        let p = [0, 301, 20];
        srv.world.set(p, DISPENSER, 5);
        srv.world.chests.insert(p, vec![None; 9]);
        srv.world.chests.get_mut(&p).unwrap()[4] = Some(Stack::new(items::FUNE, 1));
        srv.dispense(p, 5);
        let m = srv.mobs.iter().find(|m| m.kind == mk::BOAT).expect("une barque");
        assert!((m.pos.z - 19.25).abs() < 1e-9 && (m.pos.y - 301.5).abs() < 1e-9, "{:?}", m.pos);
        let b = m.id;
        run(&mut srv, 60);
        assert_eq!(boat(&srv, b).ride.status, Status::InWater);
        // Sans eau devant ni dessous, elle tombe comme un objet.
        srv.world.chests.get_mut(&p).unwrap()[4] = Some(Stack::new(items::FUNE, 1));
        srv.world.set([0, 301, 19], STONE, 0);
        srv.dispense(p, 5);
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::BOAT).count(), 1);
        assert_eq!(srv.tombes(items::FUNE), 1);
    }
}
