//! Les araignees de Minecraft 26.3 (Spider, CaveSpider) :
//! - la tsuchigumo et la jorogumo grimpent aux murs, bondissent sur leur proie, lachent prise a la lumiere ;
//! - une tsuchigumo sur cent nait montee par un samourai squelette (Spider.finalizeSpawn : le jockey) ; il la mene ;
//! - la jorogumo (12 PV, 0,7 bloc de large sur 0,5) empoisonne qui elle mord : 7 s en normal, 15 s en difficile,
//!   rien en facile (CaveSpider.doHurtTarget) ; elle n'a pas de jockey ;
//! - toutes deux laissent 0 a 2 fils, et, tuees par un joueur, un oeil une fois sur trois (plus 0 a 1 par niveau de
//!   Butin).
use super::*;

/// G9 : l'effet sans fin d'une araignee nee en difficile (Spider.SpiderEffectsGroupData.setRandomEffect : sur cinq
/// tirages, deux de vitesse, un de force, un de regeneration, un d'invisibilite).
pub(crate) fn birth_effect(roll: i32) -> shared::effects::Kind {
    use shared::effects as fx;
    match roll {
        0 | 1 => fx::SPEED,
        2 => fx::STRENGTH,
        3 => fx::REGENERATION,
        _ => fx::INVISIBILITY,
    }
}

/// Ce que les joueurs en voient : nee invisible.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    mk::spider_kind(m.kind).then(|| m.fx.has(shared::effects::INVISIBILITY) as i16)
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.gama.shown).then(|| {
        m.gama.shown = s;
        s
    })
}

impl Server {
    /// G9 : en difficile, une araignee sur dix (fois le multiplicateur de la contree) nait sous un effet sans fin.
    pub(crate) fn spider_effect(&mut self, id: u32) {
        if self.rules.difficulty != shared::rules::HARD {
            return;
        }
        let special = self.special_multiplier(self.mob_at(id));
        if self.rng.d() >= 0.1 * special {
            return;
        }
        let kind = birth_effect(self.rng.range(0, 5));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && mk::spider_kind(m.kind)) {
            m.fx.add(shared::effects::Effect::new(kind, 0, -1));
        }
    }

    /// La naissance d'une tsuchigumo : une sur cent porte un samourai squelette.
    pub(crate) fn spider_finalize(&mut self, id: u32) {
        let Some(at) = self.mobs.iter().find(|m| m.id == id && m.kind == mk::SPIDER && m.seat.is_none() && m.ride.seats.is_empty()).map(|m| m.pos) else { return };
        if self.rng.range(0, 100) != 0 {
            return;
        }
        self.spider_jockey(id, at);
    }

    /// Le samourai squelette monte la tsuchigumo `id`, equipe comme a sa naissance.
    pub(crate) fn spider_jockey(&mut self, id: u32, at: Vec3) {
        let rider = self.next_drop;
        self.spawn_mob(mk::SKELETON, at, 0.0, mk::max_hp(mk::SKELETON));
        if !self.mobs.iter().any(|m| m.id == rider) {
            return;
        }
        self.monster_finalize(rider);
        if let Some(s) = self.mobs.iter_mut().find(|m| m.id == id) {
            s.jockey = true;
            s.ride.seats.push(crate::bateau::Seat::Mob(rider));
        }
        if let Some(r) = self.mobs.iter_mut().find(|m| m.id == rider) {
            r.seat = Some(id);
        }
    }

    /// La morsure de la jorogumo : le poison, 7 s en normal, 15 s en difficile (pas sur un bouclier).
    pub(crate) fn jorogumo_bite(&mut self, mob_id: u32, player: u32) {
        if !self.mobs.iter().any(|m| m.id == mob_id && m.kind == mk::JOROGUMO) {
            return;
        }
        if self.clients.get(&player).is_none_or(|c| c.blocking || c.dead) {
            return;
        }
        let secs = match self.rules.difficulty {
            shared::rules::NORMAL => 7,
            shared::rules::HARD => 15,
            _ => 0,
        };
        if secs > 0 {
            self.give_effect(player, shared::effects::Effect::new(shared::effects::POISON, 0, secs * 20));
        }
    }
}

/// L'oeil d'une araignee tuee par un joueur : une fois sur trois, plus 0 a 1 par niveau de Butin.
pub(crate) fn spider_eye(looting: i32, rng: &mut Rng) -> Option<Stack> {
    let n = rng.range(-1, 2) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    (n > 0).then(|| Stack::new(items::SPIDER_EYE, n as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D10g : l'oeil, le jockey, la morsure de la jorogumo.
    #[test]
    fn spiders_ride_bite_and_drop_eyes() {
        let mut rng = Rng::new(3);
        let n = 30_000;
        let eyes = (0..n).filter(|_| spider_eye(0, &mut rng).is_some()).count();
        assert!((eyes as f64 / n as f64 - 1.0 / 3.0).abs() < 0.01, "{eyes}");
        assert!((0..n).filter_map(|_| spider_eye(1, &mut rng)).all(|st| st.n <= 2));
        assert_eq!((mk::max_hp(mk::JOROGUMO), mk::size(mk::JOROGUMO)), (12.0, (0.35, 0.5)));
        assert!(mk::spider_kind(mk::JOROGUMO) && mk::hostile(mk::JOROGUMO) && crate::arthropod(mk::JOROGUMO));

        let mut srv = Server::new(4, None);
        srv.spawning = false;
        srv.world.ensure((0, 0));
        // Le jockey : une tsuchigumo sur cent.
        let mut jockeys = 0;
        for _ in 0..3000 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::SPIDER, Vec3::new(8.5, 200.0, 8.5), 0.0, 16.0);
            srv.monster_finalize(id);
            let s = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if let Some(crate::bateau::Seat::Mob(r)) = s.ride.seats.first() {
                jockeys += 1;
                let r = srv.mobs.iter().find(|m| m.id == *r).unwrap();
                assert!(r.kind == mk::SKELETON && r.seat == Some(id) && s.jockey);
            }
            srv.mobs.clear();
        }
        assert!((12..55).contains(&jockeys), "{jockeys}");
        // La jorogumo n'en a jamais.
        let id = srv.next_drop;
        srv.spawn_mob(mk::JOROGUMO, Vec3::new(8.5, 200.0, 8.5), 0.0, 12.0);
        srv.spider_finalize(id);
        assert!(srv.mobs.iter().all(|m| m.ride.seats.is_empty()));
        // La morsure : 7 s en normal, 15 s en difficile, rien en facile.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 200.0, 9.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        for (difficulty, want) in [(shared::rules::EASY, None), (shared::rules::NORMAL, Some(140)), (shared::rules::HARD, Some(300))] {
            srv.clients.get_mut(&1).unwrap().effects = Default::default();
            srv.rules.difficulty = difficulty;
            srv.jorogumo_bite(id, 1);
            assert_eq!(srv.clients[&1].effects.get(shared::effects::POISON).map(|e| e.ticks), want);
        }
    }
}
