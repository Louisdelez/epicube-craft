//! Le rangement (voir `shared::kura`) : le tansu double, qui montre les cases de ses deux moities, et le taru, qui
//! s'ouvre sous un bloc et montre son couvercle ouvert tant qu'on y regarde.
use super::*;
use shared::blocks::{is_chest, TARU};
use shared::kura;

/// Les cases que montre le rangement en `p`, dans l'ordre : les deux moities d'un tansu double (celle de gauche
/// d'abord, vue de face), sinon lui seul.
pub(crate) fn chest_parts(world: &World, p: [i32; 3]) -> Vec<[i32; 3]> {
    match world.get(p) {
        Some((b, m)) if is_chest(b) => kura::parts(b, m, p, &|q| world.get(q).unwrap_or((AIR, 0))),
        _ => vec![p],
    }
}

/// La case `i` de ce que montre le rangement en `p` : dans la premiere moitie, puis dans la seconde.
pub(crate) fn part_slot(world: &mut World, p: [i32; 3], i: usize) -> Option<&mut Slot> {
    let parts = chest_parts(world, p);
    if parts.len() == 2 {
        let (q, k) = if i < 27 { (parts[0], i) } else { (parts[1], i - 27) };
        world.chests.get_mut(&q).and_then(|v| v.get_mut(k))
    } else {
        world.chests.get_mut(&p).and_then(|v| v.get_mut(i))
    }
}

/// Range `st` dans les moities du rangement en `p`, l'une apres l'autre ; rend ce qui n'a pas tenu.
pub(crate) fn add_parts(world: &mut World, p: [i32; 3], st: Stack) -> Option<Stack> {
    let mut left = Some(st);
    for q in chest_parts(world, p) {
        let Some(s) = left else { break };
        left = match world.chests.get_mut(&q) {
            Some(ch) => add_to(ch, s),
            None => Some(s),
        };
    }
    left
}

/// Toutes les cases que montre le rangement en `p`, a la suite.
pub(crate) fn all_slots(world: &World, p: [i32; 3]) -> Vec<Slot> {
    chest_parts(world, p).iter().flat_map(|q| world.chests.get(q).cloned().unwrap_or_default()).collect()
}

