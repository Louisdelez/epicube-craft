//! Enchantements, comme ceux de Minecraft 26.3 : les 43, leurs niveaux, leurs poids et leurs prix, ce sur
//! quoi chacun se pose (a l'autel, ou seulement par l'enclume et les makimono), ceux qui s'excluent,
//! l'enchantabilite des matieres, le tirage de l'autel (EnchantmentHelper.selectEnchantment), l'enclume
//! (AnvilMenu) et la meule toishi (GrindstoneMenu).
//!
//! Un objet porte ses enchantements en quatre bits chacun : les quinze premiers dans un premier nombre (qui
//! s'ecrit comme avant dans les sauvegardes), les autres dans un second, avec le nombre de passages a
//! l'enclume (qui rend la suivante plus chere).
use crate::items::{self, Id};
use serde::{Deserialize, Serialize};

/// Les enchantements d'un objet, et ses passages a l'enclume.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct Ench(pub u64, pub u128);

pub const SHARPNESS: u8 = 0;
pub const KNOCKBACK: u8 = 1;
pub const LOOTING: u8 = 2;
pub const EFFICIENCY: u8 = 3;
pub const UNBREAKING: u8 = 4;
pub const FORTUNE: u8 = 5;
pub const SILK_TOUCH: u8 = 6;
pub const PROTECTION: u8 = 7;
pub const FEATHER_FALLING: u8 = 8;
pub const THORNS: u8 = 9;
pub const POWER: u8 = 10;
pub const SWEEPING: u8 = 11;
pub const INFINITY: u8 = 12;
pub const MENDING: u8 = 13;
pub const RESPIRATION: u8 = 14;
pub const FIRE_PROTECTION: u8 = 15;
pub const BLAST_PROTECTION: u8 = 16;
pub const PROJECTILE_PROTECTION: u8 = 17;
pub const AQUA_AFFINITY: u8 = 18;
pub const DEPTH_STRIDER: u8 = 19;
pub const FROST_WALKER: u8 = 20;
pub const BINDING_CURSE: u8 = 21;
pub const SOUL_SPEED: u8 = 22;
pub const SWIFT_SNEAK: u8 = 23;
pub const SMITE: u8 = 24;
pub const BANE_OF_ARTHROPODS: u8 = 25;
pub const FIRE_ASPECT: u8 = 26;
pub const PUNCH: u8 = 27;
pub const FLAME: u8 = 28;
pub const LUCK_OF_THE_SEA: u8 = 29;
pub const LURE: u8 = 30;
pub const LOYALTY: u8 = 31;
pub const IMPALING: u8 = 32;
pub const RIPTIDE: u8 = 33;
pub const CHANNELING: u8 = 34;
pub const MULTISHOT: u8 = 35;
pub const QUICK_CHARGE: u8 = 36;
pub const PIERCING: u8 = 37;
pub const DENSITY: u8 = 38;
pub const BREACH: u8 = 39;
pub const WIND_BURST: u8 = 40;
pub const VANISHING_CURSE: u8 = 41;
pub const LUNGE: u8 = 42;
pub const COUNT: u8 = 43;

/// Les quinze premiers tiennent dans le premier nombre.
const FIRST: u8 = 15;
/// Le nombre de passages a l'enclume, dans les quatre bits forts du second.
const WORK_SHIFT: u32 = 124;

/// Ce sur quoi un enchantement se pose.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Toute l'armure (les protections).
    Armor,
    Head,
    /// L'armure, l'autel le reservant a la cuirasse (Epines).
    Chest,
    Legs,
    Feet,
    /// Lames et haches (Tranchant).
    Sharp,
    /// Lames, haches et tetsubo (Chatiment, Fleau des arthropodes).
    Weapon,
    /// Lames seulement (Recul, Butin).
    Sword,
    /// Le katana et la naginata (Fauchage).
    Sweep,
    /// Lames et tetsubo (Aura de feu).
    FireWeapon,
    /// Outils de minage, et cisailles par l'enclume (Efficacite).
    Mining,
    /// Outils de minage (Fortune, Toucher de soie).
    MiningLoot,
    Bow,
    /// L'arbalete dokyu.
    Crossbow,
    /// La lance de jet yari (le trident de Minecraft).
    Trident,
    FishingRod,
    /// Le tetsubo (la masse de Minecraft).
    Mace,
    /// Les hoko (les lances de Minecraft) et la naginata.
    Spear,
    /// Tout ce qui s'use.
    Durable,
    /// Tout ce qui s'use ou se porte (Malediction de disparition).
    Vanishable,
    /// Ce qui se porte (Malediction du lien).
    Wearable,
}

pub struct Def {
    pub name: &'static str,
    pub max: u8,
    pub kind: Kind,
    /// Poids au tirage : plus il est grand, plus l'autel le propose souvent.
    pub weight: u32,
    /// Prix minimal et maximal du niveau 1, et ce que chaque niveau ajoute (les « dynamic costs »).
    pub min: (u32, u32),
    pub max_cost: (u32, u32),
    /// Multiplicateur du prix a l'enclume (divise par deux depuis un makimono).
    pub anvil: u32,
    /// Tresor : jamais propose par l'autel (makimono trouves, peche, commerce).
    pub treasure: bool,
    pub curse: bool,
}

const fn d(name: &'static str, max: u8, kind: Kind, weight: u32, min: (u32, u32), max_cost: (u32, u32), anvil: u32) -> Def {
    Def { name, max, kind, weight, min, max_cost, anvil, treasure: false, curse: false }
}

const fn t(def: Def) -> Def {
    Def { treasure: true, ..def }
}

const fn c(def: Def) -> Def {
    Def { treasure: true, curse: true, ..def }
}

