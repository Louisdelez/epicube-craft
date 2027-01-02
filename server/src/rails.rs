//! Rails et chariot daihachi.
//!
//! Le chariot suit la ligne des rails : il avance droit jusqu'au centre de chaque case, ou le rail
//! decide de sa sortie (tout droit, ou l'autre bras d'un virage). Un rail electrique alimente le lance,
//! eteint il le freine ; un passager peut aussi le pousser doucement dans la direction ou il regarde.
use super::*;
use shared::blocks::*;
use shared::signal::{self as sg, add, DIRS4};

/// Vitesse maximale d'origine sur rail electrique, en blocs par seconde (la regle `vitesse_max_chariot` la regle en
/// jeu).
#[cfg(test)]
pub(crate) const TOP_SPEED: f64 = 8.0;

/// Demi-largeur et hauteur d'un chariot (0,98 x 0,7 bloc).
const CART_HW: f64 = 0.49;
const CART_H: f64 = 0.7;

/// Comment roule un chariot : ce qu'il pese avec sa charge et ses gens (kg), sa vitesse de pointe (m/s : son frein ne laisse pas aller plus
/// vite), et ce que donne sa machine (W), s'il en a une qui chauffe : ses roues ne tirent pas plus que `tient` (N).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Roll {
    pub kg: f64,
    pub top: f64,
    pub watts: f64,
    pub tient: f64,
    /// Les roues dans l'eau : elle le freine, et le porte un peu.
    pub wet: bool,
}

#[cfg(test)]
impl Roll {
    /// Un chariot avec un passager.
    pub(crate) const RIDDEN: Roll = Roll { kg: 135.0, top: TOP_SPEED, watts: 0.0, tient: 0.0, wet: false };
}

impl Roll {
    /// Sa vitesse un tick plus tard, quand rien ne le pousse : ses roues frottent un centieme de son poids, et l'air (ou l'eau) fait le reste.
    fn ralentit(&self, v: f64) -> f64 {
        use shared::roule as ro;
        ro::ralentit(v, self.kg, ROUE, if self.wet { ro::EAU } else { ro::AIR }, DT)
    }
    /// Ce qui lui reste de poids : fait de bois et de fer, l'eau en porte la moitie.
    fn pese(&self) -> f64 {
        if self.wet { 0.5 } else { 1.0 }
    }
}

/// La part de son poids que frottent ses petites roues sur un rail.
const ROUE: f64 = 0.01;
/// Celle que frotte un chariot hors des rails, couche dans la terre.
const DERAILLE: f64 = 0.7;
/// L'adherence d'une roue de fer sur un rail (part de son poids).
pub(crate) const ADHERE: f64 = 0.25;
/// Ce que serre le sabot d'un rail sans courant (m/s2).
const SABOT: f64 = 8.0;

/// Un chariot hors des rails : pose au sol, et la hauteur de sa chute en cours.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Loose {
    pub grounded: bool,
    pub fall: f64,
}

/// Ce qui est arrive pendant le pas.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Moved {
    /// Le chariot a heurte un bloc de face, lance a cette vitesse (blocs par seconde).
    pub crash: f64,
    /// Il roule hors des rails.
    pub off: bool,
    /// Il vient de se poser (au sol ou sur un rail) apres une chute de tant de blocs.
    pub landed: f64,
    /// Une machine que la pente fait reculer.
    pub patine: bool,
}

/// Vitesse qu'un passager atteint en poussant du pied, et la force de sa jambe (N).
const PUSH_SPEED: f64 = 3.0;
const JAMBE: f64 = 150.0;

fn v3(d: [i32; 3]) -> Vec3 {
    Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64)
}

/// Direction cardinale la plus proche d'un vecteur horizontal.
fn cardinal(v: Vec3) -> Vec3 {
    if v.x.abs() >= v.z.abs() {
        Vec3::new(v.x.signum(), 0.0, 0.0)
    } else {
        Vec3::new(0.0, 0.0, v.z.signum())
    }
}

/// Pente d'un rail, a quarante-cinq degres : ce que la pesanteur y tire a plat (m/s2).
const SLOPE_PULL: f64 = shared::physics::G * 0.5;

