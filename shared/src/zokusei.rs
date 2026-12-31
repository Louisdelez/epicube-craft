//! G20 : les attributs des êtres vivants (Attributes de Minecraft 26.3) et ce que `/attribut` en fait.
//! Chaque attribut a une valeur de base (celle de l'espèce, ou celle que `/attribut … base definir` impose) et des
//! modificateurs nommés ; sa valeur est, comme AttributeInstance.calculateValue :
//! (base + Σ ajouts) × (1 + Σ multiplicateurs de la base) × Π (1 + multiplicateurs du total), bornée à son domaine.
//! Seuls les écarts à l'espèce sont gardés (`Attrs`), sauvegardés avec le joueur ou la créature.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Un attribut : son nom de Minecraft, son nom français, sa valeur par défaut et son domaine.
#[derive(Clone, Copy, Debug)]
pub struct Def {
    pub key: &'static str,
    pub fr: &'static str,
    pub default: f64,
    pub min: f64,
    pub max: f64,
}

const fn d(key: &'static str, fr: &'static str, default: f64, min: f64, max: f64) -> Def {
    Def { key, fr, default, min, max }
}

/// Les 40 attributs, dans l'ordre de Minecraft (Attributes).
pub const DEFS: [Def; 40] = [
    d("air_drag_modifier", "frein_de_l_air", 1.0, 0.0, 2048.0),
    d("armor", "armure", 0.0, 0.0, 30.0),
    d("armor_toughness", "robustesse", 0.0, 0.0, 20.0),
    d("attack_damage", "degats", 2.0, 0.0, 2048.0),
    d("attack_knockback", "recul_des_coups", 0.0, 0.0, 5.0),
    d("attack_speed", "vitesse_d_attaque", 4.0, 0.0, 1024.0),
    d("below_name_distance", "distance_sous_le_nom", 10.0, 0.0, 512.0),
    d("block_break_speed", "vitesse_de_minage", 1.0, 0.0, 1024.0),
    d("block_interaction_range", "portee_des_blocs", 4.5, 0.0, 64.0),
    d("bounciness", "rebond", 0.0, 0.0, 1.0),
    d("burning_time", "duree_du_feu", 1.0, 0.0, 1024.0),
    d("camera_distance", "distance_de_la_camera", 4.0, 0.0, 32.0),
    d("explosion_knockback_resistance", "resistance_au_souffle", 0.0, 0.0, 1.0),
    d("entity_interaction_range", "portee_des_entites", 3.0, 0.0, 64.0),
    d("fall_damage_multiplier", "degats_de_chute", 1.0, 0.0, 100.0),
    d("flying_speed", "vitesse_de_vol", 0.4, 0.0, 1024.0),
    d("follow_range", "portee_de_suivi", 32.0, 0.0, 2048.0),
    d("friction_modifier", "frottement", 1.0, 0.0, 2048.0),
    d("gravity", "gravite", 0.08, -1.0, 1.0),
    d("jump_strength", "force_du_saut", 0.42, 0.0, 32.0),
    d("knockback_resistance", "resistance_au_recul", 0.0, -2.0, 1.0),
    d("luck", "chance", 0.0, -1024.0, 1024.0),
    d("max_absorption", "absorption_max", 0.0, 0.0, 2048.0),
    d("max_health", "vie_max", 20.0, 1.0, 1024.0),
    d("mining_efficiency", "efficacite_de_minage", 0.0, 0.0, 1024.0),
    d("movement_efficiency", "aisance_de_marche", 0.0, 0.0, 1.0),
    d("movement_speed", "vitesse", 0.7, 0.0, 1024.0),
    d("name_tag_distance", "distance_du_nom", 64.0, 0.0, 512.0),
    d("oxygen_bonus", "souffle", 0.0, 0.0, 1024.0),
    d("safe_fall_distance", "chute_sans_mal", 3.0, -1024.0, 1024.0),
    d("scale", "taille", 1.0, 0.0625, 16.0),
    d("sneaking_speed", "vitesse_accroupi", 0.3, 0.0, 1.0),
    d("spawn_reinforcements", "renforts", 0.0, 0.0, 1.0),
    d("step_height", "hauteur_de_pas", 0.6, 0.0, 10.0),
    d("submerged_mining_speed", "minage_sous_l_eau", 0.2, 0.0, 20.0),
    d("sweeping_damage_ratio", "balayage", 0.0, 0.0, 1.0),
    d("tempt_range", "portee_d_appat", 10.0, 0.0, 2048.0),
    d("water_movement_efficiency", "aisance_dans_l_eau", 0.0, 0.0, 1.0),
    d("waypoint_transmit_range", "portee_d_emission", 0.0, 0.0, 6.0e7),
    d("waypoint_receive_range", "portee_de_reception", 0.0, 0.0, 6.0e7),
];

