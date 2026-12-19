//! G22 : les portes que poussent le villageois, le karakuri et le peuple sanglier (InteractWithDoor de Minecraft
//! 26.3) : la porte fermee de la case ou il est, ou de la prochaine case de son chemin, il l'ouvre (le bois et
//! l'akagane, pas le fer) et s'en souvient ; une porte retenue qu'il a passee, il la referme, sauf si un autre de
//! son espece, a 2 blocs, est en train de la passer ; a 3 blocs ou plus, il l'oublie.
use super::*;

/// Ceux qui ouvrent les portes (setCanOpenDoors et InteractWithDoor).
pub(crate) fn opener(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::VILLAGER | mk::KARAKURI) || mk::piglin_kind(kind)
}

/// Une porte qu'une creature peut pousser (MOB_INTERACTABLE_DOORS) : le bois et l'akagane.
pub(crate) fn pushable(b: B) -> bool {
    blocks::shape(b) == blocks::Shape::Door && b != blocks::IRON_DOOR
}

/// La moitie basse de la porte poussable en `c` (ou juste au-dessus des pieds), s'il y en a une.
fn door_at(world: &World, c: [i32; 3]) -> Option<([i32; 3], B, u8)> {
    for p in [c, [c[0], c[1] + 1, c[2]]] {
        if let Some((b, m)) = world.get(p).filter(|(b, _)| pushable(*b)) {
            let low = if m & blocks::DOOR_UPPER != 0 { [p[0], p[1] - 1, p[2]] } else { p };
            return world.get(low).filter(|(lb, _)| *lb == b).map(|(lb, lm)| (low, lb, lm));
        }
    }
    None
}

impl crate::tour::Tour<'_> {
    /// Un tick de portes pour qui les ouvre.
    pub(crate) fn door_open_step(&mut self, m: &mut Mob) {
        if !opener(m.kind) || m.hp <= 0.0 {
            m.doors.clear();
            return;
        }
        let from = cell(m.pos);
        let to = m.path.first().map(|p| cell(*p));
        let mut here = Vec::new();
        for c in std::iter::once(from).chain(to) {
            if let Some((low, b, bm)) = door_at(&self.srv.world, c) {
                here.push(low);
                if bm & blocks::DOOR_OPEN == 0 {
                    self.toggle_door(low, b, bm);
                }
                if !m.doors.contains(&low) {
                    m.doors.push(low);
                }
            }
        }
        // Le corps encore dans l'embrasure : refermer maintenant le repousserait d'ou il vient.
        let (hw, _) = m.dims();
        let at = m.pos;
        let dedans = |d: [i32; 3]| (d[0] as f64) < at.x + hw && at.x - hw < d[0] as f64 + 1.0 && (d[2] as f64) < at.z + hw && at.z - hw < d[2] as f64 + 1.0 && (at.y - d[1] as f64).abs() < 2.0;
        let center = |p: [i32; 3]| Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        let doors = std::mem::take(&mut m.doors);
        for d in doors {
            if here.contains(&d) || dedans(d) {
                m.doors.push(d);
                continue;
            }
            if center(d).distance(m.pos) >= 3.0 {
                continue;
            }
            let Some((b, bm)) = self.srv.world.get(d).filter(|(b, _)| pushable(*b)) else { continue };
            if bm & blocks::DOOR_OPEN == 0 {
                continue;
            }
            // Un autre de son espece y passe : il la laisse ouverte.
            let passing = self.srv.mobs.iter().any(|o| {
                o.id != m.id && o.kind == m.kind && center(d).distance(o.pos) < 2.0 && {
                    let (oc, on) = (cell(o.pos), o.path.first().map(|p| cell(*p)));
                    door_at(&self.srv.world, oc).is_some_and(|x| x.0 == d) || on.and_then(|n| door_at(&self.srv.world, n)).is_some_and(|x| x.0 == d)
                }
            });
            if !passing {
                self.toggle_door(d, b, bm);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    /// G22 : le karakuri ouvre la porte de bois de son chemin, la passe, puis la referme ; pas la porte de fer.
    #[test]
    fn openers_open_and_close_doors() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = ground(&mut srv) as i32;
        // Un mur en x = 5 avec une porte en (5, y, 0).
        for z in -6..=6 {
            for dy in 0..3 {
                srv.world.set([5, y + dy, z], STONE, 0);
            }
        }
        srv.world.set([5, y, 0], blocks::DOOR, 0);
        srv.world.set([5, y + 1, 0], blocks::DOOR, blocks::DOOR_UPPER);
        assert!(opener(mk::KARAKURI) && opener(mk::VILLAGER) && !opener(mk::ZOMBIE));
        assert!(pushable(blocks::DOOR) && !pushable(blocks::IRON_DOOR));
        let id = srv.next_drop;
        srv.spawn_mob(mk::KARAKURI, Vec3::new(4.5, y as f64, 0.5), 0.0, 12.0);
        let k = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut m = srv.mobs.remove(k);
        m.path = vec![Vec3::new(5.5, y as f64, 0.5), Vec3::new(6.5, y as f64, 0.5)];
        srv.en_tour(0, |t| t.door_open_step(&mut m));
        assert!(srv.world.get([5, y, 0]).unwrap().1 & blocks::DOOR_OPEN != 0, "ouverte");
        assert_eq!(m.doors, vec![[5, y, 0]]);
        // Passee : il la referme derriere lui.
        m.pos = Vec3::new(6.5, y as f64, 0.5);
        m.path = vec![Vec3::new(7.5, y as f64, 0.5)];
        srv.en_tour(0, |t| t.door_open_step(&mut m));
        assert!(srv.world.get([5, y, 0]).unwrap().1 & blocks::DOOR_OPEN == 0, "refermee");
        assert!(m.doors.is_empty());
        // La porte de fer lui resiste.
        srv.world.set([5, y, 0], blocks::IRON_DOOR, 0);
        srv.world.set([5, y + 1, 0], blocks::IRON_DOOR, blocks::DOOR_UPPER);
        m.pos = Vec3::new(4.5, y as f64, 0.5);
        m.path = vec![Vec3::new(5.5, y as f64, 0.5)];
        srv.en_tour(0, |t| t.door_open_step(&mut m));
        assert!(srv.world.get([5, y, 0]).unwrap().1 & blocks::DOOR_OPEN == 0);
    }
}