/// La case du rail que suit un chariot : celle de ses roues, ou celle d'en dessous s'il est sur le haut d'une
/// pente.
fn rail_cell(world: &World, pos: Vec3) -> Option<([i32; 3], B, u8)> {
    let c = [pos.x.floor() as i32, (pos.y + 0.1).floor() as i32, pos.z.floor() as i32];
    if let Some((b, m)) = world.get(c).filter(|(b, _)| sg::is_rail(*b)) {
        return Some((c, b, m));
    }
    let below = [c[0], c[1] - 1, c[2]];
    world.get(below).filter(|(b, m)| sg::is_rail(*b) && sg::rail_rise(*m).is_some()).map(|(b, m)| (below, b, m))
}

/// Hors des rails : il tombe, et le sol ou ses roues s'enfoncent l'arrete en quelques metres.
fn off_rail(world: &World, pos: &mut Vec3, vel: &mut Vec3, yaw: &mut f64, roll: Roll, loose: &mut Loose) -> Moved {
    let mut moved = Moved { off: true, ..Default::default() };
    let top = roll.top * DT;
    let mut v = *vel * DT;
    let devant = if roll.wet { shared::roule::EAU } else { shared::roule::AIR };
    v.y -= shared::physics::G * roll.pese() * DT * DT;
    v.y /= 1.0 + devant * v.y.abs() / roll.kg;
    v.x = v.x.clamp(-top, top);
    v.z = v.z.clamp(-top, top);
    let plat = Vec3::new(v.x, 0.0, v.z).length() / DT;
    let flat = shared::roule::ralentit(plat, roll.kg, if loose.grounded { DERAILLE } else { 0.0 }, devant, DT);
    if plat > 1e-9 {
        v.x *= flat / plat;
        v.z *= flat / plat;
    }
    let y0 = pos.y;
    let mut vs = v / DT;
    let res = shared::physics::d::move_body(world, pos, &mut vs, CART_HW, CART_H, 0.0, DT);
    let v = vs * DT;
    if res.hit_wall {
        moved.crash = flat;
    }
    if pos.y < y0 {
        loose.fall += y0 - pos.y;
    }
    if res.on_ground {
        moved.landed = std::mem::take(&mut loose.fall);
    }
    loose.grounded = res.on_ground;
    *vel = v / DT;
    if v.x * v.x + v.z * v.z > 1e-6 {
        *yaw = v.x.atan2(v.z);
    }
    moved
}