/// Les numéros des attributs dont le jeu se sert.
pub const ARMOR: usize = 1;
pub const ARMOR_TOUGHNESS: usize = 2;
pub const ATTACK_DAMAGE: usize = 3;
pub const ATTACK_KNOCKBACK: usize = 4;
pub const ATTACK_SPEED: usize = 5;
pub const BLOCK_BREAK_SPEED: usize = 7;
pub const BLOCK_INTERACTION_RANGE: usize = 8;
pub const BURNING_TIME: usize = 10;
pub const EXPLOSION_KNOCKBACK_RESISTANCE: usize = 12;
pub const ENTITY_INTERACTION_RANGE: usize = 13;
pub const FALL_DAMAGE_MULTIPLIER: usize = 14;
pub const FOLLOW_RANGE: usize = 16;
pub const GRAVITY: usize = 18;
pub const JUMP_STRENGTH: usize = 19;
pub const KNOCKBACK_RESISTANCE: usize = 20;
pub const LUCK: usize = 21;
pub const MAX_ABSORPTION: usize = 22;
pub const MAX_HEALTH: usize = 23;
pub const MINING_EFFICIENCY: usize = 24;
pub const MOVEMENT_SPEED: usize = 26;
pub const OXYGEN_BONUS: usize = 28;
pub const SAFE_FALL_DISTANCE: usize = 29;
pub const SCALE: usize = 30;
pub const SNEAKING_SPEED: usize = 31;
pub const STEP_HEIGHT: usize = 33;
pub const SUBMERGED_MINING_SPEED: usize = 34;
pub const WAYPOINT_TRANSMIT_RANGE: usize = 38;
pub const WAYPOINT_RECEIVE_RANGE: usize = 39;
/// G22 : les autres attributs que le jeu suit desormais.
pub const AIR_DRAG_MODIFIER: usize = 0;
pub const BELOW_NAME_DISTANCE: usize = 6;
pub const BOUNCINESS: usize = 9;
pub const CAMERA_DISTANCE: usize = 11;
pub const FLYING_SPEED: usize = 15;
pub const FRICTION_MODIFIER: usize = 17;
pub const MOVEMENT_EFFICIENCY: usize = 25;
pub const NAME_TAG_DISTANCE: usize = 27;
pub const SPAWN_REINFORCEMENTS: usize = 32;
pub const SWEEPING_DAMAGE_RATIO: usize = 35;
pub const TEMPT_RANGE: usize = 36;
pub const WATER_MOVEMENT_EFFICIENCY: usize = 37;

/// Les trois opérations d'un modificateur, et leurs noms de Minecraft.
pub const ADD_VALUE: u8 = 0;
pub const ADD_MULTIPLIED_BASE: u8 = 1;
pub const ADD_MULTIPLIED_TOTAL: u8 = 2;
pub const OPS: [&str; 3] = ["add_value", "add_multiplied_base", "add_multiplied_total"];
pub const OPS_FR: [&str; 3] = ["ajouter", "multiplier_la_base", "multiplier_le_total"];

/// Un modificateur nommé (AttributeModifier).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Modifier {
    pub id: String,
    pub amount: f64,
    pub op: u8,
}

/// Ce qui s'écarte de l'espèce : des bases imposées et des modificateurs, par nom d'attribut.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attrs {
    pub base: BTreeMap<String, f64>,
    pub mods: BTreeMap<String, Vec<Modifier>>,
}

/// Ce qu'on garde d'un joueur ou d'une créature pour G20 : ses attributs et l'aspect de son point de passage.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Traits {
    pub attrs: Attrs,
    pub icon: crate::repere::Icon,
    /// Ce qui fait vivre une bete de la ferme (voir `etable` cote serveur) ; vide pour les autres.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ferme: Vec<f64>,
    /// Le vrai corps d'un joueur (voir `organisme` cote serveur) ; vide sans lui.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub corps: Vec<f64>,
    /// Le temps d'une creature et le petit qu'elle porte (voir `portees` cote serveur).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub vie: Vec<f64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub petit: Vec<u8>,
}

impl Traits {
    pub fn is_empty(&self) -> bool {
        self.attrs.is_empty() && self.ferme.is_empty() && self.corps.is_empty() && self.vie.is_empty() && self.icon == crate::repere::Icon::default()
    }

    pub fn encode(&self) -> String {
        if self.is_empty() {
            String::new()
        } else {
            serde_json::to_string(self).unwrap_or_default()
        }
    }

