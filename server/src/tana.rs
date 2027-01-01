//! Les etageres tana, comme les etageres de Minecraft 26.3 (ShelfBlock.useItemOn, ShelfBlock.neighborChanged,
//! ShelfBlockEntity, SideChainPart) :
//! - posee, sa facade regarde qui la pose ;
//! - sans ki, viser une place de la facade echange ce que l'on tient avec ce qu'elle porte (en creatif, ce que
//!   l'on tient reste en main) ; viser ailleurs, ou d'une main vide une place vide, ne fait rien ;
//! - quand le ki la touche, elle se lie a son voisin de gauche, puis a celui de droite, s'ils sont charges et
//!   regardent du meme cote, tant que la rangee ne passe pas trois ; quand il la quitte, elle se delie ;
//! - chargee, la viser echange toute sa rangee avec la barre d'objets, alignee a droite ;
//! - les tremies y rangent et en tirent, de gauche a droite ; une balance posee derriere lit ses places.
//!
//! Le contenu est le conteneur de trois cases de `World::chests` ; ce qui s'y voit part avec le chunk, dans la
//! parure du bloc (`shared::tana::art`). Les formes et les regles de lien sont dans `shared::tana`.
use super::*;
use shared::blocks::{Box6, B};
use shared::tana::{self, LINK_LEFT, LINK_RIGHT, POWERED};
use shared::woods;

/// Les sons du tana (`sound::SHELF`) : un objet pose, repris, echange, une rangee echangee, le ki qui arrive, qui
/// s'en va.
pub(crate) const S_PLACE: u8 = 0;
pub(crate) const S_TAKE: u8 = 1;
pub(crate) const S_SWAP: u8 = 2;
pub(crate) const S_ROW: u8 = 3;
pub(crate) const S_ON: u8 = 4;
pub(crate) const S_OFF: u8 = 5;

/// Ou le regard parti de `o` (dans le repere de la case) dans le sens `d` touche d'abord ces boites : le point
/// touche et la normale de la face.
pub(crate) fn ray_hit(o: [f64; 3], d: [f64; 3], boxes: &[Box6]) -> Option<([f64; 3], [i32; 3])> {
    let mut best: Option<(f64, [f64; 3], [i32; 3])> = None;
    for b in boxes {
        let (mut near, mut far, mut normal) = (f64::NEG_INFINITY, f64::INFINITY, [0; 3]);
        let mut miss = false;
        for a in 0..3 {
            let (lo, hi) = (b[a] as f64, b[a + 3] as f64);
            if d[a].abs() < 1e-12 {
                miss |= o[a] < lo || o[a] > hi;
                continue;
            }
            let (t0, t1) = ((lo - o[a]) / d[a], (hi - o[a]) / d[a]);
            let (enter, leave) = if t0 < t1 { (t0, t1) } else { (t1, t0) };
            if enter > near {
                near = enter;
                normal = [0; 3];
                normal[a] = if d[a] > 0.0 { -1 } else { 1 };
            }
            far = far.min(leave);
        }
        if miss || near > far || near < 0.0 || best.is_some_and(|x| x.0 <= near) {
            continue;
        }
        best = Some((near, std::array::from_fn(|a| o[a] + d[a] * near), normal));
    }
    best.map(|(_, at, n)| (at, n))
}

