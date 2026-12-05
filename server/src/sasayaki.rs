//! Les vibrations et la sasayaki-goke (les regles dans `shared::sasayaki`) : chaque geste du monde fait une
//! vibration ; a chaque tick, chaque mimi-goke au repos choisit la plus proche qu'il entend, qui lui arrive un tick
//! par bloc plus tard ; il s'eveille alors et fait hurler les sakebi-goke voisins si un joueur en est la cause.
//! Le sakebi-goke ne de la profondeur avertit les joueurs (`Warning`) et, a la fin de son hurlement, leur repond :
//! un grondement de plus en plus proche, l'obscurite, et au quatrieme avertissement, Kuraoni.
use super::*;
use shared::blocks::B;
use shared::proto::sound;
use shared::sasayaki::{self as sk, Warning};

/// Qui fait une vibration : un joueur (ou le tireur d'un projectile), une creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Who {
    Player(u32),
    Mob(u32),
    /// Un projectile tombe, tire par ce joueur.
    Shot(u32),
}

/// Une vibration de ce tick.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Vibe {
    pub at: Vec3,
    pub freq: u8,
    pub who: Option<Who>,
}

/// Une vibration en route vers un mimi-goke : quand elle arrive, d'ou elle vient.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Heard {
    due: u64,
    vibe: Vibe,
    dist: f64,
}

/// Un hurlement en cours : quand il finit, le niveau d'avertissement qu'il porte.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shriek {
    end: u64,
    level: u8,
}

fn center(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5)
}

fn cell_of(v: Vec3) -> [i32; 3] {
    [v.x.floor() as i32, v.y.floor() as i32, v.z.floor() as i32]
}

impl Server {
    /// Une vibration en `at`, de cette frequence ; celle qui nait dans de la fourrure ou un mosen ne s'entend pas.
    pub(crate) fn vibrate(&mut self, at: Vec3, freq: u8, who: Option<Who>) {
        if self.world.get(cell_of(at)).is_some_and(|(b, _)| sk::dampens(b)) {
            return;
        }
        self.vibes.push(Vibe { at, freq, who });
    }

    /// Un pas accroupi, a portee d'un mimi-goke (8 blocs) ou de Kuraoni (16) : il ne l'a pas entendu, et c'est un
    /// exploit (VibrationSystem.isValidVibration, AVOID_VIBRATION).
    pub(crate) fn careful_step(&mut self, id: u32, at: Vec3) {
        let sensor = !self.sasayaki_near(at, 8.0, sk::is_sensor).is_empty();
        if sensor || self.mobs.iter().any(|m| m.kind == shared::mobs::KURAONI && m.pos.distance(at) <= 16.0) {
            self.emaki_event(id, shared::emaki::ev::AVOID_VIBRATION);
        }
    }

    /// Une vibration au milieu d'une case.
    pub(crate) fn vibrate_at(&mut self, p: [i32; 3], freq: u8, who: Option<Who>) {
        self.vibrate(center(p), freq, who);
    }

    /// Les blocs de la famille recenses a `r` blocs de `at` au plus, que `want` retient.
    fn sasayaki_near(&self, at: Vec3, r: f64, want: impl Fn(B) -> bool) -> Vec<([i32; 3], B, u8)> {
        let k = (r / 16.0).ceil() as i32;
        let (cx, cz) = ((at.x.floor() as i32) >> 4, (at.z.floor() as i32) >> 4);
        let mut out = Vec::new();
        for kz in cz - k..=cz + k {
            for kx in cx - k..=cx + k {
                let Some(list) = self.world.pois.get(&(kx, kz)) else { continue };
                for p in list {
                    if let Some((b, m)) = self.world.get(*p).filter(|(b, _)| want(*b)) {
                        if center(*p).distance(at) <= r {
                            out.push((*p, b, m));
                        }
                    }
                }
            }
        }
        out
    }

    /// Le ki que recoit un mimi-goke accorde par derriere (le cote tourne vers qui l'a pose).
    fn chosei_input(&self, p: [i32; 3], m: u8) -> u8 {
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
        shared::signal::input(&get, p, shared::signal::DIRS4[sk::facing(m)])
    }