pub const DEFS: [Def; COUNT as usize] = [
    d("Tranchant", 5, Kind::Sharp, 10, (1, 11), (21, 11), 1),
    d("Recul", 2, Kind::Sword, 5, (5, 20), (55, 20), 2),
    d("Butin", 3, Kind::Sword, 2, (15, 9), (65, 9), 4),
    d("Efficacité", 5, Kind::Mining, 10, (1, 10), (51, 10), 1),
    d("Solidité", 3, Kind::Durable, 5, (5, 8), (55, 8), 2),
    d("Fortune", 3, Kind::MiningLoot, 2, (15, 9), (65, 9), 4),
    d("Toucher de soie", 1, Kind::MiningLoot, 1, (15, 0), (65, 0), 8),
    d("Protection", 4, Kind::Armor, 10, (1, 11), (12, 11), 1),
    d("Chute amortie", 4, Kind::Feet, 5, (5, 6), (11, 6), 2),
    d("Épines", 3, Kind::Chest, 1, (10, 20), (60, 20), 8),
    d("Puissance", 5, Kind::Bow, 10, (1, 10), (16, 10), 1),
    d("Fauchage", 3, Kind::Sweep, 2, (5, 9), (20, 9), 4),
    d("Infinité", 1, Kind::Bow, 1, (20, 0), (50, 0), 8),
    t(d("Raccommodage", 1, Kind::Durable, 2, (0, 25), (50, 25), 4)),
    d("Apnée", 3, Kind::Head, 2, (10, 10), (40, 10), 4),
    d("Protection contre le feu", 4, Kind::Armor, 5, (10, 8), (18, 8), 2),
    d("Protection contre les explosions", 4, Kind::Armor, 2, (5, 8), (13, 8), 4),
    d("Protection contre les projectiles", 4, Kind::Armor, 5, (3, 6), (9, 6), 2),
    d("Affinité aquatique", 1, Kind::Head, 2, (1, 0), (41, 0), 4),
    d("Agilité aquatique", 3, Kind::Feet, 2, (10, 10), (25, 10), 4),
    t(d("Semelle givrante", 2, Kind::Feet, 2, (10, 10), (25, 10), 4)),
    c(d("Malédiction du lien", 1, Kind::Wearable, 1, (25, 0), (50, 0), 8)),
    t(d("Agilité des âmes", 3, Kind::Feet, 1, (10, 10), (25, 10), 8)),
    t(d("Furtivité", 3, Kind::Legs, 1, (25, 25), (75, 25), 8)),
    d("Châtiment", 5, Kind::Weapon, 5, (5, 8), (25, 8), 2),
    d("Fléau des arthropodes", 5, Kind::Weapon, 5, (5, 8), (25, 8), 2),
    d("Aura de feu", 2, Kind::FireWeapon, 2, (10, 20), (60, 20), 4),
    d("Frappe", 2, Kind::Bow, 2, (12, 20), (37, 20), 4),
    d("Flamme", 1, Kind::Bow, 2, (20, 0), (50, 0), 4),
    d("Chance de la mer", 3, Kind::FishingRod, 2, (15, 9), (65, 9), 4),
    d("Appât", 3, Kind::FishingRod, 2, (15, 9), (65, 9), 4),
    d("Loyauté", 3, Kind::Trident, 5, (12, 7), (50, 0), 1),
    d("Empalement", 5, Kind::Trident, 2, (1, 8), (21, 8), 4),
    d("Impulsion", 3, Kind::Trident, 2, (17, 7), (50, 0), 4),
    d("Canalisation", 1, Kind::Trident, 1, (25, 0), (50, 0), 8),
    d("Tir multiple", 1, Kind::Crossbow, 2, (20, 0), (50, 0), 4),
    d("Charge rapide", 3, Kind::Crossbow, 5, (12, 20), (50, 0), 2),
    d("Perforation", 4, Kind::Crossbow, 10, (1, 10), (50, 0), 1),
    d("Densité", 5, Kind::Mace, 5, (5, 8), (25, 8), 2),
    d("Brèche", 4, Kind::Mace, 2, (15, 9), (65, 9), 4),
    t(d("Rafale", 3, Kind::Mace, 2, (15, 9), (65, 9), 4)),
    c(d("Malédiction de disparition", 1, Kind::Vanishable, 1, (25, 0), (50, 0), 8)),
    d("Élan", 3, Kind::Spear, 5, (5, 8), (25, 8), 2),
];

impl Ench {
    pub const NONE: Ench = Ench(0, 0);

    /// Aucun enchantement (les passages a l'enclume ne comptent pas).
    pub fn is_empty(self) -> bool {
        self.0 == 0 && self.1 & !(15u128 << WORK_SHIFT) == 0
    }

    /// Niveau de l'enchantement `e` (0 : absent).
    pub fn level(self, e: u8) -> u8 {
        if e < FIRST {
            ((self.0 >> (4 * e as u32)) & 15) as u8
        } else if e < COUNT {
            ((self.1 >> (4 * (e - FIRST) as u32)) & 15) as u8
        } else {
            0
        }
    }

    pub fn with(self, e: u8, level: u8) -> Ench {
        let l = level.min(15);
        if e < FIRST {
            let shift = 4 * e as u32;
            Ench((self.0 & !(15 << shift)) | ((l as u64) << shift), self.1)
        } else if e < COUNT {
            let shift = 4 * (e - FIRST) as u32;
            Ench(self.0, (self.1 & !(15 << shift)) | ((l as u128) << shift))
        } else {
            self
        }
    }

    /// Les enchantements presents : (enchantement, niveau).
    pub fn list(self) -> Vec<(u8, u8)> {
        (0..COUNT).filter_map(|e| Some((e, self.level(e))).filter(|p| p.1 > 0)).collect()
    }

