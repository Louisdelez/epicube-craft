//! L'equipement des monstres et l'oni (Mob.finalizeSpawn, Mob.populateDefaultEquipmentSlots,
//! Mob.populateDefaultEquipmentEnchantments, Mob.pickUpItem, Mob.canReplaceCurrentItem, Zombie.finalizeSpawn de
//! Minecraft 26.3) :
//! - le multiplicateur de la difficulte locale : 0 sous 2, 1 au-dessus de 4, lineaire entre les deux ;
//! - l'oni et le samourai squelette, nes d'eux-memes ou invoques, ont 0,15 x ce multiplicateur de chances de porter
//!   une armure, toute d'une matiere (cuir 23,60 %, akagane 32,23 %, or 33,29 %, mailles 9,73 %, fer 1,10 %, diamant
//!   0,04 %) : le casque toujours, puis chaque piece suivante (cuirasse, cuissards, jambieres) a 75 % (90 % en
//!   difficile) ; chaque piece est enchantee a 0,5 x le multiplicateur (comme a l'autel, au niveau 5 a 22) ;
//! - l'oni tient une arme une fois sur cent (cinq en difficile) : une fois sur six un katana de fer, une fois sur
//!   six un hoko de fer, sinon une pelle de fer ; enchantee a 0,25 x le multiplicateur ;
//! - ils ramassent ce qui traine a 0,55 x le multiplicateur de chances : ce qu'ils touchent, s'ils le preferent a ce
//!   qu'ils ont (l'arme qui frappe plus fort, l'armure qui protege plus ; a egalite, la moins usee) ; ce qu'ils
//!   lachent pour le prendre ne tombe qu'une fois sur douze environ ; ce qu'ils ont ramasse tombe toujours a leur
//!   mort, et ils ne s'en vont plus ;
//! - un oni sur vingt nait petit : une fois et demie plus vif, il ne grandit jamais, et rapporte 12 points
//!   d'experience ; chaque piece d'equipement de naissance en rapporte 1 a 3 de plus ;
//! - la horde (Zombie.handleAttributes, Zombie.hurtServer, HurtByTargetGoal) : frappe, l'oni s'en prend a qui l'a
//!   frappe et appelle les oni alentour ; en difficile, il appelle des renforts (0 a 10 % de chances, 50 a 75 % de
//!   plus pour un chef, 5 % de moins a chaque renfort) ; un oni sur vingt fois le multiplicateur est un chef (2 a 5
//!   fois les PV) ; sa portee de traque double parfois ; en feu et les mains vides, il enflamme qui il frappe ;
//!   abattu par un joueur, il laisse parfois un lingot de fer, un daikon ou du soja ;
//! - les portes et les oeufs (BreakDoorGoal, ZombieAttackTurtleEggGoal) : l'oni qui en a le droit (un sur dix fois le
//!   multiplicateur, et les chefs) passe par les portes en bois et, en difficile, les enfonce en 240 ticks ; sans
//!   cible, l'oni va trepigner sur les oeufs d'umigame a 24 blocs et les ecrase ;
//! - le jockey : un petit oni sur vingt monte une poule voisine, sinon un sur vingt nait sur la sienne ; la poule ne
//!   pond plus, s'en va comme un monstre et rapporte 10 points d'experience.
use super::*;

/// La chance qu'une piece d'equipement de naissance tombe a la mort (Mob.DEFAULT_EQUIPMENT_DROP_CHANCE).
pub(crate) const NATURAL_DROP: f64 = 0.085;

/// L'equipement ramasse et la permission de ramasser.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Loot {
    pub(crate) can_pick: bool,
    /// Les emplacements dont le contenu a ete ramasse (il tombe toujours) : 1 la main, 2 la tete, 4, 8 et 16 le
    /// torse, les jambes et les pieds.
    pub(crate) picked: u8,
}

/// Ce que l'oni tient de sa naissance pour la horde (Zombie.handleAttributes, Mob.finalizeSpawn) : sa chance
/// d'appeler des renforts, la portee de sa traque, les PV d'un chef, sa resistance au recul, et s'il enfonce les
/// portes.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Horde {
    /// La chance d'appeler des renforts quand on le frappe (difficile seulement) ; chaque renfort l'abaisse de 0,05.
    pub(crate) reinforce: f64,
    /// La portee de traque : un ecart tire de part et d'autre de zero (toutes les creatures), puis un multiplicateur
    /// en plus pour l'oni (0 : aucun).
    pub(crate) range: f64,
    pub(crate) range_x: f64,
    /// Les PV maximum d'un chef (0 : ce n'est pas un chef).
    pub(crate) hp: f64,
    /// La part du recul qu'il ignore (0 a 5 %).
    pub(crate) steady: f64,
    /// Il enfonce les portes en bois (en difficile).
    pub(crate) doors: bool,
    /// La porte qu'il enfonce (sa moitie basse), et depuis combien de ticks (BreakDoorGoal : 240).
    pub(crate) door: Option<([i32; 3], i32)>,
    /// Les oeufs d'umigame vises (ZombieAttackTurtleEggGoal), les ticks depuis qu'il y est, ceux passes a y aller, et
    /// l'attente avant de chercher encore.
    pub(crate) egg: Option<[i32; 3]>,
    pub(crate) egg_t: i32,
    pub(crate) egg_try: i32,
    pub(crate) egg_cd: i32,
    /// Les ticks passes les yeux sous l'eau (-1 hors de l'eau), et ceux qui restent avant de changer, s'il change
    /// (Zombie.inWaterTime, conversionTime).
    pub(crate) wet: i32,
    pub(crate) convert: Option<i32>,
}
crate::coutures::suit!(Horde: door, egg);

/// Le temps qu'il faut a l'oni pour enfoncer une porte (Zombie.getDoorBreakTime... BreakDoorGoal.DEFAULT_DOOR_BREAK_TIME).
pub(crate) const DOOR_BREAK: i32 = 240;

/// Des oeufs d'umigame que l'oni peut venir pietiner : rien au-dessus sur deux blocs (RemoveBlockGoal.isValidTarget).
fn egg_spot(world: &World, p: [i32; 3]) -> bool {
    world.get(p).is_some_and(|(b, _)| b == UMIGAME_TAMAGO) && (1..=2).all(|dy| world.get([p[0], p[1] + dy, p[2]]).is_some_and(|(b, _)| b == AIR))
}

/// L'ecart de portee de toute creature qui nait (Mob.finalizeSpawn : `triangle(0, 0,11485)`).
pub(crate) const RANGE_SPREAD: f64 = 0.11485;

impl Mob {
    /// Sa portee de traque, en blocs (Attributes.FOLLOW_RANGE avec les bonus de naissance).
    pub(crate) fn follow_range(&self) -> f64 {
        let own = self.attrs.value(shared::zokusei::FOLLOW_RANGE, mk::follow_range(self.kind));
        own * (1.0 + self.horde.range) * (1.0 + self.horde.range_x)
    }
}

/// Le multiplicateur special de la difficulte locale (DifficultyInstance.getSpecialMultiplier).
pub(crate) fn special(local: f64) -> f64 {
    if local < 2.0 {
        0.0
    } else if local > 4.0 {
        1.0
    } else {
        (local - 2.0) / 2.0
    }
}

/// La matiere de l'armure de naissance, d'apres un tirage de 0 a 1.
pub(crate) fn spawn_tier(roll: f64) -> u8 {
    const TIERS: [(u8, f64); 6] = [(0, 0.2360), (6, 0.3223), (3, 0.3329), (items::KUSARI_TIER, 0.0973), (2, 0.0110), (4, 0.0004)];
    let mut acc = 0.0;
    for (tier, p) in TIERS {
        acc += p;
        if roll < acc {
            return tier;
        }
    }
    4
}

/// Ce qu'une creature peut tenir ou porter : l'emplacement (0 la main, 1 la tete, 2 a 4 le torse, les jambes, les
/// pieds) ou irait l'objet.
pub(crate) fn slot_for(id: shared::items::Id) -> usize {
    match items::armor(id) {
        Some((slot, _)) => 1 + slot as usize,
        None => 0,
    }
}

