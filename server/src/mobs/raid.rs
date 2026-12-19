//! Les raids des nobushi (Raid, Raids, BadOmenMobEffect, RaidOmenMobEffect de Minecraft 26.3) :
//! - le Mauvais presage (la fiole du mauvais presage, bue) : dans un village, hors paisible, il devient Presage de
//!   raid pour 30 secondes, a la meme force, et le joueur retient ou il l'a pris ; a son terme, s'il est toujours la
//!   et que la regle raids le permet, un raid nait au milieu des lieux du village a 64 blocs (ou la), ou le raid
//!   deja la a 96 blocs l'absorbe ; sa force s'ajoute (au plus 5) ;
//! - un raid compte trois vagues en facile, cinq en normal, sept en difficile, plus une vague de plus des la force
//!   2 ; avant chaque vague, 15 secondes de repit (la barre se remplit), puis la vague nait a 64 blocs du centre
//!   (32, puis au centre si rien ne va), hors du village, et la conque des assaillants sonne ;
//! - chaque vague : des sanzoku, des onmyoji, des nobushi, des yamauba et des ushi-oni (les tables de Minecraft),
//!   plus quelques-uns selon la difficulte ; un nobushi sur l'ushi-oni de la cinquieme vague, un onmyoji puis des
//!   sanzoku sur ceux des vagues sept et plus ; le premier qui peut mener la vague en est le chef ;
//! - les nobushi bandent plus vite, les sanzoku tranchent mieux, selon la force (chances de 10, 25, 50, 75 %) ;
//! - les assaillants vont au village, puis d'un lieu a l'autre ; ils ne s'en vont pas ; a plus de 112 blocs du
//!   centre, ils quittent le raid ; les villageois se cachent chez eux ;
//! - le raid est gagne quand la derniere vague est tombee (deux secondes apres) : qui a tue un assaillant devient
//!   Heros du village pour 40 minutes (au niveau de la force) ; perdu si le village n'en est plus un (plus un
//!   villageois pour tenir ses lieux) ; il s'arrete passe 40 minutes, ou en paisible ; vainqueurs (villageois ou
//!   assaillants) fetent 30 secondes ;
//! - le bonsho qui sonne, des assaillants a 32 blocs : il resonne, puis fait luire ceux a 48 blocs 3 secondes.
use super::*;
use std::collections::HashSet;

/// Le Mauvais presage d'une fiole : 100 minutes.
pub(crate) const BOTTLE_TICKS: i32 = 120_000;
/// Le Presage de raid : 30 secondes.
pub(crate) const OMEN_TICKS: i32 = 600;
/// Le Heros du village : 40 minutes.
pub(crate) const HERO_TICKS: i32 = 48_000;
/// Le repit avant chaque vague.
pub(crate) const COOLDOWN: i32 = 300;
/// Un raid s'arrete passe 40 minutes.
const MAX_TICKS: u64 = 48_000;
/// La fete des vainqueurs.
const CELEBRATION: i32 = 600;
/// Le raid gagne deux secondes apres la chute de la derniere vague.
const POST_RAID: i32 = 40;
/// Le raid d'un lieu, et ceux qui en voient la barre : a 96 blocs.
pub(crate) const NEAR: f64 = 96.0;
/// Un assaillant a 112 blocs du centre quitte le raid.
const LEAVE: f64 = 112.0;
/// La force d'un raid : au plus 5.
const MAX_LEVEL: u8 = 5;
/// Les lieux du village dont le centre fait la moyenne.
const POI_REACH: f64 = 64.0;
/// Le titre de la barre.
pub(crate) const TITLE: &str = "Raid des nobushi";

/// Les assaillants (Raid.RaiderType), dans l'ordre : sanzoku, onmyoji, nobushi, yamauba, ushi-oni.
const KINDS: [shared::mobs::Espece; 5] = [mk::SANZOKU, mk::ONMYOJI, mk::NOBUSHI, mk::YAMAUBA, mk::USHI_ONI];
/// Combien de chacun a chaque vague (la vague de plus prend la colonne du nombre de vagues).
const PER_WAVE: [[u8; 8]; 5] = [[0, 0, 2, 0, 1, 4, 2, 5], [0, 0, 0, 0, 0, 1, 1, 2], [0, 4, 3, 3, 4, 4, 4, 2], [0, 0, 0, 0, 3, 0, 0, 1], [0, 0, 0, 1, 0, 1, 0, 2]];

/// Le nombre de vagues d'une difficulte (Raid.getNumGroups).
pub(crate) fn groups(difficulty: u8) -> u8 {
    match difficulty {
        shared::rules::EASY => 3,
        shared::rules::NORMAL => 5,
        shared::rules::HARD => 7,
        _ => 0,
    }
}

/// La chance d'une arme enchantee, selon la force (Raid.getEnchantOdds).
pub(crate) fn enchant_odds(level: u8) -> f32 {
    match level {
        2 => 0.1,
        3 => 0.25,
        4 => 0.5,
        5 => 0.75,
        _ => 0.0,
    }
}

/// Un assaillant pour le bonsho : les bandits et les yamauba (EntityTypeTags.RAIDERS).
pub(crate) fn raider_like(kind: shared::mobs::Espece) -> bool {
    mk::raider(kind) || kind == mk::YAMAUBA
}

