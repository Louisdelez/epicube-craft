//! Le kagami-mochi cote serveur (D16k ; les regles dans `shared::kagami`) : en manger une part, y piquer une bougie,
//! la moucher ; la balance le lit.
use super::*;
use shared::kagami::{self as kg, KAGAMI, KAGAMI_ROSOKU};
use shared::proto::sound;

impl Server {
    /// Un clic droit sur le kagami-mochi (CakeBlock.useItemOn et useWithoutItem, CandleCakeBlock.useItemOn) : faux si
    /// le geste ne le touche pas (le briquet allume sa bougie ; rassasie, on n'en mange pas).
    pub(crate) fn kagami_use(&mut self, id: u32, pos: [i32; 3], b: blocks::B, m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (held, creative, hit_y) = (c.inv[c.sel], c.mode == shared::rules::CREATIVE, c.hit[1]);
        if b == KAGAMI_ROSOKU {
            // Le briquet et la boule de feu l'allument d'eux-memes.
            if held.is_some_and(|s| matches!(s.id, items::LIGHTER | items::HIDAMA)) {
                return false;
            }
            // La main vide sur la bougie allumee la mouche.
            if held.is_none() && kg::lit(m) && kg::candle_hit(hit_y) {
                return self.snuff_candle(pos);
            }
            // Sinon on en mange une part : la bougie tombe.
            if !self.kagami_eat(id, pos, 0) {
                return false;
            }
            if self.game.on(shared::gamerules::BLOCK_DROPS) {
                self.drop_at_block(pos, Stack::new(kg::candle(m) as items::Id, 1));
            }
            return true;
        }
        // Une bougie sur un kagami-mochi entier : il la porte.
        if let Some(cm) = held.and_then(|s| (kg::bites(m) == 0).then(|| kg::with_candle(s.id)).flatten()) {
            self.world.set(pos, KAGAMI_ROSOKU, cm);
            self.sound(pos, sound::KAGAMI, S_CANDLE);
            if !creative {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    c.inv_dirty = true;
                }
            }
            return true;
        }
        self.kagami_eat(id, pos, kg::bites(m))
    }

    /// Une part mangee du kagami-mochi en `pos`, entame de `bites` parts (CakeBlock.eat) : faux si l'on n'a pas
    /// faim (le creatif mange toujours).
    fn kagami_eat(&mut self, id: u32, pos: [i32; 3], bites: u8) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        if c.mode != shared::rules::CREATIVE && c.hunger >= 20.0 {
            return false;
        }
        c.hunger = (c.hunger + kg::HUNGER).min(20.0);
        c.saturation = (c.saturation + kg::SATURATION).min(c.hunger);
        c.stats_dirty = true;
        if bites + 1 < kg::SLICES {
            self.world.set(pos, KAGAMI, bites + 1);
        } else {
            self.world.set(pos, blocks::AIR, 0);
        }
        true
    }

    /// EPICUBE_DEMO=kagami : un kagami-mochi entier, d'autres entames, deux a la bougie (l'une allumee) ; un coffre de
    /// bougies.
    pub(crate) fn demo_kagami(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -7..=7 {
            for dz in -2..=7 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::PLANKS, 0);
                for y in 0..4 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], blocks::AIR, 0);
                }
            }
        }
        for (k, bites) in [0u8, 2, 4, 6].into_iter().enumerate() {
            self.world.set([o[0] - 4 + 2 * k as i32, o[1], o[2] + 4], KAGAMI, bites);
        }
        let red = kg::with_candle(shared::dyes::candle(14) as items::Id).unwrap_or(0);
        self.world.set([o[0] - 2, o[1], o[2] + 6], KAGAMI_ROSOKU, red | blocks::CANDLE_LIT);
        self.world.set([o[0] + 1, o[1], o[2] + 6], KAGAMI_ROSOKU, 0);
        let chest = [o[0] + 4, o[1], o[2] + 6];
        self.world.set(chest, blocks::CHEST, 2);
        let mut slots: Vec<Slot> = vec![Some(Stack::new(KAGAMI as items::Id, 1)), Some(Stack::new(blocks::ROSOKU as items::Id, 4))];
        slots.resize(27, None);
        self.world.chests.insert(chest, slots);
        self.time = 6000.0 / 24000.0;
    }
}

/// Le son : une bougie piquee dans le mochi.
pub const S_CANDLE: u8 = 0;

#[cfg(test)]
mod tests {
    use super::*;