/// Ce qu'un coup de l'arme ajoute (degats de l'objet moins ceux du poing).
fn hit_of(id: shared::items::Id) -> f64 {
    let w = items::weapon(Some(id));
    let base = items::weapon(None).dmg;
    (w.dmg - base).max(0.0)
}

/// Ce que l'arme d'une creature ajoute a son coup : ses degats au-dela du poing, et son tranchant.
pub(crate) fn weapon_bonus(st: &Stack) -> f64 {
    let w = slot_for(st.id) == 0 && (items::tool(st.id).is_some() || items::hoko(st.id).is_some() || is_sword(st.id));
    if w {
        hit_of(st.id) + crate::sharp(st.ench)
    } else {
        0.0
    }
}

fn is_sword(id: shared::items::Id) -> bool {
    matches!(items::tool(id), Some((items::SWORD, _))) || matches!(id, items::TANTO | items::NAGINATA)
}

/// Mob.canReplaceCurrentItem : le nouvel objet vaut-il mieux que l'ancien ?
pub(crate) fn better(new: &Stack, cur: Option<&Stack>) -> bool {
    let Some(cur) = cur else { return true };
    let equal = |a: &Stack, b: &Stack| {
        // A egalite, le moins use (ou le plus pare) l'emporte.
        let wear = |s: &Stack| if items::max_dur(s.id) > 0 { s.dur as i32 } else { 0 };
        wear(a) > wear(b) || (!a.ench.is_empty() && b.ench.is_empty())
    };
    if items::armor(new.id).is_some() {
        if cur.ench.level(shared::ench::BINDING_CURSE) > 0 {
            return false;
        }
        let (pa, pb) = (items::armor_points(new.id), items::armor_points(cur.id));
        let (ta, tb) = (items::armor_toughness(new.id), items::armor_toughness(cur.id));
        return if pa != pb { pa > pb } else if ta != tb { ta > tb } else { equal(new, cur) };
    }
    if is_sword(new.id) {
        if !is_sword(cur.id) {
            return true;
        }
        let (a, b) = (hit_of(new.id), hit_of(cur.id));
        return if a != b { a > b } else { equal(new, cur) };
    }
    if items::tool(new.id).is_some() || items::hoko(new.id).is_some() {
        if is_sword(cur.id) || (items::tool(cur.id).is_none() && items::hoko(cur.id).is_none()) {
            return false;
        }
        let (a, b) = (hit_of(new.id), hit_of(cur.id));
        return if a != b { a > b } else { equal(new, cur) };
    }
    false
}

impl Mob {
    /// Ce qu'elle tient ou porte a cet emplacement (0 la main, 1 la tete, 2 a 4 le reste).
    pub(crate) fn gear(&self, slot: usize) -> Option<Stack> {
        match slot {
            0 => self.hand,
            1 => self.head,
            k => self.wear[(k - 2).min(2)],
        }
    }

    pub(crate) fn set_gear(&mut self, slot: usize, st: Option<Stack>) {
        match slot {
            0 => self.hand = st,
            1 => self.head = st,
            k => self.wear[(k - 2).min(2)] = st,
        }
    }
}

impl Server {
    /// Le multiplicateur special de la difficulte locale.
    pub(crate) fn special_multiplier(&self, p: Vec3) -> f64 {
        special(self.local_difficulty_at(p))
    }

    /// G24 : la ou se tient la creature `id`.
    pub(crate) fn mob_at(&self, id: u32) -> Vec3 {
        self.mobs.iter().find(|m| m.id == id).map_or(Vec3::ZERO, |m| m.pos)
    }

    fn seed64(&mut self) -> u64 {
        (self.rng.next() as u64) << 32 | self.rng.next() as u64
    }

    /// Un objet enchante comme a l'autel, au niveau 5 a 22 selon le multiplicateur (enchantSpawnedWeapon).
    pub(crate) fn spawn_enchant(&mut self, st: &mut Stack, special: f64) {
        let levels = 5 + (special * self.rng.range(0, 18) as f64) as u32;
        let seed = self.seed64();
        st.ench = shared::ench::with_levels(st.id, levels, seed);
    }

    /// Mob.finalizeSpawn pour l'oni et le samourai squelette : armure, arme, ramassage, et le petit oni.
    pub(crate) fn monster_finalize(&mut self, id: u32) {
        let Some(kind) = self.mobs.iter().find(|m| m.id == id && !m.de_pays()).map(|m| m.kind) else { return };
        // Le tsukimono : son metier (voir `tsukimono`), puis tout ce qu'a l'oni.
        if kind == mk::TSUKIMONO {
            self.tsuki_finalize(id);
        }
        // G9 : l'araignee nee en difficile sous un effet (voir `kumo`).
        if mk::spider_kind(kind) {
            self.spider_effect(id);
        }
        // La tsuchigumo : son jockey (voir `kumo`).
        if kind == mk::SPIDER {
            return self.spider_finalize(id);
        }
        // Le yama-inoshishi : un sur cinq nait petit (voir `inoshishi`).
        if kind == mk::YAMA_INOSHISHI {
            return self.boar_finalize(id);
        }
        // Le peuple sanglier : ses armes d'or, son armure d'or, un petit sur cinq (voir `inoshishibito`).
        if mk::piglin_kind(kind) {
            return self.hito_finalize(id);
        }
        // Le yōgan-gani : son jockey, ou son petit (voir `yogangani`).
        if kind == mk::YOGAN_GANI {
            return self.gani_finalize(id, true);
        }
        // Le nuppeppo : sa taille (voir `nuppe`).
        if mk::nuppe_kind(kind) {
            return self.nuppe_finalize(id);
        }
        // Le gaki est un oni (ZombifiedPiglin, un Zombie), a son tachi pres.
        let gaki = kind == mk::GAKI;
        // Le gashadokuro : son katana de pierre, jamais d'armure (WitherSkeleton.populateDefaultEquipmentSlots).
        let gasha = kind == mk::GASHADOKURO;
        if !mk::oni_kind(kind) && !mk::bone_kind(kind) && !gaki && !gasha {
            return;
        }
        let special = self.special_multiplier(self.mob_at(id));
        let hard = self.rules.difficulty == shared::rules::HARD;
        let mut gear: [Option<Stack>; 5] = [None; 5];
        // L'armure : le casque d'abord, puis chaque piece suivante, toutes d'une matiere.
        // Le funayurei n'en porte jamais (Drowned.populateDefaultEquipmentSlots).
        if kind != mk::FUNAYUREI && !gaki && !gasha && self.rng.d() < 0.15 * special {
            let tier = spawn_tier(self.rng.d());
            let stop = if hard { 0.1 } else { 0.25 };
            for slot in 0..4u8 {
                if slot > 0 && self.rng.d() < stop {
                    break;
                }
                gear[1 + slot as usize] = Some(Stack::new(items::armor_id(slot, tier), 1));
            }
        }
        // L'arme de l'oni (Zombie.populateDefaultEquipmentSlots).
        if gaki {
            gear[0] = Some(super::gaki::sword());
        } else if gasha {
            gear[0] = Some(super::gashadokuro::sword());
        } else if kind == mk::FUNAYUREI {
            gear[0] = self.funa_weapon();
        } else if mk::oni_kind(kind) && self.rng.d() < if hard { 0.05 } else { 0.01 } {
            gear[0] = Some(Stack::new(
                match self.rng.range(0, 6) {
                    0 => items::tool_id(items::SWORD, 2),
                    1 => items::hoko_id(2),
                    _ => items::tool_id(items::SHOVEL, 2),
                },
                1,
            ));
        }
        // Les enchantements de naissance : l'arme a 0,25 x le multiplicateur, chaque piece d'armure a 0,5 x.
        for (slot, st) in gear.iter_mut().enumerate() {
            let Some(st) = st.as_mut() else { continue };
            st.dur = items::max_dur(st.id);
            let p = if slot == 0 { 0.25 } else { 0.5 };
            if self.rng.d() < p * special {
                let mut s = *st;
                self.spawn_enchant(&mut s, special);
                *st = s;
            }
        }
        let can_pick = self.rng.d() < 0.55 * special;
        let baby = (mk::oni_kind(kind) || gaki) && self.rng.d() < 0.05;
        // Le jockey : un petit oni sur vingt monte une poule a 5 blocs (3 en hauteur), sinon un sur vingt nait sur une
        // poule a lui (Zombie.finalizeSpawn).
        let jockey = if !baby {
            0
        } else if self.rng.d() < 0.05 {
            1
        } else if self.rng.d() < 0.05 {
            2
        } else {
            0
        };
        // La horde (Zombie.handleAttributes) : renforts, recul, portee, et un chef de temps en temps.
        let mut horde = Horde { range: self.rng.d() * RANGE_SPREAD - self.rng.d() * RANGE_SPREAD, ..Horde::default() };
        if mk::oni_kind(kind) || gaki {
            horde.doors = self.rng.d() < 0.1 * special;
            self.roll_horde(&mut horde, kind, special);
        }
        // Le gaki n'appelle jamais de renforts (ZombifiedPiglin.randomizeReinforcementsChance).
        if gaki {
            horde.reinforce = 0.0;
        }
        // La coquille d'omugai du funayurei, une fois sur trente-trois (Drowned.finalizeSpawn).
        let shell = kind == mk::FUNAYUREI && self.rng.d() < 0.03;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
        m.horde = horde;
        m.funa.shell |= shell;
        if horde.hp > 0.0 {
            m.hp = horde.hp;
        }
        for (slot, st) in gear.into_iter().enumerate() {
            if st.is_some() && m.gear(slot).is_none() {
                m.set_gear(slot, st);
            }
        }
        m.loot.can_pick = can_pick;
        if baby {
            m.age = -mk::BABY_TIME;
            let msg = Self::mob_msg(m);
            self.broadcast(msg, None);
        }
        if jockey > 0 {
            self.chicken_jockey(id, jockey == 2);
        }
    }