    /// Les passages a l'enclume : la suivante coute 2^n - 1 niveaux de plus.
    pub fn work(self) -> u8 {
        (self.1 >> WORK_SHIFT) as u8 & 15
    }

    pub fn with_work(self, n: u8) -> Ench {
        Ench(self.0, (self.1 & !(15u128 << WORK_SHIFT)) | ((n.min(15) as u128) << WORK_SHIFT))
    }

    /// Le prix de reparation que portent ces passages (AnvilMenu : 0, 1, 3, 7, 15...).
    pub fn repair_cost(self) -> u32 {
        (1u32 << self.work()) - 1
    }

    /// Les seules maledictions.
    pub fn curses(self) -> Ench {
        let mut out = Ench::NONE;
        for (e, l) in self.list() {
            if DEFS[e as usize].curse {
                out = out.with(e, l);
            }
        }
        out
    }
}

/// Chiffres romains des niveaux.
pub fn roman(level: u8) -> &'static str {
    ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"].get(level as usize).copied().unwrap_or("X+")
}

/// Ce que fait un enchantement, en une ligne (les « Enchantment Descriptions » de Minecraft, pour les extensions).
pub fn desc(e: u8) -> &'static str {
    const DESC: [&str; COUNT as usize] = [
        "Augmente les dégâts au corps à corps.",
        "Repousse plus loin la cible frappée.",
        "Les créatures tuées laissent plus de butin.",
        "Mine plus vite.",
        "L'objet s'use moins vite.",
        "Certains blocs donnent plus de ressources.",
        "Les blocs minés tombent tels quels.",
        "Réduit la plupart des dégâts subis.",
        "Réduit les dégâts de chute.",
        "Blesse ceux qui vous frappent.",
        "Les flèches font plus de dégâts.",
        "Le coup balayé blesse davantage les cibles voisines.",
        "Tire sans consommer de flèche (il en faut une).",
        "L'expérience ramassée répare l'objet.",
        "Respire plus longtemps sous l'eau.",
        "Réduit les dégâts du feu et de la lave.",
        "Réduit les dégâts des explosions.",
        "Réduit les dégâts des projectiles.",
        "Mine à vitesse normale sous l'eau.",
        "Se déplace plus vite dans l'eau.",
        "Gèle l'eau sous les pas.",
        "Une fois portée, la pièce ne s'enlève plus.",
        "Plus rapide sur le sable et la terre des âmes.",
        "Plus rapide accroupi.",
        "Plus de dégâts aux morts-vivants.",
        "Plus de dégâts aux araignées et aux insectes, qu'il ralentit.",
        "Enflamme la cible frappée.",
        "Les flèches repoussent plus loin.",
        "Les flèches enflamment leur cible.",
        "Pêche de meilleurs trésors.",
        "Le poisson mord plus vite.",
        "Le trident revient après avoir été lancé.",
        "Le trident blesse davantage dans l'eau et sous la pluie.",
        "Lancé dans l'eau ou sous la pluie, le trident vous emporte.",
        "Le trident lancé appelle la foudre pendant l'orage.",
        "Tire trois flèches à la fois.",
        "Arme l'arbalète plus vite.",
        "Les flèches traversent plusieurs cibles.",
        "Plus de dégâts selon la hauteur de la chute.",
        "Le coup perce une partie de l'armure.",
        "Un coup en tombant relance vers le haut.",
        "L'objet disparaît à la mort.",
        "La lance projette en avant à l'attaque.",
    ];
    DESC.get(e as usize).copied().unwrap_or("")
}

/// « Tranchant III » ; un enchantement a un seul niveau se nomme sans chiffre.
pub fn label(e: u8, level: u8) -> String {
    let d = &DEFS[e as usize];
    if d.max == 1 {
        d.name.to_string()
    } else {
        format!("{} {}", d.name, roman(level))
    }
}

/// Deux enchantements qui ne vont pas ensemble sur un meme objet (les « exclusive sets » de Minecraft).
pub fn clash(a: u8, b: u8) -> bool {
    if a == b {
        return false;
    }
    let sets: [&[u8]; 6] = [
        &[PROTECTION, FIRE_PROTECTION, BLAST_PROTECTION, PROJECTILE_PROTECTION],
        &[SHARPNESS, SMITE, BANE_OF_ARTHROPODS, IMPALING, DENSITY, BREACH],
        &[DEPTH_STRIDER, FROST_WALKER],
        &[FORTUNE, SILK_TOUCH],
        &[INFINITY, MENDING],
        &[MULTISHOT, PIERCING],
    ];
    let riptide = (a == RIPTIDE && matches!(b, LOYALTY | CHANNELING)) || (b == RIPTIDE && matches!(a, LOYALTY | CHANNELING));
    riptide || sets.iter().any(|s| s.contains(&a) && s.contains(&b))
}

/// A quelle piece d'armure correspond l'objet : 0 tete, 1 torse, 2 jambes, 3 pieds.
fn armor_slot(id: Id) -> Option<u8> {
    items::armor(id).map(|a| a.0).or_else(|| crate::usa::habits::habit(id).map(|h| h.0))
}

/// Les lames et les hoko (les armes de melee de Minecraft) : katana, tanto, naginata, hoko.
fn sword(id: Id) -> bool {
    matches!(items::tool(id), Some((items::SWORD, _))) || matches!(id, items::TANTO | items::NAGINATA) || items::hoko(id).is_some()
}

fn axe(id: Id) -> bool {
    matches!(items::tool(id), Some((items::AXE, _)))
}