    /// D16k : on en mange une part si l'on a faim ; la septieme le fait disparaitre ; une bougie sur un entier ; le
    /// briquet l'allume, la main la mouche ; une part mangee fait tomber la bougie ; la balance ; sans appui, rien ;
    /// l'etabli rend les seaux.
    #[test]
    fn the_kagami_mochi_is_eaten_slice_by_slice() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 4.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.hunger = 10.0;
        c.saturation = 0.0;
        c.inv[1] = Some(Stack::new(blocks::ROSOKU as items::Id, 2));
        c.inv[2] = Some(Stack::new(items::LIGHTER, 1));
        srv.clients.insert(1, c);
        let p = [8, y, 8];
        srv.world.set(p, KAGAMI, 0);
        // Une part : deux de faim, quatre dixiemes de satiete.
        assert!(srv.kagami_use(1, p, KAGAMI, 0));
        assert_eq!(srv.world.get(p), Some((KAGAMI, 1)));
        assert_eq!((srv.clients[&1].hunger, srv.clients[&1].saturation), (12.0, 0.4));
        // Rassasie, on n'en mange plus.
        srv.clients.get_mut(&1).unwrap().hunger = 20.0;
        assert!(!srv.kagami_use(1, p, KAGAMI, 1));
        assert_eq!(srv.world.get(p), Some((KAGAMI, 1)));
        // Entame, il ne prend pas de bougie : on en mange (si l'on a faim).
        srv.clients.get_mut(&1).unwrap().sel = 1;
        srv.clients.get_mut(&1).unwrap().hunger = 0.0;
        assert!(srv.kagami_use(1, p, KAGAMI, 1));
        assert_eq!(srv.world.get(p), Some((KAGAMI, 2)));
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(2));
        // La balance : deux par part qui reste.
        let q = [8, y, 9];
        srv.world.set(q, blocks::COMPARATOR, shared::signal::DIRS4.iter().position(|d| *d == [0, 0, 1]).unwrap() as u8);
        assert_eq!(srv.comparator_inputs(q, srv.world.get(q).unwrap().1).0, 10);
        // Jusqu'a la derniere part.
        for _ in 2..7 {
            srv.clients.get_mut(&1).unwrap().hunger = 0.0;
            let m = srv.world.get(p).unwrap().1;
            assert!(srv.kagami_use(1, p, KAGAMI, m));
        }
        assert_eq!(srv.world.get(p).map(|x| x.0), Some(blocks::AIR));
        // Une bougie sur un entier.
        srv.world.set(p, KAGAMI, 0);
        assert!(srv.kagami_use(1, p, KAGAMI, 0));
        assert_eq!(srv.world.get(p), Some((KAGAMI_ROSOKU, 0)));
        assert_eq!(srv.clients[&1].inv[1].map(|s| s.n), Some(1));
        assert_eq!(srv.comparator_inputs(q, srv.world.get(q).unwrap().1).0, 14);
        // Le briquet la laisse a l'objet, qui l'allume.
        srv.clients.get_mut(&1).unwrap().sel = 2;
        assert!(!srv.kagami_use(1, p, KAGAMI_ROSOKU, 0));
        assert!(srv.light_candle(p));
        assert_eq!(srv.world.get(p), Some((KAGAMI_ROSOKU, blocks::CANDLE_LIT)));
        assert_eq!(blocks::emit(KAGAMI_ROSOKU, blocks::CANDLE_LIT), 3);
        // La main vide sur la bougie la mouche.
        srv.clients.get_mut(&1).unwrap().sel = 5;
        srv.clients.get_mut(&1).unwrap().hit = [0.5, 0.9, 0.5];
        assert!(srv.kagami_use(1, p, KAGAMI_ROSOKU, blocks::CANDLE_LIT));
        assert_eq!(srv.world.get(p), Some((KAGAMI_ROSOKU, 0)));
        // Un autre clic : une part, et la bougie tombe.
        srv.clients.get_mut(&1).unwrap().hit = [0.5, 0.3, 0.5];
        srv.clients.get_mut(&1).unwrap().hunger = 0.0;
        let before = srv.drops.len();
        assert!(srv.kagami_use(1, p, KAGAMI_ROSOKU, 0));
        assert_eq!(srv.world.get(p), Some((KAGAMI, 1)));
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == blocks::ROSOKU as items::Id));
        // Casse, rien ; a la bougie, sa bougie.
        let before = srv.drops.len();
        srv.break_block(p, true);
        assert_eq!(srv.drops.len(), before);
        srv.world.set(p, KAGAMI_ROSOKU, 0);
        srv.break_block(p, true);
        assert!(srv.drops[before..].iter().any(|d| d.stack.id == blocks::ROSOKU as items::Id));
    }
}