    /// Zombie.handleAttributes : la chance de renforts, la resistance au recul, la portee, et le chef (ses PV multiplies
    /// par 2 a 5, plus de renforts, et les portes). Tire a la naissance, et de nouveau quand un oni change de sorte.
    fn roll_horde(&mut self, horde: &mut Horde, kind: shared::mobs::Espece, special: f64) {
        roll_horde(&mut self.rng, horde, kind, special);
    }

    /// Le petit oni monte une poule : la premiere qui n'est pas montee dans sa boite elargie de 5 blocs (3 en hauteur),
    /// ou une poule nee pour lui (`own`).
    pub(crate) fn chicken_jockey(&mut self, id: u32, own: bool) {
        let Some(at) = self.mobs.iter().find(|m| m.id == id).map(|m| m.pos) else { return };
        let (hw, h) = mk::size(mk::ZOMBIE);
        let (chw, ch) = mk::size(mk::CHICKEN);
        let hen = if own {
            let hen = self.next_drop;
            self.spawn_mob(mk::CHICKEN, at, 0.0, mk::max_hp(mk::CHICKEN));
            self.mobs.iter().any(|c| c.id == hen).then_some(hen)
        } else {
            self.mobs
                .iter()
                .filter(|c| c.kind == mk::CHICKEN && c.hp > 0.0 && c.ride.seats.is_empty() && c.seat.is_none())
                .filter(|c| (c.pos.x - at.x).abs() <= hw + chw + 5.0 && (c.pos.z - at.z).abs() <= hw + chw + 5.0 && c.pos.y <= at.y + h * 0.5 + 3.0 && c.pos.y + ch >= at.y - 3.0)
                .map(|c| c.id)
                .next()
        };
        let Some(hen) = hen else { return };
        if let Some(c) = self.mobs.iter_mut().find(|c| c.id == hen) {
            c.jockey = true;
            c.ride.seats.push(crate::bateau::Seat::Mob(id));
        }
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.seat = Some(hen);
        }
    }

    /// Un joueur frappe un monstre (HurtByTargetGoal) : l'oni, le samourai squelette, la tsuchigumo et le bombyx s'en
    /// prennent a lui ; l'oni appelle les oni alentour (setAlertOthers : sa portee de traque, dix blocs en hauteur) et,
    /// en difficile, des renforts (Zombie.hurtServer).
    pub(crate) fn monster_struck(&mut self, mob_id: u32, player: u32) {
        let fair = self.clients.get(&player).is_some_and(|c| !c.dead && !shared::rules::invulnerable(c.mode));
        // Le gaki frappe appelle sa bande (voir `gaki`).
        if self.mobs.iter().any(|m| m.id == mob_id && m.kind == mk::GAKI) {
            return self.gaki_struck(mob_id, player);
        }
        // Les sangliers de Yomi chargent, ou s'enfuient petits (voir `inoshishi`).
        if self.mobs.iter().any(|m| m.id == mob_id && super::inoshishi::boar(m.kind)) {
            return self.boar_struck(mob_id, player);
        }
        // Le peuple sanglier se fache, et fache les siens (voir `inoshishibito`).
        if self.mobs.iter().any(|m| m.id == mob_id && mk::piglin_kind(m.kind)) {
            return self.hito_struck(mob_id, player);
        }
        // Le nobushi frappe appelle les siens (voir `nobushi`).
        if fair && self.mobs.iter().any(|m| m.id == mob_id && mk::raider_friend(m.kind)) {
            self.nobushi_struck(mob_id, compagnons::Foe::Player(player));
            return;
        }
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.hp > 0.0) else { return };
        if !(mk::oni_kind(m.kind) || mk::bone_kind(m.kind) || matches!(m.kind, mk::SPIDER | mk::JOROGUMO | mk::BOMBYX | mk::ISHI_MUSHI)) {
            return;
        }
        // L'ishi-mushi frappe reveillera ses freres (voir `mushi`).
        m.mushi_hurt();
        // La cible qu'il avait deja, sinon qui l'a frappe.
        let target = match m.target {
            Some(t) => Some(t),
            None if fair => {
                (m.target, m.unseen, m.path_cd) = (Some(player), 0, 0);
                Some(player)
            }
            None => None,
        };
        if !(mk::oni_kind(m.kind) || m.kind == mk::ISHI_MUSHI) {
            return;
        }
        // L'oni appelle tous les oni (le suna-oni en est un) ; le suna-oni, les suna-oni seulement ; l'ishi-mushi, les
        // ishi-mushi.
        let (kind, at, range, chance) = (m.kind, m.pos, m.follow_range(), m.attrs.value(shared::zokusei::SPAWN_REINFORCEMENTS, m.horde.reinforce));
        let answers = |k: shared::mobs::Espece| if kind == mk::ZOMBIE { mk::oni_kind(k) } else { k == kind };
        if fair {
            for o in self.mobs.iter_mut().filter(|o| o.id != mob_id && answers(o.kind) && o.hp > 0.0 && o.target.is_none()) {
                if (o.pos.x - at.x).abs() <= range && (o.pos.z - at.z).abs() <= range && (o.pos.y - at.y).abs() <= 10.0 {
                    (o.target, o.unseen, o.path_cd) = (Some(player), 0, 0);
                }
            }
        }
        let Some(target) = target else { return };
        if !mk::oni_kind(kind) {
            return;
        }
        if self.rules.difficulty == shared::rules::HARD && self.rng.d() < chance && self.game.on(shared::gamerules::SPAWN_MOBS) {
            self.reinforce(mob_id, kind, at, target);
        }
    }

    /// Un renfort : cinquante essais a 7 a 40 blocs sur chaque axe (ou sur place), dans le noir, sur un sol plein, a
    /// plus de 7 blocs de tout joueur, sans eau ni lave ; il nait equipe comme un autre et prend la meme cible. Le
    /// renfort est de la sorte de l'appelant ; un suna-oni ne vient qu'a ciel ouvert.
    fn reinforce(&mut self, caller: u32, kind: shared::mobs::Espece, at: Vec3, target: u32) {
        let base = cell(at);
        let dim = self.dim;
        let players: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == dim).map(|c| Vec3::from(c.pos)).collect();
        for _ in 0..50 {
            let mut p = base;
            for a in p.iter_mut() {
                *a += self.rng.range(7, 41) * self.rng.range(-1, 2);
            }
            let pos = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
            // Le funayurei vient de l'eau profonde (Drowned.checkDrownedSpawnRules).
            if kind == mk::FUNAYUREI {
                if !self.funa_spawn_rule(p) || players.iter().any(|q| q.distance(pos) < 7.0) {
                    continue;
                }
                let id = self.next_drop;
                self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
                self.monster_finalize(id);
                if let Some(z) = self.mobs.iter_mut().find(|z| z.id == id) {
                    (z.target, z.unseen, z.path_cd) = (Some(target), 0, 0);
                    z.horde.reinforce -= 0.05;
                }
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == caller) {
                    m.horde.reinforce -= 0.05;
                }
                return;
            }
            let Some((fb, fm)) = self.world.get([p[0], p[1] - 1, p[2]]) else { continue };
            let ground = blocks::solid(fb, fm) && shape(fb) == Shape::Cube && fb != BEDROCK && !blocks::foliage(fb) && !shared::dyes::is_glass(fb);
            let sky = kind != mk::SUNA_ONI || self.top_solid(p[0], p[2]).is_none_or(|top| top < p[1]);
            if !ground || !sky || !self.fits(kind, pos) || !self.dark_enough(p) {
                continue;
            }
            let wet = (0..2).any(|dy| self.world.get([p[0], p[1] + dy, p[2]]).is_some_and(|(b, _)| matches!(b, WATER | LAVA)));
            if wet || players.iter().any(|q| q.distance(pos) < 7.0) {
                continue;
            }
            let id = self.next_drop;
            self.spawn_mob(kind, pos, 0.0, mk::max_hp(kind));
            self.monster_finalize(id);
            if let Some(z) = self.mobs.iter_mut().find(|z| z.id == id) {
                (z.target, z.unseen, z.path_cd) = (Some(target), 0, 0);
                z.horde.reinforce -= 0.05;
            }
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == caller) {
                m.horde.reinforce -= 0.05;
            }
            return;
        }
    }

    /// Le coup d'un oni aux mains vides qui porte (pas sur un bouclier) (Zombie.doHurtTarget, Husk.doHurtTarget) : en
    /// feu, il enflamme a 0,3 x la difficulte locale de chances, pour deux secondes par cran entier de celle-ci ; le
    /// suna-oni donne la faim, sept secondes par cran entier.
    pub(crate) fn oni_touch(&mut self, mob_id: u32, player: u32) {
        let Some((kind, burning)) = self.mobs.iter().find(|m| m.id == mob_id && mk::oni_kind(m.kind) && m.hand.is_none()).map(|m| (m.kind, m.fire > 0)) else { return };
        if self.clients.get(&player).is_none_or(|c| c.blocking || c.dead) {
            return;
        }
        let local = self.local_difficulty_at(self.mob_at(mob_id));
        if burning && self.rng.d() < 0.3 * local {
            if let Some(c) = self.clients.get_mut(&player) {
                c.set_fire(40 * local.floor() as i32);
            }
        }
        let ticks = 140 * local.floor() as i32;
        if kind == mk::SUNA_ONI && ticks > 0 {
            self.give_effect(player, shared::effects::Effect::new(shared::effects::HUNGER, 0, ticks));
        }
    }

    /// EPICUBE_DEMO=oni : un pre au crepuscule ; des oni et des samourais en armures de chaque matiere, un petit oni.
    pub(crate) fn demo_oni(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        let looks: [(shared::mobs::Espece, u8, f64, f64, shared::items::Id); 7] = [
            (mk::ZOMBIE, 0, -4.5, 6.0, 0),
            (mk::ZOMBIE, 6, -1.5, 7.0, items::tool_id(items::SWORD, 2)),
            (mk::ZOMBIE, items::KUSARI_TIER, 1.5, 7.0, items::tool_id(items::SHOVEL, 2)),
            (mk::SKELETON, 3, 4.5, 6.0, 0),
            (mk::SKELETON, 2, -3.0, 9.5, 0),
            (mk::ZOMBIE, 4, 3.0, 9.5, 0),
            (mk::ZOMBIE, 9, 0.0, 4.5, 0),
        ];
        for (kind, tier, x, z, weapon) in looks {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if tier == 9 { -mk::BABY_TIME } else { 0.0 }, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = std::f64::consts::PI;
                m.pet.kept = true;
                if tier < 9 {
                    for slot in 0..4u8 {
                        m.set_gear(1 + slot as usize, Some(Stack::new(items::armor_id(slot, tier), 1)));
                    }
                }
                if weapon != 0 {
                    m.hand = Some(Stack::new(weapon, 1));
                }
            }
            // Le petit oni monte sa poule.
            if tier == 9 {
                self.chicken_jockey(id, true);
                for c in self.mobs.iter_mut().filter(|c| c.jockey) {
                    c.yaw = std::f64::consts::PI;
                }
            }
        }
        // Deux suna-oni, l'un nu, l'autre en armure d'or.
        for (x, z, tier) in [(-6.5, 8.5, None), (6.5, 8.5, Some(3u8))] {
            let id = self.next_drop;
            self.spawn_mob(mk::SUNA_ONI, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
                if let Some(t) = tier {
                    for slot in 0..4u8 {
                        m.set_gear(1 + slot as usize, Some(Stack::new(items::armor_id(slot, t), 1)));
                    }
                }
            }
        }
        // Un yamauba.
        let witch = self.next_drop;
        self.spawn_mob(mk::YAMAUBA, Vec3::new(o[0] as f64 + 0.5, o[1] as f64, o[2] as f64 + 2.5), 0.0, 26.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == witch) {
            (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
        }
        // Deux ishi-mushi, devant.
        for x in [-1.5, 2.0] {
            let id = self.next_drop;
            self.spawn_mob(mk::ISHI_MUSHI, Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + 1.6), 0.0, 8.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept) = (std::f64::consts::PI * if x < 0.0 { 0.8 } else { 1.2 }, true);
            }
        }
        // Deux tsukimono : l'un errant, l'autre qu'on exorcise (il tremble).
        for (x, job, cure) in [(-2.5, 1u8, 0), (3.0, 3, 6000)] {
            let id = self.next_drop;
            self.spawn_mob(mk::TSUKIMONO, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + 5.0), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept, m.pet.variant, m.tsuki.cure) = (std::f64::consts::PI, true, job, cure);
            }
        }
        // Deux lanternes hantees, devant : l'une chargee par la foudre.
        for (x, powered) in [(3.5, false), (-3.5, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::BOMBYX, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + 2.0), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept, m.chochin.powered) = (std::f64::consts::PI, true, powered);
            }
        }
        // Un yurei qui emporte une motte d'herbe.
        let id = self.next_drop;
        self.spawn_mob(mk::SHADE, Vec3::new(o[0] as f64 - 4.5, o[1] as f64, o[2] as f64 + 5.0), 0.0, 40.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            (m.yaw, m.pet.kept, m.hand) = (std::f64::consts::PI, true, Some(Stack::new(GRASS as shared::items::Id, 1)));
        }
        // Un kamaitachi sur son tourbillon, au milieu.
        let id = self.next_drop;
        self.spawn_mob(mk::KAMAITACHI, Vec3::new(o[0] as f64 + 1.5, o[1] as f64, o[2] as f64 + 3.0), 0.0, 30.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
        }
        // Un makura-gaeshi, haut dans le ciel.
        self.spawn_mob(mk::MAKURA, Vec3::new(o[0] as f64 + 0.5, o[1] as f64 + 9.0, o[2] as f64 + 9.0), 0.0, 20.0);
        // Trois nuppeppo : petit, moyen, grand.
        for (x, size) in [(-4.0, 1u8), (-6.5, 2), (5.0, 4)] {
            let id = self.next_drop;
            self.spawn_mob(mk::NUPPEPPO, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + 3.0), 0.0, 1.0);
            self.set_nuppe_size(id, size);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
            }
        }
        // Un jockey de tsuchigumo et une jorogumo.
        let spider = self.next_drop;
        self.spawn_mob(mk::SPIDER, Vec3::new(o[0] as f64 - 6.5, o[1] as f64, o[2] as f64 + 11.5), 0.0, 16.0);
        self.spider_jockey(spider, Vec3::new(o[0] as f64 - 6.5, o[1] as f64, o[2] as f64 + 11.5));
        let cave = self.next_drop;
        self.spawn_mob(mk::JOROGUMO, Vec3::new(o[0] as f64 + 6.5, o[1] as f64, o[2] as f64 + 11.5), 0.0, 12.0);
        for m in self.mobs.iter_mut().filter(|m| m.id >= spider && m.id <= cave) {
            (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
        }
        // Les trois samourais : des neiges, des marais, des dunes.
        for (x, kind) in [(-3.0, mk::YUKI_BUSHI), (0.0, mk::DORO_BUSHI), (3.0, mk::KARE_BUSHI)] {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + 11.5), 0.0, mk::max_hp(kind));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
            }
        }
        // Deux funayurei : l'un a sa louche, l'autre a son yari.
        for (x, weapon) in [(-7.5, 0), (7.5, items::YARI)] {
            let id = self.next_drop;
            self.spawn_mob(mk::FUNAYUREI, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + 4.0), 0.0, 20.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.yaw, m.pet.kept) = (std::f64::consts::PI, true);
                m.hand = (weapon != 0).then(|| Stack::new(weapon, 1));
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    fn roll_horde(&mut self, horde: &mut Horde, kind: shared::mobs::Espece, special: f64) {
        roll_horde(&mut self.rng, horde, kind, special);
    }

    /// Zombie.tick : le suna-oni ou l'oni dont les yeux sont sous l'eau depuis 600 ticks se met a changer, et 300
    /// ticks plus tard devient un oni (Husk.doUnderWaterConversion) ou un funayurei (Zombie.doUnderWaterConversion), en
    /// pleine sante, avec ce qu'il portait ; plus rien ne l'arrete une fois commence. Ses qualites de horde sont tirees
    /// de nouveau.
    pub(super) fn oni_drown_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        // L'oni devient funayurei (Zombie.doUnderWaterConversion) ; le funayurei ne change plus.
        let (into, sound) = match m.kind {
            mk::SUNA_ONI => (mk::ZOMBIE, 3),
            mk::ZOMBIE => (mk::FUNAYUREI, 4),
            _ => return,
        };
        if m.hp <= 0.0 {
            return;
        }
        if let Some(t) = m.horde.convert {
            m.horde.convert = Some(t - 1);
            if t - 1 < 0 {
                m.kind = into;
                let special = self.special_multiplier(m.pos);
                let mut horde = Horde { doors: m.horde.doors, range: m.horde.range, ..Horde::default() };
                self.roll_horde(&mut horde, into, special);
                m.horde = horde;
                m.hp = m.max_hp();
                (m.target, m.fire) = (None, 0);
                acts.push(Act::Send(Server::mob_msg(m)));
                // Les joueurs le voient de nouveau, avec ce qu'il porte.
                m.shown_gear = (0, 0, [0; 3]);
                self.sound(cell(m.pos), shared::proto::sound::ONI, sound);
            }
            return;
        }
        let (_, h) = m.dims();
        let eye = cell(m.pos + Vec3::Y * h * 0.85);
        if self.srv.world.get(eye).is_some_and(|(b, _)| b == WATER) {
            m.horde.wet += 1;
            if m.horde.wet >= 600 {
                m.horde.convert = Some(300);
            }
        } else {
            m.horde.wet = -1;
        }
    }

    /// BreakDoorGoal : l'oni qui en a le droit, en difficile, enfonce la porte en bois fermee qui barre les deux
    /// prochaines etapes de son chemin (a 1,5 bloc) : 240 ticks, un coup une fois sur vingt ; il renonce a 2 blocs du
    /// centre de la porte, ou si elle s'ouvre. Elle tombe sans rien laisser. Le sanzoku d'un raid en fait autant, des
    /// la difficulte normale (VindicatorBreakDoorGoal).
    pub(super) fn oni_door_step(&mut self, m: &mut Mob) {
        if !m.horde.doors || m.hp <= 0.0 || m.seat.is_some() {
            return;
        }
        let level = if m.kind == mk::SANZOKU && m.raid.is_some() { shared::rules::NORMAL } else { shared::rules::HARD };
        let allowed = self.srv.rules.difficulty >= level && (mk::oni_kind(m.kind) || m.kind == mk::GAKI || m.raid.is_some()) && self.srv.game.on(shared::gamerules::MOB_GRIEFING);
        let closed = |w: &World, p: [i32; 3]| w.get(p).is_some_and(|(b, bm)| b == DOOR && blocks::closed_door(b, bm));
        let center = |p: [i32; 3]| Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
        if let Some((p, t)) = m.horde.door {
            if !allowed || !closed(&self.srv.world, p) || center(p).distance(m.pos) >= 2.0 || t > DOOR_BREAK {
                m.horde.door = None;
            }
        }
        if m.horde.door.is_none() && allowed {
            let near = |c: [i32; 3]| Vec3::new(c[0] as f64 + 0.5 - m.pos.x, 0.0, c[2] as f64 + 0.5 - m.pos.z).length_squared() <= 2.25;
            let found = m.path.iter().take(2).map(|n| cell(*n)).flat_map(|c| [c, [c[0], c[1] + 1, c[2]]]).find(|&c| closed(&self.srv.world, c) && near(c));
            m.horde.door = found.map(|c| {
                let upper = self.srv.world.get(c).is_some_and(|(_, bm)| bm & DOOR_UPPER != 0);
                ([c[0], c[1] - upper as i32, c[2]], 0)
            });
        }
        let Some((p, t)) = m.horde.door.as_mut() else { return };
        *t += 1;
        let (p, t) = (*p, *t);
        if self.rng.range(0, 20) == 0 {
            self.sound(p, shared::proto::sound::ONI, 0);
        }
        if t == DOOR_BREAK {
            self.break_block(p, false);
            self.sound(p, shared::proto::sound::ONI, 1);
            m.horde.door = None;
        }
    }

    /// ZombieAttackTurtleEggGoal : sans cible, l'oni cherche des oeufs d'umigame a 24 blocs (3 en hauteur), les
    /// rejoint, y trepigne trois secondes (un saut tous les deux ticks) puis les ecrase tous. Il cherche toutes les
    /// 10 a 20 secondes s'il n'en trouve pas, une seconde apres en avoir trouve ; il renonce apres une minute de route.
    pub(super) fn oni_egg_step(&mut self, m: &mut Mob, speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if !mk::oni_kind(m.kind) || m.target.is_some() || m.seat.is_some() || !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            m.horde.egg = None;
            return None;
        }
        if let Some(e) = m.horde.egg.filter(|e| egg_spot(&self.srv.world, *e)) {
            m.horde.egg_try += 1;
            if m.horde.egg_try <= 1200 {
                let goal = Vec3::new(e[0] as f64 + 0.5, e[1] as f64 + 1.0, e[2] as f64 + 0.5);
                let flat = Vec3::new(goal.x - m.pos.x, 0.0, goal.z - m.pos.z);
                if flat.length() <= 1.0 && (goal.y - m.pos.y).abs() <= 1.0 {
                    m.horde.egg_t += 1;
                    if m.horde.egg_t % 2 == 0 && m.on_ground {
                        m.vel.y = 6.0;
                    }
                    if m.horde.egg_t % 6 == 0 {
                        self.sound(e, shared::proto::sound::ONI, 2);
                    }
                    if m.horde.egg_t > 60 {
                        self.poser(e, AIR, 0);
                        self.sound(e, shared::proto::sound::UMIGAME, super::umigame::S_BREAK);
                        m.horde.egg = None;
                    }
                    return Some((Vec3::ZERO, None));
                }
                m.horde.egg_t = 0;
                return Some((steer(&self.srv.world, m, goal, speed, self.srv.rules.difficulty, &mut self.rng, paths), Some(flat.normalize_or_zero())));
            }
        }
        m.horde.egg = None;
        m.horde.egg_cd -= 1;
        if m.horde.egg_cd > 0 {
            return None;
        }
        // Couche par couche (0, 1, -1, 2, -2, 3, -3), anneau par anneau, comme MoveToBlockGoal.findNearestBlock.
        let c = cell(m.pos);
        let mut found = None;
        'search: for dy in [0, 1, -1, 2, -2, 3, -3] {
            for r in 0..=24i32 {
                for dx in -r..=r {
                    for dz in -r..=r {
                        if dx.abs() != r && dz.abs() != r {
                            continue;
                        }
                        let p = [c[0] + dx, c[1] + dy - 1, c[2] + dz];
                        if egg_spot(&self.srv.world, p) {
                            found = Some(p);
                            break 'search;
                        }
                    }
                }
            }
        }
        m.horde.egg = found;
        (m.horde.egg_t, m.horde.egg_try) = (0, 0);
        m.horde.egg_cd = if found.is_some() { 20 } else { 200 + self.rng.range(0, 200) };
        None
    }

    /// Mob.aiStep : la creature qui a le droit de ramasser prend ce qu'elle touche, si elle le prefere.
    pub(super) fn monster_pick_up(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if !m.loot.can_pick || m.hp <= 0.0 || !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        let (hw, h) = m.dims();
        let mut taken = None;
        for d in self.srv.drops.iter().filter(|d| d.age >= d.delay && self.reste(d) > 0) {
            // Sa boite elargie d'un bloc de chaque cote (pas en hauteur).
            let near = (d.pos.x - m.pos.x).abs() <= hw + 1.0 && (d.pos.z - m.pos.z).abs() <= hw + 1.0 && d.pos.y >= m.pos.y - 0.1 && d.pos.y <= m.pos.y + h + 0.1;
            if !near {
                continue;
            }
            // G23 : le samourai squelette a son arc en main (implicite tant qu'il n'a rien d'autre) : il ne le lache que
            // pour un sabre (Mob.canReplaceCurrentItem), et se bat alors au corps a corps.
            let slot = slot_for(d.stack.id);
            let cur = super::bushi::held_or_bow(m, slot);
            let prefers = if m.kind == mk::FUNAYUREI { super::funayurei::better_for_funa(&d.stack, cur.as_ref()) } else { None };
            if prefers.unwrap_or_else(|| better(&d.stack, cur.as_ref())) {
                taken = Some((d.id, slot, d.stack));
                break;
            }
        }
        let Some((drop_id, slot, st)) = taken else { return };
        // Il en prend un seul, s'il s'agit d'une pile.
        let one = Stack { n: 1, ..st };
        if let Some(old) = super::bushi::held_or_bow(m, slot) {
            // Ce qu'il lache tombe toujours s'il l'avait ramasse, sinon une fois sur douze environ.
            let kept = m.loot.picked & (1 << slot) != 0;
            if kept || (self.rng.d() - 0.1).max(0.0) < NATURAL_DROP {
                acts.push(Act::Drop(m.pos + Vec3::Y * 0.4, old));
            }
        }
        m.set_gear(slot, Some(one));
        m.loot.picked |= 1 << slot;
        // Il ne s'en ira plus.
        m.pet.kept = true;
        self.prendre(drop_id, 1);
    }
}

