//! Le rangement (voir `shared::kura`) : le tansu double, qui montre les cases de ses deux moities, et le taru, qui
//! s'ouvre sous un bloc et montre son couvercle ouvert tant qu'on y regarde. Rien n'y entre que ce qui y tient vraiment, unite par unite
//! (`shared::rangement`) : tout ce qui se range, de la main, d'une tremie ou d'une bete, passe par `add_parts` ou `charger`.
use super::*;
use shared::rangement::{self as rg, Dedans};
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

/// La chose `i` de ce que montre le rangement en `p` : dans la premiere moitie, puis dans la seconde.
pub(crate) fn part_slot(world: &mut World, p: [i32; 3], i: usize) -> Option<&mut Slot> {
    let parts = chest_parts(world, p);
    let n = world.chests.get(&parts[0]).map_or(0, |v| v.len());
    let (q, k) = if i < n || parts.len() < 2 { (parts[0], i) } else { (parts[1], i - n) };
    world.chests.get_mut(&q).and_then(|v| v.get_mut(k))
}

/// Le creux du rangement en `p` : ses deux moities n'en font qu'un.
pub(crate) fn creux(world: &World, p: [i32; 3]) -> Option<Dedans> {
    rg::du_bloc(world.bloc_de(p), chest_parts(world, p).len() == 2)
}

/// Celui d'une malle jumelle ou d'un casier de la poste.
pub(crate) fn creux_jumeau(vie: &crate::vie::Vie, paire: u64) -> Dedans {
    if vie.casiers.values().any(|p| *p == paire) { rg::PLATEAU } else { rg::COFFRE }
}

/// Ce qui n'est pas de la matiere rangee (le modele de l'artisan, la selle d'une bete) se masque : ni place, ni poids.
fn masquer(l: &mut [Slot], hors: &[usize]) {
    for k in hors {
        if let Some(s) = l.get_mut(*k) {
            *s = Some(Stack::new(items::LOCKED_SLOT, 1));
        }
    }
}
fn hors_du_creux(b: shared::blocks::B) -> &'static [usize] {
    if b == shared::blocks::ARTISAN { &[crate::lanceur::MODELE] } else { &[] }
}

/// Met `st` dans cette liste, ce qui en tient dans `d` ; rend le reste. `hors` : ce qui n'est pas de la matiere rangee.
pub(crate) fn mettre(d: &Dedans, l: &mut Vec<Slot>, hors: &[usize], st: Stack) -> Option<Stack> {
    let vrais: Vec<Slot> = hors.iter().map(|k| l.get(*k).copied().flatten()).collect();
    masquer(l, hors);
    let reste = rg::ajouter(d, l, st);
    for (k, s) in hors.iter().zip(vrais) {
        if let Some(x) = l.get_mut(*k) {
            *x = s;
        }
    }
    reste
}

/// Range `st` dans le rangement en `p`, ce qui en tient ; rend ce qui n'est pas entre. Les nouvelles choses vont au bout : le rang de
/// celles que l'on regarde ne change pas.
pub(crate) fn add_parts(world: &mut World, p: [i32; 3], st: Stack) -> Option<Stack> {
    let parts = chest_parts(world, p);
    let Some(d) = creux(world, p) else {
        return match world.chests.get_mut(&p) {
            Some(ch) => add_to(ch, st),
            None => Some(st),
        };
    };
    if parts.iter().any(|q| !world.chests.contains_key(q)) {
        return Some(st);
    }
    let mut tout = all_slots(world, p);
    let reste = mettre(&d, &mut tout, hors_du_creux(world.bloc_de(p)), st);
    let n = if parts.len() == 2 { world.chests[&parts[0]].len() } else { tout.len() };
    let fin = tout.split_off(n);
    if parts.len() == 2 {
        world.chests.insert(parts[1], fin);
    }
    world.chests.insert(parts[0], tout);
    reste
}