/// La section (16 blocs de cote) d'un point.
fn section(p: Vec3) -> [i32; 3] {
    [(p.x.floor() as i32) >> 4, (p.y.floor() as i32) >> 4, (p.z.floor() as i32) >> 4]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Status {
    Ongoing,
    Victory,
    Loss,
    Stopped,
}

/// Un raid.
pub(crate) struct Raid {
    pub(crate) id: u32,
    pub(crate) center: Vec3,
    /// Sa force (le niveau du presage absorbe, 1 a 5).
    pub(crate) level: u8,
    /// Ses vagues (selon la difficulte de sa naissance), celles deja venues.
    pub(crate) groups: u8,
    pub(crate) spawned: u8,
    pub(crate) cooldown: i32,
    pub(crate) ticks: u64,
    post: i32,
    celebrate: i32,
    pub(crate) status: Status,
    /// Ceux qui ont tue un assaillant.
    pub(crate) heroes: Vec<u32>,
    /// Ses assaillants vivants, et la vie de la vague a sa naissance.
    pub(crate) members: Vec<u32>,
    total_hp: f64,
    /// Ou naitra la prochaine vague.
    pub(crate) wave_pos: Option<Vec3>,
    /// Les joueurs qui voient sa barre, et ce qu'ils en voient.
    shown: Vec<u32>,
    bar: (f32, String),
}

impl Raid {
    fn new(id: u32, center: Vec3, difficulty: u8) -> Raid {
        Raid { id, center, level: 0, groups: groups(difficulty), spawned: 0, cooldown: COOLDOWN, ticks: 0, post: 0, celebrate: 0, status: Status::Ongoing, heroes: Vec::new(), members: Vec::new(), total_hp: 0.0, wave_pos: None, shown: Vec::new(), bar: (0.0, String::new()) }
    }

    /// Ses vagues en tout : une de plus des la force 2.
    pub(crate) fn waves(&self) -> u8 {
        self.groups + (self.level > 1) as u8
    }

    fn more_waves(&self) -> bool {
        self.spawned < self.waves()
    }

    pub(crate) fn over(&self) -> bool {
        matches!(self.status, Status::Victory | Status::Loss)
    }

    /// Entre deux vagues (Raid.isBetweenWaves) : en cours, plus personne de vivant, une vague encore a venir.
    pub(crate) fn between_waves(&self) -> bool {
        self.status == Status::Ongoing && self.members.is_empty() && self.more_waves()
    }
}

/// Les raids d'un monde, et ce qu'il en faut savoir.
#[derive(Default)]
pub(crate) struct Raids {
    pub(crate) list: Vec<Raid>,
    next: u32,
    /// Ou chaque joueur a pris son Presage de raid.
    pub(crate) omen_at: HashMap<u32, Vec3>,
    /// Les lieux que tiennent les villageois (postes, futons, bonsho), et leurs sections.
    pub(crate) pois: Vec<[i32; 3]>,
    sections: HashSet<[i32; 3]>,
    /// Les bonsho qui resonnent : ou, et le tick ou ils font luire les assaillants.
    pub(crate) bells: Vec<([i32; 3], u64)>,
}

impl Raids {
    /// Un village : un lieu tenu dans sa section ou une voisine (ServerLevel.isVillage).
    pub(crate) fn is_village(&self, p: Vec3) -> bool {
        let s = section(p);
        (-1..=1).any(|dx| (-1..=1).any(|dy| (-1..=1).any(|dz| self.sections.contains(&[s[0] + dx, s[1] + dy, s[2] + dz]))))
    }

    /// Le raid de ce lieu : le plus proche a moins de 96 blocs (Raids.getNearbyRaid).
    pub(crate) fn at(&self, p: Vec3) -> Option<usize> {
        self.list.iter().enumerate().filter(|(_, r)| r.status != Status::Stopped && r.center.distance(p) < NEAR).min_by(|a, b| a.1.center.distance(p).total_cmp(&b.1.center.distance(p))).map(|(i, _)| i)
    }

    /// Un joueur a tue un assaillant de ce raid.
    pub(crate) fn add_hero(&mut self, raid: u32, who: u32) {
        if let Some(r) = self.list.iter_mut().find(|r| r.id == raid) {
            if !r.heroes.contains(&who) {
                r.heroes.push(who);
            }
        }
    }
}

impl Server {
    /// Un tick des raids (le monde d'en haut seulement).
    pub(crate) fn tick_raids(&mut self) {
        if self.dim != shared::terre::JAPON {
            return;
        }
        self.survey_villages();
        self.raid_omens();
        self.ring_out();
        let mut list = std::mem::take(&mut self.raids.list);
        // Raids.tick : la regle `raids` coupee arrete les raids en cours.
        let allowed = self.game.on(shared::gamerules::RAIDS);
        for r in list.iter_mut() {
            if !allowed {
                r.status = Status::Stopped;
            }
            self.tick_raid(r);
        }
        for r in list.iter().filter(|r| r.status == Status::Stopped) {
            for p in &r.shown {
                if let Some(c) = self.clients.get(p) {
                    c.send(ServerMsg::RaidBar { bar: None });
                }
            }
            for m in self.mobs.iter_mut().filter(|m| m.raid == Some(r.id)) {
                m.raid = None;
            }
        }
        list.retain(|r| r.status != Status::Stopped);
        list.append(&mut self.raids.list);
        self.raids.list = list;
    }

    /// Les lieux que tiennent les villageois vivants.
    fn survey_villages(&mut self) {
        let mut pois: Vec<[i32; 3]> = self.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.hp > 0.0).flat_map(|m| [m.folk.job, m.folk.bed, m.folk.meet]).flatten().collect();
        pois.sort_unstable();
        pois.dedup();
        self.raids.sections = pois.iter().map(|p| [p[0] >> 4, p[1] >> 4, p[2] >> 4]).collect();
        self.raids.pois = pois;
    }

    /// Le Mauvais presage devient Presage de raid au village ; le Presage de raid, a son terme, appelle le raid.
    fn raid_omens(&mut self) {
        use shared::effects as fx;
        let peaceful = self.rules.difficulty == shared::rules::PEACEFUL;
        let mut calls = Vec::new();
        let ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == shared::terre::JAPON && c.mode != shared::rules::SPECTATOR).map(|(id, _)| *id).collect();
        for id in ids {
            let Some(c) = self.clients.get(&id) else { continue };
            let pos = Vec3::from(c.pos);
            // BadOmenMobEffect.applyEffectTick : au village, s'il n'y a pas de raid deja au plus fort.
            if let Some(amp) = c.effects.amp(fx::BAD_OMEN) {
                let full = self.raids.at(pos).is_some_and(|i| self.raids.list[i].level >= MAX_LEVEL);
                if !peaceful && self.raids.is_village(pos) && !full {
                    let c = self.clients.get_mut(&id).expect("joueur");
                    c.effects.remove(fx::BAD_OMEN);
                    c.effects.add(fx::Effect::new(fx::RAID_OMEN, amp, OMEN_TICKS));
                    c.effects_dirty = true;
                    self.raids.omen_at.insert(id, pos);
                }
            }
            // RaidOmenMobEffect : au dernier tick, le raid la ou le presage a ete pris.
            let Some(c) = self.clients.get(&id) else { continue };
            if let Some(e) = c.effects.get(fx::RAID_OMEN).filter(|e| e.ticks == 1) {
                let at = self.raids.omen_at.get(&id).copied().unwrap_or(pos);
                if !peaceful && self.raids.is_village(at) {
                    calls.push((id, at, e.amp));
                }
            }
        }
        for (id, at, amp) in calls {
            self.raid_omen_ends(id, at, amp);
        }
    }

    /// Raids.createOrExtendRaid : le centre est la moyenne des lieux du village a 64 blocs ; le raid deja la a
    /// 96 blocs absorbe le presage.
    pub(crate) fn raid_omen_ends(&mut self, id: u32, at: Vec3, amp: u8) -> Option<u32> {
        if !self.game.on(shared::gamerules::RAIDS) {
            return None;
        }
        let near: Vec<Vec3> = self.raids.pois.iter().map(|p| Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64)).filter(|p| p.distance(at) <= POI_REACH).collect();
        let center = if near.is_empty() { at } else { near.iter().sum::<Vec3>() / near.len() as f64 };
        let center = Vec3::new(center.x.floor() + 0.5, center.y.floor(), center.z.floor() + 0.5);
        let i = match self.raids.at(center) {
            Some(i) => i,
            None => {
                self.raids.next += 1;
                let rid = self.raids.next;
                self.raids.list.push(Raid::new(rid, center, self.rules.difficulty));
                self.raids.list.len() - 1
            }
        };
        let r = &mut self.raids.list[i];
        if r.spawned == 0 || r.level < MAX_LEVEL {
            r.level = (r.level + amp + 1).min(MAX_LEVEL);
        }
        if let Some(c) = self.clients.get_mut(&id) {
            if c.effects.remove(shared::effects::RAID_OMEN) {
                c.effects_dirty = true;
            }
        }
        self.raids.omen_at.remove(&id);
        Some(self.raids.list[i].id)
    }

    /// Un tick d'un raid (Raid.tick).
    fn tick_raid(&mut self, r: &mut Raid) {
        if r.status == Status::Stopped {
            return;
        }
        if r.status == Status::Ongoing {
            if self.rules.difficulty == shared::rules::PEACEFUL {
                r.status = Status::Stopped;
                return;
            }
            // Le centre n'est plus un village : une section voisine qui l'est, sinon la defaite (ou rien, avant
            // la premiere vague).
            if !self.raids.is_village(r.center) {
                let moved = (-1..=1).flat_map(|dx| (-1..=1).flat_map(move |dy| (-1..=1).map(move |dz| Vec3::new(dx as f64, dy as f64, dz as f64) * 16.0))).map(|d| r.center + d).find(|p| self.raids.is_village(*p));
                match moved {
                    Some(p) => r.center = p,
                    None if r.spawned > 0 => r.status = Status::Loss,
                    None => {
                        r.status = Status::Stopped;
                        return;
                    }
                }
            }
        }
        if r.status == Status::Ongoing {
            r.ticks += 1;
            if r.ticks >= MAX_TICKS {
                r.status = Status::Stopped;
                return;
            }
            // Ses assaillants : les morts et ceux partis a plus de 112 blocs le quittent.
            let center = r.center;
            let mut left = Vec::new();
            r.members.retain(|id| match self.mobs.iter().find(|m| m.id == *id && !m.dead && m.hp > 0.0) {
                Some(m) if m.pos.distance(center) < LEAVE => true,
                Some(_) => {
                    left.push(*id);
                    false
                }
                None => false,
            });
            for m in self.mobs.iter_mut().filter(|m| left.contains(&m.id)) {
                m.raid = None;
            }
            let alive = r.members.len();
            if alive == 0 && r.more_waves() {
                if r.cooldown <= 0 {
                    if r.cooldown == 0 && r.spawned > 0 {
                        r.cooldown = COOLDOWN;
                        self.raid_bar(r, 0.0, TITLE.to_string());
                        return;
                    }
                } else {
                    if r.wave_pos.is_none() && r.cooldown % 5 == 0 {
                        r.wave_pos = (0..3).find_map(|k| self.raid_spawn_pos(r.center, 2 - k, 1));
                    }
                    r.cooldown -= 1;
                    self.raid_bar(r, ((COOLDOWN - r.cooldown) as f32 / COOLDOWN as f32).clamp(0.0, 1.0), TITLE.to_string());
                }
            }
            // La vague suivante, quand le repit est fini et qu'il ne reste personne.
            let mut horn = false;
            let mut misses = 0;
            while r.cooldown == 0 && r.more_waves() && r.members.is_empty() {
                let at = r.wave_pos.take().or_else(|| self.raid_spawn_pos(r.center, 2, 20));
                match at {
                    Some(at) => {
                        self.spawn_wave(r, at);
                        if !horn {
                            self.raid_horn(r, at);
                            horn = true;
                        }
                    }
                    None => misses += 1,
                }
                if misses > 5 {
                    r.status = Status::Stopped;
                    return;
                }
            }
            if r.spawned > 0 && !r.more_waves() && r.members.is_empty() {
                if r.post < POST_RAID {
                    r.post += 1;
                } else {
                    r.status = Status::Victory;
                    let amp = r.level.saturating_sub(1);
                    for h in r.heroes.clone() {
                        if self.clients.get(&h).is_some_and(|c| !c.dead && c.mode != shared::rules::SPECTATOR) {
                            self.give_effect(h, shared::effects::Effect::new(shared::effects::HERO_OF_THE_VILLAGE, amp, HERO_TICKS));
                        }
                    }
                }
            }
            // Les villageois se cachent tant que dure le raid.
            if r.status == Status::Ongoing && r.ticks % 20 == 0 {
                let until = self.tick + 60;
                for v in self.mobs.iter_mut().filter(|v| v.kind == mk::VILLAGER && v.pos.distance(center) < NEAR) {
                    v.folk.hide = until;
                }
            }
            if r.status == Status::Ongoing && !r.members.is_empty() {
                let hp: f64 = self.mobs.iter().filter(|m| r.members.contains(&m.id)).map(|m| m.hp.max(0.0)).sum();
                let n = r.members.len();
                let title = if n <= 2 { format!("{TITLE} — {n} restant{}", if n > 1 { "s" } else { "" }) } else { TITLE.to_string() };
                let title = if r.ticks % 20 == 0 || r.bar.1.is_empty() { title } else { r.bar.1.clone() };
                self.raid_bar(r, (hp / r.total_hp.max(1.0)).clamp(0.0, 1.0) as f32, title);
            }
        }
        if r.over() {
            r.celebrate += 1;
            if r.celebrate >= CELEBRATION {
                r.status = Status::Stopped;
                return;
            }
            let victory = r.status == Status::Victory;
            let (progress, title) = if victory { (0.0, format!("{TITLE} — Victoire")) } else { (r.bar.0, format!("{TITLE} — Défaite")) };
            self.raid_bar(r, progress, title);
            // Les vainqueurs fetent : les villageois apres la victoire, les assaillants apres la defaite.
            let center = r.center;
            let mut cheers = Vec::new();
            for m in self.mobs.iter_mut().filter(|m| m.hp > 0.0 && m.seat.is_none() && m.pos.distance(center) < NEAR && if victory { m.kind == mk::VILLAGER } else { m.raid == Some(r.id) }) {
                if m.on_ground && self.rng.range(0, 20) == 0 {
                    m.vel.y = 8.0;
                }
                if self.rng.range(0, 100) == 0 {
                    cheers.push(cell(m.pos));
                }
            }
            for p in cheers {
                self.sound(p, shared::proto::sound::RAID, if victory { 3 } else { 2 });
            }
        }
    }

    /// La barre du raid, pour qui se tient a 96 blocs de son centre ; elle s'efface pour qui s'en va.
    fn raid_bar(&mut self, r: &mut Raid, progress: f32, title: String) {
        let near: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == shared::terre::JAPON && Vec3::from(c.pos).distance(r.center) < NEAR).map(|(id, _)| *id).collect();
        let changed = (progress - r.bar.0).abs() >= 0.01 || title != r.bar.1 || (progress != r.bar.0 && (progress == 0.0 || progress == 1.0));
        if changed {
            r.bar = (progress, title);
        }
        for id in &near {
            if changed || !r.shown.contains(id) {
                if let Some(c) = self.clients.get(id) {
                    c.send(ServerMsg::RaidBar { bar: Some(r.bar.clone()) });
                }
            }
        }
        for id in r.shown.iter().filter(|id| !near.contains(id)) {
            if let Some(c) = self.clients.get(id) {
                c.send(ServerMsg::RaidBar { bar: None });
            }
        }
        r.shown = near;
    }

    /// Ou peut naitre une vague (Raid.findRandomSpawnPos) : sur un cercle de 32 x `k` blocs autour du centre (plus 0
    /// a 4), a la surface, a 96 blocs de haut au plus, sur un sol ferme, hors du village (sauf au centre), les
    /// chunks charges alentour.
    pub(crate) fn raid_spawn_pos(&mut self, center: Vec3, k: i32, tries: usize) -> Option<Vec3> {
        for _ in 0..tries {
            let a = self.rng.d() * std::f64::consts::TAU;
            let x = center.x.floor() as i32 + (a.cos() * 32.0 * k as f64).floor() as i32 + self.rng.range(0, 5);
            let z = center.z.floor() as i32 + (a.sin() * 32.0 * k as f64).floor() as i32 + self.rng.range(0, 5);
            let Some(top) = self.top_solid_any(x, z) else { continue };
            let y = top + 1;
            if (y as f64 - center.y.floor()).abs() > 96.0 {
                continue;
            }
            let p = Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5);
            if k > 0 && self.raids.is_village(p) {
                continue;
            }
            if ![[-10, -10], [10, -10], [-10, 10], [10, 10]].iter().all(|d| self.world.get([x + d[0], y, z + d[1]]).is_some()) {
                continue;
            }
            let floor = self.world.get([x, top, z]).is_some_and(|(b, m)| blocks::solid(b, m));
            let room = (0..3).all(|dy| self.world.get([x, y + dy, z]).is_some_and(|(b, m)| !blocks::solid(b, m) && !matches!(b, WATER | LAVA)));
            if floor && room {
                return Some(p);
            }
        }
        None
    }

    /// La conque des assaillants : pour qui est a 64 blocs de la vague (ou un heros), a 13 blocs de lui dans sa
    /// direction.
    fn raid_horn(&mut self, r: &Raid, at: Vec3) {
        for (id, c) in self.clients.iter().filter(|(_, c)| c.ready && c.dim == shared::terre::JAPON) {
            let p = Vec3::from(c.pos);
            let flat = Vec3::new(at.x - p.x, 0.0, at.z - p.z);
            let d = flat.length();
            if d <= 64.0 || r.heroes.contains(id) {
                let to = p + flat / d.max(0.001) * 13.0_f64.min(d);
                c.send(ServerMsg::Sound { pos: cell(to), kind: shared::proto::sound::RAID, pitch: 0 });
            }
        }
    }

    /// Une vague (Raid.spawnGroup).
    fn spawn_wave(&mut self, r: &mut Raid, at: Vec3) {
        let wave = r.spawned + 1;
        let bonus = r.spawned == r.groups && r.level > 1;
        r.total_hp = 0.0;
        let mut leader = false;
        for (t, &kind) in KINDS.iter().enumerate() {
            let column = if bonus { r.groups } else { wave }.min(7) as usize;
            let n = PER_WAVE[t][column] as i32 + self.raid_extra(kind, wave, bonus);
            let mut ridden = 0;
            for _ in 0..n {
                let Some(id) = self.raid_member(r, kind, at, wave) else { continue };
                if !leader && !matches!(kind, mk::YAMAUBA | mk::USHI_ONI) {
                    leader = true;
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                        m.nob.captain = true;
                    }
                }
                if kind == mk::USHI_ONI {
                    let rider = if wave == groups(shared::rules::NORMAL) {
                        Some(mk::NOBUSHI)
                    } else if wave >= groups(shared::rules::HARD) {
                        Some(if ridden == 0 { mk::ONMYOJI } else { mk::SANZOKU })
                    } else {
                        None
                    };
                    ridden += 1;
                    if let Some(rid) = rider.and_then(|k| self.raid_member(r, k, at, wave)) {
                        if let Some(u) = self.mobs.iter_mut().find(|m| m.id == id) {
                            u.jockey = true;
                            u.ride.seats.push(crate::bateau::Seat::Mob(rid));
                        }
                        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == rid) {
                            m.seat = Some(id);
                        }
                    }
                }
            }
        }
        r.wave_pos = None;
        r.spawned += 1;
    }

    /// Ceux de plus selon la difficulte (Raid.getPotentialBonusSpawns).
    fn raid_extra(&mut self, kind: shared::mobs::Espece, wave: u8, bonus: bool) -> i32 {
        let d = self.rules.difficulty;
        let (easy, normal) = (d == shared::rules::EASY, d == shared::rules::NORMAL);
        let j = match kind {
            mk::SANZOKU | mk::NOBUSHI if easy => self.rng.range(0, 2),
            mk::SANZOKU | mk::NOBUSHI if normal => 1,
            mk::SANZOKU | mk::NOBUSHI => 2,
            mk::YAMAUBA if easy || wave <= 2 || wave == 4 => return 0,
            mk::YAMAUBA => 1,
            mk::USHI_ONI => (!easy && bonus) as i32,
            _ => return 0,
        };
        if j > 0 {
            self.rng.range(0, j + 1)
        } else {
            0
        }
    }

    /// Un assaillant qui rejoint le raid (Raid.joinRaid, applyRaidBuffs).
    fn raid_member(&mut self, r: &mut Raid, kind: shared::mobs::Espece, at: Vec3, wave: u8) -> Option<u32> {
        let id = self.next_drop;
        self.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        let odds = enchant_odds(r.level);
        let roll = self.rng.f();
        let m = self.mobs.iter_mut().find(|m| m.id == id)?;
        m.raid = Some(r.id);
        m.nob.captain = false;
        m.nob.patrolling = false;
        // Le sanzoku d'un raid passe par les portes, qu'il enfonce.
        m.horde.doors = kind == mk::SANZOKU;
        match kind {
            // Le nobushi : son dokyu, de Charge rapide I (II passe la cinquieme vague), selon la force.
            mk::NOBUSHI if roll <= odds && odds > 0.0 => {
                let level = if wave > groups(shared::rules::NORMAL) { 2 } else { 1 };
                m.hand = Some(Stack { ench: shared::ench::Ench::default().with(shared::ench::QUICK_CHARGE, level), ..Stack::new(items::DOKYU, 1) });
            }
            // Le sanzoku : sa hache, de Tranchant I passe la troisieme vague, II passe la cinquieme.
            mk::SANZOKU if roll <= odds && odds > 0.0 => {
                let level = if wave > groups(shared::rules::NORMAL) {
                    2
                } else if wave > groups(shared::rules::EASY) {
                    1
                } else {
                    0
                };
                if level > 0 {
                    m.hand = Some(Stack { ench: shared::ench::Ench::default().with(shared::ench::SHARPNESS, level), ..Stack::new(items::tool_id(items::AXE, 2), 1) });
                }
            }
            _ => {}
        }
        r.total_hp += m.hp;
        r.members.push(id);
        Some(id)
    }

    /// Le bonsho sonne : des assaillants a 32 blocs, il resonne, et deux secondes plus tard les fait luire.
    pub(crate) fn bell_rung(&mut self, p: [i32; 3]) {
        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        let raiders = self.mobs.iter().any(|m| m.hp > 0.0 && raider_like(m.kind) && m.pos.distance(at) <= shared::bonsho::HEARING);
        if raiders && !self.raids.bells.iter().any(|b| b.0 == p) {
            self.raids.bells.push((p, self.tick + 45));
            self.sound(p, shared::proto::sound::RAID, 1);
        }
    }

    /// Les bonsho qui ont fini de resonner : les assaillants a 48 blocs luisent 3 secondes.
    fn ring_out(&mut self) {
        let now = self.tick;
        let due: Vec<[i32; 3]> = self.raids.bells.iter().filter(|b| b.1 <= now).map(|b| b.0).collect();
        self.raids.bells.retain(|b| b.1 > now);
        for p in due {
            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            let lit: Vec<u32> = self.mobs.iter().filter(|m| m.hp > 0.0 && raider_like(m.kind) && m.pos.distance(at) <= 48.0).map(|m| m.id).collect();
            for id in lit {
                self.broadcast(ServerMsg::MobGlow { id, ticks: 60 }, None);
            }
        }
    }

    /// EPICUBE_DEMO=raid : un village de trois futons, une vague du raid au loin.
    pub(crate) fn demo_raid(&mut self) {
        let at = Vec3::from(self.spawn);
        for (i, kind) in [mk::SANZOKU, mk::NOBUSHI, mk::ONMYOJI].into_iter().enumerate() {
            self.spawn_mob(kind, at + Vec3::new(-2.0 + 2.0 * i as f64, 0.0, 6.0), 0.0, mk::max_hp(kind));
        }
        let u = self.next_drop;
        self.spawn_mob(mk::USHI_ONI, at + Vec3::new(5.0, 0.0, 8.0), 0.0, mk::max_hp(mk::USHI_ONI));
        let rider = self.next_drop;
        self.spawn_mob(mk::SANZOKU, at + Vec3::new(5.0, 1.5, 8.0), 0.0, mk::max_hp(mk::SANZOKU));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == u) {
            m.jockey = true;
            m.ride.seats.push(crate::bateau::Seat::Mob(rider));
        }
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == rider) {
            m.seat = Some(u);
        }
        for m in self.mobs.iter_mut() {
            m.pet.kept = true;
            (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
            m.yaw = std::f64::consts::PI;
            m.nob.captain = m.kind == mk::SANZOKU && m.seat.is_none();
        }
    }
}

