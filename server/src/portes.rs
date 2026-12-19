//! Portes, trappes et portillons (DoorBlock, TrapDoorBlock et FenceGateBlock de Minecraft) : la fusuma, la porte
//! de kura et celle d'akagane, de deux blocs de haut ; l'age-buta, la trappe de kura et celle d'akagane ; le kido
//! de chaque essence de bois. Le bois et l'akagane s'ouvrent a la main, le fer seulement au ki.
use super::*;
use shared::blocks::{self, B};
use shared::signal::add;

impl Server {
    /// Ouvre ou ferme a la main la porte ou la trappe en `pos` ; une porte bascule ses deux moities.
    pub(crate) fn toggle_door(&mut self, pos: [i32; 3], b: B, m: u8) {
        let m = m ^ blocks::DOOR_OPEN;
        self.world.set(pos, b, m);
        if blocks::shape(b) == blocks::Shape::Door {
            let other = add(pos, if m & blocks::DOOR_UPPER != 0 { [0, -1, 0] } else { [0, 1, 0] });
            if let Some((ob, om)) = self.world.get(other).filter(|(ob, om)| *ob == b && (om ^ m) & blocks::DOOR_UPPER != 0) {
                self.world.set(other, ob, (om & !blocks::DOOR_OPEN) | (m & blocks::DOOR_OPEN));
            }
        }
        self.door_sound(pos, b, m & blocks::DOOR_OPEN != 0);
    }

    /// Ouvre ou ferme a la main le kido en `pos`. Il s'ouvre en s'eloignant de qui le pousse : s'il lui faisait
    /// face, il se retourne d'abord (FenceGateBlock.useWithoutItem).
    pub(crate) fn toggle_gate(&mut self, id: u32, pos: [i32; 3], b: B, m: u8) {
        let mut m = m ^ blocks::DOOR_OPEN;
        if m & blocks::DOOR_OPEN != 0 {
            let look = self.clients.get(&id).map_or([0.0, 0.0, 1.0], |c| [c.yaw.sin(), 0.0, c.yaw.cos()]);
            let dir = shared::signal::index4(look);
            if blocks::facing_of(m) == shared::signal::neg(shared::signal::DIRS4[dir as usize]) {
                m = (m & !(3 << blocks::DOOR_FACING)) | dir << blocks::DOOR_FACING;
            }
        }
        self.world.set(pos, b, m);
        self.door_sound(pos, b, m & blocks::DOOR_OPEN != 0);
    }

    /// Le bruit d'une porte, d'une trappe ou d'un kido qui s'ouvre ou se ferme (bit 0 ouvert, bits 1 et 2 la
    /// matiere, bit 3 une trappe, bit 4 un kido).
    pub(crate) fn door_sound(&mut self, pos: [i32; 3], b: B, open: bool) {
        self.vibrate_at(pos, if open { shared::sasayaki::OPEN } else { shared::sasayaki::CLOSE }, None);
        let matter = match b {
            blocks::IRON_DOOR | blocks::IRON_TRAPDOOR => 1,
            _ if shared::copper::of(b).is_some() => 2,
            _ => 0,
        };
        let kind = match blocks::shape(b) {
            blocks::Shape::Trapdoor => 8,
            blocks::Shape::Gate => 16,
            _ => 0,
        };
        self.sound(pos, shared::proto::sound::DOOR, (open as u8) | matter << 1 | kind);
    }