fn roll_horde(rng: &mut shared::util::Rng, horde: &mut Horde, kind: shared::mobs::Espece, special: f64) {
    horde.reinforce = rng.d() * 0.1;
    horde.steady = rng.d() * 0.05;
    let d = rng.d() * 1.5 * special;
    horde.range_x = if d > 1.0 { d } else { 0.0 };
    horde.hp = 0.0;
    if rng.d() < 0.05 * special {
        horde.reinforce += rng.d() * 0.25 + 0.5;
        horde.hp = mk::max_hp(kind) * (2.0 + rng.d() * 3.0);
        horde.doors = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_multiplier_and_tiers() {
        assert_eq!(special(1.5), 0.0);
        assert_eq!(special(3.0), 0.5);
        assert_eq!(special(6.75), 1.0);
        // Les matieres de naissance aux parts de Minecraft.
        let n = 100_000;
        let mut count = [0u32; 9];
        let mut rng = shared::util::Rng::new(5);
        for _ in 0..n {
            count[spawn_tier(rng.d()) as usize] += 1;
        }
        let part = |t: usize| count[t] as f64 / n as f64;
        assert!((part(0) - 0.236).abs() < 0.01 && (part(6) - 0.3223).abs() < 0.01 && (part(3) - 0.3329).abs() < 0.01);
        assert!((part(items::KUSARI_TIER as usize) - 0.0973).abs() < 0.01 && part(2) < 0.02 && part(4) < 0.002);
    }

    #[test]
    fn better_gear_is_preferred() {
        let s = |id: shared::items::Id| Stack::new(id, 1);
        let iron_sword = s(items::tool_id(items::SWORD, 2));
        let diamond_sword = s(items::tool_id(items::SWORD, 3));
        let shovel = s(items::tool_id(items::SHOVEL, 2));
        assert!(better(&iron_sword, None));
        assert!(better(&diamond_sword, Some(&iron_sword)));
        assert!(!better(&iron_sword, Some(&diamond_sword)));
        assert!(better(&iron_sword, Some(&shovel)), "l'epee passe avant tout");
        assert!(!better(&shovel, Some(&iron_sword)));
        assert!(!better(&s(items::APPLE), Some(&shovel)), "pas une pomme a la place d'une arme");
        assert!(better(&s(items::APPLE), None), "les mains vides prennent tout");
        let iron_helm = s(items::armor_id(items::HEAD, 2));
        let leather_helm = s(items::armor_id(items::HEAD, 0));
        assert!(better(&iron_helm, Some(&leather_helm)) && !better(&leather_helm, Some(&iron_helm)));
        // A egalite, le moins use.
        let mut worn = iron_helm;
        worn.dur = 10;
        let mut fresh = iron_helm;
        fresh.dur = 100;
        assert!(better(&fresh, Some(&worn)) && !better(&worn, Some(&fresh)));
    }

    /// D10a : en difficile, dans un monde vieux, les oni naissent souvent armures et armes, ramassent ce qu'ils
    /// preferent et le gardent ; un sur vingt est petit.
    #[test]
    fn monsters_spawn_geared_and_pick_up() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        // Un monde de cent jours sous la pleine lune : la difficulte locale est au plus haut.
        srv.day = 96;
        srv.time = 0.75;
        assert!(srv.special_multiplier(Vec3::ZERO) > 0.8, "multiplicateur {}", srv.special_multiplier(Vec3::ZERO));
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 299, 8 + dz], GRASS, 0);
                for dy in 0..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let at = Vec3::new(8.5, 300.0, 8.5);
        let (mut armored, mut armed, mut pickers, mut babies) = (0, 0, 0, 0);
        for _ in 0..400 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::ZOMBIE, at, 0.0, 20.0);
            srv.monster_finalize(id);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            armored += m.head.is_some() as u32;
            armed += m.hand.is_some() as u32;
            pickers += m.loot.can_pick as u32;
            babies += (m.age < 0.0) as u32;
            if m.head.is_some() {
                // Toute l'armure d'une matiere, sans trou : le casque, puis la suite.
                let tiers: Vec<u8> = (1..5).filter_map(|k| m.gear(k)).map(|s| items::armor(s.id).unwrap().1).collect();
                assert!(tiers.windows(2).all(|w| w[0] == w[1]));
                let n = (1..5).filter(|k| m.gear(*k).is_some()).count();
                assert!((1..5).take(n).all(|k| m.gear(k).is_some()), "sans trou");
            }
            srv.mobs.retain(|m| m.id != id);
        }
        assert!((40..85).contains(&armored), "15 % portent une armure : {armored}");
        assert!((5..40).contains(&armed), "5 % une arme : {armed}");
        assert!((150..240).contains(&pickers), "pres de la moitie ramassent : {pickers}");
        assert!((5..40).contains(&babies), "5 % de petits : {babies}");
        // Un oni qui ramasse : il prend le katana, puis le diamant a la place du fer, et lache le fer.
        let id = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, at, 0.0, 20.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.loot.can_pick = true;
        srv.spawn_drop(at + Vec3::new(0.3, 0.2, 0.0), Vec3::ZERO, Stack::new(items::tool_id(items::SWORD, 2), 1), 0.0);
        srv.tick_mobs();
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!(m.hand.map(|s| s.id), Some(items::tool_id(items::SWORD, 2)));
        assert!(m.pet.kept, "il ne s'en va plus");
        srv.spawn_drop(m.pos + Vec3::new(0.3, 0.2, 0.0), Vec3::ZERO, Stack::new(items::tool_id(items::SWORD, 3), 1), 0.0);
        srv.tick_mobs();
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!(m.hand.map(|s| s.id), Some(items::tool_id(items::SWORD, 3)));
        assert!(srv.drops.iter().any(|d| d.stack.id == items::tool_id(items::SWORD, 2)), "le fer ramasse retombe");
        // Mort, il laisse toujours ce qu'il a ramasse.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.hp = 0.0;
        m.slayer = Some((0, 0));
        srv.tick_mobs();
        assert!(srv.drops.iter().any(|d| d.stack.id == items::tool_id(items::SWORD, 3)), "le diamant tombe");
    }

    /// D10b : les chefs et la portee de traque ; l'oni frappe s'en prend au joueur et appelle ceux d'alentour ; en
    /// difficile, des renforts ; l'oni en feu brule qui il touche ; le butin rare.
    #[test]
    fn the_horde_answers_and_reinforces() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        srv.day = 96;
        srv.time = 0.75;
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -48..=48 {
            for dx in -48..=48 {
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                for dy in 0..=3 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let at = Vec3::new(8.5, 300.0, 8.5);
        // Les chefs : 0,05 x le multiplicateur ; 40 a 100 PV, au plein. La portee : doublee ou plus, une fois sur quatre.
        let (mut leaders, mut far) = (0, 0);
        for _ in 0..400 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::ZOMBIE, at, 0.0, 20.0);
            srv.monster_finalize(id);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            if m.horde.hp > 0.0 {
                leaders += 1;
                assert!((40.0..=100.0).contains(&m.max_hp()) && m.hp == m.max_hp() && m.horde.doors && m.horde.reinforce >= 0.5);
            }
            if m.horde.range_x > 0.0 {
                far += 1;
                assert!(m.follow_range() >= 35.0 * 2.0 * (1.0 - RANGE_SPREAD));
            }
            assert!(m.horde.reinforce < 0.85 && m.horde.steady < 0.05);
            srv.mobs.retain(|m| m.id != id);
        }
        assert!((5..40).contains(&leaders), "chefs : {leaders}");
        assert!((50..150).contains(&far), "portee doublee : {far}");
        // Un joueur, trois oni : deux pres, un hors de portee.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at.to_array());
        c.ready = true;
        srv.clients.insert(1, c);
        let ids: Vec<u32> = [Vec3::new(2.0, 0.0, 0.0), Vec3::new(-6.0, 0.0, 3.0), Vec3::new(40.0, 0.0, 30.0)]
            .iter()
            .map(|d| {
                let id = srv.next_drop;
                srv.spawn_mob(mk::ZOMBIE, at + *d, 0.0, 20.0);
                id
            })
            .collect();
        for m in srv.mobs.iter_mut() {
            (m.horde.range, m.horde.reinforce) = (0.0, 0.0);
        }
        srv.monster_struck(ids[0], 1);
        let target = |srv: &Server, id: u32| srv.mobs.iter().find(|m| m.id == id).unwrap().target;
        assert_eq!(target(&srv, ids[0]), Some(1), "il s'en prend a qui l'a frappe");
        assert_eq!(target(&srv, ids[1]), Some(1), "il appelle son voisin");
        assert_eq!(target(&srv, ids[2]), None, "pas au-dela de sa portee de traque");
        // Les renforts, en difficile seulement : un oni de plus, qui prend la meme cible, et 0,05 de moins a chacun.
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.mobs.iter_mut().find(|m| m.id == ids[0]).unwrap().horde.reinforce = 1.0;
        for _ in 0..20 {
            srv.monster_struck(ids[0], 1);
        }
        assert_eq!(srv.mobs.len(), 3, "pas de renfort en normal");
        srv.rules.difficulty = shared::rules::HARD;
        for _ in 0..20 {
            srv.monster_struck(ids[0], 1);
            if srv.mobs.len() > 3 {
                break;
            }
        }
        assert_eq!(srv.mobs.len(), 4, "un renfort");
        let z = srv.mobs.last().unwrap();
        assert_eq!((z.kind, z.target), (mk::ZOMBIE, Some(1)));
        assert!(z.pos.distance(at) >= 7.0 && z.pos.y == 300.0);
        assert!((srv.mobs.iter().find(|m| m.id == ids[0]).unwrap().horde.reinforce - 0.95).abs() < 1e-9);
        // Le feu : l'oni qui brule, mains vides, enflamme le joueur ; arme, non.
        srv.mobs.iter_mut().find(|m| m.id == ids[1]).unwrap().fire = 100;
        srv.mobs.iter_mut().find(|m| m.id == ids[2]).unwrap().fire = 100;
        srv.mobs.iter_mut().find(|m| m.id == ids[2]).unwrap().hand = Some(Stack::new(items::tool_id(items::SHOVEL, 2), 1));
        srv.oni_touch(ids[2], 1);
        assert_eq!(srv.clients[&1].fire, 0, "arme, il ne brule pas");
        srv.oni_touch(ids[1], 1);
        assert_eq!(srv.clients[&1].fire, 120, "difficulte locale 3,75 : six secondes");
        // Le butin rare, quand un joueur l'abat : grille s'il brulait.
        let m = srv.mobs.iter_mut().find(|m| m.id == ids[1]).unwrap();
        (m.hp, m.slayer) = (0.0, Some((1, 98)));
        srv.tick_mobs();
        let rare = [items::IRON_INGOT, items::CARROT_ITEM, items::EDAMAME];
        assert!(srv.drops.iter().any(|d| rare.contains(&d.stack.id) && d.stack.n == 1), "le butin rare");
        assert!(!srv.drops.iter().any(|d| d.stack.id == items::SOY_BEANS));
    }

    /// D10c : l'oni enfonce la porte en bois de son chemin en 240 ticks (en difficile) ; il compte la passer ; le
    /// petit oni monte sa poule ; l'oni va ecraser les oeufs d'umigame.
    #[test]
    fn doors_jockeys_and_eggs() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        srv.day = 96;
        srv.time = 0.75;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -12..=28 {
            for dx in -12..=28 {
                srv.world.set([8 + dx, 299, 8 + dz], STONE, 0);
                for dy in 0..=3 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        // Un mur d'un bout a l'autre, une porte en bois fermee au milieu.
        for x in -4..=36 {
            for y in 300..=302 {
                srv.world.set([x, y, 12], STONE, 0);
            }
        }
        let door = [8, 300, 12];
        srv.world.set(door, DOOR, 0);
        srv.world.set([8, 301, 12], DOOR, DOOR_UPPER);
        srv.world.set([8, 302, 12], STONE, 0);
        // Le chemin : par la porte pour qui l'enfonce, nulle part sinon.
        let mut q = shared::path::Query { hw: 0.3, h: 1.95, max_nodes: 560, max_fall: 3, max_len: 35.0, reach: 0, doors: true, powder: -1.0, opens: false };
        let (from, to) = (Vec3::new(8.5, 300.0, 9.5), Vec3::new(8.5, 300.0, 16.5));
        let through = shared::path::find(&srv.world, &q, from, to).unwrap_or_default();
        assert!(through.last().is_some_and(|p| p.z > 13.0), "par la porte");
        q.doors = false;
        let blocked = shared::path::find(&srv.world, &q, from, to).unwrap_or_default();
        assert!(blocked.last().is_none_or(|p| p.z < 12.0), "pas de passage");
        // L'oni devant la porte : 239 ticks, elle tient ; au 240e elle tombe, sans rien laisser. En normal, jamais.
        let id = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(8.5, 300.0, 11.2), 0.0, 20.0);
        let i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut m = srv.mobs.swap_remove(i);
        m.horde.doors = true;
        m.path = vec![Vec3::new(8.5, 300.0, 12.5)];
        srv.rules.difficulty = shared::rules::NORMAL;
        for _ in 0..300 {
            srv.en_tour(0, |t| t.oni_door_step(&mut m));
        }
        assert_eq!(srv.world.get(door).map(|x| x.0), Some(DOOR), "pas en normal");
        srv.rules.difficulty = shared::rules::HARD;
        for _ in 0..DOOR_BREAK - 1 {
            srv.en_tour(0, |t| t.oni_door_step(&mut m));
        }
        assert_eq!(srv.world.get(door).map(|x| x.0), Some(DOOR));
        srv.en_tour(0, |t| t.oni_door_step(&mut m));
        assert_eq!(srv.world.get(door).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.get([8, 301, 12]).map(|x| x.0), Some(AIR));
        assert!(srv.drops.is_empty(), "la porte enfoncee ne laisse rien");
        // D11k : le sanzoku d'un raid l'enfonce des la difficulte normale ; hors d'un raid, jamais.
        srv.world.set(door, DOOR, 0);
        srv.world.set([8, 301, 12], DOOR, DOOR_UPPER);
        srv.rules.difficulty = shared::rules::NORMAL;
        let id = srv.next_drop;
        srv.spawn_mob(mk::SANZOKU, Vec3::new(8.5, 300.0, 11.2), 0.0, 24.0);
        let i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut v = srv.mobs.swap_remove(i);
        v.horde.doors = true;
        v.path = vec![Vec3::new(8.5, 300.0, 12.5)];
        for _ in 0..DOOR_BREAK + 5 {
            srv.en_tour(0, |t| t.oni_door_step(&mut v));
        }
        assert_eq!(srv.world.get(door).map(|x| x.0), Some(DOOR), "hors d'un raid");
        v.raid = Some(1);
        for _ in 0..DOOR_BREAK {
            srv.en_tour(0, |t| t.oni_door_step(&mut v));
        }
        assert_eq!(srv.world.get(door).map(|x| x.0), Some(AIR), "en raid");
        // Le jockey : sa poule a lui, puis une poule voisine.
        let baby = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(4.5, 300.0, 4.5), -mk::BABY_TIME, 20.0);
        srv.chicken_jockey(baby, true);
        let hen = srv.mobs.iter().find(|c| c.kind == mk::CHICKEN).map(|c| c.id).unwrap();
        assert_eq!(srv.mobs.iter().find(|z| z.id == baby).unwrap().seat, Some(hen));
        let other = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(18.5, 300.0, 4.5), -mk::BABY_TIME, 20.0);
        srv.spawn_mob(mk::CHICKEN, Vec3::new(22.5, 300.0, 6.5), 0.0, 4.0);
        srv.chicken_jockey(other, false);
        assert!(srv.mobs.iter().find(|z| z.id == other).unwrap().seat.is_some(), "la poule voisine");
        srv.tick_mobs();
        srv.tick_seats();
        let c = srv.mobs.iter().find(|c| c.id == hen).unwrap();
        assert!(c.jockey && c.ride.seats.len() == 1);
        let z = srv.mobs.iter().find(|z| z.id == baby).unwrap();
        assert!((z.pos.y - c.pos.y - 0.25).abs() < 1e-6, "en selle : {} {}", z.pos.y, c.pos.y);
        // Abattue, la poule d'un jockey rapporte 10 points.
        let c = srv.mobs.iter_mut().find(|c| c.id == hen).unwrap();
        (c.hp, c.slayer) = (0.0, Some((0, 0)));
        srv.xp_due.clear();
        srv.tick_mobs();
        assert!(srv.xp_due.iter().any(|x| x.1 == 10));
        srv.mobs.clear();
        // Les oeufs d'umigame : l'oni les trouve, y va, et les ecrase.
        let nest = [20, 300, 8];
        srv.world.set(nest, UMIGAME_TAMAGO, shared::umigame::meta(3, 0));
        let id = srv.next_drop;
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(10.5, 300.0, 8.5), 0.0, 20.0);
        srv.tick_mobs();
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().horde.egg, Some(nest), "il les a vus");
        for _ in 0..600 {
            srv.tick_mobs();
            if srv.world.get(nest).is_some_and(|x| x.0 == AIR) {
                break;
            }
        }
        assert_eq!(srv.world.get(nest).map(|x| x.0), Some(AIR), "ecrases");
    }

    /// D10d : le suna-oni ne brule pas au soleil, affame qui il frappe, ne repond qu'aux siens, et redevient oni apres
    /// 600 + 300 ticks les yeux sous l'eau.
    #[test]
    fn the_suna_oni_starves_and_drowns_into_an_oni() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::HARD;
        srv.day = 96;
        srv.time = 0.25;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 299, 8 + dz], SAND, 0);
                for dy in 0..=30 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        // Au soleil : l'oni prend feu, pas le suna-oni.
        let (oni, suna) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(6.5, 300.0, 8.5), 0.0, 20.0);
        srv.spawn_mob(mk::SUNA_ONI, Vec3::new(10.5, 300.0, 8.5), 0.0, 20.0);
        let mut burnt = false;
        for _ in 0..400 {
            srv.tick_mobs();
            burnt |= srv.mobs.iter().any(|m| m.id == oni && m.fire > 0);
            assert!(srv.mobs.iter().all(|m| m.id != suna || m.fire == 0), "le suna-oni ne brule pas");
        }
        assert!(burnt, "l'oni brule");
        srv.mobs.retain(|m| m.id == suna);
        srv.mobs[0].pos = Vec3::new(10.5, 300.0, 8.5);
        // S'il est tombe de la dalle dans la mer, il en sort : son compte repart.
        srv.mobs[0].horde.wet = -1;
        srv.mobs[0].horde.convert = None;
        // Son coup aux mains vides : la faim, sept secondes par cran entier de difficulte locale (3,75 : 21 s).
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, 300.0, 4.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.oni_touch(suna, 1);
        assert_eq!(srv.clients[&1].effects.get(shared::effects::HUNGER).map(|e| e.ticks), Some(420));
        // Il appelle les suna-oni, pas les oni ; l'oni appelle les deux.
        let (o2, s2) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(9.5, 300.0, 10.5), 0.0, 20.0);
        srv.spawn_mob(mk::SUNA_ONI, Vec3::new(11.5, 300.0, 10.5), 0.0, 20.0);
        for m in srv.mobs.iter_mut() {
            m.horde.reinforce = 0.0;
        }
        srv.monster_struck(suna, 1);
        let target = |srv: &Server, id: u32| srv.mobs.iter().find(|m| m.id == id).unwrap().target;
        assert_eq!((target(&srv, s2), target(&srv, o2)), (Some(1), None));
        srv.mobs.iter_mut().find(|m| m.id == s2).unwrap().target = None;
        srv.monster_struck(o2, 1);
        assert_eq!(target(&srv, s2), Some(1));
        // Sous l'eau (il en sortait : son compte part de -1) : 901 ticks il reste suna-oni, au 902e il devient oni, en
        // pleine sante, avec son casque.
        srv.mobs.retain(|m| m.id == suna);
        srv.clients.clear();
        for dz in -1..=1 {
            for dx in -1..=1 {
                for dy in 0..=3 {
                    srv.world.set([10 + dx, 300 + dy, 8 + dz], WATER, 0);
                }
            }
        }
        let mut m = srv.mobs.remove(0);
        m.head = Some(Stack::new(items::armor_id(0, 2), 1));
        m.hp = 7.0;
        let mut acts = Vec::new();
        for _ in 0..901 {
            srv.en_tour(0, |t| t.oni_drown_step(&mut m, &mut acts));
        }
        assert_eq!(m.kind, mk::SUNA_ONI);
        srv.en_tour(0, |t| t.oni_drown_step(&mut m, &mut acts));
        assert_eq!((m.kind, m.hp, m.head.map(|s| s.id)), (mk::ZOMBIE, m.max_hp(), Some(items::armor_id(0, 2))));
        // Hors de l'eau, le compte repart de zero.
        let id = srv.next_drop;
        srv.spawn_mob(mk::SUNA_ONI, Vec3::new(10.5, 300.0, 8.5), 0.0, 20.0);
        let mut s = srv.mobs.into_iter().find(|m| m.id == id).unwrap();
        let mut srv2 = Server::new(7, None);
        srv2.world.ensure((0, 0));
        for _ in 0..500 {
            srv2.en_tour(0, |t| t.oni_drown_step(&mut s, &mut acts));
        }
        assert_eq!((s.kind, s.horde.convert), (mk::SUNA_ONI, None));
    }
}