fn mining(id: Id) -> bool {
    items::tool(id).is_some_and(|(k, _)| k != items::SWORD)
}

/// L'enchantement `e` se pose-t-il sur l'objet `id` (par l'enclume ou un makimono) ? Un makimono accepte tout.
pub fn fits(e: u8, id: Id) -> bool {
    if e >= COUNT {
        return false;
    }
    if id == items::MAKIMONO || id == items::BOOK {
        return true;
    }
    let durable = items::max_dur(id) > 0;
    match DEFS[e as usize].kind {
        Kind::Armor | Kind::Chest => armor_slot(id).is_some(),
        Kind::Head => armor_slot(id) == Some(items::HEAD),
        Kind::Legs => armor_slot(id) == Some(items::LEGS),
        Kind::Feet => armor_slot(id) == Some(items::FEET),
        Kind::Sharp => sword(id) || axe(id),
        Kind::Weapon => sword(id) || axe(id) || id == items::TETSUBO,
        Kind::Sword => sword(id),
        Kind::Sweep => matches!(items::tool(id), Some((items::SWORD, _))) || id == items::NAGINATA,
        Kind::FireWeapon => sword(id) || id == items::TETSUBO,
        Kind::Mining => mining(id) || id == items::SHEARS,
        Kind::MiningLoot => mining(id),
        Kind::Bow => id == items::YUMI,
        Kind::Crossbow => id == items::DOKYU,
        Kind::Trident => id == items::YARI,
        Kind::FishingRod => id == items::FISHING_ROD,
        Kind::Mace => id == items::TETSUBO,
        Kind::Spear => id == items::NAGINATA || items::hoko(id).is_some(),
        Kind::Durable => durable,
        Kind::Vanishable => durable || items::wear_slot(id).is_some(),
        Kind::Wearable => items::wear_slot(id).is_some(),
    }
}

/// L'autel propose-t-il `e` pour `id` (les « primary items ») ? Le livre prend tout ce qui n'est pas tresor.
pub fn primary(e: u8, id: Id) -> bool {
    let def = &DEFS[e as usize];
    if def.treasure {
        return false;
    }
    if id == items::BOOK {
        return true;
    }
    match def.kind {
        Kind::Chest => armor_slot(id) == Some(items::BODY),
        Kind::Mining => mining(id),
        _ => fits(e, id),
    }
}

/// L'enchantabilite (Item.getEnchantmentValue) : bois 15, pierre 5, fer 14, diamant 10, tamahagane 15, akagane 13,
/// or 22 ; armures de cuir 15, de bambou 12, de fer 9, d'or 25, de diamant 10, de tamahagane 15, d'akagane 8, de mailles 12 ; arc, yari, canne
/// a peche et livre 1 ; tetsubo 15. 0 : l'autel n'en veut pas (bouclier, cisailles, briquet...).
pub fn enchantability(id: Id) -> u32 {
    if let Some((_, tier)) = items::armor(id) {
        return [15, 12, 9, 25, 10, 15, 8, 9, 12].get(tier as usize).copied().unwrap_or(0);
    }
    if let Some((_, tier)) = items::tool(id).or_else(|| items::hoko(id).map(|t| (0, t))) {
        return [15, 5, 14, 10, 15, 13, 22].get(tier as usize).copied().unwrap_or(0);
    }
    match id {
        _ if crate::usa::habits::habit(id).is_some() => 15,
        items::TANTO | items::NAGINATA => 14,
        items::TETSUBO => 15,
        items::YUMI | items::DOKYU | items::YARI | items::FISHING_ROD | items::BOOK => 1,
        _ => 0,
    }
}

/// Un objet peut-il passer par l'autel ?
pub fn enchantable(id: Id) -> bool {
    enchantability(id) > 0 && (0..COUNT).any(|e| primary(e, id))
}

/// Le prix minimal et maximal du niveau `level` de `e`.
pub fn min_cost(e: u8, level: u8) -> u32 {
    let (b, p) = DEFS[e as usize].min;
    b + p * (level.max(1) as u32 - 1)
}

pub fn max_cost(e: u8, level: u8) -> u32 {
    let (b, p) = DEFS[e as usize].max_cost;
    b + p * (level.max(1) as u32 - 1)
}

/// Points d'experience qu'il faut pour passer du niveau `level` au suivant.
pub fn to_next(level: u32) -> u32 {
    match level {
        0..=15 => 2 * level + 7,
        16..=30 => 5 * level - 38,
        _ => 9 * level - 158,
    }
}

/// Niveau atteint avec `points` d'experience, et part du niveau suivant deja acquise (0 a 1).
pub fn level_of(points: u32) -> (u32, f32) {
    let (mut level, mut left) = (0, points);
    while left >= to_next(level) {
        left -= to_next(level);
        level += 1;
    }
    (level, left as f32 / to_next(level) as f32)
}

/// Points d'experience qu'il faut en tout pour atteindre le niveau `level`.
pub fn points_for(level: u32) -> u32 {
    (0..level).map(to_next).sum()
}

/// Petit generateur de nombres, pour que l'autel propose la meme chose tant qu'on n'a rien enchante.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as u32
    }
    /// De 0 a n - 1.
    fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            self.next() % n
        }
    }
    fn float(&mut self) -> f32 {
        (self.next() >> 7) as f32 / (1u32 << 24) as f32
    }
}

/// Une offre de l'autel : son prix en niveaux, les enchantements qu'elle pose, et celui qu'elle montre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Offer {
    pub cost: u8,
    pub ench: Ench,
    pub shown: (u8, u8),
}

