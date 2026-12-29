//! L'experience en orbes (hitodama vertes), comme les ExperienceOrb de Minecraft 26.3 :
//! - les points se repartissent en orbes de 2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3 ou 1 points ;
//! - une orbe tombe, rebondit a peine, flotte dans l'eau, et file vers le joueur le plus proche a 8 blocs
//!   (d'autant plus vite qu'il est pres) ; elle s'eteint au bout de 5 minutes ;
//! - une nouvelle orbe peut se fondre dans une voisine de meme valeur, et les orbes voisines de meme
//!   valeur se reunissent toutes les secondes (une paire sur 40, comme dans Minecraft) ;
//! - un joueur qui la touche la prend, une tous les 2 ticks ; le Raccommodage d'un objet porte, tenu ou
//!   dans la main gauche (tire au hasard parmi les abimes) prend d'abord sa part : 2 points de reparation
//!   par point d'experience ;
//! - un joueur qui meurt laisse 7 points par niveau, 100 au plus.
use super::*;
use shared::orb;

pub struct Orb {
    pub id: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub value: u32,
    /// Orbes fondues en une seule.
    pub count: u32,
    pub age: u32,
    /// Le joueur suivi, et ce que les joueurs en savent (ticks depuis le dernier envoi).
    pub follow: Option<u32>,
    pub told: u32,
}

impl Server {
    /// Repand `xp` points en orbes en `at` (ExperienceOrb.award).
    pub(crate) fn spawn_xp(&mut self, at: Vec3, xp: u32) {
        for value in orb::split(xp) {
            // Une orbe de meme valeur tout pres l'accueille parfois (une chance sur 40 pour chacune).
            let r = self.rng.range(0, 40) as i64;
            let near = |p: Vec3| (p.x - at.x).abs() <= 1.25 && (p.y - at.y).abs() <= 1.25 && (p.z - at.z).abs() <= 1.25;
            if let Some(o) = self.world.orbs.iter_mut().find(|o| o.value == value && (o.id as i64 - r).rem_euclid(40) == 0 && near(o.pos)) {
                o.count += 1;
                o.age = 0;
                continue;
            }
            let vel = Vec3::new((self.rng.d() * 0.2 - 0.1) * 2.0, self.rng.d() * 0.2 * 2.0, (self.rng.d() * 0.2 - 0.1) * 2.0) * 20.0;
            let id = self.next_drop;
            self.next_drop += 1;
            self.broadcast(ServerMsg::OrbSpawn { id, pos: at.to_array(), vel: vel.to_array(), value }, None);
            self.world.orbs.push(Orb { id, pos: at, vel, value, count: 1, age: 0, follow: None, told: 0 });
        }
    }