    pub fn decode(text: &str) -> Traits {
        serde_json::from_str(text).unwrap_or_default()
    }
}

/// Un nom d'attribut : celui de Minecraft (avec ou sans `minecraft:`, `generic.`, `player.`), ou le français.
pub fn find(word: &str) -> Option<usize> {
    let w = word.trim().to_lowercase();
    let w = w.strip_prefix("minecraft:").unwrap_or(&w);
    let w = w.strip_prefix("generic.").or_else(|| w.strip_prefix("player.")).or_else(|| w.strip_prefix("zombie.")).unwrap_or(w);
    DEFS.iter().position(|d| d.key == w || d.fr == w)
}

/// Un nom de modificateur : `minecraft:` ajouté s'il n'a pas d'espace de noms (Identifier).
pub fn modifier_id(word: &str) -> String {
    if word.contains(':') {
        word.to_string()
    } else {
        format!("minecraft:{word}")
    }
}

impl Attrs {
    pub fn is_empty(&self) -> bool {
        self.base.is_empty() && self.mods.values().all(|m| m.is_empty())
    }

    /// La base de l'attribut `a`, celle de l'espèce (`native`) si rien ne l'impose.
    pub fn base(&self, a: usize, native: f64) -> f64 {
        self.base.get(DEFS[a].key).copied().unwrap_or(native)
    }

    pub fn set_base(&mut self, a: usize, v: f64) {
        self.base.insert(DEFS[a].key.to_string(), v);
    }

    pub fn reset_base(&mut self, a: usize) {
        self.base.remove(DEFS[a].key);
    }

    pub fn modifiers(&self, a: usize) -> &[Modifier] {
        self.mods.get(DEFS[a].key).map_or(&[], |m| m.as_slice())
    }

    /// Ajoute un modificateur ; faux s'il y en a déjà un de ce nom.
    pub fn add(&mut self, a: usize, m: Modifier) -> bool {
        let list = self.mods.entry(DEFS[a].key.to_string()).or_default();
        if list.iter().any(|x| x.id == m.id) {
            return false;
        }
        list.push(m);
        true
    }

    /// Ajoute ou remplace un modificateur passager (accroupi, effets).
    pub fn put(&mut self, a: usize, m: Modifier) {
        let list = self.mods.entry(DEFS[a].key.to_string()).or_default();
        list.retain(|x| x.id != m.id);
        list.push(m);
    }

    /// Retire un modificateur ; faux s'il n'y était pas.
    pub fn remove(&mut self, a: usize, id: &str) -> bool {
        let Some(list) = self.mods.get_mut(DEFS[a].key) else { return false };
        let n = list.len();
        list.retain(|x| x.id != id);
        let gone = list.len() != n;
        if list.is_empty() {
            self.mods.remove(DEFS[a].key);
        }
        gone
    }

    /// La valeur de l'attribut `a` (AttributeInstance.calculateValue), à partir de la base de l'espèce.
    pub fn value(&self, a: usize, native: f64) -> f64 {
        let mods = self.modifiers(a);
        let base = self.base(a, native) + mods.iter().filter(|m| m.op == ADD_VALUE).map(|m| m.amount).sum::<f64>();
        let mut v = base * (1.0 + mods.iter().filter(|m| m.op == ADD_MULTIPLIED_BASE).map(|m| m.amount).sum::<f64>());
        for m in mods.iter().filter(|m| m.op == ADD_MULTIPLIED_TOTAL) {
            v *= 1.0 + m.amount;
        }
        v.clamp(DEFS[a].min, DEFS[a].max)
    }

    /// La valeur rapportée à celle de l'espèce : le facteur à appliquer à ce que le jeu fait déjà (1 sans écart).
    pub fn factor(&self, a: usize, native: f64) -> f64 {
        if !self.touches(a) {
            return 1.0;
        }
        if native.abs() < 1e-9 {
            return 1.0;
        }
        self.value(a, native) / native
    }

    /// Ce que l'attribut ajoute à la valeur de l'espèce (0 sans écart).
    pub fn delta(&self, a: usize, native: f64) -> f64 {
        if !self.touches(a) {
            return 0.0;
        }
        self.value(a, native) - native
    }