/// Un enchantement tire au hasard, tresors et maledictions compris, a un niveau au hasard (la fonction de
/// butin « enchant_randomly » des makimono trouves dans les coffres).
pub fn random_any(seed: u64) -> Ench {
    let mut rng = Rng(seed ^ 0xA076_1D64_78BD_642F);
    let pool: Vec<u8> = (0..COUNT).collect();
    let e = pool[rng.below(pool.len() as u32) as usize];
    Ench::NONE.with(e, 1 + rng.below(DEFS[e as usize].max as u32) as u8)
}

/// Enchante `id` comme la fonction de butin « enchant_with_levels » (tresors compris) : la peche, au
/// niveau 30.
pub fn with_levels(id: Id, levels: u32, seed: u64) -> Ench {
    with_levels_from(id, levels, seed, true)
}

/// G28 : la meme chose, tresors compris ou non (la fonction d'objet « enchant_with_levels »).
pub fn with_levels_from(id: Id, levels: u32, seed: u64, treasure: bool) -> Ench {
    let mut rng = Rng(seed ^ 0xE703_7ED1_A0B4_28DB);
    select(&mut rng, id, levels, treasure).into_iter().fold(Ench::NONE, |acc, (e, l)| acc.with(e, l))
}

/// Un tresor (qui ne sort jamais de l'autel) : le Raccommodage, la Semelle de givre, les maledictions...
pub fn is_treasure(e: u8) -> bool {
    DEFS.get(e as usize).is_some_and(|d| d.treasure)
}

/// Enchante `id` comme un villageois l'objet qu'il vend (EnchantmentHelper.enchantItem, sans tresor) a `levels`
/// niveaux (5 a 19).
pub fn traded(id: Id, levels: u32, seed: u64) -> Ench {
    let mut rng = Rng(seed ^ 0x3C6E_F372_FE94_F82B);
    select(&mut rng, id, levels, false).into_iter().fold(Ench::NONE, |acc, (e, l)| acc.with(e, l))
}

/// L'enchantement d'un makimono de shoshi (l'etiquette « tradeable » : tout sauf l'Agilite des ames, le Pas
/// furtif et la Rafale ; l'arbalete n'existe pas encore), a un niveau au hasard.
pub fn tradeable_book(seed: u64) -> (u8, u8) {
    let mut rng = Rng(seed ^ 0xA54F_F53A_5F1D_36F1);
    let pool: Vec<u8> = (0..COUNT).filter(|e| !matches!(*e, SOUL_SPEED | SWIFT_SNEAK | WIND_BURST) && DEFS[*e as usize].kind != Kind::Crossbow).collect();
    let e = pool[rng.below(pool.len() as u32) as usize];
    (e, 1 + rng.below(DEFS[e as usize].max as u32) as u8)
}

/// Le tirage de l'autel pour un prix donne (EnchantmentHelper.selectEnchantment) ; `treasure` : les
/// tresors aussi (butins).
fn select(rng: &mut Rng, id: Id, cost: u32, treasure: bool) -> Vec<(u8, u8)> {
    let ench = enchantability(id);
    if ench == 0 {
        return Vec::new();
    }
    let mut level = cost + 1 + rng.below(ench / 4 + 1) + rng.below(ench / 4 + 1);
    let f = (rng.float() + rng.float() - 1.0) * 0.15;
    level = ((level as f32 + level as f32 * f).round() as u32).max(1);
    // Pour chaque enchantement, le plus haut niveau dont la fourchette de prix contient ce niveau.
    let mut avail: Vec<(u8, u8)> = (0..COUNT)
        .filter(|e| primary(*e, id) || (treasure && DEFS[*e as usize].treasure && fits(*e, id) && (id == items::BOOK || id == items::MAKIMONO || items::max_dur(id) > 0)))
        .filter_map(|e| (1..=DEFS[e as usize].max).rev().find(|l| level >= min_cost(e, *l) && level <= max_cost(e, *l)).map(|l| (e, l)))
        .collect();
    let mut out: Vec<(u8, u8)> = Vec::new();
    let pick = |rng: &mut Rng, avail: &[(u8, u8)]| -> Option<(u8, u8)> {
        let total: u32 = avail.iter().map(|(e, _)| DEFS[*e as usize].weight).sum();
        let mut r = rng.below(total);
        avail.iter().copied().find(|(e, _)| {
            let w = DEFS[*e as usize].weight;
            if r < w {
                true
            } else {
                r -= w;
                false
            }
        })
    };
    if avail.is_empty() {
        return out;
    }
    if let Some(first) = pick(rng, &avail) {
        out.push(first);
    }
    while rng.below(50) <= level {
        if let Some(&(last, _)) = out.last() {
            avail.retain(|(e, _)| *e != last && !clash(*e, last));
        }
        if avail.is_empty() {
            break;
        }
        if let Some(next) = pick(rng, &avail) {
            out.push(next);
        }
        level /= 2;
    }
    out
}

