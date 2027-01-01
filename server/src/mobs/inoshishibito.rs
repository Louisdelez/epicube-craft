//! Le peuple sanglier de Yomi (Minecraft 26.3 : Piglin, PiglinBrute, AbstractPiglin, PiglinAi, PiglinBruteAi) :
//! - l'inoshishi-bito (le piglin) : 16 PV, 0,6 x 1,95, 0,35 de vitesse (le petit 1,2 fois plus vite), 5 d'attaque ; un
//!   sur cinq nait petit ; l'adulte nait le dokyu a la main une fois sur deux, sinon le katana d'or, et chaque piece
//!   d'armure d'or une fois sur dix ;
//! - il laisse en paix qui porte au moins une piece d'or ; il s'en prend au joueur qu'il voit a 16 blocs sans or, au
//!   gashadokuro, et a qui l'a frappe ; frappe par un joueur, il se fache 30 s et fache les siens qui le voient ; il
//!   se fache aussi contre qui ouvre un coffre sous ses yeux, ou casse de l'or (minerai, bloc) pres de lui ;
//! - au katana, il frappe une fois par seconde ; au dokyu, il bande, attend, tire, et recule a moins de 5 blocs ;
//! - le lingot d'or : tendu ou jete, il le prend (a 9 blocs), l'admire 6 s, puis jette ce qu'il troque (la table de
//!   troc) ; le petit le garde ; frappe, il ne veut plus d'or pendant 20 s ; ce qu'il aime d'autre (l'or sous
//!   toutes ses formes), il l'admire aussi, puis le revet ou le range dans sa besace (G23) ;
//! - sa cible abattue, il fete sur place ; un yama-inoshishi abattu, il danse une fois sur dix ; le petit chevauche
//!   les marcassins, d'autres petits perches sur lui (G23) ;
//! - il fuit le gaki et le tatari-gami a moins de 6 blocs, et les onibi (la flamme des ames) a 8 ; il chasse le
//!   yama-inoshishi adulte, puis ni lui ni les siens ne chassent plus de 30 a 120 s ;
//! - hors de Yomi, au bout de 15 s, il devient gaki (et garde ce qu'il porte) ;
//! - il ne laisse que ce qu'il porte (8,5 %) et l'or qu'il gardait ; 5 points d'experience ;
//! - il nait dans les landes de braise (15, par quatre) et le bois de higanbana (5, par trois ou quatre), a toute
//!   lumiere ;
//! - l'inoshishi-musha (la brute piglin) : 50 PV, 7 d'attaque, la hache d'or a la main ; il s'en prend a tout joueur
//!   qu'il voit, or ou non, ne troque jamais, ne fuit rien ; 20 points d'experience ; il garde les bastions.
use super::*;
use compagnons::Foe;

/// La colere, en ticks (ANGER_DURATION).
pub(crate) const ANGER: i32 = 600;
/// Le temps d'admirer un lingot (ADMIRE_DURATION).
pub(crate) const ADMIRE: i32 = 119;
/// Frappe par un joueur, il ne veut plus d'or pendant 20 s.
const NO_ADMIRE: i32 = 400;
/// Hors de Yomi, sa conversion au bout de 300 ticks.
const CONVERT: i32 = 300;
/// Sa vue.
const SIGHT: f64 = 16.0;
/// L'or qu'il voit, et va chercher.
const WANT: f64 = 9.0;
/// Il recule devant qui l'approche a moins de 5 blocs, quand il tient le dokyu.
const BACK_OFF: f64 = 5.0;
/// Un coup par seconde (MeleeAttack.create(20)).
const HIT_CD: i32 = 20;
/// Le petit frappe fuit 5 s.
const BABY_FLEE: f64 = 5.0;

/// L'etat d'un inoshishi-bito ou d'un inoshishi-musha.
#[derive(Clone, Copy, Default)]
pub(crate) struct Hito {
    /// Ticks passes hors de Yomi.
    pub(crate) away: i32,
    hit_cd: i32,
    /// Sa colere : ticks restants.
    pub(crate) anger: i32,
    /// Il admire le lingot qu'il tient : ticks restants.
    pub(crate) admire: i32,
    /// Il ne veut plus d'or : ticks restants.
    pub(crate) admire_off: i32,
    /// L'arme rangee pendant qu'il admire.
    weapon: Option<Stack>,
    /// Le joueur qui lui a tendu l'or.
    giver: Option<u32>,
    /// Le lingot qu'il va chercher, et depuis combien de ticks.
    seek: Option<u32>,
    seek_t: i32,
    /// L'or qu'il garde (le petit, ou l'adulte frappe pendant qu'il admirait).
    pub(crate) pouch: u8,
    /// Il (ou l'un des siens) a chasse il y a peu : ticks restants.
    pub(crate) hunted: i32,
    /// Il fuit ce point : ticks restants.
    flee: i32,
    from: Vec3,
    scan: i32,
    repel: Option<Vec3>,
    /// G23 : ce qu'il garde dans sa besace (Piglin.inventory, 8 places), hors l'or de `pouch`.
    pub(crate) bag: [Option<Stack>; 8],
    /// G23 : il fete la chute de sa cible (CELEBRATE_LOCATION, 15 s) : ticks restants, le lieu, le point ou il va.
    pub(crate) party: i32,
    party_at: Vec3,
    party_to: Option<Vec3>,
    /// G23 : il danse en fetant (un yama-inoshishi abattu, une fois sur dix).
    pub(crate) dance: bool,
    shown_dance: bool,
    /// G23 : sa cible, vue en dernier : ou, et si c'etait un yama-inoshishi.
    last: Option<(Vec3, bool)>,
    /// G23 : le petit chevauche (RIDE) : l'attente avant d'y songer, la monture qu'il vise, le temps de monte restant.
    ride_cd: i32,
    ride_to: Option<u32>,
    pub(crate) ride_t: i32,
}
crate::coutures::suit!(Hito: from, repel, party_at, party_to, last);

/// L'inoshishi-bito et l'inoshishi-musha.
pub(crate) fn piglin(kind: shared::mobs::Espece) -> bool {
    mk::piglin_kind(kind)
}

/// Son katana d'or.
pub(crate) fn sword() -> Stack {
    Stack::new(items::tool_id(items::SWORD, 6), 1)
}

/// La hache d'or du musha.
pub(crate) fn axe() -> Stack {
    Stack::new(items::tool_id(items::AXE, 6), 1)
}

/// Une piece d'armure d'or.
pub(crate) fn golden(id: shared::items::Id) -> bool {
    items::armor(id).is_some_and(|(_, tier)| tier == 3)
}

/// G23 : ce qu'il aime (le mot-cle `piglin_loved`) : les minerais d'or, le bloc d'or, la sumi doree, le plateau de
/// balance leger, le lingot, le bonsho, le wadokei, le daikon dore, le kabocha dore, les kin-ringo, l'armure, les
/// outils, le hoko et le bajo d'or, l'armure d'omugai d'or, l'or brut et son bloc, le kin-tanpopo.
pub(crate) fn loved(id: shared::items::Id) -> bool {
    use shared::blocks as b;
    golden(id)
        || items::tool(id).is_some_and(|(_, tier)| tier == 6)
        || matches!(
            id,
            items::GOLD_INGOT | items::RAW_GOLD | items::GOLDEN_DAIKON | items::GOLDEN_KABOCHA | items::KIN_RINGO | items::KIN_RINGO_KAMI | items::WADOKEI | items::BAJO_GOLD | items::HOKO_GOLD | items::OMUGAI_YOROI_GOLD
        )
        || [b::GOLD_ORE, b::GOLD_BLOCK, b::RAW_GOLD_BLOCK, b::LIGHT_PLATE, b::BONSHO, shared::flowers::KIN_TANPOPO, shared::ishi::block(shared::ishi::SUMI_DORE)].iter().any(|&k| k as shared::items::Id == id)
}

