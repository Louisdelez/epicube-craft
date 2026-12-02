//! Le sommeil, la mort et la reapparition, comme dans Minecraft 26.3 (ServerPlayer.startSleepInBed,
//! ServerLevel.updateSleepingPlayerList, CombatTracker, PlayerList.respawn) :
//! - le futon fixe le point de reapparition des qu'on s'y couche, de jour comme de nuit ; on ne dort que la
//!   nuit (du soir a l'aube) ou pendant l'orage, et jamais avec des monstres a moins de 8 blocs (5 en
//!   hauteur) ;
//! - couche, on attend cinq secondes ; quand assez de joueurs dorment (la regle `pourcentage_dormeurs`,
//!   100 % par defaut), la nuit passe : l'aube du lendemain, et l'averse avec ;
//! - un coup, ou se relever, reveille ;
//! - a la mort, le chat dit ce qui l'a causee ;
//! - on reapparait au futon s'il est encore la, sinon pres du point d'apparition du monde, a 10 blocs au
//!   plus (la regle `rayon_apparition`), sur un sol sur.
use super::*;

/// Cinq secondes couche avant que la nuit puisse passer.
pub const SLEEP_TICKS: u32 = 100;

/// Ce qui a blesse un joueur en dernier : le genre du degat, et qui (creature ou joueur), s'il y a quelqu'un.
#[derive(Clone)]
pub struct Cause {
    pub kind: blessure::Dmg,
    pub who: Option<String>,
    pub fall: f64,
}

/// Le nom d'une creature dans les messages de mort.
pub fn mob_label(kind: u8) -> String {
    use shared::mobs as mk;
    match kind {
        mk::COW => "un cerf",
        mk::PIG => "un sanglier",
        mk::SHEEP => "un tanuki",
        mk::CHICKEN => "une grue",
        mk::ZOMBIE => "un oni",
        mk::SKELETON => "un samouraï squelette",
        mk::SPIDER => "une tsuchigumo",
        mk::BOMBYX => "une lanterne hantée",
        mk::SHADE => "un yūrei",
        mk::BRAISIER => "un wanyūdō",
        mk::WYRM => "le Ryūjin",
        mk::VILLAGER => "un villageois",
        mk::BEE => "une mitsubachi",
        mk::OKAMI => "un ōkami",
        mk::NEKO => "un neko",
        mk::UMA => "un uma",
        mk::ROBA => "une roba",
        mk::RABA => "un raba",
        mk::KAMOSHIKA => "une kamoshika",
        mk::RAKUDA => "un rakuda",
        mk::HONE_UMA => "un hone-uma",
        mk::KUSARE_UMA => "un kusare-uma",
        mk::KARAKURI => "un karakuri",
        _ => "une créature",
    }
    .to_string()
}

/// Le message de mort (les « death messages » de Minecraft), tourne sans accord : « l'oni terrasse Aiko ».
pub fn death_message(name: &str, cause: Option<&Cause>) -> String {
    use blessure::Dmg;
    let Some(c) = cause else { return format!("{name} meurt") };
    let who = c.who.as_deref();
    match (c.kind, who) {
        (Dmg::Attack, Some(w)) => format!("{w} terrasse {name}"),
        (Dmg::Projectile, Some(w)) => format!("{w} abat {name} d'un tir"),
        (Dmg::Projectile, None) => format!("Un tir abat {name}"),
        (Dmg::Explosion, Some(w)) => format!("{w} fait sauter {name}"),
        (Dmg::Explosion, None) => format!("Une explosion emporte {name}"),
        (Dmg::Fall, _) if c.fall > 5.0 => format!("{name} tombe de trop haut"),
        (Dmg::Fall, _) => format!("{name} heurte le sol trop fort"),
        (Dmg::Lava, _) => format!("{name} a voulu nager dans la lave"),
        (Dmg::InFire, _) => format!("{name} part en fumée"),
        (Dmg::OnFire, _) => format!("Les flammes emportent {name}"),
        (Dmg::Drown, _) => format!("{name} se noie"),
        (Dmg::Starve, _) => format!("{name} meurt de faim"),
        (Dmg::Magic, Some(w)) => format!("La magie de {w} emporte {name}"),
        (Dmg::Magic, None) => format!("La magie emporte {name}"),
        (Dmg::Wither, _) => format!("La malédiction emporte {name}"),
        (Dmg::Void, _) => format!("{name} tombe hors du monde"),
        (Dmg::Thorns, Some(w)) => format!("Les épines de {w} emportent {name}"),
        (Dmg::FallingBlock, _) => format!("Une enclume écrase {name}"),
        (Dmg::Lightning, _) => format!("La foudre de Raijin frappe {name}"),
        (Dmg::Cactus, Some(w)) => format!("{name} se jette contre un saboten en fuyant {w}"),
        (Dmg::Cactus, None) => format!("Un saboten pique {name} a mort"),
        (_, Some(w)) => format!("{w} terrasse {name}"),
        _ => format!("{name} meurt"),
    }
}

