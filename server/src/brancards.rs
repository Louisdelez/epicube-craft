//! La brouette et la charrette a bras (docs/plan-portage.md) : on les prend par les brancards, on les charge d'un tas a la pelle ou a
//! pleins bras, et l'on verse le tout la ou l'on veut. Une bete que l'on monte tire la charrette a notre place.
use super::*;
use crate::mobs::Mob;
use shared::mobs as mk;
use shared::physics::d::move_body;
use shared::portage as pt;
use shared::rangement as rg;
use shared::usa::dits::dit;

type P3 = [i32; 3];
/// Trop loin derriere (un mur, un trou) : on la lache (blocs).
const LACHE: f64 = 1.9;

/// Posee : elle ne fait que tomber, et le fond de l'eau la garde.
pub(crate) fn pas(world: &World, m: &mut Mob) {
    if m.ride.tenu {
        return;
    }
    let (hw, h) = mk::size(m.kind);
    let mut v = m.vel * DT;
    (v.x, v.z) = (v.x * 0.6, v.z * 0.6);
    v.y = (v.y - shared::physics::G_TICK) * if world.get([m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32]).is_some_and(|b| b.0 == blocks::WATER) { 0.6 } else { 0.98 };
    m.vel = v / DT;
    m.on_ground = move_body(world, &mut m.pos, &mut m.vel, hw, h, 0.6, DT).on_ground;
}

