//! Le zabuton pose (G7 ; les regles dans `shared::zabuton`) : le poser sur le dessus d'un bloc, s'y asseoir, le
//! defaire d'un coup ; le feu, la foudre ou un appui qui manque le defont aussi.
use super::*;
use shared::zabuton as zb;

/// Le son (`sound::ZABUTON`) : pose (0), on s'y assied (1), il se defait (2).
pub const S_PLACE: u8 = 0;
pub const S_SIT: u8 = 1;
pub const S_BREAK: u8 = 2;

/// Le haut de ce qui arrete les corps dans la case `p`, s'il y a quelque chose (de 0 a 1,5, au-dessus de la case).
fn top_of(world: &World, p: [i32; 3]) -> Option<f64> {
    let (b, m) = world.get(p)?;
    blocks::boxes(b, m, true, |_, _| AIR).iter().map(|x| x[4] as f64).reduce(f64::max).filter(|t| *t > 0.0)
}

/// Un appui sous le zabuton aux pieds en `pos` (Cushion.hasAnchorBelow : un seizieme sous lui, un huitieme de plus).
fn anchored(world: &World, pos: Vec3) -> bool {
    let probe = pos.y - 0.015625;
    [0, -1].into_iter().any(|dy| {
        let c = [pos.x.floor() as i32, probe.floor() as i32 + dy, pos.z.floor() as i32];
        top_of(world, c).is_some_and(|t| c[1] as f64 + t >= probe - 0.125 && c[1] as f64 + t <= pos.y + 0.01)
    })
}

/// Le zabuton est enfoui : un bloc plein recouvre sa place (Cushion.isAnchorBuried, isCoveredBySuffocatingBlocks).
fn buried(world: &World, pos: Vec3) -> bool {
    let c = [pos.x.floor() as i32, (pos.y + 0.01).floor() as i32, pos.z.floor() as i32];
    world.get(c).is_some_and(|(b, m)| top_of(world, c).is_some_and(|t| c[1] as f64 + t > pos.y + 0.01) && blocks::shape(b) == blocks::Shape::Cube && blocks::solid(b, m))
}

/// La couleur de l'assise qu'on ne voit pas : celle d'un fauteuil, d'un banc, d'une baignoire.
pub const ASSISE: u8 = 200;

impl Server {
    /// S'asseoir sur le siege pose en `pos` : une assise invisible l'accueille (une par siege), et s'en va avec lui.
    pub(crate) fn s_asseoir(&mut self, id: u32, pos: [i32; 3], b: B) -> bool {
        let Some(haut) = shared::usa::meubles::siege(b) else { return false };
        let Some(c) = self.clients.get(&id) else { return false };
        if c.sneaking || c.riding.is_some() {
            return false;
        }
        let at = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + haut, pos[2] as f64 + 0.5);
        if self.mobs.iter().any(|m| m.kind == mk::ZABUTON && m.pet.variant == ASSISE && !m.dead && cell(m.pos - Vec3::Y * 0.02) == pos) {
            return true;
        }
        let mob = self.next_drop;
        self.spawn_mob(mk::ZABUTON, at, 0.0, 1.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.pet.variant = ASSISE;
        }
        self.broadcast(ServerMsg::MobState { id: mob, state: ASSISE as i16, metier: 0 }, None);
        self.set_ride(id, Some(mob));
        self.sound(pos, shared::proto::sound::ZABUTON, S_SIT);
        true
    }

    /// Le zabuton tenu, pose sur le dessus du bloc vise (CushionItem.useOn) : faux si ce n'est pas l'objet, si l'on vise
    /// une autre face, s'il n'y tiendrait pas, ou si un autre zabuton y est deja.
    pub(crate) fn place_zabuton(&mut self, id: u32, pos: [i32; 3], place: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|st| zb::is(st.id)) else { return false };
        if place != [pos[0], pos[1] + 1, pos[2]] {
            return false;
        }
        let Some(top) = top_of(&self.world, pos) else { return false };
        let at = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + top, pos[2] as f64 + 0.5);
        if !anchored(&self.world, at) || buried(&self.world, at) {
            return false;
        }
        let near = |p: Vec3| (p.x - at.x).abs() < 2.0 * zb::HALF && (p.z - at.z).abs() < 2.0 * zb::HALF && (p.y - at.y).abs() < zb::HEIGHT;
        if self.mobs.iter().any(|m| m.kind == mk::ZABUTON && m.hp > 0.0 && near(m.pos)) {
            return false;
        }
        let (yaw, creative) = (zb::placed_yaw(c.yaw), c.mode == shared::rules::CREATIVE);
        let color = zb::color(st.id).unwrap_or(0);
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
        }
        let mob = self.next_drop;
        self.spawn_mob(mk::ZABUTON, at, 0.0, 1.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.yaw = yaw;
            m.sent_yaw = yaw;
            m.pet.variant = color;
            m.timer = self.world.rt as f64;
        }
        if color > 0 {
            self.broadcast(ServerMsg::MobState { id: mob, state: color as i16, metier: 0 }, None);
        }
        self.broadcast(ServerMsg::MobPos { id: mob, pos: at.to_array(), yaw }, None);
        self.sound(place, shared::proto::sound::ZABUTON, S_PLACE);
        true
    }

    /// Un clic droit sur le zabuton (Cushion.interact) : on s'y assied, sauf en se baissant ou s'il porte deja
    /// quelqu'un. Vrai si le geste le concernait.
    pub(crate) fn zabuton_use(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::ZABUTON && m.hp > 0.0) else { return false };
        let at = cell(m.pos);
        let taken = !m.ride.seats.is_empty();
        let Some(c) = self.clients.get(&id) else { return true };
        if c.sneaking || taken || c.riding.is_some() {
            return true;
        }
        self.ride_toggle(id, mob_id);
        if self.clients.get(&id).is_some_and(|c| c.riding == Some(mob_id)) {
            self.sound(at, shared::proto::sound::ZABUTON, S_SIT);
        }
        true
    }

    /// Un coup de joueur : il se defait ; en creatif, sans rien rendre (Cushion.dropItem).
    pub(crate) fn zabuton_hit(&mut self, id: u32, mob_id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if !shared::rules::builds(c.mode) {
            return;
        }
        let creative = c.mode == shared::rules::CREATIVE;
        let Some(pos) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::ZABUTON && m.hp > 0.0).map(|m| m.pos) else { return };
        if c.eye().distance(pos) > 6.0 {
            return;
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.last_hit = Instant::now();
        }
        self.zabuton_break(mob_id, !creative);
    }

    /// Il se defait : ses passagers se levent, il redevient un objet de sa couleur (si `item`).
    pub(crate) fn zabuton_break(&mut self, mob_id: u32, item: bool) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::ZABUTON && !m.dead) else { return };
        m.dead = true;
        m.hp = 0.0;
        let (pos, color) = (m.pos, m.pet.variant);
        self.unseat_all(mob_id);
        if item && self.game.on(shared::gamerules::ENTITY_DROPS) {
            self.spawn_drop(pos + Vec3::Y * 0.2, Vec3::ZERO, Stack::new(zb::of_color(color), 1), 0.5);
        }
        self.sound(cell(pos), shared::proto::sound::ZABUTON, S_BREAK);
    }

}