impl Server {
    /// Le clic droit sur un tana. Faux s'il ne se passe rien (on ne vise pas sa facade, rien a echanger) : l'objet
    /// tenu agit alors, comme contre un autre bloc.
    pub(crate) fn shelf_use(&mut self, id: u32, pos: [i32; 3], b: B, m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if !shared::rules::builds(c.mode) {
            return false;
        }
        let (eye, creative, held) = (c.eye().to_array(), c.mode == shared::rules::CREATIVE, c.inv[c.sel]);
        let look = [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()];
        let o: [f64; 3] = std::array::from_fn(|a| eye[a] - pos[a] as f64);
        let Some((at, n)) = ray_hit(o, look, &tana::boxes(m)) else { return false };
        if n != tana::front(m) {
            return false;
        }
        if m & POWERED != 0 {
            return self.shelf_swap_row(id, pos);
        }
        let k = tana::slot_at(m, at);
        self.fit_container(pos, b);
        let Some(slots) = self.world.chests.get_mut(&pos) else { return false };
        let old = slots[k];
        // Une place d'etagere ne tient que ce qui y tient : une part de ce que l'on porte, s'il le faut.
        let (held, reste) = match held {
            None => (None, None),
            Some(st) => match shared::rangement::combien(&shared::rangement::ETAGERE, &[], &st) {
                n if n == 0 || n < st.n && old.is_some() => {
                    self.info(id, "Cela ne tient pas sur l'étagère.");
                    return true;
                }
                n => (Some(Stack { n, ..st }), (n < st.n).then_some(Stack { n: st.n - n, ..st })),
            },
        };
        let sound = match (held, old) {
            (None, None) => return false,
            (Some(_), None) => S_PLACE,
            (None, Some(_)) => S_TAKE,
            _ => S_SWAP,
        };
        slots[k] = held;
        if let Some(c) = self.clients.get_mut(&id) {
            // En creatif, ce que l'on pose reste en main ; ce que l'on reprend vient dans une main vide.
            if !creative || held.is_none() {
                c.inv[c.sel] = old.or(reste);
            }
            c.inv_dirty = true;
        }
        self.cont_dirty.insert(pos);
        self.sound(pos, shared::proto::sound::SHELF, sound);
        true
    }

    /// Pose `st` sur la premiere place de l'etagere ou il tient. Vrai si c'est fait.
    pub(crate) fn shelf_insert(&mut self, pos: [i32; 3], st: Stack) -> bool {
        let Some(slots) = self.world.chests.get_mut(&pos) else { return false };
        slots.iter_mut().any(|s| {
            let neuf = match *s {
                None => st,
                Some(x) if items::same(&x, &st) && x.n < items::max_stack(x.id) => Stack { n: x.n + 1, ..x },
                _ => return false,
            };
            let va = shared::rangement::tient(&shared::rangement::ETAGERE, &[Some(neuf)]);
            if va {
                *s = Some(neuf);
            }
            va
        })
    }

    /// Echange la rangee liee du tana en `pos` avec la barre d'objets du joueur, alignee a droite.
    fn shelf_swap_row(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let row = tana::chain(|q| self.world.get(q).unwrap_or((AIR, 0)), pos);
        for q in &row {
            let b = self.world.get(*q).map_or(AIR, |x| x.0);
            self.fit_container(*q, b);
        }
        let n = row.len();
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let mut moved = false;
        for (i, q) in row.iter().enumerate() {
            let Some(slots) = self.world.chests.get_mut(q) else { continue };
            for (j, slot) in slots.iter_mut().enumerate().take(tana::SLOTS) {
                let h = tana::hotbar_slot(n, i, j);
                if !shared::rangement::tient(&shared::rangement::ETAGERE, &[c.inv[h]]) {
                    continue;
                }
                moved |= slot.is_some() || c.inv[h].is_some();
                std::mem::swap(slot, &mut c.inv[h]);
            }
            self.cont_dirty.insert(*q);
        }
        if !moved {
            return false;
        }
        c.inv_dirty = true;
        self.sound(pos, shared::proto::sound::SHELF, S_ROW);
        true
    }

    /// Le ki arrive au tana en `p` (`on`) ou le quitte : il se lie a ses voisins ou s'en delie.
    pub(crate) fn shelf_power(&mut self, p: [i32; 3], on: bool) {
        let get = |srv: &Server, q: [i32; 3]| srv.world.get(q).unwrap_or((AIR, 0));
        let (b, m) = get(self, p);
        if !woods::is_shelf(b) || on == (m & POWERED != 0) {
            return;
        }
        let side = |q: [i32; 3], d: [i32; 3]| [q[0] + d[0], q[1], q[2] + d[2]];
        let (l, r) = (side(p, tana::left(m)), side(p, tana::right(m)));
        if !on {
            for (bit, q, theirs) in [(LINK_LEFT, l, LINK_RIGHT), (LINK_RIGHT, r, LINK_LEFT)] {
                let (nb, nm) = get(self, q);
                if m & bit != 0 && woods::is_shelf(nb) {
                    self.world.set(q, nb, nm & !theirs);
                }
            }
            self.world.set(p, b, m & 3);
            self.sound(p, shared::proto::sound::SHELF, S_OFF);
            return;
        }
        let mut m = (m & 3) | POWERED;
        self.world.set(p, b, m);
        // Un voisin charge, du meme sens, libre de ce cote.
        let facing = m & 3;
        let ready = |nm: u8, nb: B, free: u8| woods::is_shelf(nb) && nm & 3 == facing && nm & POWERED != 0 && nm & free == 0;
        let (lb, lm) = get(self, l);
        if ready(lm, lb, LINK_RIGHT) && tana::chain(|q| get(self, q), l).len() < tana::CHAIN {
            self.world.set(l, lb, lm | LINK_RIGHT);
            m |= LINK_LEFT;
            self.world.set(p, b, m);
        }
        let (rb, rm) = get(self, r);
        if ready(rm, rb, LINK_LEFT) && tana::chain(|q| get(self, q), p).len() + tana::chain(|q| get(self, q), r).len() <= tana::CHAIN {
            self.world.set(r, rb, rm | LINK_LEFT);
            self.world.set(p, b, m | LINK_RIGHT);
        }
        self.sound(p, shared::proto::sound::SHELF, S_ON);
    }