    /// Les vibrations du tick : chaque mimi-goke au repos retient la plus proche qu'il entend (VibrationSelector) ;
    /// celles qui arrivent l'eveillent ; les hurlements finis repondent ; l'avertissement des joueurs s'apaise.
    pub(crate) fn tick_vibrations(&mut self) {
        for c in self.clients.values_mut() {
            c.warning.tick();
        }
        let vibes = std::mem::take(&mut self.vibes);
        // Kuraoni ecoute aussi (voir `mobs::kuraoni`).
        self.kuraoni_listen(&vibes);
        let mut picks: HashMap<[i32; 3], (Vibe, f64)> = HashMap::new();
        for v in &vibes {
            for (p, b, m) in self.sasayaki_near(v.at, 16.0, sk::is_sensor) {
                if sk::phase(m) != sk::IDLE || self.heard.contains_key(&p) || cell_of(v.at) == p {
                    continue;
                }
                let d = center(p).distance(v.at);
                if d > sk::radius(b) || (b == sk::MIMI_CHOSEI && !sk::tuned(self.chosei_input(p, m), v.freq)) {
                    continue;
                }
                if sk::occluded(|q| self.world.get(q).map_or(AIR, |x| x.0), v.at.to_array(), center(p).to_array()) {
                    continue;
                }
                if picks.get(&p).is_none_or(|(_, best)| d < *best) {
                    picks.insert(p, (*v, d));
                }
            }
        }
        for (p, (vibe, dist)) in picks {
            self.heard.insert(p, Heard { due: self.tick + sk::travel(dist), vibe, dist });
        }
        let now = self.tick;
        let arrived: Vec<[i32; 3]> = self.heard.iter().filter(|(_, h)| h.due <= now).map(|(p, _)| *p).collect();
        for p in arrived {
            if let Some(h) = self.heard.remove(&p) {
                self.sensor_wake(p, h.vibe.freq, h.vibe.who, Some(h.dist));
            }
        }
        let ended: Vec<([i32; 3], Shriek)> = self.shrieks.iter().filter(|(_, s)| s.end <= now).map(|(p, s)| (*p, *s)).collect();
        for (p, s) in ended {
            self.shrieks.remove(&p);
            self.shriek_respond(p, s.level);
        }
    }

    /// Un mimi-goke s'eveille (SculkSensorBlock.activate) : la force selon la distance (15 si on lui marche dessus),
    /// la frequence gardee pour la balance onmyo ; ses vrilles claquent, et le sakebi-goke voisin hurle si un joueur
    /// en est la cause.
    pub(crate) fn sensor_wake(&mut self, p: [i32; 3], freq: u8, who: Option<Who>, dist: Option<f64>) {
        let Some((b, m)) = self.world.get(p).filter(|(b, _)| sk::is_sensor(*b)) else { return };
        if sk::phase(m) != sk::IDLE {
            return;
        }
        let power = dist.map_or(15, |d| sk::strength(d, sk::radius(b)));
        self.world.set(p, b, sk::meta(power, sk::ACTIVE, sk::facing(m)));
        self.world.set_art(p, freq as u64);
        self.sensor_arm(p, sk::active_ticks(b));
        self.sound(p, sound::MIMI, 0);
        if let Some(Who::Player(id) | Who::Shot(id)) = who {
            let at = center(p);
            for (q, _, _) in self.sasayaki_near(at, sk::SHRIEK_RADIUS, |b| b == sk::SAKEBI) {
                if !sk::occluded(|c| self.world.get(c).map_or(AIR, |x| x.0), at.to_array(), center(q).to_array()) {
                    self.shriek(q, id);
                }
            }
        }
    }