/// Oublie les places vides au bout d'une liste qui s'etait allongee.
pub(crate) fn tasser(v: &mut Vec<Slot>, n: usize) {
    while v.len() > n && v.last().is_some_and(|s| s.is_none()) {
        v.pop();
    }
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
        // Devant, les deux fours tournes vers le joueur : kamado eteint, shichirin allume.
        for (x, b, lit) in [(-2, shared::blocks::FURNACE, false), (0, shared::blocks::SMOKER, true)] {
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

    /// Le creux que montre la fenetre de ce joueur, ce qu'il tient, et ce qui n'y compte pas (masque).
    pub(crate) fn creux_ouvert(&self, id: u32) -> Option<(Dedans, Vec<Slot>)> {
        let c = self.clients.get(&id)?;
        let espece = |v: u32| self.mobs.iter().find(|m| m.id == v);
        let (d, mut l, hors): (Dedans, Vec<Slot>, &[usize]) = match c.window {
            Win::Chest(p) => (creux(&self.world, p)?, all_slots(&self.world, p), hors_du_creux(self.world.bloc_de(p))),
            Win::Shinbitsu(_) => (rg::COFFRE, c.ender.clone(), &[]),
            Win::Jumelle(_, k) => (creux_jumeau(&self.vie, k), self.vie.malles.get(&k)?.clone(), &[]),
            Win::Cart(v) => (rg::du_vehicule(espece(v)?.kind)?, self.world.cargo.get(&v)?.clone(), &[]),
            Win::Mount(v) => {
                let l = self.world.cargo.get(&v)?.clone();
                (mobs::montures::paniers(espece(v)?, &l)?, l, &[mobs::montures::SADDLE_SLOT, mobs::montures::ARMOR_SLOT])
            }
            _ => return None,
        };
        masquer(&mut l, hors);
        Some((d, l))
    }

    /// Range `st` dans ce que montre la fenetre de ce joueur ; rend ce qui n'est pas entre.
    pub(crate) fn charger(&mut self, id: u32, st: Stack) -> Option<Stack> {
        let Some((d, _)) = self.creux_ouvert(id) else { return Some(st) };
        let Some(win) = self.clients.get(&id).map(|c| c.window) else { return Some(st) };
        if let Some(p) = win.dirty_key() {
            self.cont_dirty.insert(p);
        }
        match win {
            Win::Chest(p) => self.store_add(p, st),
            Win::Shinbitsu(_) => self.clients.get_mut(&id).map_or(Some(st), |c| {
                c.inv_dirty = true;
                rg::ajouter(&d, &mut c.ender, st)
            }),
            Win::Jumelle(_, k) => self.vie.malles.get_mut(&k).map_or(Some(st), |v| rg::ajouter(&d, v, st)),
            Win::Cart(v) => self.world.cargo.get_mut(&v).map_or(Some(st), |l| rg::ajouter(&d, l, st)),
            Win::Mount(v) => self.world.cargo.get_mut(&v).map_or(Some(st), |l| mettre(&d, l, &[mobs::montures::SADDLE_SLOT, mobs::montures::ARMOR_SLOT], st)),
            _ => Some(st),
        }
    }

    /// Apres la fenetre : les listes qui s'etaient allongees reprennent leur longueur.
    pub(crate) fn refermer(&mut self, id: u32, win: Win) {
        match win {
            Win::Chest(p) if self.store_viewers(p) == 0 => {
                for q in chest_parts(&self.world, p) {
                    let n = blocks::container_slots(self.world.bloc_de(q));
                    if let Some(v) = self.world.chests.get_mut(&q) {
                        tasser(v, n);
                    }
                }
            }
            Win::Shinbitsu(_) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    tasser(&mut c.ender, shared::shinbitsu::SLOTS);
                }
            }
            _ => {}
        }
    }

    /// Range `st` dans le rangement en `p` ; rend ce qui n'a pas tenu.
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

    /// Un coffre n'est pas sans fond : ce qui est trop grand reste dehors, sa charge s'arrete a cinq cents kilos, un sac y pese ce qu'il
    /// tient, et deux coffres joints en font un plus long.
    #[test]
    fn un_rangement_ne_prend_que_ce_qui_y_tient() {
        let (mut srv, c) = lab();
        srv.world.set(c, CHEST, 0);
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 2.5], 0.0, None);
        srv.open_store(1, c);
        let va = |srv: &mut Server, st: Stack, n: u8| {
            srv.clients.get_mut(&1).unwrap().inv[0] = Some(st);
            srv.on_msg(1, ClientMsg::Porter { de: SlotRef::Inv(0), vers: None, n });
            let reste = srv.clients[&1].inv[0].map_or(0, |s| s.n);
            srv.clients.get_mut(&1).unwrap().inv[0] = None;
            st.n - reste
        };
        // Un bloc d'un metre n'entre pas dans quatre-vingt-deux centimetres.
        assert_eq!(va(&mut srv, Stack::new(STONE as items::Id, 3), 1), 0, "un metre cube de pierre");
        // Un quartier de charbon, 150 kg et 80 cm : un seul y passe.
        assert_eq!(va(&mut srv, Stack::new(items::COAL, 9), 255), 1, "il ne reste pas la place d'un autre");
        srv.world.chests.insert(c, vec![None; 27]);
        // Du fer en lots de deux cents kilos : petit, mais il n'en porte que deux.
        let fer = shared::lots::objet(shared::lots::apprendre(vec![(shared::science::substances::de("fer") as u8, 1.0)]), 200.0).unwrap();
        assert_eq!([(); 3].map(|_| va(&mut srv, fer, 1)), [1, 1, 0], "cinq cents kilos au plus");
        assert!(rg::kilos(&all_slots(&srv.world, c)) <= 500.0);
        // Rien n'est perdu ni double.
        srv.world.chests.insert(c, vec![None; 27]);
        assert_eq!(va(&mut srv, Stack::new(items::APPLE, 64), 255), 64, "des pommes, une a une");
        let l = all_slots(&srv.world, c);
        assert!(rg::tient(&rg::COFFRE, &l) && l.iter().flatten().map(|s| s.n as u32).sum::<u32>() == 64);
        // Ce qui est trop long pour lui entre dans deux coffres joints, et la moitie qui reste ne garde que sa part.
        let long = (1..4000).map(|i| Stack::new(i, 1)).find(|s| rg::refus(&rg::COFFRE, &[], s) == Some(rg::Refus::TropGrand) && rg::refus(&rg::DOUBLE, &[], s).is_none());
        let long = long.expect("il y a des choses de plus d'un metre");
        assert_eq!(va(&mut srv, long, 1), 0, "{}", items::name(long.id));
        srv.close_window(1);
        srv.world.set(c, CHEST, kura::meta(3, kura::LEFT));
        let autre = [c[0] + 1, c[1], c[2]];
        srv.world.set(autre, CHEST, kura::meta(3, kura::RIGHT));
        assert_eq!(chest_parts(&srv.world, c).len(), 2);
        srv.open_store(1, c);
        assert_eq!(va(&mut srv, long, 1), 1, "{} dans un coffre double", items::name(long.id));
        srv.close_window(1);
        // Une tremie ne pousse pas ce qui n'entrerait pas ; elle garde le reste.
        let t = [c[0] + 4, c[1], c[2]];
        srv.world.set(t, shared::blocks::HOPPER, 0);
        assert!(!srv.insert_into(t, Stack::new(STONE as items::Id, 1), [0, -1, 0]));
        assert!(srv.insert_into(t, Stack::new(items::APPLE, 1), [0, -1, 0]));
        assert!(!srv.insert_into(t, Stack::new(items::COAL, 1), [0, -1, 0]), "quatre-vingts centimetres, dans trente-quatre");
        // Un sac range pese ce qu'il tient.
        let sac = Stack { art: 0xfeed, ..Stack::new(shared::kinchaku::KINCHAKU, 1) };
        let vide = shared::pesee::kilos(&sac);
        rg::retenir(sac.art, [Stack::new(items::IRON_INGOT, 1)]);
        assert!(shared::pesee::kilos(&sac) > vide + 0.5, "{vide}");
    }
}