    /// Les liens d'un tana dont le voisin n'est plus la (casse, tourne) : la meta qu'il doit prendre, s'il change.
    pub(crate) fn shelf_stale(get: impl Fn([i32; 3]) -> (B, u8), p: [i32; 3], m: u8) -> Option<u8> {
        let mut out = m;
        for (bit, d, theirs) in [(LINK_LEFT, tana::left(m), LINK_RIGHT), (LINK_RIGHT, tana::right(m), LINK_LEFT)] {
            let (nb, nm) = get([p[0] + d[0], p[1], p[2] + d[2]]);
            if m & bit != 0 && !(woods::is_shelf(nb) && nm & 3 == m & 3 && nm & theirs != 0) {
                out &= !bit;
            }
        }
        (out != m).then_some(out)
    }

    /// Ce qui se voit sur les tanas dont le contenu a change : leur parure suit.
    pub(crate) fn shelf_art(&mut self) {
        let list: Vec<[i32; 3]> = self.cont_dirty.iter().copied().filter(|p| self.world.get(*p).is_some_and(|(b, _)| woods::is_shelf(b))).collect();
        for p in list {
            let ids = self.world.chests.get(&p).map_or([0; tana::SLOTS], |s| std::array::from_fn(|k| s.get(k).copied().flatten().map_or(0, |st| st.id)));
            self.world.set_art(p, tana::art(ids));
            self.world.set_text(p, &tana::ecrit(ids));
        }
    }

    /// Vitrine (EPICUBE_DEMO=etageres) : un tana de chaque essence, garni, contre un mur ; une rangee de trois
    /// liee par trois leviers baisses, et un tana seul.
    pub(crate) fn demo_shelves(&mut self) {
        use shared::blocks::{GRASS, LEVER, STONE};
        let o = [self.spawn[0].floor() as i32 - 5, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        for z in -8..=12 {
            for x in -6..=16 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, GRASS, 0);
                for dy in 0..9 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let goods: [[shared::items::Id; 3]; 10] = [
            [items::APPLE, items::BREAD, items::GOLD_INGOT],
            [blocks::FLOWER as shared::items::Id, 0, items::DIAMOND],
            [items::STICK, items::IRON_INGOT, 0],
            [items::BOOK, items::BOOK, items::BOOK],
            [0, items::GOLD_INGOT, 0],
            [items::CARROT_ITEM, items::EGG, items::FEATHER],
            [items::SHEARS, 0, items::BUCKET],
            [blocks::SAPLING as shared::items::Id, items::PEARL, blocks::TORCH as shared::items::Id],
            [items::STRING, items::BONE, items::COAL],
            [items::KUNAI, items::YUMI, items::SHIELD],
        ];
        for e in 0..woods::COUNT {
            let p = [o[0] + e as i32, o[1] + 1, o[2] + 4];
            self.world.set([p[0], o[1], p[2] + 1], STONE, 0);
            self.world.set([p[0], o[1] + 1, p[2] + 1], STONE, 0);
            self.world.set([p[0], o[1], p[2]], woods::planks(e), 0);
            // Facade vers -z (le sens 3), face au joueur.
            self.world.set(p, woods::shelf(e), 3);
            self.world.chests.insert(p, goods[e as usize].iter().map(|id| (*id != 0).then(|| Stack::new(*id, 1))).collect());
            self.cont_dirty.insert(p);
        }
        // Trois tanas lies par un levier baisse sous chacun.
        for k in 0..3 {
            let p = [o[0] + 11 + k, o[1], o[2] + 4];
            self.world.set([p[0], o[1] - 1, p[2]], LEVER, 1);
            self.world.set(p, woods::shelf(woods::SAKURA), 3);
            self.world.chests.insert(p, vec![Some(Stack::new(items::APPLE, 1)), None, Some(Stack::new(items::BREAD, 1))]);
            self.cont_dirty.insert(p);
        }
        self.world.updates.clear();
        self.spawn = [o[0] as f64 + 6.0, o[1] as f64, o[2] as f64 + 1.0];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{LEVER, STONE};
    use std::f64::consts::PI;
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, at: [f64; 3], yaw: f64, pitch: f64) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.on_ground = true;
        cl.sent.insert((0, 0));
        (cl.yaw, cl.pitch) = (yaw, pitch);
        srv.clients.insert(1, cl);
        rx
    }