/// G23 : il range ce qu'il a admire (PiglinAi.stopHoldingOffHandItem) : il revet la piece d'or qui manque a son
/// armure, prend l'arme d'or s'il n'en a pas, sinon le met dans sa besace ; ce qui n'y tient plus, il le rend.
fn stow(m: &mut Mob, st: Stack) -> Option<Stack> {
    if st.id == items::GOLD_INGOT {
        m.hito.pouch = m.hito.pouch.saturating_add(1);
        return None;
    }
    if let Some((slot, _)) = items::armor(st.id).filter(|_| golden(st.id)) {
        if m.gear(1 + slot as usize).is_none() {
            m.set_gear(1 + slot as usize, Some(st));
            return None;
        }
    }
    if m.hand.is_none() && items::tool(st.id).is_some_and(|(k, _)| k == items::SWORD || k == items::AXE) {
        m.hand = Some(st);
        return None;
    }
    match m.hito.bag.iter_mut().find(|s| s.is_none()) {
        Some(s) => {
            *s = Some(st);
            None
        }
        None => Some(st),
    }
}

/// Il cesse d'admirer (frappe, mort, change en gaki) : ce qu'il tenait va a sa besace, son arme reprend sa main.
fn stop_admiring(m: &mut Mob) -> Option<Stack> {
    if m.hito.admire <= 0 {
        return None;
    }
    m.hito.admire = 0;
    let held = m.hand.take();
    m.hand = m.hito.weapon.take();
    held.and_then(|st| stow(m, st))
}

/// La table de troc (piglin_bartering) : le poids de chaque lot, sur 469 (le hoshi-momen depuis G10). Le quartz est
/// l'eclat de sekiei, la charge de feu le hidama, la fleche spectrale la hotaru-ya (G23), la pierre noire le sumi-ishi,
/// la brique du Nether le kuro-renga.
pub(crate) fn barter(rng: &mut Rng) -> Stack {
    let soul = |rng: &mut Rng| shared::ench::Ench::NONE.with(shared::ench::SOUL_SPEED, rng.range(1, 4) as u8);
    let mut roll = rng.range(0, 469);
    let lots: [(i32, u8); 19] = [(5, 0), (8, 1), (8, 2), (8, 3), (10, 4), (10, 5), (10, 6), (10, 18), (20, 7), (20, 8), (40, 9), (40, 10), (40, 11), (40, 12), (40, 13), (40, 14), (40, 15), (40, 16), (40, 17)];
    let lot = lots
        .iter()
        .find(|(w, _)| {
            roll -= w;
            roll < 0
        })
        .map_or(17, |l| l.1);
    let n = |rng: &mut Rng, a: i32, b: i32| rng.range(a, b + 1) as u8;
    match lot {
        0 => Stack { ench: soul(rng), ..Stack::new(items::BOOK, 1) },
        1 => {
            let id = items::armor_id(3, 2);
            Stack { dur: items::max_dur(id), ench: soul(rng), ..Stack::new(id, 1) }
        }
        2 => shared::potion::stack(items::SPLASH_POTION, shared::potion::FIRE_RESISTANCE),
        3 => shared::potion::stack(items::POTION, shared::potion::FIRE_RESISTANCE),
        4 => shared::potion::stack(items::POTION, shared::potion::WATER),
        5 => Stack::new(items::IRON_NUGGET, n(rng, 10, 36)),
        6 => Stack::new(items::PEARL, n(rng, 2, 4)),
        7 => Stack::new(items::STRING, n(rng, 3, 9)),
        8 => Stack::new(shared::yomi::SEKIEI, n(rng, 5, 12)),
        9 => Stack::new(OBSIDIAN as shared::items::Id, 1),
        10 => Stack::new(shared::tamashii::NAMIDA as shared::items::Id, n(rng, 1, 3)),
        11 => Stack::new(items::HIDAMA, 1),
        12 => Stack::new(items::LEATHER, n(rng, 2, 4)),
        13 => Stack::new(SOUL_SAND as shared::items::Id, n(rng, 2, 8)),
        14 => Stack::new(items::KURO_HEN, n(rng, 2, 8)),
        15 => Stack::new(items::HOTARU_YA, n(rng, 6, 12)),
        16 => Stack::new(GRAVEL as shared::items::Id, n(rng, 8, 16)),
        18 => Stack::new(shared::momen::HOSHI_MOMEN as shared::items::Id, 1),
        _ => Stack::new(shared::ishi::block(shared::ishi::SUMI) as shared::items::Id, n(rng, 8, 16)),
    }
}

/// Ce qu'il laisse en mourant, en plus de ce qu'il porte : l'or qu'il gardait, et le lingot qu'il admirait (son arme
/// reprend sa main).
pub(crate) fn death_drops(m: &mut Mob) -> Vec<Stack> {
    let mut out: Vec<Stack> = stop_admiring(m).into_iter().collect();
    // G23 : sa besace se vide (Piglin.dropCustomDeathLoot).
    out.extend(m.hito.bag.iter_mut().filter_map(|s| s.take()));
    if m.hito.pouch > 0 {
        out.push(Stack::new(items::GOLD_INGOT, m.hito.pouch));
        m.hito.pouch = 0;
    }
    out
}

/// Il prend le lingot en main pour l'admirer ; son arme attend.
fn hold_gold(m: &mut Mob, giver: Option<u32>) {
    hold_loved(m, Stack::new(items::GOLD_INGOT, 1), giver);
}

/// G23 : il prend en main ce qu'il aime pour l'admirer (PiglinAi.holdInOffhand, admireGoldItem) ; son arme attend.
fn hold_loved(m: &mut Mob, st: Stack, giver: Option<u32>) {
    m.hito.weapon = m.hand.take();
    m.hand = Some(st);
    (m.hito.admire, m.hito.giver, m.hito.seek) = (ADMIRE, giver, None);
    m.nob.bow = nobushi::Bow::Empty;
    m.pet.kept = true;
}

