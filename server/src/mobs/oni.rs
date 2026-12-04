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
//!   d'experience ; chaque piece d'equipement de naissance en rapporte 1 a 3 de plus.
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
pub(crate) fn slot_for(id: u16) -> usize {
    match items::armor(id) {
        Some((slot, _)) => 1 + slot as usize,
        None => 0,
    }
}

/// Ce qu'un coup de l'arme ajoute (degats de l'objet moins ceux du poing).
fn hit_of(id: u16) -> f64 {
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

fn is_sword(id: u16) -> bool {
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
    pub(crate) fn special_multiplier(&self) -> f64 {
        special(self.local_difficulty())
    }

    fn seed64(&mut self) -> u64 {
        (self.rng.next() as u64) << 32 | self.rng.next() as u64
    }

    /// Un objet enchante comme a l'autel, au niveau 5 a 22 selon le multiplicateur (enchantSpawnedWeapon).
    fn spawn_enchant(&mut self, st: &mut Stack, special: f64) {
        let levels = 5 + (special * self.rng.range(0, 18) as f64) as u32;
        let seed = self.seed64();
        st.ench = shared::ench::with_levels(st.id, levels, seed);
    }

    /// Mob.finalizeSpawn pour l'oni et le samourai squelette : armure, arme, ramassage, et le petit oni.
    pub(crate) fn monster_finalize(&mut self, id: u32) {
        let Some(kind) = self.mobs.iter().find(|m| m.id == id).map(|m| m.kind) else { return };
        if !matches!(kind, mk::ZOMBIE | mk::SKELETON) {
            return;
        }
        let special = self.special_multiplier();
        let hard = self.rules.difficulty == shared::rules::HARD;
        let mut gear: [Option<Stack>; 5] = [None; 5];
        // L'armure : le casque d'abord, puis chaque piece suivante, toutes d'une matiere.
        if self.rng.d() < 0.15 * special {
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
        if kind == mk::ZOMBIE && self.rng.d() < if hard { 0.05 } else { 0.01 } {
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
        let baby = kind == mk::ZOMBIE && self.rng.d() < 0.05;
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) else { return };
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
    }

    /// Mob.aiStep : la creature qui a le droit de ramasser prend ce qu'elle touche, si elle le prefere.
    pub(super) fn monster_pick_up(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if !m.loot.can_pick || m.hp <= 0.0 || !self.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        let (hw, h) = mk::size(m.kind);
        let mut taken = None;
        for d in self.drops.iter().filter(|d| d.age >= d.delay) {
            // Sa boite elargie d'un bloc de chaque cote (pas en hauteur).
            let near = (d.pos.x - m.pos.x).abs() <= hw + 1.0 && (d.pos.z - m.pos.z).abs() <= hw + 1.0 && d.pos.y >= m.pos.y - 0.1 && d.pos.y <= m.pos.y + h + 0.1;
            if !near {
                continue;
            }
            // Le samourai squelette ne prend pas d'arme a la main : il a son arc.
            let slot = slot_for(d.stack.id);
            if slot == 0 && m.kind == mk::SKELETON {
                continue;
            }
            if better(&d.stack, m.gear(slot).as_ref()) {
                taken = Some((d.id, slot, d.stack));
                break;
            }
        }
        let Some((drop_id, slot, st)) = taken else { return };
        // Il en prend un seul, s'il s'agit d'une pile.
        let one = Stack { n: 1, ..st };
        if let Some(old) = m.gear(slot) {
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
        if let Some(d) = self.drops.iter_mut().find(|d| d.id == drop_id) {
            d.stack.n -= 1;
        }
        if self.drops.iter().any(|d| d.id == drop_id && d.stack.n == 0) {
            self.drops.retain(|d| d.id != drop_id);
            self.broadcast(ServerMsg::DropRemove { id: drop_id }, None);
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
        let looks: [(u8, u8, f64, f64, u16); 7] = [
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
        }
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
        let s = |id: u16| Stack::new(id, 1);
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
        assert!(srv.special_multiplier() > 0.8, "multiplicateur {}", srv.special_multiplier());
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
}
