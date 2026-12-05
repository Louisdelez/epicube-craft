//! Le sommeil, la mort et la reapparition, comme dans Minecraft 26.3 (ServerPlayer.startSleepInBed,
//! AbstractBedBlock, ServerLevel.updateSleepingPlayerList, CombatTracker, PlayerList.respawn) :
//! - le futon tient en deux cases, le pied et le chevet ; on s'y couche d'ou qu'on le touche, a trois blocs au
//!   plus (deux en hauteur), s'il n'est ni occupe ni encombre (un bloc plein juste au-dessus) ;
//! - le futon fixe le point de reapparition des qu'on s'y couche, de jour comme de nuit ; on ne dort que la
//!   nuit (du soir a l'aube) ou pendant l'orage, et jamais avec des monstres a moins de 8 blocs (5 en
//!   hauteur), sauf en creatif ;
//! - la natte goza (le lit de paille) fait passer la nuit sans fixer le point de reapparition, et se defait
//!   quand on la quitte ;
//! - au reveil, on se releve a cote du futon, la ou il y a la place (AbstractBedBlock.findStandUpPosition) ;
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
        mk::YUKI_BUSHI => "un yuki-bushi",
        mk::DORO_BUSHI => "un doro-bushi",
        mk::KARE_BUSHI => "un kare-bushi",
        mk::JOROGUMO => "une jorōgumo",
        mk::NUPPEPPO => "un nuppeppō",
        mk::YOGAN_NUPPE => "un yōgan-nuppeppō",
        mk::GASHADOKURO => "un gashadokuro",
        mk::YAMA_INOSHISHI => "un yama-inoshishi",
        mk::TATARIGAMI => "un tatari-gami",
        mk::INOSHISHI_BITO => "un inoshishi-bito",
        mk::INOSHISHI_MUSHA => "un inoshishi-musha",
        mk::YOGAN_GANI => "un yogan-gani",
        mk::YAMAUBA => "une yamauba",
        mk::ISHI_MUSHI => "un ishi-mushi",
        mk::TAMA_MUSHI => "une tama-mushi",
        mk::REISEKI => "un cristal reiseki",
        mk::SAZAE_ONI => "une sazae-oni",
        mk::OROCHI => "Orochi",
        mk::KURAONI => "Kuraoni",
        mk::MAKURA => "un makura-gaeshi",
        mk::TSUKIMONO => "un tsukimono",
        mk::SPIDER => "une tsuchigumo",
        mk::BOMBYX => "une lanterne hantée",
        mk::SHADE => "un yūrei",
        mk::KODAMA_MOB => "un kodama",
        mk::KAMAITACHI => "un kamaitachi",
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
        mk::MIIRA_RAKUDA => "un miira-rakuda",
        mk::SHACHIHOKO => "un shachihoko",
        mk::O_SHACHIHOKO => "un o-shachihoko",
        mk::IO_MOCHI => "un io-mochi",
        mk::NIO => "un Nio",
        mk::NOBUSHI => "un nobushi",
        mk::SANZOKU => "un sanzoku",
        mk::ONMYOJI => "un onmyōji",
        mk::SHIKIGAMI => "un shikigami",
        mk::KIBA => "les kiba d'un onmyōji",
        mk::USHI_ONI => "un ushi-oni",
        mk::GAKI => "un gaki",
        mk::OKUBI => "un ōkubi",
        mk::YUKI_DARUMA => "un yuki-daruma",
        mk::GYOSHONIN => "un gyoshonin",
        mk::KARAKURI => "un karakuri",
        mk::IKA => "un ika",
        mk::HOTARU_IKA => "une hotaru-ika",
        mk::SABA => "un saba",
        mk::SAKE => "un sake",
        mk::FUGU => "un fugu",
        mk::NETTAIGYO => "un nettaigyo",
        mk::USAGI => "un usagi",
        mk::YAGI => "un yagi",
        mk::UMIGAME => "une umigame",
        mk::PANDA => "un panda",
        mk::HIGUMA => "un higuma",
        mk::GAMA => "un gama",
        mk::OTAMA => "un otamajakushi",
        mk::KOMORI => "une komori",
        mk::KOKE_SHIKA => "un koke-shika",
        mk::BAKU => "un baku",
        mk::SENZANKO => "un senzankō",
        mk::KITSUNE => "un kitsune",
        mk::MEJIRO => "un mejiro",
        mk::YAMANEKO => "un yamaneko",
        mk::IRUKA => "un iruka",
        mk::OSANSHOUO => "un ōsanshōuo",
        mk::OMUGAI => "un ōmugai",
        mk::KUSARE_OMUGAI => "un kusare-ōmugai",
        mk::SANGO_OMUGAI => "un sango-ōmugai",
        mk::KESARAN => "un kesaran-pasaran",
        mk::SUNA_ONI => "un suna-oni",
        mk::FUNAYUREI => "un funayūrei",
        mk::YOROI_KAKE => "un yoroi-kake",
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
        (Dmg::FlyIntoWall, _) => format!("{name} se fracasse contre un mur en plein vol"),
        (Dmg::Kokemomo, _) => format!("{name} se pique a mort dans un buisson de kokemomo"),
        (Dmg::Stalactite, _) => format!("Une concretion qui tombe transperce {name}"),
        (Dmg::Stalagmite, _) => format!("{name} s'empale sur une concretion"),
        (Dmg::HotFloor, Some(w)) => format!("{name} marche sur la roche ardente en fuyant {w}"),
        (Dmg::HotFloor, None) => format!("{name} decouvre que le sol est de la roche ardente"),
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
        // Le gaki ne tient eveille que fache (ZombifiedPiglin.isPreventingPlayerRest).
        self.mobs.iter().any(|m| shared::mobs::hostile(m.kind) && (m.kind != shared::mobs::GAKI || m.gaki.at.is_some()) && m.hp > 0.0 && (m.pos.x - b.x).abs() <= 8.0 && (m.pos.z - b.z).abs() <= 8.0 && (m.pos.y - b.y).abs() <= 5.0)
    }

    /// Les deux moities du futon (ou de la natte goza) dont `pos` est une moitie : le chevet, puis le pied. Un futon
    /// d'avant, d'une seule case, est a la fois l'un et l'autre. None si ce n'est pas un futon, ou si l'autre moitie
    /// manque.
    pub(crate) fn bed_halves(&self, pos: [i32; 3]) -> Option<([i32; 3], [i32; 3])> {
        let (b, m) = self.world.get(pos).filter(|(b, _)| blocks::is_bed(*b))?;
        if m & blocks::BED_PAIR == 0 {
            return Some((pos, pos));
        }
        let other = shared::signal::add(pos, blocks::bed_other(m));
        // La meme sorte de futon, tournee de meme, et l'autre moitie.
        self.world.get(other).filter(|(ob, om)| *ob == b && (om ^ m) & (blocks::BED_HEAD | blocks::BED_PAIR | 3) == blocks::BED_HEAD)?;
        Some(if m & blocks::BED_HEAD != 0 { (pos, other) } else { (other, pos) })
    }

    /// Marque le futon occupe ou libre, sur ses deux moities.
    fn set_occupied(&mut self, head: [i32; 3], on: bool) {
        let Some((head, foot)) = self.bed_halves(head) else { return };
        for p in [head, foot] {
            if let Some((b, m)) = self.world.get(p) {
                let nm = if on { m | blocks::BED_OCCUPIED } else { m & !blocks::BED_OCCUPIED };
                if nm != m {
                    self.world.set(p, b, nm);
                }
            }
        }
    }

    /// Se coucher dans le futon dont `bed` est une moitie.
    pub(crate) fn lie_down(&mut self, id: u32, bed: [i32; 3]) {
        let Some((head, foot)) = self.bed_halves(bed) else { return };
        let Some((b, _)) = self.world.get(head) else { return };
        let Some(c) = self.clients.get(&id) else { return };
        if c.sleeping.is_some() || c.dead {
            return;
        }
        // Quelqu'un y dort deja (on s'en tient aux dormeurs : la marque du futon, elle, peut dater).
        if self.clients.iter().any(|(o, c)| *o != id && c.sleeping.is_some_and(|(at, _)| at == head)) {
            self.info(id, "Ce futon est occupé");
            return;
        }
        // Trop loin de ses deux moities : plus de trois blocs, ou plus de deux en hauteur.
        let (pos, creative) = (c.pos, c.mode == shared::rules::CREATIVE);
        let reach = |p: [i32; 3]| (pos[0] - p[0] as f64 - 0.5).abs() <= 3.0 && (pos[1] - p[1] as f64).abs() <= 2.0 && (pos[2] - p[2] as f64 - 0.5).abs() <= 3.0;
        if !reach(head) && !reach(foot) {
            self.info(id, "Impossible de se reposer : le futon est trop loin");
            return;
        }
        // Un bloc plein au-dessus du chevet ou du pied : on ne peut pas s'y etendre.
        let blocked = |p: [i32; 3]| self.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(a, _)| blocks::opaque(a));
        if blocked(head) || blocked(foot) {
            self.info(id, "Ce futon est encombré");
            return;
        }
        // Le futon devient le point de reapparition, de jour comme de nuit ; pas la natte goza.
        if b != blocks::GOZA {
            let Some(c) = self.clients.get_mut(&id) else { return };
            let fresh = c.home != Some(bed_spot(head));
            c.home = Some(bed_spot(head));
            if fresh {
                self.info(id, "Point de réapparition défini");
            }
        }
        if !self.sleep_time() {
            self.info(id, "On ne dort que la nuit ou pendant l'orage");
            return;
        }
        if !creative && self.monsters_near(head) {
            self.info(id, "Impossible de dormir : des monstres rôdent tout près");
            return;
        }
        // Un villageois y dormait : il se leve (et cherchera un autre futon).
        self.evict_sleeper(head);
        self.set_occupied(head, true);
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.sleeping = Some((head, 0));
        // Se coucher remet a zero le temps sans repos (le makura-gaeshi ne vient plus).
        c.rest = 0;
        let at = sleep_spot(head, foot, b == blocks::GOZA);
        c.pos = at;
        c.prev = at;
        c.fall_peak = at[1];
        c.send(ServerMsg::Sleep { bed: Some(at) });
        self.act(id, act::SLEEP);
    }

    /// Se relever (ou etre reveille) : on se retrouve debout a cote du futon, qui redevient libre ; la natte goza
    /// se defait (sa regle `destroy_on_leave`).
    pub(crate) fn wake(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some((head, slept)) = c.sleeping.take() else { return };
        c.send(ServerMsg::Sleep { bed: None });
        let (yaw, gone) = (c.yaw, c.dead || c.dim != 0);
        self.act(id, act::WAKE);
        let back = self.dim;
        self.enter(0);
        if let Some((head, foot)) = self.bed_halves(head) {
            self.set_occupied(head, false);
            let goza = self.world.get(head).is_some_and(|(b, _)| b == blocks::GOZA);
            if !gone {
                // A defaut de place autour, on se releve sur le futon meme.
                let up = self.stand_up_spot(head, foot, yaw).unwrap_or([head[0] as f64 + 0.5, head[1] as f64 + 1.1, head[2] as f64 + 0.5]);
                if let Some(c) = self.clients.get_mut(&id) {
                    c.pos = up;
                    c.prev = up;
                    c.fall_peak = up[1];
                    c.send(ServerMsg::Teleport { pos: up });
                }
            }
            if goza {
                self.world.set(head, AIR, 0);
                self.world.set(foot, AIR, 0);
            }
        }
        self.enter(back);
        // Ses neko se levent du futon, et lui laissent parfois un cadeau (voir `compagnons`).
        self.cat_gifts(id, slept);
    }

    /// Ou se tenir debout dans la case `cell` (DismountHelper.findSafeDismountLocation) : sur ce qu'elle contient
    /// de bas, sinon sur le bloc du dessous ; il faut un appui, la place d'un joueur, et, avec `safe`, rien qui
    /// brule ou pique.
    fn stand_in(&self, cell: [i32; 3], safe: bool) -> Option<[f64; 3]> {
        let danger = |b: blocks::B| matches!(b, LAVA | blocks::FIRE | blocks::CACTUS | blocks::EMBER | blocks::ONIBI);
        let (b, m) = self.world.get(cell)?;
        if safe && danger(b) {
            return None;
        }
        let top = |b: blocks::B, m: u8, p: [i32; 3]| {
            let near = |dx: i32, dz: i32| self.world.get([p[0] + dx, p[1], p[2] + dz]).unwrap_or((AIR, 0));
            blocks::boxes_in(b, m, true, near).iter().map(|x| x[4] as f64).fold(f64::NEG_INFINITY, f64::max)
        };
        let under = [cell[0], cell[1] - 1, cell[2]];
        let mut floor = if blocks::solid(b, m) { top(b, m, cell) } else { f64::NEG_INFINITY };
        if floor == f64::NEG_INFINITY {
            let (ub, um) = self.world.get(under)?;
            if !blocks::solid(ub, um) {
                return None;
            }
            floor = top(ub, um, under) - 1.0;
            if safe && floor <= 0.0 && danger(ub) {
                return None;
            }
        }
        if !floor.is_finite() || floor >= 1.0 {
            return None;
        }
        let at = Vec3::new(cell[0] as f64 + 0.5, cell[1] as f64 + floor, cell[2] as f64 + 0.5);
        (!shared::physics::d::overlaps(&self.world, at, 0.3, 1.8)).then_some([at.x, at.y, at.z])
    }

    /// Ou se relever du futon (AbstractBedBlock.findStandUpPosition) : sur le cote d'abord (celui ou l'on ne regarde
    /// pas), puis en faisant le tour par le pied, enfin sur le futon ; les endroits surs d'abord.
    pub(crate) fn stand_up_spot(&self, head: [i32; 3], foot: [i32; 3], yaw: f64) -> Option<[f64; 3]> {
        if head == foot {
            // Le futon d'une seule case : autour de lui, puis dessus.
            let around = [[1, 0], [1, -1], [0, -1], [-1, -1], [-1, 0], [-1, 1], [0, 1], [1, 1], [0, 0]];
            return [true, false].into_iter().find_map(|safe| around.iter().find_map(|o| self.stand_in([head[0] + o[0], head[1], head[2] + o[1]], safe)));
        }
        let f = [head[0] - foot[0], head[2] - foot[2]];
        // La droite du futon ; si l'on regarde de ce cote, on se releve de l'autre.
        let right = [-f[1], f[0]];
        let look = [yaw.sin(), yaw.cos()];
        let s = if right[0] as f64 * look[0] + right[1] as f64 * look[1] > 0.0 { [-right[0], -right[1]] } else { right };
        let spots = [
            [s[0], s[1]],
            [s[0] - f[0], s[1] - f[1]],
            [s[0] - 2 * f[0], s[1] - 2 * f[1]],
            [-2 * f[0], -2 * f[1]],
            [-s[0] - 2 * f[0], -s[1] - 2 * f[1]],
            [-s[0] - f[0], -s[1] - f[1]],
            [-s[0], -s[1]],
            [-s[0] + f[0], -s[1] + f[1]],
            [f[0], f[1]],
            [s[0] + f[0], s[1] + f[1]],
            [0, 0],
            [-f[0], -f[1]],
        ];
        [true, false].into_iter().find_map(|safe| spots.iter().find_map(|o| self.stand_in([head[0] + o[0], head[1], head[2] + o[1]], safe)))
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
            if gone || self.bed_halves(*bed).is_none() {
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

    /// Ou reapparaitre : a cote du futon s'il est encore la et qu'on peut s'y relever, sinon pres du point
    /// d'apparition du monde.
    pub(crate) fn respawn_point(&mut self, id: u32) -> [f64; 3] {
        let (home, yaw) = self.clients.get(&id).map_or((None, 0.0), |c| (c.home, c.yaw));
        if let Some(h) = home {
            self.enter(0);
            let bed = [h[0].floor() as i32, (h[1] - 0.6).round() as i32, h[2].floor() as i32];
            // La natte goza ne garde pas de point de reapparition.
            let halves = self.bed_halves(bed).filter(|(head, _)| self.world.get(*head).is_some_and(|(b, _)| b != blocks::GOZA));
            if let Some(at) = halves.and_then(|(head, foot)| self.stand_up_spot(head, foot, yaw)) {
                return at;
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

/// Le point de reapparition que garde un joueur : le milieu du chevet `bed` de son futon.
pub fn bed_spot(bed: [i32; 3]) -> [f64; 3] {
    [bed[0] as f64 + 0.5, bed[1] as f64 + 0.6, bed[2] as f64 + 0.5]
}

/// Ou repose un joueur couche : ses pieds au bout du pied du futon, la tete sur l'oreiller du chevet ; au milieu
/// d'un futon d'une seule case. La natte goza est plus basse.
pub fn sleep_spot(head: [i32; 3], foot: [i32; 3], goza: bool) -> [f64; 3] {
    let (dx, dz) = ((head[0] - foot[0]) as f64, (head[2] - foot[2]) as f64);
    [foot[0] as f64 + 0.5 - 0.36 * dx, foot[1] as f64 + if goza { 0.29 } else { 0.6 }, foot[2] as f64 + 0.5 - 0.36 * dz]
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

    /// Pose un futon (ou une natte) de deux cases : le pied en `foot`, le chevet vers DIRS4[dir]. Renvoie le chevet.
    fn futon(srv: &mut Server, foot: [i32; 3], dir: u8, b: blocks::B) -> [i32; 3] {
        let head = shared::signal::add(foot, shared::signal::DIRS4[dir as usize]);
        srv.world.set(foot, b, blocks::bed_meta(dir, false));
        srv.world.set(head, b, blocks::bed_meta(dir, true));
        srv.world.updates.clear();
        head
    }

    /// Le futon se pose sur deux cases, le pied devant soi et le chevet plus loin ; ses deux moities partent
    /// ensemble, et il ne tombe qu'une fois, de son chevet.
    #[test]
    fn futons_are_laid_in_two_halves() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        let red = shared::dyes::futon(shared::dyes::RED);
        let give = |srv: &mut Server| {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.sel = 0;
            cl.inv[0] = Some(Stack::new(red as u16, 1));
        };
        let dropped = |srv: &Server| srv.drops.iter().filter(|d| d.stack.id == red as u16).map(|d| d.stack.n as u32).sum::<u32>();
        // Le joueur regarde vers +x.
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::FRAC_PI_2;
        let floor = [c[0] + 2, c[1] - 1, c[2]];
        let (foot, head) = ([c[0] + 2, c[1], c[2]], [c[0] + 3, c[1], c[2]]);
        // Pas de place pour le chevet : rien ne se pose.
        srv.world.set(head, STONE, 0);
        give(&mut srv);
        assert!(!srv.place(1, floor, foot));
        assert_eq!(srv.world.get(foot), Some((AIR, 0)));
        srv.world.set(head, AIR, 0);
        assert!(srv.place(1, floor, foot));
        assert_eq!(srv.world.get(foot), Some((red, blocks::bed_meta(0, false))));
        assert_eq!(srv.world.get(head), Some((red, blocks::bed_meta(0, true))));
        assert!(srv.clients[&1].inv[0].is_none(), "le futon ne s'empile pas");
        assert_eq!(srv.bed_halves(foot), Some((head, foot)));
        assert_eq!(srv.bed_halves(head), Some((head, foot)));
        // Casser le pied emporte le chevet : un futon tombe, pas deux.
        srv.break_block(foot, true);
        assert_eq!((srv.world.get(foot), srv.world.get(head)), (Some((AIR, 0)), Some((AIR, 0))));
        assert_eq!(dropped(&srv), 1);
        // Casser le chevet emporte le pied.
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.break_block(head, true);
        assert_eq!((srv.world.get(foot), srv.world.get(head)), (Some((AIR, 0)), Some((AIR, 0))));
        assert_eq!(dropped(&srv), 2);
        // En creatif (sans recolte), rien ne tombe.
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.break_block(foot, false);
        assert_eq!(dropped(&srv), 2);
        // Une moitie qui perd l'autre se defait d'elle-meme : le pied ne rend rien, le chevet rend le futon.
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.world.set(head, AIR, 0);
        assert_eq!(srv.bed_halves(foot), None);
        srv.tick_updates();
        assert_eq!(srv.world.get(foot), Some((AIR, 0)));
        assert_eq!(dropped(&srv), 2);
        give(&mut srv);
        assert!(srv.place(1, floor, foot));
        srv.world.set(foot, AIR, 0);
        srv.tick_updates();
        assert_eq!(srv.world.get(head), Some((AIR, 0)));
        assert_eq!(dropped(&srv), 3);
    }

    /// On se couche par l'une ou l'autre moitie, a portee, sans rien au-dessus, seul dans le futon ; on se
    /// releve a cote de lui.
    #[test]
    fn sleeping_in_a_futon() {
        let (mut srv, c) = lab();
        let foot = [c[0] + 1, c[1], c[2]];
        let head = futon(&mut srv, foot, 2, blocks::BED);
        let here = [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5];
        let rx = player(&mut srv, 1, here);
        let said = |rx: &mpsc::Receiver<ServerMsg>| -> Vec<String> { rx.try_iter().filter_map(|m| if let ServerMsg::Info { text } = m { Some(text) } else { None }).collect() };
        srv.time = 0.75;
        // Trop loin : rien, pas meme le point de reapparition.
        srv.clients.get_mut(&1).unwrap().pos = [here[0] + 6.0, here[1], here[2]];
        srv.lie_down(1, foot);
        assert!(srv.clients[&1].sleeping.is_none() && srv.clients[&1].home.is_none());
        assert_eq!(said(&rx), vec!["Impossible de se reposer : le futon est trop loin"]);
        // Encombre : un bloc plein au-dessus du chevet.
        srv.clients.get_mut(&1).unwrap().pos = here;
        srv.world.set([head[0], head[1] + 1, head[2]], STONE, 0);
        srv.lie_down(1, foot);
        assert!(srv.clients[&1].sleeping.is_none() && srv.clients[&1].home.is_none());
        assert_eq!(said(&rx), vec!["Ce futon est encombré"]);
        srv.world.set([head[0], head[1] + 1, head[2]], AIR, 0);
        // Par le pied : on dort les pieds au bout du futon, la tete au chevet ; le futon est marque occupe.
        srv.lie_down(1, foot);
        assert_eq!(srv.clients[&1].sleeping, Some((head, 0)));
        assert_eq!(srv.clients[&1].pos, sleep_spot(head, foot, false));
        assert_eq!(srv.clients[&1].pos, [foot[0] as f64 + 0.5, foot[1] as f64 + 0.6, foot[2] as f64 + 0.14]);
        assert_eq!(srv.clients[&1].home, Some(bed_spot(head)));
        assert!([head, foot].iter().all(|p| srv.world.get(*p).unwrap().1 & blocks::BED_OCCUPIED != 0));
        // Un second joueur n'y entre pas.
        let rx2 = player(&mut srv, 2, [here[0], here[1], here[2] + 1.0]);
        srv.lie_down(2, head);
        assert!(srv.clients[&2].sleeping.is_none());
        assert_eq!(said(&rx2), vec!["Ce futon est occupé"]);
        // Au reveil : debout a la droite du futon (ou l'on ne regardait pas), le futon libre.
        srv.wake(1);
        assert_eq!(srv.clients[&1].pos, [head[0] as f64 - 0.5, head[1] as f64, head[2] as f64 + 0.5]);
        assert!([head, foot].iter().all(|p| srv.world.get(*p).unwrap().1 & blocks::BED_OCCUPIED == 0));
        assert_eq!(srv.world.get(head), Some((blocks::BED, blocks::bed_meta(2, true))));
        // Qui regarde vers la droite du futon (-x) se releve de l'autre cote.
        srv.clients.get_mut(&1).unwrap().pos = here;
        srv.clients.get_mut(&1).unwrap().yaw = -std::f64::consts::FRAC_PI_2;
        srv.lie_down(1, head);
        srv.wake(1);
        assert_eq!(srv.clients[&1].pos, [head[0] as f64 + 1.5, head[1] as f64, head[2] as f64 + 0.5]);
        // Qui s'en va en dormant libere le futon.
        srv.clients.get_mut(&1).unwrap().pos = here;
        srv.lie_down(1, head);
        assert!(srv.clients[&1].sleeping.is_some());
        srv.leave(1);
        assert!(srv.world.get(head).unwrap().1 & blocks::BED_OCCUPIED == 0);
        // Le futon casse sous un dormeur le reveille.
        srv.lie_down(2, foot);
        assert!(srv.clients[&2].sleeping.is_some());
        srv.break_block(head, false);
        srv.tick_sleep();
        assert!(srv.clients[&2].sleeping.is_none());
    }

    /// La natte goza : on n'y dort que la nuit, elle ne garde pas le point de reapparition, et se defait au reveil.
    #[test]
    fn the_goza_mat_lasts_one_night() {
        let (mut srv, c) = lab();
        let foot = [c[0] + 1, c[1], c[2]];
        let head = futon(&mut srv, foot, 2, blocks::GOZA);
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        srv.time = 0.25;
        srv.lie_down(1, head);
        assert!(srv.clients[&1].sleeping.is_none() && srv.clients[&1].home.is_none());
        srv.time = 0.75;
        srv.lie_down(1, head);
        assert_eq!(srv.clients[&1].sleeping, Some((head, 0)));
        assert_eq!(srv.clients[&1].pos, sleep_spot(head, foot, true));
        assert!(srv.clients[&1].pos[1] < foot[1] as f64 + 0.3, "plus bas que sur un futon");
        assert!(srv.clients[&1].home.is_none());
        srv.wake(1);
        srv.tick_updates();
        assert_eq!((srv.world.get(head), srv.world.get(foot)), (Some((AIR, 0)), Some((AIR, 0))));
        assert!(srv.drops.is_empty(), "elle ne rend rien");
        assert_eq!(srv.clients[&1].pos[1], head[1] as f64, "debout sur le sol, a cote");
    }

    /// Tomber de neuf blocs sur un futon : la moitie de la hauteur compte (4,5 - 3 : un point) ; la natte goza
    /// n'amortit rien (six points).
    #[test]
    fn a_futon_halves_the_fall() {
        let (mut srv, c) = lab();
        let foot = [c[0], c[1], c[2]];
        futon(&mut srv, foot, 2, blocks::BED);
        let _rx = player(&mut srv, 1, [c[0] as f64 + 0.5, c[1] as f64 + 0.5625, c[2] as f64 + 0.5]);
        let fall = |srv: &mut Server, top: f64| -> f64 {
            let v = srv.clients.get_mut(&1).unwrap();
            (v.hp, v.inv_t) = (20.0, 0.0);
            let (x, y, z) = (v.pos[0], c[1] as f64 + top, v.pos[2]);
            srv.on_pos(1, [x, y + 9.0, z], 0.0, 0.0, false);
            srv.on_pos(1, [x, y, z], 0.0, 0.0, true);
            20.0 - srv.clients[&1].hp
        };
        assert_eq!(fall(&mut srv, 0.5625), 1.0);
        futon(&mut srv, foot, 2, blocks::GOZA);
        assert_eq!(fall(&mut srv, 0.25), 6.0);
        // Le saru-no-koshikake retient la moitie de la chute, comme le futon.
        srv.world.set(foot, blocks::SARU, shared::saru::meta(0, false));
        assert_eq!(fall(&mut srv, 0.625), 1.0);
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
        // A cote de son futon s'il est la (du cote ou l'on ne regarde pas) ; sinon pres du point d'apparition, a
        // 10 blocs au plus.
        let foot = [c[0] + 3, c[1], c[2] + 3];
        let head = futon(&mut srv, foot, 0, blocks::BED);
        srv.clients.get_mut(&1).unwrap().home = Some(bed_spot(head));
        srv.respawn(1);
        assert_eq!(srv.clients[&1].pos, [head[0] as f64 + 0.5, head[1] as f64, head[2] as f64 - 0.5]);
        srv.kill(1);
        srv.world.set(head, AIR, 0);
        srv.world.set(foot, AIR, 0);
        srv.respawn(1);
        let p = srv.clients[&1].pos;
        assert!((p[0] - srv.spawn[0]).abs() <= 10.5 && (p[2] - srv.spawn[2]).abs() <= 10.5, "{p:?}");
        assert!(srv.clients[&1].home.is_none(), "le futon perdu est oublie");
    }
}
