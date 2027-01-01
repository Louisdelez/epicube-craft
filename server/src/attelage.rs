//! Le chariot bache (lot O7). On y attelle une ou deux grosses betes (un cheval, une vache, un bison...) : on les mene a
//! la tsuna, un clic droit sur le chariot, et elles prennent place devant. Le conducteur avance, recule et tourne ; deux
//! betes vont presque deux fois plus vite qu'une. Il monte les marches d'un bloc, passe un gue en flottant, et emporte
//! 54 cases. La nuit, un clic droit depuis le banc, et l'on dort a l'abri de la bache.
use super::*;
use crate::mobs::Mob;
use shared::blocks::*;
use shared::mobs as mk;
use shared::physics::d::{move_body, overlaps};
use shared::proto::Tether;

/// Combien de betes tirent au plus, et leur place : devant, de chaque cote du timon.
const BETES: usize = 2;
const DEVANT: f64 = 2.9;
const COTE: f64 = 0.62;
/// Ce qu'ajoute chaque tick la traction d'une bete, de deux (blocs par tick) ; le sol en reprend un cinquieme.
const TRACTION: [f64; 3] = [0.0, 0.036, 0.062];
const GLISSE: f64 = 0.8;
/// Le lacet par tick a pleine vitesse, en degres.
const VIRAGE: f64 = 4.0;

/// Cette bete est-elle de taille a tirer ?
fn de_trait(m: &Mob) -> bool {
    m.hp > 0.0 && !m.dead && m.age >= 0.0 && !mk::vehicle(m.kind) && m.dims().0 >= 0.44 && mobs::laisse::leashable(m)
}

/// Un tick de chariot : `betes`, celles qui tirent ; `keys`, les touches du conducteur.
pub(crate) fn pas(world: &World, m: &mut Mob, keys: Option<u8>) {
    let betes = m.ride.fuel.clamp(0, BETES as i32) as usize;
    let mut v = m.vel * DT;
    let vers = |yaw: f64| Vec3::new(yaw.sin(), 0.0, yaw.cos());
    v.x *= GLISSE;
    v.z *= GLISSE;
    if let Some(k) = keys.filter(|_| betes > 0) {
        use shared::proto::steer::*;
        let f = if k & FORWARD != 0 { TRACTION[betes] } else if k & BACK != 0 { -0.012 } else { 0.0 };
        // On ne tourne qu'en roulant ; au pas, plus court.
        let allure = Vec3::new(v.x, 0.0, v.z).length();
        let t = ((k & LEFT != 0) as i32 - (k & RIGHT != 0) as i32) as f64;
        if t != 0.0 && (f != 0.0 || allure > 0.01) {
            m.yaw += t * VIRAGE.to_radians() * (0.45 + allure * 3.0).min(1.0) * if f < 0.0 { -1.0 } else { 1.0 };
        }
        // L'elan suit le timon : il ne derape pas.
        let d = vers(m.yaw);
        let long = v.x * d.x + v.z * d.z + f;
        // Les betes s'arretent devant un mur, un arbre, une falaise d'eau profonde.
        let nez = m.pos + d * (DEVANT + 0.7);
        let passe = f <= 0.0 || (0..=12).any(|k| !overlaps(world, nez + Vec3::Y * (k as f64 * 0.1), 0.6, 1.3));
        let long = if passe { long } else { long.min(0.0) };
        (v.x, v.z) = (d.x * long, d.z * long);
    }
    // L'eau le porte a mi-roue.
    let eau = |dy: f64| world.get([m.pos.x.floor() as i32, (m.pos.y + dy).floor() as i32, m.pos.z.floor() as i32]).is_some_and(|b| b.0 == WATER);
    if eau(0.55) {
        v.y = (v.y + 0.02).min(0.08);
    } else if eau(0.2) {
        v.y *= 0.5;
    } else {
        v.y -= shared::physics::G_TICK;
    }
    m.vel = v / DT;
    let (hw, h) = mk::size(mk::CHARIOT);
    let r = move_body(world, &mut m.pos, &mut m.vel, hw, h, 1.05, DT);
    m.on_ground = r.on_ground;
}

/// La hauteur du sol sous une bete attelee, pres de celle du chariot.
fn sol(world: &World, p: Vec3, hw: f64, h: f64) -> f64 {
    let mut q = p + Vec3::Y * 1.3;
    for _ in 0..40 {
        if overlaps(world, q - Vec3::Y * 0.1, hw, h) {
            return q.y;
        }
        q.y -= 0.1;
        let eau = world.get([q.x.floor() as i32, (q.y + 0.7).floor() as i32, q.z.floor() as i32]).is_some_and(|b| b.0 == WATER);
        if eau {
            return q.y;
        }
    }
    p.y
}