impl Server {
    /// Peut-on dormir maintenant : la nuit (du soir, 12 542 ticks, a l'aube, 23 459 ticks), ou pendant l'orage.
    pub(crate) fn sleep_time(&self) -> bool {
        let t = self.time * 24000.0;
        (12542.0..23460.0).contains(&t) || (self.weather.rain && self.weather.thunder)
    }

    /// Un monstre rode-t-il a moins de 8 blocs du futon (5 en hauteur) ?
    pub(crate) fn monsters_near(&self, bed: [i32; 3]) -> bool {
        let b = Vec3::new(bed[0] as f64 + 0.5, bed[1] as f64, bed[2] as f64 + 0.5);
        self.mobs.iter().any(|m| shared::mobs::hostile(m.kind) && m.hp > 0.0 && (m.pos.x - b.x).abs() <= 8.0 && (m.pos.z - b.z).abs() <= 8.0 && (m.pos.y - b.y).abs() <= 5.0)
    }

    /// Se coucher dans le futon `bed`.
    pub(crate) fn lie_down(&mut self, id: u32, bed: [i32; 3]) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        // Le futon devient le point de reapparition, de jour comme de nuit.
        let fresh = c.home != Some(bed_spot(bed));
        c.home = Some(bed_spot(bed));
        if fresh {
            self.info(id, "Point de réapparition défini");
        }
        if !self.sleep_time() {
            self.info(id, "On ne dort que la nuit ou pendant l'orage");
            return;
        }
        if self.monsters_near(bed) {
            self.info(id, "Impossible de dormir : des monstres rôdent tout près");
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.sleeping = Some((bed, 0));
        let at = bed_spot(bed);
        c.pos = at;
        c.prev = at;
        c.fall_peak = at[1];
        c.send(ServerMsg::Sleep { bed: Some(at) });
        self.act(id, act::SLEEP);
    }

    /// Se relever (ou etre reveille).
    pub(crate) fn wake(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some((_, slept)) = c.sleeping.take() else { return };
        c.send(ServerMsg::Sleep { bed: None });
        self.act(id, act::WAKE);
        // Ses neko se levent du futon, et lui laissent parfois un cadeau (voir `compagnons`).
        self.cat_gifts(id, slept);
    }