/// Avance un chariot d'un tick. `look` : regard du passager, ou poussee du kikansha.
pub(crate) fn cart_step(world: &World, pos: &mut Vec3, vel: &mut Vec3, yaw: &mut f64, look: Option<Vec3>, roll: Roll, loose: &mut Loose) -> Moved {
    let Some((c, b, m)) = rail_cell(world, *pos) else {
        return off_rail(world, pos, vel, yaw, roll, loose);
    };
    // Sur un rail : la chute s'arrete la.
    let mut moved = Moved { landed: std::mem::take(&mut loose.fall), ..Default::default() };
    loose.grounded = false;
    let arms = sg::rail_dirs(m).map(v3);
    let rise = sg::rail_rise(m).map(v3);
    let centre = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
    // Seule compte la vitesse a plat (celle d'une chute se perd sur le rail).
    let mut speed = Vec3::new(vel.x, 0.0, vel.z).length();
    let mut dir = (speed > 1e-4).then(|| cardinal(Vec3::new(vel.x, 0.0, vel.z)));
    // G22 : une poussee de travers (une creature, un autre chariot) se range le long du rail, dans le sens ou elle
    // penche (OldMinecartBehavior.moveAlongTrack).
    if let Some(d) = dir.filter(|d| !arms.contains(d) && !arms.contains(&-*d)) {
        let axis = arms[1] - arms[0];
        let _ = d;
        dir = Some(if Vec3::new(vel.x, 0.0, vel.z).dot(axis) < 0.0 { arms[0] } else { arms[1] });
    }
    // Bras du rail vers lequel le passager regarde.
    let want = look.and_then(|l| arms.into_iter().map(|a| (a.dot(l), a)).filter(|(k, _)| *k > 0.3).max_by(|x, y| x.0.total_cmp(&y.0)).map(|x| x.1));
    // Le rail electrique : le moteur du chariot prend au troisieme rail les watts qui y arrivent vraiment, et les roues ne
    // tiennent qu'a un quart de leur poids. Arrete, il part dos au bloc plein qui borne la voie (l'ouest, sinon l'est ; le
    // nord, sinon le sud). Sans courant, le sabot freine.
    if b == POWERED_RAIL {
        if m & 8 != 0 {
            let w = world.science.watts(c) * shared::usa::machines::MOTEUR;
            let pousse = |v: f64| (v * v + 2.0 * w * DT / roll.kg).sqrt().min(v + ADHERE * shared::physics::G * DT).min(roll.top.max(v));
            if speed > 0.01 / DT {
                speed = pousse(speed);
            } else if rise.is_none() {
                let wall = |a: Vec3| world.get([c[0] + a.x as i32, c[1], c[2] + a.z as i32]).is_some_and(|(nb, _)| sg::conductor(nb));
                let (first, second) = if arms.iter().any(|a| a.x != 0.0) { (Vec3::new(-1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)) } else { (Vec3::new(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0)) };
                if wall(first) {
                    dir = Some(-first);
                    speed = pousse(speed);
                } else if wall(second) {
                    dir = Some(-second);
                    speed = pousse(speed);
                }
            }
        } else {
            speed = (speed - SABOT * DT).max(0.0);
        }
    }
    if roll.watts > 0.0 {
        // La machine tire dans le sens de sa poussee : lancee dans l'autre, elle freine d'abord. (Ici l'on compte a plat : sur une pente, la voie
        // est plus longue, et il en faut deux fois plus.)
        let part = if rise.is_some() { 0.5 } else { 1.0 };
        let (w, tient) = (roll.watts * part, roll.tient * part);
        let tire = |v: f64| shared::roule::pousse(v, roll.kg, w, tient, DT).min(roll.top.max(v));
        match want {
            Some(w) if speed > 0.1 && dir == Some(-w) => speed = (speed - (tient / roll.kg).min(SABOT) * DT).max(0.0),
            Some(w) => {
                dir = Some(w);
                speed = tire(speed);
            }
            None if dir.is_some() => speed = tire(speed),
            None => {}
        }
    } else if let Some(w) = want.filter(|_| b != POWERED_RAIL) {
        if speed < PUSH_SPEED && dir.is_none_or(|d| d == w) {
            dir = Some(w);
            speed = (speed + JAMBE / roll.kg * DT).min(PUSH_SPEED);
        }
    }
    // En pente : la gravite freine qui monte et lance qui descend ; un chariot arrete se met a rouler.
    if let Some(r) = rise {
        let d = *dir.get_or_insert(-r);
        let along = d.dot(r);
        speed -= along * SLOPE_PULL * roll.pese() * DT;
        // Ses roues patinent : une telle pente veut une cremaillere.
        moved.patine = roll.watts > 0.0 && speed < 0.0 && want == Some(r);
        if speed < 0.0 {
            dir = Some(-d);
            speed = -speed;
        }
        speed = speed.min(roll.top);
    }
    speed = roll.ralentit(speed);
    let Some(mut d) = dir.filter(|_| speed > 1e-4 || rise.is_some()) else {
        *vel = Vec3::ZERO;
        // A l'arret aussi il est dans l'axe de la voie, le nez du cote ou on l'a tourne.
        let axe = arms[1] - arms[0];
        let axe = if Vec3::new(yaw.sin(), 0.0, yaw.cos()).dot(axe) < 0.0 { -axe } else { axe };
        if axe.length_squared() > 0.0 {
            *yaw = axe.x.atan2(axe.z);
        }
        return moved;
    };
    let mut t = Vec3::new(pos.x - centre.x, 0.0, pos.z - centre.z).dot(d);
    let mut step = speed * DT;
    if t < 0.0 && t + step >= 0.0 {
        // Passage au centre : le rail choisit la sortie.
        let from = -d;
        let exit = if arms[0] == from {
            Some(arms[1])
        } else if arms[1] == from {
            Some(arms[0])
        } else if arms.contains(&d) {
            Some(d)
        } else {
            None
        };
        step += t;
        t = 0.0;
        match exit {
            Some(e) => d = e,
            None => {
                speed = 0.0;
                step = 0.0;
            }
        }
    }
    t += step;
    let mut cell_y = c[1];
    if t > 0.5 {
        // Sortie de la case : un rail en face pour nous accueillir, au meme niveau, plus haut au sommet d'une
        // pente, ou plus bas au debut d'une descente.
        let up = rise.is_some_and(|r| r == d);
        let level = if up { c[1] + 1 } else { c[1] };
        let accepts = |q: [i32; 3]| {
            world.get(q).is_some_and(|(nb, nm)| {
                let a = sg::rail_dirs(nm).map(v3);
                sg::is_rail(nb) && (a.contains(&-d) || a.contains(&d))
            })
        };
        let next = [c[0] + d.x as i32, level, c[2] + d.z as i32];
        let down = [next[0], level - 1, next[2]];
        let descends = world.get(down).is_some_and(|(nb, nm)| sg::is_rail(nb) && sg::rail_rise(nm).map(v3) == Some(-d));
        if accepts(next) {
            cell_y = level;
        } else if !up && descends {
            cell_y = level - 1;
        } else if world.get(next).is_none_or(|(nb, nm)| blocks::solid(nb, nm)) {
            // Un bloc au bout de la voie : le chariot s'y arrete (et le heurte).
            moved.crash = speed;
            t = 0.45;
            speed = 0.0;
        } else {
            // Plus de rail devant : il deraille et file tout droit.
            *pos = centre + d * t;
            pos.y = level as f64;
            *vel = d * speed;
            *yaw = d.x.atan2(d.z);
            moved.off = true;
            return moved;
        }
        if cell_y != c[1] {
            // On passe dans la case suivante : la hauteur se recale sur elle.
            let nc = Vec3::new(c[0] as f64 + 0.5 + d.x, cell_y as f64, c[2] as f64 + 0.5 + d.z);
            let off = t - 1.0;
            *pos = nc + d * off;
            pos.y = height_on(world, [nc.x.floor() as i32, cell_y, nc.z.floor() as i32], *pos).unwrap_or(cell_y as f64);
            *vel = d * speed;
            *yaw = d.x.atan2(d.z);
            return moved;
        }
    }
    *pos = centre + d * t;
    pos.y = height_on(world, c, *pos).unwrap_or(c[1] as f64);
    *vel = d * speed;
    *yaw = d.x.atan2(d.z);
    moved
}