impl Server {
    /// Avant les creatures : qui tire quel chariot.
    pub(crate) fn tick_attelages(&mut self) {
        let chariots: Vec<u32> = self.mobs.iter().filter(|m| m.kind == mk::CHARIOT && m.hp > 0.0).map(|m| m.id).collect();
        for m in self.mobs.iter_mut() {
            m.leash.attele = None;
        }
        for v in chariots {
            let mut n = 0;
            for m in self.mobs.iter_mut().filter(|m| m.leash.to == Some(Tether::Mob(v)) && de_trait(m)).take(BETES) {
                m.leash.attele = Some((v, n as u8));
                m.target = None;
                n += 1;
            }
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) {
                m.ride.fuel = n;
            }
        }
    }

    /// Apres les creatures : les betes attelees sont a leur place, devant le chariot.
    pub(crate) fn place_attelages(&mut self) {
        let tirees: Vec<(usize, u32, u8)> = self.mobs.iter().enumerate().filter_map(|(i, m)| m.leash.attele.map(|(v, k)| (i, v, k))).collect();
        for (i, v, k) in tirees {
            let Some((pos, yaw, vel)) = self.mobs.iter().find(|m| m.id == v).map(|m| (m.pos, m.yaw, m.vel)) else { continue };
            let seule = self.mobs.iter().filter(|m| m.leash.attele.is_some_and(|a| a.0 == v)).count() == 1;
            let c = if seule { 0.0 } else if k == 0 { COTE } else { -COTE };
            let mut p = pos + Vec3::new(yaw.sin() * DEVANT + yaw.cos() * c, 0.0, yaw.cos() * DEVANT - yaw.sin() * c);
            let (hw, h) = self.mobs[i].dims();
            p.y = sol(&self.world, p, hw.min(0.5), h.min(1.4));
            let m = &mut self.mobs[i];
            (m.pos, m.yaw, m.vel) = (p, yaw, vel);
            m.on_ground = true;
        }
    }

    /// Un clic droit sur un chariot en menant des betes a la tsuna les y attelle. Vrai si l'une l'est.
    pub(crate) fn atteler(&mut self, p: u32, v: u32) -> bool {
        let deja = self.mobs.iter().filter(|m| m.leash.to == Some(Tether::Mob(v))).count();
        let mut n = deja;
        for i in 0..self.mobs.len() {
            if n < BETES && self.mobs[i].leash.to == Some(Tether::Player(p)) && !self.mobs[i].leash.lasso && de_trait(&self.mobs[i]) {
                self.tie(i, Tether::Mob(v));
                n += 1;
            }
        }
        n > deja
    }

    /// Accroupi et les mains vides, un clic droit sur une bete attelee la detelle : sa tsuna revient au joueur.
    pub(crate) fn deteler(&mut self, p: u32, bete: u32) -> bool {
        let Some(i) = self.mobs.iter().position(|m| m.id == bete && m.leash.attele.is_some()) else { return false };
        self.tie(i, Tether::Player(p));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route() -> (Server, u32) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for k in (-2..=2).flat_map(|a| (-2..=8).map(move |b| (a, b))) {
            srv.world.ensure(k);
        }
        for (x, z) in (-20..=20).flat_map(|a| (-20..=120).map(move |b| (a, b))) {
            srv.world.set([x, 300, z], GRASS, 0);
            for y in 301..=308 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        let v = srv.spawn_vehicle(mk::CHARIOT, Vec3::new(0.5, 301.0, 0.5), 0.0).unwrap();
        (srv, v)
    }

    fn vit(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_leashes();
            srv.tick_attelages();
            srv.tick_mobs();
            srv.place_attelages();
            srv.tick_seats();
        }
    }

    /// O7 : sans bete, le chariot ne bouge pas ; attele, il avance droit, plus vite a deux ; les betes restent devant ; il
    /// monte une marche ; il garde ses 54 cases.
    #[test]
    fn le_chariot_se_tire_a_deux_betes() {
        let (mut srv, v) = route();
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [2.0, 301.0, 0.0]);
        (c.ready, c.dim) = (true, srv.dim);
        srv.clients.insert(1, c);
        srv.set_ride(1, Some(v));
        let z = |srv: &Server| srv.mobs.iter().find(|m| m.id == v).unwrap().pos.z;
        srv.clients.get_mut(&1).unwrap().steer = shared::proto::steer::FORWARD;
        vit(&mut srv, 40);
        assert!((z(&srv) - 0.5).abs() < 0.2, "sans bete, il ne bouge pas : {}", z(&srv));
        let mut pas = Vec::new();
        for n in 1..=2 {
            let x = n as f64 * 2.0 - 3.0;
            let at = z(&srv);
            srv.spawn_mob(mk::UMA, Vec3::new(x, 301.0, at + 3.0), 0.0, 1.0);
            let i = srv.mobs.len() - 1;
            srv.mobs[i].steed.temper = 100;
            srv.tie(i, Tether::Player(1));
            assert!(srv.atteler(1, v), "la bete {n} s'attelle");
            vit(&mut srv, 20);
            let a = z(&srv);
            vit(&mut srv, 60);
            pas.push(z(&srv) - a);
        }
        assert!(pas[0] > 8.0 && pas[1] > pas[0] * 1.5, "{pas:?}");
        let devant = srv.mobs.iter().filter(|m| m.kind == mk::UMA && m.pos.z > z(&srv) + 2.0 && (m.pos.y - 301.0).abs() < 0.2).count();
        assert_eq!(devant, 2, "les deux chevaux sont devant");
        // Une marche d'un bloc.
        let marche = z(&srv) as i32 + 8;
        for (x, dz) in (-20..=20).flat_map(|a| (0..20).map(move |b| (a, b))) {
            srv.world.set([x, 301, marche + dz], GRASS, 0);
        }
        vit(&mut srv, 60);
        let m = srv.mobs.iter().find(|m| m.id == v).unwrap();
        assert!(m.pos.y > 301.9 && m.pos.z > marche as f64, "il a monte la marche : {:?}", m.pos);
        assert_eq!(srv.world.cargo[&v].len(), 54);
    }
}
