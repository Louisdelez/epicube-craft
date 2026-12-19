//! Le miira-rakuda, le rakuda momifie (CamelHusk de Minecraft 26.3) :
//! - les chiffres du rakuda (32 PV, 0,09, saut 0,42, 1,7 x 2,375), ses deux places, sa ruee et sa posture assise ;
//! - mort-vivant (Chatiment, soin et degats inverses), il ne brule pas au soleil et ne s'accouple pas ;
//! - un suna-oni ne naturellement dans les dunes, la ou un rakuda tient, devient une fois sur dix (une seule fois par
//!   groupe) le cavalier d'un miira-rakuda, un hoko de fer en main, un kare-bushi en croupe ; le cavalier mene sa
//!   monture vers sa proie ; mort ou descendu, le kare-bushi prend les renes ; sans cavalier, il ne fait de mal a
//!   personne ;
//! - il se selle et se mene alors comme le rakuda ; la patte d'usagi l'attire et le soigne ; touche, il ne s'en va
//!   plus ; 2 a 3 chairs putrides (plus 0 a 1 par niveau de Butin), 1 a 3 points d'experience.
use super::*;

/// Une fois sur dix, le suna-oni des dunes monte un miira-rakuda.
pub(crate) const JOCKEY_CHANCE: f64 = 0.1;

impl Server {
    /// Le suna-oni `oni`, ne a l'instant, monte un miira-rakuda (Husk.finalizeSpawn) : un hoko de fer en main, un
    /// kare-bushi en croupe. Vrai s'il l'a fait.
    pub(crate) fn camel_husk_jockey(&mut self, oni: u32) -> bool {
        let Some(at) = self.mobs.iter().find(|m| m.id == oni && m.kind == mk::SUNA_ONI && m.age >= 0.0 && m.seat.is_none()).map(|m| m.pos) else { return false };
        if !self.fits(mk::MIIRA_RAKUDA, at) {
            return false;
        }
        let camel = self.next_drop;
        self.spawn_mob(mk::MIIRA_RAKUDA, at, 0.0, mk::max_hp(mk::MIIRA_RAKUDA));
        let back = self.next_drop;
        self.spawn_mob(mk::KARE_BUSHI, at, 0.0, mk::max_hp(mk::KARE_BUSHI));
        self.monster_finalize(back);
        for (rider, hoko) in [(oni, true), (back, false)] {
            if let Some(o) = self.mobs.iter_mut().find(|m| m.id == rider) {
                if hoko {
                    o.hand = Some(Stack::new(items::HOKO_IRON, 1));
                }
                o.seat = Some(camel);
            }
            if let Some(c) = self.mobs.iter_mut().find(|m| m.id == camel) {
                c.ride.seats.push(crate::bateau::Seat::Mob(rider));
            }
        }
        true
    }

    /// Vitrine : un miira-rakuda monte, un autre libre et selle.
    pub(crate) fn demo_miira(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { SAND } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        let oni = self.next_drop;
        self.spawn_mob(mk::SUNA_ONI, Vec3::new(o[0] as f64 - 3.5, o[1] as f64, o[2] as f64 + 7.5), 0.0, mk::max_hp(mk::SUNA_ONI));
        if self.camel_husk_jockey(oni) {
            for m in self.mobs.iter_mut().filter(|m| m.id >= oni) {
                (m.pet.kept, m.yaw) = (true, std::f64::consts::PI * 0.8);
            }
        }
        let free = self.next_drop;
        self.spawn_mob(mk::MIIRA_RAKUDA, Vec3::new(o[0] as f64 + 3.5, o[1] as f64, o[2] as f64 + 6.5), 0.0, mk::max_hp(mk::MIIRA_RAKUDA));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == free) {
            (m.pet.kept, m.yaw) = (true, std::f64::consts::PI * 1.2);
        }
        self.world.cargo.insert(free, vec![Some(Stack::new(items::SADDLE, 1))]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ground(srv: &mut Server) -> f64 {
        for dz in -2..=3 {
            for dx in -2..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -24..=40 {
            for dx in -24..=40 {
                for dy in -2..=40 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { SAND } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    fn tick(srv: &mut Server) {
        srv.tick += 1;
        srv.tick_mobs();
        srv.tick_seats();
    }

    /// D10r : le suna-oni au hoko mene son miira-rakuda vers sa proie ; sans cavalier, il se selle, se mene et se
    /// soigne a la patte d'usagi ; il ne brule pas au soleil.
    #[test]
    fn the_husk_rides_its_camel_husk() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        srv.time = 0.75;
        let oni = srv.next_drop;
        srv.spawn_mob(mk::SUNA_ONI, Vec3::new(8.5, y, 8.5), 0.0, 20.0);
        assert!(srv.camel_husk_jockey(oni));
        let camel = srv.mobs.iter().find(|m| m.kind == mk::MIIRA_RAKUDA).map(|m| m.id).unwrap();
        let seats = |srv: &Server| srv.mobs.iter().find(|m| m.id == camel).map(|m| m.ride.seats.clone()).unwrap();
        assert_eq!(seats(&srv).len(), 2);
        assert!(srv.mobs.iter().any(|m| m.id == oni && m.hand.is_some_and(|st| st.id == items::HOKO_IRON)));
        assert!(srv.mobs.iter().any(|m| m.kind == mk::KARE_BUSHI && m.seat == Some(camel)));
        assert!(!srv.camel_husk_jockey(oni), "deja en selle");
        assert!(crate::undead(mk::MIIRA_RAKUDA) && !mk::mates(mk::MIIRA_RAKUDA, mk::MIIRA_RAKUDA));

        // Une proie a 20 blocs : le cavalier y mene sa monture.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 30.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let z0 = srv.mobs.iter().find(|m| m.id == camel).unwrap().pos.z;
        for _ in 0..60 {
            tick(&mut srv);
        }
        let z1 = srv.mobs.iter().find(|m| m.id == camel).unwrap().pos.z;
        assert!(z1 > z0 + 2.0, "{z0} -> {z1}");

        // Le jour venu, il ne brule pas ; ses cavaliers tues, il redevient paisible et se laisse seller.
        srv.clients.clear();
        srv.time = 0.25;
        // Sans joueur alentour, le monstre de passage s'en irait : on l'a touche.
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == camel) {
            m.pet.kept = true;
        }
        for m in srv.mobs.iter_mut().filter(|m| m.seat == Some(camel)) {
            m.hp = 0.0;
        }
        for _ in 0..40 {
            tick(&mut srv);
        }
        let m = srv.mobs.iter().find(|m| m.id == camel).unwrap();
        assert!(m.fire <= 0 && m.hp >= 31.0, "{} {}", m.fire, m.hp);
        assert!(seats(&srv).is_empty());
        assert!(montures::tamed(m) && mk::saddleable(mk::MIIRA_RAKUDA) && mk::seats(mk::MIIRA_RAKUDA) == 2);
        assert!(mk::food(mk::MIIRA_RAKUDA, items::USAGI_FOOT) && !mk::food(mk::MIIRA_RAKUDA, CACTUS as shared::items::Id));
    }
}