/// Les trois offres de l'autel pour l'objet `id`, entoure de `shelves` bibliotheques (15 au plus comptent).
/// `seed` change a chaque enchantement pose par le joueur. Une offre trop faible pour son rang n'est pas faite.
pub fn offers(id: Id, shelves: u8, seed: u64) -> Vec<Offer> {
    if !enchantable(id) {
        return Vec::new();
    }
    let b = shelves.min(15) as u32;
    let mut rng = Rng(seed ^ 0x9E37_79B9_7F4A_7C15);
    // Les prix (EnchantmentHelper.getEnchantmentCost).
    let costs: Vec<u32> = (0..3u32)
        .map(|slot| {
            let j = rng.below(8) + 1 + (b >> 1) + rng.below(b + 1);
            let cost = match slot {
                0 => (j / 3).max(1),
                1 => j * 2 / 3 + 1,
                _ => j.max(b * 2),
            };
            if cost < slot + 1 {
                0
            } else {
                cost
            }
        })
        .collect();
    let mut out = Vec::new();
    for (slot, cost) in costs.into_iter().enumerate() {
        if cost == 0 {
            continue;
        }
        let mut r = Rng(seed.wrapping_add(slot as u64).wrapping_mul(0x2545_F491_4F6C_DD1D) ^ id as u64);
        let mut list = select(&mut r, id, cost, false);
        // Un livre ne recoit pas tout : un enchantement de moins s'il en tire plusieurs.
        if id == items::BOOK && list.len() > 1 {
            let k = r.below(list.len() as u32) as usize;
            list.remove(k);
        }
        let Some(&shown) = list.get(r.below(list.len().max(1) as u32) as usize) else { continue };
        let ench = list.iter().fold(Ench::NONE, |acc, (e, l)| acc.with(*e, *l));
        out.push(Offer { cost: cost as u8, ench, shown });
    }
    out
}

/// Ce que donne l'enclume (AnvilMenu.createResult) : l'objet obtenu, son prix en niveaux, et combien de
/// l'objet de droite il consomme. `creative` : tout passe, et rien n'est trop cher.
pub struct Forged {
    pub out: items::Stack,
    pub cost: u32,
    pub used: u8,
}

pub fn anvil(left: Option<items::Stack>, right: Option<items::Stack>, creative: bool) -> Option<Forged> {
    anvil_named(left, right, creative, None)
}

/// L'enclume, avec le nom du champ (`rename` : la cle du nom a donner, 0 pour l'effacer, None s'il ne change pas ;
/// voir `nafuda::rename`). Renommer coute un niveau de plus ; renommer seulement ne coute jamais plus de 39 niveaux
/// et ne compte pas comme un passage (AnvilMenu.createResult).
pub fn anvil_named(left: Option<items::Stack>, right: Option<items::Stack>, creative: bool, rename: Option<u64>) -> Option<Forged> {
    let left = left?;
    let mut out = left;
    let max = items::max_dur(left.id);
    let mut cost: u32 = 0;
    let mut used = 1u8;
    let base = left.ench.repair_cost() + right.map_or(0, |r| r.ench.repair_cost());
    // X13 : le necessaire de soudure repare n'importe quelle lame, a moitie prix.
    let soude = right.is_some_and(|r| r.id == crate::apport::SOUDURE) && items::lame(left.id);
    if let Some(right) = right {
    let book = right.id == items::MAKIMONO && !right.ench.is_empty();
    if max > 0 && (items::repair_item(left.id).is_some_and(|need| crate::craft::fits(need, right.id)) || soude) {
        // Reparer avec sa matiere : un quart de l'usure maximale par unite.
        let mut fix = (max - left.dur).min(max / 4);
        if fix == 0 {
            return None;
        }
        let mut m = 0;
        while fix > 0 && m < right.n {
            out.dur += fix;
            cost += 1;
            m += 1;
            fix = (max - out.dur).min(max / 4);
        }
        used = m;
    } else {
        if !book && (left.id != right.id || (max == 0 && left.id != items::MAKIMONO)) {
            return None;
        }
        if max > 0 && !book {
            // Deux objets pareils : leur usure s'ajoute, plus 12 % de l'usure maximale.
            let sum = left.dur as u32 + right.dur as u32 + max as u32 * 12 / 100;
            let dur = sum.min(max as u32) as u16;
            if dur > out.dur {
                out.dur = dur;
                cost += 2;
            }
        }
        let (mut fitted, mut refused) = (false, false);
        for (e, l2) in right.ench.list() {
            let l1 = out.ench.level(e);
            let mut lvl = if l1 == l2 { l2 + 1 } else { l1.max(l2) };
            let mut ok = fits(e, left.id) || creative || left.id == items::MAKIMONO;
            for (o, _) in out.ench.list() {
                if o != e && clash(o, e) {
                    ok = false;
                    cost += 1;
                }
            }
            if !ok {
                refused = true;
                continue;
            }
            fitted = true;
            lvl = lvl.min(DEFS[e as usize].max);
            out.ench = out.ench.with(e, lvl);
            let mut k = DEFS[e as usize].anvil;
            if book {
                k = (k / 2).max(1);
            }
            cost += k * lvl as u32;
            if left.n > 1 {
                cost = 40;
            }
        }
        if refused && !fitted {
            return None;
        }
    }
    }
    // Le nom : un niveau de plus s'il change.
    let naming = match rename {
        Some(k) if k != left.name => {
            out.name = k;
            1
        }
        _ => 0,
    };
    cost += naming;
    if cost == 0 {
        return None;
    }
    let only_naming = naming == cost;
    let mut total = if soude { (base + cost).div_ceil(2) } else { base + cost };
    if only_naming {
        total = total.min(39);
        used = 0;
    }
    if total >= 40 && !creative {
        return None;
    }
    if !only_naming {
        let work = left.ench.work().max(right.map_or(0, |r| r.ench.work()));
        out.ench = out.ench.with_work(work + 1);
    }
    Some(Forged { out, cost: total, used })
}