    /// Un tick de toutes les orbes de ce monde : mouvement, fusion, ramassage.
    pub(crate) fn tick_orbs(&mut self) {
        for c in self.clients.values_mut() {
            c.xp_delay = c.xp_delay.saturating_sub(1);
        }
        if self.world.orbs.is_empty() {
            return;
        }
        let dim = self.dim;
        let players: Vec<(u32, Vec3)> =
            self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && c.mode != shared::rules::SPECTATOR).map(|(id, c)| (*id, Vec3::from(c.pos))).collect();
        let mut orbs = std::mem::take(&mut self.world.orbs);
        let mut gone: HashSet<u32> = HashSet::new();
        let mut msgs = Vec::new();
        for o in orbs.iter_mut() {
            o.age += 1;
            if o.age >= orb::LIFE_TICKS || o.pos.y < shared::terre::sous_tout(dim, 64.0) {
                gone.insert(o.id);
                continue;
            }
            // Le joueur suivi : garde tant qu'il est a 8 blocs, sinon le plus proche.
            let mid = |p: Vec3| p + Vec3::Y * (1.62 / 2.0);
            let keep = o.follow.and_then(|f| players.iter().find(|(id, _)| *id == f)).filter(|(_, p)| mid(*p).distance_squared(o.pos) <= 64.0);
            let before = o.follow;
            o.follow = match keep {
                Some((id, _)) => Some(*id),
                None => players.iter().map(|(id, p)| (*id, mid(*p).distance_squared(o.pos))).filter(|(_, d)| *d <= 64.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(id, _)| id),
            };
            let target = o.follow.and_then(|f| players.iter().find(|(id, _)| *id == f)).map(|(_, p)| mid(*p));
            let wet = self.world.get([o.pos.x.floor() as i32, (o.pos.y + 0.25).floor() as i32, o.pos.z.floor() as i32]).is_some_and(|(b, _)| b == WATER);
            if self.world.get([o.pos.x.floor() as i32, o.pos.y.floor() as i32, o.pos.z.floor() as i32]).is_some_and(|(b, _)| b == LAVA) {
                // Dans la lave, elle saute au hasard.
                o.vel = Vec3::new((self.rng.d() - self.rng.d()) * 0.2, 0.2, (self.rng.d() - self.rng.d()) * 0.2) * 20.0;
            }
            orb::step(&self.world, &mut o.pos, &mut o.vel, target, wet);
            // Les joueurs suivent son vol : a chaque changement de cible, puis deux fois par seconde.
            o.told += 1;
            if before != o.follow || (o.follow.is_some() && o.told >= 10) {
                o.told = 0;
                msgs.push(ServerMsg::OrbMove { id: o.id, pos: o.pos.to_array(), vel: o.vel.to_array() });
            }
        }
        // Les orbes voisines de meme valeur se reunissent, une fois par seconde.
        let n = orbs.len();
        for i in 0..n {
            if gone.contains(&orbs[i].id) || orbs[i].value >= 2477 || orbs[i].age % 20 != 1 {
                continue;
            }
            for j in 0..n {
                if i == j || gone.contains(&orbs[j].id) {
                    continue;
                }
                let (a, b) = (&orbs[i], &orbs[j]);
                let close = (a.pos.x - b.pos.x).abs() <= 1.0 && (a.pos.y - b.pos.y).abs() <= 1.0 && (a.pos.z - b.pos.z).abs() <= 1.0;
                if close && a.value == b.value && (b.id as i64 - a.id as i64).rem_euclid(40) == 0 {
                    let (count, age) = (b.count, b.age);
                    orbs[i].count += count;
                    orbs[i].age = orbs[i].age.min(age);
                    gone.insert(orbs[j].id);
                }
            }
        }
        // Le ramassage : une orbe tous les 2 ticks par joueur.
        let mut taken: Vec<(u32, u32)> = Vec::new();
        for o in orbs.iter_mut() {
            if gone.contains(&o.id) {
                continue;
            }
            for (id, p) in &players {
                let touch = (o.pos.x - p.x).abs() < 0.3 + orb::HW && (o.pos.z - p.z).abs() < 0.3 + orb::HW && o.pos.y < p.y + 1.8 && o.pos.y + orb::H > p.y;
                let Some(c) = self.clients.get_mut(id).filter(|c| touch && c.xp_delay == 0) else { continue };
                c.xp_delay = 2;
                taken.push((*id, o.value));
                o.count -= 1;
                if o.count == 0 {
                    gone.insert(o.id);
                    break;
                }
            }
        }
        orbs.retain(|o| !gone.contains(&o.id));
        orbs.append(&mut self.world.orbs);
        self.world.orbs = orbs;
        for id in gone {
            msgs.push(ServerMsg::OrbRemove { id });
        }
        for m in msgs {
            self.broadcast(m, None);
        }
        for (id, value) in taken {
            self.take_orb(id, value);
        }
    }

    /// Un joueur prend une orbe : le Raccommodage d'abord, le reste en experience.
    fn take_orb(&mut self, id: u32, value: u32) {
        let left = self.mend(id, value);
        self.give_xp(id, left);
        // Tout parti dans le Raccommodage : le tintement quand meme.
        if left == 0 {
            if let Some(c) = self.clients.get(&id) {
                let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32 + 1, c.pos[2].floor() as i32];
                c.send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::XP, pitch: 0 });
            }
        }
    }

    /// Le Raccommodage (repairPlayerItems) : un objet abime au hasard, parmi ceux qui portent l'enchantement
    /// (tenu, main gauche, armure), se repare de 2 par point ; renvoie les points qui restent.
    pub(crate) fn mend(&mut self, id: u32, value: u32) -> u32 {
        let mut value = value;
        loop {
            if value == 0 {
                return 0;
            }
            let pick = self.rng.d();
            let Some(c) = self.clients.get_mut(&id) else { return value };
            let sel = c.sel;
            let mut slots: Vec<&mut Stack> = std::iter::once(&mut c.inv[sel])
                .chain(std::iter::once(&mut c.offhand))
                .chain(c.armor.iter_mut())
                .flatten()
                .filter(|st| st.ench.level(shared::ench::MENDING) > 0 && st.dur < items::max_dur(st.id))
                .collect();
            if slots.is_empty() {
                return value;
            }
            let k = ((pick * slots.len() as f64) as usize).min(slots.len() - 1);
            let st = &mut slots[k];
            let repair = (value * 2).min((items::max_dur(st.id) - st.dur) as u32);
            st.dur += repair as u16;
            c.inv_dirty = true;
            let rest = value - repair * value / (value * 2);
            if repair == 0 || rest == value {
                return rest;
            }
            value = rest;
        }
    }

    /// Le four ouvert par ce joueur, et ce qu'il y a dans sa sortie.
    pub(crate) fn furnace_out(&self, id: u32) -> Option<([i32; 3], u8)> {
        let Win::Furnace(p) = self.clients.get(&id)?.window else { return None };
        Some((p, self.world.furnaces.get(&p)?.output.map_or(0, |s| s.n)))
    }

    /// Rend au joueur, en orbes a ses pieds, l'experience amassee par le four (la part fractionnaire au hasard).
    pub(crate) fn pop_furnace_xp(&mut self, id: u32, p: [i32; 3]) {
        let Some(xp) = self.world.furnace_xp.remove(&p) else { return };
        let n = xp.floor() as u32 + (self.rng.d() < xp.fract()) as u32;
        if let Some(c) = self.clients.get(&id) {
            let at = Vec3::from(c.pos) + Vec3::Y * 0.5;
            self.spawn_xp(at, n);
        }
    }

    /// Les orbes de ce monde, pour un joueur qui arrive.
    pub(crate) fn orb_msgs(&self) -> Vec<ServerMsg> {
        self.world.orbs.iter().map(|o| ServerMsg::OrbSpawn { id: o.id, pos: o.pos.to_array(), vel: o.vel.to_array(), value: o.value }).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for key in [(0, -1), (0, 0), (0, 1)] {
            srv.world.ensure(key);
        }
        for dz in -12..=12 {
            for dx in -7..=7 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=5 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, at: Vec3) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        rx
    }

    fn ticks(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick_orbs();
        }
    }

    #[test]
    fn orbs_fly_to_the_nearest_player_and_are_taken_one_every_two_ticks() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5));
        // 100 points en orbes de 73, 17, 7 et 3, a trois blocs et demi.
        srv.spawn_xp(Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 4.0), 100);
        assert_eq!(srv.world.orbs.iter().map(|o| o.value * o.count).sum::<u32>(), 100);
        assert!(rx.try_iter().filter(|m| matches!(m, ServerMsg::OrbSpawn { .. })).count() >= 1);
        ticks(&mut srv, 3);
        assert_eq!(srv.clients[&1].xp, 0, "elles ne sont pas encore arrivees");
        // Au sol, elles rampent d'abord (le sol freine), puis filent quand le joueur est pres.
        ticks(&mut srv, 300);
        assert!(srv.world.orbs.is_empty(), "toutes prises : {:?}", srv.world.orbs.iter().map(|o| o.pos).collect::<Vec<_>>());
        assert_eq!(srv.clients[&1].xp, 100);
        // Loin de tout joueur (plus de 8 blocs), une orbe reste ou elle tombe.
        srv.spawn_xp(Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 9.4), 3);
        ticks(&mut srv, 100);
        assert_eq!(srv.world.orbs.len(), 1);
        let o = &srv.world.orbs[0];
        assert!((o.pos.y - (c[1] as f64)).abs() < 0.01, "posee au sol : {:?}", o.pos);
        // Elle s'eteint au bout de 5 minutes.
        ticks(&mut srv, 6000);
        assert!(srv.world.orbs.is_empty());
    }

    #[test]
    fn several_orbs_at_once_are_taken_two_ticks_apart() {
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _rx = player(&mut srv, at);
        for _ in 0..5 {
            srv.spawn_xp(at + Vec3::Y * 0.3, 1);
        }
        let n0 = srv.world.orbs.iter().map(|o| o.count).sum::<u32>();
        assert_eq!(n0, 5);
        ticks(&mut srv, 1);
        assert_eq!(srv.clients[&1].xp, 1, "une seule orbe au premier tick");
        ticks(&mut srv, 2);
        assert_eq!(srv.clients[&1].xp, 2, "puis une tous les 2 ticks");
        ticks(&mut srv, 20);
        assert_eq!(srv.clients[&1].xp, 5);
    }

    #[test]
    fn mending_takes_its_share_first() {
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _rx = player(&mut srv, at);
        let pick = items::tool_id(items::PICK, 2);
        let max = items::max_dur(pick);
        let mut st = Stack::new(pick, 1);
        st.dur = max - 10;
        st.ench = st.ench.with(shared::ench::MENDING, 1);
        srv.clients.get_mut(&1).unwrap().offhand = Some(st);
        // 7 points : 5 reparent les 10 crans, 2 vont a l'experience.
        let left = srv.mend(1, 7);
        assert_eq!(left, 2);
        assert_eq!(srv.clients[&1].offhand.unwrap().dur, max);
        assert_eq!(srv.mend(1, 7), 7, "plus rien a reparer");
    }

    #[test]
    fn death_leaves_seven_points_per_level_at_most_a_hundred() {
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _rx = player(&mut srv, at);
        srv.clients.get_mut(&1).unwrap().xp = shared::ench::points_for(5) + 3;
        srv.kill(1);
        srv.flush();
        assert_eq!(srv.world.orbs.iter().map(|o| o.value * o.count).sum::<u32>(), 35);
        assert_eq!(srv.clients[&1].xp, 0);
        let (mut srv, _) = lab();
        let _rx = player(&mut srv, at);
        srv.clients.get_mut(&1).unwrap().xp = shared::ench::points_for(30);
        srv.kill(1);
        srv.flush();
        assert_eq!(srv.world.orbs.iter().map(|o| o.value * o.count).sum::<u32>(), 100);
    }

    #[test]
    fn the_furnace_gives_back_its_experience_when_emptied() {
        let (mut srv, c) = lab();
        let at = Vec3::new(c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5);
        let _rx = player(&mut srv, at);
        let f = [c[0] + 2, c[1], c[2]];
        srv.world.set(f, FURNACE, 0);
        srv.world.furnaces.entry(f).or_default();
        {
            let fu = srv.world.furnaces.get_mut(&f).unwrap();
            fu.input = Some(Stack::new(items::NENDO_BALL, 20));
            fu.fuel = Some(Stack::new(items::COAL, 1));
        }
        for _ in 0..(20.0 * craft::COOK_TIME / DT) as usize + 40 {
            srv.tick_furnaces();
        }
        assert_eq!(srv.world.furnaces[&f].output.map(|s| s.n), Some(20));
        let xp = 20.0 * craft::smelt_xp(items::NENDO_BALL);
        assert!((srv.world.furnace_xp[&f] - xp).abs() < 1e-6);
        srv.open_window(1, Win::Furnace(f));
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Cont(2), right: false, shift: false });
        let sortis = srv.world.orbs.iter().map(|o| o.value * o.count).sum::<u32>() as f64;
        assert!((sortis - xp).abs() <= 1.0, "{xp} points sortent en orbes : {sortis}");
        assert!(srv.world.furnace_xp.get(&f).is_none());
    }
}