impl Server {
    /// Pour les photos (EPICUBE_DEMO=rangement) : devant le joueur, tournes vers lui, un tansu seul, un tansu double,
    /// un tansu a clochette double, trois taru (ferme, ouvert, couche) et, devant, les trois fours.
    pub(crate) fn demo_storage(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 5];
        for z in -8..=6 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, shared::blocks::GRASS, 0);
                for dy in 0..40 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // Le joueur regarde vers +z : les tansu le regardent, vers -z (indice 3).
        let face = 3usize;
        let put = |srv: &mut Server, x: i32, b: shared::blocks::B, half: u8| srv.world.set([o[0] + x, o[1], o[2]], b, kura::meta(face, half));
        put(self, -6, shared::blocks::CHEST, kura::SINGLE);
        // Vers -z, cw(3) = +x : la moitie LEFT a son autre moitie en +x.
        put(self, -3, shared::blocks::CHEST, kura::LEFT);
        put(self, -2, shared::blocks::CHEST, kura::RIGHT);
        put(self, 1, shared::blocks::TRAPPED_CHEST, kura::LEFT);
        put(self, 2, shared::blocks::TRAPPED_CHEST, kura::RIGHT);
        self.world.set([o[0] + 5, o[1], o[2]], TARU, 5);
        self.world.set([o[0] + 7, o[1], o[2]], TARU, 2 | kura::OPEN);
        self.world.set([o[0] + 9, o[1], o[2]], TARU, 1);
        // Devant, les trois fours tournes vers le joueur : kamado eteint, shichirin et tatara allumes.
        for (x, b, lit) in [(-2, shared::blocks::FURNACE, false), (0, shared::blocks::SMOKER, true), (2, shared::blocks::TATARA, true)] {
            self.world.set([o[0] + x, o[1], o[2] - 2], b, shared::ro::meta(3, lit));
        }
        // Et l'ishikiri-dai, tourne vers le joueur.
        self.world.set([o[0] + 4, o[1], o[2] - 2], shared::blocks::ISHIKIRI, 3);
        // Et la kajiba.
        self.world.set([o[0] - 4, o[1], o[2] - 2], shared::blocks::KAJIBA, 0);
        // Le shodana, quatre livres sur six, et la table du yumi-shi.
        let books = 0b110101u8;
        let at = [o[0] - 1, o[1], o[2] - 3];
        self.world.set(at, shared::blocks::SHODANA, shared::shodana::meta(3, books));
        let slots = (0..6).map(|k| (books & (1 << k) != 0).then(|| Stack::new(items::BOOK, 1))).collect();
        self.world.chests.insert(at, slots);
        self.world.set([o[0] + 1, o[1], o[2] - 3], shared::blocks::YUMISHI, 0);
        // Le kendai, un livre ouvert dessus, et un autre nu.
        let at = [o[0] + 3, o[1], o[2] - 3];
        self.world.set(at, shared::blocks::KENDAI, shared::kendai::meta(3, true, false));
        self.world.chests.insert(at, vec![Some(Stack::new(items::WRITTEN_BOOK, 1))]);
        self.world.set([o[0] - 3, o[1], o[2] - 3], shared::blocks::KENDAI, shared::kendai::meta(3, false, false));
        self.world.updates.clear();
    }

    /// Ouvre le rangement en `pos` : ses moities recoivent leurs cases, la fenetre est celle d'un tansu ou d'un tansu
    /// double ; le taru ouvre son couvercle.
    pub(crate) fn open_store(&mut self, id: u32, pos: [i32; 3]) {
        for q in chest_parts(&self.world, pos) {
            self.world.chests.entry(q).or_insert_with(|| vec![None; 27]);
        }
        self.open_window(id, Win::Chest(pos));
    }

    /// Un des rangements en `p` est-il bloque (un bloc plein ou un neko assis sur l'une des moities) ? Le taru ne
    /// l'est jamais.
    pub(crate) fn store_blocked(&self, p: [i32; 3]) -> bool {
        chest_parts(&self.world, p).into_iter().any(|q| self.world.get(q).is_some_and(|(b, _)| is_chest(b)) && self.chest_blocked(q))
    }

    /// Ceux qui regardent le rangement en `p` (l'une ou l'autre moitie d'un tansu double).
    pub(crate) fn store_viewers(&self, p: [i32; 3]) -> usize {
        let parts = chest_parts(&self.world, p);
        self.clients.values().filter(|c| c.mode != shared::rules::SPECTATOR && matches!(c.window, Win::Chest(q) if parts.contains(&q))).count()
    }

    /// Le couvercle du taru : ouvert tant que quelqu'un y regarde (BarrelBlockEntity.updateBlockState).
    pub(crate) fn barrel_lid(&mut self, p: [i32; 3]) {
        if let Some((TARU, m)) = self.world.get(p) {
            let open = self.store_viewers(p) > 0;
            let n = if open { m | kura::OPEN } else { m & !kura::OPEN };
            if n != m {
                self.world.set(p, TARU, n);
            }
        }
    }

    /// Range `st` dans le rangement en `p` (dans la premiere moitie, puis la seconde) ; rend ce qui n'a pas tenu.
    pub(crate) fn store_add(&mut self, p: [i32; 3], st: Stack) -> Option<Stack> {
        for q in chest_parts(&self.world, p) {
            self.cont_dirty.insert(q);
        }
        add_parts(&mut self.world, p, st)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{CHEST, STONE};
    use shared::items::{self, Stack};
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, pos: [f64; 3], yaw: f64, held: Option<Stack>) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.inv[0] = held;
        c.yaw = yaw;
        srv.clients.insert(1, c);
        rx
    }

    /// D8a : deux tansu poses cote a cote, tournes vers le joueur, font un tansu double de 54 cases ; casser une
    /// moitie rend l'autre seule ; le taru s'ouvre sous un bloc et ouvre son couvercle.
    #[test]
    fn chests_pair_up_and_barrels_open_under_blocks() {
        let (mut srv, c) = lab();
        let floor = [c[0], c[1] - 1, c[2]];
        // Le joueur au sud (+z), qui regarde vers le nord (-z) : les tansu le regardent, tournes vers +z.
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 4.5], std::f64::consts::PI, Some(Stack::new(CHEST as items::Id, 4)));
        assert!(srv.place(1, floor, c));
        let right = [c[0] + 1, c[1], c[2]];
        assert!(srv.place(1, [right[0], right[1] - 1, right[2]], right));
        srv.drain_updates(&mut 10_000);
        let (a, b) = (srv.world.get(c).unwrap(), srv.world.get(right).unwrap());
        assert_eq!((kura::facing(a.1), kura::facing(b.1)), (2, 2), "{a:?} {b:?}");
        assert!(kura::half(a.1) != kura::SINGLE && kura::half(b.1) != kura::SINGLE, "{a:?} {b:?}");
        let parts = chest_parts(&srv.world, c);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts, chest_parts(&srv.world, right));
        // Vu de face (depuis +z, regardant -z), la moitie en c est a gauche : elle passe d'abord.
        assert_eq!(parts[0], c);
        // Ouvert : 54 cases ; la 30e est la 3e de la seconde moitie.
        srv.open_store(1, right);
        assert_eq!(srv.clients[&1].window, Win::Chest(right));
        *part_slot(&mut srv.world, right, 29).unwrap() = Some(Stack::new(items::STICK, 5));
        assert_eq!(srv.world.chests[&right][2], Some(Stack::new(items::STICK, 5)));
        assert_eq!(all_slots(&srv.world, c).len(), 54);
        // Une trémie (ou le geste rapide) remplit la premiere moitie puis la seconde.
        for _ in 0..28 {
            assert!(srv.store_add(c, Stack::new(items::STICK, 64)).is_none());
        }
        assert!(srv.world.chests[&right].iter().filter(|s| s.is_some()).count() >= 2);
        srv.close_window(1);
        // Une moitie cassee : l'autre redevient seule.
        srv.world.set(right, AIR, 0);
        srv.drain_updates(&mut 10_000);
        assert_eq!(kura::half(srv.world.get(c).unwrap().1), kura::SINGLE);
        assert_eq!(chest_parts(&srv.world, c), vec![c]);
        // Le taru : il s'ouvre sous un bloc plein, et son couvercle s'ouvre puis se referme.
        let barrel = [c[0] - 2, c[1], c[2]];
        srv.world.set(barrel, TARU, 2);
        srv.world.set([barrel[0], barrel[1] + 1, barrel[2]], STONE, 0);
        assert!(!srv.store_blocked(barrel));
        srv.open_store(1, barrel);
        assert_eq!(srv.world.get(barrel), Some((TARU, 2 | kura::OPEN)));
        srv.close_window(1);
        assert_eq!(srv.world.get(barrel), Some((TARU, 2)));
    }
}