    /// Vrai si quelque chose touche à l'attribut `a`.
    pub fn touches(&self, a: usize) -> bool {
        self.base.contains_key(DEFS[a].key) || !self.modifiers(a).is_empty()
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    pub fn decode(text: &str) -> Attrs {
        serde_json::from_str(text).unwrap_or_default()
    }
}

/// Les attributs qu'a un joueur, ou une créature (Player.createAttributes, Mob.createMobAttributes) : le joueur n'a ni
/// portée de suivi ni d'appât, ni renforts, ni vitesse de vol ; une créature n'a pas ce qui ne sert qu'au joueur
/// (portées des mains, minage, accroupi, balayage, chance, vitesse d'attaque, réception des points de passage).
pub fn has(player: bool, a: usize) -> bool {
    const ONLY_MOBS: [usize; 4] = [FOLLOW_RANGE, 36, 32, 15];
    const ONLY_PLAYERS: [usize; 10] = [BLOCK_INTERACTION_RANGE, ENTITY_INTERACTION_RANGE, BLOCK_BREAK_SPEED, SUBMERGED_MINING_SPEED, SNEAKING_SPEED, MINING_EFFICIENCY, 35, LUCK, ATTACK_SPEED, WAYPOINT_RECEIVE_RANGE];
    if player {
        !ONLY_MOBS.contains(&a)
    } else {
        !ONLY_PLAYERS.contains(&a)
    }
}

/// Les bases d'un joueur (Player.createAttributes) : 1 de coup, 0,1 de vitesse, 4,5 et 3 blocs de portée, 60 millions
/// de blocs d'émission et de réception pour la barre de repérage ; les autres, celles de LivingEntity.
pub fn player_base(a: usize) -> f64 {
    match a {
        ATTACK_DAMAGE => 1.0,
        MOVEMENT_SPEED => 0.1,
        WAYPOINT_TRANSMIT_RANGE | WAYPOINT_RECEIVE_RANGE => 6.0e7,
        _ => DEFS[a].default,
    }
}

/// Les bases d'une créature : celles de sa fiche (vie, vitesse, coup, armure, suivi), les autres par défaut.
pub fn mob_base(kind: crate::mobs::Espece, a: usize) -> f64 {
    let s = crate::mobs::sheet(kind);
    match a {
        MAX_HEALTH => s.hp,
        MOVEMENT_SPEED => crate::mobs::attr(kind).unwrap_or(DEFS[a].default),
        ATTACK_DAMAGE => s.melee,
        ARMOR => s.armor,
        FOLLOW_RANGE => s.follow,
        _ => DEFS[a].default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attributes_compute_like_minecraft() {
        assert_eq!(find("minecraft:generic.max_health"), Some(MAX_HEALTH));
        assert_eq!(find("vitesse"), Some(MOVEMENT_SPEED));
        assert_eq!(find("minecraft:waypoint_transmit_range"), Some(WAYPOINT_TRANSMIT_RANGE));
        assert_eq!(find("rien"), None);
        let mut a = Attrs::default();
        assert_eq!(a.value(MOVEMENT_SPEED, 0.1), 0.1);
        assert_eq!(a.factor(MOVEMENT_SPEED, 0.1), 1.0);
        a.set_base(MAX_HEALTH, 30.0);
        assert!(a.add(MAX_HEALTH, Modifier { id: "minecraft:a".into(), amount: 10.0, op: ADD_VALUE }));
        assert!(!a.add(MAX_HEALTH, Modifier { id: "minecraft:a".into(), amount: 1.0, op: ADD_VALUE }));
        a.add(MAX_HEALTH, Modifier { id: "minecraft:b".into(), amount: 0.5, op: ADD_MULTIPLIED_BASE });
        a.add(MAX_HEALTH, Modifier { id: "minecraft:c".into(), amount: 1.0, op: ADD_MULTIPLIED_TOTAL });
        // (30 + 10) × 1,5 × 2 = 120.
        assert_eq!(a.value(MAX_HEALTH, 20.0), 120.0);
        // Bornée à son domaine.
        a.set_base(MAX_HEALTH, 5000.0);
        assert_eq!(a.value(MAX_HEALTH, 20.0), 1024.0);
        assert!(a.remove(MAX_HEALTH, "minecraft:c"));
        assert!(!a.remove(MAX_HEALTH, "minecraft:c"));
        // Accroupi : la portee d'emission tombe a zero (-1, multiplier le total).
        let mut p = Attrs::default();
        p.put(WAYPOINT_TRANSMIT_RANGE, Modifier { id: "minecraft:waypoint_transmit_range_crouch".into(), amount: -1.0, op: ADD_MULTIPLIED_TOTAL });
        assert_eq!(p.value(WAYPOINT_TRANSMIT_RANGE, player_base(WAYPOINT_TRANSMIT_RANGE)), 0.0);
        assert_eq!(Attrs::decode(&a.encode()), a);
        assert_eq!(mob_base(crate::mobs::ZOMBIE, MAX_HEALTH), 20.0);
        assert_eq!(modifier_id("vite"), "minecraft:vite");
    }
}