/// Hauteur des roues sur le rail en `c` : celle de la case, ou plus haut sur une pente.
fn height_on(world: &World, c: [i32; 3], pos: Vec3) -> Option<f64> {
    let (_, m) = world.get(c)?;
    let base = c[1] as f64;
    Some(match sg::rail_rise(m).map(v3) {
        Some(r) => base + (0.5 + Vec3::new(pos.x - c[0] as f64 - 0.5, 0.0, pos.z - c[2] as f64 - 0.5).dot(r)).clamp(0.0, 1.0),
        None => base,
    })
}

impl Server {
    /// Redonne sa forme au rail en `p` d'apres ses voisins.
    fn fix_rail(&mut self, p: [i32; 3]) {
        let Some((b, m)) = self.world.get(p) else { return };
        if sg::is_rail(b) {
            let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
            let shape = sg::rail_shape(&get, p);
            self.world.set(p, b, (m & 8) | shape);
        }
    }

    /// A appeler quand un rail est pose ou retire en `p` : lui et ses voisins se raccordent.
    pub(crate) fn fix_rails_around(&mut self, p: [i32; 3]) {
        self.fix_rail(p);
        for d in DIRS4 {
            for dy in -1..=1 {
                self.fix_rail(add(p, [d[0], dy, d[2]]));
            }
        }
    }