/// Ce que rend la meule toishi pour un ou deux objets (GrindstoneMenu) : les enchantements s'en vont (pas
/// les maledictions), deux objets pareils se reunissent (+ 5 % d'usure), et les passages a l'enclume
/// s'effacent. Renvoie l'objet et l'experience qu'elle rend.
pub fn grind(top: Option<items::Stack>, bottom: Option<items::Stack>) -> Option<(items::Stack, u32)> {
    let (a, b) = match (top, bottom) {
        (Some(a), Some(b)) => (a, Some(b)),
        (Some(a), None) | (None, Some(a)) => (a, None),
        (None, None) => return None,
    };
    let mut out = a;
    if let Some(b) = b {
        let max = items::max_dur(a.id);
        if a.id != b.id || max == 0 || a.n > 1 || b.n > 1 {
            return None;
        }
        out.dur = (a.dur as u32 + b.dur as u32 + max as u32 * 5 / 100).min(max as u32) as u16;
        // Les maledictions des deux restent.
        let mut curses = a.ench.curses();
        for (e, l) in b.ench.curses().list() {
            curses = curses.with(e, curses.level(e).max(l));
        }
        out.ench = curses;
    } else {
        if a.ench.is_empty() {
            return None;
        }
        out.ench = a.ench.curses();
    }
    // Il ne reste que des maledictions : les passages a l'enclume se recomptent sur elles seules.
    let n = out.ench.list().len() as u8;
    out.ench = out.ench.with_work(n);
    if out.id == items::MAKIMONO && out.ench.is_empty() {
        out = items::Stack::new(items::BOOK, 1);
    }
    let xp_of = |s: Option<items::Stack>| s.map_or(0, |s| s.ench.list().iter().filter(|(e, _)| !DEFS[*e as usize].curse).map(|(e, l)| min_cost(*e, *l)).sum::<u32>());
    let xp = xp_of(top) + xp_of(bottom);
    Some((out, xp))
}

