//! Les corps d'autour ecartent celui du joueur (voir `shared::foule`) : il ne traverse plus ni les betes, ni les barques, ni les gens.
use super::*;
use glam::DVec3;
use shared::foule::{self, Place};

impl App {
    /// La place que tient une creature ou un vehicule, tel qu'on le voit ; rien s'il n'a pas de corps, ou si quelqu'un le tient.
    fn place_de(&self, id: u32, m: &MobView) -> Option<Place> {
        let (p, yaw) = (m.shown.as_dvec3(), m.yaw as f64);
        let etat = |k: mk::Espece, bit: i16| m.kind == k && m.state > 0.0 && m.state as i16 & bit != 0;
        // Un villageois au lit, un oiseau sur une epaule, une charrette que l'on tient.
        if foule::sans_corps(m.kind) || etat(mk::VILLAGER, 0x80) || etat(mk::MEJIRO, mk::mejiro::PERCHED) || mk::a_bras(m.kind) && m.state > 0.0 {
            return None;
        }
        if mk::vehicle(m.kind) {
            let gens = self.others.values().filter(|r| r.seat.is_some_and(|s| s.0 == id)).count();
            // (Ce qui flotte trempe de quelques centimetres.)
            let pose = !self.world.water_at(m.shown - Vec3::Y * 0.1);
            return Place::vehicule(m.kind, p, yaw, foule::vide(m.kind) + shared::physics::HOMME * gens as f64, pose);
        }
        Some(Place::bete(m.espece(), p, mk::size(m.espece()), m.baby))
    }

    /// L'equipe de ce nom, et sa regle des poussees.
    fn equipe(&self, nom: &str) -> Option<(&str, u8)> {
        self.teams.iter().find(|t| t.2.iter().any(|m| m == nom)).map(|t| (t.0.as_str(), t.3))
    }

    /// Ecarte le joueur de ce qu'il touche ; un mur l'arrete.
    pub(super) fn se_serrer(&mut self, demi: f32, haut: f32, dt: f32) {
        if self.fly || self.riding.is_some() || self.sleep_at.is_some() || self.mode == shared::rules::SPECTATOR || dt <= 0.0 {
            return;
        }
        let moi = Place::debout(self.pos.as_dvec3(), demi as f64, haut as f64, shared::physics::HOMME);
        let pres = |p: Vec3| (p - self.pos).length_squared() < 64.0;
        let mien = self.equipe(&self.my_name);
        let mut d = DVec3::ZERO;
        let mut contre = |id: u32, p: Place| d += foule::ecarter(&moi, &p, id ^ self.me, true, dt as f64).map_or(DVec3::ZERO, |e| e[0]);
        if foule::se_poussent(mien, None) {
            self.mobs.iter().filter(|(_, m)| pres(m.shown)).filter_map(|(id, m)| Some((*id, self.place_de(*id, m)?))).for_each(|(id, p)| contre(id, p));
        }
        for (id, r) in self.others.iter().filter(|(_, r)| pres(r.shown) && r.seat.is_none() && !r.sleeping) {
            if foule::se_poussent(mien, self.equipe(&r.name)) {
                contre(*id, Place::debout(r.shown.as_dvec3(), 0.3, 1.8, shared::physics::HOMME));
            }
        }
        if d != DVec3::ZERO {
            let mut v = (d / dt as f64).as_vec3();
            move_body(&self.world, &mut self.pos, &mut v, demi, haut, 0.0, dt);
        }
    }
}