/// Les presents que les villageois font au heros du village (GiveGiftToHero, les tables hero_of_the_village) :
/// selon le metier ; le petit, une fleur ; sans metier, des graines.
pub(crate) fn hero_gift(prof: shared::trade::Metier, baby: bool, rng: &mut Rng) -> Stack {
    use shared::trade as t;
    if baby {
        return Stack::new(blocks::FLOWER as shared::items::Id, 1);
    }
    let pick = |list: &[shared::items::Id], rng: &mut Rng| list[rng.range(0, list.len() as i32) as usize];
    let id = match prof {
        t::ARMORER => items::KUSARI_BASE + rng.range(0, 4) as shared::items::Id,
        t::BUTCHER => pick(&[items::COOKED_USAGI, items::YAKITORI, items::COOKED_MEAT], rng),
        t::CARTOGRAPHER => items::WASHI,
        t::CLERIC => pick(&[items::VOLT_DUST, items::GUNJO], rng),
        t::FARMER => pick(&[items::BREAD, items::KABOCHA_PAI, items::KUKKI], rng),
        t::FISHERMAN => pick(&[items::RAW_FISH, items::RAW_SAKE], rng),
        t::FLETCHER => items::ARROW,
        t::LEATHERWORKER => items::LEATHER,
        t::LIBRARIAN => items::BOOK,
        t::MASON => items::NENDO_BALL,
        t::SHEPHERD => shared::dyes::wool(rng.range(0, 16) as u8) as shared::items::Id,
        t::TOOLSMITH => items::tool_id([items::PICK, items::AXE, items::HOE, items::SHOVEL][rng.range(0, 4) as usize], 1),
        t::WEAPONSMITH => items::tool_id(items::AXE, [1, 6, 2][rng.range(0, 3) as usize]),
        _ => shared::usa::metiers::fiche(prof).map_or(items::SEEDS, |f| pick(f.cadeaux, rng)),
    };
    Stack::new(id, 1)
}