    fn slots(srv: &Server, p: [i32; 3]) -> Vec<Option<shared::items::Id>> {
        srv.world.chests.get(&p).map_or(vec![], |s| s.iter().map(|x| x.map(|st| st.id)).collect())
    }

    /// Pose face au joueur ; sans ki, chaque place de la facade s'echange avec la main, de gauche a droite pour
    /// qui regarde ; viser le dessus ne fait rien ; la parure suit ; cassee, elle rend son contenu.
    #[test]
    fn a_shelf_swaps_what_you_hold() {
        let (mut srv, c) = lab();
        let up = [c[0], c[1] + 1, c[2]];
        // Le joueur au sud (z plus petit), regardant vers +z et un peu vers le bas.
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.0], 0.0, -0.3);
        let shelf = woods::shelf(woods::KUSU);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(shelf, 4));
        assert!(srv.place(1, c, up));
        // Sa facade regarde le joueur : -z, le sens 3.
        assert_eq!(srv.world.get(up), Some((shelf, 3)));
        let aim = |srv: &mut Server, x: f64| {
            let cl = srv.clients.get_mut(&1).unwrap();
            // Les yeux a 1,62 : viser le milieu de la facade, a la hauteur des objets.
            let (eye, to) = ([c[0] as f64 + 0.5, c[1] as f64 + 2.62, c[2] as f64 - 2.0], [up[0] as f64 + x, up[1] as f64 + 0.7, up[2] as f64 + 0.3]);
            let d = [to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]];
            let h = (d[0] * d[0] + d[2] * d[2]).sqrt();
            (cl.yaw, cl.pitch) = (d[0].atan2(d[2]), d[1].atan2(h));
        };
        // Facade vers -z : la gauche de qui la regarde est a +x.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::APPLE, 5));
        aim(&mut srv, 0.85);
        assert!(srv.shelf_use(1, up, shelf, 3));
        assert_eq!((slots(&srv, up), srv.clients[&1].inv[0]), (vec![Some(items::APPLE), None, None], None));
        // La main vide sur une place vide : rien.
        aim(&mut srv, 0.5);
        assert!(!srv.shelf_use(1, up, shelf, 3));
        // Une autre place, puis un echange.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BREAD, 2));
        aim(&mut srv, 0.15);
        assert!(srv.shelf_use(1, up, shelf, 3));
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::STICK, 1));
        aim(&mut srv, 0.85);
        assert!(srv.shelf_use(1, up, shelf, 3));
        assert_eq!(slots(&srv, up), vec![Some(items::STICK), None, Some(items::BREAD)]);
        assert_eq!(srv.clients[&1].inv[0], Some(Stack::new(items::APPLE, 5)));
        // La parure suit le contenu.
        srv.flush();
        assert_eq!(tana::ids(srv.world.art(up), None), [items::STICK, 0, items::BREAD]);
        // Le dessus ne s'utilise pas.
        let cl = srv.clients.get_mut(&1).unwrap();
        (cl.pos, cl.yaw, cl.pitch) = ([c[0] as f64 + 0.5, c[1] as f64 + 2.0, c[2] as f64 + 0.5], 0.0, -PI / 2.0 + 0.01);
        assert!(!srv.shelf_use(1, up, shelf, 3));
        // Cassee : le tana et ce qu'il portait.
        srv.break_block(up, true);
        let mut got: Vec<shared::items::Id> = srv.par_terre().iter().map(|s| s.id).collect();
        got.sort();
        let mut want = vec![shelf, items::STICK, items::BREAD];
        want.sort();
        assert_eq!(got, want);
    }

    /// Trois tanas pousses se lient au plus, la gauche d'abord ; liee, la rangee s'echange avec la droite de la
    /// barre ; lachee, ils se delient. Une tremie dessous en tire.
    #[test]
    fn powered_shelves_link_and_swap_the_hotbar() {
        let (mut srv, c) = lab();
        let shelf = woods::shelf(woods::SUGI);
        // Quatre tanas vers -z le long de x : la gauche (vue de face) est a +x.
        let row: Vec<[i32; 3]> = (0..4).map(|k| [c[0] + 2 - k, c[1] + 1, c[2]]).collect();
        for p in &row {
            srv.world.set(*p, shelf, 3);
        }
        // Le ki sous chacun, de gauche a droite.
        for p in &row {
            srv.world.set([p[0], p[1] - 1, p[2]], LEVER, 1);
            srv.tick_signal();
        }
        let m = |srv: &Server, p: [i32; 3]| srv.world.get(p).map_or(0, |x| x.1);
        assert_eq!(row.iter().map(|p| m(&srv, *p)).collect::<Vec<_>>(), vec![3 | POWERED | LINK_RIGHT, 3 | POWERED | LINK_LEFT | LINK_RIGHT, 3 | POWERED | LINK_LEFT, 3 | POWERED]);
        assert_eq!(tana::chain(|q| srv.world.get(q).unwrap_or((AIR, 0)), row[1]), row[..3].to_vec());
        // La rangee de trois echange toute la barre ; le quatrieme, seul, les cases 7 a 9.
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.0], 0.0, 0.0);
        for h in 0..9 {
            srv.clients.get_mut(&1).unwrap().inv[h] = Some(Stack::new(items::APPLE, h as u8 + 1));
        }
        assert!(srv.shelf_swap_row(1, row[0]));
        assert_eq!(srv.clients[&1].inv[..9].iter().filter(|s| s.is_some()).count(), 0);
        assert_eq!(srv.world.chests[&row[2]][2].map(|s| s.n), Some(9));
        assert_eq!(srv.world.chests[&row[0]][0].map(|s| s.n), Some(1));
        srv.clients.get_mut(&1).unwrap().inv[6] = Some(Stack::new(items::BREAD, 1));
        assert!(srv.shelf_swap_row(1, row[3]));
        assert_eq!(slots(&srv, row[3]), vec![Some(items::BREAD), None, None]);
        // Le ki retire sous celui du milieu : il se delie, ses voisins aussi.
        srv.world.set([row[1][0], row[1][1] - 1, row[1][2]], STONE, 0);
        srv.tick_signal();
        assert_eq!(row.iter().map(|p| m(&srv, *p)).collect::<Vec<_>>(), vec![3 | POWERED, 3, 3 | POWERED, 3 | POWERED]);
        // Le ki revenu, il se relie a gauche puis a droite ; le premier casse, le lien qui le visait tombe.
        srv.world.set([row[1][0], row[1][1] - 1, row[1][2]], LEVER, 1);
        srv.tick_signal();
        assert_eq!(m(&srv, row[1]), 3 | POWERED | LINK_LEFT | LINK_RIGHT);
        srv.world.set(row[0], AIR, 0);
        srv.tick_signal();
        assert_eq!(m(&srv, row[1]), 3 | POWERED | LINK_RIGHT);
        let p = row[3];
        srv.world.chests.insert(p, vec![Some(Stack::new(items::APPLE, 1)), None, Some(Stack::new(items::APPLE, 1))]);
        // Une tremie dessous en tire la place de gauche d'abord ; une tremie au-dessus y range.
        assert_eq!(srv.hopper_source(p), Some(Some(Stack::new(items::APPLE, 1))));
        srv.hopper_take(p, Stack::new(items::APPLE, 1));
        assert_eq!(slots(&srv, p), vec![None, None, Some(items::APPLE)]);
        assert!(srv.insert_into(p, Stack::new(items::EGG, 1), [0, -1, 0]));
        assert_eq!(slots(&srv, p), vec![Some(items::EGG), None, Some(items::APPLE)]);
    }
}