impl crate::tour::Tour<'_> {
    /// Un tick du zabuton : le feu, la lave ou un coup (la foudre, une explosion, une fleche) le defont ; tous les
    /// cent ticks, il verifie son appui (BlockAttachedEntity.tick, Cushion.tickAtCheckInterval).
    pub(super) fn zabuton_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if m.dead {
            return;
        }
        // L'assise d'un fauteuil, d'un banc : elle s'en va quand on se leve, ou que le meuble n'est plus la.
        if m.pet.variant == ASSISE {
            let dessous = self.srv.world.get(cell(m.pos - Vec3::Y * 0.02)).map(|x| x.0);
            if m.ride.seats.is_empty() || dessous.is_some_and(|b| shared::usa::meubles::siege(b).is_none()) {
                m.dead = true;
                m.hp = 0.0;
                acts.push(Act::Eject(m.id));
            }
            return;
        }
        let c = cell(m.pos + Vec3::Y * 0.1);
        let burning = self.srv.world.get(c).is_some_and(|(b, _)| matches!(b, FIRE | LAVA | blocks::ONIBI));
        let check = (self.srv.world.rt + m.id as u64) % zb::CHECK == 0;
        let fallen = check && (!anchored(&self.srv.world, m.pos) || buried(&self.srv.world, m.pos));
        if m.hp > 0.0 && !burning && !fallen && m.pos.y > shared::terre::sous_tout(self.srv.dim, 64.0) {
            return;
        }
        m.dead = true;
        m.hp = 0.0;
        acts.push(Act::Eject(m.id));
        if self.srv.game.on(shared::gamerules::ENTITY_DROPS) {
            acts.push(Act::Drop(m.pos + Vec3::Y * 0.2, Stack::new(zb::of_color(m.pet.variant), 1)));
        }
        acts.push(Act::Send(ServerMsg::Sound { pos: c, kind: shared::proto::sound::ZABUTON, pitch: S_BREAK }));
    }
}

#[cfg(test)]
mod tests {
    use crate::{Client, Server, Stack};
    use glam::DVec3 as Vec3;
    use shared::blocks::{AIR, PLANKS, STONE};
    use shared::mobs as mk;
    use shared::zabuton as zb;

    /// On le pose sur un dessus, on s'y assied, un coup le defait en objet de sa couleur ; sans appui, il tombe.
    #[test]
    fn sit_on_a_cushion() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, 199, z], STONE, 0);
                for y in 200..204 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 200.0, 2.5]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(zb::of_color(shared::dyes::RED), 2));
        srv.clients.insert(1, cl);
        // Pas sur un flanc.
        assert!(!srv.place_zabuton(1, [8, 199, 5], [9, 199, 5]));
        let id = srv.next_drop;
        assert!(srv.place_zabuton(1, [8, 199, 5], [8, 200, 5]));
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.kind, m.pet.variant, m.pos.y), (mk::ZABUTON, shared::dyes::RED, 200.0));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        // Pas deux au meme endroit.
        assert!(!srv.place_zabuton(1, [8, 199, 5], [8, 200, 5]));
        assert!(srv.zabuton_use(1, id));
        assert_eq!(srv.clients[&1].riding, Some(id));
        srv.zabuton_break(id, true);
        assert_eq!(srv.clients[&1].riding, None);
        assert!(srv.drops.iter().any(|d| d.stack.id == zb::of_color(shared::dyes::RED)));
        // Un autre, sur une planche qu'on retire : il tombe en objet a la verification suivante.
        srv.world.set([3, 199, 3], PLANKS, 0);
        let other = srv.next_drop;
        assert!(srv.place_zabuton(1, [3, 199, 3], [3, 200, 3]));
        srv.world.set([3, 199, 3], AIR, 0);
        srv.world.set([3, 198, 3], AIR, 0);
        let before = srv.drops.len();
        for _ in 0..(zb::CHECK + 2) {
            srv.world.rt += 1;
            srv.tick_mobs();
        }
        assert!(!srv.mobs.iter().any(|m| m.id == other && m.hp > 0.0));
        assert_eq!(srv.drops.len(), before + 1);
        let _ = Vec3::ZERO;
    }
}