impl crate::tour::Tour<'_> {
    /// Le pas d'un assaillant sans cible : hors du village, il y va ; dedans, il va d'un lieu a l'autre
    /// (PathfindToRaidGoal, RaiderMoveThroughVillageGoal) ; apres la defaite du village, il fete.
    pub(super) fn raid_walk(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        let r = self.srv.raids.list.iter().find(|r| Some(r.id) == m.raid)?;
        let (status, center) = (r.status, r.center);
        if status == Status::Loss {
            return Some((Vec3::ZERO, None));
        }
        if status != Status::Ongoing || m.seat.is_some() {
            return None;
        }
        if !self.srv.raids.is_village(m.pos) {
            m.nob.goal = None;
            return Some((steer(&self.srv.world, m, center, speed, self.srv.rules.difficulty, &mut self.rng, paths), None));
        }
        if m.nob.goal.is_none_or(|g| Vec3::new(g.x - m.pos.x, 0.0, g.z - m.pos.z).length() < 2.0) {
            let near: Vec<[i32; 3]> = self.srv.raids.pois.iter().filter(|p| Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64).distance(m.pos) < 48.0).copied().collect();
            m.nob.goal = (!near.is_empty()).then(|| {
                let p = near[self.rng.range(0, near.len() as i32) as usize];
                Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5)
            });
        }
        let goal = m.nob.goal?;
        Some((steer(&self.srv.world, m, goal, speed * mk::pace(1.05), self.srv.rules.difficulty, &mut self.rng, paths), None))
    }

    /// La fiole du mauvais presage d'un chef qui meurt hors d'un raid : son presage, de I a V.
    pub(crate) fn captain_bottle(&mut self) -> Stack {
        Stack { art: self.rng.range(0, 5) as u64, ..Stack::new(items::OMINOUS_BOTTLE, 1) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    /// Un village : trois villageois qui tiennent chacun un poste (un kama) au centre du terrain.
    fn village(srv: &mut Server, y: f64) -> Vec<u32> {
        let mut ids = Vec::new();
        for (i, x) in [-3, 0, 3].into_iter().enumerate() {
            let p = [x, y as i32, 2];
            srv.world.set(p, blocks::KAMA, 0);
            let id = srv.next_drop;
            srv.spawn_mob(mk::VILLAGER, Vec3::new(x as f64 + 0.5, y, 4.5 + i as f64), 0.0, mk::max_hp(mk::VILLAGER));
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
                m.folk = crate::village::Folk::of(shared::trade::LEATHERWORKER, 7 + i as u64);
                m.folk.job = Some(p);
            }
            ids.push(id);
        }
        srv.world.updates.clear();
        ids
    }

    fn player(srv: &mut Server, at: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
    }

    fn step(srv: &mut Server) {
        srv.tick += 1;
        srv.tick_mobs();
        srv.tick_raids();
    }

    /// D11k : la fiole donne le Mauvais presage ; au village il devient Presage de raid, qui a son terme appelle un
    /// raid de sa force ; hors du village, rien.
    #[test]
    fn the_bottle_brings_the_omen_and_the_omen_the_raid() {
        use shared::effects as fx;
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        village(&mut srv, y);
        player(&mut srv, [0.5, y, 0.5]);
        // La fiole : bue, Mauvais presage III pour 100 minutes ; elle se boit le ventre plein.
        let sel = srv.clients[&1].sel;
        srv.clients.get_mut(&1).unwrap().inv[sel] = Some(Stack { art: 2, ..Stack::new(items::OMINOUS_BOTTLE, 1) });
        assert_eq!(items::label(&Stack { art: 2, ..Stack::new(items::OMINOUS_BOTTLE, 1) }), "Fiole du mauvais présage III");
        assert!(items::always_edible(items::OMINOUS_BOTTLE) && items::max_stack(items::OMINOUS_BOTTLE) == 64);
        assert!(srv.eat(1));
        let e = srv.clients[&1].effects.get(fx::BAD_OMEN).cloned().expect("mauvais presage");
        assert_eq!((e.amp, e.ticks), (2, BOTTLE_TICKS));
        assert!(srv.clients[&1].inv[sel].is_none());
        // Au village : Presage de raid III, 30 secondes.
        step(&mut srv);
        assert!(!srv.clients[&1].effects.has(fx::BAD_OMEN));
        assert_eq!(srv.clients[&1].effects.get(fx::RAID_OMEN).map(|e| (e.amp, e.ticks)), Some((2, OMEN_TICKS)));
        assert!(srv.raids.list.is_empty());
        // A son terme : le raid, de force 3, au milieu des postes.
        srv.clients.get_mut(&1).unwrap().effects.list.iter_mut().for_each(|e| e.ticks = 1);
        step(&mut srv);
        assert_eq!(srv.raids.list.len(), 1);
        let r = &srv.raids.list[0];
        assert_eq!((r.level, r.groups, r.waves(), r.spawned), (3, 5, 6, 0));
        assert!((r.center.x - 0.5).abs() < 1.0 && (r.center.z - 2.5).abs() < 1.0, "{:?}", r.center);
        assert!(!srv.clients[&1].effects.has(fx::RAID_OMEN));
        // Un second presage : le meme raid, plus fort (au plus 5).
        let id = srv.raids.list[0].id;
        assert_eq!(srv.raid_omen_ends(1, Vec3::new(2.0, y, 2.0), 4), Some(id));
        assert_eq!((srv.raids.list.len(), srv.raids.list[0].level), (1, 5));
        // La regle `raids` coupee arrete le raid en cours (G11).
        srv.game.set(shared::gamerules::RAIDS, "false").unwrap();
        srv.tick_raids();
        assert!(srv.raids.list.is_empty());
        srv.game.set(shared::gamerules::RAIDS, "true").unwrap();
        // Hors du village (et sans la regle raids) : rien.
        let mut far = Server::new(31, None);
        far.spawning = false;
        far.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut far);
        player(&mut far, [0.5, y, 0.5]);
        far.give_effect(1, fx::Effect::new(fx::BAD_OMEN, 0, 1000));
        step(&mut far);
        assert!(far.clients[&1].effects.has(fx::BAD_OMEN));
        far.game.set(shared::gamerules::RAIDS, "false").unwrap();
        assert_eq!(far.raid_omen_ends(1, Vec3::new(0.0, y, 0.0), 0), None);
    }

    /// D11k : la composition des vagues (normal, force 2) : la premiere, quatre ou cinq nobushi dont un chef ; la
    /// cinquieme, un ushi-oni monte par un nobushi ; la vague de plus prend la colonne des cinq vagues.
    #[test]
    fn waves_follow_the_tables() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        village(&mut srv, y);
        srv.survey_villages();
        let mut r = Raid::new(9, Vec3::new(0.5, y, 2.5), shared::rules::NORMAL);
        r.level = 2;
        let at = Vec3::new(20.5, y, 20.5);
        srv.spawn_wave(&mut r, at);
        let kinds = |srv: &Server, r: &Raid| {
            let mut k: Vec<shared::mobs::Espece> = r.members.iter().filter_map(|id| srv.mobs.iter().find(|m| m.id == *id)).map(|m| m.kind).collect();
            k.sort();
            k
        };
        let first = kinds(&srv, &r);
        let count = |list: &[shared::mobs::Espece], k: shared::mobs::Espece| list.iter().filter(|x| **x == k).count();
        assert!((4..=5).contains(&count(&first, mk::NOBUSHI)) && count(&first, mk::SANZOKU) <= 1 && first.len() == count(&first, mk::NOBUSHI) + count(&first, mk::SANZOKU), "{first:?}");
        assert_eq!(srv.mobs.iter().filter(|m| m.raid == Some(9) && m.nob.captain).count(), 1);
        assert!(r.total_hp >= 4.0 * 24.0);
        for m in srv.mobs.iter_mut().filter(|m| m.raid == Some(9)) {
            m.hp = 0.0;
            m.dead = true;
        }
        srv.mobs.retain(|m| !m.dead);
        r.members.clear();
        r.spawned = 4;
        srv.spawn_wave(&mut r, at);
        let fifth = kinds(&srv, &r);
        assert_eq!(fifth.iter().filter(|k| **k == mk::USHI_ONI).count(), 1, "{fifth:?}");
        assert_eq!(fifth.iter().filter(|k| **k == mk::ONMYOJI).count(), 1);
        let ushi = srv.mobs.iter().find(|m| m.kind == mk::USHI_ONI && m.raid == Some(9)).unwrap();
        let rider = ushi.ride.seats.iter().find_map(|s| if let crate::bateau::Seat::Mob(x) = s { Some(*x) } else { None }).expect("cavalier");
        assert_eq!(srv.mobs.iter().find(|m| m.id == rider).map(|m| (m.kind, m.seat)), Some((mk::NOBUSHI, Some(ushi.id))));
        // La vague de plus : la colonne 5 (4 sanzoku et plus, 1 onmyoji, 4 nobushi et plus, 1 ushi-oni et plus).
        assert_eq!((r.spawned, r.waves()), (5, 6));
        let before = r.members.len();
        srv.spawn_wave(&mut r, at);
        let extra: Vec<shared::mobs::Espece> = r.members[before..].iter().filter_map(|id| srv.mobs.iter().find(|m| m.id == *id)).map(|m| m.kind).collect();
        assert!(extra.iter().filter(|k| **k == mk::SANZOKU).count() >= 4, "{extra:?}");
        assert!(extra.iter().filter(|k| **k == mk::USHI_ONI).count() >= 1);
        assert!(!r.more_waves());
        // Les chances d'enchanter, et le nombre de vagues.
        assert_eq!((groups(shared::rules::EASY), groups(shared::rules::HARD), enchant_odds(1), enchant_odds(5)), (3, 7, 0.0, 0.75));
    }

    /// D11k : un raid en entier (facile, force 1) : le repit, la conque, les vagues qui tombent, la victoire, le
    /// Heros du village pour qui a tue ; la barre ; les prix baissent, les villageois font des presents.
    #[test]
    fn a_raid_is_won_and_the_hero_is_thanked() {
        use shared::effects as fx;
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::EASY;
        let y = ground(&mut srv);
        let folk = village(&mut srv, y);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, y, -6.5]);
        c.ready = true;
        c.mode = shared::rules::CREATIVE;
        srv.clients.insert(1, c);
        srv.survey_villages();
        let id = srv.raid_omen_ends(1, Vec3::new(0.5, y, 2.5), 0).expect("raid");
        assert_eq!(srv.raids.list[0].waves(), 3);
        let mut bars = Vec::new();
        let mut won = false;
        for t in 0..8000 {
            // Une vague sur le terrain : le joueur l'abat aussitot.
            if let Some(r) = srv.raids.list.iter_mut().find(|r| r.id == id) {
                if r.cooldown > 0 && r.wave_pos.is_none() {
                    r.wave_pos = Some(Vec3::new(30.5, y, 30.5));
                }
            }
            step(&mut srv);
            // Un assaillant tombe toutes les 25 ticks, sous les coups du joueur ; les villageois tiennent bon.
            let members: Vec<u32> = srv.raids.list.iter().find(|r| r.id == id).map_or(Vec::new(), |r| r.members.clone());
            if t % 25 == 0 {
                if let Some(m) = srv.mobs.iter_mut().find(|m| members.contains(&m.id)) {
                    m.slayer = Some((1, 0));
                    m.hp = 0.0;
                }
            }
            for m in srv.mobs.iter_mut().filter(|m| folk.contains(&m.id)) {
                m.hp = mk::max_hp(mk::VILLAGER);
            }
            while let Ok(msg) = rx.try_recv() {
                if let ServerMsg::RaidBar { bar } = msg {
                    bars.push(bar);
                }
            }
            if srv.raids.list.iter().any(|r| r.id == id && r.status == Status::Victory) {
                won = true;
                break;
            }
        }
        assert!(won);
        let r = srv.raids.list.iter().find(|r| r.id == id).unwrap();
        assert_eq!((r.spawned, r.heroes.clone()), (3, vec![1]));
        let hero = srv.clients[&1].effects.get(fx::HERO_OF_THE_VILLAGE).cloned().expect("heros");
        assert_eq!((hero.amp, hero.ticks), (0, HERO_TICKS));
        assert!(bars.iter().any(|b| b.as_ref().is_some_and(|b| b.1 == TITLE && b.0 > 0.4 && b.0 < 0.6)), "la barre se remplit");
        assert!(bars.iter().any(|b| b.as_ref().is_some_and(|b| b.1.contains("restant"))));
        // Le heros paie moins : 30 % de moins, au moins un.
        assert_eq!(srv.hero_level(1), 1);
        // Les presents : un villageois en vue a 16 blocs, passe le delai, vient a 5 blocs et lance du cuir.
        for _ in 0..30 {
            step(&mut srv);
        }
        if let Some(r) = srv.raids.list.iter_mut().find(|r| r.id == id) {
            r.celebrate = CELEBRATION;
        }
        step(&mut srv);
        assert!(srv.raids.list.is_empty());
        for m in srv.mobs.iter_mut().filter(|m| folk.contains(&m.id)) {
            m.folk.gift = Some(5);
            m.folk.hide = 0;
        }
        srv.time = 0.3;
        let leather = |srv: &Server| srv.drops.iter().filter(|d| d.stack.id == items::LEATHER).count();
        for _ in 0..400 {
            step(&mut srv);
            if leather(&srv) > 0 {
                break;
            }
        }
        assert!(leather(&srv) > 0, "un present");
        let mut rng = Rng::new(3);
        assert_eq!(hero_gift(shared::trade::NONE, true, &mut rng).id, blocks::FLOWER as shared::items::Id);
        assert_eq!(hero_gift(shared::trade::NITWIT, false, &mut rng).id, items::SEEDS);
        assert!((0..20).all(|_| matches!(hero_gift(shared::trade::WEAPONSMITH, false, &mut rng).id, i if items::tool(i).is_some_and(|t| t.0 == items::AXE))));
    }

    /// D11k : le village sans villageois perd le raid ; les assaillants fetent, et ne s'en vont pas.
    #[test]
    fn the_village_falls_and_the_raiders_cheer() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let folk = village(&mut srv, y);
        player(&mut srv, [0.5, y, -30.5]);
        srv.survey_villages();
        let id = srv.raid_omen_ends(1, Vec3::new(0.5, y, 2.5), 0).expect("raid");
        if let Some(r) = srv.raids.list.iter_mut().find(|r| r.id == id) {
            r.cooldown = 1;
            r.wave_pos = Some(Vec3::new(10.5, y, 10.5));
        }
        step(&mut srv);
        let members = srv.raids.list[0].members.clone();
        assert!(!members.is_empty());
        for m in srv.mobs.iter_mut().filter(|m| folk.contains(&m.id)) {
            m.hp = 0.0;
        }
        for _ in 0..5 {
            step(&mut srv);
        }
        assert_eq!(srv.raids.list[0].status, Status::Loss);
        // Ils fetent sur place, toujours du raid.
        let i = srv.mobs.iter().position(|m| members.contains(&m.id) && m.seat.is_none()).unwrap();
        let mut m = srv.mobs.swap_remove(i);
        let mut paths = 0;
        assert_eq!(srv.en_tour(0, |t| t.raid_walk(&mut m, 0.3, &mut paths)), Some((Vec3::ZERO, None)));
        assert!(m.raid.is_some());
    }

    /// D11k : le bonsho qui sonne, un sanzoku a 20 blocs : il resonne, puis le fait luire 3 secondes.
    #[test]
    fn the_bell_shows_the_raiders() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, y, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::SANZOKU, Vec3::new(20.5, y, 0.5), 0.0, 24.0);
        let bell = [0, y as i32, 0];
        srv.bell_rung(bell);
        assert_eq!(srv.raids.bells.len(), 1);
        let mut glow = None;
        for t in 0..60 {
            srv.tick += 1;
            srv.tick_raids();
            while let Ok(msg) = rx.try_recv() {
                if let ServerMsg::MobGlow { id: g, ticks } = msg {
                    glow = Some((g, ticks, t));
                }
            }
        }
        let (g, ticks, t) = glow.expect("il luit");
        assert_eq!((g, ticks), (id, 60));
        assert!((40..=46).contains(&t), "{t}");
        // Personne a 32 blocs : il ne resonne pas.
        srv.mobs.clear();
        srv.bell_rung(bell);
        assert!(srv.raids.bells.is_empty());
    }

    /// D11k : un chef de bande qui meurt hors d'un raid laisse sa fiole du mauvais presage (I a V) ; dans un raid,
    /// non.
    #[test]
    fn a_captain_leaves_his_bottle() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let mut found = Vec::new();
        for raid in [None, Some(77)] {
            let id = srv.next_drop;
            srv.spawn_mob(mk::SANZOKU, Vec3::new(4.5, y, 4.5), 0.0, 24.0);
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.nob.captain = true;
            m.raid = raid;
            m.hp = 0.0;
            srv.drops.clear();
            srv.tick += 1;
            srv.tick_mobs();
            found.push(srv.drops.iter().filter(|d| d.stack.id == items::OMINOUS_BOTTLE).map(|d| d.stack.art).collect::<Vec<_>>());
        }
        assert_eq!(found[0].len(), 1);
        assert!(found[0][0] <= 4);
        assert!(found[1].is_empty());
    }
}
