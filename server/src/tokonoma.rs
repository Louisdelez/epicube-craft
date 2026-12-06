//! La tokonoma cote serveur (D16d ; les regles dans `shared::tokonoma`) : y poser un objet, le tourner, le faire
//! tomber d'un coup.
use super::*;
use shared::blocks::B;
use shared::tokonoma::{self, HOTARU, TOKONOMA};

/// Les sons de la tokonoma (`sound::TOKONOMA`) : un objet pose, tourne, retire.
pub(crate) const S_PUT: u8 = 0;
pub(crate) const S_TURN: u8 = 1;
pub(crate) const S_POP: u8 = 2;

impl Server {
    /// L'objet expose dans la tokonoma en `pos`.
    pub(crate) fn tokonoma_item(&self, pos: [i32; 3]) -> Option<Stack> {
        match self.world.chests.get(&pos) {
            Some(s) => s.first().copied().flatten(),
            // Une tokonoma garnie par la generation (la robe du navire celeste) : son objet n'est que dans la parure.
            None => match self.world.art(pos) & 0xFFFF {
                0 => None,
                a => Some(Stack::new(a as shared::items::Id, 1)),
            },
        }
    }

    fn tokonoma_set(&mut self, pos: [i32; 3], st: Option<Stack>) {
        self.world.chests.insert(pos, vec![st]);
        // G24 : un ezu dessine garde aussi le numero de sa carte, plus un (au-dessus des 16 bits de l'objet) : on la
        // voit.
        self.world.set_art(pos, st.map_or(0, |s| s.id as u64 | if s.id == shared::items::EZU { ((s.art & 0xFFFF_FFFF) + 1) << 16 } else { 0 }));
        self.cont_dirty.insert(pos);
    }