impl Server {
    /// Les gardes et les habitants que la generation vient de poser (voir `shared::onigashima`,
    /// `shared::structures::residents`) : inoshishi-bito, inoshishi-musha et yama-inoshishi, equipes comme a leur
    /// naissance, la yamauba et son neko, les captifs de la kamakura ; ils ne s'en vont jamais.
    pub(crate) fn settle_guards(&mut self) {
        for (p, kind) in std::mem::take(&mut self.world.new_guards) {
            let id = self.next_drop;
            let yaw = self.rng.range(0, 360) as f64;
            self.spawn_mob(kind, Vec3::from(p), 0.0, mk::max_hp(kind));
            // Les cristaux reiseki des aiguilles du Zenith, les sazae-oni de la pagode, le neko de la yamauba et le
            // villageois de la kamakura ne s'equipent pas.
            if !matches!(kind, mk::REISEKI | mk::SAZAE_ONI | mk::NEKO | mk::VILLAGER | mk::CHEST_CART) {
                self.monster_finalize(id);
            }
            // Le daihachi a malle des galeries de mine garde le butin de la mine abandonnee.
            if kind == mk::CHEST_CART {
                let q = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
                let mut loot = shared::gen::chest_loot(0, self.world.graine(), q, shared::structures::LOOT_MINE);
                loot.resize(mk::cargo_slots(kind), None);
                self.world.cargo.insert(id, loot);
            }
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = yaw;
                // Le neko de la cabane est tout noir.
                if kind == mk::NEKO {
                    m.pet.variant = mk::NEKO_VARIANTS - 1;
                }
            }
        }
    }

    /// Un inoshishi-bito qui nait (Piglin.finalizeSpawn) : un sur cinq est petit ; l'adulte a le dokyu ou le katana
    /// d'or, et chaque piece d'armure d'or une fois sur dix. Le musha a sa hache d'or.
    pub(crate) fn hito_finalize(&mut self, id: u32) {
        let Some(kind) = self.mobs.iter().find(|m| m.id == id).map(|m| m.kind) else { return };
        let special = self.special_multiplier(self.mob_at(id));
        let mut gear: [Option<Stack>; 5] = [None; 5];
        let mut baby = false;
        if kind == mk::INOSHISHI_MUSHA {
            gear[0] = Some(axe());
        } else if self.rng.d() < 0.2 {
            baby = true;
        } else {
            for slot in 0..4u8 {
                if self.rng.d() < 0.1 {
                    gear[1 + slot as usize] = Some(Stack::new(items::armor_id(slot, 3), 1));
                }
            }
            gear[0] = Some(if self.rng.d() < 0.5 { Stack::new(items::DOKYU, 1) } else { sword() });
        }
        for (slot, st) in gear.iter_mut().enumerate() {
            let Some(st) = st.as_mut() else { continue };
            st.dur = items::max_dur(st.id);
            if self.rng.d() < if slot == 0 { 0.25 } else { 0.5 } * special {
                let mut s = *st;
                self.spawn_enchant(&mut s, special);
                *st = s;
            }
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
        for (slot, st) in gear.into_iter().enumerate() {
            if st.is_some() && m.gear(slot).is_none() {
                m.set_gear(slot, st);
            }
        }
        if baby {
            m.age = -mk::BABY_TIME;
            let msg = Self::mob_msg(m);
            self.broadcast(msg, None);
        }
    }

    /// Le joueur porte-t-il une piece d'or (PiglinAi.isWearingSafeArmor) ?
    pub(crate) fn wears_gold(&self, player: u32) -> bool {
        self.clients.get(&player).is_some_and(|c| c.armor.iter().flatten().any(|st| golden(st.id)))
    }

    /// L'onibi le plus proche, a 8 blocs (4 en hauteur), cherche toutes les secondes.
    fn hito_repellent(&self, at: Vec3) -> Option<Vec3> {
        let c = cell(at);
        let mut best: Option<(f64, Vec3)> = None;
        for dy in -4..=4 {
            for dz in -8..=8 {
                for dx in -8..=8 {
                    let p = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if self.world.get(p).is_some_and(|(b, _)| b == ONIBI) {
                        let v = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
                        let d = v.distance_squared(at);
                        if best.is_none_or(|(bd, _)| d < bd) {
                            best = Some((d, v));
                        }
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// G23 : le petit se hisse sur le marcassin, ou sur le plus haut des petits qui y sont deja (Piglin.startRiding,
    /// trois etages au plus).
    pub(super) fn hito_mount(&mut self, rider: u32, base: u32) {
        let mut top = base;
        for _ in 0..2 {
            let up = self.mobs.iter().find(|v| v.id == top).and_then(|v| v.ride.seats.iter().find_map(|s| if let crate::bateau::Seat::Mob(x) = s { Some(*x) } else { None }));
            match up {
                Some(x) => top = x,
                None => break,
            }
        }
        let free = self.mobs.iter().find(|v| v.id == top).is_some_and(|v| v.hp > 0.0 && v.ride.seats.is_empty() && (v.kind == mk::YAMA_INOSHISHI || v.kind == mk::INOSHISHI_BITO) && v.age < 0.0);
        if !free || top == rider || self.mobs.iter().any(|r| r.id == rider && (r.seat.is_some() || !r.ride.seats.is_empty())) {
            return;
        }
        if let Some(v) = self.mobs.iter_mut().find(|v| v.id == top) {
            v.jockey = true;
            v.ride.seats.push(crate::bateau::Seat::Mob(rider));
        }
        if let Some(r) = self.mobs.iter_mut().find(|r| r.id == rider) {
            r.seat = Some(top);
        }
        self.announce_seats(top);
    }

    /// Un inoshishi-bito a lance une chasse : les adultes des siens a 16 blocs ne chasseront plus de 30 a 120 s
    /// (PiglinAi.broadcastDontKillAnyMoreHoglinsForAWhile).
    pub(super) fn hito_hunted(&mut self, at: Vec3, by: u32) {
        for o in self.mobs.iter_mut().filter(|o| o.id != by && o.kind == mk::INOSHISHI_BITO && o.age >= 0.0 && o.hp > 0.0 && o.pos.distance(at) <= SIGHT) {
            o.hito.hunted = o.hito.hunted.max(self.rng.range(600, 2401));
        }
    }

    /// Fache contre ce joueur ceux des siens qui voient `at` (a 16 blocs), sauf qui a deja une cible plus proche
    /// (PiglinAi.broadcastAngerTarget).
    fn hito_spread(&mut self, at: Vec3, by: u32, player: u32) {
        let Some(from) = self.clients.get(&player).map(|c| Vec3::from(c.pos)) else { return };
        let eye = at + Vec3::Y * 1.6;
        let seen: Vec<u32> = self
            .mobs
            .iter()
            .filter(|o| o.id != by && piglin(o.kind) && o.age >= 0.0 && o.hp > 0.0 && o.pos.distance(at) <= SIGHT)
            .filter(|o| shared::path::sees(&self.world, eye, o.pos + Vec3::Y * 1.6))
            .map(|o| o.id)
            .collect();
        for o in self.mobs.iter_mut().filter(|o| seen.contains(&o.id)) {
            let mine = match o.nob.foe {
                Some(Foe::Player(p)) => self.clients.get(&p).map(|c| c.loin_de(o.pos)),
                Some(Foe::Mob(_)) => Some(0.0),
                None => None,
            };
            if mine.is_none_or(|d| d > from.distance(o.pos)) || o.nob.foe == Some(Foe::Player(player)) {
                o.nob.foe = Some(Foe::Player(player));
                o.hito.anger = ANGER;
            }
        }
    }

    /// Frappe par un joueur (PiglinAi.wasHurtBy) : il lache l'or qu'il admirait (et le garde), ne veut plus d'or 20 s ;
    /// le petit s'enfuit, l'adulte se fache ; tous deux fachent les leurs qui les voient.
    pub(crate) fn hito_struck(&mut self, mob_id: u32, player: u32) {
        let fair = self.clients.get(&player).is_some_and(|c| !c.dead && !shared::rules::invulnerable(c.mode));
        let Some(from) = self.clients.get(&player).map(|c| Vec3::from(c.pos)) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.hp > 0.0 && piglin(m.kind)) else { return };
        let spilled = stop_admiring(m).map(|st| (m.pos + Vec3::Y, st));
        m.hito.admire_off = NO_ADMIRE;
        m.hito.seek = None;
        let at = m.pos;
        let musha = m.kind == mk::INOSHISHI_MUSHA;
        if m.age < 0.0 {
            (m.panic, m.flee_from) = (BABY_FLEE, from);
        } else if fair {
            m.nob.foe = Some(Foe::Player(player));
            m.hito.anger = ANGER;
        }
        if fair && musha {
            self.sound(cell(at), shared::proto::sound::BETE, shared::proto::sound::BETE_MUSHA_FACHE);
            self.hito_spread(at, mob_id, player);
        } else if fair {
            self.sound(cell(at), shared::proto::sound::HITO, 2);
            self.hito_spread(at, mob_id, player);
        }
        if let Some((p, st)) = spilled {
            self.spawn_drop(p, Vec3::ZERO, st, 0.5);
        }
    }

    /// Une creature en frappe une autre (voir `raider_hack`) : l'inoshishi-bito frappe riposte (pas contre les siens),
    /// le yama-inoshishi adulte aussi.
    pub(crate) fn hito_feud(&mut self, victim: u32, by: u32) {
        let Some(kind) = self.mobs.iter().find(|m| m.id == by).map(|m| m.kind) else { return };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == victim && m.hp > 0.0 && m.age >= 0.0) else { return };
        if (piglin(m.kind) && !piglin(kind)) || (m.kind == mk::YAMA_INOSHISHI && piglin(kind)) {
            m.nob.foe = Some(Foe::Mob(by));
        }
    }

    /// Un joueur ouvre un coffre (`sight`) ou casse de l'or : les inoshishi-bito a 16 blocs qui ne font rien d'autre (et
    /// qui le voient, pour le coffre) se fachent contre lui (PiglinAi.angerNearbyPiglins).
    pub(crate) fn hito_anger(&mut self, player: u32, sight: bool) {
        let Some(c) = self.clients.get(&player) else { return };
        if c.dead || shared::rules::invulnerable(c.mode) {
            return;
        }
        let (pos, eye) = (Vec3::from(c.pos), c.eye());
        let angry: Vec<u32> = self
            .mobs
            .iter()
            .filter(|m| m.kind == mk::INOSHISHI_BITO && m.hp > 0.0 && m.hito.admire <= 0 && m.nob.foe.is_none())
            .filter(|m| (m.pos.x - pos.x).abs() <= SIGHT && (m.pos.y - pos.y).abs() <= SIGHT && (m.pos.z - pos.z).abs() <= SIGHT)
            .filter(|m| !sight || shared::path::sees(&self.world, m.pos + Vec3::Y * m.dims().1 * 0.85, eye))
            .map(|m| m.id)
            .collect();
        for m in self.mobs.iter_mut().filter(|m| angry.contains(&m.id)) {
            m.nob.foe = Some(Foe::Player(player));
            m.hito.anger = ANGER;
        }
        if let Some(m) = self.mobs.iter().find(|m| angry.contains(&m.id)) {
            self.sound(cell(m.pos), shared::proto::sound::HITO, 2);
        }
    }

    /// Un lingot d'or tendu a un inoshishi-bito adulte (PiglinAi.mobInteract) : il le prend et l'admire.
    pub(crate) fn hito_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (creative, held, near) = (c.mode == shared::rules::CREATIVE, c.inv[c.sel], c.eye());
        if c.dead || held.is_none_or(|st| st.id != items::GOLD_INGOT) {
            return false;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::INOSHISHI_BITO && m.hp > 0.0) else { return false };
        if m.age < 0.0 || m.hito.admire > 0 || m.hito.admire_off > 0 || near.distance(m.pos) > 6.0 {
            return false;
        }
        hold_gold(m, Some(id));
        let at = m.pos;
        if !creative {
            if let (Some(c), Some(st)) = (self.clients.get_mut(&id), held) {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
                c.inv_dirty = true;
            }
        }
        self.sound(cell(at), shared::proto::sound::HITO, 0);
        self.emaki_event(id, shared::emaki::ev::DISTRACT_PIGLIN);
        true
    }

    /// La demo : sur la roche de Yomi, un inoshishi-bito au dokyu, un autre au katana d'or et au kabuto d'or qui admire
    /// un lingot, un petit, et un inoshishi-musha a la hache d'or.
    pub(crate) fn demo_inoshishibito(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..12 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { ABYSS_ROCK } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        for (x, z, kind, look) in [(-2.6, 6.0, mk::INOSHISHI_BITO, 0), (-0.6, 5.0, mk::INOSHISHI_BITO, 1), (0.9, 4.2, mk::INOSHISHI_BITO, 2), (2.8, 6.4, mk::INOSHISHI_MUSHA, 3)] {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + z), 0.0, mk::max_hp(kind));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI;
                match look {
                    0 => m.hand = Some(Stack::new(items::DOKYU, 1)),
                    1 => {
                        m.hand = Some(sword());
                        m.head = Some(Stack::new(items::armor_id(0, 3), 1));
                        m.wear[0] = Some(Stack::new(items::armor_id(1, 3), 1));
                        hold_gold(m, None);
                        m.hito.admire = i32::MAX / 2;
                    }
                    2 => m.age = -mk::BABY_TIME,
                    _ => m.hand = Some(axe()),
                }
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Il a fini d'admirer : l'adulte jette ce qu'il troque vers qui lui a donne l'or (ou le joueur le plus proche qu'il
    /// voit), le petit garde le lingot ; son arme reprend sa main.
    fn hito_done(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)]) {
        let held = m.hand.take();
        m.hand = m.hito.weapon.take();
        // G23 : ce qui n'est pas le lingot, il le garde (et rend ce qui ne tient plus) ; le petit garde aussi le lingot.
        if m.age < 0.0 || held.is_some_and(|st| st.id != items::GOLD_INGOT) {
            if let Some(st) = held.and_then(|st| stow(m, st)) {
                let a = self.rng.d() * std::f64::consts::TAU;
                self.spawn_drop(m.pos + Vec3::Y * 1.2, Vec3::new(a.sin(), 0.6, a.cos()) * 3.0, st, 0.5);
            }
            m.hito.giver = None;
            return;
        }
        let from = m.pos + Vec3::Y * (m.dims().1 * 0.85 - 0.3);
        let eye = m.pos + Vec3::Y * m.dims().1 * 0.85;
        let to = m
            .hito
            .giver
            .and_then(|g| players.iter().find(|p| p.0 == g && p.1.distance(m.pos) <= SIGHT))
            .or_else(|| players.iter().filter(|p| !p.3 && p.1.distance(m.pos) <= SIGHT && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.5)).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos))))
            .map(|p| p.1);
        let dir = match to {
            Some(t) => Vec3::new(t.x - m.pos.x, 0.0, t.z - m.pos.z).normalize_or_zero(),
            None => {
                let a = self.rng.d() * std::f64::consts::TAU;
                Vec3::new(a.sin(), 0.0, a.cos())
            }
        };
        let st = barter(&mut self.rng);
        self.spawn_drop(from, dir * 6.0 + Vec3::Y * 2.0, st, 0.5);
        self.sound(cell(m.pos), shared::proto::sound::HITO, 1);
        m.hito.giver = None;
    }

    /// Un tick du peuple sanglier : sa conversion hors de Yomi, l'or, la fuite, le combat, la chasse.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn hito_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let brute = m.kind == mk::INOSHISHI_MUSHA;
        let baby = m.age < 0.0;
        m.hito.hit_cd -= 1;
        m.hito.anger -= 1;
        m.hito.admire_off -= 1;
        m.hito.hunted -= 1;
        m.hito.party -= 1;
        m.hito.ride_cd -= 1;
        // G23 : sa danse se voit (Piglin.DATA_IS_DANCING).
        let dancing = m.hito.party > 0 && m.hito.dance;
        if dancing != m.hito.shown_dance {
            m.hito.shown_dance = dancing;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: dancing as i16, metier: 0 }));
        }
        // Hors de Yomi, il devient gaki, avec ce qu'il porte (AbstractPiglin.finishConversion).
        if self.srv.dim != shared::terre::YOMI {
            m.hito.away += 1;
            if m.hito.away > CONVERT {
                if let Some(st) = stop_admiring(m) {
                    acts.push(Act::Drop(m.pos + Vec3::Y, st));
                }
                let musha = m.kind == mk::INOSHISHI_MUSHA;
                m.kind = mk::GAKI;
                m.hp = m.max_hp();
                (m.target, m.nob.foe, m.panic) = (None, None, 0.0);
                m.nob.bow = nobushi::Bow::Empty;
                acts.push(Act::Send(Server::mob_msg(m)));
                if musha {
                    self.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_MUSHA_GAKI);
                } else {
                    self.sound(cell(m.pos), shared::proto::sound::HITO, 3);
                }
                return None;
            }
        } else {
            m.hito.away = 0;
        }
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
        }
        // Le petit frappe s'enfuit (voir `hito_struck`).
        if m.panic > 0.0 {
            return None;
        }
        let (hw, mh) = m.dims();
        let eye = m.pos + Vec3::Y * mh * 0.85;
        // Il admire l'or qu'il tient, sans bouger.
        if m.hito.admire > 0 {
            m.hito.admire -= 1;
            if m.hito.admire == 0 {
                self.hito_done(m, players);
            }
            return Some((Vec3::ZERO, None));
        }
        if !brute && m.hito.admire_off <= 0 && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            // G23 : tout ce qu'il aime, pas seulement le lingot (PiglinAi.wantsToPickup) ; il le prend un a un.
            let gold = |d: &&crate::Drop| loved(d.stack.id) && d.age >= d.delay && self.reste(d) > 0;
            // Le lingot qu'il touche : il le prend (sa boite elargie d'un bloc sur les cotes).
            let touched = self.srv.drops.iter().filter(gold).find(|d| (d.pos.x - m.pos.x).abs() <= hw + 1.0 && (d.pos.z - m.pos.z).abs() <= hw + 1.0 && d.pos.y >= m.pos.y - 0.1 && d.pos.y <= m.pos.y + mh + 0.1).map(|d| d.id);
            if let Some(id) = touched {
                let took = self.srv.drops.iter().find(|d| d.id == id).map_or(Stack::new(items::GOLD_INGOT, 1), |d| Stack { n: 1, ..d.stack });
                self.prendre(id, 1);
                hold_loved(m, took, None);
                self.sound(cell(m.pos), shared::proto::sound::HITO, 0);
                return Some((Vec3::ZERO, None));
            }
            // Celui qu'il voit a 9 blocs : il y court (10 s au plus, puis il y renonce 10 s).
            let seen = self.srv.drops.iter().filter(gold).filter(|d| d.pos.distance(m.pos) <= WANT && shared::path::sees(&self.srv.world, eye, d.pos + Vec3::Y * 0.2)).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos))).map(|d| (d.id, d.pos));
            match seen {
                Some((id, at)) => {
                    if m.hito.seek != Some(id) {
                        (m.hito.seek, m.hito.seek_t) = (Some(id), 0);
                    }
                    m.hito.seek_t += 1;
                    if m.hito.seek_t > 200 {
                        (m.hito.seek, m.hito.admire_off) = (None, 200);
                    } else {
                        let want = steer(&self.srv.world, m, at, speed, self.srv.rules.difficulty, &mut self.rng, paths);
                        let dir = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).normalize_or_zero();
                        return Some((want, Some(dir)));
                    }
                }
                None => m.hito.seek = None,
            }
        }
        // Il fuit le gaki et le tatari-gami a moins de 6 blocs, 5 a 7 s.
        if !brute {
            let scary = scene.bodies.iter().filter(|b| matches!(b.kind, mk::GAKI | mk::TATARIGAMI) && b.pos.distance(m.pos) < 6.0).find(|b| shared::path::sees(&self.srv.world, eye, b.pos + Vec3::Y * b.h * 0.85)).map(|b| b.pos);
            if let Some(p) = scary {
                (m.hito.flee, m.hito.from) = (self.rng.range(100, 141), p);
                m.nob.foe = None;
            }
            if m.hito.flee > 0 {
                m.hito.flee -= 1;
                let away = Vec3::new(m.pos.x - m.hito.from.x, 0.0, m.pos.z - m.hito.from.z).normalize_or_zero();
                return Some((away * speed, Some(away)));
            }
        }
        // Le petit ne se bat pas ; il fete, puis chevauche un marcassin (ou un autre petit) de temps en temps.
        if baby {
            m.nob.foe = None;
            if let Some(w) = self.hito_party(m, speed, paths) {
                return Some(w);
            }
            return self.hito_ride(m, scene, eye, speed, paths, acts);
        }
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8, 0.3)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h, b.hw)),
        };
        // G23 : sa cible tombee, il va feter sur place 15 s (StartCelebratingIfTargetDead) ; un yama-inoshishi abattu,
        // il danse une fois sur dix (PiglinAi.wantsToDance).
        if let Some(f) = m.nob.foe {
            let fell = match f {
                Foe::Player(p) => !players.iter().any(|x| x.0 == p),
                Foe::Mob(id) => scene.body(id).is_none(),
            };
            if fell {
                if let Some((p, boar)) = m.hito.last.take() {
                    (m.hito.party, m.hito.party_at, m.hito.party_to) = (300, p, None);
                    m.hito.dance = boar && self.rng.d() < 0.1;
                    self.sound(cell(m.pos), shared::proto::sound::HITO, 4);
                }
                m.nob.foe = None;
            } else if let Some((p, _, _)) = at(f) {
                m.hito.last = Some((p, matches!(f, Foe::Mob(id) if scene.body(id).is_some_and(|b| b.kind == mk::YAMA_INOSHISHI))));
            }
        }
        let range = m.follow_range();
        if m.nob.foe.is_some_and(|f| at(f).is_none_or(|(p, _, _)| p.distance(m.pos) > range * 2.0)) {
            m.nob.foe = None;
        }
        // Sa colere passee, il laisse en paix qui porte de l'or.
        if !brute && m.hito.anger <= 0 && matches!(m.nob.foe, Some(Foe::Player(p)) if self.wears_gold(p)) {
            m.nob.foe = None;
        }
        // Sa cible, une fois sur dix : le gashadokuro qu'il voit, sinon le joueur sans or (le musha : tout joueur).
        if m.nob.foe.is_none() && self.rng.range(0, 10) == 0 {
            let sees = |p: Vec3, h: f64| shared::path::sees(&self.srv.world, eye, p + Vec3::Y * h * 0.85);
            let near = |a: &Vec3, b: &Vec3| a.distance(m.pos).total_cmp(&b.distance(m.pos));
            let nemesis = scene.bodies.iter().filter(|b| b.kind == mk::GASHADOKURO && b.pos.distance(m.pos) <= SIGHT && sees(b.pos, b.h)).min_by(|a, b| near(&a.pos, &b.pos)).map(|b| Foe::Mob(b.id));
            let player = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) <= SIGHT && (brute || !self.wears_gold(p.0)) && sees(p.1, 1.8)).min_by(|a, b| near(&a.1, &b.1)).map(|p| Foe::Player(p.0));
            m.nob.foe = nemesis.or(player);
            m.nob.seen = 0;
            // Le musha qui prend quelqu'un pour cible se fache (PiglinBrute : angry).
            if brute && m.nob.foe.is_some() {
                self.sound(cell(m.pos), shared::proto::sound::BETE, shared::proto::sound::BETE_MUSHA_FACHE);
            }
        }
        // Sinon il chasse le yama-inoshishi adulte qu'il voit, si nul des siens n'a chasse depuis peu.
        if m.nob.foe.is_none() && !brute && m.hito.hunted <= 0 && self.rng.range(0, 10) == 0 {
            let prey = scene
                .bodies
                .iter()
                .filter(|b| b.kind == mk::YAMA_INOSHISHI && !b.baby && b.pos.distance(m.pos) <= SIGHT)
                .filter(|b| shared::path::sees(&self.srv.world, eye, b.pos + Vec3::Y * b.h * 0.85))
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)));
            if let Some(b) = prey {
                m.nob.foe = Some(Foe::Mob(b.id));
                m.hito.hunted = self.rng.range(600, 2401);
                acts.push(Act::Hunted(m.pos, m.id));
            }
        }
        let Some(foe) = m.nob.foe else {
            if m.nob.bow != nobushi::Bow::Empty && !matches!(m.nob.bow, nobushi::Bow::Charged(_) | nobushi::Bow::Ready) {
                m.nob.bow = nobushi::Bow::Empty;
            }
            // Les onibi : il s'en eloigne.
            m.hito.scan -= 1;
            if m.hito.scan <= 0 && !brute {
                m.hito.scan = 20;
                m.hito.repel = self.hito_repellent(m.pos);
            }
            if let Some(r) = m.hito.repel.filter(|_| !brute) {
                let away = Vec3::new(m.pos.x - r.x, 0.0, m.pos.z - r.z).normalize_or_zero();
                return Some((away * speed, Some(away)));
            }
            m.hito.last = None;
            return self.hito_party(m, speed, paths);
        };
        let (goal, h, thw) = at(foe)?;
        let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let sees = shared::path::sees(&self.srv.world, eye, goal + Vec3::Y * h * 0.85);
        // Au dokyu : il approche, recule a moins de 5 blocs, bande et tire.
        if m.hand.is_some_and(|st| st.id == items::DOKYU) {
            if sees != (m.nob.seen > 0) {
                m.nob.seen = 0;
            }
            m.nob.seen += if sees { 1 } else { -1 };
            let waiting = matches!(m.nob.bow, nobushi::Bow::Charged(_));
            let far = (m.pos.distance_squared(goal) > 64.0 || m.nob.seen < 5) && !waiting;
            let want = if far {
                let k = if m.nob.bow == nobushi::Bow::Empty { 1.0 } else { 0.5 };
                steer(&self.srv.world, m, goal, speed * mk::pace(k), self.srv.rules.difficulty, &mut self.rng, paths)
            } else if flat.length() < BACK_OFF {
                -dir * speed * mk::pace(0.75)
            } else {
                Vec3::ZERO
            };
            self.dokyu_tick(m, goal, h, flat, sees, far, acts);
            return Some((want, Some(dir)));
        }
        // Au corps a corps : il court et frappe une fois par seconde.
        let reach = flat.x.abs() < hw + thw + 0.8 && flat.z.abs() < hw + thw + 0.8 && goal.y < m.pos.y + mh && goal.y + h > m.pos.y;
        let want = if flat.length() > hw + thw + 0.3 { steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
        if reach && m.hito.hit_cd <= 0 && sees {
            m.hito.hit_cd = HIT_CD;
            let dmg = m.melee() + m.hand.as_ref().map_or(0.0, oni::weapon_bonus);
            let knock = dir * 4.0 + Vec3::Y * 2.0;
            acts.push(match foe {
                Foe::Player(p) => Act::Hurt(p, dmg, knock, m.id),
                Foe::Mob(v) => Act::Hack(v, dmg, knock, m.id),
            });
        }
        Some((want, Some(dir)))
    }

    /// G23 : il fete (CELEBRATE) : il va au lieu de la chute, a 2 blocs pres ; s'il danse, il y tourne a 4 blocs pres,
    /// plus lentement (0,6).
    fn hito_party(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if m.hito.party <= 0 {
            m.hito.party_to = None;
            return None;
        }
        let near = if m.hito.dance { 4.0 } else { 2.0 };
        let flat = |a: Vec3, b: Vec3| Vec3::new(a.x - b.x, 0.0, a.z - b.z).length();
        if m.hito.party_to.is_none_or(|t| flat(t, m.pos) < 0.8 && m.hito.dance) {
            let (dx, dz) = ((self.rng.d() * 2.0 - 1.0) * near, (self.rng.d() * 2.0 - 1.0) * near);
            m.hito.party_to = Some(m.hito.party_at + Vec3::new(dx, 0.0, dz));
        }
        let to = m.hito.party_to?;
        if flat(m.hito.party_at, m.pos) <= near && !m.hito.dance {
            return Some((Vec3::ZERO, None));
        }
        let pace = if m.hito.dance { 0.6 } else { 1.0 };
        let want = steer(&self.srv.world, m, to, speed * mk::pace(pace), self.srv.rules.difficulty, &mut self.rng, paths);
        let dir = Vec3::new(to.x - m.pos.x, 0.0, to.z - m.pos.z).normalize_or_zero();
        Some((want, Some(dir)))
    }

    /// G23 : le petit chevauche (PiglinAi RIDE) : toutes les 10 a 40 s, il va au marcassin (yama-inoshishi petit) qu'il
    /// voit a 16 blocs, y monte (sur le plus haut des petits deja perches, trois au plus), et y reste 10 a 30 s.
    fn hito_ride(&mut self, m: &mut Mob, scene: &compagnons::Scene, eye: Vec3, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        if m.hito.ride_to.is_some_and(|id| scene.body(id).is_none_or(|b| !b.baby || b.pos.distance(m.pos) > SIGHT)) {
            m.hito.ride_to = None;
        }
        if m.hito.ride_to.is_none() && m.hito.ride_cd <= 0 {
            m.hito.ride_cd = self.rng.range(200, 801);
            m.hito.ride_to = scene
                .bodies
                .iter()
                .filter(|b| b.kind == mk::YAMA_INOSHISHI && b.baby && b.pos.distance(m.pos) <= SIGHT)
                .filter(|b| shared::path::sees(&self.srv.world, eye, b.pos + Vec3::Y * b.h * 0.85))
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| b.id);
        }
        let b = scene.body(m.hito.ride_to?)?;
        if Vec3::new(b.pos.x - m.pos.x, 0.0, b.pos.z - m.pos.z).length() < b.hw + m.dims().0 + 0.6 {
            acts.push(Act::HitoRide(m.id, b.id));
            m.hito.ride_to = None;
            m.hito.ride_t = self.rng.range(200, 601);
            return Some((Vec3::ZERO, None));
        }
        let want = steer(&self.srv.world, m, b.pos, speed * mk::pace(0.8), self.srv.rules.difficulty, &mut self.rng, paths);
        let dir = Vec3::new(b.pos.x - m.pos.x, 0.0, b.pos.z - m.pos.z).normalize_or_zero();
        Some((want, Some(dir)))
    }

    /// G23 : le petit perche compte son temps de monte, puis descend.
    pub(super) fn hito_seated(&mut self, m: &mut Mob) {
        m.hito.ride_t -= 1;
        if m.hito.ride_t <= 0 || m.age >= 0.0 {
            m.seat = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn tick(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    fn yomi(srv: &mut Server) -> (f64, std::sync::mpsc::Receiver<ServerMsg>) {
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.dim = 1;
        let y = ground(srv);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 16.5]);
        c.ready = true;
        c.dim = 1;
        srv.clients.insert(1, c);
        (y, rx)
    }

    /// D12f : l'inoshishi-bito nait arme (dokyu ou katana d'or), un sur cinq petit ; il laisse en paix qui porte de
    /// l'or, frappe les autres de son katana ; frappe, il fache les siens ; hors de Yomi il devient gaki.
    #[test]
    fn the_inoshishi_bito_spares_gold_and_cuts_the_rest() {
        let mut srv = Server::new(31, None);
        let (y, _rx) = yomi(&mut srv);
        assert_eq!((mk::max_hp(mk::INOSHISHI_BITO), mk::melee(mk::INOSHISHI_BITO), mk::size(mk::INOSHISHI_BITO)), (16.0, 5.0, (0.3, 1.95)));
        assert_eq!((mk::max_hp(mk::INOSHISHI_MUSHA), mk::melee(mk::INOSHISHI_MUSHA)), (50.0, 7.0));
        assert_eq!(mk::melee(mk::INOSHISHI_BITO) + oni::weapon_bonus(&sword()), 8.0);
        assert_eq!(mk::melee(mk::INOSHISHI_MUSHA) + oni::weapon_bonus(&axe()), 13.0);
        let (mut babies, mut bows, mut swords, mut helmets) = (0, 0, 0, 0);
        for _ in 0..2000 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 4.5), 0.0, 16.0);
            srv.monster_finalize(id);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if m.age < 0.0 {
                babies += 1;
                assert!(m.hand.is_none());
            } else {
                bows += m.hand.is_some_and(|s| s.id == items::DOKYU) as u32;
                swords += m.hand.is_some_and(|s| s.id == sword().id) as u32;
                helmets += m.head.is_some_and(|s| golden(s.id)) as u32;
            }
            srv.mobs.clear();
        }
        assert!((330..470).contains(&babies) && bows + swords == 2000 - babies && (bows as i32 - swords as i32).abs() < 160, "{babies} {bows} {swords}");
        assert!((110..220).contains(&helmets), "{helmets}");
        // Le joueur porte un kabuto d'or : il le laisse en paix.
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(Stack::new(items::armor_id(0, 3), 1));
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 6.5), 0.0, 16.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hand = Some(sword());
        let ally = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(4.5, y, 6.5), 0.0, 16.0);
        tick(&mut srv, 100);
        assert_eq!(srv.clients[&1].hp, 20.0);
        assert!(srv.mobs.iter().all(|m| m.nob.foe.is_none()));
        // Frappe, il se fache et fache celui qui le voit ; il frappe de 8.
        srv.hito_struck(id, 1);
        assert!(srv.mobs.iter().find(|m| m.id == ally).unwrap().nob.foe == Some(Foe::Player(1)));
        srv.mobs.retain(|m| m.id == id);
        let mut hit = None;
        for _ in 0..300 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.clients[&1].hp < 20.0 {
                hit = Some(20.0 - srv.clients[&1].hp);
                break;
            }
        }
        let dmg = hit.expect("il frappe");
        assert!(dmg > 4.0 && dmg <= 8.0, "{dmg}");
        // Sans or, un autre s'en prend a lui de lui-meme.
        srv.mobs.clear();
        let c = srv.clients.get_mut(&1).unwrap();
        (c.armor[0], c.hp) = (None, 20.0);
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 6.5), 0.0, 16.0);
        tick(&mut srv, 60);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().nob.foe, Some(Foe::Player(1)));
        // Hors de Yomi, au bout de 15 s, il devient gaki, son katana au poing.
        srv.mobs.clear();
        srv.clients.clear();
        srv.dim = 0;
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 6.5), 0.0, 16.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hand = Some(sword());
        tick(&mut srv, CONVERT as usize);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().kind, mk::INOSHISHI_BITO);
        tick(&mut srv, 2);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.kind, m.hand.map(|s| s.id)), (mk::GAKI, Some(sword().id)));
    }

    /// D12f : le lingot d'or tendu, il l'admire six secondes puis jette ce qu'il troque ; jete a terre, il va le
    /// prendre ; le petit le garde ; la table de troc suit ses poids.
    #[test]
    fn the_inoshishi_bito_barters_gold() {
        let mut srv = Server::new(31, None);
        let (y, _rx) = yomi(&mut srv);
        srv.clients.get_mut(&1).unwrap().armor[3] = Some(Stack::new(items::armor_id(3, 3), 1));
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 14.5), 0.0, 16.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hand = Some(sword());
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.sel = 0;
            c.inv[0] = Some(Stack::new(items::GOLD_INGOT, 3));
        }
        assert!(srv.hito_interact(1, id));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        assert!(!srv.hito_interact(1, id), "il admire deja");
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hand.map(|s| s.id), Some(items::GOLD_INGOT));
        let before = srv.par_terre().len();
        tick(&mut srv, ADMIRE as usize - 1);
        assert_eq!(srv.par_terre().len(), before);
        tick(&mut srv, 2);
        assert_eq!(srv.par_terre().len(), before + 1, "il jette ce qu'il troque");
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hand.map(|s| s.id), Some(sword().id));
        // Jete a terre a 5 blocs : il va le prendre.
        srv.drops.clear();
        srv.spawn_drop(Vec3::new(8.5, y + 0.1, 9.5), Vec3::ZERO, Stack::new(items::GOLD_INGOT, 1), 0.0);
        let mut took = false;
        for _ in 0..200 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.mobs.iter().find(|m| m.id == id).unwrap().hito.admire > 0 {
                took = true;
                break;
            }
        }
        assert!(took && srv.drops.iter().all(|d| d.stack.id != items::GOLD_INGOT));
        // Le petit garde l'or ; frappe, l'adulte n'en veut plus.
        srv.mobs.clear();
        let kid = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 14.5), 0.0, 16.0);
        srv.mobs.iter_mut().find(|m| m.id == kid).unwrap().age = -mk::BABY_TIME;
        assert!(!srv.hito_interact(1, kid), "on ne tend pas l'or a un petit");
        srv.spawn_drop(Vec3::new(8.5, y + 0.1, 14.5), Vec3::ZERO, Stack::new(items::GOLD_INGOT, 1), 0.0);
        tick(&mut srv, ADMIRE as usize + 5);
        assert_eq!(srv.mobs.iter().find(|m| m.id == kid).unwrap().hito.pouch, 1);
        let adult = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(10.5, y, 14.5), 0.0, 16.0);
        srv.hito_struck(adult, 1);
        assert!(!srv.hito_interact(1, adult));
        // La table : le gravier (40/459), les pepites de fer (10/459, 10 a 36).
        let mut rng = Rng::new(9);
        let n = 45_900;
        let (mut gravel, mut nuggets, mut books) = (0, 0, 0);
        for _ in 0..n {
            let st = barter(&mut rng);
            // G23 : le sekiei (5 a 12), le hidama (1) et la hotaru-ya (6 a 12) ont pris la place des substituts.
            assert!(![items::EMBER_CRYSTAL, items::ARROW].contains(&st.id));
            if st.id == shared::yomi::SEKIEI {
                assert!((5..=12).contains(&st.n));
            } else if st.id == items::HIDAMA {
                assert_eq!(st.n, 1);
            } else if st.id == items::HOTARU_YA {
                assert!((6..=12).contains(&st.n));
            }
            if st.id == GRAVEL as shared::items::Id {
                gravel += 1;
                assert!((8..=16).contains(&st.n));
            } else if st.id == items::IRON_NUGGET {
                nuggets += 1;
                assert!((10..=36).contains(&st.n));
            } else if st.id == items::BOOK {
                books += 1;
                assert!((1..=3).contains(&st.ench.level(shared::ench::SOUL_SPEED)));
            }
        }
        assert!((3600..4400).contains(&gravel) && (850..1150).contains(&nuggets) && (400..600).contains(&books), "{gravel} {nuggets} {books}");
    }

    /// D12f : un coffre ouvert sous ses yeux le fache ; il fuit le gaki ; il chasse le yama-inoshishi, puis les siens ne
    /// chassent plus ; le musha s'en prend a qui porte de l'or.
    #[test]
    fn the_inoshishi_bito_guards_hunts_and_flees() {
        let mut srv = Server::new(31, None);
        let (y, _rx) = yomi(&mut srv);
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(Stack::new(items::armor_id(0, 3), 1));
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 10.5), 0.0, 16.0);
        srv.hito_anger(1, true);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().nob.foe, Some(Foe::Player(1)));
        srv.mobs.clear();
        // Le gaki a 4 blocs : il s'eloigne.
        srv.clients.clear();
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 8.5), 0.0, 16.0);
        srv.spawn_mob(mk::GAKI, Vec3::new(8.5, y, 4.5), 0.0, 20.0);
        tick(&mut srv, 30);
        assert!(srv.mobs.iter().find(|m| m.id == id).unwrap().pos.z > 9.5);
        srv.mobs.clear();
        // La chasse : il s'en prend au yama-inoshishi adulte ; son voisin ne chassera plus.
        // Le voisin est a 15 blocs : il ne voit pas le sanglier, mais apprend la chasse.
        let (a, b) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(4.5, y, 8.5), 0.0, 16.0);
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(4.5, y, -6.5), 0.0, 16.0);
        for m in srv.mobs.iter_mut() {
            m.hand = Some(sword());
        }
        let boar = srv.next_drop;
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(4.5, y, 16.5), 0.0, 40.0);
        tick(&mut srv, 60);
        assert_eq!(srv.mobs.iter().find(|m| m.id == a).unwrap().nob.foe, Some(Foe::Mob(boar)));
        let other = srv.mobs.iter().find(|m| m.id == b).unwrap();
        assert!(other.hito.hunted > 500 && other.nob.foe.is_none(), "{}", other.hito.hunted);
        let mut hurt = false;
        for _ in 0..300 {
            srv.tick += 1;
            srv.tick_mobs();
            hurt |= srv.mobs.iter().find(|m| m.id == boar).is_none_or(|m| m.hp < 40.0);
            if hurt {
                break;
            }
        }
        assert!(hurt, "il frappe le sanglier");
        assert_eq!(srv.mobs.iter().find(|m| m.id == boar).unwrap().nob.foe, Some(Foe::Mob(a)), "le sanglier riposte");
        srv.mobs.clear();
        // Le musha s'en prend a qui porte de l'or.
        let (y, _rx) = yomi(&mut srv);
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(Stack::new(items::armor_id(0, 3), 1));
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_MUSHA, Vec3::new(8.5, y, 8.5), 0.0, 50.0);
        srv.monster_finalize(id);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hand.map(|s| s.id), Some(axe().id));
        tick(&mut srv, 60);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().nob.foe, Some(Foe::Player(1)));
    }

    /// G23 : ce qu'il aime, a terre, il va le prendre et l'admirer, puis le garde : le kabuto d'or qui lui manque, il
    /// le coiffe ; le kin-ringo va dans sa besace, qu'il laisse en mourant.
    #[test]
    fn the_inoshishi_bito_keeps_what_it_loves() {
        let mut srv = Server::new(31, None);
        let (y, _rx) = yomi(&mut srv);
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(Stack::new(items::armor_id(0, 3), 1));
        assert!(loved(items::armor_id(0, 3)) && loved(items::KIN_RINGO) && loved(GOLD_BLOCK as shared::items::Id) && loved(sword().id) && !loved(items::IRON_INGOT));
        let id = srv.next_drop;
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 6.5), 0.0, 16.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hand = Some(sword());
        srv.spawn_drop(Vec3::new(10.5, y + 0.1, 6.5), Vec3::ZERO, Stack::new(items::armor_id(0, 3), 1), 0.0);
        srv.spawn_drop(Vec3::new(6.5, y + 0.1, 6.5), Vec3::ZERO, Stack::new(items::KIN_RINGO, 1), 0.0);
        let mut admired = false;
        for _ in 0..800 {
            tick(&mut srv, 1);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            admired |= m.hito.admire > 0 && m.hand.is_some_and(|st| st.id == items::KIN_RINGO);
            if m.head.is_some() && m.hito.bag.iter().flatten().count() == 1 && m.hito.admire <= 0 {
                break;
            }
        }
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        assert!(admired, "il admire le kin-ringo");
        assert_eq!(m.head.map(|st| st.id), Some(items::armor_id(0, 3)));
        assert_eq!(m.hand.map(|st| st.id), Some(sword().id), "son katana reprend sa main");
        assert_eq!(m.hito.bag.iter().flatten().map(|st| st.id).collect::<Vec<_>>(), vec![items::KIN_RINGO]);
        assert!(srv.drops.is_empty());
        assert_eq!(death_drops(m).iter().map(|st| st.id).collect::<Vec<_>>(), vec![items::KIN_RINGO]);
    }

    /// G23 : sa cible abattue, il va feter sur place (15 s) ; un yama-inoshishi abattu, il danse parfois, et sa danse
    /// se voit.
    #[test]
    fn the_inoshishi_bito_celebrates_and_dances() {
        let mut srv = Server::new(31, None);
        let (y, rx) = yomi(&mut srv);
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(Stack::new(items::armor_id(0, 3), 1));
        let mut danced = 0;
        for round in 0..60 {
            srv.mobs.clear();
            let id = srv.next_drop;
            srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(8.5, y, 6.5), 0.0, 16.0);
            let boar = srv.next_drop;
            srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(8.5, y, 12.5), 0.0, 40.0);
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().nob.foe = Some(Foe::Mob(boar));
            tick(&mut srv, 1);
            srv.mobs.retain(|m| m.id != boar);
            tick(&mut srv, 1);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            assert!(m.nob.foe.is_none() && m.hito.party > 250, "il fete");
            danced += m.hito.dance as u32;
            if m.hito.dance {
                tick(&mut srv, 1);
            }
            if round == 0 {
                tick(&mut srv, 100);
                let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
                assert!(Vec3::new(m.pos.x - 8.5, 0.0, m.pos.z - 12.5).length() < 4.5, "il va au lieu de la chute : {:?}", m.pos);
            }
        }
        assert!((1..20).contains(&danced), "une fois sur dix : {danced}");
        let dance = rx.try_iter().any(|msg| matches!(msg, ServerMsg::MobState { state: 1, .. }));
        assert!(dance, "sa danse se voit");
    }

    /// G23 : le petit monte sur le marcassin qu'il voit, un autre petit sur lui, puis ils redescendent.
    #[test]
    fn the_piglin_babies_ride_the_boarlet() {
        let mut srv = Server::new(31, None);
        let (y, _rx) = yomi(&mut srv);
        let boar = srv.next_drop;
        srv.spawn_mob(mk::YAMA_INOSHISHI, Vec3::new(8.5, y, 9.5), 0.0, 10.0);
        let (a, b) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(5.5, y, 9.5), 0.0, 16.0);
        srv.spawn_mob(mk::INOSHISHI_BITO, Vec3::new(11.5, y, 9.5), 0.0, 16.0);
        for m in srv.mobs.iter_mut() {
            m.age = -mk::BABY_TIME;
        }
        let mut stacked = false;
        for _ in 0..1200 {
            tick(&mut srv, 1);
            srv.tick_seats();
            let seat = |id: u32| srv.mobs.iter().find(|m| m.id == id).and_then(|m| m.seat);
            if seat(a).is_some() && seat(b).is_some() {
                stacked = true;
                let (low, high) = if seat(a) == Some(boar) { (a, b) } else { (b, a) };
                assert_eq!(seat(low), Some(boar));
                assert_eq!(seat(high), Some(low), "le second perche sur le premier");
                assert!(srv.mobs.iter().find(|m| m.id == boar).unwrap().jockey);
                break;
            }
        }
        assert!(stacked, "ils montent");
        for _ in 0..700 {
            tick(&mut srv, 1);
            srv.tick_seats();
        }
        assert!(srv.mobs.iter().all(|m| m.seat.is_none()), "ils redescendent");
        assert!(!srv.mobs.iter().find(|m| m.id == boar).unwrap().jockey);
    }
}
