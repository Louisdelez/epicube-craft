//! Le chikuonki cote serveur (D16g ; les regles dans `shared::chikuonki`) : y poser une rekōdo, la faire sauter, le
//! morceau qui court et se tait, les tremies, les rekōdo que laissent les creatures.
use super::*;
use shared::chikuonki::{self as ck, CHIKUONKI, HAS, PLAYING};

/// Le temps qui reste au morceau s'ecrit dans le bloc toutes les cinq secondes (pour une partie relancee).
const SAVE_EVERY: u64 = 100;

impl Server {
    /// La rekōdo dans le chikuonki en `pos`.
    pub(crate) fn chikuonki_disc(&self, pos: [i32; 3]) -> Option<Stack> {
        self.world.chests.get(&pos).and_then(|s| s.first().copied().flatten())
    }

    /// Range `st` (ou rien) dans le chikuonki ; le morceau commence avec une rekōdo, se tait sans.
    fn chikuonki_set(&mut self, pos: [i32; 3], st: Option<Stack>) {
        let Some((CHIKUONKI, m)) = self.world.get(pos) else { return };
        self.chikuonki_stop(pos);
        self.world.chests.insert(pos, vec![st]);
        self.cont_dirty.insert(pos);
        let Some(k) = st.and_then(|s| ck::disc(s.id)) else {
            self.world.set(pos, CHIKUONKI, m & !(HAS | PLAYING));
            return;
        };
        // Le morceau commence (JukeboxSongPlayer.play) : le signal monte, tous l'entendent.
        self.world.set(pos, CHIKUONKI, m | HAS | PLAYING);
        self.world.set_art(pos, ck::ticks(k));
        self.world.songs.insert(pos, ck::ticks(k));
        self.world.signal_dirty = true;
        self.sound(pos, shared::proto::sound::CHIKUONKI, k as u8 + 1);
    }

    /// Le morceau se tait (au bout, ou la rekōdo partie) : le signal tombe ; la rekōdo reste.
    pub(crate) fn chikuonki_stop(&mut self, pos: [i32; 3]) {
        self.world.songs.remove(&pos);
        let Some((CHIKUONKI, m)) = self.world.get(pos) else { return };
        if m & PLAYING == 0 {
            return;
        }
        self.world.set(pos, CHIKUONKI, m & !PLAYING);
        self.world.set_art(pos, 0);
        self.world.signal_dirty = true;
        self.sound(pos, shared::proto::sound::CHIKUONKI, 0);
    }

    /// Un clic droit sur un chikuonki (JukeboxBlock.useItemOn, useWithoutItem) : garni, sa rekōdo saute par-dessus
    /// et le morceau se tait ; vide, la rekōdo tenue y va (en creatif, elle reste en main). Faux si l'on n'y peut
    /// rien.
    pub(crate) fn chikuonki_use(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        if c.mode == shared::rules::SPECTATOR {
            return false;
        }
        let (held, creative) = (c.inv[c.sel], c.mode == shared::rules::CREATIVE);
        if let Some(st) = self.chikuonki_disc(pos) {
            self.chikuonki_set(pos, None);
            // JukeboxBlockEntity.popOutTheItem : a 1,01 au-dessus du milieu, a 0,35 pres sur chaque axe.
            let r = |srv: &mut Server| (srv.rng.d() - 0.5) * 0.7;
            let at = Vec3::new(pos[0] as f64 + 0.5 + r(self), pos[1] as f64 + 1.01 + r(self), pos[2] as f64 + 0.5 + r(self));
            let vel = Vec3::new((self.rng.d() - 0.5) * 4.0, 4.0, (self.rng.d() - 0.5) * 4.0);
            self.spawn_drop(at, vel, st, 0.5);
            return true;
        }
        let Some(st) = held.filter(|s| ck::disc(s.id).is_some()) else { return false };
        if !shared::rules::builds(c.mode) {
            return false;
        }
        self.chikuonki_set(pos, Some(Stack { n: 1, ..st }));
        self.stat(id, shared::kiroku::PLAY_RECORD, 1);
        if self.dim == shared::gen::SURFACE && shared::gen::pays_at(self.world.graine(), pos[0], pos[2]) == shared::pays::Pays::Meadow {
            self.emaki_event(id, shared::emaki::ev::PLAY_RECORD_MEADOW);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
        }
        true
    }