    /// Le sakebi-goke hurle a cause du joueur `id` (SculkShriekerBlockEntity.tryShriek) ; celui de la profondeur
    /// l'avertit d'abord, et se tait si ce n'est pas le moment.
    pub(crate) fn shriek(&mut self, p: [i32; 3], id: u32) {
        if self.shrieks.contains_key(&p) || self.clients.get(&id).is_none_or(|c| c.dead || c.mode == shared::rules::SPECTATOR) {
            return;
        }
        let Some((_, m)) = self.world.get(p).filter(|(b, _)| *b == sk::SAKEBI) else { return };
        let level = if m & sk::SUMMON != 0 {
            match self.warn(p, id) {
                Some(l) => l,
                None => return,
            }
        } else {
            0
        };
        self.shrieks.insert(p, Shriek { end: self.tick + sk::SHRIEK_TICKS, level });
        self.sound(p, sound::SAKEBI, 0);
    }

    /// L'avertissement (WardenSpawnTracker.tryWarn) : rien si Kuraoni rode a 48 blocs ou si l'un des joueurs a
    /// 16 blocs vient d'etre averti ; sinon le plus averti d'entre eux monte d'un cran, et tous le rejoignent.
    fn warn(&mut self, p: [i32; 3], id: u32) -> Option<u8> {
        let at = center(p);
        if self.kuraoni_near(at, 48.0) {
            return None;
        }
        let dim = self.dim;
        let mut list: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && c.mode != shared::rules::SPECTATOR && Vec3::from(c.pos).distance(at) < 16.0)
            .map(|(i, _)| *i)
            .collect();
        if !list.contains(&id) {
            list.push(id);
        }
        if list.iter().any(|i| self.clients.get(i).is_some_and(|c| c.warning.cooldown > 0)) {
            return None;
        }
        let top = list.iter().copied().max_by_key(|i| self.clients.get(i).map_or(0, |c| c.warning.level))?;
        let mut w: Warning = self.clients.get(&top)?.warning;
        w.raise();
        for i in list {
            if let Some(c) = self.clients.get_mut(&i) {
                c.warning = w;
            }
        }
        Some(w.level)
    }

    /// Le hurlement fini, le sakebi-goke de la profondeur repond (tryRespond) : au quatrieme avertissement, Kuraoni
    /// sort de terre ; sinon un grondement, plus proche a chaque fois ; et l'obscurite sur 40 blocs.
    fn shriek_respond(&mut self, p: [i32; 3], level: u8) {
        let Some((_, m)) = self.world.get(p).filter(|(b, _)| *b == sk::SAKEBI) else { return };
        let can = m & sk::SUMMON != 0 && self.rules.difficulty != shared::rules::PEACEFUL && self.game.on(shared::gamerules::SPAWN_WARDENS);
        if !can || level == 0 {
            return;
        }
        if !(level >= sk::WARN_MAX && self.kuraoni_summon(p)) {
            self.sound(p, sound::SAKEBI, level.min(sk::WARN_MAX));
        }
        self.darkness_around(center(p), 40.0);
    }

    /// L'obscurite (13 secondes) aux joueurs en survie a `r` blocs, sauf a qui elle en reste plus de 10
    /// (MobEffectUtil.addEffectToPlayersAround).
    pub(crate) fn darkness_around(&mut self, at: Vec3, r: f64) {
        let dim = self.dim;
        let ids: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && matches!(c.mode, shared::rules::SURVIVAL | shared::rules::ADVENTURE) && Vec3::from(c.pos).distance(at) < r)
            .filter(|(_, c)| !c.effects.list.iter().any(|e| e.kind == shared::effects::DARKNESS && (e.ticks < 0 || e.ticks >= 200)))
            .map(|(i, _)| *i)
            .collect();
        for id in ids {
            self.give_effect(id, shared::effects::Effect::new(shared::effects::DARKNESS, 0, 260));
        }
    }

    /// Un pas sur un mimi-goke l'eveille a pleine force ; sur un sakebi-goke, un joueur le fait hurler (stepOn).
    pub(crate) fn step_on_sasayaki(&mut self, under: [i32; 3], who: Who) {
        match self.world.get(under).map(|x| x.0) {
            Some(b) if sk::is_sensor(b) => self.sensor_wake(under, sk::STEP, Some(who), None),
            Some(sk::SAKEBI) => {
                if let Who::Player(id) = who {
                    self.shriek(under, id);
                }
            }
            _ => {}
        }
    }

    /// Des sasayaki-goke pour la photo : un sol de mousse, des mimi-goke au repos, eveilles, accordes, des sakebi-goke
    /// et une haha-goke.
    pub(crate) fn demo_sasayaki(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 4];
        for z in -6..=8 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, sk::GOKE, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        let row = [
            (sk::MIMI, sk::meta(0, sk::IDLE, 0)),
            (sk::MIMI, sk::meta(12, sk::ACTIVE, 0)),
            (sk::MIMI_CHOSEI, sk::meta(0, sk::IDLE, 2)),
            (sk::SAKEBI, 0),
            (sk::SAKEBI, sk::SUMMON),
            (sk::HAHA, 0),
            (sk::GOKE, 0),
        ];
        for (k, (b, m)) in row.into_iter().enumerate() {
            self.world.set([o[0] - 6 + 2 * k as i32, o[1], o[2]], b, m);
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn join(srv: &mut Server, id: u32, at: [f64; 3]) {
        let (tx, rx) = std::sync::mpsc::channel();
        std::mem::forget(rx);
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(id, c);
    }

    fn run(srv: &mut Server, n: u64) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_signal();
            srv.tick_vibrations();
        }
    }

    /// D13i : un mimi-goke entend la vibration la plus proche, un tick par bloc plus tard, s'eveille 30 ticks a la
    /// force de sa distance, se repose 10 ; la fourrure l'etouffe ; l'accorde ne laisse passer que sa frequence.
    #[test]
    fn the_mimi_goke_hears() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        let s = [0, y, 0];
        srv.world.set(s, sk::MIMI, 0);
        assert!(srv.world.pois.values().flatten().any(|p| *p == s), "recense");
        srv.vibrate(Vec3::new(4.5, y as f64 + 0.5, 0.5), sk::PLACE, None);
        srv.vibrate(Vec3::new(6.5, y as f64 + 0.5, 0.5), sk::DIE, None);
        run(&mut srv, 3);
        assert_eq!(srv.world.get(s).map(|x| sk::phase(x.1)), Some(sk::IDLE), "elle voyage encore");
        run(&mut srv, 2);
        let (_, m) = srv.world.get(s).unwrap();
        assert_eq!((sk::phase(m), sk::power(m), srv.world.art(s)), (sk::ACTIVE, sk::strength(4.0, 8.0), sk::PLACE as u64));
        // Il charge le ki : une lampe a cote s'allume.
        assert_eq!(shared::signal::emit_to(&|q| srv.world.get(q).unwrap_or((AIR, 0)), s, [1, 0, 0]), sk::strength(4.0, 8.0));
        // Eveille, il n'entend rien de plus ; puis il se repose et revient.
        srv.vibrate(Vec3::new(1.5, y as f64 + 0.5, 0.5), sk::DIE, None);
        run(&mut srv, 30);
        assert_eq!(srv.world.get(s).map(|x| sk::phase(x.1)), Some(sk::COOLDOWN));
        run(&mut srv, 10);
        assert_eq!(srv.world.get(s).map(|x| (sk::phase(x.1), sk::power(x.1))), Some((sk::IDLE, 0)));
        // Un mur de fourrure l'etouffe ; trop loin, rien.
        for dy in -1..=2 {
            for dz in -2..=2 {
                srv.world.set([2, y + dy, dz], shared::blocks::WOOL, 0);
            }
        }
        srv.vibrate(Vec3::new(4.5, y as f64 + 0.5, 0.5), sk::PLACE, None);
        srv.vibrate(Vec3::new(-9.5, y as f64 + 0.5, 0.5), sk::PLACE, None);
        run(&mut srv, 12);
        assert_eq!(srv.world.get(s).map(|x| sk::phase(x.1)), Some(sk::IDLE));
        // Une vibration faite sur un mosen ne s'entend pas.
        srv.world.set([-2, y, 0], shared::dyes::carpet(shared::dyes::RED), 0);
        srv.vibrate(Vec3::new(-1.5, y as f64 + 0.1, 0.5), sk::STEP, None);
        run(&mut srv, 4);
        assert_eq!(srv.world.get(s).map(|x| sk::phase(x.1)), Some(sk::IDLE));
        // L'accorde, avec 7 de ki par derriere : seulement la frequence 7.
        let t = [0, y, -6];
        srv.world.set(t, sk::MIMI_CHOSEI, sk::meta(0, sk::IDLE, 2));
        let back = shared::signal::add(t, shared::signal::DIRS4[2]);
        srv.world.set(shared::signal::add(back, [0, -1, 0]), shared::blocks::STONE, 0);
        srv.world.set(back, shared::blocks::TARGET, 7);
        assert_eq!(srv.chosei_input(t, sk::meta(0, sk::IDLE, 2)), 7);
        srv.vibrate(Vec3::new(0.5, y as f64 + 0.5, -10.5), sk::DIE, None);
        run(&mut srv, 6);
        assert_eq!(srv.world.get(t).map(|x| sk::phase(x.1)), Some(sk::IDLE), "pas sa frequence");
        srv.vibrate(Vec3::new(0.5, y as f64 + 0.5, -10.5), sk::DAMAGE, None);
        run(&mut srv, 6);
        assert_eq!(srv.world.get(t).map(|x| sk::phase(x.1)), Some(sk::ACTIVE));
    }

    /// D13i : le joueur qui marche pres d'un mimi-goke fait hurler le sakebi-goke voisin ; celui de la profondeur
    /// l'avertit (pas plus d'une fois toutes les 200 ticks), et repond par l'obscurite ; accroupi, il passe sans
    /// bruit.
    #[test]
    fn the_sakebi_goke_warns() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        join(&mut srv, 1, [5.5, y as f64, 0.5]);
        let (s, k) = ([0, y, 0], [0, y, 4]);
        srv.world.set(s, sk::MIMI, 0);
        srv.world.set(k, sk::SAKEBI, sk::SUMMON);
        srv.vibrate(Vec3::new(5.5, y as f64, 0.5), sk::STEP, Some(Who::Player(1)));
        run(&mut srv, 6);
        assert!(srv.shrieks.contains_key(&k), "il hurle");
        assert_eq!(srv.clients[&1].warning.level, 1);
        run(&mut srv, sk::SHRIEK_TICKS);
        assert!(!srv.shrieks.contains_key(&k));
        assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::DARKNESS), "l'obscurite");
        // Encore, trop tot : il ne l'avertit pas de nouveau.
        srv.world.set(s, sk::MIMI, 0);
        srv.vibrate(Vec3::new(5.5, y as f64, 0.5), sk::STEP, Some(Who::Player(1)));
        run(&mut srv, 6);
        assert_eq!(srv.clients[&1].warning.level, 1);
        // Marcher dessus le fait hurler, apres le repos.
        run(&mut srv, 120);
        srv.step_on_sasayaki(k, Who::Player(1));
        assert_eq!(srv.clients[&1].warning.level, 2);
        // Un sakebi-goke pose par un joueur hurle sans avertir.
        let free = [-4, y, 4];
        srv.world.set(free, sk::SAKEBI, 0);
        srv.step_on_sasayaki(free, Who::Player(1));
        assert!(srv.shrieks.contains_key(&free));
        assert_eq!(srv.clients[&1].warning.level, 2);
        // Le pas du joueur : accroupi, rien.
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        srv.clients.get_mut(&1).unwrap().on_ground = true;
        srv.vibes.clear();
        for k in 1..=8 {
            srv.on_pos(1, [5.5 + k as f64 * 0.4, y as f64, 0.5], 0.0, 0.0, true);
        }
        assert!(srv.vibes.is_empty(), "accroupi, sans bruit");
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        for k in 1..=8 {
            srv.on_pos(1, [8.7 - k as f64 * 0.4, y as f64, 0.5], 0.0, 0.0, true);
        }
        assert!(srv.vibes.iter().any(|v| v.freq == sk::STEP && v.who == Some(Who::Player(1))), "ses pas");
    }
}
