//! La fouille cote serveur (D16i ; les regles dans `shared::hakkutsu`) : le hake brosse le sable et le gravier a
//! fouiller, l'objet cache en sort ; laisses, ils se rebouchent ; il brosse aussi le senzankō.
use super::*;
use shared::hakkutsu::{self as hk, HAKE, HORI_JARI, HORI_SUNA};
use shared::proto::sound;

/// Le brossage en cours d'un bloc (BrushableBlockEntity) : ses coups, la fin du repos, l'instant ou il se
/// rebouche, la face brossee la premiere.
#[derive(Clone, Copy, Debug)]
pub struct Brushing {
    pub count: u8,
    pub cool: u64,
    pub reset: u64,
    pub face: [i32; 3],
}

/// Le son : un coup sur le sable (0), sur le gravier (1) ; l'objet sort du sable (2), du gravier (3) ; le
/// senzankō brosse (4).
pub const S_STROKE: u8 = 0;
pub const S_DONE: u8 = 2;
pub const S_SCUTE: u8 = 4;

impl Server {
    /// Un coup de hake sur le bloc en `pos`, par la face `face` (BrushableBlockEntity.brush) : faux si ce n'est
    /// pas un bloc a fouiller, ou si l'on ne tient pas de hake.
    pub(crate) fn hakkutsu_brush(&mut self, id: u32, pos: [i32; 3], face: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get(pos) else { return false };
        if !hk::is(b) || self.clients.get(&id).and_then(|c| c.held()) != Some(HAKE) {
            return false;
        }
        let now = self.world.rt;
        let st = self.world.brushing.entry(pos).or_insert(Brushing { count: 0, cool: 0, reset: 0, face });
        st.reset = now + hk::RESET_AFTER;
        if now < st.cool {
            return true;
        }
        st.cool = now + hk::COOLDOWN;
        st.count += 1;
        let (count, face) = (st.count, st.face);
        let gravel = (b == HORI_JARI) as u8;
        if count < hk::STROKES {
            self.sound(pos, sound::HAKE, S_STROKE + gravel);
            let d = hk::completion(count);
            if d != hk::dusted(m) {
                self.world.set(pos, b, (m & !3) | d);
            }
            return true;
        }
        // Le dixieme coup : l'objet sort au milieu de la case devant la face brossee, sans elan
        // (BrushableBlockEntity.dropContent) ; le bloc redevient sable ou gravier ; le hake s'use d'un cran.
        self.world.brushing.remove(&pos);
        let item = hk::roll(hk::table(m), &mut self.rng);
        let at = Vec3::new((pos[0] + face[0]) as f64 + 0.5, (pos[1] + face[1]) as f64 + 0.625, (pos[2] + face[2]) as f64 + 0.5);
        self.spawn_drop(at, Vec3::ZERO, item, 0.5);
        if (hk::TESSON..hk::TESSON_END).contains(&item.id) {
            self.emaki_event(id, shared::emaki::ev::SALVAGE_SHERD);
        }
        self.world.set(pos, hk::turns_into(b), 0);
        self.sound(pos, sound::HAKE, S_DONE + gravel);
        self.wear_held(id);
        true
    }

    /// Les blocs laisses sans coup se rebouchent : deux coups de moins tous les quatre ticks, deux secondes apres
    /// le dernier (BrushableBlockEntity.checkReset).
    pub(crate) fn hakkutsu_tick(&mut self, now: u64) {
        let list: Vec<([i32; 3], Brushing)> = self.world.brushing.iter().map(|(p, s)| (*p, *s)).collect();
        for (p, mut st) in list {
            let Some((b, m)) = self.world.get(p).filter(|(b, _)| hk::is(*b)) else {
                self.world.brushing.remove(&p);
                continue;
            };
            if now < st.reset {
                continue;
            }
            st.count = st.count.saturating_sub(2);
            st.reset = now + hk::RESET_EVERY;
            let d = hk::completion(st.count);
            if d != hk::dusted(m) {
                self.world.set(p, b, (m & !3) | d);
            }
            if st.count == 0 {
                self.world.brushing.remove(&p);
            } else {
                self.world.brushing.insert(p, st);
            }
        }
    }