    /// Une tremie ou un lance-objets y met une rekōdo (JukeboxBlockEntity.canPlaceItem) : une rekōdo, s'il est
    /// vide. Vrai si c'est fait.
    pub(crate) fn chikuonki_insert(&mut self, pos: [i32; 3], st: Stack) -> bool {
        if ck::disc(st.id).is_none() || self.chikuonki_disc(pos).is_some() {
            return false;
        }
        self.chikuonki_set(pos, Some(Stack { n: 1, ..st }));
        true
    }

    /// Une tremie dessous lui reprend sa rekōdo : le morceau se tait.
    pub(crate) fn chikuonki_take(&mut self, pos: [i32; 3]) {
        self.chikuonki_set(pos, None);
    }

    /// Un battement : les morceaux avancent, et se taisent a leur fin. Toutes les dix secondes, les chikuonki qui
    /// jouaient quand la partie a ete relancee reprennent ou ils en etaient.
    pub(crate) fn chikuonki_tick(&mut self, rt: u64) {
        if rt % 200 == 0 {
            let lost: Vec<[i32; 3]> = self.world.chests.keys().filter(|p| !self.world.songs.contains_key(*p) && self.world.get(**p).is_some_and(|(b, m)| b == CHIKUONKI && m & PLAYING != 0)).copied().collect();
            for p in lost {
                let left = self.world.art(p);
                self.world.songs.insert(p, left.max(1));
            }
        }
        let songs: Vec<([i32; 3], u64)> = self.world.songs.iter().map(|(p, t)| (*p, *t)).collect();
        for (p, left) in songs {
            if !self.world.get(p).is_some_and(|(b, m)| b == CHIKUONKI && m & PLAYING != 0) {
                self.world.songs.remove(&p);
                continue;
            }
            if left <= 1 {
                self.chikuonki_stop(p);
                continue;
            }
            self.world.songs.insert(p, left - 1);
            if (left - 1) % SAVE_EVERY == 0 {
                self.world.set_art(p, left - 1);
            }
        }
    }