    /// Chaque tick : les dormeurs comptent leurs ticks ; quand assez dorment depuis cinq secondes, la nuit
    /// passe. Un futon casse reveille celui qui y dormait.
    pub(crate) fn tick_sleep(&mut self) {
        let sleepers: Vec<(u32, [i32; 3])> = self.clients.iter().filter_map(|(id, c)| c.sleeping.map(|(b, _)| (*id, b))).collect();
        if sleepers.is_empty() {
            return;
        }
        for (id, bed) in &sleepers {
            let gone = self.clients.get(id).is_none_or(|c| c.dead || c.dim != 0);
            self.enter(0);
            if gone || !self.world.get(*bed).is_some_and(|(b, _)| b == blocks::BED) {
                self.wake(*id);
            }
        }
        for c in self.clients.values_mut() {
            if let Some((_, t)) = c.sleeping.as_mut() {
                *t += 1;
            }
        }
        // Qui compte : les joueurs de la surface qui ne sont pas spectateurs.
        let players: Vec<&Client> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == 0 && c.mode != shared::rules::SPECTATOR).collect();
        let asleep = players.iter().filter(|c| c.sleeping.is_some_and(|(_, t)| t >= SLEEP_TICKS)).count();
        let lying = players.iter().filter(|c| c.sleeping.is_some()).count();
        let need = ((players.len() * self.game.get(shared::gamerules::SLEEPING_PERCENTAGE) as usize).div_ceil(100)).max(1);
        // Ou en est-on : « 1/2 joueurs dorment ».
        if self.tick % 20 == 0 && players.len() > 1 {
            let text = format!("{lying}/{need} joueurs dorment");
            for c in self.clients.values().filter(|c| c.sleeping.is_some()) {
                c.send(ServerMsg::Info { text: text.clone() });
            }
        }
        if asleep >= need && self.sleep_time() {
            // L'aube du lendemain ; l'averse passe avec la nuit.
            self.enter(0);
            self.time = 0.0;
            self.day += 1;
            let day = self.day;
            self.broadcast_all(ServerMsg::Time { time: 0.0, day }, None);
            (self.weather.rain, self.weather.thunder, self.weather.rain_t, self.weather.thunder_t) = (false, false, 0, 0);
            self.send_weather();
            for (id, _) in sleepers {
                self.wake(id);
            }
        }
    }

    /// Ou reapparaitre : au futon s'il est encore la, sinon pres du point d'apparition du monde.
    pub(crate) fn respawn_point(&mut self, id: u32) -> [f64; 3] {
        let home = self.clients.get(&id).and_then(|c| c.home);
        if let Some(h) = home {
            self.enter(0);
            let bed = [h[0].floor() as i32, (h[1] - 0.6).round() as i32, h[2].floor() as i32];
            if self.world.get(bed).is_some_and(|(b, _)| b == blocks::BED) {
                return h;
            }
            if let Some(c) = self.clients.get_mut(&id) {
                c.home = None;
            }
            self.info(id, "Votre futon a disparu, ou il est bloqué");
        }
        self.spawn_spot()
    }

    /// Un point sur pres du point d'apparition du monde, a `rayon_apparition` blocs au plus (10 par defaut) :
    /// une colonne au hasard dont le sol est solide et sec.
    pub(crate) fn spawn_spot(&mut self) -> [f64; 3] {
        let base = self.spawn;
        let r = self.game.get(shared::gamerules::RESPAWN_RADIUS);
        if r == 0 {
            return base;
        }
        self.enter(0);
        for _ in 0..20 {
            let (x, z) = (base[0].floor() as i32 + self.rng.range(-r, r + 1), base[2].floor() as i32 + self.rng.range(-r, r + 1));
            self.world.ensure((x >> 4, z >> 4));
            let top = (1..H as i32).rev().find(|&y| self.world.get([x, y, z]).is_some_and(|(b, _)| b != AIR));
            let Some(y) = top else { continue };
            let ground = self.world.get([x, y, z]).map_or(AIR, |g| g.0);
            if blocks::solid(ground, 0) && !matches!(ground, WATER | LAVA) {
                return [x as f64 + 0.5, y as f64 + 1.0, z as f64 + 0.5];
            }
        }
        base
    }
}