    /// Le hake sur un senzankō adulte : une ecaille tombe, le hake s'use de seize crans (Armadillo.brushOffScute).
    pub(crate) fn hakkutsu_scute(&mut self, id: u32, mob_id: u32) -> bool {
        if self.clients.get(&id).and_then(|c| c.held()) != Some(HAKE) {
            return false;
        }
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == shared::mobs::SENZANKO && m.age >= 0.0) else { return false };
        let pos = m.pos;
        self.spawn_drop(pos + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(items::SENZANKO_UROKO, 1), 0.5);
        self.sound([pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32], sound::HAKE, S_SCUTE);
        let roll = self.rng.d();
        if let Some(c) = self.clients.get_mut(&id) {
            c.wear(hk::SCUTE_WEAR, roll);
        }
        self.emaki_event(id, shared::emaki::ev::BRUSH_ARMADILLO);
        true
    }

    /// EPICUBE_DEMO=hakkutsu : du sable et du gravier a fouiller a chaque usure, de chaque table ; un hake et les
    /// tessons dans un coffre.
    pub(crate) fn demo_hakkutsu(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -6..=6 {
            for dz in -3..=6 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::SAND, 0);
                for y in 0..4 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], blocks::AIR, 0);
                }
            }
        }
        // Deux rangees : le sable, puis le gravier, a leurs quatre usures ; leurs tables sous eux.
        for (row, b) in [HORI_SUNA, HORI_JARI].into_iter().enumerate() {
            for d in 0..4u8 {
                let tb = [hk::KOFUN, hk::TRAIL, hk::RUIN_WARM, hk::TRAIL_RARE][d as usize];
                self.world.set([o[0] - 3 + 2 * d as i32, o[1], o[2] + 3 + 2 * row as i32], b, hk::meta(tb) | d);
            }
        }
        let chest = [o[0] + 4, o[1], o[2] + 3];
        self.world.set(chest, blocks::CHEST, 2);
        let mut slots: Vec<Slot> = vec![Some(Stack::new(HAKE, 1))];
        slots.extend((0..hk::MOTIFS.len()).map(|k| Some(Stack::new(hk::tesson(k), 1))));
        slots.resize(27, None);
        self.world.chests.insert(chest, slots);
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{AIR, GRAVEL, SAND};

    fn floor(srv: &mut Server, y: i32) {
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
            }
        }
    }

    /// D16i : dix coups, un tous les dix ticks, font sortir l'objet par la face brossee ; l'usure se voit ;
    /// laisse, il se rebouche ; le hake s'use d'un cran ; casse, il ne rend rien ; sans appui, il tombe et se
    /// brise ; le hake brosse une ecaille au senzankō.
    #[test]
    fn the_hake_brings_out_what_the_sand_hides() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        floor(&mut srv, y);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 6.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(Stack::new(HAKE, 1));
        srv.clients.insert(1, c);
        let p = [8, y, 8];
        srv.world.set(p, HORI_SUNA, hk::meta(hk::KOFUN));
        let up = [0, 1, 0];
        // Un coup tous les dix ticks seulement.
        let mut strokes = 0;
        for t in 0..85u64 {
            srv.world.rt = 1000 + t;
            assert!(srv.hakkutsu_brush(1, p, up));
            strokes = srv.world.brushing.get(&p).map_or(strokes, |s| s.count);
        }
        assert_eq!(strokes, 9);
        assert_eq!(srv.world.get(p), Some((HORI_SUNA, hk::meta(hk::KOFUN) | 3)));
        // Laisse deux secondes apres le dernier geste (t = 84), il se rebouche de deux coups tous les quatre ticks.
        for t in 85..128u64 {
            srv.world.rt = 1000 + t;
            srv.hakkutsu_tick(srv.world.rt);
        }
        assert_eq!(srv.world.brushing.get(&p).map(|s| s.count), Some(7));
        for t in 128..170u64 {
            srv.world.rt = 1000 + t;
            srv.hakkutsu_tick(srv.world.rt);
        }
        assert!(srv.world.brushing.get(&p).is_none());
        assert_eq!(srv.world.get(p), Some((HORI_SUNA, hk::meta(hk::KOFUN))));
        // Dix coups d'affilee : l'objet sort au-dessus, le sable redevient sable, le hake s'use.
        let before = srv.drops.len();
        for t in 0..100u64 {
            srv.world.rt = 2000 + t;
            srv.hakkutsu_brush(1, p, up);
        }
        assert_eq!(srv.world.get(p), Some((SAND, 0)));
        assert_eq!(srv.drops.len(), before + 1);
        let d = srv.drops.last().unwrap();
        assert!(d.pos.y > y as f64 + 1.0 && (d.pos.x - 8.5).abs() < 0.01);
        assert!(hk::entries(hk::KOFUN).iter().any(|e| e.0 == d.stack.id));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(hk::HAKE_DUR - 1));
        // Sans hake, rien ; le sable ordinaire, rien.
        assert!(!srv.hakkutsu_brush(1, p, up));
        srv.world.set(p, HORI_JARI, hk::meta(hk::TRAIL));
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(!srv.hakkutsu_brush(1, p, up));
        srv.clients.get_mut(&1).unwrap().sel = 0;
        // Casse, il ne rend rien.
        let before = srv.drops.len();
        srv.break_block(p, true);
        assert_eq!(srv.drops.len(), before);
        // Sans appui, il tombe et se brise au sol, sans rien laisser.
        let q = [8, y + 3, 10];
        assert!(crate::chute::falls(HORI_JARI) && crate::chute::falls(HORI_SUNA));
        srv.start_fall(q, HORI_JARI, hk::meta(hk::TRAIL));
        for _ in 0..80 {
            srv.tick_falling();
        }
        assert!(srv.world.falling.is_empty());
        assert_eq!(srv.world.get(q).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.get([8, y, 10]).map(|x| x.0), Some(AIR), "il se brise en touchant le sol");
        assert!(!srv.drops[before..].iter().any(|d| d.stack.id == HORI_JARI as items::Id || d.stack.id == GRAVEL as items::Id));
        // Le senzankō adulte : une ecaille, seize crans.
        let id = srv.next_drop;
        srv.spawn_mob(shared::mobs::SENZANKO, Vec3::new(8.5, y as f64, 4.5), 0.0, 12.0);
        let before = srv.drops.len();
        assert!(srv.hakkutsu_scute(1, id));
        assert_eq!(srv.drops[before..].iter().filter(|d| d.stack.id == items::SENZANKO_UROKO).count(), 1);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(hk::HAKE_DUR - 17));
    }
}