    /// Pose le chariot tenu (de toute sorte) sur le rail vise, tourne comme le joueur. Renvoie vrai si c'est fait.
    pub(crate) fn place_cart(&mut self, id: u32, pos: [i32; 3]) -> bool {
        if !self.world.get(pos).is_some_and(|(b, _)| sg::is_rail(b)) {
            return false;
        }
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(kind) = c.held().and_then(shared::mobs::vehicle_of_item).filter(|k| shared::mobs::is_cart(*k)) else { return false };
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = None;
        }
        c.inv_dirty = true;
        let yaw = c.yaw;
        self.spawn_vehicle(kind, Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5), yaw);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un chariot pose de travers s'aligne sur la voie, le nez du cote ou on l'a tourne.
    #[test]
    fn un_chariot_arrete_est_dans_l_axe() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        srv.world.set([5, 200, 5], blocks::STONE, 0);
        srv.world.set([5, 201, 5], blocks::RAIL, 0);
        for (avant, apres) in [(0.6, 1.0), (-0.6, -1.0)] {
            let (mut pos, mut vel, mut yaw) = (Vec3::new(5.5, 201.0, 5.5), Vec3::ZERO, avant);
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
            assert!((yaw - apres * std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{avant} donne {yaw}");
        }
    }

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        (srv, [8, 301, 8])
    }

    fn lay(srv: &mut Server, p: [i32; 3], b: B) {
        srv.world.set(p, b, 0);
        srv.fix_rails_around(p);
    }

    #[test]
    fn rails_connect_and_cart_loops() {
        let (mut srv, c) = lab();
        // Circuit ferme de 4 x 4 : seuls les coins tournent.
        let mut track = Vec::new();
        for i in 0..4 {
            track.push([c[0] + i, c[1], c[2]]);
            track.push([c[0] + i, c[1], c[2] + 3]);
            track.push([c[0], c[1], c[2] + i]);
            track.push([c[0] + 3, c[1], c[2] + i]);
        }
        for p in &track {
            lay(&mut srv, *p, RAIL);
        }
        let meta = |srv: &Server, x: i32, z: i32| srv.world.get([c[0] + x, c[1], c[2] + z]).map(|v| v.1 & 7);
        assert_eq!(meta(&srv, 1, 0), Some(0), "droit en X");
        assert_eq!(meta(&srv, 0, 1), Some(1), "droit en Z");
        assert_eq!(meta(&srv, 0, 0), Some(2), "coin : +X et +Z");
        assert_eq!(meta(&srv, 3, 0), Some(4), "coin : -X et +Z");
        assert_eq!(meta(&srv, 0, 3), Some(3), "coin : +X et -Z");
        assert_eq!(meta(&srv, 3, 3), Some(5), "coin : -X et -Z");

        // Un chariot lance fait le tour et repasse par toutes les cases.
        let mut pos = Vec3::new(c[0] as f64 + 1.5, c[1] as f64, c[2] as f64 + 0.5);
        let mut vel = Vec3::new(6.0, 0.0, 0.0);
        let mut yaw = 0.0;
        let mut seen = HashSet::new();
        for _ in 0..200 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
            seen.insert([pos.x.floor() as i32, pos.z.floor() as i32]);
            assert!(sg::is_rail(srv.world.get([pos.x.floor() as i32, c[1], pos.z.floor() as i32]).unwrap().0), "reste sur les rails");
        }
        assert_eq!(seen.len(), 12, "les douze cases du circuit sont parcourues");
        assert!(vel.length() > 2.0, "le frottement est faible");
    }

    #[test]
    fn powered_rail_launches_and_brakes() {
        let (mut srv, c) = lab();
        for i in -5..=5 {
            lay(&mut srv, [c[0] + i, c[1], c[2]], if i <= -3 { POWERED_RAIL } else { RAIL });
        }
        // Un vrai courant dans les trois rails, d'un bout a l'autre : le chariot arrete repart dos au bloc qui borne la voie.
        let lever = [c[0] - 3, c[1], c[2] + 2];
        srv.world.set([c[0] - 6, c[1], c[2]], STONE, 0);
        srv.world.set([c[0] + 6, c[1], c[2]], STONE, 0);
        for (x, z) in [(-3, 1), (-3, 3), (-5, 3), (-5, 2), (-5, 1)] {
            srv.world.set([c[0] + x, c[1], c[2] + z], WIRE, 0);
        }
        srv.world.set([c[0] - 4, c[1], c[2] + 3], VOLT_BLOCK, 0);
        srv.world.set(lever, LEVER, 1);
        for _ in 0..4 {
            srv.tick_signal();
        }
        for i in -5..=-3 {
            assert_eq!(srv.world.get([c[0] + i, c[1], c[2]]).unwrap().1 & 8, 8, "le courant passe de rail en rail");
        }
        println!("{:.0} W pour le chariot", srv.world.science.watts([c[0] - 4, c[1], c[2]]));
        let mut pos = Vec3::new(c[0] as f64 - 4.5, c[1] as f64, c[2] as f64 + 0.5);
        let (mut vel, mut yaw) = (Vec3::ZERO, 0.0);
        // Deux cents watts et cent cinquante kilos : il lui faut deux secondes pour quitter les trois rails.
        for _ in 0..100 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
        }
        println!("a {:.1} m, {:.1} m/s", pos.x - c[0] as f64 + 4.5, vel.x);
        assert!(pos.x > c[0] as f64, "lance vers +X : x = {}", pos.x);
        // Au bout de la voie, contre un bloc, il s'arrete sans derailler.
        for _ in 0..200 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
        }
        assert_eq!(pos.x.floor() as i32, c[0] + 5);
        assert_eq!(vel, Vec3::ZERO);

        // Rail electrique eteint : il freine un chariot lance.
        srv.world.set(lever, LEVER, 0);
        for _ in 0..4 {
            srv.tick_signal();
        }
        let mut pos = Vec3::new(c[0] as f64 + 2.5, c[1] as f64, c[2] as f64 + 0.5);
        let mut vel = Vec3::new(-6.0, 0.0, 0.0);
        for _ in 0..200 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
        }
        assert_eq!(vel, Vec3::ZERO);
        assert!(pos.x < c[0] as f64 - 2.0 && pos.x > c[0] as f64 - 5.0, "arrete sur les rails eteints : x = {}", pos.x);
    }

    #[test]
    fn slopes_climb_and_roll_back() {
        let (mut srv, c) = lab();
        // Un palier haut d'un bloc a l'est : la marche de pierre, le rail du bas qui monte, le rail du haut.
        for z in -1..=1 {
            for x in 2..=5 {
                srv.world.set([c[0] + x, c[1], c[2] + z], STONE, 0);
            }
        }
        for x in -4..=1 {
            lay(&mut srv, [c[0] + x, c[1], c[2]], RAIL);
        }
        for x in 2..=5 {
            lay(&mut srv, [c[0] + x, c[1] + 1, c[2]], RAIL);
        }
        let m = |x: i32, y: i32| srv.world.get([c[0] + x, c[1] + y, c[2]]).unwrap().1;
        assert_eq!(sg::rail_rise(m(1, 0)), Some([1, 0, 0]), "le dernier rail du bas monte vers l'est");
        assert_eq!(sg::rail_rise(m(0, 0)), None);
        assert_eq!(sg::rail_rise(m(2, 1)), None, "le rail du haut reste a plat");
        // Lance assez vite, le chariot monte et continue en haut.
        let mut pos = Vec3::new(c[0] as f64 - 2.5, c[1] as f64, c[2] as f64 + 0.5);
        let (mut vel, mut yaw) = (Vec3::new(6.0, 0.0, 0.0), 0.0);
        for _ in 0..30 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
        }
        assert!(pos.y > c[1] as f64 + 0.9 && pos.x > c[0] as f64 + 2.0, "en haut : {pos:?}");
        // Pose au sommet de la pente, il redescend tout seul et file vers l'ouest.
        let mut pos = Vec3::new(c[0] as f64 + 1.9, c[1] as f64 + 0.9, c[2] as f64 + 0.5);
        let (mut vel, mut yaw) = (Vec3::ZERO, 0.0);
        for _ in 0..40 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
        }
        assert!(pos.x < c[0] as f64 + 1.0 && (pos.y - c[1] as f64).abs() < 1e-6 && vel.x < -0.5, "il roule vers le bas : {pos:?} {vel:?}");
        // Trop lent, il ne passe pas le haut et revient.
        let mut pos = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let (mut vel, mut yaw) = (Vec3::new(1.2, 0.0, 0.0), 0.0);
        let mut top = 0.0f64;
        for _ in 0..60 {
            cart_step(&srv.world, &mut pos, &mut vel, &mut yaw, None, Roll::RIDDEN, &mut Loose::default());
            top = top.max(pos.y);
        }
        assert!(top < c[1] as f64 + 0.95 && vel.x < 0.0, "retombe : sommet {top}, {vel:?}");
    }

    #[test]
    fn powered_wake_rail_drops_the_rider() {
        let (mut srv, c) = lab();
        for x in -3..=3 {
            lay(&mut srv, [c[0] + x, c[1], c[2]], if x == 2 { ACTIVATOR_RAIL } else { RAIL });
        }
        srv.world.set([c[0] + 2, c[1], c[2] + 1], LEVER, 1);
        for _ in 0..4 {
            srv.tick_signal();
        }
        assert_eq!(srv.world.get([c[0] + 2, c[1], c[2]]).unwrap().1 & 8, 8, "le rail d'eveil est alimente");
        srv.spawn_mob(shared::mobs::CART, Vec3::new(c[0] as f64 - 1.5, c[1] as f64, c[2] as f64 + 0.5), 0.0, 1.0);
        let cart = srv.mobs[0].id;
        srv.mobs[0].vel = Vec3::new(5.0, 0.0, 0.0);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 - 1.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5]);
        cl.ready = true;
        cl.riding = Some(cart);
        srv.clients.insert(1, cl);
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert_eq!(srv.clients[&1].riding, None, "le passager est descendu");
    }
}