/// Ou se tient un joueur couche dans le futon `bed`.
pub fn bed_spot(bed: [i32; 3]) -> [f64; 3] {
    [bed[0] as f64 + 0.5, bed[1] as f64 + 0.6, bed[2] as f64 + 0.5]
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for key in [(0, -1), (0, 0), (0, 1), (-1, 0), (1, 0), (-1, -1), (1, 1), (-1, 1), (1, -1)] {
            srv.world.ensure(key);
        }
        for dz in -12..=12 {
            for dx in -12..=12 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.spawn = [8.5, 301.0, 8.5];
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, id: u32, at: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, at);
        cl.ready = true;
        cl.on_ground = true;
        cl.name = format!("Joueur{id}");
        srv.clients.insert(id, cl);
        rx
    }

    #[test]
    fn sleeping_needs_the_night_quiet_and_five_seconds() {
        let (mut srv, c) = lab();
        let bed = [c[0] + 1, c[1], c[2]];
        srv.world.set(bed, blocks::BED, 0);
        let _a = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        // Le jour : le point de reapparition change, mais on ne dort pas.
        srv.time = 0.25;
        srv.on_msg(1, ClientMsg::Use { target: Some((bed, [bed[0], bed[1] + 1, bed[2]])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].home, Some(bed_spot(bed)));
        assert!(srv.clients[&1].sleeping.is_none());
        // La nuit, avec un oni tout pres : pas de sommeil.
        srv.time = 0.75;
        srv.spawn_mob(shared::mobs::ZOMBIE, Vec3::new(bed[0] as f64 + 4.5, bed[1] as f64, bed[2] as f64 + 0.5), 0.0, 20.0);
        srv.lie_down(1, bed);
        assert!(srv.clients[&1].sleeping.is_none());
        srv.mobs.clear();
        // Seul : cinq secondes couche, et c'est l'aube du lendemain.
        let day = srv.day;
        srv.set_weather(1, 5000);
        srv.lie_down(1, bed);
        assert!(srv.clients[&1].sleeping.is_some());
        for _ in 0..SLEEP_TICKS - 1 {
            srv.tick_sleep();
        }
        assert_eq!(srv.day, day, "pas encore");
        srv.tick_sleep();
        srv.tick_sleep();
        assert_eq!((srv.day, srv.time), (day + 1, 0.0));
        assert!(!srv.weather.rain && srv.clients[&1].sleeping.is_none(), "l'averse est passee, on est debout");
        // Deux joueurs : il faut que tous dorment (100 %), sauf a baisser la regle.
        srv.time = 0.75;
        let _b = player(&mut srv, 2, [c[0] as f64 + 3.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.lie_down(1, bed);
        for _ in 0..200 {
            srv.tick_sleep();
        }
        assert_eq!(srv.day, day + 1, "le second joueur veille");
        srv.game.0[shared::gamerules::SLEEPING_PERCENTAGE] = 50;
        srv.tick_sleep();
        assert_eq!(srv.day, day + 2);
        // Un coup reveille.
        srv.time = 0.75;
        srv.lie_down(1, bed);
        srv.hurt(1, 1.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        assert!(srv.clients[&1].sleeping.is_none());
    }

    #[test]
    fn death_messages_and_respawn() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.blame = Some(mob_label(shared::mobs::ZOMBIE));
        srv.hurt(1, 30.0, blessure::Dmg::Attack, Vec3::ZERO, false, 0);
        srv.kill(1);
        let said: Vec<String> = rx.try_iter().filter_map(|m| if let ServerMsg::Chat { text, .. } = m { Some(text) } else { None }).collect();
        assert!(said.iter().any(|t| t == "un oni terrasse Joueur1"), "{said:?}");
        assert_eq!(death_message("Aiko", Some(&Cause { kind: blessure::Dmg::Fall, who: None, fall: 12.0 })), "Aiko tombe de trop haut");
        assert_eq!(death_message("Aiko", Some(&Cause { kind: blessure::Dmg::Lava, who: None, fall: 0.0 })), "Aiko a voulu nager dans la lave");
        // Au futon s'il est la ; sinon pres du point d'apparition, a 10 blocs au plus.
        let bed = [c[0] + 3, c[1], c[2] + 3];
        srv.world.set(bed, blocks::BED, 0);
        srv.clients.get_mut(&1).unwrap().home = Some(bed_spot(bed));
        srv.respawn(1);
        assert_eq!(srv.clients[&1].pos, bed_spot(bed));
        srv.kill(1);
        srv.world.set(bed, AIR, 0);
        srv.respawn(1);
        let p = srv.clients[&1].pos;
        assert!((p[0] - srv.spawn[0]).abs() <= 10.5 && (p[2] - srv.spawn[2]).abs() <= 10.5, "{p:?}");
        assert!(srv.clients[&1].home.is_none(), "le futon perdu est oublie");
    }
}