impl Server {
    /// Prend ou lache ce que l'on tient par les brancards ; les bras charges, on y verse d'abord sa charge.
    pub(crate) fn prendre_les_brancards(&mut self, id: u32, v: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if c.brancards == Some(v) {
            return self.lacher_les_brancards(id);
        }
        if c.charge_reelle() && c.inv[c.sel].as_ref().and_then(pt::divise).is_some() {
            return self.y_mettre_sa_charge(id, v);
        }
        if self.clients.values().any(|o| o.brancards == Some(v)) {
            return self.info(id, &dit("Quelqu'un la tient déjà.", &[]));
        }
        self.lacher_les_brancards(id);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) {
            m.ride.tenu = true;
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.brancards = Some(v);
            c.send(ServerMsg::Brancards { id: Some(v) });
        }
    }
    pub(crate) fn lacher_les_brancards(&mut self, id: u32) {
        let Some(v) = self.clients.get_mut(&id).and_then(|c| c.brancards.take()) else { return };
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Brancards { id: None });
        }
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == v) {
            m.ride.tenu = false;
            m.vel = Vec3::ZERO;
        }
    }
    /// Combien elle porte, et de quoi surtout.
    fn chargement(&self, v: u32) -> (Option<Stack>, f64) {
        let Some(l) = self.world.cargo.get(&v) else { return (None, 0.0) };
        let gros = l.iter().flatten().max_by(|a, b| (shared::pesee::kilos(a) * a.n as f64).total_cmp(&(shared::pesee::kilos(b) * b.n as f64)));
        (gros.map(|s| pt::matiere(s).0), rg::kilos(l))
    }
    /// Met `st` dans cette brouette ou cette charrette, ce qui en tient ; rend le reste.
    pub(crate) fn mettre_dedans(&mut self, v: u32, st: Stack) -> Option<Stack> {
        let Some(k) = self.mobs.iter().find(|m| m.id == v && m.hp > 0.0).map(|m| m.kind) else { return Some(st) };
        let Some(d) = rg::du_vehicule(k) else { return Some(st) };
        let l = self.world.cargo.entry(v).or_default();
        l.resize(l.len().max(mk::cargo_slots(k)), None);
        crate::rangement::mettre(&d, l, &[], st)
    }
    fn elle_est_pleine(&self, id: u32, v: u32) {
        let plein = self.mobs.iter().find(|m| m.id == v).and_then(|m| rg::du_vehicule(m.kind)).map_or(0.0, |d| d.charge);
        self.info(id, &dit("Elle est pleine : elle ne porte pas plus de {}.", &[&crate::tas::kg_dits(plein)]));
    }
    fn y_mettre_sa_charge(&mut self, id: u32, v: u32) {
        let Some((sel, st)) = self.clients.get(&id).and_then(|c| Some((c.sel, c.inv[c.sel]?))) else { return };
        let reste = self.mettre_dedans(v, st);
        if reste == Some(st) {
            return self.elle_est_pleine(id, v);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv[sel] = reste;
            c.inv_dirty = true;
        }
        self.bruit_du_chargement(v);
    }
    fn bruit_du_chargement(&mut self, v: u32) {
        if let Some(p) = self.mobs.iter().find(|m| m.id == v).map(|m| [m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32]) {
            self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_COUCHE);
        }
    }
    /// Une pelletee, du tas a ce que l'on tient (en creatif, tout ce qui y tient).
    pub(crate) fn pelleter(&mut self, id: u32, p: P3) {
        let Some((v, reel)) = self.clients.get(&id).and_then(|c| Some((c.brancards?, c.charge_reelle()))) else { return };
        let Some(t) = self.world.tas.l.get(&p).copied() else { return };
        let x = if reel { t.kg.min(pt::PELLETEE) } else { t.kg };
        let Some(m) = pt::morceau(&t.de, x) else { return };
        let reste = self.mettre_dedans(v, m).map_or(0.0, |r| pt::matiere(&r).1);
        if x - reste < 1e-3 {
            return self.elle_est_pleine(id, v);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.exhaustion += (x - reste) * 0.002;
        }
        self.oter_du_tas(p, x - reste);
        self.bruit_du_tas(p);
    }
    /// Verse tout la : les kilos font un tas, et le bloc se forme si son poids y est ; le reste tombe.
    pub(crate) fn basculer(&mut self, id: u32, contre: P3, p: P3) {
        let Some((v, mode)) = self.clients.get(&id).and_then(|c| Some((c.brancards?, c.mode))) else { return };
        if !shared::rules::builds(mode) || !self.may_build(id, p) || !self.tas_possible(p) {
            return;
        }
        let Some(l) = self.world.cargo.get_mut(&v) else { return };
        let tout: Vec<Stack> = l.iter_mut().filter_map(|s| s.take()).collect();
        if tout.is_empty() {
            return;
        }
        let a = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.3, p[2] as f64 + 0.5);
        for st in tout {
            if pt::divise(&st).is_some() || pt::lourd(&st) {
                let (de, kg) = pt::matiere(&st);
                self.mettre_en_tas(p, de, kg);
            } else {
                self.spawn_drop(a, Vec3::ZERO, st, 0.5);
            }
        }
        self.bruit_du_tas(p);
        self.former_si_plein(id, contre, p);
    }
    /// Apres les creatures : ce que l'on tient par les brancards suit.
    pub(crate) fn tick_brancards(&mut self) {
        let tenus: Vec<(u32, u32)> = self.clients.iter().filter(|(_, c)| c.dim == self.dim).filter_map(|(id, c)| Some((*id, c.brancards?))).collect();
        for (id, v) in tenus {
            let c = &self.clients[&id];
            let monture = c.riding.map(|r| self.mobs.iter().find(|m| m.id == r).map(|m| (m.pos, m.yaw, mk::vehicle(m.kind))));
            let Some(i) = self.mobs.iter().position(|m| m.id == v && m.hp > 0.0) else {
                self.lacher_les_brancards(id);
                continue;
            };
            let k = self.mobs[i].kind;
            // A pied, ou sur une bete qui tire la charrette.
            let porteur = match monture {
                None => Some((Vec3::from(c.pos), c.yaw)),
                Some(Some((p, yaw, false))) if k == mk::CHARRETTE => Some((p - Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 0.5, yaw)),
                Some(_) => None,
            };
            let Some((pieds, lacet)) = porteur.filter(|_| !c.dead && !c.sneaking) else {
                self.lacher_les_brancards(id);
                continue;
            };
            let m = &mut self.mobs[i];
            let ([x, z], yaw) = pt::suivre(k, [pieds.x, pieds.z], lacet, [m.pos.x, m.pos.z], m.yaw);
            let (hw, h) = mk::size(k);
            // (Un demi-bloc par tick au plus : elle ne saute pas a sa place.)
            let mut d = Vec3::new(x - m.pos.x, 0.0, z - m.pos.z);
            d *= (0.55 / d.length().max(1e-9)).min(1.0);
            let chute = m.vel.y * DT - shared::physics::G_TICK;
            m.vel = (d + Vec3::Y * chute) / DT;
            let r = move_body(&self.world, &mut m.pos, &mut m.vel, hw, h, 1.05, DT);
            (m.on_ground, m.yaw) = (r.on_ground, yaw);
            let loin = Vec3::new(x - m.pos.x, 0.0, z - m.pos.z).length();
            let bas = (m.pos.y - pieds.y).abs();
            if loin > LACHE && r.hit_wall || loin > 6.0 || bas > 4.0 {
                self.lacher_les_brancards(id);
                self.info(id, &dit("Elle est coincée : tu la lâches.", &[]));
            }
        }
        // Ce qu'elles portent se voit.
        if self.tick % 5 == 0 {
            let l: Vec<(u32, Option<Stack>, f32)> = self.mobs.iter().filter(|m| mk::a_bras(m.kind) && m.hp > 0.0).map(|m| m.id).map(|v| {
                let (de, kg) = self.chargement(v);
                (v, de, kg as f32)
            }).collect();
            for c in self.clients.values_mut().filter(|c| c.ready && c.dim == self.dim) {
                for (v, de, kg) in &l {
                    if c.chargements.get(v) != Some(&(*de, *kg)) {
                        c.chargements.insert(*v, (*de, *kg));
                        c.send(ServerMsg::Chargement { id: *v, de: *de, kg: *kg });
                    }
                }
                c.chargements.retain(|v, _| l.iter().any(|x| x.0 == *v));
            }
        }
    }
}