    /// Un clic droit sur une tokonoma (ItemFrame.interact) : vide, un exemplaire de l'objet tenu y va (en creatif,
    /// il reste en main) ; garnie, l'objet tourne d'un huitieme. Faux si l'on n'y peut rien (main vide, vide).
    pub(crate) fn tokonoma_use(&mut self, id: u32, pos: [i32; 3], b: B, m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if !shared::rules::builds(c.mode) {
            return false;
        }
        let (held, creative) = (c.inv[c.sel], c.mode == shared::rules::CREATIVE);
        if self.tokonoma_item(pos).is_some() {
            self.world.set(pos, b, tokonoma::turned(m));
            self.cont_dirty.insert(pos);
            self.sound(pos, shared::proto::sound::TOKONOMA, S_TURN);
            return true;
        }
        let Some(st) = held else { return false };
        self.tokonoma_set(pos, Some(Stack { n: 1, ..st }));
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
        }
        self.sound(pos, shared::proto::sound::TOKONOMA, S_PUT);
        true
    }

    /// Une tokonoma garnie frappee (ItemFrame.hurt, dropItem) : son objet tombe devant elle (en creatif, il
    /// disparait) ; elle reste. Faux si elle est vide : elle se decroche alors comme un bloc.
    pub(crate) fn tokonoma_hit(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(st) = self.tokonoma_item(pos) else { return false };
        let creative = self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE);
        self.tokonoma_set(pos, None);
        if !creative && self.game.on(shared::gamerules::ENTITY_DROPS) {
            let c = tokonoma::item_center(m);
            let at = Vec3::new(pos[0] as f64 + c[0] as f64, pos[1] as f64 + c[1] as f64, pos[2] as f64 + c[2] as f64);
            let d = tokonoma::face(m);
            self.spawn_drop(at + Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64) * 0.15, Vec3::ZERO, st, 0.4);
        }
        self.sound(pos, shared::proto::sound::TOKONOMA, S_POP);
        true
    }

    /// EPICUBE_DEMO=tokonoma : un mur de tokonoma garnies (des objets, des blocs, tournes), une hotaru-tokonoma
    /// dans l'ombre d'un auvent, et deux posees au sol et au plafond.
    pub(crate) fn demo_tokonoma(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=10 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], if z == 6 && dy < 5 { blocks::PLANKS } else { AIR }, 0);
                }
            }
        }
        let goods: [(items::Id, u8); 10] = [
            (items::tool_id(items::SWORD, 3), 0),
            (items::tool_id(items::SWORD, 3), 1),
            (items::APPLE, 0),
            (items::YUMI, 7),
            (blocks::BOOKSHELF as items::Id, 0),
            (items::DIAMOND, 0),
            (items::tool_id(items::PICK, 2), 2),
            (shared::dokuro::ONI as items::Id, 0),
            (items::BOWL, 0),
            (blocks::GLASS as items::Id, 0),
        ];
        for (k, (id, turn)) in goods.iter().enumerate() {
            let p = [o[0] - 4 + (k as i32 % 5) * 2, o[1] + 1 + 2 * (k as i32 / 5), o[2] + 5];
            let b = if k == 9 { HOTARU } else { TOKONOMA };
            self.world.set(p, b, tokonoma::meta([0, 0, -1], *turn));
            self.tokonoma_set(p, Some(Stack::new(*id, 1)));
        }
        // Au sol, une vide et une garnie.
        self.world.set([o[0] - 1, o[1], o[2] + 3], TOKONOMA, tokonoma::meta([0, 1, 0], 0));
        self.world.set([o[0] + 1, o[1], o[2] + 3], HOTARU, tokonoma::meta([0, 1, 0], 1));
        self.tokonoma_set([o[0] + 1, o[1], o[2] + 3], Some(Stack::new(items::GLOW_INK, 1)));
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16d : poser, tourner, faire tomber l'objet, decrocher ; la balance derriere le mur ; l'appui retire.
    #[test]
    fn the_tokonoma_holds_turns_and_drops() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                for yy in y - 1..y + 6 {
                    srv.world.set([x, yy, z], if yy == y - 1 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        // Un mur en (5, y, 5) ; la tokonoma a l'ouest de ce mur, qui regarde vers -x.
        let wall = [5, y, 5];
        srv.world.set(wall, blocks::STONE, 0);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [2.5, y as f64, 5.5]);
        c.ready = true;
        c.yaw = std::f64::consts::FRAC_PI_2;
        c.inv[0] = Some(Stack::new(TOKONOMA as items::Id, 2));
        c.inv[1] = Some(Stack::new(items::APPLE, 5));
        c.sel = 0;
        srv.clients.insert(1, c);
        assert!(srv.place(1, wall, [4, y, 5]));
        let spot = [4, y, 5];
        let (b, m) = srv.world.get(spot).unwrap();
        assert_eq!((b, tokonoma::face(m)), (TOKONOMA, [-1, 0, 0]));
        // Main vide... non : une pomme ; elle y va, une seule.
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(srv.tokonoma_use(1, spot, b, m));
        assert_eq!(srv.tokonoma_item(spot).map(|s| (s.id, s.n)), Some((items::APPLE, 1)));
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(4));
        assert_eq!(srv.world.art(spot), items::APPLE as u64);
        // Garnie, elle tourne ; huit tours la ramenent.
        for k in 1..=9u8 {
            let (b, m) = srv.world.get(spot).unwrap();
            assert!(srv.tokonoma_use(1, spot, b, m));
            assert_eq!(tokonoma::turn(srv.world.get(spot).unwrap().1), k % 8);
        }
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(4), "tourner ne prend rien");
        // Une balance a l'est du mur, son entree vers l'ouest : elle lit 2 (le tour 1).
        let (_, m) = srv.world.get(spot).unwrap();
        let comp = [6, y, 5];
        srv.world.set(comp, blocks::COMPARATOR, shared::signal::index4([-1.0, 0.0, 0.0]) as u8);
        let f = shared::signal::facing4(srv.world.get(comp).unwrap().1);
        if shared::signal::add(comp, shared::signal::neg(f)) == wall {
            assert_eq!(srv.comparator_inputs(comp, srv.world.get(comp).unwrap().1).0, tokonoma::signal(true, m));
        } else {
            srv.world.set(comp, blocks::COMPARATOR, shared::signal::index4([1.0, 0.0, 0.0]) as u8);
            assert_eq!(srv.comparator_inputs(comp, srv.world.get(comp).unwrap().1).0, tokonoma::signal(true, m));
        }
        // Frappee : la pomme tombe, la tokonoma reste ; frappee vide, elle se decroche.
        let before = srv.drops.len();
        srv.on_msg(1, ClientMsg::Dig { pos: spot });
        assert_eq!(srv.world.get(spot).map(|x| x.0), Some(TOKONOMA));
        assert!(srv.tokonoma_item(spot).is_none());
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == items::APPLE));
        assert_eq!(srv.world.art(spot), 0);
        // L'appui retire : elle tombe avec son objet.
        let (b, m) = srv.world.get(spot).unwrap();
        assert!(srv.tokonoma_use(1, spot, b, m));
        srv.world.set(wall, AIR, 0);
        srv.run_updates(4);
        assert_eq!(srv.world.get(spot).map(|x| x.0), Some(AIR));
        assert!(srv.drops.iter().any(|d| d.stack.id == TOKONOMA as items::Id));
        assert!(srv.drops.iter().filter(|d| d.stack.id == items::APPLE).count() >= 2);
    }
}