/// L'experience que rend la meule pour `points` (la moitie arrondie au-dessus, plus un tirage de cette moitie).
pub fn grind_xp(points: u32, roll: f64) -> u32 {
    if points == 0 {
        return 0;
    }
    let j = points.div_ceil(2);
    j + (roll * j as f64) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Stack;

    #[test]
    fn levels_are_packed_and_listed() {
        let e = Ench::NONE.with(SHARPNESS, 3).with(UNBREAKING, 2).with(LUNGE, 3).with(SMITE, 5);
        assert_eq!((e.level(SHARPNESS), e.level(UNBREAKING), e.level(LOOTING), e.level(LUNGE), e.level(SMITE)), (3, 2, 0, 3, 5));
        assert_eq!(e.list(), vec![(SHARPNESS, 3), (UNBREAKING, 2), (SMITE, 5), (LUNGE, 3)]);
        assert_eq!(e.with(SHARPNESS, 0).list(), vec![(UNBREAKING, 2), (SMITE, 5), (LUNGE, 3)]);
        let w = Ench::NONE.with_work(3);
        assert!(w.is_empty() && w.work() == 3 && w.repair_cost() == 7);
        assert_eq!(label(SHARPNESS, 3), "Tranchant III");
        assert_eq!(label(SILK_TOUCH, 1), "Toucher de soie");
        assert_eq!(DEFS.len(), 43);
    }

    #[test]
    fn enchanted_stacks_are_saved_and_old_ones_still_read() {
        let katana = items::tool_id(items::SWORD, 2);
        let mut st = Stack::new(katana, 1);
        st.ench = Ench::NONE.with(SHARPNESS, 5).with(LUNGE, 2).with(FIRE_ASPECT, 2).with_work(3);
        let data = bincode::serialize(&st).unwrap();
        assert_eq!(bincode::deserialize::<Stack>(&data).unwrap(), st);
        // Sans les nouveaux enchantements, le format est celui d'avant (quatre champs).
        let mut old = Stack::new(katana, 1);
        old.ench = Ench::NONE.with(SHARPNESS, 3);
        let data = bincode::serialize(&old).unwrap();
        assert_eq!(data.len(), 2 + 1 + 2 + 8);
        assert_eq!(bincode::deserialize::<Stack>(&data).unwrap(), old);
        // Une liste d'objets melee se relit entiere.
        let list = vec![Some(st), None, Some(old), Some(Stack::new(items::COAL, 5))];
        let data = bincode::serialize(&list).unwrap();
        assert_eq!(bincode::deserialize::<Vec<items::Slot>>(&data).unwrap(), list);
    }

    #[test]
    fn enchantments_fit_their_kind_of_item() {
        let (katana, pick, bow) = (items::tool_id(items::SWORD, 2), items::tool_id(items::PICK, 2), items::YUMI);
        assert!(fits(SHARPNESS, katana) && !fits(SHARPNESS, pick) && !fits(EFFICIENCY, katana));
        assert!(fits(FORTUNE, pick) && fits(POWER, bow) && !fits(POWER, katana));
        assert!(fits(FEATHER_FALLING, items::armor_id(3, 2)) && !fits(FEATHER_FALLING, items::armor_id(0, 2)));
        assert!(fits(UNBREAKING, katana) && fits(UNBREAKING, bow));
        assert!(fits(LOYALTY, items::YARI) && fits(DENSITY, items::TETSUBO) && fits(LURE, items::FISHING_ROD) && fits(LUNGE, items::NAGINATA));
        assert!(fits(EFFICIENCY, items::SHEARS) && !primary(EFFICIENCY, items::SHEARS), "les cisailles par l'enclume seulement");
        assert!(fits(THORNS, items::armor_id(0, 2)) && !primary(THORNS, items::armor_id(0, 2)) && primary(THORNS, items::armor_id(1, 2)));
        assert!(!primary(MENDING, katana) && fits(MENDING, katana), "un tresor");
        assert!(!enchantable(items::STICK) && enchantable(katana) && !enchantable(items::SHIELD) && enchantable(items::BOOK));
        assert!(clash(PROTECTION, FIRE_PROTECTION) && clash(SHARPNESS, SMITE) && clash(RIPTIDE, LOYALTY) && !clash(SHARPNESS, LOOTING));
    }

    #[test]
    fn experience_levels_follow_the_curve() {
        assert_eq!((to_next(0), to_next(15), to_next(16), to_next(31)), (7, 37, 42, 121));
        assert_eq!(level_of(0).0, 0);
        assert_eq!(level_of(7), (1, 0.0));
        assert_eq!(points_for(30), 1395);
        assert_eq!(level_of(points_for(30)).0, 30);
    }

    #[test]
    fn the_altar_offers_more_with_shelves_and_stays_put() {
        let katana = items::tool_id(items::SWORD, 2);
        let poor = offers(katana, 0, 42);
        let rich = offers(katana, 15, 42);
        assert_eq!(rich.len(), 3);
        assert_eq!(poor, offers(katana, 0, 42), "memes offres tant que rien ne change");
        assert!(poor.iter().all(|o| o.cost <= 8) && rich[2].cost == 30, "{:?} / {}", poor.iter().map(|o| o.cost).collect::<Vec<_>>(), rich[2].cost);
        assert!(poor.iter().chain(&rich).all(|o| !o.ench.is_empty() && o.ench.list().iter().all(|(e, l)| primary(*e, katana) && *l <= DEFS[*e as usize].max)));
        assert!(offers(items::STICK, 15, 1).is_empty());
        // Jamais Fortune et Toucher de soie ensemble ; jamais de tresor.
        let pick = items::tool_id(items::PICK, 3);
        let mut seen = std::collections::HashSet::new();
        for seed in 0..400 {
            for o in offers(pick, 15, seed) {
                assert!(!(o.ench.level(FORTUNE) > 0 && o.ench.level(SILK_TOUCH) > 0));
                assert!(o.ench.level(MENDING) == 0);
                seen.extend(o.ench.list().into_iter().map(|(e, _)| e));
            }
        }
        assert!(seen.contains(&EFFICIENCY) && seen.contains(&FORTUNE) && seen.contains(&SILK_TOUCH) && seen.contains(&UNBREAKING));
        // A 30 niveaux, l'efficacite sort souvent au niveau IV ou V.
        let high = (0..200).flat_map(|s| offers(pick, 15, s)).filter(|o| o.cost == 30).map(|o| o.ench.level(EFFICIENCY)).max().unwrap();
        assert!(high >= 4);
        // Le livre prend tout ce qui n'est pas tresor.
        assert!(!offers(items::BOOK, 15, 3).is_empty());
    }

    #[test]
    fn the_anvil_merges_repairs_and_grows_dearer() {
        let katana = items::tool_id(items::SWORD, 2);
        let max = items::max_dur(katana);
        let mut a = Stack::new(katana, 1);
        a.ench = Ench::NONE.with(SHARPNESS, 2).with(UNBREAKING, 1);
        a.dur = max / 2;
        let mut b = Stack::new(katana, 1);
        b.ench = Ench::NONE.with(SHARPNESS, 2).with(KNOCKBACK, 2).with(EFFICIENCY, 3);
        let f = anvil(Some(a), Some(b), false).unwrap();
        assert_eq!(f.out.ench.list(), vec![(SHARPNESS, 3), (KNOCKBACK, 2), (UNBREAKING, 1)], "l'efficacite ne va pas sur un katana");
        assert_eq!(f.out.dur, max, "l'usure s'ajoute");
        // Prix : reparation 2, Tranchant III (1 x 3), Recul II (2 x 2) ; l'efficacite refusee ne coute rien.
        assert_eq!(f.cost, 2 + 3 + 4);
        assert_eq!(f.out.ench.work(), 1);
        // Chaque passage rend le suivant plus cher : 2^n - 1 de chaque cote.
        let mut book = Stack::new(items::MAKIMONO, 1);
        book.ench = Ench::NONE.with(LOOTING, 3);
        let g = anvil(Some(f.out), Some(book), false).unwrap();
        assert_eq!(g.cost, 1 + (4 / 2) * 3, "Butin III depuis un makimono : la moitie du prix");
        assert_eq!(g.out.ench.work(), 2);
        // La matiere repare d'un quart par unite.
        let mut worn = Stack::new(katana, 1);
        worn.dur = 10;
        let r = anvil(Some(worn), Some(Stack::new(items::IRON_INGOT, 5)), false).unwrap();
        assert_eq!((r.used, r.cost), (4, 4));
        assert_eq!(r.out.dur, (10 + 3 * (max / 4) + (max / 4)).min(max));
        // Trop cher : 40 niveaux et plus.
        let mut heavy = Stack::new(katana, 1);
        heavy.ench = Ench::NONE.with_work(6);
        assert!(anvil(Some(heavy), Some(book), false).is_none());
        assert!(anvil(Some(heavy), Some(book), true).is_some(), "en creatif, rien n'est trop cher");
    }

    #[test]
    fn the_grindstone_strips_all_but_curses() {
        let katana = items::tool_id(items::SWORD, 2);
        let mut a = Stack::new(katana, 1);
        a.ench = Ench::NONE.with(SHARPNESS, 3).with(VANISHING_CURSE, 1).with_work(4);
        let (out, xp) = grind(Some(a), None).unwrap();
        assert_eq!(out.ench.list(), vec![(VANISHING_CURSE, 1)]);
        assert_eq!(out.ench.work(), 1);
        assert_eq!(xp, min_cost(SHARPNESS, 3));
        assert_eq!(grind_xp(23, 0.0), 12);
        let mut book = Stack::new(items::MAKIMONO, 1);
        book.ench = Ench::NONE.with(MENDING, 1);
        assert_eq!(grind(Some(book), None).unwrap().0.id, items::BOOK, "un makimono vide redevient un livre");
        assert!(grind(Some(Stack::new(katana, 1)), None).is_none(), "rien a enlever");
    }
}