    /// EPICUBE_DEMO=chikuonki : une rangee de chikuonki garnis de rekōdo, dont un qui joue et allume une lanterne de
    /// signal ; les rekōdo et leur eclat dans un coffre.
    pub(crate) fn demo_chikuonki(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -2..=8 {
            for x in -8..=8 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::GRASS, 0);
                for dy in 0..6 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for k in 0..5 {
            let p = [o[0] - 4 + 2 * k, o[1], o[2] + 4];
            self.world.set(p, CHIKUONKI, 0);
            self.world.chests.insert(p, vec![Some(Stack::new(ck::id(k as usize * 4), 1))]);
            self.world.set(p, CHIKUONKI, HAS);
        }
        let p = [o[0], o[1], o[2] + 4];
        self.chikuonki_set(p, Some(Stack::new(ck::id(1), 1)));
        self.world.set([o[0], o[1], o[2] + 3], blocks::LAMP, 0);
        self.world.set([o[0] + 2, o[1], o[2] + 2], blocks::CHEST, 0);
        let mut slots: Vec<Slot> = (0..ck::DISCS.len()).map(|k| Some(Stack::new(ck::id(k), 1))).collect();
        slots.push(Some(Stack::new(ck::KAKERA, 9)));
        slots.resize(27, None);
        self.world.chests.insert([o[0] + 2, o[1], o[2] + 2], slots);
        // Un mejiro et un kesaran-pasaran qui dansent pres de lui.
        self.spawn_mob(shared::mobs::MEJIRO, Vec3::new(o[0] as f64 + 1.5, o[1] as f64, o[2] as f64 + 2.5), 0.0, 6.0);
        self.spawn_mob(shared::mobs::KESARAN, Vec3::new(o[0] as f64 - 1.5, o[1] as f64 + 1.0, o[2] as f64 + 2.5), 0.0, 20.0);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::mobs as mk;

    fn floor(srv: &mut Server, y: i32) {
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for yy in y - 1..y + 4 {
                    srv.world.set([x, yy, z], if yy == y - 1 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
    }

    /// D16g : la rekōdo posee joue, donne 15 et sa force a la balance ; elle saute au clic ; le morceau se tait a
    /// sa fin ; tremie et lance-objets ; la casse la rend.
    #[test]
    fn the_chikuonki_plays_and_falls_silent() {
        let mut srv = Server::new(7, None);
        let y = 200;
        floor(&mut srv, y);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 4.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(Stack::new(ck::id(10), 1));
        srv.clients.insert(1, c);
        let p = [8, y, 8];
        srv.world.set(p, CHIKUONKI, 0);
        // La main vide sur un chikuonki vide : rien.
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(!srv.chikuonki_use(1, p));
        srv.clients.get_mut(&1).unwrap().sel = 0;
        assert!(srv.chikuonki_use(1, p));
        assert_eq!(srv.world.get(p), Some((CHIKUONKI, HAS | PLAYING)));
        assert!(srv.clients[&1].inv[0].is_none(), "la rekōdo a quitte la main");
        let emits = |srv: &Server| shared::signal::emit_to(&|q: [i32; 3]| srv.world.get(q).unwrap_or((AIR, 0)), p, [1, 0, 0]);
        assert_eq!(emits(&srv), 15);
        // Une lanterne de signal posee contre lui le recoit.
        let lit = |srv: &Server| shared::signal::powered(&|q: [i32; 3]| srv.world.get(q).unwrap_or((AIR, 0)), [9, y, 8]);
        srv.world.set([9, y, 8], blocks::LAMP, 0);
        assert_eq!(lit(&srv), 15);
        // La balance derriere lui lit 11 (« Jūichi »).
        srv.world.set([8, y, 9], blocks::COMPARATOR, shared::signal::DIRS4.iter().position(|d| *d == [0, 0, 1]).unwrap() as u8);
        assert_eq!(srv.comparator_inputs([8, y, 9], srv.world.get([8, y, 9]).unwrap().1).0, 11);
        // Le morceau dure 71 secondes : il se tait, la rekōdo reste, la balance lit toujours 11.
        for t in 0..ck::ticks(10) {
            srv.chikuonki_tick(t + 1);
        }
        assert_eq!(srv.world.get(p), Some((CHIKUONKI, HAS)));
        assert_eq!(emits(&srv), 0);
        assert_eq!(lit(&srv), 0);
        assert_eq!(srv.comparator_inputs([8, y, 9], srv.world.get([8, y, 9]).unwrap().1).0, 11);
        // Un clic la fait sauter par-dessus.
        let before = srv.drops.len();
        assert!(srv.chikuonki_use(1, p));
        assert_eq!(srv.world.get(p), Some((CHIKUONKI, 0)));
        assert_eq!(srv.drops.len(), before + 1);
        assert!(srv.drops.last().unwrap().pos.y > y as f64 + 0.6);
        // La tremie : une rekōdo seulement, et pas deux.
        assert!(!srv.chikuonki_insert(p, Stack::new(items::DIAMOND, 1)));
        assert!(srv.chikuonki_insert(p, Stack::new(ck::id(GO_K), 1)));
        assert!(!srv.chikuonki_insert(p, Stack::new(ck::id(0), 1)));
        assert_eq!(srv.world.get(p).map(|x| x.1), Some(HAS | PLAYING));
        // Relancee : le morceau reprend la ou l'art du bloc le laisse.
        srv.world.songs.clear();
        srv.world.set_art(p, 40);
        srv.chikuonki_tick(200);
        assert_eq!(srv.world.songs.get(&p), Some(&39));
        // Casse : la rekōdo tombe avec lui, le morceau se tait.
        let before = srv.drops.len();
        srv.break_block(p, true);
        assert!(srv.world.songs.is_empty());
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == ck::id(GO_K)));
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == CHIKUONKI as items::Id));
    }

    const GO_K: usize = ck::GO;

    /// D16h : a 10 blocs d'un chikuonki qui joue, le kesaran danse ; un eclat de suishō le dedouble, puis plus pendant
    /// 5 minutes (il prend alors l'eclat, comme un objet tendu) ; loin du morceau, il ne danse pas.
    #[test]
    fn the_kesaran_dances_and_splits() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        let y = 200;
        floor(&mut srv, y);
        let yf = y as f64;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, yf, 2.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(Stack::new(items::SUISHO, 3));
        srv.clients.insert(1, c);
        let p = [8, y, 8];
        srv.world.set(p, CHIKUONKI, 0);
        srv.chikuonki_insert(p, Stack::new(ck::id(1), 1));
        let near = srv.next_drop;
        srv.spawn_mob(mk::KESARAN, Vec3::new(8.5, yf + 1.0, 3.5), 0.0, 20.0);
        assert!(srv.kesaran_dancing(Vec3::new(8.5, yf + 1.0, 3.5)));
        assert!(!srv.kesaran_dancing(Vec3::new(8.5, yf + 1.0, 25.0)));
        assert!(srv.kesaran_interact(1, near));
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::KESARAN).count(), 2);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        assert!(srv.mobs.iter().all(|m| m.kesaran.dup_cd == crate::mobs::kesaran::DUPLICATION_REST));
        // Au repos : il prend l'eclat comme un present.
        assert!(srv.kesaran_interact(1, near));
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::KESARAN).count(), 2);
        assert_eq!(srv.mobs.iter().find(|m| m.id == near).unwrap().hand.map(|s| s.id), Some(items::SUISHO));
        // Le morceau fini, il ne danse plus.
        srv.chikuonki_stop(p);
        assert!(!srv.kesaran_dancing(Vec3::new(8.5, yf + 1.0, 3.5)));
    }

    fn step(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_projs();
        }
    }

    fn discs(srv: &Server) -> Vec<usize> {
        srv.drops.iter().filter_map(|d| ck::disc(d.stack.id)).collect()
    }

    /// D16g : un chōchin tue par la fleche d'un samourai squelette laisse l'une des douze premieres rekōdo ;
    /// l'okubi tue par sa boule renvoyee, « Namida » ; le petit tue sur sa poule, « Yōgan-dori ».
    #[test]
    fn the_creatures_drop_their_discs() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        let y = 200;
        floor(&mut srv, y);
        let yf = y as f64;
        // La fleche d'un squelette dans un chōchin a bout de souffle.
        let archer = srv.next_drop;
        srv.spawn_mob(mk::SKELETON, Vec3::new(8.5, yf, 1.5), 0.0, 20.0);
        let lantern = srv.next_drop;
        srv.spawn_mob(mk::BOMBYX, Vec3::new(8.5, yf, 8.5), 0.0, 0.5);
        srv.spawn_shot(Vec3::new(8.5, yf + 0.8, 6.5), Vec3::new(0.0, 0.0, 30.0), 0, 2.0, None, None);
        srv.projs.last_mut().unwrap().by = Some(archer);
        for _ in 0..20 {
            step(&mut srv, 1);
            if !srv.mobs.iter().any(|m| m.id == lantern) {
                break;
            }
        }
        assert!(!srv.mobs.iter().any(|m| m.id == lantern), "le chōchin est tombe");
        assert!(matches!(discs(&srv)[..], [k] if k < ck::STRUCK_BY_ARROW), "{:?}", discs(&srv));
        // Tue d'un coup d'epee, il n'en laisse pas.
        srv.drops.clear();
        srv.mobs.clear();
        let lantern = srv.next_drop;
        srv.spawn_mob(mk::BOMBYX, Vec3::new(8.5, yf, 8.5), 0.0, 0.5);
        srv.mobs.iter_mut().find(|m| m.id == lantern).unwrap().hp = 0.0;
        step(&mut srv, 1);
        assert!(discs(&srv).is_empty());
        // Le petit oni sur sa poule.
        srv.mobs.clear();
        let baby = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(4.5, yf, 4.5), -mk::BABY_TIME, 20.0);
        srv.chicken_jockey(baby, true);
        step(&mut srv, 1);
        srv.mobs.iter_mut().find(|m| m.id == baby).unwrap().hp = 0.0;
        step(&mut srv, 1);
        assert_eq!(discs(&srv), vec![ck::YOGAN_DORI]);
        // L'okubi frappe de sa boule renvoyee par un joueur.
        srv.drops.clear();
        srv.mobs.clear();
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, yf, 15.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let ghast = srv.next_drop;
        srv.spawn_mob(mk::OKUBI, Vec3::new(8.5, yf + 1.0, 4.0), 0.0, mk::max_hp(mk::OKUBI));
        srv.okubi_fireball(Vec3::new(8.5, yf + 3.0, 9.0), Vec3::new(0.0, 0.0, -20.0), ghast);
        let ball = srv.projs.last_mut().unwrap();
        (ball.owner, ball.by) = (Some(1), None);
        for _ in 0..30 {
            step(&mut srv, 1);
            if !srv.mobs.iter().any(|m| m.id == ghast) {
                break;
            }
        }
        assert!(!srv.mobs.iter().any(|m| m.id == ghast), "l'okubi est tombe");
        assert_eq!(discs(&srv), vec![ck::NAMIDA]);
    }
}