    /// La charniere d'une porte posee en `cell`, regardant vers `f` (DoorBlock.getHinge) : du cote ou il y a le
    /// plus de blocs pleins (en bas et en haut) ; sinon contre une porte voisine, pour faire une porte double ;
    /// sinon du cote du point vise `click` (dans la case). Vrai pour la charniere a droite.
    pub(crate) fn door_hinge(&self, cell: [i32; 3], f: [i32; 3], click: [f64; 3]) -> bool {
        let full = |p: [i32; 3]| self.world.get(p).is_some_and(|(b, m)| blocks::full_block(b, m));
        let door = |p: [i32; 3]| self.world.get(p).is_some_and(|(b, m)| blocks::shape(b) == blocks::Shape::Door && m & blocks::DOOR_UPPER == 0);
        let up = add(cell, [0, 1, 0]);
        let (l, r) = (blocks::counter_clockwise(f), blocks::clockwise(f));
        let balance = full(add(cell, r)) as i32 + full(add(up, r)) as i32 - full(add(cell, l)) as i32 - full(add(up, l)) as i32;
        let (dl, dr) = (door(add(cell, l)), door(add(cell, r)));
        if (dl && !dr) || balance > 0 {
            return true;
        }
        if (dr && !dl) || balance < 0 {
            return false;
        }
        let (sx, sz) = (f[0], f[2]);
        let left = (sx >= 0 || click[2] >= 0.5) && (sx <= 0 || click[2] <= 0.5) && (sz >= 0 || click[0] <= 0.5) && (sz <= 0 || click[0] >= 0.5);
        !left
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;
    use std::sync::mpsc::{self, Receiver};

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    /// Un joueur au sud du point `c`, qui regarde vers le nord (-z), un peu vers le bas.
    fn player(srv: &mut Server, c: [i32; 3]) -> (u32, Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 3.5]);
        cl.ready = true;
        cl.name = "Test".into();
        cl.yaw = std::f64::consts::PI;
        cl.pitch = -0.4;
        srv.clients.insert(1, cl);
        (1, rx)
    }

    fn give(srv: &mut Server, id: u32, item: B) {
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(item as shared::items::Id, 8));
    }

    /// La porte se pose sur deux cases, tournee comme le joueur, la charniere du cote du point vise ou du mur ;
    /// la main l'ouvre (ses deux moities), casser le haut rend la porte et emporte le bas.
    #[test]
    fn doors_have_two_halves_and_a_hinge() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, c);
        let floor = [c[0], c[1], c[2]];
        let low = [c[0], c[1] + 1, c[2]];
        let high = [c[0], c[1] + 2, c[2]];
        give(&mut srv, id, DOOR);
        // Vise a gauche du milieu (x < 0,5) en regardant vers -z : charniere a gauche.
        srv.clients.get_mut(&id).unwrap().hit = [0.2, 1.0, 0.5];
        srv.use_item(id, Some((floor, low)));
        let f = 3 << DOOR_FACING;
        assert_eq!(srv.world.get(low), Some((DOOR, f)));
        assert_eq!(srv.world.get(high), Some((DOOR, f | DOOR_UPPER)));
        // Fermee, son panneau est au sud de la case ; on ne passe pas, les chemins non plus.
        assert_eq!(blocks::boxes(DOOR, f, true, |_, _| AIR), vec![[0.0, 0.0, 0.8125, 1.0, 1.0, 1.0]]);
        // La main l'ouvre : les deux moities, le panneau tourne vers la charniere (a l'ouest, -x).
        srv.use_item(id, Some((high, [high[0], high[1], high[2] + 1])));
        assert_eq!(srv.world.get(low), Some((DOOR, f | DOOR_OPEN)));
        assert_eq!(srv.world.get(high), Some((DOOR, f | DOOR_OPEN | DOOR_UPPER)));
        assert_eq!(blocks::door_side(f | DOOR_OPEN), [1, 0, 0]);
        // Casser le haut : la porte tombe une fois, le bas part avec.
        srv.break_block(high, true);
        srv.tick_updates();
        assert_eq!(srv.world.get(low).map(|x| x.0), Some(AIR));
        let drops: Vec<shared::items::Id> = srv.drops.iter().map(|d| d.stack.id).collect();
        assert_eq!(drops, vec![DOOR as shared::items::Id]);
        // Un bloc plein a droite (a l'est, +x) : la charniere passe a droite, quel que soit le point vise.
        srv.world.set([low[0] + 1, low[1], low[2]], STONE, 0);
        srv.world.set([high[0] + 1, high[1], high[2]], STONE, 0);
        srv.use_item(id, Some((floor, low)));
        assert_eq!(srv.world.get(low), Some((DOOR, f | DOOR_HINGE)));
        // Une moitie basse sans appui casse et se ramasse ; la haute la suit.
        srv.world.set(floor, AIR, 0);
        srv.tick_updates();
        srv.tick_updates();
        assert_eq!(srv.world.get(low).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.get(high).map(|x| x.0), Some(AIR));
        // Pas de porte sans deux cases libres.
        srv.world.set(floor, STONE, 0);
        srv.world.set(high, STONE, 0);
        srv.use_item(id, Some((floor, low)));
        assert_eq!(srv.world.get(low).map(|x| x.0), Some(AIR));
    }

    /// La porte de kura ne s'ouvre qu'au ki, qui la trouve par l'une ou l'autre moitie.
    #[test]
    fn iron_doors_open_with_ki_only() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, c);
        let floor = [c[0], c[1], c[2]];
        let low = [c[0], c[1] + 1, c[2]];
        let high = [c[0], c[1] + 2, c[2]];
        give(&mut srv, id, IRON_DOOR);
        srv.use_item(id, Some((floor, low)));
        let f = 3 << DOOR_FACING;
        assert_eq!(srv.world.get(low), Some((IRON_DOOR, f)));
        // La main n'y fait rien (elle pose plutot ce qu'elle tient, ici rien de posable).
        srv.clients.get_mut(&id).unwrap().inv[0] = None;
        srv.use_item(id, Some((low, [low[0], low[1], low[2] + 1])));
        assert_eq!(srv.world.get(low), Some((IRON_DOOR, f)));
        // Un bloc de reiseki contre la moitie haute ouvre les deux.
        let block = [high[0] + 1, high[1], high[2]];
        srv.world.set(block, blocks::VOLT_BLOCK, 0);
        srv.evaluate(srv.world.rt);
        assert_eq!(srv.world.get(low).map(|x| x.1 & 3), Some(DOOR_OPEN | DOOR_POWERED));
        assert_eq!(srv.world.get(high).map(|x| x.1 & 3), Some(DOOR_OPEN | DOOR_POWERED));
        srv.world.set(block, AIR, 0);
        srv.evaluate(srv.world.rt);
        assert_eq!(srv.world.get(low), Some((IRON_DOOR, f)));
        assert_eq!(srv.world.get(high), Some((IRON_DOOR, f | DOOR_UPPER)));
    }

    /// La trappe : contre un cote, adossee, en haut ou en bas selon le point vise ; sur le sol, en bas, tournee
    /// vers le joueur ; la main l'ouvre (le bois), le panneau se dresse contre son appui.
    #[test]
    fn trapdoors_follow_the_click() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, c);
        let wall = [c[0], c[1] + 1, c[2]];
        srv.world.set(wall, STONE, 0);
        let front = [wall[0], wall[1], wall[2] + 1];
        give(&mut srv, id, TRAPDOOR);
        srv.clients.get_mut(&id).unwrap().hit = [0.5, 0.8, 1.0];
        srv.use_item(id, Some((wall, front)));
        // Face +z cliquee, en haut.
        assert_eq!(srv.world.get(front), Some((TRAPDOOR, 2 << DOOR_FACING | DOOR_HINGE)));
        assert_eq!(blocks::boxes(TRAPDOOR, 2 << DOOR_FACING | DOOR_HINGE, true, |_, _| AIR), vec![[0.0, 0.8125, 0.0, 1.0, 1.0, 1.0]]);
        srv.use_item(id, Some((front, [front[0], front[1], front[2] + 1])));
        let open = 2 << DOOR_FACING | DOOR_HINGE | DOOR_OPEN;
        assert_eq!(srv.world.get(front), Some((TRAPDOOR, open)));
        // Ouverte, elle se plaque contre le mur (au nord de sa case).
        assert_eq!(blocks::boxes(TRAPDOOR, open, true, |_, _| AIR), vec![[0.0, 0.0, 0.0, 1.0, 1.0, 0.1875]]);
        // Sur le sol : en bas, tournee vers le joueur (il regarde vers -z, elle vers +z).
        let floor = [c[0] + 2, c[1], c[2]];
        let on = [floor[0], floor[1] + 1, floor[2]];
        srv.clients.get_mut(&id).unwrap().hit = [0.5, 1.0, 0.5];
        srv.use_item(id, Some((floor, on)));
        assert_eq!(srv.world.get(on), Some((TRAPDOOR, 2 << DOOR_FACING)));
        // La trappe de kura reste fermee sous la main.
        srv.world.set(on, IRON_TRAPDOOR, 2 << DOOR_FACING);
        srv.clients.get_mut(&id).unwrap().inv[0] = None;
        srv.use_item(id, Some((on, [on[0], on[1] + 1, on[2]])));
        assert_eq!(srv.world.get(on), Some((IRON_TRAPDOOR, 2 << DOOR_FACING)));
    }

    /// D6c : le kido (le portillon) se pose dans le sens du regard ; la main l'ouvre en l'eloignant de qui le pousse
    /// (il se retourne s'il lui faisait face) ; le ki l'ouvre et le referme comme une porte, et laisse la main au
    /// joueur entre-temps ; casse, il se ramasse.
    #[test]
    fn gates_open_away_from_the_hand_and_obey_ki() {
        use shared::woods;
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, c);
        let gate = woods::gate(woods::SUGI);
        let floor = [c[0], c[1], c[2]];
        let at = [c[0], c[1] + 1, c[2]];
        let front = [at[0], at[1], at[2] + 1];
        give(&mut srv, id, gate);
        // Le joueur regarde vers le nord (-z, sens 3) : le kido se pose dans ce sens, ferme, en travers du chemin.
        srv.use_item(id, Some((floor, at)));
        let (north, south) = (3 << DOOR_FACING, 2 << DOOR_FACING);
        assert_eq!(srv.world.get(at), Some((gate, north)));
        assert_eq!(blocks::boxes(gate, north, true, |_, _| AIR), vec![[0.0, 0.0, 0.375, 1.0, 1.5, 0.625]]);
        // La main l'ouvre, vers le nord, loin du joueur ; ouvert, il n'arrete plus rien. Puis elle le referme.
        let _ = rx.try_iter().count();
        srv.use_item(id, Some((at, front)));
        assert_eq!(srv.world.get(at), Some((gate, north | DOOR_OPEN)));
        assert!(!blocks::solid(gate, north | DOOR_OPEN) && blocks::boxes(gate, north | DOOR_OPEN, true, |_, _| AIR).is_empty());
        srv.use_item(id, Some((at, front)));
        assert_eq!(srv.world.get(at), Some((gate, north)));
        // Deux bruits de kido, ouvert puis ferme : le bit 4 les distingue de ceux des portes.
        let heard: Vec<u8> = rx.try_iter().filter_map(|m| if let ServerMsg::Sound { kind: shared::proto::sound::DOOR, pitch, .. } = m { Some(pitch) } else { None }).collect();
        assert_eq!(heard, vec![17, 16], "ouvert puis ferme");
        // Tourne vers le joueur (vers le sud), il se retourne en s'ouvrant : toujours loin de qui le pousse.
        srv.world.set(at, gate, south);
        srv.use_item(id, Some((at, front)));
        assert_eq!(srv.world.get(at), Some((gate, north | DOOR_OPEN)));
        // En long (vers l'est), il garde son sens.
        srv.world.set(at, gate, 0);
        srv.use_item(id, Some((at, front)));
        assert_eq!(srv.world.get(at), Some((gate, DOOR_OPEN)));
        // Le ki : un bloc de reiseki a cote l'ouvre, et il s'en souvient.
        srv.world.set(at, gate, north);
        let block = [at[0] + 1, at[1], at[2]];
        srv.world.set(block, blocks::VOLT_BLOCK, 0);
        srv.evaluate(srv.world.rt);
        assert_eq!(srv.world.get(at), Some((gate, north | DOOR_OPEN | DOOR_POWERED)));
        // La main le referme entre-temps : le ki, qui n'a pas change, ne le rouvre pas.
        srv.use_item(id, Some((at, front)));
        srv.evaluate(srv.world.rt);
        assert_eq!(srv.world.get(at), Some((gate, north | DOOR_POWERED)));
        // Le ki parti, il reste ferme et oublie ; revenu, il s'ouvre.
        srv.world.set(block, AIR, 0);
        srv.evaluate(srv.world.rt);
        assert_eq!(srv.world.get(at), Some((gate, north)));
        srv.world.set(block, blocks::VOLT_BLOCK, 0);
        srv.evaluate(srv.world.rt);
        assert_eq!(srv.world.get(at), Some((gate, north | DOOR_OPEN | DOOR_POWERED)));
        // Pose contre le ki, il est ouvert d'emblee.
        let (floor2, at2) = ([c[0] + 2, c[1], c[2]], [c[0] + 2, c[1] + 1, c[2]]);
        srv.use_item(id, Some((floor2, at2)));
        assert_eq!(srv.world.get(at2), Some((gate, north | DOOR_OPEN | DOOR_POWERED)));
        // Casse, il se ramasse.
        srv.break_block(at, true);
        srv.tick_updates();
        assert_eq!(srv.world.get(at).map(|x| x.0), Some(AIR));
        assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<shared::items::Id>>(), vec![gate]);
    }

    /// D6c : la menuiserie de chaque essence se pose comme celle de hinoki : le demi-plancher en bas ou en haut,
    /// deux qui se completent ; les marches le cote haut vers le regard ; le kakine tient la laisse comme la
    /// palissade.
    #[test]
    fn each_wood_builds_like_hinoki() {
        use shared::woods;
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, c);
        let floor = [c[0], c[1], c[2]];
        let at = [c[0], c[1] + 1, c[2]];
        for e in 0..woods::COUNT {
            let (slab, stairs, fence) = (woods::slab(e), woods::stairs(e), woods::fence(e));
            // Le demi-plancher : sur le sol, en bas ; un second sur le premier le complete.
            give(&mut srv, id, slab);
            srv.clients.get_mut(&id).unwrap().hit = [0.5, 1.0, 0.5];
            srv.use_item(id, Some((floor, at)));
            assert_eq!(srv.world.get(at), Some((slab, 0)), "{}", shared::items::name(slab));
            srv.use_item(id, Some((at, [at[0], at[1] + 1, at[2]])));
            assert_eq!(srv.world.get(at), Some((slab, 2)));
            // Casse, le bloc plein rend ses deux moities.
            srv.break_block(at, true);
            srv.tick_updates();
            assert_eq!(srv.drops.iter().map(|d| (d.stack.id, d.stack.n)).collect::<Vec<_>>(), vec![(slab, 2)]);
            srv.drops.clear();
            // Les marches : le cote haut vers le nord, ou regarde le joueur.
            give(&mut srv, id, stairs);
            srv.use_item(id, Some((floor, at)));
            assert_eq!(srv.world.get(at), Some((stairs, 3)), "{}", shared::items::name(stairs));
            srv.world.set(at, AIR, 0);
            // Le kakine : pose, il se casse a la hache comme ses planches et se ramasse.
            give(&mut srv, id, fence);
            srv.use_item(id, Some((floor, at)));
            assert_eq!(srv.world.get(at), Some((fence, 0)), "{}", shared::items::name(fence));
            assert_eq!(shared::items::hardness(fence), shared::items::hardness(woods::planks(e)));
            srv.break_block(at, true);
            srv.tick_updates();
            assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<shared::items::Id>>(), vec![fence]);
            srv.drops.clear();
            // La fusuma de l'essence : deux moities, la main l'ouvre, et cassee par le haut elle se rend une fois.
            let (door, trap) = (woods::door(e), woods::trapdoor(e));
            let high = [at[0], at[1] + 1, at[2]];
            give(&mut srv, id, door);
            srv.clients.get_mut(&id).unwrap().hit = [0.2, 1.0, 0.5];
            srv.use_item(id, Some((floor, at)));
            let f = 3 << DOOR_FACING;
            assert_eq!((srv.world.get(at), srv.world.get(high)), (Some((door, f)), Some((door, f | DOOR_UPPER))), "{}", shared::items::name(door));
            srv.use_item(id, Some((high, [high[0], high[1], high[2] + 1])));
            assert_eq!((srv.world.get(at), srv.world.get(high)), (Some((door, f | DOOR_OPEN)), Some((door, f | DOOR_OPEN | DOOR_UPPER))));
            srv.break_block(high, true);
            srv.tick_updates();
            assert_eq!(srv.world.get(at).map(|x| x.0), Some(AIR));
            assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<shared::items::Id>>(), vec![door]);
            srv.drops.clear();
            // Son age-buta : posee sur le sol, en bas de la case ; la main la dresse, le ki aussi.
            give(&mut srv, id, trap);
            srv.clients.get_mut(&id).unwrap().hit = [0.5, 1.0, 0.5];
            srv.use_item(id, Some((floor, at)));
            let shut = srv.world.get(at).expect("la trappe est posee");
            assert_eq!((shut.0, shut.1 & (DOOR_OPEN | DOOR_HINGE)), (trap, 0), "{}", shared::items::name(trap));
            srv.use_item(id, Some((at, [at[0], at[1] + 1, at[2]])));
            assert_eq!(srv.world.get(at), Some((trap, shut.1 | DOOR_OPEN)));
            srv.world.set(at, AIR, 0);
            srv.drops.clear();
        }
    }

    /// Un demi-bloc pose contre le haut d'un cote se met en haut ; dans la case d'un demi-bloc pareil, il le
    /// complete.
    #[test]
    fn slabs_follow_the_click() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, c);
        let wall = [c[0], c[1] + 1, c[2]];
        srv.world.set(wall, STONE, 0);
        let front = [wall[0], wall[1], wall[2] + 1];
        give(&mut srv, id, STONE_SLAB);
        srv.clients.get_mut(&id).unwrap().hit = [0.5, 0.7, 1.0];
        srv.use_item(id, Some((wall, front)));
        assert_eq!(srv.world.get(front), Some((STONE_SLAB, 1)));
        // Encore contre le meme cote : la case tient deja un demi-bloc, il devient plein.
        srv.clients.get_mut(&id).unwrap().hit = [0.5, 0.2, 1.0];
        srv.use_item(id, Some((wall, front)));
        assert_eq!(srv.world.get(front), Some((STONE_SLAB, 2)));
    }

    /// Une ancienne sauvegarde : deux blocs de fusuma l'un sur l'autre, dans un mur est-ouest, deviennent une
    /// porte a deux moities tournee vers le sud ; une porte seule prend sa moitie haute.
    #[test]
    fn legacy_doors_are_mended() {
        let mut ch = shared::chunk::Chunk::new();
        for x in 3..=7 {
            for y in 1..=2 {
                ch.set(x, y, 5, PLANKS);
            }
        }
        ch.set(5, 1, 5, DOOR);
        ch.set(5, 2, 5, DOOR);
        ch.set(9, 1, 9, IRON_DOOR);
        ch.m[shared::chunk::idx(9, 1, 9)] = DOOR_OPEN;
        assert!(ch.mend_doors());
        let at = |x, y, z| (ch.get(x, y, z), ch.m[shared::chunk::idx(x, y, z)]);
        assert_eq!(at(5, 1, 5), (DOOR, 2 << DOOR_FACING));
        assert_eq!(at(5, 2, 5), (DOOR, 2 << DOOR_FACING | DOOR_UPPER));
        assert_eq!(at(9, 1, 9), (IRON_DOOR, 2 << DOOR_FACING | DOOR_OPEN));
        assert_eq!(at(9, 2, 9), (IRON_DOOR, 2 << DOOR_FACING | DOOR_OPEN | DOOR_UPPER));
        // Deja au bon format : rien ne change.
        assert!(!ch.mend_doors());
    }
}
