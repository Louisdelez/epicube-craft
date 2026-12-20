//! Generation procedurale du monde. Fonction pure de (dimension, graine, chunk).
//!
//! La surface suit les principes de la generation de Minecraft, transposes au Japon :
//! - le relief vient de bruits superposes (continents, collines, massifs), creuse de rivieres ;
//! - le biome se choisit par la temperature et l'humidite, comme sur une carte climatique ;
//! - le sous-sol est perce de trois familles de grottes (cavernes, tunnels, boyaux) et de ravins,
//!   noyes par endroits (lacs souterrains), avec de la lave tout au fond ;
//! - les minerais se repartissent selon la profondeur, chacun avec son etage de predilection ;
//! - les structures (galeries de mine, geodes) se placent sur une grille de regions, pour etre
//!   identiques quel que soit l'ordre dans lequel les chunks sont engendres.
use crate::blocks::*;
use crate::chunk::{idx, Chunk, H, SEA};

use crate::items::{self, Slot, Stack};
use crate::trees as tr;
pub use crate::pays::Pays;
use crate::util::{fbm2, hash, noise2, noise3, Rng};

/// La version de generation des mondes neufs : 1 le relief en carte de hauteurs, 2 le relief 3D du chikei, 3 les
/// bruits de Minecraft (G14) ; 4 (G50 et suivants) les reglages fins du decor de Minecraft : la geode (`geode`).
pub const GEN: u8 = 4;

/// La graine de la generation, et la version de generation du monde (les mondes gardent la leur).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Seed {
    pub n: u32,
    pub v: u8,
    /// G14 : la graine entiere, sur 64 bits, dont se nourrissent les bruits de la generation 3 (les autres tirages
    /// prennent `n`, ses 32 bits brasses).
    pub full: u64,
    /// G15 : la contree du monde d'un seul biome (rang dans `pays::ALL`).
    pub pays: u8,
    /// Le monde dont c'est la graine, s'il n'est pas du Japon (voir `terre::graine`) : presque tout le generateur ne
    /// recoit qu'une graine.
    pub terre: crate::terre::Terre,
}

impl Seed {
    pub const fn new(n: u32, v: u8) -> Seed {
        Seed { n, v, full: n as u64, pays: 0, terre: crate::terre::JAPON }
    }
    /// G14 : une graine de 64 bits (celle que l'on a saisie), et sa version.
    pub fn new64(full: i64, v: u8) -> Seed {
        Seed { n: crate::seed::fold(full), v, full: full as u64, pays: 0, terre: crate::terre::JAPON }
    }
    /// Une graine de la premiere generation.
    pub const fn v1(n: u32) -> Seed {
        Seed { n, v: 1, full: n as u64, pays: 0, terre: crate::terre::JAPON }
    }
    /// Une graine de la generation des mondes neufs.
    pub const fn current(n: u32) -> Seed {
        Seed { n, v: GEN, full: n as u64, pays: 0, terre: crate::terre::JAPON }
    }
    /// La meme graine, pour ce monde-ci.
    pub const fn de(self, terre: crate::terre::Terre) -> Seed {
        Seed { terre, ..self }
    }
    /// G15 : la meme graine, avec la contree du monde d'un seul biome.
    pub const fn with_pays(self, pays: u8) -> Seed {
        Seed { pays, ..self }
    }
    /// G14 : la generation 3 et ses bruits de Minecraft ?
    pub fn mc(self) -> bool {
        self.gen() >= 3
    }
    /// G14 : les bruits de la generation 3 de cette graine.
    pub fn noises(self) -> std::sync::Arc<crate::bruit::Overworld> {
        crate::bruit::Overworld::of(self.full, self.kind() == crate::sekai::ARCHIPEL)
    }
    pub fn wrapping_add(self, k: u32) -> u32 {
        self.n.wrapping_add(k)
    }
    /// La version de generation (les quatre bits du bas de `v`).
    pub fn gen(self) -> u8 {
        self.v & 15
    }
    /// Le type de monde (les quatre bits du haut de `v`, voir `sekai`) : 0, le monde ordinaire.
    pub fn kind(self) -> u8 {
        self.v >> 4
    }
    /// La meme graine, d'un autre type de monde.
    pub const fn with_kind(self, kind: u8) -> Seed {
        Seed { v: (self.v & 15) | (kind << 4), ..self }
    }
    /// Le relief 3D ?
    pub fn deep(self) -> bool {
        self.gen() >= 2
    }
    /// Un monde tatami (plat) ?
    pub fn flat(self) -> bool {
        crate::sekai::flat_of(self).is_some()
    }
    /// Le niveau de la mer : 120, puis 127 (63 dans Minecraft) depuis la generation 2.
    pub fn sea(self) -> i32 {
        // G15 : le monde des nuages n'a pas de mer.
        if self.kind() == crate::sekai::NUAGES {
            0
        } else if let Some(f) = crate::sekai::flat_of(self).filter(|_| self.gen() >= 4) {
            // G70 : la mer d'un monde tatami de la generation 4, celle de Minecraft (Y −63, ou le dessus de son eau).
            crate::sekai::flat_sea(f)
        } else if self.deep() {
            crate::chikei::SEA
        } else {
            SEA
        }
    }
}

impl From<Seed> for u32 {
    fn from(s: Seed) -> u32 {
        s.n
    }
}

impl std::ops::BitXor<u32> for Seed {
    type Output = u32;
    fn bitxor(self, k: u32) -> u32 {
        self.n ^ k
    }
}

impl std::ops::Add<u32> for Seed {
    type Output = u32;
    fn add(self, k: u32) -> u32 {
        self.n.wrapping_add(k)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Biome {
    /// Plaine de susuki.
    Plains,
    /// Foret de cerisiers.
    Forest,
    /// Dunes.
    Desert,
    /// Pays de neige.
    Snow,
    /// Alpes : roche nue et neiges eternelles.
    Mountain,
    /// Foret de grands cedres.
    Cedar,
    /// Erabliere rouge (momiji).
    Maple,
    Bamboo,
    /// Marais de lotus.
    Swamp,
    /// Terres volcaniques : basalte, sources chaudes, coulees.
    Volcano,
}

impl Biome {
    pub fn name(self) -> &'static str {
        match self {
            Biome::Plains => "Plaine de susuki",
            Biome::Forest => "Forêt de cerisiers",
            Biome::Desert => "Dunes",
            Biome::Snow => "Pays de neige",
            Biome::Mountain => "Alpes",
            Biome::Cedar => "Forêt de cèdres",
            Biome::Maple => "Érablière rouge",
            Biome::Bamboo => "Bambouseraie",
            Biome::Swamp => "Marais de lotus",
            Biome::Volcano => "Terres volcaniques",
        }
    }
}

/// Niveau sous lequel la pierre devient de l'ardoise.
pub const SLATE_Y: i32 = 64;
/// Plafond de Yomi et de ses 128 blocs de haut, quelle que soit la hauteur des chunks.
pub const YOMI_TOP: i32 = 127;
/// Cote d'une region de galeries de mine, en blocs (6 chunks).
const MINE_REGION: i32 = 96;
/// Cote d'une region de geode, en blocs (4 chunks).
const GEODE_REGION: i32 = 64;

fn smoothstep(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Ce qui tombe du ciel quand il pleut, selon le biome et la hauteur : 0 rien (dunes, terres
/// volcaniques), 1 la pluie, 2 la neige (pays de neige, haut des Alpes).
pub fn precipitation(biome: Biome, y: i32) -> u8 {
    match biome {
        Biome::Desert | Biome::Volcano => 0,
        Biome::Snow => 2,
        Biome::Mountain if y >= 196 => 2,
        _ => 1,
    }
}

/// Hauteur du sol et biome d'une colonne de la surface.
pub fn column(seed: Seed, x: i32, z: i32) -> (i32, Biome) {
    if let Some(s) = crate::terre::sol(seed.terre) {
        let (h, p) = (s.colonne)(seed, x, z);
        return (h, p.family());
    }
    if let Some(f) = crate::sekai::flat_of(seed) {
        return (crate::sekai::flat_top(f), f.pays.family());
    }
    if seed.deep() {
        let (h, p) = column_pays(seed, x, z);
        return (h, p.family());
    }
    let (fx, fz) = (x as f64, z as f64);
    let cont = fbm2(fx * 0.004, fz * 0.004, seed.n, 4);
    let hills = fbm2(fx * 0.016, fz * 0.016, seed.wrapping_add(1), 4);
    let mn = fbm2(fx * 0.006, fz * 0.006, seed.wrapping_add(2), 3);
    let m = smoothstep((mn - 0.15) / 0.35);
    // Le niveau de la mer est a 120 ; les massifs montent jusque vers 280.
    let h = 124.0 + cont * 22.0 + hills * 7.0 + m * (62.0 + hills * 26.0);
    let mut h = (h as i32).clamp(72, 300);
    let temp = fbm2(fx * 0.0025, fz * 0.0025, seed.wrapping_add(3), 2);
    let moist = fbm2(fx * 0.003, fz * 0.003, seed.wrapping_add(4), 2);
    let high = m > 0.55 && h > 158;
    // Rivieres : la ou un bruit lent change de signe, le sol s'abaisse sous le niveau de l'eau.
    let river = noise2(fx * 0.0035, fz * 0.0035, seed.wrapping_add(6)).abs();
    if river < 0.045 && h > seed.sea() && h < 150 {
        let k = smoothstep(1.0 - river / 0.045);
        h = (h as f32 + ((seed.sea() - 3) as f32 - h as f32) * k).round() as i32;
    }
    let temperate = (-0.25..=0.22).contains(&temp);
    // Marais : basses terres humides, aplanies au ras de l'eau.
    let swamp = temperate && moist > 0.16 && !high && h > seed.sea() - 2 && h <= seed.sea() + 5;
    if swamp {
        h = seed.sea() + (noise2(fx * 0.09, fz * 0.09, seed.wrapping_add(7)) * 1.7).round() as i32;
    }
    let biome = if high {
        if noise2(fx * 0.005, fz * 0.005, seed.wrapping_add(8)) > 0.25 {
            Biome::Volcano
        } else {
            Biome::Mountain
        }
    } else if swamp {
        Biome::Swamp
    } else if temp > 0.22 {
        if moist > 0.0 {
            Biome::Bamboo
        } else {
            Biome::Desert
        }
    } else if temp < -0.25 {
        Biome::Snow
    } else if moist > 0.24 {
        Biome::Cedar
    } else if moist > 0.03 {
        Biome::Forest
    } else if moist < -0.2 {
        Biome::Maple
    } else {
        Biome::Plains
    };
    (h, biome)
}

/// Hauteur du sol et pays d'une colonne de la surface.
pub fn column_pays(seed: Seed, x: i32, z: i32) -> (i32, Pays) {
    if let Some(s) = crate::terre::sol(seed.terre) {
        return (s.colonne)(seed, x, z);
    }
    if let Some(f) = crate::sekai::flat_of(seed) {
        return (crate::sekai::flat_top(f), f.pays);
    }
    if seed.deep() {
        (crate::chikei::top_at(seed, x, z), natural_pays(seed, x, z))
    } else {
        let (h, b) = column(seed, x, z);
        (h, Pays::of_family(b))
    }
}

/// Le pays d'une colonne : en generation 2, celui de son climat (les terres volcaniques prennent la moitie des pics
/// de pierre) ; en generation 1, le pays type de son biome.
/// G12 : les pays changes par `/remplir_biome` (fillbiome), par cases de 4 x 4 colonnes comme les cellules de biome de
/// Minecraft : (graine, case x, case z) -> numero du pays (`Pays::numero`). Partages par le serveur et le client d'un meme
/// programme ; le client distant les recoit du serveur (`ServerMsg::Biomes`).
static PAYS_SET: std::sync::OnceLock<std::sync::RwLock<std::collections::HashMap<(u32, i32, i32), u32>>> = std::sync::OnceLock::new();
static PAYS_ANY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn pays_set() -> &'static std::sync::RwLock<std::collections::HashMap<(u32, i32, i32), u32>> {
    PAYS_SET.get_or_init(Default::default)
}

/// Change le pays d'une case de 4 x 4 colonnes (None : rendu a la graine).
pub fn set_pays(seed: Seed, cell: (i32, i32), pays: Option<Pays>) {
    let mut m = pays_set().write().unwrap_or_else(|e| e.into_inner());
    match pays.map(Pays::numero) {
        Some(k) => {
            m.insert((seed.n, cell.0, cell.1), k);
        }
        None => {
            m.remove(&(seed.n, cell.0, cell.1));
        }
    }
    PAYS_ANY.store(!m.is_empty(), std::sync::atomic::Ordering::Relaxed);
}

/// Oublie tous les pays changes d'une graine.
pub fn clear_pays(seed: Seed) {
    let mut m = pays_set().write().unwrap_or_else(|e| e.into_inner());
    m.retain(|k, _| k.0 != seed.n);
    PAYS_ANY.store(!m.is_empty(), std::sync::atomic::Ordering::Relaxed);
}

/// Les cases changees d'une graine : (case x, case z, numero du pays).
pub fn pays_cells(seed: Seed) -> Vec<(i32, i32, u32)> {
    let m = pays_set().read().unwrap_or_else(|e| e.into_inner());
    let mut v: Vec<(i32, i32, u32)> = m.iter().filter(|(k, _)| k.0 == seed.n).map(|(k, p)| (k.1, k.2, *p)).collect();
    v.sort();
    v
}

/// Le pays que la graine donne a une colonne, sans tenir compte de `/remplir_biome`.
pub fn pays_at(seed: Seed, x: i32, z: i32) -> Pays {
    if PAYS_ANY.load(std::sync::atomic::Ordering::Relaxed) {
        let m = pays_set().read().unwrap_or_else(|e| e.into_inner());
        if let Some(p) = m.get(&(seed.n, x.div_euclid(4), z.div_euclid(4))).and_then(|k| Pays::du_numero(*k)) {
            return p;
        }
    }
    natural_pays(seed, x, z)
}

/// Le pays que la graine donne a une colonne.
pub fn natural_pays(seed: Seed, x: i32, z: i32) -> Pays {
    if let Some(s) = crate::terre::sol(seed.terre) {
        return (s.colonne)(seed, x, z).1;
    }
    if let Some(f) = crate::sekai::flat_of(seed) {
        return f.pays;
    }
    if seed.kind() == crate::sekai::SEUL_PAYS {
        return crate::pays::ALL.get(seed.pays as usize).copied().unwrap_or(Pays::Plains);
    }
    if !seed.deep() {
        return Pays::of_family(column(seed, x, z).1);
    }
    if seed.mc() {
        return zoomed_pays(seed, x, z);
    }
    let cl = crate::chikei::climate(seed, x, z);
    match crate::pays::pick(cl.c, cl.e, cl.w, cl.t, cl.h) {
        Pays::StonyPeaks if noise2(x as f64 * 0.005, z as f64 * 0.005, seed.wrapping_add(8)) > 0.0 => Pays::Volcano,
        p => p,
    }
}

/// G14 : le pays d'une case de 4 × 4 colonnes (les biomes de Minecraft se lisent au quart), d'apres le climat de
/// son coin ; les terres volcaniques prennent la moitie des pics de pierre (en generations 2 et 3).
pub fn quart_pays(seed: Seed, qx: i32, qz: i32) -> Pays {
    thread_local! {
        static CACHE: std::cell::RefCell<crate::util::TableRapide<(Seed, i32, i32), Pays>> = std::cell::RefCell::new(Default::default());
    }
    if let Some(p) = CACHE.with(|m| m.borrow().get(&(seed, qx, qz)).copied()) {
        return p;
    }
    let (x, z) = (qx * 4, qz * 4);
    let cl = crate::chikei::climate(seed, x, z);
    // G84 : en generation 4, les pics de pierre de Minecraft restent tous pics de pierre.
    // G88 : et le pays est celui de la boite la plus proche du climat (l'arbre R de Minecraft).
    let picked = if seed.gen() >= 4 { crate::kiko::pick(cl.c, cl.e, cl.w, cl.t, cl.h) } else { crate::pays::pick(cl.c, cl.e, cl.w, cl.t, cl.h) };
    let p = match picked {
        Pays::StonyPeaks if seed.gen() < 4 && noise2(x as f64 * 0.005, z as f64 * 0.005, seed.wrapping_add(8)) > 0.0 => Pays::Volcano,
        p => p,
    };
    CACHE.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 1 << 16 {
            m.clear();
        }
        m.insert((seed, qx, qz), p);
    });
    p
}

/// G14 : le pays d'une colonne en generation 3, par le melange des frontieres de Minecraft (BiomeManager) : la
/// colonne, decalee de deux blocs, prend la case de quart la plus proche parmi les quatre qui l'entourent, chaque
/// case ayant son centre remue au hasard de ±0,45 case ; les frontieres s'en trouvent dentelées.
pub fn zoomed_pays(seed: Seed, x: i32, z: i32) -> Pays {
    let (i, k) = (x - 2, z - 2);
    let (qx, qz) = (i >> 2, k >> 2);
    let (fx, fz) = ((i & 3) as f64 / 4.0, (k & 3) as f64 / 4.0);
    let mut best = (f64::MAX, qx, qz);
    for corner in 0..4 {
        let (bx, bz) = (corner & 1, corner >> 1);
        let (cx, cz) = (qx + bx, qz + bz);
        let jit = |salt: u32| ((hash(cx, salt as i32, cz, seed.wrapping_add(0x6D1F)) % 1024) as f64 / 1024.0 - 0.5) * 0.9;
        let (dx, dz) = (fx - bx as f64 + jit(1), fz - bz as f64 + jit(2));
        let d = dx * dx + dz * dz;
        if d < best.0 {
            best = (d, cx, cz);
        }
    }
    quart_pays(seed, best.1, best.2)
}

/// Ce qui tombe du ciel quand il pleut, a ce point de la surface : 0 rien, 1 la pluie, 2 la neige.
pub fn precip_at(seed: Seed, x: i32, y: i32, z: i32) -> u8 {
    if seed.mc() {
        let p = pays_at(seed, x, z);
        return if !p.rains() {
            0
        } else if temperature_at(seed, p, x, y, z) < crate::pays::FREEZING {
            2
        } else {
            1
        };
    }
    if seed.deep() {
        pays_at(seed, x, z).precipitation(y)
    } else {
        precipitation(column(seed, x, z).1, y)
    }
}

/// G14 : la temperature d'un pays a une hauteur (Biome.getHeightAdjustedTemperature) : au-dessus de la cote 80
/// (144 ici), elle baisse de 0,05 tous les 40 blocs, la limite remuee de ±8 blocs par un bruit lent (en generation
/// 3 ; avant, sans le bruit).
pub fn temperature_at(seed: Seed, p: Pays, x: i32, y: i32, z: i32) -> f32 {
    if !seed.mc() || y <= crate::pays::COOLING_Y {
        return p.temperature_at(y);
    }
    let wobble = seed.noises().frost.noise(x as f64 / 8.0, 0.0, z as f64 / 8.0) * 8.0;
    p.temperature() - (wobble as f32 + (y - crate::pays::COOLING_Y) as f32) * 0.05 / 40.0
}

/// Zones ou les grottes peuvent percer la surface.
fn entrance(seed: Seed, x: i32, z: i32) -> bool {
    noise2(x as f64 * 0.03, z as f64 * 0.03, seed.wrapping_add(9)) > 0.5
}

/// Un bois : ce qui y pousse, et a quel point il est serre.
pub struct Wood {
    pub name: &'static str,
    /// Les essais d'arbre pour 10 000 colonnes : les `count` de Minecraft, donnes pour un chunk de 256 colonnes.
    pub tries: u32,
    /// La part des arbres qui portent un nid de mitsubachi, pour mille.
    pub bees: u32,
    /// Les formes d'arbre et leur poids ; `BARE` : l'essai ne donne rien.
    pub mix: &'static [(tr::Forme, u32)],
}

/// Un essai qui ne donne pas d'arbre (les champignons geants et les arbres tombes de Minecraft, a venir).
const BARE: tr::Forme = 255;
/// G82 : un essai de l'erabliere de la generation 4 qui donne un peuplier couche (fallen_poplar_tree), a part des
/// arbres tombes que donnent, une fois sur quatre-vingts, les arbres des autres bois.
const FALLEN_KAEDE: tr::Forme = 254;
/// Le bois le plus serre : la jungle de kusu et ses 50 essais par chunk (51 une fois sur dix).
const DENSEST: u32 = 1957;

/// Le bois de sakura (cherry_grove) : 10 essais par chunk (11 une fois sur dix), un nid sur vingt arbres.
pub static SAKURA_GROVE: Wood = Wood { name: "Bois de sakura", tries: 394, bees: 50, mix: &[(tr::SAKURA, 1)] };
/// La foret melee (forest) : des hinoki, un shirakaba sur cinq, un grand hinoki sur douze.
pub static MIXED_FOREST: Wood = Wood { name: "Forêt mêlée", tries: 394, bees: 2, mix: &[(tr::SHIRAKABA, 200), (tr::GREAT_HINOKI, 80), (tr::HINOKI, 720)] };
/// Le bois de shirakaba (birch_forest), et le vieux bois ou un arbre sur deux est grand (old_growth_birch_forest).
pub static SHIRAKABA_GROVE: Wood = Wood { name: "Bois de shirakaba", tries: 394, bees: 2, mix: &[(tr::SHIRAKABA, 1)] };
pub static OLD_SHIRAKABA_GROVE: Wood = Wood { name: "Vieux bois de shirakaba", tries: 394, bees: 2, mix: &[(tr::TALL_SHIRAKABA, 1), (tr::SHIRAKABA, 1)] };
/// Le bois sombre de keyaki (dark_forest) : 16 essais par chunk, deux keyaki sur trois arbres, et des champignons
/// geants (2,5 % de shiitake, puis 5 % du reste de beni-tengu).
pub static KEYAKI_WOOD: Wood = Wood { name: "Bois sombre de keyaki", tries: 625, bees: 0, mix: &[(tr::HUGE_SHIITAKE, 25), (tr::HUGE_BENITENGU, 49), (tr::KEYAKI, 617), (tr::SHIRAKABA, 62), (tr::GREAT_HINOKI, 25), (tr::HINOKI, 222)] };
/// Le jardin pale de yanagi (pale_garden), au coeur des bois sombres.
pub static YANAGI_GARDEN: Wood = Wood { name: "Jardin pâle de yanagi", tries: 625, bees: 0, mix: &[(tr::YANAGI, 1)] };
/// La foret de sugi (taiga) : un sugi elance sur trois.
pub static SUGI_FOREST: Wood = Wood { name: "Forêt de sugi", tries: 394, bees: 0, mix: &[(tr::SLIM_SUGI, 1), (tr::SUGI, 2)] };
/// La vieille foret de sugi (old_growth_spruce_taiga) : un geant sur trois.
pub static OLD_SUGI_FOREST: Wood = Wood { name: "Vieille forêt de sugi", tries: 394, bees: 0, mix: &[(tr::GIANT_SUGI, 3), (tr::SLIM_SUGI, 2), (tr::SUGI, 4)] };
/// La vieille foret de sugi elances (old_growth_pine_taiga) : trois geants elances sur dix.
pub static OLD_SLIM_FOREST: Wood = Wood { name: "Vieille forêt de sugi élancés", tries: 394, bees: 0, mix: &[(tr::GIANT_SUGI, 26), (tr::GIANT_SLIM_SUGI, 300), (tr::SLIM_SUGI, 225), (tr::SUGI, 449)] };
/// Le pays de neige : la foret de sugi sous la neige (snowy_taiga), et les champs (snowy_plains) ou un sugi se
/// dresse de loin en loin.
pub static SNOWY_SUGI_FOREST: Wood = Wood { name: "Forêt de sugi enneigée", tries: 394, bees: 0, mix: &[(tr::SLIM_SUGI, 1), (tr::SUGI, 2)] };
pub static SNOW_FIELD: Wood = Wood { name: "Champs de neige", tries: 4, bees: 0, mix: &[(tr::SUGI, 1)] };
/// L'erabliere (la foret tachetee de la 26.3, ses peupliers) : 6 essais par chunk, le rouge d'abord, pour le theme.
pub static KAEDE_WOOD: Wood = Wood { name: "Érablière", tries: 234, bees: 0, mix: &[(tr::KAEDE, 300), (tr::KAEDE_ORANGE, 140), (tr::KAEDE_GOLD, 90), (tr::SUGI, 27), (BARE, 120)] };
/// G82 : l'erabliere de la generation 4, aux poids de trees_dappled_forest : 200 peupliers rouges, 240 orange,
/// 90 jaunes (les kaede dores), 27 sugi et 120 peupliers couches.
pub static KAEDE_WOOD4: Wood = Wood { name: "Érablière", tries: 234, bees: 0, mix: &[(tr::KAEDE, 200), (tr::KAEDE_ORANGE, 240), (tr::KAEDE_GOLD, 90), (tr::SUGI, 27), (FALLEN_KAEDE, 120)] };

/// L'erabliere, d'une generation ou de l'autre.
fn kaede_wood(w: &Wood) -> bool {
    std::ptr::eq(w, &KAEDE_WOOD) || std::ptr::eq(w, &KAEDE_WOOD4)
}
/// La plaine (plains) : un arbre tous les vingt chunks, un grand hinoki sur trois.
pub static OPEN_PLAIN: Wood = Wood { name: "Plaine", tries: 2, bees: 50, mix: &[(tr::GREAT_HINOKI, 1), (tr::HINOKI, 2)] };
/// La savane de matsu (savanna), du cote chaud des plaines.
pub static MATSU_SAVANNA: Wood = Wood { name: "Savane de matsu", tries: 43, bees: 0, mix: &[(tr::MATSU, 4), (tr::HINOKI, 1)] };
/// Le marais (swamp) et, du cote chaud, la mangrove de hirugi (mangrove_swamp : 25 essais par chunk).
pub static MARSH: Wood = Wood { name: "Marais", tries: 82, bees: 0, mix: &[(tr::MARSH_HINOKI, 1)] };
pub static HIRUGI_MANGROVE: Wood = Wood { name: "Mangrove de hirugi", tries: 977, bees: 0, mix: &[(tr::TALL_HIRUGI, 85), (tr::HIRUGI, 15)] };
/// La bambouseraie, qui reste claire entre ses bambous : les arbres de la lisiere de jungle (sparse_jungle, 2 essais
/// par chunk, 3 une fois sur dix) plutot que les geants serres de bamboo_jungle ; et, par endroits, la jungle de
/// kusu (jungle) et ses geants.
pub static BAMBOO_GROVE: Wood = Wood { name: "Bambouseraie", tries: 82, bees: 0, mix: &[(tr::GREAT_HINOKI, 100), (tr::KUSU_BUSH, 450), (tr::KUSU, 450)] };
/// G67 : la bambouseraie de Minecraft en generation 4 (trees_bamboo_jungle) : 30 essais par chunk (31 une fois sur dix),
/// un grand hinoki 5 fois sur 100, sinon un buisson de kusu 15 fois sur 100, sinon un kusu geant 70 fois sur 100,
/// sinon un kusu.
pub static BAMBOO_JUNGLE: Wood = Wood { name: "Bambouseraie", tries: 1176, bees: 0, mix: &[(tr::GREAT_HINOKI, 50), (tr::KUSU_BUSH, 143), (tr::GIANT_KUSU, 565), (tr::KUSU, 242)] };
pub static KUSU_JUNGLE: Wood = Wood { name: "Jungle de kusu", tries: DENSEST, bees: 0, mix: &[(tr::GREAT_HINOKI, 100), (tr::KUSU_BUSH, 450), (tr::GIANT_KUSU, 150), (tr::KUSU, 300)] };

/// Le plateau boise de Shigaraki (wooded_badlands) : des hinoki, 5 essais par chunk (6 une fois sur dix).
pub static SHIGARAKI_WOOD: Wood = Wood { name: "Plateau de Shigaraki", tries: 199, bees: 0, mix: &[(tr::HINOKI, 1)] };
/// L'ile des shiitake (mushroom_fields) : un champignon geant par chunk, shiitake ou beni-tengu.
pub static SHIITAKE_ISLAND: Wood = Wood { name: "Île des shiitake", tries: 39, bees: 0, mix: &[(tr::HUGE_SHIITAKE, 1), (tr::HUGE_BENITENGU, 1)] };

/// G14 : les bois que la generation 3 donne en propre a certains pays, aux comptes de Minecraft : la foret fleurie
/// (6 essais par chunk, 7 une fois sur dix), la savane battue des vents (2,1), les collines battues des vents et leurs
/// eboulis (0,1 : des sugi et des hinoki), leur foret (3,1), la prairie (un arbre a ruche un chunk sur cent) et les
/// rives des rivieres (0,1).
pub static FLOWER_FOREST: Wood = Wood { name: "Forêt fleurie", tries: 238, bees: 2, mix: &[(tr::SHIRAKABA, 200), (tr::GREAT_HINOKI, 80), (tr::HINOKI, 720)] };
pub static WINDSWEPT_SAVANNA: Wood = Wood { name: "Savane battue des vents", tries: 82, bees: 0, mix: &[(tr::MATSU, 4), (tr::HINOKI, 1)] };
pub static WINDSWEPT_HILLS: Wood = Wood { name: "Collines battues des vents", tries: 4, bees: 0, mix: &[(tr::SUGI, 2), (tr::HINOKI, 1)] };
pub static WINDSWEPT_FOREST: Wood = Wood { name: "Forêt battue des vents", tries: 121, bees: 0, mix: &[(tr::SUGI, 2), (tr::HINOKI, 1)] };
pub static MEADOW_WOOD: Wood = Wood { name: "Prairie", tries: 1, bees: 1000, mix: &[(tr::HINOKI, 1), (tr::SHIRAKABA, 1)] };
pub static RIVER_BANK: Wood = Wood { name: "Rive", tries: 4, bees: 0, mix: &[(tr::HINOKI, 1)] };

/// Le bois propre a un pays en generation 3 (None : celui de `wood_of`).
fn wood_mc(p: Pays) -> Option<&'static Wood> {
    use Pays::*;
    Some(match p {
        FlowerForest => &FLOWER_FOREST,
        WindsweptSavanna => &WINDSWEPT_SAVANNA,
        WindsweptHills | WindsweptGravellyHills => &WINDSWEPT_HILLS,
        WindsweptForest => &WINDSWEPT_FOREST,
        Meadow => &MEADOW_WOOD,
        River | FrozenRiver => &RIVER_BANK,
        _ => return None,
    })
}

impl Wood {
    /// La forme d'arbre que donne un tirage.
    fn pick(&self, r: u32) -> Option<tr::Forme> {
        let total: u32 = self.mix.iter().map(|m| m.1).sum();
        let mut k = (r / 10000) % total;
        for &(kind, weight) in self.mix {
            if k < weight {
                return (kind != BARE).then_some(kind);
            }
            k -= weight;
        }
        None
    }
}

/// Le bois d'une colonne : chaque biome boise se partage en bois, par grandes taches (deux bruits lents), comme
/// les forets de Minecraft se partagent en biomes voisins.
pub fn wood(seed: Seed, x: i32, z: i32, biome: Biome) -> Option<&'static Wood> {
    // Les bois du Japon ne poussent qu'au Japon.
    if crate::terre::sol(seed.terre).is_some() {
        return None;
    }
    if seed.deep() {
        let p = natural_pays(seed, x, z);
        if seed.gen() >= 4 && p == Pays::BambooJungle {
            return Some(&BAMBOO_JUNGLE);
        }
        if seed.gen() >= 4 && p == Pays::DappledForest {
            return Some(&KAEDE_WOOD4);
        }
        return if seed.mc() { wood_mc(p).or_else(|| wood_of(p)) } else { wood_of(p) };
    }
    let (fx, fz) = (x as f64, z as f64);
    let patch = |k: u32, scale: f64| noise2(fx * scale, fz * scale, seed.wrapping_add(k));
    let warm = || fbm2(fx * 0.0025, fz * 0.0025, seed.wrapping_add(3), 2);
    Some(match biome {
        Biome::Forest => {
            let (dark, grove) = (patch(41, 0.007), patch(40, 0.011));
            // La moitie de la foret est de sakura ; un cinquieme, melee ; un autre, de shirakaba ; le reste, des bois
            // sombres, avec un jardin pale au coeur des plus grands.
            if dark > 0.8 {
                &YANAGI_GARDEN
            } else if dark > 0.5 {
                &KEYAKI_WOOD
            } else if grove < -0.7 {
                &OLD_SHIRAKABA_GROVE
            } else if grove < -0.4 {
                &SHIRAKABA_GROVE
            } else if grove < -0.05 {
                &MIXED_FOREST
            } else {
                &SAKURA_GROVE
            }
        }
        Biome::Cedar => {
            let old = patch(40, 0.011);
            if old > 0.5 {
                &OLD_SUGI_FOREST
            } else if old < -0.5 {
                &OLD_SLIM_FOREST
            } else {
                &SUGI_FOREST
            }
        }
        Biome::Snow => {
            if patch(40, 0.011) > 0.15 {
                &SNOWY_SUGI_FOREST
            } else {
                &SNOW_FIELD
            }
        }
        Biome::Maple => &KAEDE_WOOD,
        Biome::Plains => {
            if warm() > 0.09 {
                &MATSU_SAVANNA
            } else {
                &OPEN_PLAIN
            }
        }
        Biome::Swamp => {
            if mangrove_warmth(seed, x, z) {
                &HIRUGI_MANGROVE
            } else {
                &MARSH
            }
        }
        Biome::Bamboo => {
            if patch(40, 0.011) > 0.2 {
                &KUSU_JUNGLE
            } else {
                &BAMBOO_GROVE
            }
        }
        Biome::Desert | Biome::Mountain | Biome::Volcano => return None,
    })
}

/// Le bois d'un pays de la generation 2 : chaque foret de Minecraft a le sien.
pub fn wood_of(p: Pays) -> Option<&'static Wood> {
    use Pays::*;
    Some(match p {
        Plains | SunflowerPlains | Meadow => &OPEN_PLAIN,
        WoodedBadlands => &SHIGARAKI_WOOD,
        MushroomFields => &SHIITAKE_ISLAND,
        Savanna | SavannaPlateau | WindsweptSavanna => &MATSU_SAVANNA,
        Forest | FlowerForest => &MIXED_FOREST,
        BirchForest => &SHIRAKABA_GROVE,
        OldGrowthBirchForest => &OLD_SHIRAKABA_GROVE,
        DarkForest => &KEYAKI_WOOD,
        PaleGarden => &YANAGI_GARDEN,
        DappledForest => &KAEDE_WOOD,
        CherryGrove => &SAKURA_GROVE,
        Taiga | WindsweptForest => &SUGI_FOREST,
        OldGrowthPineTaiga => &OLD_SLIM_FOREST,
        OldGrowthSpruceTaiga => &OLD_SUGI_FOREST,
        SnowyTaiga | Grove => &SNOWY_SUGI_FOREST,
        SnowyPlains => &SNOW_FIELD,
        Swamp => &MARSH,
        MangroveSwamp => &HIRUGI_MANGROVE,
        Jungle => &KUSU_JUNGLE,
        SparseJungle | BambooJungle => &BAMBOO_GROVE,
        _ => return None,
    })
}

/// Le sol des vieilles forets de sugi (surface des old_growth_*_taiga) : la terre aretsuchi la ou le bruit de
/// surface est haut, l'humus fuyodo au milieu, l'herbe ailleurs. None hors de ces forets.
fn old_growth_floor(seed: Seed, x: i32, z: i32) -> Option<B> {
    let old = wood(seed, x, z, Biome::Cedar).is_some_and(|w| std::ptr::eq(w, &OLD_SUGI_FOREST) || std::ptr::eq(w, &OLD_SLIM_FOREST));
    if !old {
        return None;
    }
    let n = fbm2(x as f64 / 48.0, z as f64 / 48.0, seed.wrapping_add(57), 3);
    Some(if n > 1.75 / 8.25 {
        ARETSUCHI
    } else if n > -0.95 / 8.25 {
        FUYODO
    } else {
        GRASS
    })
}

/// Les marais assez chauds pour la mangrove de hirugi (et sa boue).
/// Le recif d'une colonne sous l'eau : dans les mers chaudes (les climats des savanes et des deserts), a moins de
/// douze blocs de fond, par taches ; la couleur de sa tache.
pub fn reef(seed: Seed, x: i32, z: i32, h: i32, biome: Biome) -> Option<u8> {
    // En generation 2, les recifs d'Okinawa jusqu'a vingt-cinq blocs de fond (les recifs des mers chaudes).
    if seed.deep() {
        if h + 3 > seed.sea() || h + 25 < seed.sea() || natural_pays(seed, x, z) != Pays::WarmOcean {
            return None;
        }
    } else if h + 3 > seed.sea() || h + 12 < seed.sea() || matches!(biome, Biome::Snow | Biome::Swamp | Biome::Volcano) {
        return None;
    }
    let (fx, fz) = (x as f64, z as f64);
    if !seed.deep() && fbm2(fx * 0.0025, fz * 0.0025, seed.wrapping_add(3), 2) <= 0.09 && biome != Biome::Desert {
        return None;
    }
    if noise2(fx * 0.09, fz * 0.09, seed.wrapping_add(92)) < 0.25 {
        return None;
    }
    Some((hash(x.div_euclid(6), 92, z.div_euclid(6), seed.n) % 5) as u8)
}

fn mangrove_warmth(seed: Seed, x: i32, z: i32) -> bool {
    if seed.deep() {
        return natural_pays(seed, x, z) == Pays::MangroveSwamp;
    }
    fbm2(x as f64 * 0.0025, z as f64 * 0.0025, seed.wrapping_add(3), 2) > 0.06
}

/// Un essai d'arbre sur cette colonne : (hauteur du sol, forme, bois, tirage). Reste a voir s'il est a l'ombre
/// d'un autre (`shaded`).
fn sprout(seed: Seed, x: i32, z: i32) -> Option<(i32, tr::Forme, &'static Wood, u32)> {
    if let Some(h) = rooted_satsuki(seed, x, z) {
        return Some((h, tr::SATSUKI, &SATSUKI_ROOTS, hash(x, 7, z, seed.n)));
    }
    // G15 : pas d'arbres sur le toit du monde-grotte.
    if seed.kind() == crate::sekai::GROTTE {
        return None;
    }
    // Le tirage d'abord, qui ecarte quatre colonnes sur cinq sans rien calculer du terrain.
    let r = hash(x, 7, z, seed.n);
    if r % 10000 >= DENSEST {
        return None;
    }
    let (h, biome) = column(seed, x, z);
    let wood = wood(seed, x, z, biome)?;
    if r % 10000 >= wood.tries {
        return None;
    }
    // La prairie : un essai pour 10 000 colonnes est encore trop ; deux sur cinq seulement restent (un chunk sur cent).
    if std::ptr::eq(wood, &MEADOW_WOOD) && hash(x, 43, z, seed.n) % 5 >= 2 {
        return None;
    }
    let kind = wood.pick(r)?;
    // Le pied au sec (dans les marais, sous deux cases d'eau au plus), loin des entrees de grottes.
    let dry = if biome == Biome::Swamp { h >= seed.sea() - 2 } else { h > seed.sea() + 1 };
    (dry && !entrance(seed, x, z)).then_some((h, kind, wood, r))
}

/// L'arbre-satsuki des grottes moussues (rooted_azalea_tree, RootSystemFeature) : sur une colonne sur 400 au-dessus
/// d'elles, il pousse en surface, au sec, si une grotte s'ouvre a moins de cent cases sous lui ; ses racines la
/// rejoignent (voir `satsuki_roots`). Il ne craint pas l'ombre des autres arbres.
static SATSUKI_ROOTS: Wood = Wood { name: "Satsuki des grottes moussues", tries: 0, bees: 0, mix: &[(tr::SATSUKI, 1)] };

/// La hauteur du sol sous un arbre-satsuki des grottes moussues, s'il en pousse un sur cette colonne.
fn rooted_satsuki(seed: Seed, x: i32, z: i32) -> Option<i32> {
    if hash(x, 23, z, seed.n) % 400 != 0 || (!seed.deep() && cavern(seed, x, z) != Cavern::Mossy) {
        return None;
    }
    let (h, _) = column(seed, x, z);
    let roof = cave_roof(seed, x, z, h).filter(|&y| cavern_at(seed, x, y, z, h) == Cavern::Mossy);
    (h > seed.sea() + 1 && !entrance(seed, x, z) && roof.is_some()).then_some(h)
}

/// La plus haute case de grotte d'une colonne, a moins de cent cases sous le sol `h` (la ou la grotte se creuse :
/// cinq cases sous le sol au moins, au-dessus de la lave et de la nappe ; on ne connait pas ici la nappe, l'eau
/// arretera simplement les racines).
fn cave_roof(seed: Seed, x: i32, z: i32, h: i32) -> Option<i32> {
    let dens = seed.mc().then(|| crate::chikei::column_density(seed, x, z));
    ((h - 100).max(12)..h - 5).rev().find(|y| match &dens {
        Some(d) => d[*y as usize] <= 0.0,
        None if seed.deep() => cave_deep(seed, x, *y, z, h),
        None => cave(seed, x, *y, z),
    })
}

/// Les racines d'un arbre-satsuki des grottes moussues, depuis la grotte sous lui jusqu'a son sol (RootSystemFeature) :
/// a chaque hauteur, vingt essais a deux cases au plus de son axe changent la pierre et la terre en terre nebari ;
/// sous le plafond de la grotte, vingt essais posent des racines higene, la ou une face pleine les porte. Rend les
/// cases (ecart a la colonne, hauteur dans le monde) et leur bloc.
fn satsuki_roots(seed: Seed, x: i32, z: i32, h: i32) -> Vec<([i32; 3], B)> {
    let Some(roof) = cave_roof(seed, x, z, h) else { return vec![] };
    let mut rng = Rng::new((hash(x, 29, z, seed.n) as u64) << 32 | hash(z, 31, x, seed.n) as u64);
    let mut out = Vec::new();
    let off = |rng: &mut Rng, r: i32| rng.range(0, r) - rng.range(0, r);
    for y in roof..h {
        for _ in 0..20 {
            let (dx, dz) = (off(&mut rng, 3), off(&mut rng, 3));
            out.push(([dx, y, dz], NE_TSUCHI));
        }
    }
    for _ in 0..20 {
        let (dx, dy, dz) = (off(&mut rng, 3), off(&mut rng, 2), off(&mut rng, 3));
        out.push(([dx, roof + dy, dz], HIGENE));
    }
    out
}

/// Un arbre ne pousse pas sous le houppier d'un autre, plante avant lui : les essais se font du plus petit tirage
/// au plus grand, et l'on tient les voisins pour des arbres du meme bois (c'est vrai partout, sauf aux lisieres).
fn shaded(seed: Seed, x: i32, z: i32, wood: &Wood, r: u32) -> bool {
    if std::ptr::eq(wood, &SATSUKI_ROOTS) {
        return false;
    }
    let far = tr::WIDEST_CROWN;
    for dz in -far..=far {
        for dx in -far..=far {
            let o = hash(x + dx, 7, z + dz, seed.n);
            if o % 10000 < wood.tries && (o, dx, dz) < (r, 0, 0) && wood.pick(o).is_some_and(|k| dx.abs().max(dz.abs()) <= tr::crown(k)) {
                return true;
            }
        }
    }
    false
}

/// (hauteur du sol, forme, nid de mitsubachi) si un arbre debout pousse sur cette colonne.
pub fn tree_at(seed: Seed, x: i32, z: i32) -> Option<(i32, tr::Forme, bool)> {
    let (h, kind, wood, r) = sprout(seed, x, z)?;
    (!shaded(seed, x, z, wood, r) && fallen_of(seed, x, z, kind).is_none()).then(|| (h, kind, nested(seed, x, z, kind, wood)))
}

/// Un arbre tombe (FallenTreeFeature de la 26.3) : son essence, la longueur de son tronc couche (de, a), des
/// lianes sur sa souche, des champignons sur son tronc (beni-tengu, shiitake).
struct Fallen {
    essence: crate::woods::Essence,
    length: (i32, i32),
    vines: bool,
    mushrooms: (bool, bool),
    /// G82 : des saru-no-koshikake aux flancs du tronc couche (le peuplier de l'erabliere).
    shelves: bool,
}

/// Jusqu'ou chercher les arbres tombes qui debordent sur un chunk : la souche, deux cases d'ecart et quinze buches.
const FALLEN_REACH: i32 = 18;

/// Un essai d'arbre sur quatre-vingts donne, a sa place, l'arbre tombe de son espece (le poids 0,0125 des
/// `fallen_*_tree` parmi les arbres de chaque biome) : le hinoki, le shirakaba (le grand shirakaba des vieux bois,
/// de 5 a 15), le sugi et le kusu ; ni les geants, ni les arbres des marais, de la savane de matsu et des autres
/// essences.
fn fallen_of(seed: Seed, x: i32, z: i32, kind: tr::Forme) -> Option<Fallen> {
    // G82 : le peuplier couche de l'erabliere (fallen_poplar_tree) : de 4 a 7, des shiitake sur le tronc, des
    // saru-no-koshikake a ses flancs.
    if kind == FALLEN_KAEDE {
        return Some(Fallen { essence: crate::woods::KAEDE, length: (4, 7), vines: false, mushrooms: (false, true), shelves: true });
    }
    if hash(x, 37, z, seed.n) % 80 != 0 {
        return None;
    }
    let w = |essence, length, vines, mushrooms| Some(Fallen { essence, length, vines, mushrooms, shelves: false });
    match kind {
        tr::HINOKI | tr::GREAT_HINOKI => w(crate::woods::HINOKI, (4, 7), true, (false, false)),
        tr::SHIRAKABA => w(crate::woods::SHIRAKABA, (5, 8), false, (true, true)),
        tr::TALL_SHIRAKABA => w(crate::woods::SHIRAKABA, (5, 15), false, (true, true)),
        tr::SUGI | tr::SLIM_SUGI => w(crate::woods::SUGI, (6, 10), false, (true, false)),
        tr::KUSU => w(crate::woods::KUSU, (4, 11), true, (false, false)),
        _ => None,
    }
}

/// Les arbres tombes qui touchent le chunk (FallenTreeFeature) : une souche debout, et, a deux ou trois cases d'elle
/// dans une direction tiree au hasard, le tronc couche, s'il trouve tout du long un sol plat a l'air libre (sinon,
/// la souche seule). La souche du hinoki et du kusu porte des lianes, deux fois sur trois par cote ; sur le tronc,
/// une buche sur dix porte un champignon (beni-tengu pour le sugi, beni-tengu ou shiitake pour le shirakaba). Le
/// relief seul decide, pour que chaque chunk retrouve le meme arbre.
fn fallen_trees(c: &mut Chunk, seed: Seed, x0: i32, z0: i32, grounds: &Grounds) {
    for z in z0 - FALLEN_REACH..z0 + 16 + FALLEN_REACH {
        for x in x0 - FALLEN_REACH..x0 + 16 + FALLEN_REACH {
            let Some((h, kind, wood, r)) = sprout(seed, x, z) else { continue };
            let Some(f) = fallen_of(seed, x, z, kind) else { continue };
            if shaded(seed, x, z, wood, r) {
                continue;
            }
            let mut rng = Rng::new((hash(x, 43, z, seed.n) as u64) << 32 | hash(z, 47, x, seed.n) as u64);
            // G82 : en generation 4, le tronc couche compte deux buches de moins que la longueur tiree, comme dans
            // FallenTreeFeature (logLength.sample - 2).
            let length = rng.range(f.length.0, f.length.1 + 1) - if seed.gen() >= 4 { 2 } else { 0 };
            let d = crate::signal::DIRS4[rng.range(0, 4) as usize];
            let gap = 2 + rng.range(0, 2);
            let log = crate::woods::log(f.essence);
            let y = h + 1;
            let put = |c: &mut Chunk, p: [i32; 3], b: B, m: u8| {
                let (lx, lz) = (p[0] - x0, p[2] - z0);
                if (0..16).contains(&lx) && (0..16).contains(&lz) && (1..H as i32).contains(&p[1]) {
                    let (ux, uy, uz) = (lx as usize, p[1] as usize, lz as usize);
                    let cur = c.get(ux, uy, uz);
                    if matches!(cur, AIR | TALLGRASS | WARABI | KAREKI | SASA | KARESHIBA | OCHIBA) || crate::flowers::small(cur) || crate::flowers::petals(cur) {
                        set_m(c, ux, uy, uz, b, m);
                    }
                }
            };
            put(c, [x, y, z], log, 0);
            if f.vines {
                for s in [[-1, 0, 0], [1, 0, 0], [0, 0, -1], [0, 0, 1]] {
                    if rng.range(0, 3) > 0 {
                        put(c, [x + s[0], y, z + s[2]], TSUTA, crate::tsuta::bit([-s[0], 0, -s[2]]));
                    }
                }
            }
            let cells: Vec<[i32; 3]> = (0..length).map(|k| [x + d[0] * (gap + k), y, z + d[2] * (gap + k)]).collect();
            if !cells.iter().all(|p| grounds.at(p[0], p[2]) == h && y > seed.sea()) {
                continue;
            }
            let axis = if d[0] != 0 { crate::woods::AXIS_X } else { crate::woods::AXIS_Z };
            for p in &cells {
                put(c, *p, log, axis);
            }
            for p in &cells {
                if (f.mushrooms.0 || f.mushrooms.1) && rng.f() < 0.1 {
                    let red = match f.mushrooms {
                        (true, true) => rng.range(0, 2) == 0,
                        (red, _) => red,
                    };
                    put(c, [p[0], y + 1, p[2]], if red { BENITENGU } else { SHIITAKE }, 0);
                }
            }
            // G82 : les saru-no-koshikake du peuplier couche (ShelfMushroomDecorator, 0,8) : a chaque buche, de chaque
            // cote du tronc, une chance sur quatre, pas a cote d'une autre console.
            if f.shelves && rng.f() < 0.8 {
                let sides: [usize; 2] = if d[0] != 0 { [2, 3] } else { [0, 1] };
                let mut placed: Vec<[i32; 3]> = Vec::new();
                for p in &cells {
                    for k in sides {
                        if rng.f() > 0.25 {
                            continue;
                        }
                        let v = crate::signal::DIRS4[k];
                        let q = [p[0] + v[0], y, p[2] + v[2]];
                        let near = |a: [i32; 3]| placed.iter().any(|o| o[1] == a[1] && (o[0] - a[0]).abs() + (o[2] - a[2]).abs() == 1);
                        if grounds.at(q[0], q[2]) < y && !near(q) && !near(*p) {
                            placed.push(q);
                            put(c, q, SARU, crate::saru::meta((k ^ 1) as u8, rng.range(0, 2) == 1));
                        }
                    }
                }
            }
        }
    }
}

fn nested(seed: Seed, x: i32, z: i32, kind: tr::Forme, wood: &Wood) -> bool {
    tr::bees(kind) && hash(x, 11, z, seed.n) % 1000 < wood.bees
}

/// Jusqu'ou chercher les arbres qui debordent sur un chunk : le plus large (10 cases, 11 pour un tronc de quatre).
const FAR: i32 = 11;

/// Les hauteurs du sol autour d'un chunk, calculees a la demande et retenues : les arbres voisins s'y reportent tous.
struct Grounds {
    seed: Seed,
    /// Le coin de la fenetre, et son cote.
    corner: [i32; 2],
    side: i32,
    known: std::cell::RefCell<Vec<i32>>,
}

impl Grounds {
    fn new(seed: Seed, x0: i32, z0: i32) -> Grounds {
        let margin = 2 * FAR;
        let side = 16 + 2 * margin;
        Grounds { seed, corner: [x0 - margin, z0 - margin], side, known: std::cell::RefCell::new(vec![i32::MIN; (side * side) as usize]) }
    }

    fn at(&self, x: i32, z: i32) -> i32 {
        let (i, j) = (x - self.corner[0], z - self.corner[1]);
        if !(0..self.side).contains(&i) || !(0..self.side).contains(&j) {
            return column(self.seed, x, z).0;
        }
        let k = (j * self.side + i) as usize;
        let mut known = self.known.borrow_mut();
        if known[k] == i32::MIN {
            known[k] = column(self.seed, x, z).0;
        }
        known[k]
    }
}

/// L'arbre d'une colonne, construit : ses blocs autour de son pied, pose une case au-dessus du sol. Il pousse sur
/// le relief tel que le dessine `column` (le sol, et l'eau jusqu'au niveau de la mer, que son tronc traverse),
/// sans rien d'autre autour de lui : chaque chunk le retrouve ainsi tout pareil, et n'en garde que ce qui tombe
/// chez lui, dans l'air. Comme dans Minecraft, il ne pousse pas la ou le terrain ne lui laisse pas sa place.
fn grow(seed: Seed, x: i32, z: i32, h: i32, kind: tr::Forme, grounds: &Grounds) -> Option<(tr::Tree, Rng)> {
    let mut rng = Rng::new((hash(x, 13, z, seed.n) as u64) << 32 | hash(x, 17, z, seed.n) as u64);
    // Les racines du hirugi voient la boue de la mangrove, ses quatre cases sous le sol.
    let rooted = matches!(kind, tr::HIRUGI | tr::TALL_HIRUGI);
    let land = |p: [i32; 3]| {
        let y = h + 1 + p[1];
        let g = grounds.at(x + p[0], z + p[2]);
        if rooted && y <= g && y > g - 4 {
            tr::Cell::Mud
        } else if y <= g {
            tr::Cell::Hard
        } else if y <= seed.sea() {
            tr::Cell::Water
        } else {
            tr::Cell::Air
        }
    };
    tr::build(kind, &mut rng, h + 1, H as i32, &land).map(|t| (t, rng))
}

/// Grotte ? Trois familles, comme autant de bruits :
/// tunnels sinueux (la ou deux bruits s'annulent ensemble), boyaux etroits (les memes, plus fins),
/// et grandes cavernes en profondeur (la ou un bruit lent depasse un seuil, de plus en plus bas).
fn cave(seed: Seed, x: i32, y: i32, z: i32) -> bool {
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let n1 = noise3(fx * 0.035, fy * 0.05, fz * 0.035, seed.wrapping_add(20));
    if n1.abs() < 0.12 {
        let n2 = noise3(fx * 0.035, fy * 0.05, fz * 0.035, seed.wrapping_add(21));
        if n2.abs() < 0.12 {
            return true;
        }
    }
    if y < 116 {
        let n3 = noise3(fx * 0.075, fy * 0.09, fz * 0.075, seed.wrapping_add(28));
        if n3.abs() < 0.055 && noise3(fx * 0.075, fy * 0.09, fz * 0.075, seed.wrapping_add(29)).abs() < 0.055 {
            return true;
        }
    }
    if y < 108 {
        let depth = (108 - y) as f32 / 108.0;
        return noise3(fx * 0.018, fy * 0.03, fz * 0.018, seed.wrapping_add(22)) > 0.62 - depth * 0.13;
    }
    false
}

/// Grotte de la generation 2 (E3, les grottes en bruit du routeur de Minecraft 26.3) : les memes tunnels sinueux ;
/// les nouilles sur toute la hauteur (de 4 a 384, de −60 a 320 dans Minecraft) ; les grandes salles « fromage » en
/// etages (un bruit de couche, rapide en hauteur, les resserre autour de quelques niveaux), plus nombreuses en
/// profondeur, jamais a moins de huit cases du sol ; et dans ces salles, des piliers de pierre, la ou un bruit etire
/// en hauteur et un bruit de rarete le veulent.
pub(crate) fn cave_deep(seed: Seed, x: i32, y: i32, z: i32, h: i32) -> bool {
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let n1 = noise3(fx * 0.035, fy * 0.05, fz * 0.035, seed.wrapping_add(20));
    if n1.abs() < 0.12 && noise3(fx * 0.035, fy * 0.05, fz * 0.035, seed.wrapping_add(21)).abs() < 0.12 {
        return true;
    }
    if y >= 4 {
        let n3 = noise3(fx * 0.075, fy * 0.09, fz * 0.075, seed.wrapping_add(28));
        if n3.abs() < 0.055 && noise3(fx * 0.075, fy * 0.09, fz * 0.075, seed.wrapping_add(29)).abs() < 0.055 {
            return true;
        }
    }
    let below = h - y;
    if below <= 8 {
        return false;
    }
    let depth = (below as f32 / 128.0).min(1.2);
    let fade = ((below - 8) as f32 / 24.0).min(1.0);
    let layer = noise3(fx * 0.004, fy * 0.06, fz * 0.004, seed.wrapping_add(90));
    let cheese = noise3(fx * 0.018, fy * 0.03, fz * 0.018, seed.wrapping_add(22)) - 0.6 * layer * layer;
    if cheese <= 0.6 - 0.17 * depth + (1.0 - fade) * 0.3 {
        return false;
    }
    !pillar(seed, x, y, z)
}

/// Un pilier dans une grande salle : des colonnes etirees en hauteur, plus ou moins rares selon le coin.
fn pillar(seed: Seed, x: i32, y: i32, z: i32) -> bool {
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let rare = noise2(fx * 0.02, fz * 0.02, seed.wrapping_add(92));
    rare > 0.0 && noise3(fx * 0.12, fy * 0.015, fz * 0.12, seed.wrapping_add(91)) > 0.62 - rare * 0.2
}

/// Les lianes des jungles (VinesFeature) : 127 essais par chunk, entre 1 et 37 blocs au-dessus de la mer (64 a 100
/// dans Minecraft, dont la mer est a 63) ; une case d'air y prend la premiere face qui la porte, le dessus d'abord,
/// puis le nord, le sud, l'ouest et l'est. Les voisins hors du chunk ne comptent pas.
fn jungle_vines(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, biomes: &[[Biome; 16]; 16]) {
    let mut rng = Rng::new((hash(cx, 41, cz, seed.n) as u64) << 32 | hash(cz, 43, cx, seed.n) as u64);
    for _ in 0..127 {
        let (lx, lz) = (rng.range(0, 16), rng.range(0, 16));
        let y = seed.sea() + 1 + rng.range(0, 37);
        if biomes[lz as usize][lx as usize] != Biome::Bamboo || y < 1 || y + 1 >= H as i32 {
            continue;
        }
        let (ux, uy, uz) = (lx as usize, y as usize, lz as usize);
        if c.get(ux, uy, uz) != AIR {
            continue;
        }
        for d in [[0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]] {
            let (nx, ny, nz) = (lx + d[0], y + d[1], lz + d[2]);
            if !(0..16).contains(&nx) || !(0..16).contains(&nz) {
                continue;
            }
            let (nb, nm) = (c.get(nx as usize, ny as usize, nz as usize), c.m[crate::chunk::idx(nx as usize, ny as usize, nz as usize)]);
            if crate::tsuta::full_face(nb, nm, [-d[0], -d[1], -d[2]]) {
                set_m(c, ux, uy, uz, TSUTA, crate::tsuta::bit(d));
                break;
            }
        }
    }
}

/// Combien de touffes de shiitake (le brun) ou de beni-tengu (le rouge) un chunk tente, et une chance sur combien
/// chacune pousse, selon le bois du coin (les `brown_mushroom_*` et `red_mushroom_*` de Minecraft) : partout une
/// sur 256 et une sur 512 ; une sur 4 et une sur 256 dans les forets de sugi (la taiga) ; trois sur 4 et une sur 171
/// dans les vieilles forets de sugi ; deux touffes de chaque dans les marais.
fn mushroom_tries(wood: Option<&Wood>, red: bool) -> (u32, u32) {
    let is = |w: &Wood| wood.is_some_and(|x| std::ptr::eq(x, w));
    match (red, wood) {
        _ if is(&MARSH) => (2, 1),
        // G82 : l'erabliere de la generation 4 n'a que sa touffe de shiitake, un chunk sur deux
        // (brown_mushroom_dappled_forest).
        (false, _) if is(&KAEDE_WOOD4) => (1, 2),
        (true, _) if is(&KAEDE_WOOD4) => (0, 1),
        (false, _) if is(&OLD_SUGI_FOREST) || is(&OLD_SLIM_FOREST) => (3, 4),
        (true, _) if is(&OLD_SUGI_FOREST) || is(&OLD_SLIM_FOREST) => (1, 171),
        (false, _) if is(&SUGI_FOREST) || is(&SNOWY_SUGI_FOREST) => (1, 4),
        (true, _) if is(&SUGI_FOREST) || is(&SNOWY_SUGI_FOREST) => (1, 256),
        (false, _) => (1, 256),
        (true, _) => (1, 512),
    }
}

/// Les champignons de surface, par touffes, apres les arbres : chaque chunk (et ses huit voisins, pour ce qui
/// deborde) tire les siennes ; une touffe fait 96 essais, a 7 cases au plus de cote et 3 de haut, sur un bloc plein,
/// dans l'air, a l'ombre de ce qui la couvre (pas sous le ciel ouvert, comme le veut Minecraft 26.3).
fn surface_mushrooms(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 17, ncz, seed.wrapping_add(4321)) as u64);
            for red in [false, true] {
                let (bx, bz) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                let (ph, biome) = column(seed, bx, bz);
                let w = wood(seed, bx, bz, biome);
                // G56 : en generation 4, l'ile des shiitake suit la regle de la taiga de Minecraft (shiitake un chunk sur
                // quatre, beni-tengu un sur 256).
                let (count, rarity) = if seed.gen() >= 4 && w.is_some_and(|x| std::ptr::eq(x, &SHIITAKE_ISLAND)) { (1, if red { 256 } else { 4 }) } else { mushroom_tries(w, red) };
                for _ in 0..count {
                    let (roll, ox, oz) = (rng.next(), rng.range(0, 16), rng.range(0, 16));
                    if roll % rarity != 0 {
                        continue;
                    }
                    let (px, pz) = (ncx * 16 + ox, ncz * 16 + oz);
                    let ph = if (px, pz) == (bx, bz) { ph } else { column(seed, px, pz).0 };
                    for _ in 0..96 {
                        let (a, b, d, e, f, g) = (rng.next(), rng.next(), rng.next(), rng.next(), rng.next(), rng.next());
                        let (mx, my, mz) = (px + crate::flowers::trapezoid(7, a, b), ph + 1 + crate::flowers::trapezoid(3, d, e), pz + crate::flowers::trapezoid(7, f, g));
                        let (lx, lz) = (mx - x0, mz - z0);
                        if !(0..16).contains(&lx) || !(0..16).contains(&lz) || !(1..H as i32 - 1).contains(&my) {
                            continue;
                        }
                        let (ux, uy, uz) = (lx as usize, my as usize, lz as usize);
                        let covered = (uy + 1..H).any(|y| c.get(ux, y, uz) != AIR);
                        if c.get(ux, uy, uz) == AIR && opaque(c.get(ux, uy - 1, uz)) && covered {
                            c.set(ux, uy, uz, if red { BENITENGU } else { SHIITAKE });
                        }
                    }
                }
            }
        }
    }
}

/// Les fruits sauvages, par touffes (patch_pumpkin et patch_melon de Minecraft 26.3) : partout, un chunk sur 300 tire
/// une touffe de 96 kabocha ; dans la bambouseraie (la jungle et la jungle de bambous), un chunk sur 6 tire une touffe
/// de 64 suika ; dans les forets de sugi (la taiga), un chunk sur 12 tire une touffe de 96 buissons de kokemomo, murs
/// (patch_berry_bush). Chaque essai tombe a 7 cases au plus de cote et 3 de haut ; le fruit se pose dans l'air (la
/// suika aussi a la place d'une herbe), sur l'herbe.
fn fruit_patches(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 23, ncz, seed.wrapping_add(8017)) as u64);
            for (fruit, tries) in [(KABOCHA, 96), (SUIKA, 64), (KOKEMOMO, 96)] {
                let (roll, ox, oz) = (rng.next(), rng.range(0, 16), rng.range(0, 16));
                let (px, pz) = (ncx * 16 + ox, ncz * 16 + oz);
                let (ph, biome) = column(seed, px, pz);
                let mc = seed.mc().then(|| natural_pays(seed, px, pz));
                let rarity = match (fruit, mc) {
                    (KABOCHA, _) => 300,
                    (SUIKA, Some(p)) => match p {
                        Pays::Jungle | Pays::BambooJungle => 6,
                        Pays::SparseJungle => 64,
                        _ => continue,
                    },
                    (KOKEMOMO, Some(p)) => match p {
                        Pays::Taiga | Pays::OldGrowthPineTaiga | Pays::OldGrowthSpruceTaiga => 32,
                        Pays::SnowyTaiga => 384,
                        _ => continue,
                    },
                    _ => 0,
                };
                let rarity = match fruit {
                    _ if rarity > 0 => rarity,
                    KABOCHA => 300,
                    SUIKA if biome == Biome::Bamboo => 6,
                    KOKEMOMO if wood(seed, px, pz, biome).is_some_and(|w| std::ptr::eq(w, &SUGI_FOREST) || std::ptr::eq(w, &SNOWY_SUGI_FOREST)) => 12,
                    _ => continue,
                };
                if roll % rarity != 0 {
                    continue;
                }
                for _ in 0..tries {
                    let (a, b, d, e, f, g) = (rng.next(), rng.next(), rng.next(), rng.next(), rng.next(), rng.next());
                    let (mx, my, mz) = (px + crate::flowers::trapezoid(7, a, b), ph + 1 + crate::flowers::trapezoid(3, d, e), pz + crate::flowers::trapezoid(7, f, g));
                    let (lx, lz) = (mx - x0, mz - z0);
                    if !(0..16).contains(&lx) || !(0..16).contains(&lz) || !(1..H as i32 - 1).contains(&my) {
                        continue;
                    }
                    let (ux, uy, uz) = (lx as usize, my as usize, lz as usize);
                    let here = c.get(ux, uy, uz);
                    let room = here == AIR || (fruit == SUIKA && matches!(here, TALLGRASS | WARABI));
                    let below = c.get(ux, uy - 1, uz);
                    if room && (below == GRASS || (fruit == KOKEMOMO && below == SNOW)) {
                        c.set(ux, uy, uz, fruit);
                        c.m[idx(ux, uy, uz)] = if fruit == KOKEMOMO { 3 } else { 0 };
                    }
                }
            }
        }
    }
}

/// Les lianes hozuki des grottes moussues (cave_vines de Minecraft, dans ses grottes luxuriantes) : 188 essais par
/// chunk ; d'une case d'air, on monte (douze cases au plus) jusqu'a un plafond plein, puis une colonne pend dessous,
/// tant qu'il y a de l'air : une liane de 0 a 19 cases (deux fois sur quinze), de 0 a 2 (trois fois) ou de 0 a 6
/// (dix fois), et son bout, d'age 23 a 25 ; une case sur cinq porte ses lanternes. Faute de place, le bout reste et
/// la liane raccourcit.
/// Le lichen hotaru des grottes (le `glow_lichen` de Minecraft) : de 104 a 156 essais par chunk, a toute hauteur
/// jusqu'a 320, a 13 cases au moins sous le sol ; voir `hotaru::growth`. Les voisins hors du chunk ne comptent pas.
fn hotaru_lichen(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let mut rng = Rng::new((hash(cx, 59, cz, seed.n) as u64) << 32 | hash(cz, 61, cx, seed.n) as u64);
    let stone = |b: B| matches!(b, STONE | SLATE);
    for _ in 0..rng.range(104, 157) {
        let (lx, lz) = (rng.range(0, 16), rng.range(0, 16));
        let y = rng.range(1, 321);
        if y > hs[lz as usize][lx as usize] - 13 || y + 1 >= H as i32 {
            continue;
        }
        let placed = {
            let cc = &*c;
            let get = |q: [i32; 3]| {
                if (0..16).contains(&q[0]) && (0..16).contains(&q[2]) && (0..H as i32).contains(&q[1]) {
                    let (x, y, z) = (q[0] as usize, q[1] as usize, q[2] as usize);
                    (cc.get(x, y, z), cc.m[idx(x, y, z)])
                } else {
                    (AIR, 0)
                }
            };
            crate::hotaru::growth(&get, [lx, y, lz], &mut rng, &stone)
        };
        // Seules les cases du chunk (la pousse peut s'etendre au-dela de son bord).
        for (q, m) in placed.into_iter().filter(|(q, _)| (0..16).contains(&q[0]) && (0..16).contains(&q[2]) && (0..H as i32).contains(&q[1])) {
            set_m(c, q[0] as usize, q[1] as usize, q[2] as usize, HOTARU, m);
        }
    }
}

fn hozuki_columns(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let mut rng = Rng::new((hash(cx, 47, cz, seed.n) as u64) << 32 | hash(cz, 53, cx, seed.n) as u64);
    for _ in 0..188 {
        let (lx, lz) = (rng.range(0, 16) as usize, rng.range(0, 16) as usize);
        let start = rng.range(5, 127);
        let top = if seed.deep() { hs[lz][lx] - 6 } else { (hs[lz][lx] - 6).clamp(5, 126) };
        if start >= top || cavern_at(seed, cx * 16 + lx as i32, start, cz * 16 + lz as i32, hs[lz][lx]) != Cavern::Mossy || c.get(lx, start as usize, lz) != AIR {
            continue;
        }
        let mut y = start as usize;
        let mut roof = None;
        for _ in 0..12 {
            let up = c.get(lx, y + 1, lz);
            if up == AIR {
                y += 1;
                continue;
            }
            if crate::tsuta::full_face(up, c.m[idx(lx, y + 1, lz)], [0, -1, 0]) {
                roof = Some(y);
            }
            break;
        }
        let Some(top) = roof else { continue };
        let body = match rng.range(0, 15) {
            0..2 => rng.range(0, 20),
            2..5 => rng.range(0, 3),
            _ => rng.range(0, 7),
        } as usize;
        let room = (0..=body).take_while(|k| *k <= top && c.get(lx, top - k, lz) == AIR).count();
        if room == 0 {
            continue;
        }
        let lit = |rng: &mut Rng| if rng.range(0, 5) == 0 { HOZUKI_LIT } else { 0 };
        for k in 0..room - 1 {
            let m = lit(&mut rng);
            set_m(c, lx, top - k, lz, HOZUKI_PLANT, m);
        }
        let age = rng.range(23, 26) as u8;
        let m = lit(&mut rng);
        set_m(c, lx, top - (room - 1), lz, HOZUKI, age | m);
    }
}

/// Le gouffre de Kurayami autour d'une case d'air `p` (sculk_patch_deep_dark et sculk_vein de Minecraft) : la
/// sasayaki-goke couvre le sol par larges plaques, et le plafond la ou elles se rejoignent ; des veines de sasayaki
/// sur la roche nue ; sur la mousse, un mimi-goke une fois sur cent, un sakebi-goke ne de la profondeur (il appelle
/// Kuraoni) une fois sur 250, une haha-goke une fois sur 400.
fn kurayami_decor(c: &mut Chunk, seed: Seed, p: [usize; 3], w: [i32; 2], r: u32) {
    use crate::sasayaki::{GOKE, HAHA, MIMI, SAKEBI, SUMMON};
    let [lx, y, lz] = p;
    let rock = |b: B| matches!(b, STONE | SLATE) || crate::ishi::natural(b);
    let patch = noise3(w[0] as f64 * 0.11, y as f64 * 0.11, w[1] as f64 * 0.11, seed.wrapping_add(95));
    let (below, above) = (c.get(lx, y - 1, lz), c.get(lx, y + 1, lz));
    if rock(below) && patch > -0.3 {
        c.set(lx, y - 1, lz, GOKE);
        match (r >> 9) % 1000 {
            0..10 => c.set(lx, y, lz, MIMI),
            10..14 => set_m(c, lx, y, lz, SAKEBI, SUMMON),
            14..17 => c.set(lx, y - 1, lz, HAHA),
            _ => {}
        }
        return;
    }
    if rock(above) && patch > 0.15 {
        c.set(lx, y + 1, lz, GOKE);
        return;
    }
    if r % 5 == 0 {
        let mut m = 0;
        for d in [[0i32, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]] {
            let (nx, ny, nz) = (lx as i32 + d[0], y as i32 + d[1], lz as i32 + d[2]);
            if (0..16).contains(&nx) && (0..16).contains(&nz) && rock(c.get(nx as usize, ny as usize, nz as usize)) {
                m |= crate::hotaru::bit(d);
            }
        }
        if m != 0 {
            set_m(c, lx, y, lz, crate::goke::SUJI, m);
        }
    }
}

/// Les grottes d'iō autour d'une case d'air `p` : le sol et le plafond d'iō-ishi et de shinsha, a parts egales, par
/// plaques ; des iō-toge dressees sur l'iō-ishi (une fois sur six) et pendues sous lui (une sur cinq), d'une a trois
/// cases ; et des mares de soufre, une case d'eau sur une funki-ishi, la ou le sol est clos.
fn io_decor(c: &mut Chunk, seed: Seed, p: [usize; 3], w: [i32; 2], r: u32) {
    use crate::kanketsu::{FUNKI, TOGE};
    use crate::shonyu::{column as taper, meta as dmeta};
    let [lx, y, lz] = p;
    let rock = |b: B| matches!(b, STONE | SLATE) || crate::ishi::natural(b);
    let (io, shinsha) = (crate::ishi::block(crate::ishi::IO), crate::ishi::block(crate::ishi::SHINSHA));
    let pick = |dy: i32| {
        let n = noise3(w[0] as f64 * 0.09, (y as i32 + dy) as f64 * 0.09, w[1] as f64 * 0.09, seed.wrapping_add(96));
        if n > 0.0 {
            io
        } else {
            shinsha
        }
    };
    let below = c.get(lx, y - 1, lz);
    if rock(below) {
        for k in 1..=2 {
            if y > k + 1 && rock(c.get(lx, y - k, lz)) {
                c.set(lx, y - k, lz, pick(-(k as i32)));
            }
        }
        let walled = (1..15).contains(&lx) && (1..15).contains(&lz) && [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dz)| c.get((lx as i32 + dx) as usize, y - 1, (lz as i32 + dz) as usize) != AIR);
        let pool = noise2(w[0] as f64 * 0.1, w[1] as f64 * 0.1, seed.wrapping_add(97)) > 0.45;
        if pool && walled {
            c.set(lx, y - 1, lz, WATER);
            c.set(lx, y - 2, lz, FUNKI);
        } else if c.get(lx, y - 1, lz) == io && r % 6 == 0 {
            let want = 1 + (r >> 8) as usize % 3;
            let n = (0..want).take_while(|k| y + k + 2 < H && c.get(lx, y + k, lz) == AIR && c.get(lx, y + k + 1, lz) == AIR).count().max(1);
            for (k, th) in taper(n).into_iter().enumerate() {
                set_m(c, lx, y + k, lz, TOGE, dmeta(false, th));
            }
        }
        return;
    }
    if rock(c.get(lx, y + 1, lz)) {
        c.set(lx, y + 1, lz, pick(1));
        if c.get(lx, y + 1, lz) == io && (r >> 4) % 5 == 0 {
            let want = 1 + (r >> 12) as usize % 3;
            let n = (0..want).take_while(|k| y > 5 + k && c.get(lx, y - k, lz) == AIR && c.get(lx, y - k - 1, lz) == AIR).count().max(1);
            for (k, th) in taper(n).into_iter().enumerate() {
                set_m(c, lx, y - k, lz, TOGE, dmeta(true, th));
            }
        }
    }
}

/// Les grandes concretions des grottes a concretions (large_dripstone de Minecraft) : de 10 a 48 essais par chunk ;
/// d'une case d'air, on cherche le sol et le plafond a trente cases au plus ; un cone de roche de shōnyū pend du
/// plafond et un autre se dresse du sol, d'un rayon de 2 a 6 (un tiers de la hauteur au plus), d'une hauteur de 0,4
/// a 2 fois leur rayon pour l'un, 0,4 a 1,5 pour l'autre ; quand ils se touchent, ils font une colonne. Le cone reste
/// dans son chunk.
/// G65 : le profil d'une grande concretion de Minecraft (DripstoneUtils.getDripstoneHeight) : sa hauteur a la
/// distance `xz` de l'axe.
fn drip_height(xz: f64, radius: f64, scale: f64, blunt: f64) -> f64 {
    let r = xz.max(blunt) / radius * 0.384;
    let h = scale * (0.75 * r.powf(4.0 / 3.0) - r.powf(2.0 / 3.0) - r.ln() / 3.0);
    h.max(0.0) / 0.384 * radius
}

/// G65 : une grande concretion (LargeDripstone) : sa base, son sens, son rayon, son emoussement et son echelle.
struct BigDrip {
    root: [i32; 3],
    up: bool,
    radius: i32,
    blunt: f64,
    scale: f64,
}

impl BigDrip {
    fn height_at(&self, d: f64) -> i32 {
        drip_height(d, self.radius as f64, self.scale, self.blunt) as i32
    }
}

/// Le vent d'une paire (WindOffsetter) : un decalage par etage depuis la cote du depart.
fn drip_wind(wind: Option<(i32, [f64; 2])>, p: [i32; 3]) -> [i32; 3] {
    match wind {
        Some((oy, w)) => {
            let dy = (oy - p[1]) as f64;
            [p[0] + (w[0] * dy).floor() as i32, p[1], p[2] + (w[1] * dy).floor() as i32]
        }
        None => p,
    }
}

/// G65 : les grandes concretions de Minecraft (LargeDripstoneFeature, large_dripstone) dans les grottes a concretions
/// de la generation 4 : 10 a 48 essais par chunk, des cotes 0 a 320 ; depuis l'air ou l'eau, la colonne se cherche
/// sur 30 cases jusqu'au plafond et au sol de roche ; haute de 4 au moins, elle porte une paire de rayon 3 a 19 (au
/// plus le tiers de sa hauteur), emoussee de 0,3 a 0,9 en haut et de 0,4 a 1 en bas, a l'echelle 0,4 a 2 ; si les
/// deux sont larges de 4 et emoussees de 0,6, le vent les penche (0 a 0,3 case par etage) ; chaque base recule de
/// dix cases au plus jusqu'a s'ancrer dans la roche, en retrecissant de moitie a chaque echec. Les paires des chunks
/// voisins debordent : le depart et l'ancrage se lisent sur le relief commun, les blocs se posent dans ce chunk.
fn large_dripstones(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    use crate::shonyu::SHONYU;
    let mut relief = Relief::new(seed);
    let (x0, z0) = (cx * 16, cz * 16);
    let empty = |b: B| matches!(b, AIR | WATER);
    let open = |b: B| matches!(b, AIR | WATER | LAVA);
    let stone = |b: B| matches!(b, STONE | SLATE) || crate::ishi::natural(b);
    let edge = |b: B| stone(b) || b == SHONYU || b == LAVA;
    for ncz in cz - 2..=cz + 2 {
        for ncx in cx - 2..=cx + 2 {
            // Les grottes a concretions veulent une continentalite de 0,3 au moins : un chunk bien en deca n'en a pas.
            if crate::chikei::climate(seed, ncx * 16 + 8, ncz * 16 + 8).c < 0.2 {
                continue;
            }
            let mut rng = Rng::new(hash(ncx, 0xd41, ncz, seed.n.wrapping_add(0xd41)) as u64 | 1);
            for _ in 0..rng.range(10, 49) {
                let p = [ncx * 16 + rng.range(0, 16), rng.range(0, 320), ncz * 16 + rng.range(0, 16)];
                let sub = rng.next();
                if p[0] < x0 - 30 || p[0] > x0 + 45 || p[2] < z0 - 30 || p[2] > z0 + 45 || cavern_at(seed, p[0], p[1], p[2], 0) != Cavern::Dripstone || !empty(relief.get(p[0], p[1], p[2])) {
                    continue;
                }
                let mut scan = |dir: i32| {
                    let mut y = p[1];
                    for _ in 1..30 {
                        if !empty(relief.get(p[0], y, p[2])) {
                            break;
                        }
                        y += dir;
                    }
                    edge(relief.get(p[0], y, p[2])).then_some(y)
                };
                let (Some(ceil), Some(floor)) = (scan(1), scan(-1)) else { continue };
                let height = ceil - floor - 1;
                if height < 4 {
                    continue;
                }
                let mut rng = Rng::new(sub as u64 | 1);
                let most = ((height as f64 * 0.33) as i32).clamp(3, 19);
                let radius = rng.range(3, most + 1);
                let mut pair = [(ceil - 1, false, 0.3, 0.9), (floor + 1, true, 0.4, 1.0)].map(|(y, up, lo, hi)| {
                    let blunt = lo + rng.f() as f64 * (hi - lo);
                    let scale = 0.4 + rng.f() as f64 * 1.6;
                    BigDrip { root: [p[0], y, p[2]], up, radius, blunt, scale }
                });
                let wind = if pair.iter().all(|d| d.radius >= 4 && d.blunt >= 0.6) {
                    let speed = rng.f() as f64 * 0.3;
                    let dir = rng.f() as f64 * std::f64::consts::PI;
                    Some((p[1], [dir.cos() * speed, dir.sin() * speed]))
                } else {
                    None
                };
                // moveBackUntilBaseIsInsideStoneAndShrinkRadiusIfNecessary
                let mut anchored = [false; 2];
                for (k, d) in pair.iter_mut().enumerate() {
                    'shrink: while d.radius > 1 {
                        let mut m = d.root;
                        for _ in 0..d.height_at(0.0).min(10) {
                            if relief.get(m[0], m[1], m[2]) == LAVA {
                                break 'shrink;
                            }
                            let q = drip_wind(wind, m);
                            let embedded = !open(relief.get(q[0], q[1], q[2])) && {
                                let arc = 6.0f32 / d.radius as f32;
                                let mut a = 0.0f32;
                                let mut ok = true;
                                while a < std::f32::consts::TAU {
                                    let (dx, dz) = ((a.cos() * d.radius as f32) as i32, (a.sin() * d.radius as f32) as i32);
                                    if open(relief.get(q[0] + dx, q[1], q[2] + dz)) {
                                        ok = false;
                                        break;
                                    }
                                    a += arc;
                                }
                                ok
                            };
                            if embedded {
                                d.root = m;
                                anchored[k] = true;
                                break 'shrink;
                            }
                            m[1] += if d.up { -1 } else { 1 };
                        }
                        d.radius /= 2;
                    }
                }
                for (k, d) in pair.iter().enumerate() {
                    if !anchored[k] {
                        continue;
                    }
                    for dx in -d.radius..=d.radius {
                        for dz in -d.radius..=d.radius {
                            let dist = ((dx * dx + dz * dz) as f32).sqrt();
                            if dist > d.radius as f32 {
                                continue;
                            }
                            let mut h = d.height_at(dist as f64);
                            if h <= 0 {
                                continue;
                            }
                            if rng.f() < 0.2 {
                                h = (h as f32 * (0.8 + rng.f() * 0.2)) as i32;
                            }
                            let mut q = [d.root[0] + dx, d.root[1], d.root[2] + dz];
                            let top = if d.up { relief.top(q[0], q[2]) + 1 } else { i32::MAX };
                            let mut out = false;
                            for _ in 0..h {
                                if q[1] >= top || !(1..H as i32 - 1).contains(&q[1]) {
                                    break;
                                }
                                let w = drip_wind(wind, q);
                                let (lx, lz) = (w[0] - x0, w[2] - z0);
                                let inside = (0..16).contains(&lx) && (0..16).contains(&lz);
                                let b = if inside { c.get(lx as usize, w[1] as usize, lz as usize) } else { relief.get(w[0], w[1], w[2]) };
                                if open(b) {
                                    out = true;
                                    if inside {
                                        set_m(c, lx as usize, w[1] as usize, lz as usize, SHONYU, 0);
                                    }
                                } else if out && stone(b) {
                                    break;
                                }
                                q[1] += if d.up { 1 } else { -1 };
                            }
                        }
                    }
                }
            }
        }
    }
}

fn big_dripstones(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    use crate::shonyu::SHONYU;
    let mut rng = Rng::new((hash(cx, 67, cz, seed.n) as u64) << 32 | hash(cz, 71, cx, seed.n) as u64);
    let rock = |b: B| matches!(b, STONE | SLATE | SHONYU) || crate::ishi::natural(b);
    for _ in 0..rng.range(10, 49) {
        let (lx, lz) = (rng.range(2, 14) as usize, rng.range(2, 14) as usize);
        let y = rng.range(8, (hs[lz][lx] - 10).max(9)) as usize;
        let (want, up, down) = (rng.range(2, 7), rng.f() * 1.6 + 0.4, rng.f() * 1.1 + 0.4);
        if c.get(lx, y, lz) != AIR || cavern_at(seed, cx * 16 + lx as i32, y as i32, cz * 16 + lz as i32, hs[lz][lx]) != Cavern::Dripstone {
            continue;
        }
        let Some(floor) = (1..=30).map(|k| y.saturating_sub(k)).take_while(|&q| q > 1).find(|&q| c.get(lx, q, lz) != AIR) else { continue };
        let Some(ceil) = (1..=30).map(|k| y + k).take_while(|&q| q < H - 1).find(|&q| c.get(lx, q, lz) != AIR) else { continue };
        if !rock(c.get(lx, floor, lz)) || !rock(c.get(lx, ceil, lz)) {
            continue;
        }
        let gap = (ceil - floor) as f32;
        let edge = lx.min(15 - lx).min(lz).min(15 - lz) as i32;
        let radius = want.min((gap * 0.33) as i32).min(edge);
        if radius < 1 {
            continue;
        }
        for (base, dir, scale) in [(ceil as i32, -1i32, up), (floor as i32, 1, down)] {
            let height = (radius as f32 * scale * 2.0).max(1.0);
            for k in 0..height.ceil() as i32 {
                let rr = radius as f32 * (1.0 - k as f32 / height);
                let yy = base + dir * (k + 1);
                if !(2..H as i32 - 1).contains(&yy) {
                    break;
                }
                let span = rr.ceil() as i32;
                for dz in -span..=span {
                    for dx in -span..=span {
                        if ((dx * dx + dz * dz) as f32) > rr * rr {
                            continue;
                        }
                        let (qx, qz) = ((lx as i32 + dx) as usize, (lz as i32 + dz) as usize);
                        if matches!(c.get(qx, yy as usize, qz), AIR | WATER) {
                            set_m(c, qx, yy as usize, qz, SHONYU, 0);
                        }
                    }
                }
            }
        }
    }
}

/// Un placement de minerai de la generation 2 (les `placed_feature` ore_* de Minecraft 26.3, hauteurs decalees de
/// 64) : le bloc, les tirages par chunk (de `count.0` a `count.1`, un chunk sur `rarity`), la tranche de hauteur et
/// sa loi (en trapeze ou uniforme), la taille de l'amas et sa timidite a l'air.
struct OrePlace {
    ore: B,
    count: (i32, i32),
    rarity: i32,
    lo: i32,
    hi: i32,
    tri: bool,
    size: i32,
    shy: f32,
    /// Ou il pousse : partout, dans les montagnes, les canyons, les grottes moussues ; le cuivre devient plus gros
    /// dans les grottes a concretions.
    only: Where,
}

#[derive(Clone, Copy, PartialEq)]
enum Where {
    All,
    Mountains,
    Badlands,
    Mossy,
    Copper,
}

const fn ore(ore: B, n: i32, lo: i32, hi: i32, tri: bool, size: i32, shy: f32) -> OrePlace {
    OrePlace { ore, count: (n, n), rarity: 1, lo, hi, tri, size, shy, only: Where::All }
}

/// Les minerais de la generation 2, dans l'ordre de Minecraft (terre, gravier, charbon, fer, or, reiseki, diamant,
/// gunjō, akagane, puis ceux des pays : l'or des canyons, le maizōkin des montagnes, l'argile des grottes moussues).
const ORES: &[OrePlace] = &[
    ore(DIRT, 7, 64, 224, false, 33, 0.0),
    ore(GRAVEL, 14, 0, 383, false, 33, 0.0),
    ore(COAL_ORE, 30, 200, 383, false, 17, 0.0),
    ore(COAL_ORE, 20, 64, 256, true, 17, 0.5),
    ore(IRON_ORE, 90, 144, 448, true, 9, 0.0),
    ore(IRON_ORE, 10, 40, 120, true, 9, 0.0),
    ore(IRON_ORE, 10, 0, 136, false, 4, 0.0),
    ore(GOLD_ORE, 4, 0, 96, true, 9, 0.5),
    OrePlace { count: (0, 1), ..ore(GOLD_ORE, 0, 0, 16, false, 9, 0.5) },
    ore(VOLT_ORE, 4, 0, 79, false, 8, 0.0),
    ore(VOLT_ORE, 8, -32, 32, true, 8, 0.0),
    ore(DIAMOND_ORE, 7, -80, 80, true, 4, 0.5),
    ore(DIAMOND_ORE, 2, 0, 60, false, 8, 0.5),
    OrePlace { rarity: 9, ..ore(DIAMOND_ORE, 1, -80, 80, true, 12, 0.7) },
    ore(DIAMOND_ORE, 4, -80, 80, true, 8, 1.0),
    ore(GUNJO_ORE, 2, 32, 96, true, 7, 0.0),
    ore(GUNJO_ORE, 4, 0, 128, false, 7, 1.0),
    OrePlace { only: Where::Copper, ..ore(COPPER_ORE, 16, 48, 176, true, 10, 0.0) },
    OrePlace { only: Where::Badlands, ..ore(GOLD_ORE, 50, 96, 320, false, 9, 0.0) },
    OrePlace { only: Where::Mountains, ..ore(crate::maizokin::MAIZOKIN, 100, 48, 544, true, 3, 0.0) },
    OrePlace { only: Where::Mossy, ..ore(NENDO, 46, 0, 320, false, 33, 0.0) },
];

/// Les pays a maizōkin (ceux de `ore_emerald`) : les monts battus des vents, l'alpage, le bosquet, les pentes, les pics,
/// le bois de sakura, et nos terres volcaniques (la moitie des pics de pierre).
fn mountain(p: Pays) -> bool {
    matches!(p, Pays::WindsweptHills | Pays::WindsweptGravellyHills | Pays::WindsweptForest | Pays::Meadow | Pays::Grove | Pays::SnowySlopes | Pays::JaggedPeaks | Pays::FrozenPeaks | Pays::StonyPeaks | Pays::CherryGrove | Pays::Volcano)
}

/// La hauteur d'un placement : en trapeze (deux tirages ajoutes) ou uniforme, bornes comprises.
fn ore_height(rng: &mut Rng, lo: i32, hi: i32, tri: bool) -> i32 {
    if tri {
        let k = hi - lo;
        let half = k / 2;
        lo + rng.range(0, k - half + 1) + rng.range(0, half + 1)
    } else {
        lo + rng.range(0, hi - lo + 1)
    }
}

/// Les minerais de la generation 2 (OreFeature de Minecraft) : chaque placement de chaque chunk a son propre tirage ;
/// un amas a la forme de Minecraft (`rock_blob`), ne prend que la pierre, l'ardoise et les roches (dans l'ardoise et
/// l'oya-ishi, le minerai garde la roche sombre) ; une case qui toucherait l'air y renonce selon sa timidite. On
/// rejoue les amas des huit chunks voisins qui debordent sur celui-ci.
pub(crate) fn ores_deep(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    let here = |p: [i32; 3]| (0..16).contains(&(p[0] - x0)) && (0..16).contains(&(p[2] - z0)) && (1..H as i32 - 1).contains(&p[1]);
    let airy = |c: &Chunk, p: [i32; 3]| {
        [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d| {
            let q = [p[0] + d[0], p[1] + d[1], p[2] + d[2]];
            here(q) && c.get((q[0] - x0) as usize, q[1] as usize, (q[2] - z0) as usize) == AIR
        })
    };
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let lands = |x: i32, z: i32| natural_pays(seed, x, z);
            for (k, place) in ORES.iter().enumerate() {
                let mut rng = Rng::new((hash(ncx, 500 + k as i32, ncz, seed.wrapping_add(500)) as u64) << 32 | hash(ncz, 700 + k as i32, ncx, seed.n) as u64);
                if place.rarity > 1 && rng.range(0, place.rarity) != 0 {
                    continue;
                }
                let n = place.count.0 + rng.range(0, place.count.1 - place.count.0 + 1);
                for _ in 0..n {
                    let at = [ncx * 16 + rng.range(0, 16), ore_height(&mut rng, place.lo, place.hi, place.tri), ncz * 16 + rng.range(0, 16)];
                    let sub = (rng.next() as u64) << 32 | rng.next() as u64;
                    // Trop loin de ce chunk pour y deborder, ou hors du monde : rien a faire ici.
                    let reach = place.size / 8 + place.size / 16 + 3;
                    if at[0] < x0 - reach || at[0] >= x0 + 16 + reach || at[2] < z0 - reach || at[2] >= z0 + 16 + reach || at[1] < -reach || at[1] >= H as i32 + reach {
                        continue;
                    }
                    let ground = || if (ncx, ncz) == (cx, cz) { hs[(at[2] - z0) as usize][(at[0] - x0) as usize] } else { column_pays(seed, at[0], at[2]).0 };
                    let mut size = place.size;
                    match place.only {
                        Where::All => {}
                        Where::Mountains if !mountain(lands(at[0], at[2])) => continue,
                        Where::Badlands if !matches!(lands(at[0], at[2]), Pays::Badlands | Pays::ErodedBadlands | Pays::WoodedBadlands) => continue,
                        Where::Mossy if cavern_at(seed, at[0], at[1], at[2], ground()) != Cavern::Mossy => continue,
                        Where::Copper if cavern_at(seed, at[0], at[1], at[2], ground()) == Cavern::Dripstone => size = 20,
                        _ => {}
                    }
                    let mut sub = Rng::new(sub);
                    // n° 114 : seulement les cases de ce chunk.
                    let clip = ([x0 - at[0], 1 - at[1], z0 - at[2]], [x0 + 15 - at[0], H as i32 - 2 - at[1], z0 + 15 - at[2]]);
                    for d in rock_blob_dans(&mut sub, size, Some(clip)) {
                        let p = [at[0] + d[0], at[1] + d[1], at[2] + d[2]];
                        if !here(p) {
                            continue;
                        }
                        let (lx, y, lz) = ((p[0] - x0) as usize, p[1] as usize, (p[2] - z0) as usize);
                        let cur = c.get(lx, y, lz);
                        if !(cur == STONE || cur == SLATE || crate::ishi::natural(cur)) {
                            continue;
                        }
                        if place.shy > 0.0 && airy(c, p) && (place.shy >= 1.0 || (hash(p[0], p[1], p[2], seed.wrapping_add(510 + k as u32)) % 1000) as f32 / 1000.0 < place.shy) {
                            continue;
                        }
                        let dark = (cur == SLATE || cur == crate::ishi::block(crate::ishi::OYA)) && !matches!(place.ore, DIRT | GRAVEL | NENDO);
                        set_m(c, lx, y, lz, place.ore, dark as u8);
                    }
                }
            }
        }
    }
}

/// Une veine geante (OreVeinifier de Minecraft 26.3) en (`x`, `y`, `z`), dans la pierre : un bruit lent choisit
/// l'akagane (de 64 a 114, de 0 a 50 dans Minecraft) ou le fer (de 4 a 56, de −60 a −8) ; la veine suit les
/// crêtes de deux bruits, plus pleine au coeur ; on y trouve le minerai (et une fois sur cinquante son bloc brut) ou
/// la roche qui l'accompagne : le mikage-ishi avec l'akagane, l'oya-ishi avec le fer.
fn ore_vein(seed: Seed, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
    let copper = (64..=114).contains(&y);
    if !copper && !(4..=56).contains(&y) {
        return None;
    }
    let (fx, fy, fz) = (x as f64, y as f64, z as f64);
    let toggle = noise3(fx * 0.006, fy * 0.006, fz * 0.006, seed.wrapping_add(120)) * 1.6;
    if (copper && toggle <= 0.0) || (!copper && toggle >= 0.0) {
        return None;
    }
    let (lo, hi) = if copper { (64, 114) } else { (4, 56) };
    let edge = (y - lo).min(hi - y) as f32;
    let strength = toggle.abs();
    if strength + (-0.2 + 0.2 * (edge / 20.0).min(1.0)) < 0.4 {
        return None;
    }
    let r = hash(x, y, z, seed.wrapping_add(121));
    if (r % 1000) as f32 / 1000.0 > 0.7 {
        return None;
    }
    let ridge = noise3(fx * 0.031, fy * 0.031, fz * 0.031, seed.wrapping_add(122)).abs().max(noise3(fx * 0.031, fy * 0.031, fz * 0.031, seed.wrapping_add(123)).abs());
    if ridge >= 0.08 {
        return None;
    }
    let fill = 0.1 + 0.2 * ((strength - 0.4) / 0.2).clamp(0.0, 1.0);
    let roll = ((r >> 10) % 1000) as f32 / 1000.0;
    if roll < fill && noise3(fx * 0.031, fy * 0.031, fz * 0.031, seed.wrapping_add(124)) > -0.3 {
        let raw = (r >> 20) % 50 == 0;
        return Some(match (copper, raw) {
            (true, true) => (RAW_COPPER_BLOCK, 0),
            (true, false) => (COPPER_ORE, 0),
            (false, true) => (RAW_IRON_BLOCK, 0),
            (false, false) => (IRON_ORE, 1),
        });
    }
    Some((crate::ishi::block(if copper { crate::ishi::MIKAGE } else { crate::ishi::OYA }), 0))
}

/// Les lacs de lave (`lake_lava_underground`, un chunk sur 9, et `lake_lava_surface`, un sur 200) : sous terre, de
/// 64 a 383, on descend (32 cases au plus) jusqu'a un sol, a cinq cases au moins sous la surface ; en surface, au
/// sol du milieu du chunk. Le lac (LakeFeature) : quatre a sept ellipsoides dans une boite de 16 x 8 x 16 (ici celle
/// du chunk), la lave dans la moitie basse, l'air au-dessus ; il renonce si son bord touche un liquide en haut ou du
/// vide en bas ; ses bords bas (et la moitie des hauts) deviennent pierre.
/// G64 : le relief tel que le voient tous les chunks (la densite, la roche-mere, la mer et les nappes ; ni galeries
/// ni structures), pour les ouvrages qui touchent les chunks voisins : chaque chunk en tire les memes decisions.
pub(crate) struct Relief {
    seed: Seed,
    /// n° 114 : chaque colonne n'est lue qu'aux blocs demandes.
    cols: std::collections::HashMap<(i32, i32), crate::chikei::Colonne>,
}

impl Relief {
    pub(crate) fn new(seed: Seed) -> Self {
        Relief { seed, cols: std::collections::HashMap::new() }
    }
    fn col(&mut self, x: i32, z: i32) -> &crate::chikei::Colonne {
        let seed = self.seed;
        self.cols.entry((x, z)).or_insert_with(|| crate::chikei::Colonne::new(seed, x, z))
    }
    /// Le plus haut bloc plein.
    pub(crate) fn top(&mut self, x: i32, z: i32) -> i32 {
        self.col(x, z).top()
    }
    pub(crate) fn get(&mut self, x: i32, y: i32, z: i32) -> B {
        if !(0..H as i32).contains(&y) {
            return AIR;
        }
        let (seed, sea) = (self.seed, self.seed.sea());
        if crate::chikei::bedrock(seed.n, x, y, z) {
            return BEDROCK;
        }
        let col = self.col(x, z);
        let (d, h) = (col.d(y as usize), col.top());
        if d > 0.0 {
            if y == h {
                GRASS
            } else if y > h - 4 {
                DIRT
            } else {
                STONE
            }
        } else if y > h {
            if y <= sea {
                WATER
            } else {
                AIR
            }
        } else {
            match crate::chikei::aquifer_mc(seed, x, y, z, d as f64) {
                0 => AIR,
                1 => WATER,
                2 => LAVA,
                _ => STONE,
            }
        }
    }
}

/// G72 : le monde ou court la sasayaki-goke de la generation : les chunks creuses sans decor (`carved`), et par-dessus
/// ce que les charges y ont change (les regles de `server::goke`, celles de SculkSpreader, avec les chiffres de son etalement en
/// generation : pousse a 50, rayon sans pousse de 1, usure une fois sur 5 puis une sur 10).
struct GokeWorld {
    seed: Seed,
    chunks: std::cell::RefCell<std::collections::HashMap<(i32, i32), std::rc::Rc<Chunk>>>,
    over: std::cell::RefCell<std::collections::HashMap<[i32; 3], (B, u8)>>,
}

impl GokeWorld {
    const GROWTH_COST: i32 = 50;
    const NO_GROWTH: f64 = 1.0;
    const DECAY_RATE: i32 = 5;
    const EXTRA_DECAY: i32 = 10;

    fn new(seed: Seed) -> Self {
        GokeWorld { seed, chunks: Default::default(), over: Default::default() }
    }
    fn get(&self, p: [i32; 3]) -> (B, u8) {
        if let Some(v) = self.over.borrow().get(&p) {
            return *v;
        }
        if !(0..H as i32).contains(&p[1]) {
            return (AIR, 0);
        }
        let k = (p[0] >> 4, p[2] >> 4);
        let c = self.chunks.borrow_mut().entry(k).or_insert_with(|| carved(self.seed, k.0, k.1)).clone();
        let i = idx((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
        (c.b[i], c.m[i])
    }
    fn set(&self, p: [i32; 3], b: B, m: u8) {
        self.over.borrow_mut().insert(p, (b, m));
    }
    /// Ajoute la face `f` a la case `q` si elle y tient (de l'air, de l'eau calme, une veine sans cette face).
    fn vein(&self, q: [i32; 3], f: [i32; 3]) -> bool {
        use crate::goke::SUJI;
        use crate::hotaru::{bit, ALL};
        let (b, m) = self.get(q);
        let base = match b {
            AIR => 0,
            WATER if m == 0 => 0,
            SUJI if m & bit(f) == 0 => m & ALL,
            _ => return false,
        };
        let get = |p: [i32; 3]| self.get(p);
        if !crate::goke::vein_face(get, q, f) || !crate::hotaru::attach(&get, q, f) {
            return false;
        }
        self.set(q, SUJI, base | bit(f));
        true
    }
    fn veins_in(&self, p: [i32; 3]) {
        for d in crate::signal::DIRS6 {
            self.vein(p, d);
        }
    }
    /// Des veines autour d'une case de mousse (MultifaceSpreader.spreadAll).
    fn veins_around(&self, p: [i32; 3]) {
        use crate::signal::{add, neg, DIRS6};
        for d in DIRS6 {
            if crate::blocks::opaque(self.get(add(p, d)).0) {
                continue;
            }
            for e in DIRS6 {
                if (0..3).any(|a| d[a] != 0 && e[a] != 0) {
                    continue;
                }
                let _ = self.vein(add(add(p, d), e), neg(d)) || self.vein(add(p, d), e);
            }
        }
    }
    /// Une veine change en mousse la premiere pierre qu'elle touche (SculkVeinBlock.attemptPlaceSculk).
    fn convert(&self, p: [i32; 3]) -> bool {
        use crate::goke::SUJI;
        use crate::hotaru::{bit, ALL};
        use crate::signal::{add, neg, DIRS6};
        let (SUJI, m) = self.get(p) else { return false };
        for d in DIRS6 {
            if m & bit(d) == 0 {
                continue;
            }
            let q = add(p, d);
            if !crate::goke::replaceable(self.get(q).0) {
                continue;
            }
            self.set(q, crate::sasayaki::GOKE, 0);
            self.veins_around(q);
            for e in DIRS6 {
                let n = add(q, e);
                if let (SUJI, nm) = self.get(n) {
                    let left = nm & ALL & !bit(neg(e));
                    self.set(n, if left == 0 { AIR } else { SUJI }, left);
                }
            }
            return true;
        }
        false
    }
    /// Une charge quitte une veine : les faces posees sur la mousse s'en vont (SculkVeinBlock.onDischarged).
    fn discharged(&self, p: [i32; 3]) {
        use crate::goke::SUJI;
        use crate::hotaru::{bit, ALL};
        let (SUJI, m) = self.get(p) else { return };
        let mut left = m & ALL;
        for d in crate::signal::DIRS6 {
            if left & bit(d) != 0 && self.get(crate::signal::add(p, d)).0 == crate::sasayaki::GOKE {
                left &= !bit(d);
            }
        }
        if left != m & ALL {
            self.set(p, if left == 0 { AIR } else { SUJI }, left);
        }
    }
    /// Ou saute la charge (ChargeCursor.getValidMovementPos).
    fn next(&self, p: [i32; 3], rng: &mut Rng) -> Option<[i32; 3]> {
        use crate::signal::{add, DIRS6};
        let mut moves = crate::goke::moves();
        for i in (1..moves.len()).rev() {
            let j = rng.range(0, i as i32 + 1) as usize;
            moves.swap(i, j);
        }
        let mut target = None;
        for v in moves {
            let q = add(p, v);
            let (b, m) = self.get(q);
            if !crate::goke::carries(b) || !self.unobstructed(p, v) {
                continue;
            }
            target = Some(q);
            if b == crate::goke::SUJI && DIRS6.iter().any(|d| m & crate::hotaru::bit(*d) != 0 && crate::goke::replaceable(self.get(add(q, *d)).0)) {
                break;
            }
        }
        target
    }
    fn unobstructed(&self, p: [i32; 3], v: [i32; 3]) -> bool {
        if v[0].abs() + v[1].abs() + v[2].abs() == 1 {
            return true;
        }
        (0..3).filter(|a| v[*a] != 0).any(|a| {
            let mut s = [0; 3];
            s[a] = v[a];
            !crate::blocks::opaque(self.get(crate::signal::add(p, s)).0)
        })
    }
    /// Une pousse peut-elle naitre sur la mousse en `p` (SculkBlock.canPlaceGrowth).
    fn can_grow(&self, p: [i32; 3]) -> bool {
        let (b, m) = self.get([p[0], p[1] + 1, p[2]]);
        if !(b == AIR || (b == WATER && m == 0)) {
            return false;
        }
        let mut n = 0;
        for dx in -4..=4 {
            for dy in 0..=2 {
                for dz in -4..=4 {
                    let b = self.get([p[0] + dx, p[1] + dy, p[2] + dz]).0;
                    if crate::sasayaki::is_sensor(b) || b == crate::sasayaki::SAKEBI {
                        n += 1;
                    }
                }
            }
        }
        n <= 2
    }
    /// La charge sur la mousse (SculkBlock.attemptUseCharge) : une pousse au prix de 50 (un sakebi-goke qui appelle
    /// Kuraoni une fois sur onze), sinon l'usure.
    fn use_on_moss(&self, c: &crate::goke::Cursor, origin: [i32; 3], rng: &mut Rng) -> i32 {
        let i = c.charge;
        if i == 0 || rng.range(0, Self::DECAY_RATE) != 0 {
            return i;
        }
        let d = (((c.pos[0] - origin[0]).pow(2) + (c.pos[1] - origin[1]).pow(2) + (c.pos[2] - origin[2]).pow(2)) as f64).sqrt();
        let close = d < Self::NO_GROWTH;
        if !close && self.can_grow(c.pos) {
            if rng.range(0, Self::GROWTH_COST) < i {
                let up = [c.pos[0], c.pos[1] + 1, c.pos[2]];
                if rng.range(0, crate::goke::SHRIEKER_ODDS) == 0 {
                    self.set(up, crate::sasayaki::SAKEBI, crate::sasayaki::SUMMON);
                } else {
                    self.set(up, crate::sasayaki::MIMI, 0);
                }
            }
            return (i - Self::GROWTH_COST).max(0);
        }
        if rng.range(0, Self::EXTRA_DECAY) != 0 {
            i
        } else {
            let g = ((d - Self::NO_GROWTH).powi(2) / (24.0 - Self::NO_GROWTH).powi(2)).min(1.0);
            i - if close { 1 } else { ((i as f64 * g * 0.5) as i32).max(1) }
        }
    }
    /// Un pas d'une charge (ChargeCursor.update) ; en generation, elle s'eteint a quinze blocs de son depart.
    fn step(&self, c: &mut crate::goke::Cursor, origin: [i32; 3], rng: &mut Rng) {
        use crate::goke::SUJI;
        if c.delay > 0 {
            c.delay -= 1;
            return;
        }
        match self.get(c.pos).0 {
            crate::sasayaki::GOKE => self.veins_around(c.pos),
            SUJI => {}
            _ => self.veins_in(c.pos),
        }
        let b = self.get(c.pos).0;
        c.charge = match b {
            crate::sasayaki::GOKE => self.use_on_moss(c, origin, rng),
            SUJI => {
                if self.convert(c.pos) {
                    c.charge - 1
                } else if rng.range(0, Self::DECAY_RATE) == 0 {
                    c.charge / 2
                } else {
                    c.charge
                }
            }
            _ if c.decay > 0 => c.charge,
            _ => 0,
        };
        if c.charge <= 0 {
            self.discharged(c.pos);
            return;
        }
        if let Some(next) = self.next(c.pos, rng) {
            self.discharged(c.pos);
            c.pos = next;
            if (next[0] - origin[0]).pow(2) + (next[2] - origin[2]).pow(2) >= 15 * 15 {
                c.charge = 0;
                return;
            }
        }
        c.decay = if crate::goke::carries(b) { 1 } else { c.decay.saturating_sub(1) };
        c.delay = 1;
    }
    /// Une plaque (SculkPatchFeature, sculk_patch_deep_dark : 10 charges de 32, 64 essais, une haha-goke une fois sur
    /// deux sur un sol plein).
    fn patch(&self, o: [i32; 3], rng: &mut Rng) {
        use crate::sasayaki::{HAHA, MIMI, SAKEBI};
        let (b, m) = self.get(o);
        let sculk = crate::goke::carries(b) || matches!(b, MIMI | SAKEBI | HAHA);
        let open = (b == AIR || (b == WATER && m == 0)) && crate::signal::DIRS6.iter().any(|d| crate::blocks::opaque(self.get(crate::signal::add(o, *d)).0));
        if !sculk && !open {
            return;
        }
        let mut cursors: Vec<crate::goke::Cursor> = (0..10).map(|_| crate::goke::Cursor::new(o, 32)).collect();
        for _ in 0..64 {
            for c in cursors.iter_mut() {
                self.step(c, o, rng);
            }
            let mut merged: Vec<crate::goke::Cursor> = Vec::new();
            for c in cursors.into_iter().filter(|c| c.charge > 0) {
                match merged.iter_mut().find(|m| m.pos == c.pos) {
                    Some(m) => m.charge = (m.charge + c.charge).min(crate::goke::MAX_CHARGE),
                    None => merged.push(c),
                }
            }
            cursors = merged;
            if cursors.is_empty() {
                break;
            }
        }
        if rng.f() <= 0.5 && crate::blocks::opaque(self.get([o[0], o[1] - 1, o[2]]).0) {
            self.set(o, HAHA, 0);
        }
    }
    /// Une veine (MultifaceGrowthFeature, sculk_vein : sol, plafond et murs, 20 cases de recherche, sur la pierre
    /// et ses cousines), qui s'etend aussitot d'un cote.
    fn vein_growth_at(&self, o: [i32; 3], rng: &mut Rng) {
        use crate::signal::{add, neg, DIRS6};
        let airy = |(b, m): (B, u8)| b == AIR || (b == WATER && m == 0);
        if !airy(self.get(o)) {
            return;
        }
        let shuffled = |rng: &mut Rng, skip: Option<[i32; 3]>| {
            let mut v: Vec<[i32; 3]> = DIRS6.iter().copied().filter(|d| Some(*d) != skip).collect();
            for i in (1..v.len()).rev() {
                let j = rng.range(0, i as i32 + 1) as usize;
                v.swap(i, j);
            }
            v
        };
        let dirs = shuffled(rng, None);
        if self.vein_place(o, &dirs, rng) {
            return;
        }
        for d in &dirs {
            let others = shuffled(rng, Some(neg(*d)));
            let mut q = o;
            for _ in 0..20 {
                q = add(q, *d);
                let here = self.get(q);
                if !airy(here) && here.0 != crate::goke::SUJI {
                    break;
                }
                if self.vein_place(q, &others, rng) {
                    return;
                }
            }
        }
    }
    fn vein_place(&self, p: [i32; 3], dirs: &[[i32; 3]], rng: &mut Rng) -> bool {
        use crate::signal::{add, neg, DIRS6};
        let base = |b: B| matches!(b, STONE | SLATE) || crate::ishi::natural(b) || b == crate::shonyu::SHONYU;
        for d in dirs {
            if !base(self.get(add(p, *d)).0) {
                continue;
            }
            if !self.vein(p, *d) {
                return false;
            }
            let mut es: Vec<[i32; 3]> = DIRS6.iter().copied().filter(|e| (0..3).all(|a| e[a] == 0 || d[a] == 0)).collect();
            for i in (1..es.len()).rev() {
                let j = rng.range(0, i as i32 + 1) as usize;
                es.swap(i, j);
            }
            for e in es {
                if self.vein(p, e) || self.vein(add(p, e), *d) || self.vein(add(add(p, e), *d), neg(e)) {
                    break;
                }
            }
            return true;
        }
        false
    }
}

/// G72 : ce que les sombres profondeurs d'un chunk source posent (sculk_vein, 204 a 250 essais, puis
/// sculk_patch_deep_dark, 256 essais, de la cote 0 a 320, la ou le paysage est Kurayami), simule seul sur le relief
/// commun : les cases changees, dans les trois chunks de cote autour de lui.
fn deep_dark_cells(seed: Seed, ncx: i32, ncz: i32) -> std::rc::Rc<Vec<([i32; 3], B, u8)>> {
    type Key = (u32, u8, u8, i32, i32);
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<Key, std::rc::Rc<Vec<([i32; 3], B, u8)>>>> = Default::default();
    }
    let key = (seed.n, seed.kind(), seed.gen(), ncx, ncz);
    if let Some(v) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return v;
    }
    let (x0, z0) = (ncx * 16, ncz * 16);
    // Pas de Kurayami sans une erosion tres basse : on regarde les coins et le milieu avant de tout simuler.
    let deep = [(0, 0), (15, 0), (0, 15), (15, 15), (8, 8)].iter().any(|(a, b)| crate::chikei::climate(seed, x0 + a, z0 + b).e < -0.3);
    let mut out = Vec::new();
    if deep {
        let world = GokeWorld::new(seed);
        let mut rng = Rng::new(hash(ncx, 0x5c01, ncz, seed.n.wrapping_add(0x5c01)) as u64 | 1);
        let tries = |rng: &mut Rng, n: i32, f: &dyn Fn(&GokeWorld, [i32; 3], &mut Rng)| {
            for _ in 0..n {
                let p = [x0 + rng.range(0, 16), rng.range(0, 321), z0 + rng.range(0, 16)];
                let mut one = Rng::new(rng.next() as u64 | 1);
                if cavern_at(seed, p[0], p[1], p[2], 0) == Cavern::Kurayami {
                    f(&world, p, &mut one);
                }
            }
        };
        let veins = rng.range(204, 251);

        tries(&mut rng, veins, &|w, p, r| w.vein_growth_at(p, r));
        tries(&mut rng, 256, &|w, p, r| w.patch(p, r));
        let over = world.over.into_inner();
        out = over.into_iter().filter(|(p, (b, _))| *b != AIR && (x0 - 16..x0 + 32).contains(&p[0]) && (z0 - 16..z0 + 32).contains(&p[2])).map(|(p, (b, m))| (p, b, m)).collect();
        out.sort_by_key(|e| (e.0[1], e.0[2], e.0[0]));
    }
    let v = std::rc::Rc::new(out);
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert(key, v.clone());
    });
    v
}

/// G72 : la sasayaki-goke des sombres profondeurs dans ce chunk : ce que posent les neuf chunks sources qui le
/// touchent ; la ou deux se recouvrent, la pousse l'emporte sur la mousse, la mousse sur la veine.
fn deep_dark(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    use crate::sasayaki::{GOKE, HAHA, MIMI, SAKEBI};
    let (x0, z0) = (cx * 16, cz * 16);
    let rank = |b: B| match b {
        HAHA | MIMI | SAKEBI => 3,
        GOKE => 2,
        _ => 1,
    };
    let mut best: std::collections::HashMap<[i32; 3], (B, u8)> = std::collections::HashMap::new();
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            for &(p, b, m) in deep_dark_cells(seed, ncx, ncz).iter() {
                if !(x0..x0 + 16).contains(&p[0]) || !(z0..z0 + 16).contains(&p[2]) || !(1..H as i32 - 1).contains(&p[1]) {
                    continue;
                }
                let e = best.entry(p).or_insert((b, m));
                if rank(b) > rank(e.0) {
                    *e = (b, m);
                }
            }
        }
    }
    let mut cells: Vec<([i32; 3], (B, u8))> = best.into_iter().collect();
    cells.sort_by_key(|e| (e.0[1], e.0[2], e.0[0]));
    for (p, (b, m)) in cells {
        let (lx, y, lz) = ((p[0] - x0) as usize, p[1] as usize, (p[2] - z0) as usize);
        let here = c.get(lx, y, lz);
        let ok = match b {
            GOKE => crate::goke::replaceable(here),
            HAHA => here == AIR || here == WATER || crate::goke::replaceable(here),
            _ => here == AIR || here == WATER || here == crate::goke::SUJI,
        };
        if ok {
            set_m(c, lx, y, lz, b, m);
        }
    }
}

/// G64 : les lacs de lave de Minecraft (lake_lava_underground, un chunk sur 9 ; lake_lava_surface, un sur 200) en
/// generation 4 : le depart tire n'importe ou dans le chunk ; sous terre, cherche sur 32 cases vers le bas une case
/// qui n'est pas de l'air, a cinq cases au moins sous le sol ; en surface, sur le sol ou la mer. La boite du lac (16 ×
/// 8 × 16) part de la et deborde sur les chunks voisins (vers +x et +z) : les chunks de l'ouest et du nord rejouent
/// les leurs, et le bord se verifie sur le relief commun.
fn lava_lakes_mc(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let mut relief = Relief::new(seed);
    for ncz in cz - 1..=cz {
        for ncx in cx - 1..=cx {
            let mut rng = Rng::new((hash(ncx, 83, ncz, seed.wrapping_add(83)) as u64) << 32 | hash(ncz, 84, ncx, seed.n) as u64);
            for surface in [false, true] {
                let roll = rng.range(0, if surface { 200 } else { 9 });
                let (x, z) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                let y = rng.range(64, 384);
                let sub = rng.next();
                if roll != 0 {
                    continue;
                }
                let top = relief.top(x, z);
                let p = if surface {
                    top.max(seed.sea()) + 1
                } else {
                    let mut q = y;
                    let mut found = None;
                    for step in 0..=32 {
                        if q - 5 >= 0 && relief.get(x, q, z) != AIR {
                            found = Some(q);
                            break;
                        }
                        if step == 32 || q <= 0 {
                            break;
                        }
                        q -= 1;
                    }
                    match found {
                        Some(q) if q <= top - 5 => q,
                        _ => continue,
                    }
                };
                if p - 4 <= 4 || p + 4 >= H as i32 {
                    continue;
                }
                lake_mc(c, &mut relief, &mut Rng::new(sub as u64 | 1), [x, p - 4, z], LAVA, [cx * 16, cz * 16]);
            }
        }
    }
}

/// LakeFeature depuis le coin `o` de sa boite : la forme de quatre a sept boules, le bord lu sur le relief commun
/// (rien de liquide au-dessus de la ligne d'eau, du plein ou le meme liquide dessous), puis, dans ce chunk, l'air et
/// le liquide, et la pierre du bord (toujours sous la ligne, une fois sur deux au-dessus).
fn lake_mc(c: &mut Chunk, relief: &mut Relief, rng: &mut Rng, o: [i32; 3], fluid: B, w0: [i32; 2]) {
    let mut shape = vec![false; 16 * 8 * 16];
    let at = |x: usize, y: usize, z: usize| (x * 16 + z) * 8 + y;
    for _ in 0..rng.range(4, 8) {
        let (d, e, f) = (rng.d() * 6.0 + 3.0, rng.d() * 4.0 + 2.0, rng.d() * 6.0 + 3.0);
        let (g, h, k) = (rng.d() * (16.0 - d - 2.0) + 1.0 + d / 2.0, rng.d() * (8.0 - e - 4.0) + 2.0 + e / 2.0, rng.d() * (16.0 - f - 2.0) + 1.0 + f / 2.0);
        for x in 1..15 {
            for z in 1..15 {
                for y in 1..7 {
                    let (a, b, q) = ((x as f64 - g) / (d / 2.0), (y as f64 - h) / (e / 2.0), (z as f64 - k) / (f / 2.0));
                    if a * a + b * b + q * q < 1.0 {
                        shape[at(x, y, z)] = true;
                    }
                }
            }
        }
    }
    let rim = |x: usize, y: usize, z: usize| {
        !shape[at(x, y, z)] && ((x < 15 && shape[at(x + 1, y, z)]) || (x > 0 && shape[at(x - 1, y, z)]) || (z < 15 && shape[at(x, y, z + 1)]) || (z > 0 && shape[at(x, y, z - 1)]) || (y < 7 && shape[at(x, y + 1, z)]) || (y > 0 && shape[at(x, y - 1, z)]))
    };
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..8 {
                if !rim(x, y, z) {
                    continue;
                }
                let b = relief.get(o[0] + x as i32, o[1] + y as i32, o[2] + z as i32);
                if (y >= 4 && matches!(b, WATER | LAVA)) || (y < 4 && !solid(b, 0) && b != fluid) {
                    return;
                }
            }
        }
    }
    let local = |x: usize, z: usize| {
        let (lx, lz) = (o[0] + x as i32 - w0[0], o[2] + z as i32 - w0[1]);
        ((0..16).contains(&lx) && (0..16).contains(&lz)).then_some((lx as usize, lz as usize))
    };
    let keep = |b: B| matches!(b, BEDROCK | SPAWNER | CHEST);
    for x in 0..16 {
        for z in 0..16 {
            let Some((lx, lz)) = local(x, z) else { continue };
            for y in 0..8 {
                let wy = o[1] as usize + y;
                if shape[at(x, y, z)] && !keep(c.get(lx, wy, lz)) {
                    set_m(c, lx, wy, lz, if y >= 4 { AIR } else { fluid }, 0);
                }
            }
        }
    }
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..8 {
                if !rim(x, y, z) || !(y < 4 || rng.range(0, 2) != 0) {
                    continue;
                }
                let Some((lx, lz)) = local(x, z) else { continue };
                let wy = o[1] as usize + y;
                let b = c.get(lx, wy, lz);
                if solid(b, 0) && !keep(b) && !crate::woods::is_leaves(b) && !crate::woods::is_log(b) {
                    set_m(c, lx, wy, lz, STONE, 0);
                }
            }
        }
    }
}

fn lava_lakes(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let mut rng = Rng::new((hash(cx, 83, cz, seed.wrapping_add(83)) as u64) << 32 | hash(cz, 84, cx, seed.n) as u64);
    for surface in [false, true] {
        let rarity = if surface { 200 } else { 9 };
        let roll = rng.range(0, rarity);
        let y = rng.range(64, 384);
        if roll != 0 {
            continue;
        }
        let base = if surface {
            hs[8][8] + 1
        } else {
            let Some(floor) = (0..32).map(|k| y - k).take_while(|q| *q > 1).find(|q| c.get(8, *q as usize - 1, 8) != AIR) else { continue };
            if floor > hs[8][8] - 5 {
                continue;
            }
            floor
        };
        lake(c, &mut rng, base, LAVA);
    }
}

fn lake(c: &mut Chunk, rng: &mut Rng, base: i32, fluid: B) {
    let oy = base - 4;
    if oy <= 4 || oy + 8 >= H as i32 {
        return;
    }
    let mut shape = vec![false; 16 * 8 * 16];
    let at = |x: usize, y: usize, z: usize| (x * 16 + z) * 8 + y;
    for _ in 0..rng.range(4, 8) {
        let (d, e, f) = (rng.d() * 6.0 + 3.0, rng.d() * 4.0 + 2.0, rng.d() * 6.0 + 3.0);
        let (g, h, k) = (rng.d() * (16.0 - d - 2.0) + 1.0 + d / 2.0, rng.d() * (8.0 - e - 4.0) + 2.0 + e / 2.0, rng.d() * (16.0 - f - 2.0) + 1.0 + f / 2.0);
        for x in 1..15 {
            for z in 1..15 {
                for y in 1..7 {
                    let (a, b, q) = ((x as f64 - g) / (d / 2.0), (y as f64 - h) / (e / 2.0), (z as f64 - k) / (f / 2.0));
                    if a * a + b * b + q * q < 1.0 {
                        shape[at(x, y, z)] = true;
                    }
                }
            }
        }
    }
    let rim = |x: usize, y: usize, z: usize| {
        !shape[at(x, y, z)] && ((x < 15 && shape[at(x + 1, y, z)]) || (x > 0 && shape[at(x - 1, y, z)]) || (z < 15 && shape[at(x, y, z + 1)]) || (z > 0 && shape[at(x, y, z - 1)]) || (y < 7 && shape[at(x, y + 1, z)]) || (y > 0 && shape[at(x, y - 1, z)]))
    };
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..8 {
                if !rim(x, y, z) {
                    continue;
                }
                let b = c.get(x, oy as usize + y, z);
                let liquid = matches!(b, WATER | LAVA);
                if (y >= 4 && liquid) || (y < 4 && !solid(b, 0) && b != fluid) {
                    return;
                }
            }
        }
    }
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..8 {
                if shape[at(x, y, z)] && c.get(x, oy as usize + y, z) != BEDROCK {
                    set_m(c, x, oy as usize + y, z, if y >= 4 { AIR } else { fluid }, 0);
                }
            }
        }
    }
    for x in 0..16 {
        for z in 0..16 {
            for y in 0..8 {
                if rim(x, y, z) && (y < 4 || rng.range(0, 2) != 0) && solid(c.get(x, oy as usize + y, z), 0) && c.get(x, oy as usize + y, z) != BEDROCK {
                    set_m(c, x, oy as usize + y, z, STONE, 0);
                }
            }
        }
    }
}

/// Les rochers moussus des vieilles forets de sugi (`forest_rock`, BlockBlobFeature) : deux par chunk ; du sol, on
/// descend tant que le dessous n'est ni terre ni roche, puis trois boules de pierre de muraille moussue, chacune un
/// peu a cote et plus bas que la precedente.
fn forest_rocks(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], lands: &[[Pays; 16]; 16]) {
    let mut rng = Rng::new((hash(cx, 85, cz, seed.wrapping_add(85)) as u64) << 32 | hash(cz, 86, cx, seed.n) as u64);
    let rock = crate::ishi::block(crate::ishi::MURAILLE_MOUSSUE);
    for _ in 0..2 {
        let (lx, lz) = (rng.range(3, 13), rng.range(3, 13));
        if !matches!(lands[lz as usize][lx as usize], Pays::OldGrowthPineTaiga | Pays::OldGrowthSpruceTaiga) {
            continue;
        }
        let mut p = [lx, hs[lz as usize][lx as usize] + 1, lz];
        while p[1] > 3 {
            let below = c.get(p[0] as usize, p[1] as usize - 1, p[2] as usize);
            if below != AIR && (matches!(below, DIRT | GRASS | ARETSUCHI | STONE) || crate::ishi::natural(below)) {
                break;
            }
            p[1] -= 1;
        }
        for _ in 0..3 {
            let (i, j, k) = (rng.range(0, 2), rng.range(0, 2), rng.range(0, 2));
            let f = (i + j + k) as f32 * 0.333 + 0.5;
            for dx in -i..=i {
                for dy in -j..=j {
                    for dz in -k..=k {
                        let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                        if (dx * dx + dy * dy + dz * dz) as f32 <= f * f && (0..16).contains(&q[0]) && (0..16).contains(&q[2]) && (1..H as i32 - 1).contains(&q[1]) {
                            set_m(c, q[0] as usize, q[1] as usize, q[2] as usize, rock, 0);
                        }
                    }
                }
            }
            p = [p[0] - 1 + rng.range(0, 2), p[1] - rng.range(0, 2), p[2] - 1 + rng.range(0, 2)];
        }
    }
}

/// Les disques de sable (trois par chunk, rayon 2 a 6) et de gravier (un, rayon 2 a 5) sous l'eau (`disk_sand`,
/// `disk_gravel`) : au fond, si l'eau couvre le point, la terre et l'herbe d'un disque (deux cases au-dessus et au-
/// dessous du fond) changent ; le sable sur du vide devient sagan.
fn disks(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    let sagan = crate::ishi::block(crate::ishi::SAGAN);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new((hash(ncx, 87, ncz, seed.wrapping_add(87)) as u64) << 32 | hash(ncz, 88, ncx, seed.n) as u64);
            for (what, n, rmax) in [(SAND, 3, 6), (GRAVEL, 1, 5)] {
                for _ in 0..n {
                    let (px, pz) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                    let radius = rng.range(2, rmax + 1);
                    let ph = if (ncx, ncz) == (cx, cz) { hs[(pz - z0) as usize][(px - x0) as usize] } else { column_pays(seed, px, pz).0 };
                    if ph >= seed.sea() {
                        continue;
                    }
                    for dz in -radius..=radius {
                        for dx in -radius..=radius {
                            let (lx, lz) = (px + dx - x0, pz + dz - z0);
                            if dx * dx + dz * dz > radius * radius || !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                                continue;
                            }
                            for y in (ph - 2).max(1)..=(ph + 2).min(H as i32 - 2) {
                                let (ux, uy, uz) = (lx as usize, y as usize, lz as usize);
                                if matches!(c.get(ux, uy, uz), DIRT | GRASS) {
                                    let b = if what == SAND && c.get(ux, uy - 1, uz) == AIR { sagan } else { what };
                                    set_m(c, ux, uy, uz, b, 0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Meta d'une source posee par la generation : le serveur la fait couler des qu'il charge le chunk neuf.
pub const SPRING: u8 = 0x40;

/// Les sources des parois (`spring_water`, 25 par chunk de 0 a 256, et `spring_lava`, 20, tres basses) : une case
/// de roche (ou d'air) sous une roche et sur une roche, entouree de roche sur trois cotes et ouverte sur le
/// quatrieme, devient une source qui s'ecoule (SpringFeature : quatre roches, un trou).
fn springs(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let mut rng = Rng::new((hash(cx, 89, cz, seed.wrapping_add(89)) as u64) << 32 | hash(cz, 90, cx, seed.n) as u64);
    let rock = |b: B| matches!(b, STONE | SLATE | DIRT | SNOW | crate::kori::KONAYUKI | crate::kori::ASSHUKU) || crate::ishi::natural(b) || b == crate::ishi::block(crate::ishi::HOKAI);
    // G64 : en generation 4, les sources du bord du chunk aussi ; leurs voisins hors du chunk se lisent sur le relief.
    let edge = seed.gen() >= 4;
    let mut relief = Relief::new(seed);
    for (fluid, n) in [(WATER, 25), (LAVA, 20)] {
        for _ in 0..n {
            let (lx, lz) = (rng.range(0, 16), rng.range(0, 16));
            let y = if fluid == WATER {
                rng.range(0, 257)
            } else {
                // Tres biaisee vers le bas (VeryBiasedToBottomHeight, de 0 a 8 sous le haut, 8 de marge).
                let top = H as i32 - 8;
                let k = rng.range(8, top + 1);
                let l = rng.range(0, k);
                rng.range(0, l - 1 + 8 + 1)
            };
            if (!edge && (!(1..15).contains(&lx) || !(1..15).contains(&lz))) || !(2..H as i32 - 2).contains(&y) || y > hs[lz as usize][lx as usize] + 8 {
                continue;
            }
            let (ux, uy, uz) = (lx as usize, y as usize, lz as usize);
            let mut at = |dx: i32, dy: i32, dz: i32| {
                let (x, z) = (lx + dx, lz + dz);
                if (0..16).contains(&x) && (0..16).contains(&z) {
                    c.get(x as usize, (y + dy) as usize, z as usize)
                } else {
                    relief.get(cx * 16 + x, y + dy, cz * 16 + z)
                }
            };
            if !rock(at(0, 1, 0)) || !rock(at(0, -1, 0)) || !(at(0, 0, 0) == AIR || rock(at(0, 0, 0))) {
                continue;
            }
            let around = [at(1, 0, 0), at(-1, 0, 0), at(0, 0, 1), at(0, 0, -1), at(0, -1, 0)];
            let rocks = around.iter().filter(|b| rock(**b)).count();
            let holes = around.iter().filter(|b| **b == AIR).count();
            if rocks == 4 && holes == 1 {
                set_m(c, ux, uy, uz, fluid, SPRING);
            }
        }
    }
}

/// G62 : les plaques de vegetation des grottes moussues de Minecraft 26.3 (VegetationPatchFeature), en generation 4.
/// - Au plafond (`ceiling`, lush_caves_ceiling_vegetation, 125 essais par chunk) : une plaque de mousse de rayon 5 a
///   8, epaisse d'une ou deux cases, ou pend une liane hozuki courte une fois sur douze (cave_vine_in_moss : 0 a 3
///   cases, parfois 1 a 7, et son bout).
/// - Au sol, apres les lianes : les tapis d'argile (lush_caves_clay, 62 essais : un sur deux en mare, dont les cases
///   enclavees deviennent de l'eau), epais de trois cases (quatre, huit fois sur dix), et leurs fuki et akita-buki (5
///   et 10 %) ; puis la mousse (lush_caves_vegetation, 125 essais), d'une case, et ce qui y pousse huit fois sur dix
///   (moss_vegetation) ; enfin les kusudama pendus au plafond (spore_blossom, 25 essais).
/// Chaque essai part d'une case d'air tiree au hasard et cherche sur douze cases le plafond ou le sol, dans les
/// grottes moussues ; la plaque mesure chaque colonne sur cinq cases (deux pour l'argile seche). Une plaque deborde
/// de son chunk : on rejoue les essais des huit voisins, leur depart lu dans la densite du relief et les nappes, et
/// chaque colonne tire ses propres des.
fn lush_patches(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, ceiling: bool) {
    use crate::ishi::natural;
    use std::collections::HashMap;
    const AIRY: u8 = 0;
    const SOLID: u8 = 2;
    let (x0, z0) = (cx * 16, cz * 16);
    let top = (H as i32 - 2).min(320);
    let sea = seed.sea();
    let moss_soil = |b: B| matches!(b, STONE | SLATE | DIRT | GRASS | MOSS | DORO | FUYODO | ARETSUCHI | KINSHI | HOZUKI | HOZUKI_PLANT) || natural(b);
    let lush_soil = |b: B| moss_soil(b) || matches!(b, NENDO | GRAVEL | SAND);
    let get = |c: &Chunk, x: i32, y: i32, z: i32| {
        let (lx, lz) = (x - x0, z - z0);
        ((0..16).contains(&lx) && (0..16).contains(&lz) && (0..H as i32).contains(&y)).then(|| (c.get(lx as usize, y as usize, lz as usize), c.m[idx(lx as usize, y as usize, lz as usize)]))
    };
    // Le relief tel que le voient tous les chunks : la densite, la mer et les nappes (ni galeries ni structures).
    // n° 114 : les colonnes autour du chunk ne sont lues qu'aux blocs demandes.
    let mut cols: HashMap<(i32, i32), crate::chikei::Colonne> = HashMap::new();
    let mut world = |x: i32, y: i32, z: i32| -> u8 {
        if !(0..H as i32).contains(&y) {
            return 3;
        }
        let col = cols.entry((x, z)).or_insert_with(|| crate::chikei::Colonne::new(seed, x, z));
        let (d, h) = (col.d(y as usize), col.top());
        if d > 0.0 {
            SOLID
        } else if y > h {
            (y <= sea) as u8
        } else {
            match crate::chikei::aquifer_mc(seed, x, y, z, d as f64) {
                0 => AIRY,
                3 => SOLID,
                _ => 1,
            }
        }
    };
    // EnvironmentScanPlacement : depuis l'air, jusqu'a une case solide a douze pas au plus ; puis une case en deca.
    let mut origin = |p: [i32; 3], up: bool| -> Option<[i32; 3]> {
        let dir = if up { 1 } else { -1 };
        if world(p[0], p[1], p[2]) != AIRY {
            return None;
        }
        let mut y = p[1];
        for _ in 0..12 {
            y += dir;
            if world(p[0], y, p[2]) != AIRY {
                break;
            }
        }
        let o = [p[0], y - dir, p[2]];
        (world(p[0], y, p[2]) == SOLID && cavern_at(seed, o[0], o[1], o[2], 0) == Cavern::Mossy).then_some(o)
    };
    // La plaque, colonne par colonne dans ce chunk : (case de sol posee, des de la colonne).
    let patch = |c: &mut Chunk, salt: u32, o: [i32; 3], ground: B, soil: &dyn Fn(B) -> bool, depth: (i32, i32), bottom: f32, vertical: i32, edge: f32, up: bool| -> Vec<([i32; 3], Rng)> {
        let dir = if up { 1 } else { -1 };
        let r = Rng::new(salt as u64 | 1).range(4, 8) + 1;
        let mut surface = vec![];
        for dx in -r..=r {
            for dz in -r..=r {
                let (x, z) = (o[0] + dx, o[2] + dz);
                if !(x0..x0 + 16).contains(&x) || !(z0..z0 + 16).contains(&z) {
                    continue;
                }
                let mut rng = Rng::new(hash(x, salt as i32 & 0x7fff_ffff, z, seed.n.wrapping_add(0x105c)) as u64 | 1);
                let (ex, ez) = (dx.abs() == r, dz.abs() == r);
                if (ex && ez) || ((ex || ez) && (edge == 0.0 || rng.f() > edge)) {
                    continue;
                }
                let mut y = o[1];
                for _ in 0..vertical {
                    if get(c, x, y, z).map(|s| s.0) != Some(AIR) {
                        break;
                    }
                    y += dir;
                }
                for _ in 0..vertical {
                    match get(c, x, y, z) {
                        Some((b, _)) if b != AIR => y -= dir,
                        _ => break,
                    }
                }
                let side = if up { [0, -1, 0] } else { [0, 1, 0] };
                let Some((b, m)) = get(c, x, y + dir, z) else { continue };
                if get(c, x, y, z).map(|s| s.0) != Some(AIR) || !crate::tsuta::full_face(b, m, side) {
                    continue;
                }
                let n = rng.range(depth.0, depth.1 + 1) + (bottom > 0.0 && rng.f() < bottom) as i32;
                let mut at = y + dir;
                let mut placed = true;
                for i in 0..n {
                    let Some((b, _)) = get(c, x, at, z) else { break };
                    if b == ground {
                        continue;
                    }
                    if !soil(b) {
                        placed = i != 0;
                        break;
                    }
                    set_m(c, (x - x0) as usize, at as usize, (z - z0) as usize, ground, 0);
                    at += dir;
                }
                if placed {
                    surface.push(([x, y + dir, z], rng));
                }
            }
        }
        surface
    };
    // Les essais d'un chunk : (depart tire, des de la plaque) ; ceux qui ne peuvent toucher ce chunk sont ecartes.
    let tries = |ncx: i32, ncz: i32, salt: i32, n: usize| -> Vec<([i32; 3], u32)> {
        let mut rng = Rng::new(hash(ncx, salt, ncz, seed.n.wrapping_add(salt as u32)) as u64 | 1);
        (0..n)
            .map(|_| {
                let p = [ncx * 16 + rng.range(0, 16), rng.range(1, top), ncz * 16 + rng.range(0, 16)];
                (p, rng.next())
            })
            .filter(|(p, _)| p[0] >= x0 - 9 && p[0] < x0 + 25 && p[2] >= z0 - 9 && p[2] < z0 + 25)
            .collect()
    };
    let around = || (cz - 1..=cz + 1).flat_map(|ncz| (cx - 1..=cx + 1).map(move |ncx| (ncx, ncz)));
    let lx = |x: i32| (x - x0) as usize;
    let lz = |z: i32| (z - z0) as usize;
    let lit = |rng: &mut Rng| if rng.range(0, 5) == 0 { HOZUKI_LIT } else { 0 };
    if ceiling {
        for (ncx, ncz) in around() {
            for (p, salt) in tries(ncx, ncz, 0x105a, 125) {
                let Some(o) = origin(p, true) else { continue };
                for (s, mut rng) in patch(c, salt, o, MOSS, &moss_soil, (1, 2), 0.0, 5, 0.3, true) {
                    if rng.f() >= 0.08 {
                        continue;
                    }
                    let body = if rng.range(0, 6) < 5 { rng.range(0, 4) } else { rng.range(1, 8) };
                    let room = (0..=body).take_while(|k| get(c, s[0], s[1] - 1 - k, s[2]).map(|b| b.0) == Some(AIR)).count() as i32;
                    for k in 0..room {
                        let y = (s[1] - 1 - k) as usize;
                        if k + 1 < room {
                            let m = lit(&mut rng);
                            set_m(c, lx(s[0]), y, lz(s[2]), HOZUKI_PLANT, m);
                        } else {
                            let age = rng.range(23, 26) as u8;
                            let m = lit(&mut rng);
                            set_m(c, lx(s[0]), y, lz(s[2]), HOZUKI, age | m);
                        }
                    }
                }
            }
        }
        return;
    }
    for (ncx, ncz) in around() {
        for (p, salt) in tries(ncx, ncz, 0x105b, 62) {
            let Some(o) = origin(p, false) else { continue };
            let pool = salt >> 31 == 0;
            let surface = patch(c, salt, o, NENDO, &lush_soil, (3, 3), 0.8, if pool { 5 } else { 2 }, 0.7, false);
            let spots: Vec<([i32; 3], Rng)> = if pool {
                // WaterloggedVegetationPatchFeature : l'eau la ou les quatre cotes et le dessous tiennent (au bord du
                // chunk, on ne sait pas : pas d'eau).
                let sturdy = |c: &Chunk, p: [i32; 3], side: [i32; 3]| get(c, p[0], p[1], p[2]).is_some_and(|(b, m)| crate::tsuta::full_face(b, m, side));
                let wet: Vec<([i32; 3], Rng)> = surface
                    .into_iter()
                    .filter(|(p, _)| {
                        sturdy(c, [p[0] + 1, p[1], p[2]], [-1, 0, 0]) && sturdy(c, [p[0] - 1, p[1], p[2]], [1, 0, 0]) && sturdy(c, [p[0], p[1], p[2] + 1], [0, 0, -1]) && sturdy(c, [p[0], p[1], p[2] - 1], [0, 0, 1]) && sturdy(c, [p[0], p[1] - 1, p[2]], [0, 1, 0])
                    })
                    .collect();
                for (p, _) in &wet {
                    set_m(c, lx(p[0]), p[1] as usize, lz(p[2]), WATER, 0);
                }
                wet
            } else {
                surface.into_iter().map(|(p, r)| ([p[0], p[1] + 1, p[2]], r)).collect()
            };
            let chance = if pool { 0.1 } else { 0.05 };
            for (p, mut rng) in spots {
                if rng.f() < chance {
                    let r = rng.next();
                    dripleaf(c, lx(p[0]), p[1] as usize, lz(p[2]), r);
                }
            }
        }
    }
    for (ncx, ncz) in around() {
        for (p, salt) in tries(ncx, ncz, 0x105d, 125) {
            let Some(o) = origin(p, false) else { continue };
            for (s, mut rng) in patch(c, salt, o, MOSS, &moss_soil, (1, 1), 0.0, 5, 0.3, false) {
                if rng.f() >= 0.8 {
                    continue;
                }
                let (x, y, z) = (lx(s[0]), s[1] as usize + 1, lz(s[2]));
                if y + 1 >= H || c.get(x, y, z) != AIR {
                    continue;
                }
                match rng.range(0, 96) {
                    0..4 => c.set(x, y, z, SATSUKI_HANA),
                    4..11 => c.set(x, y, z, SATSUKI),
                    11..36 => c.set(x, y, z, MOSS_CARPET),
                    36..86 => c.set(x, y, z, TALLGRASS),
                    _ if c.get(x, y + 1, z) == AIR => {
                        c.set(x, y, z, KAYA);
                        set_m(c, x, y + 1, z, KAYA, crate::flowers::UPPER);
                    }
                    _ => {}
                }
            }
        }
    }
    // Les kusudama, dans ce chunk seul, sous un plafond plein.
    for (p, _) in tries(cx, cz, 0x105e, 25) {
        if !(x0..x0 + 16).contains(&p[0]) || !(z0..z0 + 16).contains(&p[2]) || get(c, p[0], p[1], p[2]).map(|s| s.0) != Some(AIR) {
            continue;
        }
        let mut y = p[1];
        for _ in 0..12 {
            if get(c, p[0], y + 1, p[2]).map(|s| s.0) != Some(AIR) {
                break;
            }
            y += 1;
        }
        let roof = get(c, p[0], y + 1, p[2]).is_some_and(|(b, m)| crate::tsuta::full_face(b, m, [0, -1, 0]));
        if roof && cavern_at(seed, p[0], y, p[2], 0) == Cavern::Mossy {
            c.set(lx(p[0]), y as usize, lz(p[2]), crate::flowers::KUSUDAMA);
        }
    }
}

/// Les tapis d'argile des grottes moussues : positif la ou le sol est d'argile, au-dessus de 0,4 au coeur des mares.
fn clay_patch(seed: Seed, x: i32, z: i32) -> f32 {
    noise2(x as f64 * 0.08, z as f64 * 0.08, seed.wrapping_add(79)) - 0.35
}

/// Les grandes feuilles d'une grotte moussue (le `dripleaf` de Minecraft) depuis la case `y` : un fuki une fois sur
/// cinq, sinon un akita-buki tourne vers l'un des quatre cotes, d'une feuille sur 0 a 4 tiges (deux fois sur trois)
/// ou sur aucune ; il ne pousse que dans l'air (ou l'eau de sa mare, a son pied), et faute de place sa tige
/// raccourcit.
fn dripleaf(c: &mut Chunk, lx: usize, y: usize, lz: usize, r: u32) {
    let free = |c: &Chunk, y: usize| y < H && (c.get(lx, y, lz) == AIR || c.get(lx, y, lz) == WATER);
    if !free(c, y) {
        return;
    }
    let dir = (r % 4) as u8;
    if (r >> 2) % 5 == 0 {
        if y + 1 < H && c.get(lx, y + 1, lz) == AIR {
            set_m(c, lx, y, lz, FUKI, dir);
            set_m(c, lx, y + 1, lz, FUKI, dir | DOOR_UPPER);
        }
        return;
    }
    let stems = if (r >> 5) % 3 == 0 { 0 } else { ((r >> 7) % 5) as usize };
    let room = (1..=stems + 1).take_while(|k| y + k < H && c.get(lx, y + k, lz) == AIR).count();
    let stems = stems.min(room);
    for k in 0..stems {
        set_m(c, lx, y + k, lz, AKITABUKI_E, dir);
    }
    set_m(c, lx, y + stems, lz, AKITABUKI, dir);
}

/// Ravin : longue entaille etroite, large en haut, qui se resserre vers le fond.
pub(crate) fn ravine(seed: Seed, x: i32, y: i32, z: i32, h: i32) -> bool {
    let top = (h - 7).min(114);
    if y < 40 || y > top {
        return false;
    }
    let (fx, fz) = (x as f64, z as f64);
    if noise2(fx * 0.003, fz * 0.003, seed.wrapping_add(24)) < 0.35 {
        return false;
    }
    let width = 0.02 + 0.035 * (y - 40) as f32 / (top - 40).max(1) as f32;
    noise2(fx * 0.012, fz * 0.012, seed.wrapping_add(23)).abs() < width
}

/// Niveau de la nappe souterraine sous cette colonne (0 = terrain sec).
pub(crate) fn water_table(seed: Seed, x: i32, z: i32) -> i32 {
    let (fx, fz) = (x as f64, z as f64);
    if noise2(fx * 0.01, fz * 0.01, seed.wrapping_add(25)) < 0.25 {
        return 0;
    }
    30 + ((noise2(fx * 0.004, fz * 0.004, seed.wrapping_add(26)) * 0.5 + 0.5) * 60.0) as i32
}

/// Paysage souterrain d'une colonne.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cavern {
    Plain,
    /// Grottes moussues, eclairees par la mousse lumineuse.
    Mossy,
    /// Grottes a concretions : stalactites et stalagmites.
    Dripstone,
    /// Le gouffre de Kurayami (le deep_dark) : la sasayaki-goke, et Kuraoni qui l'ecoute.
    Kurayami,
    /// Les grottes d'iō (les sulfur_caves de la 26.3) : soufre et cinabre, epines et mares de soufre.
    Io,
}

/// Le paysage souterrain d'un climat a cette profondeur (en blocs sous le sol, divises par 128), en generation 2,
/// comme les biomes souterrains de Minecraft : tout au fond (a 128 blocs sous le sol au moins) sous les massifs les
/// moins erodes, Kurayami ; entre 0,2 et 1 de profondeur, les grottes d'iō (bizarrerie de −1,1 a −0,85,
/// continentalite de −0,19 a 0,55, erosion de 0,45 a 1), puis les moussues (humidite de 0,7 au moins), puis les
/// concretions (continentalite de 0,8 au moins) ; ailleurs, les grottes nues.
pub fn cave_kind(cl: &crate::chikei::Climate, depth: f32) -> Cavern {
    if cl.mc {
        return cave_kind_mc(cl, depth);
    }
    if depth >= 1.0 && cl.e < -0.375 {
        Cavern::Kurayami
    } else if !(0.2..1.0).contains(&depth) {
        Cavern::Plain
    } else if (-1.1..=-0.85).contains(&cl.w) && (-0.19..=0.55).contains(&cl.c) && cl.e >= 0.45 {
        Cavern::Io
    } else if cl.h >= 0.7 {
        Cavern::Mossy
    } else if cl.c >= 0.8 {
        Cavern::Dripstone
    } else {
        Cavern::Plain
    }
}

/// G14 : le paysage souterrain comme Minecraft le choisit : le point du climat le plus proche (somme des carres des
/// ecarts), entre le pays de la surface (aux profondeurs 0 et 1, toujours a sa place pour le reste), les grottes
/// moussues (humidite 0,7 a 1), les grottes a stalactites (continentalite 0,8 a 1), toutes deux de 0,2 a 0,9 de
/// profondeur, Kurayami au fond (erosion -1 a -0,375, profondeur 1,1) et les grottes d'iō (bizarrerie -1,1 a -0,85,
/// continentalite -0,19 a 0,55, erosion 0,45 a 1). A egalite, la surface l'emporte.
fn cave_kind_mc(cl: &crate::chikei::Climate, depth: f32) -> Cavern {
    let out = |v: f32, lo: f32, hi: f32| if v < lo { lo - v } else if v > hi { v - hi } else { 0.0 };
    let sq = |v: f32| v * v;
    let band = sq(out(depth, 0.2, 0.9));
    let mut best = (sq(depth.abs().min((depth - 1.0).abs())), Cavern::Plain);
    for (d, k) in [
        (sq(out(cl.h, 0.7, 1.0)) + band, Cavern::Mossy),
        (sq(out(cl.c, 0.8, 1.0)) + band, Cavern::Dripstone),
        (sq(out(cl.e, -1.0, -0.375)) + sq(depth - 1.1), Cavern::Kurayami),
        (sq(out(cl.w, -1.1, -0.85)) + sq(out(cl.c, -0.19, 0.55)) + sq(out(cl.e, 0.45, 1.0)) + band, Cavern::Io),
    ] {
        if d < best.0 {
            best = (d, k);
        }
    }
    best.1
}

/// Le paysage souterrain de la case (`x`, `y`, `z`) sous un sol a `h` : en generation 2, selon le climat et la
/// profondeur ; en generation 1, celui de la colonne.
pub fn cavern_at(seed: Seed, x: i32, y: i32, z: i32, h: i32) -> Cavern {
    if crate::terre::sol(seed.terre).is_some() {
        return Cavern::Plain;
    }
    if !seed.deep() {
        return cavern(seed, x, z);
    }
    let cl = crate::chikei::climate(seed, x, z);
    // G14 : en generation 3, la profondeur des biomes de Minecraft : sous le sol moyen du climat (la surface
    // preliminaire), et non sous le sol reel.
    let ground = if seed.mc() { crate::chikei::preliminary(&crate::chikei::shape_of(seed, &cl)) } else { h };
    cave_kind(&cl, (ground - y) as f32 / 128.0)
}

/// G83 : les cotes (de, a) ou la colonne (x, z) passe dans les grottes d'iō. Le biome des sulfur_caves de Minecraft est
/// en trois dimensions : sa brume (#8cb831), son eau (#34bf89) et son brouillard sous l'eau (#17543c) ne valent que la.
pub fn io_band(seed: Seed, x: i32, z: i32) -> Option<(i32, i32)> {
    if !seed.deep() || crate::sekai::flat_of(seed).is_some() {
        return None;
    }
    let cl = crate::chikei::climate(seed, x, z);
    let ground = if seed.mc() { crate::chikei::preliminary(&crate::chikei::shape_of(seed, &cl)) } else { column_pays(seed, x, z).0 };
    let mut band: Option<(i32, i32)> = None;
    for y in 0..H as i32 {
        if cave_kind(&cl, (ground - y) as f32 / 128.0) == Cavern::Io {
            band = Some(band.map_or((y, y), |(a, _)| (a, y)));
        }
    }
    band
}

/// G83 : la brume, l'eau et le brouillard sous l'eau des grottes d'iō (les couleurs du biome sulfur_caves).
pub const IO_FOG: [u8; 3] = [0x8c, 0xb8, 0x31];
pub const IO_WATER: [u8; 3] = [0x34, 0xbf, 0x89];
pub const IO_WATER_FOG: u32 = 0x17543c;

/// Le meme, la hauteur du sol lue ici.
pub fn cavern_here(seed: Seed, x: i32, y: i32, z: i32) -> Cavern {
    if !seed.deep() {
        return cavern(seed, x, z);
    }
    cavern_at(seed, x, y, z, column_pays(seed, x, z).0)
}

pub fn cavern(seed: Seed, x: i32, z: i32) -> Cavern {
    let n = noise2(x as f64 * 0.006, z as f64 * 0.006, seed.wrapping_add(27));
    if n > 0.3 {
        Cavern::Mossy
    } else if n < -0.3 {
        Cavern::Dripstone
    } else {
        Cavern::Plain
    }
}

pub(crate) fn set_m(c: &mut Chunk, x: usize, y: usize, z: usize, b: B, m: u8) {
    let i = idx(x, y, z);
    c.b[i] = b;
    c.m[i] = m;
}

/// Filons d'un minerai. `deep` : le minerai se concentre vers le bas de sa tranche ;
/// sinon il culmine au milieu. `shy` : chance de renoncer a un bloc qui toucherait une grotte.
#[allow(clippy::too_many_arguments)]
fn vein(c: &mut Chunk, rng: &mut Rng, ore: B, count: i32, lo: i32, hi: i32, deep: bool, size: i32, shy: f32) {
    veins(c, rng, ore, count, lo, hi, if deep { Lay::Deep } else { Lay::Peak }, size, shy);
}

/// Repartition d'un minerai dans sa tranche : il culmine au milieu (le trapeze de Minecraft), il se concentre
/// vers le bas, ou il est partout aussi frequent (uniforme).
#[derive(Clone, Copy, PartialEq)]
enum Lay {
    Peak,
    Deep,
    Flat,
}

#[allow(clippy::too_many_arguments)]
fn veins(c: &mut Chunk, rng: &mut Rng, ore: B, count: i32, lo: i32, hi: i32, lay: Lay, size: i32, shy: f32) {
    for _ in 0..count {
        let (r1, r2) = (rng.f(), rng.f());
        let k = match lay {
            Lay::Deep => (r1 - r2).abs(),
            Lay::Peak => (r1 + r2) * 0.5,
            Lay::Flat => r1,
        };
        let (mut x, mut y, mut z) = (rng.range(0, 16), lo + (k * (hi - lo) as f32) as i32, rng.range(0, 16));
        for _ in 0..size {
            if (0..16).contains(&x) && (1..H as i32 - 1).contains(&y) && (0..16).contains(&z) {
                let (ux, uy, uz) = (x as usize, y as usize, z as usize);
                let cur = c.get(ux, uy, uz);
                if cur == STONE || cur == SLATE || crate::ishi::natural(cur) {
                    let open = shy > 0.0
                        && (c.get(ux, uy + 1, uz) == AIR
                            || c.get(ux, uy - 1, uz) == AIR
                            || (ux > 0 && c.get(ux - 1, uy, uz) == AIR)
                            || (ux < 15 && c.get(ux + 1, uy, uz) == AIR)
                            || (uz > 0 && c.get(ux, uy, uz - 1) == AIR)
                            || (uz < 15 && c.get(ux, uy, uz + 1) == AIR));
                    if !(open && rng.chance(shy)) {
                        // Dans l'ardoise et l'oya-ishi, le minerai garde la roche sombre autour de lui.
                        set_m(c, ux, uy, uz, ore, (cur == SLATE || cur == crate::ishi::block(crate::ishi::OYA)) as u8);
                    }
                }
            }
            match rng.range(0, 6) {
                0 => x += 1,
                1 => x -= 1,
                2 => y += 1,
                3 => y -= 1,
                4 => z += 1,
                _ => z -= 1,
            }
        }
    }
}

/// Les filons des pierres a ishi-mushi : 14 filons de 9 blocs, uniformes de 0 a 128, qui ne prennent que la pierre
/// et l'ardoise.
fn infested_veins(c: &mut Chunk, rng: &mut Rng) {
    for _ in 0..14 {
        let (mut x, mut y, mut z) = (rng.range(0, 16), rng.range(0, 129), rng.range(0, 16));
        for _ in 0..9 {
            if (0..16).contains(&x) && (1..H as i32 - 1).contains(&y) && (0..16).contains(&z) {
                let (ux, uy, uz) = (x as usize, y as usize, z as usize);
                let cur = c.get(ux, uy, uz);
                if matches!(cur, STONE | SLATE) {
                    set_m(c, ux, uy, uz, crate::mushi::infested(cur).unwrap_or(cur), 0);
                }
            }
            match rng.range(0, 6) {
                0 => x += 1,
                1 => x -= 1,
                2 => y += 1,
                3 => y -= 1,
                4 => z += 1,
                _ => z -= 1,
            }
        }
    }
}

/// Un amas de roche de `size` blocs (la forme des filons de Minecraft, OreFeature) : un segment couche, long de
/// `size` / 4, tourne au hasard et un peu penche ; le long de lui, `size` boules dont le rayon gonfle au milieu.
/// Rend les cases prises, autour de (0, 0, 0).
pub fn rock_blob(rng: &mut Rng, size: i32) -> Vec<[i32; 3]> {
    rock_blob_dans(rng, size, None)
}

/// n° 114 : `rock_blob`, seulement les cases de la boite `clip` (bornes comprises, autour du centre de l'amas) : celles
/// d'un chunk, pour l'amas d'un voisin qui n'y deborde qu'en partie. Le hasard est tire en entier, les cases sortent
/// triees (x, y, z) comme celles de l'amas entier.
pub fn rock_blob_dans(rng: &mut Rng, size: i32, clip: Option<([i32; 3], [i32; 3])>) -> Vec<[i32; 3]> {
    let turn = rng.f() * std::f32::consts::PI;
    let reach = size as f32 / 8.0;
    let (sx, sz) = (turn.sin() * reach, turn.cos() * reach);
    let (ya, yb) = ((rng.range(0, 3) - 2) as f32, (rng.range(0, 3) - 2) as f32);
    // n° 112 : les boules d'abord (le hasard tire dans le meme ordre), puis leurs cases marquees dans une grille de
    // bits a leur mesure, lue dans l'ordre (x, y, z) : les cases sortent triees et uniques, comme avant, sans table
    // hachee ni tri (la moitie du temps de la generation passait la).
    let balls: Vec<([f32; 3], f32)> = (0..size)
        .map(|i| {
            let t = i as f32 / size as f32;
            let c = [sx - 2.0 * sx * t, ya + (yb - ya) * t, sz - 2.0 * sz * t];
            let r = (((std::f32::consts::PI * t).sin() + 1.0) * rng.f() * size as f32 / 16.0 + 1.0) / 2.0;
            (c, r)
        })
        .collect();
    let (mut lo, mut hi) = ([i32::MAX; 3], [i32::MIN; 3]);
    for (c, r) in &balls {
        for a in 0..3 {
            lo[a] = lo[a].min((c[a] - r).floor() as i32);
            hi[a] = hi[a].max((c[a] + r).floor() as i32);
        }
    }
    if let Some((a, b)) = clip {
        for k in 0..3 {
            lo[k] = lo[k].max(a[k]);
            hi[k] = hi[k].min(b[k]);
        }
    }
    if balls.is_empty() || (0..3).any(|k| lo[k] > hi[k]) {
        return Vec::new();
    }
    let n = [(hi[0] - lo[0] + 1) as usize, (hi[1] - lo[1] + 1) as usize, (hi[2] - lo[2] + 1) as usize];
    let mut grid = vec![false; n[0] * n[1] * n[2]];
    for (c, r) in &balls {
        let (a, b) = (c.map(|v| (v - r).floor() as i32), c.map(|v| (v + r).floor() as i32));
        let rr = r * r;
        // La case est dans la boule si (dx² + dy²) + dz² < r², comme avant. La somme ne fait que croitre avec |dz| :
        // une rangee (x, y) dont dx² + dy² atteint deja r² est vide, et une rangee pleine se parcourt depuis son
        // centre jusqu'a la premiere case dehors, de chaque cote.
        for x in a[0].max(lo[0])..=b[0].min(hi[0]) {
            let dx = x as f32 + 0.5 - c[0];
            for y in a[1].max(lo[1])..=b[1].min(hi[1]) {
                let dy = y as f32 + 0.5 - c[1];
                let s = dx * dx + dy * dy;
                if s >= rr {
                    continue;
                }
                let row = ((x - lo[0]) as usize * n[1] + (y - lo[1]) as usize) * n[2];
                let inside = |z: i32| {
                    let dz = z as f32 + 0.5 - c[2];
                    s + dz * dz < rr
                };
                // La case du centre de la rangee (celle dont |dz| est le plus petit), puis vers chaque bout.
                let mid = (c[2] - 0.5).round() as i32;
                let mid = mid.clamp(a[2], b[2]);
                let (zlo, zhi) = (a[2].max(lo[2]), b[2].min(hi[2]));
                let mut z = mid;
                while z <= b[2] && inside(z) {
                    if z >= zlo && z <= zhi {
                        grid[row + (z - lo[2]) as usize] = true;
                    }
                    z += 1;
                }
                let mut z = mid - 1;
                while z >= a[2] && inside(z) {
                    if z >= zlo && z <= zhi {
                        grid[row + (z - lo[2]) as usize] = true;
                    }
                    z -= 1;
                }
            }
        }
    }
    let mut v = Vec::with_capacity(grid.iter().filter(|b| **b).count());
    for x in 0..n[0] {
        for y in 0..n[1] {
            for z in 0..n[2] {
                if grid[(x * n[1] + y) * n[2] + z] {
                    v.push([x as i32 + lo[0], y as i32 + lo[1], z as i32 + lo[2]]);
                }
            }
        }
    }
    v
}

/// Le hasard d'un amas (`rock_blob`) tire sans le construire.
fn rock_blob_passe(rng: &mut Rng, size: i32) {
    let _ = rng.f();
    let _ = (rng.range(0, 3), rng.range(0, 3));
    for _ in 0..size {
        let _ = rng.f();
    }
}

/// L'ancienne facon (table hachee puis tri), gardee pour verifier la nouvelle.
#[cfg(test)]
fn rock_blob_ancien(rng: &mut Rng, size: i32) -> Vec<[i32; 3]> {
    let turn = rng.f() * std::f32::consts::PI;
    let reach = size as f32 / 8.0;
    let (sx, sz) = (turn.sin() * reach, turn.cos() * reach);
    let (ya, yb) = ((rng.range(0, 3) - 2) as f32, (rng.range(0, 3) - 2) as f32);
    let mut out = std::collections::HashSet::new();
    for i in 0..size {
        let t = i as f32 / size as f32;
        let c = [sx - 2.0 * sx * t, ya + (yb - ya) * t, sz - 2.0 * sz * t];
        let r = (((std::f32::consts::PI * t).sin() + 1.0) * rng.f() * size as f32 / 16.0 + 1.0) / 2.0;
        let lo = c.map(|v| (v - r).floor() as i32);
        let hi = c.map(|v| (v + r).floor() as i32);
        for x in lo[0]..=hi[0] {
            for y in lo[1]..=hi[1] {
                for z in lo[2]..=hi[2] {
                    let d = [x as f32 + 0.5 - c[0], y as f32 + 0.5 - c[1], z as f32 + 0.5 - c[2]];
                    if d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < r * r {
                        out.insert([x, y, z]);
                    }
                }
            }
        }
    }
    let mut v: Vec<[i32; 3]> = out.into_iter().collect();
    v.sort();
    v
}

/// Les amas de roche de la pierre (ore_granite, ore_diorite, ore_andesite, ore_tuff de Minecraft), amas de 64 :
/// - mikage-ishi, senryoku-gan, anzan-gan : deux amas par chunk de 64 a 124 (de 0 a 60 dans Minecraft), et un
///   chunk sur six un amas de 128 a 192 (de 64 a 128) ;
/// - oya-ishi : deux amas par chunk de 0 a 64 (sous 0 dans Minecraft), dans l'ardoise.
///
/// Ils prennent la place de la pierre, de l'ardoise et des autres amas. On rejoue les amas des huit chunks voisins :
/// un amas deborde de son chunk.
fn rock_blobs(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    use crate::ishi::{block, natural, ANZAN, MIKAGE, OYA, SENRYOKU};
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 60, ncz, seed.wrapping_add(60)) as u64);
            for (fam, count, lo, hi) in [(MIKAGE, -6, 128, 192), (MIKAGE, 2, 64, 124), (SENRYOKU, -6, 128, 192), (SENRYOKU, 2, 64, 124), (ANZAN, -6, 128, 192), (ANZAN, 2, 64, 124), (OYA, 2, 0, 64)] {
                // Un nombre negatif : un amas, une fois sur autant de chunks.
                let n = if count < 0 { rng.chance(1.0 / -count as f64) as i32 } else { count };
                let rock = block(fam);
                for _ in 0..n {
                    let at = [ncx * 16 + rng.range(0, 16), rng.range(lo, hi + 1), ncz * 16 + rng.range(0, 16)];
                    // n° 114 : un amas trop loin pour deborder dans ce chunk n'est pas construit ; son hasard est
                    // tire quand meme, pour que les suivants restent les memes.
                    let reach = 64 / 8 + 64 / 16 + 3;
                    if at[0] < cx * 16 - reach || at[0] >= cx * 16 + 16 + reach || at[2] < cz * 16 - reach || at[2] >= cz * 16 + 16 + reach {
                        rock_blob_passe(&mut rng, 64);
                        continue;
                    }
                    let clip = ([cx * 16 - at[0], 1 - at[1], cz * 16 - at[2]], [cx * 16 + 15 - at[0], H as i32 - 2 - at[1], cz * 16 + 15 - at[2]]);
                    for d in rock_blob_dans(&mut rng, 64, Some(clip)) {
                        let (x, y, z) = (at[0] + d[0] - cx * 16, at[1] + d[1], at[2] + d[2] - cz * 16);
                        if !(0..16).contains(&x) || !(0..16).contains(&z) || !(1..H as i32 - 1).contains(&y) {
                            continue;
                        }
                        let cur = c.get(x as usize, y as usize, z as usize);
                        if cur == STONE || cur == SLATE || natural(cur) {
                            set_m(c, x as usize, y as usize, z as usize, rock, 0);
                        }
                    }
                }
            }
        }
    }
}

/// Troncon de galerie : de `from` vers `dir`, sur `len` blocs.
#[derive(Clone, Copy, Debug)]
pub struct Gallery {
    pub from: [i32; 3],
    pub dir: [i32; 2],
    pub len: i32,
}

/// Galeries de mine abandonnees de la region (rx, rz) : un carrefour, quatre bras, des embranchements.
/// Tout tient dans la region, si bien qu'un chunk n'a jamais a regarder que la sienne.
pub fn mineshaft(seed: Seed, rx: i32, rz: i32) -> Vec<Gallery> {
    let mut rng = Rng::new(hash(rx, 11, rz, seed.wrapping_add(90)) as u64);
    let mut out = Vec::new();
    if !rng.chance(0.4) {
        return out;
    }
    let hub = [rx * MINE_REGION + rng.range(44, 53), rng.range(40, 100), rz * MINE_REGION + rng.range(44, 53)];
    for dir in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
        let len = rng.range(12, 25);
        out.push(Gallery { from: hub, dir, len });
        for side in [-1, 1] {
            if !rng.chance(0.55) {
                continue;
            }
            let turn = [dir[1] * side, dir[0] * side];
            let at = rng.range(5, len);
            let from = [hub[0] + dir[0] * at, hub[1], hub[2] + dir[1] * at];
            let l2 = rng.range(8, 17);
            out.push(Gallery { from, dir: turn, len: l2 });
            if rng.chance(0.35) {
                let end = [from[0] + turn[0] * l2, hub[1], from[2] + turn[1] * l2];
                out.push(Gallery { from: end, dir, len: rng.range(5, 9) });
            }
        }
    }
    out
}

/// Geode de cristal de la region (rx, rz) : (centre, rayon), s'il y en a une.
pub fn geode(seed: Seed, rx: i32, rz: i32) -> Option<([i32; 3], i32)> {
    let mut rng = Rng::new(hash(rx, 13, rz, seed.wrapping_add(92)) as u64);
    if !rng.chance(0.3) {
        return None;
    }
    let r = rng.range(5, 8);
    Some(([rx * GEODE_REGION + rng.range(8, 56), rng.range(12, 96), rz * GEODE_REGION + rng.range(8, 56)], r))
}

/// G51 : un tirage triangulaire de -`n` a `n` (TrapezoidInt.triangle).
fn triangle(rng: &mut Rng, n: i32) -> i32 {
    rng.range(0, n + 1) + rng.range(0, n + 1) - n
}

/// G57 : le point vise par l'apparition des mondes de la generation 4 (Climate.SpawnFinder, `spawn_target` de
/// Minecraft) : la terre (continentalite d'au moins −0,11) hors des vallees (bizarrerie au-dela de ±0,16), au plus pres
/// de l'origine. Chaque point coute l'ecart du climat, au carre en dix-milliemes, fois 2 048 au carre, plus le carre
/// de sa distance a l'origine ; on part de l'origine, puis deux recherches en spirale autour du meilleur point
/// (jusqu'a 2 048 blocs par pas de 512, puis jusqu'a 512 par pas de 32).
pub fn spawn_target(seed: Seed) -> (i32, i32) {
    let fit = |x: i32, z: i32| -> i64 {
        let cl = crate::chikei::climate(seed, x >> 2 << 2, z >> 2 << 2);
        let q = |v: f32| (v * 10000.0) as i64;
        let gap = |v: i64, lo: i64, hi: i64| if v > hi { v - hi } else { (lo - v).max(0) };
        let c = gap(q(cl.c), -1100, 10000);
        let w = gap(q(cl.w), -10000, -1600).min(gap(q(cl.w), 1600, 10000));
        (c * c + w * w) * 2048 * 2048 + x as i64 * x as i64 + z as i64 * z as i64
    };
    let mut best = (0, 0, fit(0, 0));
    for (max, step) in [(2048.0f32, 512.0f32), (512.0, 32.0)] {
        let (bx, bz) = (best.0, best.1);
        let (mut a, mut r) = (0.0f32, 0.5f32);
        while r <= max {
            let x = bx + ((a as f64).sin() * r as f64) as i32;
            let z = bz + ((a as f64).cos() * r as f64) as i32;
            let f = fit(x, z);
            if f < best.2 {
                best = (x, z, f);
            }
            a += step / r;
            if a > std::f64::consts::TAU as f32 {
                a = 0.0;
                r += step;
            }
        }
    }
    (best.0, best.1)
}

/// La hauteur ou l'on apparait sur une colonne (PlayerRespawnLogic.getOverworldRespawnPos) : de son plus haut bloc
/// vers le bas, au-dessus du premier dont le dessus est plein ; rien si l'on tombe d'abord sur de l'eau ou de la lave.
pub fn respawn_y(get: impl Fn(usize) -> (B, u8)) -> Option<usize> {
    let top = (1..H).rev().find(|&y| get(y).0 != AIR)?;
    for y in (1..=top).rev() {
        let (b, m) = get(y);
        if matches!(b, WATER | LAVA) {
            return None;
        }
        if b != AIR && crate::tsuta::full_face(b, m, [0, 1, 0]) {
            return (y + 1 < H).then_some(y + 1);
        }
    }
    None
}

/// G54 : les tanieres de la generation 4, comme Minecraft (MonsterRoomFeature, `monster_room` et `monster_room_deep`) :
/// dix essais par chunk entre la cote 64 et le haut du monde (MC 0 et le haut), quatre entre 6 et 63 (MC −58 et −1).
/// La salle fait 5 ou 7 de cote dans chaque sens (interieur 3 ou 5) sur 4 de haut ; son sol et son plafond doivent
/// etre pleins, et entre une et cinq cases de son pied de mur doivent donner sur l'air (une grotte) avec de l'air
/// au-dessus. Le creux se vide, les murs et le sol pleins deviennent de la pierre (le sol moussu trois fois sur
/// quatre), ce qui ne repose sur rien tombe en air ; deux coffres, chacun en trois essais, la ou un seul mur touche ;
/// au centre, une stele de zombie (deux fois sur quatre), de squelette ou d'araignee. L'essai est ramene dans son
/// chunk, pour que la salle n'en deborde pas.
fn dungeons(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let mut rng = Rng::new(hash(cx, 0xd0e1, cz, seed.n.wrapping_add(0xd0e1)) as u64 | 1);
    let solid = |c: &Chunk, p: [i32; 3]| {
        let i = idx(p[0] as usize, p[1] as usize, p[2] as usize);
        crate::blocks::solid(c.b[i], c.m[i])
    };
    for k in 0..14 {
        let (lo, hi) = if k < 10 { (64, H as i32 - 6) } else { (6, 63) };
        let (ox, oz, oy) = (rng.range(0, 16), rng.range(0, 16), rng.range(lo, hi + 1));
        let (xr, zr) = (rng.range(2, 4), rng.range(2, 4));
        let (ox, oz) = (ox.clamp(xr + 1, 14 - xr), oz.clamp(zr + 1, 14 - zr));
        let (xa, xb, za, zb) = (-xr - 1, xr + 1, -zr - 1, zr + 1);
        let mut openings = 0;
        let mut ok = true;
        'scan: for x in xa..=xb {
            for y in -1..=4 {
                for z in za..=zb {
                    let p = [ox + x, oy + y, oz + z];
                    let s = solid(c, p);
                    if (y == -1 || y == 4) && !s {
                        ok = false;
                        break 'scan;
                    }
                    let edge = x == xa || x == xb || z == za || z == zb;
                    if edge && y == 0 && c.get(p[0] as usize, p[1] as usize, p[2] as usize) == AIR && c.get(p[0] as usize, p[1] as usize + 1, p[2] as usize) == AIR {
                        openings += 1;
                    }
                }
            }
        }
        if !ok || !(1..=5).contains(&openings) {
            continue;
        }
        for x in xa..=xb {
            for y in (-1..=3).rev() {
                for z in za..=zb {
                    let p = [ox + x, oy + y, oz + z];
                    let (ux, uy, uz) = (p[0] as usize, p[1] as usize, p[2] as usize);
                    let here = c.get(ux, uy, uz);
                    if matches!(here, BEDROCK | CHEST | SPAWNER) {
                        continue;
                    }
                    let edge = x == xa || x == xb || z == za || z == zb || y == -1;
                    if !edge {
                        set_m(c, ux, uy, uz, AIR, 0);
                    } else if !solid(c, [p[0], p[1] - 1, p[2]]) {
                        set_m(c, ux, uy, uz, AIR, 0);
                    } else if solid(c, p) {
                        let b = if y == -1 && rng.range(0, 4) != 0 { MOSS } else { COBBLE };
                        set_m(c, ux, uy, uz, b, 0);
                    }
                }
            }
        }
        for _ in 0..2 {
            for _ in 0..3 {
                let p = [ox + rng.range(0, xr * 2 + 1) - xr, oy, oz + rng.range(0, zr * 2 + 1) - zr];
                if c.get(p[0] as usize, p[1] as usize, p[2] as usize) != AIR {
                    continue;
                }
                let walls = crate::signal::DIRS4.iter().filter(|d| solid(c, [p[0] + d[0], p[1], p[2] + d[2]])).count();
                if walls == 1 {
                    set_m(c, p[0] as usize, p[1] as usize, p[2] as usize, CHEST, 0);
                    break;
                }
            }
        }
        let mob = [crate::mobs::SKELETON, crate::mobs::ZOMBIE, crate::mobs::ZOMBIE, crate::mobs::SPIDER][rng.range(0, 4) as usize];
        set_m(c, ox as usize, oy as usize, oz as usize, SPAWNER, mob as u8);
    }
}

/// G51 : les touffes de la generation 4, comme Minecraft (patch_cactus_desert, patch_waterlily) : dans un chunk de
/// desert sur six, dix essais de saboten autour d'un point du sol (decales de -7 a 7, et de -3 a 3 en hauteur), une
/// colonne de 1 a 3 (plus souvent basse) sur le sable, la ou rien ne la touche, une fois sur quatre fleurie ; dans un
/// chunk de marais, quatre touffes de dix essais de lotus sur l'eau. Chaque chunk refait les touffes des voisins qui
/// le touchent et ne pose que ses blocs.
/// G67 : le bambou de la bambouseraie de Minecraft en generation 4 (bamboo, BambooFeature avec un peu de podzol) :
/// par chunk, ceil((bruit + 0,3) × 160) essais, le bruit lent des biomes lu au coin du chunk tous les 80 blocs ; un
/// essai sur le sol herbeux de la bambouseraie dresse une tige de 5 a 16 cases, coiffee de deux grandes feuilles et
/// d'une petite ; une fois sur cinq, un disque de fuyodo de rayon 1 a 4 sous elle, qui deborde sur les voisins.
fn bamboo_jungle(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let n = noise2((ncx * 16) as f64 / 80.0, (ncz * 16) as f64 / 80.0, 2345);
            let count = ((n + 0.3) * 160.0).ceil().max(0.0) as i32;
            let mut rng = Rng::new(hash(ncx, 0xba3b, ncz, seed.n.wrapping_add(0xba3b)) as u64 | 1);
            for _ in 0..count {
                let (x, z) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                let mut one = Rng::new(rng.next() as u64 | 1);
                // Le podzol touche ce chunk a quatre cases au plus.
                if x < x0 - 4 || x > x0 + 19 || z < z0 - 4 || z > z0 + 19 {
                    continue;
                }
                let (h, p) = column_pays(seed, x, z);
                if p != Pays::BambooJungle || h <= seed.sea() || h as usize + 20 >= H {
                    continue;
                }
                let height = one.range(0, 12) + 5;
                if one.f() < 0.2 {
                    let r = one.range(0, 4) + 1;
                    for zz in z - r..=z + r {
                        for xx in x - r..=x + r {
                            let (lx, lz) = (xx - x0, zz - z0);
                            if (xx - x).pow(2) + (zz - z).pow(2) > r * r || !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                                continue;
                            }
                            let g = hs[lz as usize][lx as usize] as usize;
                            if matches!(c.get(lx as usize, g, lz as usize), DIRT | GRASS | ARETSUCHI | KINSHI | MOSS | DORO) {
                                c.set(lx as usize, g, lz as usize, FUYODO);
                            }
                        }
                    }
                }
                let (lx, lz) = (x - x0, z - z0);
                if !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                    continue;
                }
                let (lx, lz) = (lx as usize, lz as usize);
                let g = hs[lz][lx] as usize;
                if !matches!(c.get(lx, g, lz), GRASS | DIRT | FUYODO | ARETSUCHI | SAND | GRAVEL | MOSS | DORO) || c.get(lx, g + 1, lz) != AIR {
                    continue;
                }
                let mut y = g + 1;
                for _ in 0..height {
                    if c.get(lx, y, lz) != AIR {
                        break;
                    }
                    set_m(c, lx, y, lz, BAMBOO, crate::blocks::BAMBOO_THICK);
                    y += 1;
                }
                if y - (g + 1) >= 3 && c.get(lx, y, lz) == AIR {
                    set_m(c, lx, y, lz, BAMBOO, crate::blocks::bamboo_meta(true, crate::blocks::BAMBOO_LARGE, true));
                    set_m(c, lx, y - 1, lz, BAMBOO, crate::blocks::bamboo_meta(true, crate::blocks::BAMBOO_LARGE, false));
                    set_m(c, lx, y - 2, lz, BAMBOO, crate::blocks::bamboo_meta(true, crate::blocks::BAMBOO_SMALL, false));
                }
            }
        }
    }
}

fn patches(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    let inside = |p: [i32; 3]| (0..16).contains(&(p[0] - x0)) && (0..16).contains(&(p[2] - z0)) && (1..H as i32 - 1).contains(&p[1]);
    let at = |c: &Chunk, p: [i32; 3]| c.get((p[0] - x0) as usize, p[1] as usize, (p[2] - z0) as usize);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            // Les saboten : un chunk de desert sur six (patch_cactus_desert), un chunk de badlands sur treize
            // (patch_cactus_decorated), chacun son tirage.
            for (salt, odds) in [(0x51ca, 6), (0x51cb, 13)] {
                let mut rng = Rng::new(hash(ncx, salt, ncz, seed.n.wrapping_add(salt as u32)) as u64 | 1);
                if rng.range(0, odds) != 0 {
                    continue;
                }
                let o = [ncx * 16 + rng.range(0, 16), 0, ncz * 16 + rng.range(0, 16)];
                let (h, pays) = column_pays(seed, o[0], o[2]);
                let here = if odds == 6 { pays == Pays::Desert } else { matches!(pays, Pays::Badlands | Pays::ErodedBadlands | Pays::WoodedBadlands) };
                if here {
                    for _ in 0..10 {
                        let p = [o[0] + triangle(&mut rng, 7), h + 1 + triangle(&mut rng, 3), o[2] + triangle(&mut rng, 7)];
                        let up = rng.range(0, 3) + 1;
                        let tall = 1 + rng.range(0, up);
                        let flower = rng.range(0, 4) == 0;
                        if !inside(p) || at(c, p) != AIR || !matches!(at(c, [p[0], p[1] - 1, p[2]]), SAND | AKASUNA) {
                            continue;
                        }
                        // CactusBlock.canSurvive : rien de plein a cote.
                        let touched = |c: &Chunk, y: i32| {
                            crate::signal::DIRS4.iter().any(|d| {
                                let q = [p[0] + d[0], y, p[2] + d[2]];
                                inside(q) && (crate::blocks::solid(at(c, q), 0) || at(c, q) == CACTUS)
                            })
                        };
                        let mut top = 0;
                        for k in 0..tall {
                            let y = p[1] + k;
                            if !inside([p[0], y, p[2]]) || at(c, [p[0], y, p[2]]) != AIR || touched(c, y) {
                                break;
                            }
                            c.set((p[0] - x0) as usize, y as usize, (p[2] - z0) as usize, CACTUS);
                            top = k + 1;
                        }
                        let y = p[1] + top;
                        if top > 0 && flower && inside([p[0], y, p[2]]) && at(c, [p[0], y, p[2]]) == AIR {
                            c.set((p[0] - x0) as usize, y as usize, (p[2] - z0) as usize, CACTUS_FLOWER);
                        }
                    }
                }
            }
            // Les lotus : quatre touffes par chunk de marais ou de mangrove (patch_waterlily).
            let mut rng = Rng::new(hash(ncx, 0x10a5, ncz, seed.n.wrapping_add(0x10a5)) as u64 | 1);
            for _ in 0..4 {
                let o = [ncx * 16 + rng.range(0, 16), 0, ncz * 16 + rng.range(0, 16)];
                let (h, pays) = column_pays(seed, o[0], o[2]);
                let top = h.max(seed.sea()) + 1;
                let tries: Vec<[i32; 3]> = (0..10).map(|_| [o[0] + triangle(&mut rng, 7), top + triangle(&mut rng, 3), o[2] + triangle(&mut rng, 7)]).collect();
                if !matches!(pays, Pays::Swamp | Pays::MangroveSwamp) {
                    continue;
                }
                for p in tries {
                    if inside(p) && at(c, p) == AIR && at(c, [p[0], p[1] - 1, p[2]]) == WATER {
                        c.set((p[0] - x0) as usize, p[1] as usize, (p[2] - z0) as usize, LOTUS);
                    }
                }
            }
        }
    }
}

/// G52 : l'amamo de chaque mer (seagrass_* : essais par chunk, part de grand amamo en pour cent) et le kelp (kelp_cold,
/// kelp_warm : jusqu'a tant d'essais selon un bruit lent), comme Minecraft.
pub fn sea_counts(p: Pays) -> (i32, u32, i32) {
    use Pays::*;
    match p {
        Ocean => (48, 30, 120),
        DeepOcean => (48, 80, 120),
        ColdOcean => (32, 30, 120),
        DeepColdOcean => (40, 80, 120),
        LukewarmOcean => (80, 30, 80),
        DeepLukewarmOcean => (80, 80, 80),
        WarmOcean => (80, 30, 0),
        River => (48, 40, 0),
        Swamp => (64, 60, 0),
        _ => (0, 0, 0),
    }
}

/// G52 : l'amamo et le kelp de la generation 4. L'amamo : pour chaque sorte, autant d'essais que sa mer en veut, a
/// une case du chunk decalee de -7 a 7, sur le fond, dans l'eau, s'il tombe dans une mer de cette sorte ; grand (s'il
/// a de l'eau au-dessus) tant de fois sur cent. Le kelp : ceil(bruit x 120 ou 80) essais dans le chunk, une colonne
/// de 1 a 10 dans l'eau, sur un fond plein.
fn sea_patches(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], lands: &[[Pays; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    let sorts = [(48, 30), (48, 80), (32, 30), (40, 80), (80, 30), (80, 80), (48, 40), (64, 60)];
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            for (k, &(count, tall_pc)) in sorts.iter().enumerate() {
                let mut rng = Rng::new(hash(ncx, 0x5ea0 + k as i32, ncz, seed.n.wrapping_add(0x5ea0)) as u64 | 1);
                for _ in 0..count {
                    let x = ncx * 16 + rng.range(0, 16) + triangle(&mut rng, 7);
                    let z = ncz * 16 + rng.range(0, 16) + triangle(&mut rng, 7);
                    let roll = rng.range(0, 100) as u32;
                    let (lx, lz) = (x - x0, z - z0);
                    if !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                        continue;
                    }
                    let (lx, lz) = (lx as usize, lz as usize);
                    let (n, pc, _) = sea_counts(lands[lz][lx]);
                    if (n, pc) != (count, tall_pc) {
                        continue;
                    }
                    let y = hs[lz][lx] as usize + 1;
                    if y + 1 >= H || c.get(lx, y, lz) != WATER || c.m[idx(lx, y, lz)] != 0 || !opaque(c.get(lx, y - 1, lz)) {
                        continue;
                    }
                    if roll < tall_pc {
                        if c.get(lx, y + 1, lz) == WATER && c.m[idx(lx, y + 1, lz)] == 0 {
                            set_m(c, lx, y, lz, WATER, AMAMO_LOW);
                            set_m(c, lx, y + 1, lz, WATER, AMAMO_HIGH);
                        }
                    } else {
                        set_m(c, lx, y, lz, WATER, AMAMO_SHORT);
                    }
                }
            }
        }
    }
    // Le kelp, dans le chunk meme : le bruit lent des fleurs (BIOME_INFO_NOISE, sur 80 blocs) donne le nombre d'essais.
    let noise = noise2(x0 as f64 / 80.0, z0 as f64 / 80.0, 2345) as f64;
    let mut rng = Rng::new(hash(cx, 0x6e1f, cz, seed.n.wrapping_add(0x6e1f)) as u64 | 1);
    for ratio in [120, 80] {
        let n = (noise * ratio as f64).ceil().max(0.0) as i32;
        for _ in 0..n {
            let (lx, lz) = (rng.range(0, 16) as usize, rng.range(0, 16) as usize);
            let tall = rng.range(0, 10) as usize + 1;
            let age = 20 + rng.range(0, 4) as u8;
            if sea_counts(lands[lz][lx]).2 != ratio {
                continue;
            }
            let base = hs[lz][lx] as usize + 1;
            if base + 1 >= H || !opaque(c.get(lx, base - 1, lz)) || c.get(lx, base, lz) != WATER || c.m[idx(lx, base, lz)] != 0 || c.get(lx, base + 1, lz) != WATER {
                continue;
            }
            // La colonne s'arrete sous la surface (il faut de l'eau au-dessus de chaque bout de kelp).
            let mut top = base;
            while top + 1 < base + tall && top + 2 < H && c.get(lx, top + 2, lz) == WATER && c.m[idx(lx, top + 1, lz)] == 0 {
                top += 1;
            }
            for y in base..=top {
                let m = if y == top { age } else { 25 };
                set_m(c, lx, y, lz, WATER, KELP + m);
            }
        }
    }
}

/// Contenu d'un coffre pose par la generation : toujours le meme pour un coffre donne.
/// Chaque monde et chaque structure a son butin ; `table` est la metadonnee du coffre.
pub fn chest_loot(dim: crate::terre::Terre, seed: Seed, p: [i32; 3], table: u8) -> Vec<Slot> {
    use crate::structures as st;
    let mut rng = Rng::new(hash(p[0], p[1], p[2], seed.wrapping_add(93)) as u64);
    let mut slots: Vec<Slot> = vec![None; 27];
    // G92 : le coffre du campement de la generation 4 (abandoned_camp_common_chest).
    if dim == SURFACE && table == crate::nojuku::LOOT_CHEST {
        return crate::nojuku::chest_loot(&mut rng, Some(pays_at(seed, p[0], p[2])));
    }
    // G95 : les coffres du carrefour et de recompense du dōjō de la generation 4.
    if dim != ZENITH && dim != ABYSS {
        if let Some(v) = crate::dojo::chest_loot(table, &mut rng) {
            return v;
        }
    }
    // Les coffres des cites celestes (voir `tenku`).
    if dim == ZENITH && table == crate::tenku::LOOT {
        return crate::tenku::loot(&mut rng);
    }
    // Les coffres du bastion (voir `onigashima`).
    if dim == ABYSS && (crate::onigashima::LOOT_TREASURE..=crate::onigashima::LOOT_STABLE).contains(&table) {
        return crate::onigashima::loot(table, &mut rng);
    }
    // Les coffres de la forteresse de Yomi (la table nether_bridge) : deux a quatre tirages, au poids, sur 73.
    if dim == ABYSS && table == crate::toride::LOOT {
        let fort: [(crate::items::Id, i32, i32, i32); 12] = [
            (items::DIAMOND, 1, 3, 5),
            (items::IRON_INGOT, 1, 5, 5),
            (items::GOLD_INGOT, 1, 3, 15),
            (items::tool_id(items::SWORD, 6), 1, 1, 5),
            (items::armor_id(1, 3), 1, 1, 5),
            (items::LIGHTER, 1, 1, 5),
            (crate::blocks::REISHI as crate::items::Id, 3, 7, 5),
            (items::SADDLE, 1, 1, 10),
            (items::BAJO_GOLD, 1, 1, 8),
            (items::BAJO_IRON, 1, 1, 5),
            (items::BAJO_DIAMOND, 1, 1, 3),
            (OBSIDIAN as crate::items::Id, 2, 4, 2),
        ];
        let total: i32 = fort.iter().map(|e| e.3).sum();
        for _ in 0..rng.range(2, 5) {
            let mut k = rng.range(0, total);
            let Some((id, lo, hi, _)) = fort.iter().copied().find(|e| {
                k -= e.3;
                k < 0
            }) else {
                continue;
            };
            let n = rng.range(lo, hi + 1).min(items::max_stack(id) as i32) as u8;
            let at = (0..8).map(|_| rng.range(0, 27) as usize).find(|i| slots[*i].is_none()).unwrap_or(13);
            slots[at] = Some(Stack::new(id, n));
        }
        return slots;
    }
    // L'epave et le coffre des wako (voir `nanpa`).
    if dim == SURFACE {
        if let Some(s) = crate::nanpa::loot(table, &mut rng) {
            return s;
        }
        if let Some(s) = crate::minasoko::loot(table, &mut rng) {
            return s;
        }
    }
    // (objet, minimum, maximum, chance)
    let yomi: [(crate::items::Id, i32, i32, f32); 18] = [
        (crate::blocks::REISHI as crate::items::Id, 2, 6, 0.5),
        (items::GOLD_INGOT, 1, 4, 0.7),
        (items::EMBER_CRYSTAL, 2, 6, 0.6),
        (OBSIDIAN as crate::items::Id, 2, 5, 0.4),
        (items::IRON_INGOT, 2, 6, 0.4),
        (items::KUNAI, 3, 8, 0.35),
        (items::ARROW, 6, 12, 0.35),
        (items::DIAMOND, 1, 3, 0.25),
        (items::LIGHTER, 1, 1, 0.2),
        (items::TAMA_SHARD, 1, 2, 0.2),
        (items::TETSUBO, 1, 1, 0.06),
        // Comme la forteresse du Nether : selle et armures de cheval.
        (items::SADDLE, 1, 1, 0.15),
        (items::BAJO_GOLD, 1, 1, 0.12),
        (items::BAJO_IRON, 1, 1, 0.08),
        (items::BAJO_DIAMOND, 1, 1, 0.05),
        // Le bajo d'akagane, tire en dernier pour que le reste du butin ne change pas.
        (items::BAJO_COPPER, 1, 1, 0.08),
        // Le gabarit du tamahagane : celui des vestiges de bastion, en attendant les bastions de Yomi (D12).
        (items::TAMA_GABARIT, 1, 1, 0.1),
        // Le gabarit maki-e des cotes, comme dans la forteresse du Nether (une fois sur quinze).
        (crate::makie::template(crate::makie::RIB), 1, 1, 0.067),
    ];
    let sky: [(crate::items::Id, i32, i32, f32); 8] = [
        (items::PEARL, 2, 5, 0.8),
        (items::DIAMOND, 2, 6, 0.7),
        (items::PEACH, 2, 5, 0.7),
        (items::GOLD_INGOT, 3, 7, 0.6),
        (items::TAMAHAGANE, 1, 2, 0.4),
        (CRYSTAL as crate::items::Id, 2, 4, 0.4),
        // Comme le tresor de la cite de l'End : le hoko de diamant.
        (items::HOKO_DIAMOND, 1, 1, 0.1),
        // Le gabarit maki-e de la fleche, comme dans la cite de l'End (une fois sur quinze).
        (crate::makie::template(crate::makie::SPIRE), 1, 1, 0.067),
    ];
    let house: [(crate::items::Id, i32, i32, f32); 15] = [
        (items::BREAD, 1, 4, 0.7),
        (items::SEEDS, 2, 6, 0.5),
        (items::WHEAT_ITEM, 2, 6, 0.5),
        (TORCH as crate::items::Id, 2, 5, 0.4),
        (items::CARROT_ITEM, 1, 4, 0.4),
        (items::KOBAN, 1, 3, 0.4),
        (items::COAL, 2, 5, 0.3),
        (items::SOY_BEANS, 2, 5, 0.3),
        (items::KABU_SEEDS, 2, 5, 0.25),
        (items::DRIED_TEA, 1, 3, 0.3),
        (items::BOWL, 1, 3, 0.3),
        (items::IRON_INGOT, 1, 2, 0.15),
        // La selle du tanneur, le hoko de fer du forgeron.
        (items::SADDLE, 1, 1, 0.08),
        (items::HOKO_IRON, 1, 1, 0.05),
        (items::BAJO_COPPER, 1, 1, 0.05),
    ];
    let shrine: [(crate::items::Id, i32, i32, f32); 7] = [
        (items::KOBAN, 2, 6, 0.9),
        (items::DRIED_TEA, 2, 5, 0.5),
        (items::GOLD_INGOT, 1, 3, 0.5),
        (items::VOLT_DUST, 2, 5, 0.4),
        (TORCH as crate::items::Id, 2, 6, 0.4),
        (items::PEARL, 1, 1, 0.2),
        (items::MAKIMONO, 1, 1, 0.15),
    ];
    let tomb: [(crate::items::Id, i32, i32, f32); 17] = [
        (items::GOLD_INGOT, 2, 6, 0.7),
        (items::KOBAN, 3, 8, 0.7),
        (items::BONE, 2, 6, 0.6),
        (items::IRON_INGOT, 2, 6, 0.5),
        (items::DIAMOND, 1, 3, 0.35),
        (items::ROTTEN, 2, 6, 0.3),
        (items::TANTO, 1, 1, 0.1),
        (items::TAMA_SHARD, 1, 1, 0.08),
        // Comme le donjon et la pyramide : selle et armures de cheval.
        (items::SADDLE, 1, 1, 0.25),
        (items::BAJO_IRON, 1, 1, 0.15),
        (items::BAJO_GOLD, 1, 1, 0.1),
        (items::BAJO_DIAMOND, 1, 1, 0.05),
        (items::BAJO_COPPER, 1, 1, 0.12),
        // Comme le donjon : la pomme doree, parfois l'enchantee.
        (items::KIN_RINGO, 1, 1, 0.2),
        (items::KIN_RINGO_KAMI, 1, 1, 0.03),
        // Le gabarit maki-e de la dune, comme dans la pyramide (deux tirages d'un septieme).
        (crate::makie::template(crate::makie::DUNE), 1, 1, 0.265),
        // G7 : la nafuda, comme dans le donjon (20 sur 144, un a trois tirages).
        (items::NAFUDA, 1, 1, 0.26),
    ];
    let temple: [(crate::items::Id, i32, i32, f32); 17] = [
        (items::GOLD_INGOT, 2, 5, 0.6),
        (items::KOBAN, 2, 6, 0.6),
        (items::KUNAI, 4, 8, 0.5),
        (items::ARROW, 6, 12, 0.5),
        (items::DIAMOND, 1, 3, 0.4),
        (items::IRON_INGOT, 2, 5, 0.4),
        (items::YUMI, 1, 1, 0.15),
        (items::MAKIMONO, 1, 1, 0.2),
        (items::KAPPA_SHELL, 1, 1, 0.12),
        (items::SADDLE, 1, 1, 0.12),
        (items::BAJO_IRON, 1, 1, 0.08),
        (items::BAJO_GOLD, 1, 1, 0.06),
        (items::BAJO_DIAMOND, 1, 1, 0.04),
        (items::BAJO_COPPER, 1, 1, 0.08),
        // Comme la pyramide du desert : la pomme doree, parfois l'enchantee.
        (items::KIN_RINGO, 1, 1, 0.2),
        (items::KIN_RINGO_KAMI, 1, 1, 0.03),
        // Le gabarit maki-e de la foret, comme dans le temple de la jungle (un sur trois).
        (crate::makie::template(crate::makie::WILD), 1, 1, 0.333),
    ];
    let ruin: [(crate::items::Id, i32, i32, f32); 6] = [
        (OBSIDIAN as crate::items::Id, 1, 3, 0.8),
        (items::FLINT, 1, 3, 0.6),
        (items::LIGHTER, 1, 1, 0.5),
        (items::GOLD_INGOT, 1, 3, 0.4),
        (items::EMBER_CRYSTAL, 1, 3, 0.3),
        (items::KOBAN, 1, 3, 0.3),
    ];
    // La cave de la kamakura (igloo_chest) : la pomme doree a coup sur, de quoi guerir le tsukimono des geoles.
    let igloo: [(crate::items::Id, i32, i32, f32); 8] = [
        (items::KIN_RINGO, 1, 1, 1.0),
        (items::APPLE, 1, 3, 0.6),
        (items::COAL, 1, 4, 0.6),
        (items::KOBAN, 1, 3, 0.5),
        (items::WHEAT_ITEM, 2, 3, 0.4),
        (items::ROTTEN, 1, 1, 0.3),
        (items::tool_id(items::AXE, 1), 1, 1, 0.15),
        (items::IRON_INGOT, 1, 2, 0.15),
    ];
    // La tour de la yagura (pillager_outpost) : le dokyu une fois sur deux, des vivres, du keyaki, du materiel d'archer,
    // un makimono parfois, deux gabarits maki-e de la sentinelle une fois sur quatre ; et toujours un horagai.
    let outpost: [(crate::items::Id, i32, i32, f32); 12] = [
        (items::DOKYU, 1, 1, 0.5),
        (items::WHEAT_ITEM, 3, 5, 0.6),
        (items::KABU_ITEM, 2, 5, 0.5),
        (items::CARROT_ITEM, 3, 5, 0.5),
        (crate::woods::id(crate::woods::LOG, crate::woods::KEYAKI) as crate::items::Id, 2, 3, 0.9),
        (items::XP_BOTTLE, 1, 1, 0.6),
        (items::STRING, 1, 6, 0.4),
        (items::ARROW, 2, 7, 0.4),
        (crate::blocks::HOOK as crate::items::Id, 1, 3, 0.3),
        (items::IRON_INGOT, 1, 3, 0.3),
        (items::MAKIMONO, 1, 1, 0.1),
        (crate::makie::template(crate::makie::SENTRY), 2, 2, 0.25),
    ];
    // Le torii en ruine de la generation 2 (ruined_portal) : obsidienne, silex, fer et or en pepites, briquet, l'or des
    // armes, des outils et des armures, la pomme doree, et, rares, le bajo d'or, un bloc d'or, une cloche, la pomme divine.
    let ruin2: [(crate::items::Id, i32, i32, f32); 17] = [
        (OBSIDIAN as crate::items::Id, 1, 2, 0.5),
        (items::FLINT, 1, 4, 0.5),
        (items::IRON_NUGGET, 9, 18, 0.5),
        (items::LIGHTER, 1, 1, 0.5),
        (items::KIN_RINGO, 1, 1, 0.2),
        (items::GOLD_NUGGET, 4, 24, 0.2),
        (items::tool_id(items::SWORD, 6), 1, 1, 0.2),
        (items::tool_id(items::AXE, 6), 1, 1, 0.15),
        (items::tool_id(0, 6), 1, 1, 0.15),
        (items::armor_id(0, 3), 1, 1, 0.15),
        (items::armor_id(3, 3), 1, 1, 0.15),
        (items::GOLD_INGOT, 2, 8, 0.1),
        (items::BAJO_GOLD, 1, 1, 0.07),
        (items::CARROT_ITEM, 4, 12, 0.05),
        (crate::blocks::GOLD_BLOCK as crate::items::Id, 1, 2, 0.02),
        (crate::blocks::BONSHO as crate::items::Id, 1, 1, 0.02),
        (items::KIN_RINGO_KAMI, 1, 1, 0.02),
    ];
    // Le campement de ronin abandonne : ce que les ronin ont laisse en partant.
    let camp: [(crate::items::Id, i32, i32, f32); 10] = [
        (items::BREAD, 1, 3, 0.5),
        (items::COAL, 2, 6, 0.5),
        (items::STRING, 1, 4, 0.4),
        (items::ARROW, 3, 8, 0.4),
        (TORCH as crate::items::Id, 2, 5, 0.4),
        (items::FLINT, 1, 3, 0.3),
        (items::KOBAN, 1, 3, 0.3),
        (items::armor_id(0, 0), 1, 1, 0.2),
        (items::tool_id(items::SWORD, 2), 1, 1, 0.1),
        (items::MAKIMONO, 1, 1, 0.05),
    ];
    // Les coffres du yashiki hante (woodland_mansion) : la tsuna, la pomme doree (et, rare, la divine), deux rekōdo, le
    // makimono, l'armure de fer ou de diamant, la houe de diamant ; des vivres et des graines, du fer, de l'or, un seau,
    // de la poudre de volt, du charbon ; des os, de la chair pourrie, du fil ; le gabarit maki-e du shikigami.
    let mansion: [(crate::items::Id, i32, i32, f32); 22] = [
        (items::TSUNA, 1, 1, 0.3),
        (items::KIN_RINGO, 1, 1, 0.25),
        (items::KIN_RINGO_KAMI, 1, 1, 0.03),
        (crate::chikuonki::id(0), 1, 1, 0.15),
        (crate::chikuonki::id(1), 1, 1, 0.15),
        (items::MAKIMONO, 1, 1, 0.15),
        (items::armor_id(1, 2), 1, 1, 0.12),
        (items::armor_id(1, 4), 1, 1, 0.05),
        (items::tool_id(items::HOE, 3), 1, 1, 0.15),
        (items::IRON_INGOT, 1, 4, 0.3),
        (items::GOLD_INGOT, 1, 4, 0.15),
        (items::BREAD, 1, 1, 0.4),
        (items::WHEAT_ITEM, 1, 4, 0.4),
        (items::BUCKET, 1, 1, 0.2),
        (items::VOLT_DUST, 1, 4, 0.3),
        (items::COAL, 1, 4, 0.3),
        (items::SUIKA_SEEDS, 2, 4, 0.2),
        (items::KABOCHA_SEEDS, 2, 4, 0.2),
        (items::BONE, 1, 8, 0.4),
        (items::ROTTEN, 1, 8, 0.4),
        (items::STRING, 1, 8, 0.4),
        (crate::makie::template(crate::makie::VEX), 1, 1, 0.5),
    ];
    // Le Chika-jingū (stronghold_corridor, stronghold_crossing, stronghold_library) : les couloirs gardent la perle,
    // le diamant, le fer et l'or, les armes et armures de fer, la pomme doree, la selle et les bajo, un makimono, le
    // gabarit maki-e de l'oeil ; les croisements, de quoi tenir ; la bibliotheque, des livres, du washi, un ezu vierge,
    // un hōi-ban et des makimono.
    let jingu_corridor: [(crate::items::Id, i32, i32, f32); 18] = [
        (items::PEARL, 1, 1, 0.2),
        (items::DIAMOND, 1, 3, 0.15),
        (items::IRON_INGOT, 1, 5, 0.45),
        (items::GOLD_INGOT, 1, 3, 0.25),
        (items::VOLT_DUST, 4, 9, 0.25),
        (items::BREAD, 1, 3, 0.4),
        (items::APPLE, 1, 3, 0.4),
        (items::tool_id(items::PICK, 2), 1, 1, 0.12),
        (items::tool_id(items::SWORD, 2), 1, 1, 0.12),
        (items::armor_id(0, 2), 1, 1, 0.08),
        (items::armor_id(1, 2), 1, 1, 0.08),
        (items::armor_id(2, 2), 1, 1, 0.08),
        (items::armor_id(3, 2), 1, 1, 0.08),
        (items::KIN_RINGO, 1, 1, 0.08),
        (items::SADDLE, 1, 1, 0.08),
        (items::BAJO_IRON, 1, 1, 0.05),
        (items::MAKIMONO, 1, 1, 0.1),
        (crate::makie::template(crate::makie::EYE), 1, 1, 0.1),
    ];
    let jingu_crossing: [(crate::items::Id, i32, i32, f32); 8] = [
        (items::IRON_INGOT, 1, 5, 0.5),
        (items::GOLD_INGOT, 1, 3, 0.25),
        (items::VOLT_DUST, 4, 9, 0.25),
        (items::COAL, 3, 8, 0.5),
        (items::BREAD, 1, 3, 0.5),
        (items::APPLE, 1, 3, 0.5),
        (items::tool_id(items::PICK, 2), 1, 1, 0.1),
        (items::MAKIMONO, 1, 1, 0.1),
    ];
    let jingu_library: [(crate::items::Id, i32, i32, f32); 6] = [
        (items::BOOK, 1, 3, 0.7),
        (items::WASHI, 2, 7, 0.7),
        (items::EZU_SHIRO, 1, 1, 0.3),
        (items::HOIBAN, 1, 1, 0.3),
        (items::MAKIMONO, 1, 1, 0.8),
        (crate::makie::template(crate::makie::EYE), 1, 1, 0.1),
    ];
    // La Cite de Kurayami (ancient_city, ancient_city_ice_box) : l'eclat de hibiki, le makimono de la Marche furtive,
    // l'eclat de rekōdo et les rekōdo « Jūsan », « Neko » et « Kanata », la pomme divine, les gabarits maki-e de la
    // garde et du silence, la mousse et ses capteurs, les jambieres enchantees ; dans les himuro, de quoi manger et de
    // la glace tassee.
    let city: [(crate::items::Id, i32, i32, f32); 26] = [
        (items::KIN_RINGO_KAMI, 1, 2, 0.03),
        (crate::chikuonki::id(13), 1, 1, 0.03),
        (crate::chikuonki::id(0), 1, 1, 0.06),
        (crate::chikuonki::id(1), 1, 1, 0.06),
        (items::HOIBAN, 1, 1, 0.06),
        (crate::sasayaki::HAHA as crate::items::Id, 1, 2, 0.06),
        (items::TSUNA, 1, 1, 0.06),
        (items::tool_id(items::HOE, 3), 1, 1, 0.06),
        (items::BAJO_DIAMOND, 1, 1, 0.06),
        (items::SADDLE, 1, 1, 0.08),
        (items::armor_id(items::LEGS, 4), 1, 1, 0.06),
        (items::armor_id(items::LEGS, 2), 1, 1, 0.1),
        (items::HIBIKI, 1, 3, 0.15),
        (items::MAKIMONO, 1, 1, 0.15),
        (crate::sasayaki::GOKE as crate::items::Id, 4, 10, 0.1),
        (crate::sasayaki::MIMI as crate::items::Id, 1, 3, 0.1),
        (ROSOKU as crate::items::Id, 1, 4, 0.1),
        (items::SUISHO, 1, 15, 0.1),
        (items::XP_BOTTLE, 1, 3, 0.1),
        (crate::chikuonki::KAKERA, 1, 3, 0.15),
        (items::BONE, 1, 15, 0.2),
        (items::BREAD, 1, 3, 0.1),
        (items::KIN_RINGO, 1, 1, 0.05),
        (crate::makie::template(crate::makie::WARD), 1, 1, 0.05),
        (crate::makie::template(crate::makie::SILENCE), 1, 1, 0.012),
        (items::BOOK, 1, 3, 0.1),
    ];
    let icebox: [(crate::items::Id, i32, i32, f32); 5] = [
        (items::CARROT_ITEM, 1, 10, 0.6),
        (items::BREAD, 1, 6, 0.5),
        (crate::kori::ASSHUKU as crate::items::Id, 2, 6, 0.6),
        (items::SNOWBALL, 2, 6, 0.6),
        (items::APPLE, 1, 4, 0.4),
    ];
    // Le dōjō des épreuves (chests/trial_chambers/supply et entrance) : de quoi tenir, des ya, et parfois une clé.
    let supply: [(crate::items::Id, i32, i32, f32); 10] = [
        (items::ARROW, 4, 14, 0.5),
        (items::BREAD, 1, 3, 0.3),
        (items::EDAMAME, 2, 4, 0.4),
        (items::YAKITORI, 1, 3, 0.2),
        (TORCH as crate::items::Id, 1, 3, 0.4),
        (crate::blocks::ROPE_LADDER as crate::items::Id, 1, 5, 0.2),
        (items::KAZEDAMA, 1, 3, 0.15),
        (items::GREEN_TEA, 1, 2, 0.15),
        (items::IRON_INGOT, 1, 2, 0.1),
        (crate::shiren::KAGI, 1, 1, 0.03),
    ];
    let entrance: [(crate::items::Id, i32, i32, f32); 7] = [
        (crate::shiren::KAGI, 1, 1, 0.068),
        (items::tool_id(items::AXE, 1), 1, 1, 0.2),
        (items::tool_id(items::PICK, 1), 1, 1, 0.2),
        (items::MITSURO, 1, 3, 0.3),
        (crate::ishi::block(crate::ishi::OYA_BRIQUES) as crate::items::Id, 2, 6, 0.4),
        (TORCH as crate::items::Id, 2, 5, 0.4),
        (items::BREAD, 1, 3, 0.3),
    ];
    // Le coffre d'une maison d'Amerique.
    let usa = {
        use crate::apport as a;
        [
            (a::PAIN, 1, 4, 0.7),
            (a::EPI_MAIS, 2, 6, 0.6),
            (a::DOLLAR, 1, 5, 0.6),
            (a::HARICOTS, 2, 6, 0.4),
            (a::GRAINS_BLE, 2, 5, 0.4),
            (a::COTON_FIL, 2, 6, 0.4),
            (a::CUIR_BISON, 1, 2, 0.3),
            (a::SEL, 2, 5, 0.3),
            (items::IRON_INGOT, 1, 3, 0.3),
            (a::PEMMICAN, 1, 3, 0.25),
            (items::BOOK, 1, 2, 0.2),
            (a::TURQUOISE, 1, 2, 0.15),
            (a::COUTEAU, 1, 1, 0.1),
            (a::LASSO, 1, 1, 0.08),
        ]
    };
    // Le coffre au fond d'une mine d'or de la Sierra.
    let mine = {
        use crate::apport as a;
        [
            (items::GOLD_INGOT, 2, 7, 0.8),
            (a::GRAVIER_OR as crate::items::Id, 2, 8, 0.6),
            (items::IRON_INGOT, 2, 5, 0.5),
            (RAIL as crate::items::Id, 8, 20, 0.6),
            (TORCH as crate::items::Id, 4, 12, 0.6),
            (a::HARICOTS, 2, 6, 0.5),
            (a::PAIN, 1, 4, 0.4),
            (a::DOLLAR, 3, 9, 0.5),
            (a::BATEE, 1, 1, 0.3),
            (items::tool_id(items::PICK, 2), 1, 1, 0.25),
            (a::TURQUOISE, 1, 3, 0.2),
            (items::DIAMOND, 1, 1, 0.06),
        ]
    };
    // Les petits lieux d'Amerique (H9) : la cale d'un baleinier, la cabane d'un trappeur, le coeur du labyrinthe.
    let baleinier = {
        use crate::apport as a;
        [
            (a::HARPON, 1, 1, 0.7),
            (a::DOLLAR, 2, 8, 0.7),
            (a::PETROLE, 2, 6, 0.6),
            (items::STRING, 3, 9, 0.5),
            (items::BONE, 2, 7, 0.5),
            (a::TOILE_CIREE, 1, 3, 0.4),
            (items::IRON_INGOT, 1, 5, 0.4),
            (items::GOLD_INGOT, 1, 3, 0.2),
            (a::SEL, 2, 6, 0.4),
            (a::IMPERMEABLE, 1, 1, 0.12),
            (items::HOIBAN, 1, 1, 0.2),
        ]
    };
    let trappeur = {
        use crate::apport as a;
        [
            (a::FOURRURE, 2, 6, 0.8),
            (a::CUIR_BISON, 1, 3, 0.5),
            (a::BOEUF_SECHE, 1, 4, 0.6),
            (a::PEMMICAN, 1, 3, 0.5),
            (items::ARROW, 4, 14, 0.6),
            (a::COUTEAU, 1, 1, 0.35),
            (a::ECORCE_BOULEAU, 1, 4, 0.4),
            (items::COAL, 1, 5, 0.4),
            (a::MANTEAU_BISON, 1, 1, 0.12),
            (a::ATLAS, 1, 1, 0.1),
        ]
    };
    let labyrinthe = {
        use crate::apport as a;
        [
            (a::EPI_MAIS, 4, 12, 0.9),
            (a::POP_CORN, 2, 6, 0.6),
            (a::POMME_AMOUR, 1, 4, 0.6),
            (a::DOLLAR, 3, 9, 0.7),
            (a::COURGE_FRUIT, 1, 4, 0.5),
            (a::BALLE, 1, 2, 0.4),
            (a::CHAPEAU, 1, 1, 0.3),
            (items::DIAMOND, 1, 1, 0.12),
            (items::GOLDEN_DAIKON, 1, 2, 0.4),
        ]
    };
    // Les donjons d'Amerique (H10), a la mesure du kofun, de la cite de Kurayami et de la mine du Japon.
    let banque = {
        use crate::apport as a;
        [
            (a::DOLLAR, 8, 24, 1.0),
            (items::GOLD_INGOT, 3, 9, 0.9),
            (GOLD_BLOCK as crate::items::Id, 1, 2, 0.4),
            (a::TURQUOISE, 2, 6, 0.6),
            (items::DIAMOND, 1, 4, 0.5),
            (items::MAKIMONO, 1, 1, 0.45),
            (items::KIN_RINGO, 1, 1, 0.3),
            (items::SADDLE, 1, 1, 0.3),
            (items::BAJO_GOLD, 1, 1, 0.2),
            (a::CHAPEAU, 1, 1, 0.3),
            (a::LASSO, 1, 1, 0.3),
            (items::TAMA_SHARD, 1, 1, 0.08),
        ]
    };
    let filon = {
        use crate::apport as a;
        [
            (items::GOLD_INGOT, 5, 14, 1.0),
            (items::GOLD_NUGGET, 6, 20, 0.8),
            (GOLD_BLOCK as crate::items::Id, 1, 3, 0.5),
            (items::DIAMOND, 2, 5, 0.55),
            (items::MAKIMONO, 1, 1, 0.5),
            (items::tool_id(items::PICK, 3), 1, 1, 0.3),
            (EXPLOSIVE as crate::items::Id, 1, 4, 0.5),
            (a::BATEE, 1, 1, 0.4),
            (a::SALOPETTE, 1, 1, 0.4),
            (POWERED_RAIL as crate::items::Id, 4, 10, 0.5),
            (items::TAMA_SHARD, 1, 2, 0.15),
            (items::KIN_RINGO_KAMI, 1, 1, 0.04),
        ]
    };
    let station = {
        use crate::apport as a;
        [
            (a::DOLLAR, 4, 14, 0.9),
            (items::VOLT_DUST, 4, 12, 0.7),
            (items::IRON_INGOT, 3, 9, 0.7),
            (a::PETROLE, 2, 6, 0.5),
            (a::PLAFONNIER as crate::items::Id, 2, 6, 0.5),
            (a::CHROME as crate::items::Id, 4, 12, 0.4),
            (items::DIAMOND, 1, 3, 0.35),
            (items::MAKIMONO, 1, 1, 0.35),
            (items::OMINOUS_BOTTLE, 1, 1, 0.15),
            (a::POP_CORN, 2, 6, 0.4),
            (items::KIN_RINGO, 1, 1, 0.15),
        ]
    };
    let sommet = {
        use crate::apport as a;
        [
            (items::DIAMOND, 3, 7, 0.9),
            (a::DOLLAR, 10, 30, 0.9),
            (items::MAKIMONO, 1, 1, 0.8),
            (items::TAMA_SHARD, 1, 2, 0.35),
            (items::armor_id(1, 3), 1, 1, 0.3),
            (items::tool_id(items::SWORD, 3), 1, 1, 0.3),
            (a::FRISE_DECO as crate::items::Id, 8, 20, 0.6),
            (a::VITRAIL_DORE as crate::items::Id, 6, 16, 0.5),
            (a::CHROME as crate::items::Id, 8, 20, 0.5),
            (items::KIN_RINGO, 1, 2, 0.4),
            (items::KIN_RINGO_KAMI, 1, 1, 0.06),
            (a::ATLAS, 1, 1, 0.3),
        ]
    };
    let pirate = {
        use crate::apport as a;
        [
            (items::GOLD_INGOT, 6, 14, 1.0),
            (GOLD_BLOCK as crate::items::Id, 1, 2, 0.5),
            (items::DIAMOND, 2, 5, 0.6),
            (a::TURQUOISE, 2, 8, 0.5),
            (items::GUNJO, 4, 12, 0.5),
            (a::HARPON, 1, 1, 0.5),
            (items::HOIBAN, 1, 1, 0.5),
            (items::MAKIMONO, 1, 1, 0.45),
            (items::PEARL, 1, 3, 0.4),
            (items::KIN_RINGO, 1, 1, 0.25),
            (items::TAMA_SHARD, 1, 1, 0.1),
        ]
    };
    let equipe = {
        use crate::apport as a;
        [
            (items::IRON_INGOT, 4, 12, 0.9),
            (items::COAL, 6, 18, 0.8),
            (RAIL as crate::items::Id, 12, 32, 0.8),
            (POWERED_RAIL as crate::items::Id, 4, 12, 0.5),
            (EXPLOSIVE as crate::items::Id, 1, 4, 0.5),
            (a::BANJO, 1, 1, 0.3),
            (a::PAIN_MAIS, 1, 3, 0.4),
            (items::DIAMOND, 1, 4, 0.45),
            (items::MAKIMONO, 1, 1, 0.4),
            (items::tool_id(items::PICK, 3), 1, 1, 0.2),
            (items::KIN_RINGO, 1, 1, 0.2),
        ]
    };
    let ancient = table == crate::kurayami::LOOT_CITY;
    let camp_chest = table == st::LOOT_CAMP && dim == SURFACE;
    let horn = table == st::LOOT_OUTPOST && dim != ABYSS && dim != ZENITH;
    let special: Option<&[(crate::items::Id, i32, i32, f32)]> = match (dim, table) {
        (ABYSS, _) => Some(&yomi),
        (ZENITH, _) => Some(&sky),
        (_, crate::usa::villages::COFFRE) => Some(&usa),
        (_, crate::usa::grottes::COFFRE_MINE) => Some(&mine),
        (_, crate::usa::villages::COFFRE_BALEINIER) => Some(&baleinier),
        (_, crate::usa::villages::COFFRE_TRAPPEUR) => Some(&trappeur),
        (_, crate::usa::villages::COFFRE_LABYRINTHE) => Some(&labyrinthe),
        (_, crate::usa::donjons::COFFRE_BANQUE) => Some(&banque),
        (_, crate::usa::donjons::COFFRE_OR) => Some(&filon),
        (_, crate::usa::donjons::COFFRE_METRO) => Some(&station),
        (_, crate::usa::donjons::COFFRE_TOUR) => Some(&sommet),
        (_, crate::usa::donjons::COFFRE_PIRATE) => Some(&pirate),
        (_, crate::usa::donjons::COFFRE_TUNNEL) => Some(&equipe),
        (_, st::LOOT_HOUSE) => Some(&house),
        (_, st::LOOT_SHRINE) => Some(&shrine),
        (_, st::LOOT_TOMB) => Some(&tomb),
        (_, st::LOOT_TEMPLE) => Some(&temple),
        (_, st::LOOT_RUIN) if seed.deep() => Some(&ruin2),
        (_, st::LOOT_RUIN) => Some(&ruin),
        (_, st::LOOT_CAMP) => Some(&camp),
        (_, st::LOOT_MANSION) => Some(&mansion),
        (_, st::LOOT_IGLOO) => Some(&igloo),
        (_, st::LOOT_OUTPOST) => Some(&outpost),
        (_, crate::jingu::LOOT_CORRIDOR) => Some(&jingu_corridor),
        (_, crate::jingu::LOOT_CROSSING) => Some(&jingu_crossing),
        (_, crate::jingu::LOOT_LIBRARY) => Some(&jingu_library),
        (_, crate::kurayami::LOOT_CITY) => Some(&city),
        (_, crate::kurayami::LOOT_ICEBOX) => Some(&icebox),
        (_, crate::shiren::LOOT_SUPPLY) => Some(&supply),
        (_, crate::shiren::LOOT_ENTRANCE) => Some(&entrance),
        _ => None,
    };
    if let Some(table) = special {
        for (id, lo, hi, chance) in table {
            if rng.chance(*chance) {
                let mut st = Stack::new(*id, rng.range(*lo, hi + 1).min(items::max_stack(*id) as i32) as u8);
                // Un makimono trouve porte un enchantement au hasard, tresors compris.
                if *id == items::MAKIMONO {
                    st.ench = crate::ench::random_any(rng.range(0, i32::MAX) as u64);
                }
                // A Kurayami, le makimono porte la Marche furtive, les jambieres et la houe un enchantement de 20 a 50.
                if ancient {
                    if *id == items::MAKIMONO {
                        st.ench = crate::ench::Ench::NONE.with(crate::ench::SWIFT_SNEAK, rng.range(1, 4) as u8);
                    } else if *id == items::armor_id(items::LEGS, 4) || *id == items::tool_id(items::HOE, 3) {
                        st.ench = crate::ench::with_levels(*id, rng.range(30, 51) as u32, rng.range(0, i32::MAX) as u64);
                    } else if *id == items::armor_id(items::LEGS, 2) {
                        st.ench = crate::ench::with_levels(*id, rng.range(20, 40) as u32, rng.range(0, i32::MAX) as u64);
                    }
                }
                slots[rng.range(0, 27) as usize] = Some(st);
            }
        }
        // G7 : le campement abandonne garde la carte d'un autre campement (abandoned_camp_common_chest) ; son coffre
        // tient aussi lieu du coffre secret, qui garde une fois sur quatre une carte plus lointaine
        // (abandoned_camp_secret_chest : Kurayami, le dojo, les galeries, le kofun, le temple, les torii, le yashiki).
        if camp_chest {
            use crate::ezu as z;
            let free = |slots: &Vec<Slot>, k: usize| (0..27).filter(|i| slots[*i].is_none()).nth(k).unwrap_or(26);
            let at = free(&slots, rng.range(0, 6) as usize);
            slots[at] = Some(z::explorer(z::CAMP));
            if rng.chance(0.25) {
                let far = [z::ANCIENT_CITY, z::TRIAL, z::MINESHAFT, z::DESERT_PYRAMID, z::JUNGLE, z::WARM_RUINS, z::MANSION];
                let kind = far[rng.range(0, far.len() as i32) as usize];
                let at = free(&slots, rng.range(0, 6) as usize);
                slots[at] = Some(z::explorer(kind));
            }
        }
        // Le horagai de la yagura sonne l'un des quatre airs du yagi calme (regular_goat_horns).
        if horn {
            let free = (0..27).filter(|i| slots[*i].is_none()).nth(rng.range(0, 8) as usize).unwrap_or(26);
            slots[free] = Some(Stack { art: rng.range(0, 4) as _, ..Stack::new(items::HORAGAI, 1) });
        }
        if dim == ZENITH && !seed.deep() {
            // Le tresor de la pagode : la robe de plumes, a coup sur (la generation 2 la met dans le navire celeste).
            slots[13] = Some(Stack::new(items::HAGOROMO, 1));
        } else if slots.iter().all(|s| s.is_none()) {
            slots[13] = Some(Stack::new(table[0].0, table[0].1 as u8));
        }
        return slots;
    }
    let table: [(crate::items::Id, i32, i32, f32); 20] = [
        (RAIL as crate::items::Id, 4, 9, 0.6),
        (items::COAL, 2, 7, 0.6),
        (TORCH as crate::items::Id, 2, 7, 0.5),
        (items::BREAD, 1, 4, 0.5),
        (items::IRON_INGOT, 1, 5, 0.45),
        (items::VOLT_DUST, 2, 7, 0.35),
        (items::ARROW, 4, 9, 0.35),
        (items::SEEDS, 2, 5, 0.3),
        (items::KABOCHA_SEEDS, 1, 3, 0.25),
        (items::SUIKA_SEEDS, 1, 3, 0.25),
        (items::GOLD_INGOT, 1, 3, 0.25),
        (items::KUNAI, 2, 5, 0.2),
        (items::FERTILIZER, 2, 5, 0.2),
        (items::DRIED_TEA, 1, 4, 0.2),
        (POWERED_RAIL as crate::items::Id, 1, 4, 0.15),
        (items::CART, 1, 1, 0.08),
        (items::DIAMOND, 1, 2, 0.08),
        (items::TANTO, 1, 1, 0.05),
        (items::TAMAHAGANE, 1, 1, 0.02),
        // Comme la mine abandonnee : 4 a 9 gunjo, tires en dernier pour que le reste du butin ne change pas.
        (items::GUNJO, 4, 9, 0.2),
    ];
    for (id, lo, hi, chance) in table {
        if rng.chance(chance) {
            let slot = rng.range(0, 27) as usize;
            slots[slot] = Some(Stack::new(id, rng.range(lo, hi + 1).min(items::max_stack(id) as i32) as u8));
        }
    }
    if slots.iter().all(|s| s.is_none()) {
        slots[13] = Some(Stack::new(items::COAL, 3));
    }
    slots
}

pub const SURFACE: crate::terre::Terre = crate::terre::JAPON;
/// Monde souterrain de roche ardente et de lave.
pub const ABYSS: crate::terre::Terre = crate::terre::YOMI;
/// Iles flottantes dans le vide, repaire du Wyrm.
pub const ZENITH: crate::terre::Terre = crate::terre::TAKAMA;

/// Genere un chunk de la dimension demandee.
pub fn generate(dim: crate::terre::Terre, seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = match dim {
        ABYSS => abyss(seed, cx, cz),
        ZENITH => zenith(seed, cx, cz),
        _ if crate::terre::sol(dim).is_some() => crate::terre::sol(dim).map_or_else(Chunk::new, |s| (s.chunk)(seed, cx, cz)),
        // G70 : un monde tatami a decor (generation 4) passe par la surface, ses couches au lieu du relief.
        _ if seed.flat() && seed.gen() >= 4 && crate::sekai::flat_of(seed).is_some_and(|f| f.decor && !f.layers.is_empty()) => surface(seed, cx, cz),
        _ if seed.flat() => {
            let mut c = crate::sekai::flat_chunk_of(seed, cx, cz);
            // G69 : en generation 4, les structures que le prereglage garde.
            if seed.gen() >= 4 {
                crate::sekai::flat_structures(&mut c, seed, cx, cz);
            }
            c
        }
        _ if seed.kind() == crate::sekai::DEBOGAGE => crate::sekai::debug_chunk(cx, cz),
        _ => surface(seed, cx, cz),
    };
    let content = crate::mods::content();
    if !content.ores.is_empty() {
        mod_ores(&mut c, &content.ores, dim, seed, cx, cz);
    }
    // Les tranches toutes d'air, de pierre ou de metadonnees nulles se replient (voir `tranches`).
    c.compact();
    c
}

/// Filons des mods : des amas semes dans le chunk, toujours les memes pour une meme graine.
fn mod_ores(c: &mut Chunk, ores: &[crate::mods::OreDef], dim: crate::terre::Terre, seed: Seed, cx: i32, cz: i32) {
    for (k, ore) in ores.iter().enumerate().filter(|(_, o)| o.dim == dim) {
        let mut rng = crate::util::Rng::new(hash(cx, k as i32, cz, seed ^ 0x0E5_0E5) as u64 | 1 << 40);
        let top = (ore.max_y as i32).min(crate::chunk::H as i32 - 1);
        let low = (ore.min_y as i32).clamp(1, top);
        for _ in 0..ore.veins {
            let (mut x, mut y, mut z) = (rng.range(0, 16), rng.range(low, top + 1), rng.range(0, 16));
            for _ in 0..ore.size.max(1) {
                let here = c.get(x as usize, y as usize, z as usize);
                // Sans bloc designe, le filon prend la place de la roche du lieu.
                let rock = ore.replace == AIR && matches!(here, STONE | SLATE | ABYSS_ROCK | ZENITH_STONE);
                if rock || (ore.replace != AIR && here == ore.replace) {
                    c.set(x as usize, y as usize, z as usize, ore.block);
                }
                // L'amas s'etend d'un pas au hasard, sans sortir du chunk.
                match rng.range(0, 3) {
                    0 => x = (x + rng.range(-1, 2)).clamp(0, 15),
                    1 => y = (y + rng.range(-1, 2)).clamp(low, top),
                    _ => z = (z + rng.range(-1, 2)).clamp(0, 15),
                }
            }
        }
    }
}

/// Contrees de Yomi, le pays des morts.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Yomi {
    /// Landes de braise : roche nue et lave.
    Wastes,
    /// Bois de higanbana : mousse pourpre, arbres rouges, fleurs des morts.
    Crimson,
    /// Vallee des ames : sable des ames, onibi, ossements.
    Souls,
    /// Coulees de basalte.
    Basalt,
    /// Bois d'asagi : mousse bleu-vert, champignons asagi (generation 2).
    Warped,
}

impl Yomi {
    pub fn name(self) -> &'static str {
        match self {
            Yomi::Wastes => "Landes de braise",
            Yomi::Crimson => "Bois de higanbana",
            Yomi::Souls => "Vallée des âmes",
            Yomi::Basalt => "Coulées de basalte",
            Yomi::Warped => "Bois d'asagi",
        }
    }
}

impl Cavern {
    pub fn name(self) -> &'static str {
        match self {
            Cavern::Plain => "grottes nues",
            Cavern::Mossy => "grottes moussues",
            Cavern::Dripstone => "grottes à concrétions",
            Cavern::Kurayami => "gouffre de Kurayami",
            Cavern::Io => "grottes d'iō",
        }
    }
}

pub fn yomi_biome(seed: Seed, x: i32, z: i32) -> Yomi {
    if seed.deep() {
        return crate::meido::biome(seed, x, z);
    }
    let (fx, fz) = (x as f64, z as f64);
    let n = noise2(fx * 0.008, fz * 0.008, seed.wrapping_add(45));
    if n > 0.3 {
        Yomi::Crimson
    } else if n < -0.3 {
        Yomi::Souls
    } else if noise2(fx * 0.008, fz * 0.008, seed.wrapping_add(46)) > 0.35 {
        Yomi::Basalt
    } else {
        Yomi::Wastes
    }
}

/// Ce bloc est-il dans une piece de forteresse ? La ou les monstres de la forteresse remplacent ceux de la contree
/// (StructureSpawnOverride, PIECE ; voir `toride`).
pub fn in_fortress(seed: Seed, p: [i32; 3]) -> bool {
    crate::toride::inside(seed, p)
}

fn abyss(seed: Seed, cx: i32, cz: i32) -> Chunk {
    if seed.deep() {
        let mut c = crate::meido::generate(seed, cx, cz);
        crate::toride::build(&mut c, seed, cx, cz);
        crate::onigashima::build(&mut c, seed, cx, cz);
        return c;
    }
    let mut c = Chunk::new();
    let top = YOMI_TOP;
    let rockish = |b: B| b == ABYSS_ROCK || b == BASALT;
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
            let (fx, fz) = (x as f64, z as f64);
            let biome = yomi_biome(seed, x, z);
            let rock = if biome == Yomi::Basalt { BASALT } else { ABYSS_ROCK };
            for y in 0..=top {
                let b = if y == 0 || y == top {
                    BEDROCK
                } else {
                    let fy = y as f64;
                    let n = noise3(fx * 0.022, fy * 0.035, fz * 0.022, seed.wrapping_add(40))
                        + 0.35 * noise3(fx * 0.07, fy * 0.07, fz * 0.07, seed.wrapping_add(41));
                    // Plancher et plafond pleins : la roche gagne pres des bords.
                    let edge = (12 - y).max(y - (top - 14)).max(0) as f32 / 12.0;
                    if n + edge * 1.3 > 0.05 {
                        rock
                    } else if y <= 30 {
                        LAVA
                    } else {
                        AIR
                    }
                };
                c.set(lx, y as usize, lz, b);
            }
            for y in 32..top as usize {
                let r = hash(x, y as i32, z, seed.n);
                // Blocs de braise accroches aux plafonds.
                if rockish(c.get(lx, y, lz)) && c.get(lx, y - 1, lz) == AIR && r % 30 == 0 {
                    c.set(lx, y, lz, EMBER);
                }
                // Sols : chaque contree a le sien.
                if c.get(lx, y, lz) != AIR || !rockish(c.get(lx, y - 1, lz)) || c.get(lx, y + 1, lz) != AIR {
                    continue;
                }
                match biome {
                    Yomi::Crimson => {
                        c.set(lx, y - 1, lz, CRIMSON_MOSS);
                        let inside = (2..14).contains(&lx) && (2..14).contains(&lz);
                        if r % 37 == 1 && inside && y + 9 < top as usize {
                            // Arbre rouge : tronc sombre, boule de feuillage ecarlate.
                            let trunk = 4 + (r >> 8) as usize % 3;
                            for dy in -2i32..=1 {
                                let rad: i32 = if dy >= 0 { 1 } else { 2 };
                                for dz in -rad..=rad {
                                    for dx in -rad..=rad {
                                        let (ux, uy, uz) = ((lx as i32 + dx) as usize, (y + trunk) as i32 + dy, (lz as i32 + dz) as usize);
                                        if c.get(ux, uy as usize, uz) == AIR && !(dx.abs() == rad && dz.abs() == rad && rad == 2) {
                                            c.set(ux, uy as usize, uz, MAPLE_LEAVES);
                                        }
                                    }
                                }
                            }
                            for dy in 0..trunk {
                                c.set(lx, y + dy, lz, LOG);
                            }
                        } else if r % 6 == 0 {
                            c.set(lx, y, lz, FLOWER);
                        }
                    }
                    Yomi::Souls => {
                        c.set(lx, y - 1, lz, SOUL_SAND);
                        if rockish(c.get(lx, y - 2, lz)) {
                            c.set(lx, y - 2, lz, SOUL_SAND);
                        }
                        if r % 23 == 0 {
                            c.set(lx, y, lz, ONIBI);
                        } else if r % 97 == 1 {
                            // Ossements a demi enfouis.
                            for dy in 0..1 + (r >> 8) as usize % 3 {
                                if c.get(lx, y + dy, lz) == AIR {
                                    c.set(lx, y + dy, lz, BONE_BLOCK);
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    // Les forteresses de kuro-renga (voir `toride`).
    crate::toride::build(&mut c, seed, cx, cz);
    // Les bastions de sumi-ishi (voir `onigashima`).
    crate::onigashima::build(&mut c, seed, cx, cz);
    // Minerais : l'or affleure partout, le sable de fer se cache tout en bas, jamais a l'air libre.
    let mut rng = Rng::new(hash(cx, 1, cz, seed.wrapping_add(78)) as u64);
    let mut lode = |c: &mut Chunk, ore: B, meta: u8, count: i32, lo: i32, hi: i32, size: i32, hidden: bool| {
        for _ in 0..count {
            let (mut x, mut y, mut z) = (rng.range(1, 15), rng.range(lo, hi), rng.range(1, 15));
            for _ in 0..size {
                let (ux, uy, uz) = (x.clamp(1, 14) as usize, y.clamp(2, H as i32 - 3) as usize, z.clamp(1, 14) as usize);
                let open = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)]
                    .iter()
                    .any(|(dx, dy, dz)| matches!(c.get((ux as i32 + dx) as usize, (uy as i32 + dy) as usize, (uz as i32 + dz) as usize), AIR | LAVA));
                if rockish(c.get(ux, uy, uz)) && !(hidden && open) {
                    set_m(c, ux, uy, uz, ore, meta);
                }
                match rng.range(0, 3) {
                    0 => x += rng.range(-1, 2),
                    1 => y += rng.range(-1, 2),
                    _ => z += rng.range(-1, 2),
                }
            }
        }
    };
    lode(&mut c, GOLD_ORE, 2, 9, 10, 116, 6, false);
    lode(&mut c, SATETSU, 0, 2, 8, 25, 3, true);
    // Les coulees de basalte : des amas de sumi-ishi dans la roche (les blackstone_blobs des deltas).
    if yomi_biome(seed, cx * 16 + 8, cz * 16 + 8) == Yomi::Basalt {
        lode(&mut c, crate::ishi::block(crate::ishi::SUMI), 0, 12, 5, 116, 20, false);
    }
    // La roche ardente, en amas autour de la mer de lave (ore_magma : quatre de 33, de 27 a 36).
    lode(&mut c, crate::awa::ARDENT, 0, 4, 27, 37, 33, false);
    c
}

/// Centre de l'ile de la pagode, loin au nord de l'ile du Ryujin.
pub const PAGODA: [i32; 2] = [0, 380];

/// Ou veillent les sazae-oni de la pagode (les shulkers d'une cite de l'End), par rapport a son pied : deux sur
/// l'avant-toit du premier etage, une sur celui du second, une pres du tresor.
const PAGODA_SAZAE: [[i32; 3]; 4] = [[4, 6, 4], [-4, 6, -4], [4, 11, -4], [-1, 11, 1]];

/// Les sazae-oni de la pagode qui tombent dans ce chunk : (position, creature).
pub fn pagoda_guards(seed: Seed, cx: i32, cz: i32) -> Vec<([f64; 3], crate::mobs::Espece)> {
    if seed.deep() {
        return crate::takama::city_guards(seed, cx, cz);
    }
    PAGODA_SAZAE
        .iter()
        .map(|d| [PAGODA[0] + d[0], 64 + d[1], PAGODA[1] + d[2]])
        .filter(|w| w[0].div_euclid(16) == cx && w[2].div_euclid(16) == cz)
        .map(|w| ([w[0] as f64 + 0.5, w[1] as f64, w[2] as f64 + 0.5], crate::mobs::SAZAE_ONI))
        .collect()
}

/// Hauteur du sol d'une ile de Takamagahara et son epaisseur, ou None dans le vide.
fn zenith_column(seed: Seed, x: i32, z: i32) -> Option<(i32, i32)> {
    let (fx, fz) = (x as f32, z as f32);
    let d = (fx * fx + fz * fz).sqrt();
    let dp = ((fx - PAGODA[0] as f32).powi(2) + (fz - PAGODA[1] as f32).powi(2)).sqrt();
    if dp < 30.0 {
        // Ile de la pagode : toujours la, quel que soit le hasard des ilots.
        let n = fbm2(fx * 0.02, fz * 0.02, seed.wrapping_add(52), 3);
        let thick = (1.0 - (dp / 30.0).powi(2)) * 14.0 + n * 3.0;
        (thick >= 1.0).then_some((64, thick as i32))
    } else if d < 72.0 {
        let n = fbm2(fx * 0.02, fz * 0.02, seed.wrapping_add(50), 3);
        let thick = (1.0 - (d / 72.0).powi(2)) * 26.0 + n * 5.0;
        (thick >= 1.0).then(|| (64 + (n * 3.0) as i32, thick as i32))
    } else if d > 150.0 {
        // Ilots lointains.
        let n = fbm2(fx * 0.012, fz * 0.012, seed.wrapping_add(51), 3);
        (n > 0.3).then(|| (62 + (n * 8.0) as i32, ((n - 0.3) * 90.0) as i32 + 1))
    } else {
        None
    }
}

/// Ou se posent les cristaux reiseki, au sommet des dix aiguilles (voir `ryujin`).
pub fn zenith_crystals(seed: Seed) -> Vec<[i32; 3]> {
    crate::ryujin::crystal_spots(seed)
}

/// Le pied de l'autel du retour, au centre de l'ile du Ryujin (voir `ryujin`).
pub fn podium(seed: Seed) -> [i32; 3] {
    if seed.deep() {
        return [0, crate::ryujin::podium_y(crate::takama::surface_y(seed, 0, 0).unwrap_or(60)), 0];
    }
    [0, crate::ryujin::podium_y(zenith_column(seed, 0, 0).map_or(64, |t| t.0)), 0]
}

/// Bloc de la pagode a cette position relative a son pied : trois etages de bois,
/// avant-toits de tuiles a chaque niveau, deux volees de marches, le tresor tout en haut.
fn pagoda_block(dx: i32, dy: i32, dz: i32) -> Option<B> {
    const HALF: i32 = 3;
    let (ax, az) = (dx.abs(), dz.abs());
    let m = ax.max(az);
    if !(1..=21).contains(&dy) || m > HALF + 2 {
        return None;
    }
    if dy > 15 {
        // Toit en pyramide, puis fleche.
        return if dy <= 19 && m <= HALF + 1 - (dy - 16) {
            Some(BRICK)
        } else if m == 0 {
            Some(LOG)
        } else {
            None
        };
    }
    let (storey, level) = ((dy - 1) / 5, (dy - 1) % 5);
    if level == 4 {
        // Plancher de l'etage suivant, borde d'un avant-toit ; une tremie laisse passer l'escalier.
        if m > HALF {
            return Some(BRICK);
        }
        let hole = match storey {
            0 => dz == 2 && (dx == 0 || dx == 1),
            1 => dz == -2 && (dx == 0 || dx == -1),
            _ => false,
        };
        return Some(if hole { AIR } else { PLANKS });
    }
    if m > HALF {
        return None;
    }
    if m == HALF {
        if ax == HALF && az == HALF {
            return Some(LOG);
        }
        // Portes au rez-de-chaussee, fenetres au-dessus, au milieu de chaque face.
        let middle = ax.min(az) == 0;
        return Some(if middle && ((storey == 0 && level < 2) || (storey > 0 && level == 1)) { AIR } else { PLANKS });
    }
    // Marches : une volee vers +X au rez-de-chaussee, une vers -X au premier.
    let step = match storey {
        0 if dz == 2 => Some(dx + 2),
        1 if dz == -2 => Some(2 - dx),
        _ => None,
    };
    if step == Some(level) {
        return Some(PLANKS);
    }
    Some(match (storey, level, m) {
        (0, 0, 0) => SPAWNER,
        (2, 0, 0) => CHEST,
        _ => AIR,
    })
}

fn zenith(seed: Seed, cx: i32, cz: i32) -> Chunk {
    if seed.deep() {
        let mut c = crate::takama::generate(seed, cx, cz);
        crate::ryujin::paint_spikes(&mut c, seed, cx, cz);
        if (-1..=0).contains(&cx) && (-1..=0).contains(&cz) {
            crate::ryujin::paint_podium(&mut c, cx, cz, podium(seed)[1], false);
        }
        return c;
    }
    let mut c = Chunk::new();
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
            let Some((top, thick)) = zenith_column(seed, x, z) else { continue };
            for y in (top - thick).max(1)..=top {
                c.set(lx, y as usize, lz, ZENITH_STONE);
            }
            let (dx, dz) = (x - PAGODA[0], z - PAGODA[1]);
            if dx.abs() <= 5 && dz.abs() <= 5 {
                // Pagode, sur un socle a niveau.
                for dy in 1..=21 {
                    if let Some(b) = pagoda_block(dx, dy, dz) {
                        c.set(lx, (top + dy) as usize, lz, b);
                    }
                }
            } else if (dx, dz) == (0, -9) {
                // Porte celeste du retour, devant la pagode.
                c.set(lx, top as usize + 1, lz, GATEWAY);
            }
        }
    }
    // Glycine celeste : sur les ilots lointains, un arbre de liane par chunk (une fois sur deux), pousse d'un coup du
    // milieu du chunk (generatePlant, ecart de 8 : il ne deborde pas du chunk).
    let h = hash(cx, 9, cz, seed.n);
    let (rx, rz) = (7 + (h & 1) as usize, 7 + ((h >> 1) & 1) as usize);
    let (x, z) = (cx * 16 + rx as i32, cz * 16 + rz as i32);
    if (h >> 2) % 2 == 0 && (x as f32).hypot(z as f32) > 150.0 {
        if let Some((top, _)) = zenith_column(seed, x, z).filter(|t| t.1 >= 4) {
            let root = [rx as i32, top + 1, rz as i32];
            let mut s = hash(cx, 10, cz, seed.n) as u64 | 1;
            let mut rng = |n: u32| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((s >> 33) as u32) % n.max(1)
            };
            let get = |p: [i32; 3]| if (0..16).contains(&p[0]) && (0..16).contains(&p[2]) && (0..H as i32).contains(&p[1]) { c.get(p[0] as usize, p[1] as usize, p[2] as usize) } else { AIR };
            let plan = crate::glycine::tree(get, root, crate::glycine::SPREAD, H as i32 - 1, &mut rng);
            for (p, b, m) in plan {
                let i = crate::chunk::idx(p[0] as usize, p[1] as usize, p[2] as usize);
                c.b[i] = b;
                c.m[i] = m;
            }
        }
    }
    // L'arene du Ryujin : ses dix aiguilles et l'autel du retour, vide tant qu'il vit (voir `ryujin`).
    crate::ryujin::paint_spikes(&mut c, seed, cx, cz);
    if (-1..=0).contains(&cx) && (-1..=0).contains(&cz) {
        crate::ryujin::paint_podium(&mut c, cx, cz, podium(seed)[1], false);
    }
    c
}

/// Le sol d'un pays de la generation 2 qui ne suit pas sa famille : (dessus, remplissage).
fn pays_ground(seed: Seed, pays: Pays, x: i32, z: i32, h: i32) -> Option<(B, B)> {
    use Pays::*;
    let under = h < seed.sea();
    // Le bruit de surface, pour les taches de pierre et de gravier.
    let n = || noise2(x as f64 / 24.0, z as f64 / 24.0, seed.wrapping_add(57));
    Some(match pays {
        StonyShore | StonyPeaks => (STONE, STONE),
        Beach | SnowyBeach | Desert => (SAND, SAND),
        WarmOcean | LukewarmOcean | DeepLukewarmOcean if under => (SAND, SAND),
        p if p.is_ocean() && under => (GRAVEL, GRAVEL),
        // Les sommets geles : de la glace tassee par plaques dans la neige.
        FrozenPeaks if n() > 0.2 => (crate::kori::ASSHUKU, crate::kori::ASSHUKU),
        // Les pentes et le bosquet : des trainees de neige poudreuse ou l'on s'enfonce (la bande du bruit `powder_snow`).
        SnowySlopes | Grove if powder_band(seed, x, z, pays == SnowySlopes) => (crate::kori::KONAYUKI, crate::kori::KONAYUKI),
        FrozenPeaks | JaggedPeaks | SnowySlopes => (SNOW, STONE),
        Grove => (SNOW, DIRT),
        MushroomFields if !under => (KINSHI, DIRT),
        // Le canyon : sable rouge au bas, terre cuite en strates sur les reliefs (le marqueur SUYAKI se change en
        // strate a sa hauteur) ; le plateau boise porte de l'herbe et de la terre aretsuchi.
        // G58 : en generation 4, les seuils de Minecraft : le plateau boise au-dessus de la cote 161 (MC 97) plus deux
        // fois l'epaisseur du sol, sa terre aretsuchi dans les bandes du bruit de surface ; la terre cuite du canyon
        // au-dessus de la cote 138 (MC 74) plus l'epaisseur du sol, le sable rouge dessous.
        WoodedBadlands if seed.gen() >= 4 && h >= 161 + 2 * surface_depth(seed, x, z) => (if surface_patch(seed, x, z) { ARETSUCHI } else { GRASS }, DIRT),
        Badlands | ErodedBadlands | WoodedBadlands if seed.gen() >= 4 && h >= 138 + surface_depth(seed, x, z) => (SUYAKI, SUYAKI),
        Badlands | ErodedBadlands | WoodedBadlands if seed.gen() >= 4 => (AKASUNA, AKASUNA),
        WoodedBadlands if h > seed.sea() + 30 => (if n() > 0.0 { GRASS } else { ARETSUCHI }, DIRT),
        Badlands | ErodedBadlands | WoodedBadlands if h <= seed.sea() + 22 + (n() * 6.0) as i32 => (AKASUNA, AKASUNA),
        Badlands | ErodedBadlands | WoodedBadlands => (SUYAKI, SUYAKI),
        // G59 : en generation 4, les seuils de Minecraft sur le bruit de surface (en huitiemes un quart, 8,25) : les
        // eboulis en gravier au-dessus de 2 et au-dessous de −1, en pierre au-dessus de 1, en herbe entre les deux ;
        // les hautes terres d'Aso en pierre au-dessus de 1,75, en terre aretsuchi au-dessus de −0,5 ; les monts
        // battus des vents en pierre au-dessus de 1.
        WindsweptGravellyHills | WindsweptSavanna | WindsweptHills if seed.gen() >= 4 => {
            let v = seed.noises().surface.value(x as f64, 0.0, z as f64) * 8.25;
            match pays {
                WindsweptGravellyHills if v > 2.0 => (GRAVEL, GRAVEL),
                WindsweptGravellyHills if v > 1.0 => (STONE, STONE),
                WindsweptGravellyHills if v > -1.0 => (GRASS, DIRT),
                WindsweptGravellyHills => (GRAVEL, GRAVEL),
                WindsweptSavanna if v > 1.75 => (STONE, STONE),
                WindsweptSavanna if v > -0.5 => (ARETSUCHI, DIRT),
                WindsweptHills if v > 1.0 => (STONE, STONE),
                _ => (GRASS, DIRT),
            }
        }
        WindsweptGravellyHills => {
            let k = n();
            if k.abs() > 0.25 {
                (GRAVEL, GRAVEL)
            } else if k > 0.1 {
                (STONE, STONE)
            } else {
                (GRASS, DIRT)
            }
        }
        // Les hautes terres battues des vents d'Aso : surtout de la terre aretsuchi, des bancs de pierre, un peu d'herbe
        // (la regle de surface de la savane fracassee).
        WindsweptSavanna => {
            let k = n();
            if k > 0.5 {
                (STONE, STONE)
            } else if k > -0.2 {
                (ARETSUCHI, DIRT)
            } else {
                (GRASS, DIRT)
            }
        }
        WindsweptHills | WindsweptForest => {
            if n() > 0.15 {
                (STONE, STONE)
            } else {
                (GRASS, DIRT)
            }
        }
        _ => return None,
    })
}

/// Les plantes des fonds d'un pays de la generation 2 (les `seagrass_*` et `kelp_*` des biomes de Minecraft) : un essai
/// de kelp sur `kelp` colonnes (0 : aucun), d'amamo sur `grass`, et l'amamo grand `tall` fois sur dix. Le kelp
/// pousse dans les mers ordinaires, froides et tiedes, pas dans les mers chaudes ni gelees ; l'amamo est dru dans
/// les mers chaudes et tiedes, plus rare dans le froid, absent sous la banquise ; les fosses l'ont plus souvent
/// grand ; la riviere et le marais en ont, sans kelp.
pub fn sea_plants(p: Pays) -> (u32, u32, u32) {
    use Pays::*;
    match p {
        Ocean => (5, 3, 3),
        DeepOcean => (5, 3, 8),
        ColdOcean => (4, 4, 3),
        DeepColdOcean => (4, 4, 8),
        LukewarmOcean => (6, 2, 3),
        DeepLukewarmOcean => (6, 2, 8),
        WarmOcean => (0, 2, 3),
        River => (0, 3, 4),
        Swamp => (0, 3, 3),
        _ => (0, 0, 0),
    }
}

/// Les trainees de neige poudreuse : une bande etroite d'un bruit lent (0,35 a 0,6 dans les pentes, 0,45 a 0,58 dans
/// le bosquet, comme la regle de surface `powder_snow`).
pub fn powder_band(seed: Seed, x: i32, z: i32, slopes: bool) -> bool {
    let v = noise2(x as f64 / 20.0, z as f64 / 20.0, seed.wrapping_add(461));
    if slopes {
        (0.35..0.6).contains(&v)
    } else {
        (0.45..0.58).contains(&v)
    }
}

/// La strate de terre cuite du canyon de Shigaraki a la hauteur `y` (les bandes des badlands) : par paquets de trois
/// couches, de la terre cuite nue ou orange, coupees de fines couches jaunes, brunes, rouges, blanches ou gris clair ;
/// les strates ondulent un peu d'une colonne a l'autre.
pub fn band(seed: Seed, x: i32, y: i32, z: i32) -> B {
    // G58 : en generation 4, les 192 strates de Minecraft (decalees de quatre blocs au plus par `clay_bands_offset`).
    if seed.gen() >= 4 {
        let n = seed.noises();
        let k = (y - 64 + (n.bands.value(x as f64, 0.0, z as f64) * 4.0).round() as i32).rem_euclid(192);
        return match n.clay[k as usize] {
            crate::bruit::PLAIN => SUYAKI,
            color => crate::dyes::id(crate::dyes::TERRACOTTA_FORM, color),
        };
    }
    // G14 : le decalage des strates suit le bruit `clay_bands_offset` (quatre blocs au plus) ; avant, un bruit lent.
    let k = if seed.mc() {
        y + (seed.noises().bands.value(x as f64, 0.0, z as f64) * 4.0).round() as i32
    } else {
        y + (noise2(x as f64 / 64.0, z as f64 / 64.0, seed.wrapping_add(72)) * 2.0).round() as i32
    };
    let thin = hash(0, k, 0, seed.n.wrapping_add(73));
    let color = if thin % 7 == 0 {
        [crate::dyes::YELLOW, crate::dyes::BROWN, crate::dyes::RED, crate::dyes::WHITE, crate::dyes::LIGHT_GRAY][(thin >> 8) as usize % 5]
    } else if hash(0, k.div_euclid(3), 1, seed.n.wrapping_add(74)) % 5 < 2 {
        crate::dyes::ORANGE
    } else {
        return SUYAKI;
    };
    crate::dyes::id(crate::dyes::TERRACOTTA_FORM, color)
}

/// L'epaisseur du sol d'une colonne (la profondeur des regles de surface de Minecraft, de 0 a 6 environ).
fn surface_depth(seed: Seed, x: i32, z: i32) -> i32 {
    seed.noises().surface_depth(x, z, (hash(x, 0, z, seed.n.wrapping_add(62)) % 1000) as f64 / 1000.0)
}

/// Le bruit de surface tombe-t-il dans l'une des trois bandes ou le canyon garde sa terre cuite nue (ou le plateau
/// boise sa terre aretsuchi) : de −0,909 a −0,5454, de −0,1818 a 0,1818, de 0,5454 a 0,909 ?
fn surface_patch(seed: Seed, x: i32, z: i32) -> bool {
    let v = seed.noises().surface.value(x as f64, 0.0, z as f64);
    (-0.909..=-0.5454).contains(&v) || (-0.1818..=0.1818).contains(&v) || (0.5454..=0.909).contains(&v)
}

/// Les cheminees de fee du canyon erode (eroded_badlands) : la hauteur de la colonne de terre cuite qui se dresse ici,
/// au-dessus du sol `h`. G58 : en generation 4, celles de Minecraft (SurfaceSystem.erodedBadlandsExtension) : la
/// plus petite de |surface × 8,25| et pilier × 15, si elle est positive, au carre fois 2,5, plafonnee par le toit
/// (|toit × 1,5| × 50 arrondi au-dessus, plus 24), au-dessus de la cote 128 (MC 64) ; rien sous l'eau.
fn hoodoo(seed: Seed, x: i32, z: i32, h: i32) -> i32 {
    if seed.gen() >= 4 {
        let n = seed.noises();
        let (fx, fz) = (x as f64, z as f64);
        let d1 = (n.badlands_surface.value(fx, 0.0, fz) * 8.25).abs().min(n.pillar.value(fx * 0.2, 0.0, fz * 0.2) * 15.0);
        if d1 <= 0.0 || h < seed.sea() {
            return 0;
        }
        let roof = (n.pillar_roof.value(fx * 0.75, 0.0, fz * 0.75) * 1.5).abs();
        let top = 64 + (64.0 + (d1 * d1 * 2.5).min((roof * 50.0).ceil() + 24.0)).floor() as i32;
        return (top - h).max(0);
    }
    let a = noise2(x as f64 / 14.0, z as f64 / 14.0, seed.wrapping_add(75));
    let b = noise2(x as f64 / 5.0, z as f64 / 5.0, seed.wrapping_add(76));
    if a < 0.45 {
        0
    } else {
        (((a - 0.45) * 90.0 + b * 4.0) as i32).clamp(0, 34)
    }
}

/// Les regles de surface d'une colonne au sol `h` : son dessus, son remplissage et l'epaisseur du remplissage (sous
/// la pierre). `steep` : la pente raide de Minecraft (voir `surface_upto`). Partagees avec le terrain lointain du
/// client, qui dessine ainsi les memes blocs que les vrais chunks.
pub fn ground_of(seed: Seed, x: i32, z: i32, h: i32, pays: Pays, steep: bool) -> (B, B, i32) {
    if let Some(s) = crate::terre::sol(seed.terre) {
        return (s.dessus)(seed, x, z, h, pays, steep);
    }
    let biome = pays.family();
    let shore = h <= seed.sea() + 1;
    // La mangrove : de la boue jusqu'a quatre cases sous le sol, sous l'eau comme au sec.
    let mud = biome == Biome::Swamp && mangrove_warmth(seed, x, z);
    // Les sols propres aux pays de la generation 2 : (dessus, remplissage).
    let mut own = if seed.deep() { pays_ground(seed, pays, x, z, h) } else { None };
    // G15 : le monde-grotte : de la pierre sous son toit.
    if seed.kind() == crate::sekai::GROTTE {
        own = Some((STONE, STONE));
    }
    // G14 : les pentes raides des montagnes : de la glace tassee sous les sommets geles, la roche nue ailleurs.
    if seed.mc() && matches!(pays, Pays::FrozenPeaks | Pays::JaggedPeaks | Pays::SnowySlopes) && h >= seed.sea() && steep {
        own = Some(if pays == Pays::FrozenPeaks { (crate::kori::ASSHUKU, crate::kori::ASSHUKU) } else { (STONE, STONE) });
    }
    let top = match biome {
        _ if own.is_some() => own.unwrap().0,
        Biome::Swamp if mud => DORO,
        Biome::Cedar if !shore => old_growth_floor(seed, x, z).unwrap_or(GRASS),
        Biome::Swamp => {
            if h >= seed.sea() {
                GRASS
            } else {
                DIRT
            }
        }
        _ if shore => {
            if h > seed.sea() - 4 {
                SAND
            } else {
                GRAVEL
            }
        }
        Biome::Desert => SAND,
        // G14 : les champs et la taiga de neige gardent leur herbe sous une couche de neige ; seule la foret de
        // juhyo pose des blocs de neige.
        Biome::Snow if seed.mc() && pays != Pays::IceSpikes => GRASS,
        Biome::Snow => SNOW,
        Biome::Volcano => BASALT,
        Biome::Mountain => {
            if h > 200 {
                SNOW
            } else {
                STONE
            }
        }
        _ => GRASS,
    };
    let filler = match biome {
        _ if own.is_some() => own.unwrap().1,
        Biome::Swamp if mud => DORO,
        Biome::Swamp => DIRT,
        _ if shore => SAND,
        Biome::Desert => SAND,
        Biome::Mountain => STONE,
        Biome::Volcano => BASALT,
        _ => DIRT,
    };
    let fill = if seed.mc() { 1 + seed.noises().surface_depth(x, z, (hash(x, 0, z, seed.n.wrapping_add(62)) % 1000) as f64 / 1000.0) } else { 4 };
    (top, filler, fill)
}

fn surface(seed: Seed, cx: i32, cz: i32) -> Chunk {
    surface_upto(seed, cx, cz, false)
}

/// G72 : le chunk de la surface tel que le voient les ouvrages des sombres profondeurs de ses voisins : relief,
/// barbe et galeries creusees, sans decor (le proto-chunk de Minecraft a l'etape des features), garde un moment.
fn carved(seed: Seed, cx: i32, cz: i32) -> std::rc::Rc<Chunk> {
    type Key = (u32, u8, u8, i32, i32);
    thread_local! {
        static RAW: std::cell::RefCell<std::collections::HashMap<Key, std::rc::Rc<Chunk>>> = Default::default();
    }
    let key = (seed.n, seed.kind(), seed.gen(), cx, cz);
    if let Some(c) = RAW.with(|r| r.borrow().get(&key).cloned()) {
        return c;
    }
    let c = std::rc::Rc::new(surface_upto(seed, cx, cz, true));
    RAW.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() > 64 {
            r.clear();
        }
        r.insert(key, c.clone());
    });
    c
}

/// La surface ; `raw` : s'arreter apres les galeries creusees (voir `carved`).
fn surface_upto(seed: Seed, cx: i32, cz: i32, raw: bool) -> Chunk {
    let mut c = Chunk::new();
    let (x0, z0) = (cx * 16, cz * 16);
    let mut hs = [[0i32; 16]; 16];
    let mut biomes = [[Biome::Plains; 16]; 16];
    let mut lands = [[Pays::Plains; 16]; 16];
    // Les colonnes d'abord : la pente d'une colonne se lit sur ses voisines du chunk.
    let mut cols = [[(0i32, Pays::Plains); 16]; 16];
    for (lz, row) in cols.iter_mut().enumerate() {
        for (lx, col) in row.iter_mut().enumerate() {
            *col = column_pays(seed, x0 + lx as i32, z0 + lz as i32);
        }
    }
    // G74 : en generation 4, le terrain epouse les structures dans sa densite (le Beardifier de Minecraft) : la
    // hauteur des colonnes touchees suit la densite barbue.
    let mut bearded: Vec<Option<Vec<f32>>> = (0..256).map(|_| None).collect();
    if seed.gen() >= 4 && crate::sekai::flat_of(seed).is_none() {
        let beard = crate::structures::beard_parts(seed, cx, cz);
        if !beard.is_empty() {
            for (lz, row) in cols.iter_mut().enumerate() {
                for (lx, col) in row.iter_mut().enumerate() {
                    let (x, z) = (x0 + lx as i32, z0 + lz as i32);
                    let mut d = crate::chikei::column_density(seed, x, z);
                    if crate::structures::beard_column(&beard, x, z, &mut d) {
                        col.0 = crate::chikei::top(&d);
                        bearded[lz * 16 + lx] = Some(d);
                    }
                }
            }
        }
    }
    // G14 : la pente raide des regles de surface de Minecraft, mesuree dans le chunk : le sol monte d'au moins quatre
    // blocs vers le sud, ou descend d'au moins quatre vers l'est.
    let steep = |lx: usize, lz: usize| -> bool {
        let (n, s) = (cols[lz.saturating_sub(1)][lx].0, cols[(lz + 1).min(15)][lx].0);
        let (w, e) = (cols[lz][lx.saturating_sub(1)].0, cols[lz][(lx + 1).min(15)].0);
        s >= n + 4 || w >= e + 4
    };
    // G70 : un monde tatami a decor : ses couches au lieu du relief, sans barbe, ni galeries, ni decor des grottes (son
    // pays unique n'a pas de grottes), et ses lacs seulement si son prereglage en a.
    let flat_world = crate::sekai::flat_of(seed);
    if flat_world.is_some() {
        c = crate::sekai::flat_chunk_of(seed, cx, cz);
        for lz in 0..16usize {
            for lx in 0..16usize {
                let (h, pays) = cols[lz][lx];
                hs[lz][lx] = h;
                biomes[lz][lx] = pays.family();
                lands[lz][lx] = pays;
            }
        }
    }
    // Terrain, eau et grottes.
    for lz in 0..16usize {
        if flat_world.is_some() {
            break;
        }
        for lx in 0..16usize {
            let (x, z) = (x0 + lx as i32, z0 + lz as i32);
            let (h, pays) = cols[lz][lx];
            let biome = pays.family();
            hs[lz][lx] = h;
            biomes[lz][lx] = biome;
            lands[lz][lx] = pays;
            let ent = entrance(seed, x, z);
            let shore = h <= seed.sea() + 1;
            let (top, filler, fill) = ground_of(seed, x, z, h, pays, steep(lx, lz));
            let mesa = seed.deep() && matches!(pays, Pays::Badlands | Pays::ErodedBadlands | Pays::WoodedBadlands);
            // G58 : les regles de surface ne descendent que huit blocs sous la surface preliminaire.
            let prelim = if mesa && seed.gen() >= 4 { crate::chikei::preliminary(&crate::chikei::shape_of(seed, &crate::chikei::climate(seed, x, z))) } else { 0 };
            // Sous le sable des plages et du desert, du sagan (le gres) : jusqu'a 6 blocs sous les plages, 30 sous le
            // desert, selon un bruit (la profondeur secondaire des regles de surface de Minecraft).
            let sandstone = match (filler, biome) {
                (SAND, Biome::Desert) => 30,
                (SAND, _) => 6,
                _ => 0,
            };
            let sandstone = ((noise2(x as f64 * 0.07, z as f64 * 0.07, seed.wrapping_add(61)) * 0.5 + 0.5).clamp(0.0, 1.0) * sandstone as f32) as i32;
            let sagan = crate::ishi::block(crate::ishi::SAGAN);
            // G14 : l'epaisseur du remplissage suit le bruit de surface (de 0 a 6 blocs, 3 en moyenne).
            let table = water_table(seed, x, z);
            // La generation 2 lit sa densite : pierre la ou elle est positive, de haut en bas, chaque masse pleine avec son
            // dessus ; la generation 1 remplit jusqu'a sa hauteur.
            let sea = seed.sea();
            let dens = seed.deep().then(|| bearded[lz * 16 + lx].take().unwrap_or_else(|| crate::chikei::column_density(seed, x, z)));
            let mut run_top = h;
            let mut was_solid = false;
            for y in (0..=h.max(sea)).rev() {
                // Roche-mere : un plancher plein, puis de plus en plus trouee (sur trois blocs, puis 80, 60, 40, 20 %).
                let bedrock = if seed.kind() == crate::sekai::NUAGES {
                    false
                } else if seed.kind() == crate::sekai::GROTTE && y > crate::sekai::ROOF - 5 {
                    // Le toit du monde-grotte : cinq couches de roche-mere de plus en plus trouees vers le bas.
                    y >= crate::sekai::ROOF || (hash(x, y, z, seed.n.wrapping_add(32)) % 5) as i32 <= y - (crate::sekai::ROOF - 5)
                } else if seed.deep() {
                    crate::chikei::bedrock(seed.n, x, y, z)
                } else {
                    y == 0 || (y <= 3 && hash(x, y, z, seed.n.wrapping_add(30)) % (y as u32 + 1) == 0)
                };
                let solid = match &dens {
                    Some(d) => d[y as usize] > 0.0,
                    None => y <= h,
                };
                // G66 : en generation 4, la nappe de Minecraft, et ses barrieres de roche.
                let aquifer = match &dens {
                    Some(d) if seed.gen() >= 4 && !solid && y <= h => crate::chikei::aquifer_mc(seed, x, y, z, d[y as usize] as f64),
                    _ => u8::MAX,
                };
                let solid = solid || aquifer == 3;
                if solid && !was_solid {
                    run_top = y;
                }
                was_solid = solid;
                // La masse du sol, ou une autre juste sous un surplomb, porte le dessus et le remplissage de son biome.
                let surfaced = run_top == h || run_top > h - 16;
                let depth = run_top - y;
                let mut b = if bedrock {
                    BEDROCK
                } else if !solid && (y > h || dens.is_none()) {
                    if y == sea && (if seed.deep() { temperature_at(seed, pays, x, sea, z) < crate::pays::FREEZING } else { biome == Biome::Snow }) {
                        ICE
                    } else if y <= sea {
                        WATER
                    } else {
                        AIR
                    }
                } else if !solid {
                    match if aquifer != u8::MAX { aquifer } else { crate::chikei::aquifer_of(seed, x, y, z, h) } {
                        0 => AIR,
                        1 => WATER,
                        _ => LAVA,
                    }
                } else if surfaced && depth == 0 {
                    top
                } else if surfaced && depth < fill {
                    filler
                } else if y < SLATE_Y + (hash(x, y, z, seed.wrapping_add(31)) % 8) as i32 {
                    SLATE
                } else if surfaced && depth < fill + sandstone {
                    sagan
                } else {
                    STONE
                };
                // La neige poudreuse ne descend qu'a deux blocs ; dessous, la roche des pentes ou la terre du bosquet.
                if b == crate::kori::KONAYUKI && depth > 1 {
                    b = if pays == Pays::Grove { DIRT } else { STONE };
                }
                // Les pics de pierre : des veines de calcite dans la roche du dessus ; G68 : en generation 4, celles de
                // Minecraft, dans les couches du dessus, la ou le bruit `calcite` est a 0,0125 de zero.
                if seed.gen() >= 4 {
                    if pays == Pays::StonyPeaks && b == STONE && surfaced && depth < fill && seed.noises().calcite.value(x as f64, 0.0, z as f64).abs() <= 0.0125 {
                        b = crate::ishi::block(crate::ishi::HOKAI);
                    }
                } else if seed.deep() && pays == Pays::StonyPeaks && b == STONE && y > h - 10 && calcite_vein(seed, x, y, z) {
                    b = crate::ishi::block(crate::ishi::HOKAI);
                }
                // Les veines geantes (E4) : d'akagane dans le mikage-ishi, de fer dans l'oya-ishi.
                let mut vein_meta = 0;
                if seed.deep() && matches!(b, STONE | SLATE) {
                    if let Some((vb, vm)) = ore_vein(seed, x, y, z) {
                        b = vb;
                        vein_meta = vm;
                    }
                }
                // Le canyon : les strates sous son sol et dans ses reliefs, jusqu'un peu sous la mer.
                // G58 : en generation 4, comme Minecraft : la roche d'une masse dont le dessus atteint la cote 127 (MC 63)
                // moins l'epaisseur du sol se change en strates, jusqu'a huit blocs sous la surface preliminaire ; le
                // dessus garde sa terre cuite nue dans les bandes du bruit de surface.
                let (bands_from, plain_top) = if seed.gen() >= 4 {
                    (y + depth >= sea - (fill - 1) && y >= prelim - 8, b == SUYAKI && depth == 0 && surface_patch(seed, x, z))
                } else {
                    (y >= sea - 8, false)
                };
                if mesa && solid && !bedrock && !plain_top && (b == SUYAKI || ((b == STONE || b == SLATE) && bands_from)) {
                    b = band(seed, x, y, z);
                }
                if !bedrock && solid {
                    let limit = if shore {
                        h - 8
                    } else if ent {
                        h + 1
                    } else {
                        h - 5
                    };
                    // G15 : en generation 3, les grottes sont dans la densite (le routeur de Minecraft).
                    let hollow = if seed.mc() {
                        false
                    } else if seed.deep() {
                        cave_deep(seed, x, y, z, h)
                    } else {
                        cave(seed, x, y, z) || ravine(seed, x, y, z, h)
                    };
                    if y < limit && hollow {
                        // Lave au fond, nappe d'eau la ou le terrain est noye, air ailleurs ; en generation 2, la nappe
                        // locale.
                        b = if seed.deep() {
                            match crate::chikei::aquifer_of(seed, x, y, z, h) {
                                0 => AIR,
                                1 => WATER,
                                _ => LAVA,
                            }
                        } else if y < 12 {
                            LAVA
                        } else if y <= table {
                            WATER
                        } else {
                            AIR
                        };
                    }
                }
                c.set(lx, y as usize, lz, b);
                if vein_meta != 0 && b == IRON_ORE {
                    c.m[idx(lx, y as usize, lz)] = vein_meta;
                }
            }
            // Les cheminees de fee du canyon erode, en strates.
            if seed.deep() && pays == Pays::ErodedBadlands && h > seed.sea() {
                for y in h + 1..=(h + hoodoo(seed, x, z, h)).min(H as i32 - 2) {
                    c.set(lx, y as usize, lz, band(seed, x, y, z));
                }
            }
            // Terres volcaniques : sources chaudes et flaques de lave dans les creux.
            if biome == Biome::Volcano && h > seed.sea() + 2 && c.get(lx, h as usize, lz) == BASALT {
                let pool = noise2(x as f64 * 0.11, z as f64 * 0.11, seed.wrapping_add(32));
                if pool > 0.5 && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dz)| column(seed, x + dx, z + dz).0 >= h) {
                    c.set(lx, h as usize, lz, if pool > 0.78 { LAVA } else { WATER });
                }
            }
        }
    }

    // Generation 2 : le terrain epouse les structures (la barbe, E5), puis les galeries creusees apres le relief (vers
    // et ravins, voir `anagura`).
    if seed.deep() && flat_world.is_none() {
        if seed.gen() < 4 {
            crate::structures::beard(&mut c, seed, cx, cz, &mut hs);
        }
        // G15 : ni le monde-grotte ni celui des nuages n'ont de galeries creusees (pas de carvers dans leurs reglages).
        if !matches!(seed.kind(), crate::sekai::GROTTE | crate::sekai::NUAGES) {
            crate::anagura::carve(&mut c, seed, cx, cz, &hs);
        }
    }
    if raw {
        return c;
    }

    // Decor des grottes (en generation 4, a l'etape de la vegetation : voir plus bas).
    if flat_world.is_none() && seed.gen() < 4 {
        cave_decor(&mut c, seed, cx, cz, &hs);
    }

    // Geode : coquille de basalte, couche de hokai-seki (la calcite), paroi de cristal, coeur vide ; G50 : en
    // generation 4, celle de Minecraft (`geode`).
    if seed.gen() >= 4 {
        // G89 : a l'etape LOCAL_MODIFICATIONS, plus bas.
    } else if let Some((g, radius)) = geode(seed, x0.div_euclid(GEODE_REGION), z0.div_euclid(GEODE_REGION)) {
        for lz in 0..16usize {
            for lx in 0..16usize {
                let (dx, dz) = (x0 + lx as i32 - g[0], z0 + lz as i32 - g[2]);
                if dx.abs() > radius || dz.abs() > radius || g[1] + radius + 6 > hs[lz][lx] {
                    continue;
                }
                for y in (g[1] - radius).max(4)..=g[1] + radius {
                    let d = (((dx * dx + dz * dz + (y - g[1]).pow(2)) as f32).sqrt() + 0.5) as i32;
                    let b = match radius - d {
                        i32::MIN..=-1 => continue,
                        0 => BASALT,
                        1 => crate::ishi::block(crate::ishi::HOKAI),
                        // Le suishō, et une fois sur douze sa roche-mere (GeodeConfiguration : 0,083).
                        2 if hash(x0 + lx as i32, y, z0 + lz as i32, seed.wrapping_add(91)) % 1000 < 83 => crate::suisho::BUDDING,
                        2 => crate::suisho::SUISHO_BLOCK,
                        _ => AIR,
                    };
                    c.set(lx, y as usize, lz, b);
                }
            }
        }
        // Sur chaque roche-mere, vers le creux, une pousse ou un cristal par face, une fois sur trois (0,35).
        for lz in 0..16usize {
            for lx in 0..16usize {
                for y in (g[1] - radius).max(5)..=(g[1] + radius).min(H as i32 - 2) {
                    if c.get(lx, y as usize, lz) != crate::suisho::BUDDING {
                        continue;
                    }
                    for (k, d) in [[0, 1, 0], [0, -1, 0], [1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].into_iter().enumerate() {
                        let (qx, qy, qz) = (lx as i32 + d[0], y + d[1], lz as i32 + d[2]);
                        if !(0..16).contains(&qx) || !(0..16).contains(&qz) || c.get(qx as usize, qy as usize, qz as usize) != AIR {
                            continue;
                        }
                        let r = hash(x0 + qx, qy * 7 + k as i32, z0 + qz, seed.wrapping_add(92));
                        if r % 100 < 35 {
                            let b = crate::suisho::of_stage(((r >> 8) % 4) as u8);
                            set_m(&mut c, qx as usize, qy as usize, qz as usize, b, crate::suisho::facing(d));
                        }
                    }
                }
            }
        }
    }

    // Galeries de mine abandonnees : couloirs de 3 x 3, etais de bois, rails, toiles et coffres.
    // (Generation 2 : les galeries de `kozan`, posees avec les structures.)
    let old_mines = if seed.deep() { Vec::new() } else { mineshaft(seed, x0.div_euclid(MINE_REGION), z0.div_euclid(MINE_REGION)) };
    for g in old_mines {
        let y = g.from[1] as usize;
        let side = [g.dir[1], g.dir[0]];
        for t in 0..=g.len {
            for w in -1..=1 {
                let (x, z) = (g.from[0] + g.dir[0] * t + side[0] * w, g.from[2] + g.dir[1] * t + side[1] * w);
                let (lx, lz) = (x - x0, z - z0);
                if !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                    continue;
                }
                let (lx, lz) = (lx as usize, lz as usize);
                // Trop pres de la surface, ou sous la mer : la galerie s'interrompt.
                if g.from[1] + 8 > hs[lz][lx] || hs[lz][lx] <= seed.sea() + 1 {
                    continue;
                }
                let r = hash(x, g.from[1], z, seed.wrapping_add(94));
                let post = t % 5 == 0;
                for dy in 0..3usize {
                    let cur = c.get(lx, y + dy, lz);
                    if cur == WATER || cur == LAVA {
                        continue;
                    }
                    let b = if post && dy == 2 {
                        PLANKS
                    } else if post && w != 0 {
                        LOG
                    } else if dy == 2 && w != 0 && r % 13 == 0 {
                        COBWEB
                    } else {
                        AIR
                    };
                    c.set(lx, y + dy, lz, b);
                }
                // Passerelle de planches au-dessus du vide.
                let floor = c.get(lx, y - 1, lz);
                if floor == AIR || floor == STALACTITE || floor == TALLGRASS {
                    c.set(lx, y - 1, lz, PLANKS);
                }
                if c.get(lx, y, lz) == AIR && !matches!(c.get(lx, y - 1, lz), WATER | LAVA) {
                    if w == 0 && t == g.len && r % 2 == 0 {
                        // Coffre au bout de la galerie.
                        c.set(lx, y, lz, CHEST);
                    } else if w == 0 && t > 0 && r % 10 < 6 {
                        // Rails par troncons, dans l'axe du couloir.
                        set_m(&mut c, lx, y, lz, RAIL, (g.dir[0] == 0) as u8);
                    } else if w == 1 && t % 10 == 7 && r % 3 == 0 {
                        c.set(lx, y, lz, TORCH);
                    }
                }
            }
        }
    }

    // Taniere : salle de pierre moussue, une stele maudite au centre, deux coffres ; en generation 4, celles de
    // Minecraft (voir `dungeons`).
    let den = hash(cx, 5, cz, seed.wrapping_add(91));
    let dy0 = 16 + (den >> 8) as i32 % 84;
    if seed.gen() >= 4 {
        // G89 : a l'etape UNDERGROUND_STRUCTURES, plus bas.
    } else if den % 14 == 0 && hs[7][7] > seed.sea() + 2 && (4..11).all(|i| hs[i][7] > dy0 + 11 && hs[7][i] > dy0 + 11) {
        for lz in 4..11usize {
            for lx in 4..11usize {
                for dy in 0..5usize {
                    let wall = lx == 4 || lx == 10 || lz == 4 || lz == 10 || dy == 0 || dy == 4;
                    let r = hash(lx as i32, dy as i32, lz as i32, den);
                    let b = if !wall {
                        AIR
                    } else if r % 3 == 0 {
                        MOSS
                    } else {
                        COBBLE
                    };
                    c.set(lx, dy0 as usize + dy, lz, b);
                }
            }
        }
        let floor = dy0 as usize + 1;
        c.set(7, floor, 7, SPAWNER);
        c.set(5, floor, 7, CHEST);
        c.set(9, floor, 7 - (den >> 4) as usize % 2 * 2 + 1, CHEST);
    }

    // Generation 2 (E4) : les lacs de lave et les rochers moussus, avant les minerais (les etapes de Minecraft).
    if seed.gen() >= 4 {
        if flat_world.is_none_or(|f| f.lakes) {
            lava_lakes_mc(&mut c, seed, cx, cz);
        }
        // G83 : les sources d'iō enracinees (rooted_sulfur_spring), a la meme etape que les lacs.
        crate::jigoku::springs(&mut c, seed, cx, cz);
        // G89 : les etapes de Minecraft (GenerationStep.Decoration) : LOCAL_MODIFICATIONS (geodes, rochers moussus,
        // icebergs, grandes concretions), UNDERGROUND_STRUCTURES (galeries de mine, puis les tanieres), SURFACE_STRUCTURES
        // (les ouvrages, puis la glace bleue et les pics de glace), STRONGHOLDS ; puis les minerais, le decor souterrain,
        // les sources, la vegetation et le gel.
        crate::geode::paint(&mut c, seed, cx, cz);
        forest_rocks(&mut c, seed, cx, cz, &hs, &lands);
        ice_features(&mut c, seed, cx, cz, &lands, &hs);
        if flat_world.is_none() {
            large_dripstones(&mut c, seed, cx, cz);
        }
        dungeons(&mut c, seed, cx, cz);
        crate::structures::build(&mut c, seed, cx, cz, &hs);
        crate::kairo::build(&mut c, seed, cx, cz);
    } else if seed.deep() {
        lava_lakes(&mut c, seed, cx, cz, &hs);
        forest_rocks(&mut c, seed, cx, cz, &hs, &lands);
    }

    // Les amas de roche, avant les minerais (qui s'y logent comme dans la pierre).
    rock_blobs(&mut c, seed, cx, cz);

    // Generation 2 (E4) : les minerais aux placements de Minecraft (voir `ores_deep`) ; la generation 1 garde les
    // siens, ci-dessous.
    if seed.deep() {
        ores_deep(&mut c, seed, cx, cz, &hs);
    }
    // Minerais : chacun a son etage. Le charbon partout, le fer au milieu, l'or et le reiseki en bas,
    // le diamant tout au fond, et plus rare encore s'il affleure dans une grotte.
    let mut rng = Rng::new(hash(cx, 0, cz, seed.wrapping_add(77)) as u64);
    // Etages de Minecraft, decales de 64 : notre niveau 0 est son niveau -64.
    if !seed.deep() {
    vein(&mut c, &mut rng, GRAVEL, 12, 8, 150, false, 14, 0.0);
    vein(&mut c, &mut rng, DIRT, 6, 90, 160, false, 14, 0.0);
    vein(&mut c, &mut rng, COAL_ORE, 60, 64, 256, false, 12, 0.0);
    vein(&mut c, &mut rng, IRON_ORE, 24, 40, 120, false, 6, 0.0);
    vein(&mut c, &mut rng, IRON_ORE, 14, 144, 300, false, 5, 0.0);
    vein(&mut c, &mut rng, GOLD_ORE, 8, 2, 96, false, 5, 0.0);
    vein(&mut c, &mut rng, VOLT_ORE, 14, 2, 80, true, 5, 0.0);
    vein(&mut c, &mut rng, DIAMOND_ORE, 2, 2, 80, true, 4, 0.5);
    // L'akagane (le cuivre), tire en dernier pour que les autres filons restent ou ils etaient : 16 filons de
    // 10, en trapeze de 48 a 176 (de -16 a 112 dans Minecraft).
    vein(&mut c, &mut rng, COPPER_ORE, 16, 48, 176, false, 10, 0.0);
    // Le gunjo (le lapis-lazuli), tire apres tous les autres : 2 filons de 7 en trapeze de 32 a 96 (de -32 a 32
    // dans Minecraft), et 4 filons de 7 partout de 0 a 128 (de -64 a 64), qui ne touchent jamais l'air.
    vein(&mut c, &mut rng, GUNJO_ORE, 2, 32, 96, false, 7, 0.0);
    veins(&mut c, &mut rng, GUNJO_ORE, 4, 0, 128, Lay::Flat, 7, 1.0);
    }
    // Les pierres a ishi-mushi des Alpes (ore_infested des montagnes) : 14 filons de 9, partout de 0 a 128 (de -64 a
    // 64 dans Minecraft) ; la pierre et l'ardoise seules y deviennent leurs pierres a ishi-mushi.
    if biomes[8][8] == Biome::Mountain {
        let mut rng = Rng::new(hash(cx, 74, cz, seed.wrapping_add(74)) as u64);
        infested_veins(&mut c, &mut rng);
    }

    // Generation 2 (E4) : les disques de sable et de gravier sous l'eau, puis les sources dans les parois.
    if seed.deep() {
        disks(&mut c, seed, cx, cz, &hs);
        // G89 : UNDERGROUND_DECORATION (les sombres profondeurs : sculk_vein puis sculk_patch_deep_dark), avant les
        // sources (FLUID_SPRINGS).
        if seed.gen() >= 4 && flat_world.is_none() {
            deep_dark(&mut c, seed, cx, cz);
        }
        springs(&mut c, seed, cx, cz, &hs);
    }

    // Disques d'argile nendo (le `disk_clay` de Minecraft) : un essai par chunk, en un point tire au hasard ; s'il
    // tombe sous l'eau, un disque de 2 ou 3 de rayon change le lit en argile, du fond a deux blocs au-dessus de lui.
    // Minecraft y change la terre ; le lit des eaux peu profondes d'Epicube est de sable (de terre dans les marais),
    // c'est donc lui qui devient argile. On rejoue les essais des huit chunks voisins, pour les disques qui debordent.
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 19, ncz, seed.wrapping_add(96)) as u64);
            let (px, pz) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
            let radius = rng.range(2, 4);
            let (ph, biome) = column(seed, px, pz);
            // L'origine est la case au-dessus du fond : il y faut de l'eau (pas la glace des pays de neige ; en
            // generation 4, la glace de la surface selon la temperature).
            let frozen = if seed.gen() >= 4 { ph + 1 == seed.sea() && temperature_at(seed, column_pays(seed, px, pz).1, px, seed.sea(), pz) < crate::pays::FREEZING } else { biome == Biome::Snow && ph + 1 == seed.sea() };
            if ph >= seed.sea() || frozen {
                continue;
            }
            for dz in -radius..=radius {
                for dx in -radius..=radius {
                    let (lx, lz) = (px + dx - x0, pz + dz - z0);
                    if dx * dx + dz * dz > radius * radius || !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                        continue;
                    }
                    let (lx, lz) = (lx as usize, lz as usize);
                    // G56 : en generation 4, comme Minecraft (cible : la terre et l'argile), la terre seule devient argile,
                    // du fond de l'origine a deux blocs au-dessus, que la colonne soit noyee ou non.
                    if seed.gen() >= 4 {
                        for y in ph..=(ph + 2).min(H as i32 - 2) {
                            if c.get(lx, y as usize, lz) == DIRT {
                                c.set(lx, y as usize, lz, NENDO);
                            }
                        }
                        continue;
                    }
                    // Seul un fond noye change, et rien au-dessus de lui ; le gravier des eaux profondes reste tel quel
                    // (et le sable qu'il couvre aussi).
                    if hs[lz][lx] >= seed.sea() || !matches!(c.get(lx, hs[lz][lx] as usize, lz), SAND | DIRT | NENDO) {
                        continue;
                    }
                    for y in ph..=(ph + 2).min(hs[lz][lx]) {
                        if matches!(c.get(lx, y as usize, lz), SAND | DIRT) {
                            c.set(lx, y as usize, lz, NENDO);
                        }
                    }
                }
            }
        }
    }

    // G89 : en generation 4, le decor des grottes ouvre l'etape VEGETAL_DECORATION.
    if flat_world.is_none() && seed.gen() >= 4 {
        cave_decor(&mut c, seed, cx, cz, &hs);
    }
    // Fleurs, par touffes, comme les `placed_feature` de Minecraft : chaque chunk tire ses touffes, chacune garde
    // celles du biome de son centre ; on rejoue aussi celles des huit chunks voisins, pour les fleurs qui debordent
    // sur celui-ci. Elles poussent dans l'air, sur l'herbe ou la terre, avant les herbes et les arbres.
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 11, ncz, seed.wrapping_add(2345)) as u64);
            let (bx, bz) = (ncx * 16, ncz * 16);
            for kind in crate::flowers::PATCHES {
                let (count, rarity) = crate::flowers::tries(kind, seed, bx, bz);
                for _ in 0..count {
                    let (roll, ox, oz, whole) = (rng.next(), rng.range(0, 16), rng.range(0, 16), rng.next());
                    if roll % rarity != 0 {
                        continue;
                    }
                    let (px, pz) = (bx + ox, bz + oz);
                    let (ph, biome) = column(seed, px, pz);
                    if !crate::flowers::patches_here(seed, px, pz, biome).contains(&kind) {
                        continue;
                    }
                    let (tries, wide, high) = crate::flowers::spread(kind);
                    for _ in 0..tries {
                        let (a, b, d, e, f, g) = (rng.next(), rng.next(), rng.next(), rng.next(), rng.next(), rng.next());
                        let (fx, fy, fz) = (px + crate::flowers::trapezoid(wide, a, b), ph + 1 + crate::flowers::trapezoid(high, d, e), pz + crate::flowers::trapezoid(wide, f, g));
                        let pick = (rng.next(), rng.next());
                        let (lx, lz) = (fx - x0, fz - z0);
                        if !(0..16).contains(&lx) || !(0..16).contains(&lz) || !(1..H as i32 - 1).contains(&fy) {
                            continue;
                        }
                        let (ux, uy, uz) = (lx as usize, fy as usize, lz as usize);
                        let (flower, meta) = crate::flowers::pick(kind, seed, fx, fz, whole, pick.0, pick.1);
                        // Une grande fleur veut aussi de l'air au-dessus (SimpleBlockFeature et DoublePlantBlock).
                        let tall = crate::flowers::tall(flower);
                        if c.get(ux, uy, uz) == AIR && items::support_ok(flower, c.get(ux, uy - 1, uz)) && (!tall || c.get(ux, uy + 1, uz) == AIR) {
                            set_m(&mut c, ux, uy, uz, flower, meta);
                            if tall {
                                set_m(&mut c, ux, uy + 1, uz, flower, crate::flowers::UPPER);
                            }
                        }
                    }
                }
            }
        }
    }

    // Herbes, fougeres et buissons, par touffes comme les fleurs (les `patch_*` de Minecraft : voir `kusa`).
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 13, ncz, seed.wrapping_add(6789)) as u64);
            let (bx, bz) = (ncx * 16, ncz * 16);
            for veg in crate::kusa::VEGS {
                let (count, rarity) = crate::kusa::tries(veg, seed, bx, bz);
                for _ in 0..count {
                    let (roll, ox, oz) = (rng.next(), rng.range(0, 16), rng.range(0, 16));
                    if roll % rarity != 0 {
                        continue;
                    }
                    let (px, pz) = (bx + ox, bz + oz);
                    let (ph, biome) = column(seed, px, pz);
                    if !crate::kusa::vegs_here(seed, px, pz, biome).contains(&veg) {
                        continue;
                    }
                    let (tries, wide, high) = crate::kusa::spread(veg);
                    for _ in 0..tries {
                        let (a, b, d, e, f, g, k) = (rng.next(), rng.next(), rng.next(), rng.next(), rng.next(), rng.next(), rng.next());
                        let (fx, fy, fz) = (px + crate::flowers::trapezoid(wide, a, b), ph + 1 + crate::flowers::trapezoid(high, d, e), pz + crate::flowers::trapezoid(wide, f, g));
                        let (lx, lz) = (fx - x0, fz - z0);
                        if !(0..16).contains(&lx) || !(0..16).contains(&lz) || !(1..H as i32 - 2).contains(&fy) {
                            continue;
                        }
                        let (ux, uy, uz) = (lx as usize, fy as usize, lz as usize);
                        let plant = crate::kusa::pick(veg, k);
                        let tall = crate::kusa::double(plant);
                        if c.get(ux, uy, uz) != AIR || !crate::kusa::holds(plant, c.get(ux, uy - 1, uz)) || (tall && c.get(ux, uy + 1, uz) != AIR) {
                            continue;
                        }
                        // Au bord de l'eau : l'eau touche le sol qui le porte.
                        if crate::kusa::near_water(veg)
                            && !crate::signal::DIRS4.iter().any(|d| {
                                let (nx, nz) = (lx + d[0], lz + d[2]);
                                (0..16).contains(&nx) && (0..16).contains(&nz) && c.get(nx as usize, uy - 1, nz as usize) == WATER
                            })
                        {
                            continue;
                        }
                        c.set(ux, uy, uz, plant);
                        if tall {
                            set_m(&mut c, ux, uy + 1, uz, plant, crate::flowers::UPPER);
                        }
                    }
                }
            }
        }
    }

    // Plantes, selon le biome.
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (x0 + lx as i32, z0 + lz as i32);
            let (h, biome) = (hs[lz][lx], biomes[lz][lx]);
            let r = hash(x, 3, z, seed.n);
            // Les fonds : le kelp (un essai sur `kelp`), l'amamo (un sur `grass`, grand `tall` fois sur dix) ; en
            // generation 2, selon la mer (voir `sea_plants`).
            let (kelp, grass, tall) = if seed.gen() >= 4 {
                // G52 : en generation 4, l'amamo et le kelp aux comptes de Minecraft (`sea_patches`).
                (0, 0, 0)
            } else if seed.deep() {
                sea_plants(lands[lz][lx])
            } else {
                (if matches!(biome, Biome::Snow | Biome::Swamp) { 0 } else { 5 }, 3, 3)
            };
            // Lotus poses sur l'eau calme des marais (G51 : en generation 4, par touffes, voir `patches`).
            if biome == Biome::Swamp && seed.gen() < 4 && h < seed.sea() && r % 6 == 0 && c.get(lx, seed.sea() as usize, lz) == WATER {
                c.set(lx, seed.sea() as usize + 1, lz, LOTUS);
            }
            // Les recifs de corail sango des mers chaudes (les recifs de l'ocean tiede de Minecraft) : par taches, des
            // massifs d'un a trois blocs de corail d'une couleur, coiffes d'un corail ou d'un eventail, des eventails
            // accroches a leurs flancs ; l'eau y garde ses sources.
            if let Some(color) = reef(seed, x, z, h, biome).filter(|_| seed.gen() < 4 && opaque(c.get(lx, h as usize, lz)) && c.get(lx, h as usize + 1, lz) == WATER) {
                let tall = 1 + ((r >> 5) % 3) as usize;
                let base = h as usize + 1;
                let top = (base + tall).min(seed.sea() as usize - 1);
                for y in base..top {
                    c.set(lx, y, lz, crate::sango::block(crate::sango::Form::Block, color, false));
                    for (k, d) in crate::signal::DIRS4.iter().enumerate() {
                        let (nx, nz) = (lx as i32 + d[0], lz as i32 + d[2]);
                        if hash(x + d[0], y as i32, z + d[2], seed.wrapping_add(91)) % 5 == 0 && (0..16).contains(&nx) && (0..16).contains(&nz) && c.get(nx as usize, y, nz as usize) == WATER && c.m[idx(nx as usize, y, nz as usize)] == 0 {
                            let fan = crate::sango::Coral { form: crate::sango::Form::Fan, color, dead: false, wall: Some(k as u8), wet: true };
                            let (b, m) = crate::sango::place(fan);
                            set_m(&mut c, nx as usize, y, nz as usize, b, m);
                        }
                    }
                }
                if top < seed.sea() as usize && (r >> 11) % 5 < 3 && c.get(lx, top, lz) == WATER {
                    let form = if (r >> 14) % 2 == 0 { crate::sango::Form::Plant } else { crate::sango::Form::Fan };
                    let (b, m) = crate::sango::place(crate::sango::Coral { form, color: ((r >> 16) % 5) as u8, dead: false, wall: None, wet: true });
                    set_m(&mut c, lx, top, lz, b, m);
                } else if top < seed.sea() as usize && (r >> 19) % 4 == 0 && c.get(lx, top, lz) == WATER {
                    // Des umi-hotaru sur le massif (sea_pickle) : une a quatre.
                    let (b, m) = crate::umihotaru::place(1 + ((r >> 21) % 4) as u8, true);
                    set_m(&mut c, lx, top, lz, b, m);
                }
            } else if seed.deep() && seed.gen() < 4 && matches!(lands[lz][lx], Pays::WarmOcean | Pays::LukewarmOcean | Pays::DeepLukewarmOcean) && h + 1 < seed.sea() && (r >> 23) % 40 == 0 && opaque(c.get(lx, h as usize, lz)) && c.get(lx, h as usize + 1, lz) == WATER {
                // Des umi-hotaru sur le fond des mers chaudes et tiedes (sea_pickle) : une a quatre.
                let (b, m) = crate::umihotaru::place(1 + ((r >> 25) % 4) as u8, true);
                set_m(&mut c, lx, h as usize + 1, lz, b, m);
            } else if kelp > 0 && h + 2 < seed.sea() && r % kelp == 2 % kelp && opaque(c.get(lx, h as usize, lz)) && c.get(lx, h as usize + 1, lz) == WATER {
                let tall = 1 + ((r >> 9) % 10) as usize;
                let base = h as usize + 1;
                let top = (base + tall - 1).min(seed.sea() as usize - 1);
                for y in base..=top {
                    let age = if y == top { 20 + ((r >> 4) % 4) as u8 } else { ((r >> (y % 8)) % 25) as u8 };
                    set_m(&mut c, lx, y, lz, WATER, KELP + age);
                }
            } else if grass > 0 && h + 1 < seed.sea() && (r >> 13) % grass == 0 && opaque(c.get(lx, h as usize, lz)) && c.get(lx, h as usize + 1, lz) == WATER {
                // L'amamo tapisse les fonds : grand `tall` fois sur dix, s'il a deux sources d'eau.
                let y = h as usize + 1;
                if (r >> 17) % 10 < tall && h + 2 < seed.sea() && c.get(lx, y + 1, lz) == WATER {
                    set_m(&mut c, lx, y, lz, WATER, AMAMO_LOW);
                    set_m(&mut c, lx, y + 1, lz, WATER, AMAMO_HIGH);
                } else {
                    set_m(&mut c, lx, y, lz, WATER, AMAMO_SHORT);
                }
            }
            // Satokibi sur les rives, au ras de l'eau : deux a quatre de haut, plus souvent deux.
            if h == seed.sea() && r % 7 == 0 && matches!(c.get(lx, seed.sea() as usize, lz), GRASS | SAND | DIRT) && c.get(lx, seed.sea() as usize + 1, lz) == AIR {
                let wet = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dx, dz)| {
                    let (nx, nz) = (lx as i32 + dx, lz as i32 + dz);
                    (0..16).contains(&nx) && (0..16).contains(&nz) && c.get(nx as usize, seed.sea() as usize, nz as usize) == WATER
                });
                if wet {
                    let tall = 2 + ((r >> 10) % 3).min((r >> 13) % 3) as usize;
                    for k in 1..=tall {
                        c.set(lx, seed.sea() as usize + k, lz, SATOKIBI);
                    }
                }
            }
            if h <= seed.sea() || h as usize + 10 >= H {
                continue;
            }
            let hu = h as usize;
            // Une colonne de bambou (BambooFeature) : des tiges epaisses, les deux du sommet a grandes feuilles (le
            // sommet arrete), la troisieme a petites feuilles.
            let bamboo = |c: &mut Chunk, n: usize| {
                let mut top = 0;
                for dy in 1..=n {
                    if c.get(lx, hu + dy, lz) != AIR {
                        break;
                    }
                    c.set(lx, hu + dy, lz, BAMBOO);
                    c.m[crate::chunk::idx(lx, hu + dy, lz)] = crate::blocks::BAMBOO_THICK;
                    top = dy;
                }
                if top >= 3 {
                    for (k, leaves, stop) in [(0, crate::blocks::BAMBOO_LARGE, true), (1, crate::blocks::BAMBOO_LARGE, false), (2, crate::blocks::BAMBOO_SMALL, false)] {
                        c.m[crate::chunk::idx(lx, hu + top - k, lz)] = crate::blocks::bamboo_meta(true, leaves, stop);
                    }
                }
            };
            match c.get(lx, hu, lz) {
                GRASS if c.get(lx, hu + 1, lz) == AIR => match biome {
                    // En generation 2, le bambou serre de la bambouseraie, clairseme dans la foret de Yanbaru, absent de
                    // sa lisiere (bamboo_vegetation, bamboo_light).
                    Biome::Bamboo => {
                        let every = if !seed.deep() {
                            5
                        } else {
                            match natural_pays(seed, x, z) {
                                // G67 : en generation 4, le bambou de Minecraft (`bamboo_jungle`).
                                Pays::BambooJungle if seed.gen() >= 4 => 0,
                                Pays::BambooJungle => 5,
                                // G14 : une touffe un chunk sur quatre dans la jungle (bamboo_light).
                                Pays::Jungle if seed.mc() => 1024,
                                Pays::Jungle => 40,
                                _ => 0,
                            }
                        };
                        if every > 0 && r % every == 0 {
                            bamboo(&mut c, 5 + (r / every) as usize % 12);
                        }
                    }
                    Biome::Swamp => {}
                    _ => {
                        if r % 233 == 0 && biome != Biome::Cedar {
                            // Theier sauvage.
                            c.set(lx, hu + 1, lz, TEA);
                        } else if r % 149 == 0 && matches!(biome, Biome::Forest | Biome::Plains) && !seed.deep() {
                            bamboo(&mut c, 5 + (r / 149) as usize % 12);
                        }
                    }
                },
                SAND | AKASUNA if biome == Biome::Desert && seed.gen() < 4 && r % 160 == 0 => {
                    let tall = (2 + (r >> 9) % 2) as usize;
                    for k in 1..=tall {
                        c.set(lx, hu + k, lz, CACTUS);
                    }
                    // Un saboten sur quatre porte sa fleur.
                    if (r >> 11) % 4 == 0 {
                        c.set(lx, hu + tall + 1, lz, CACTUS_FLOWER);
                    }
                }
                _ => {}
            }
        }
    }

    // G51 : les touffes de saboten et de lotus de la generation 4.
    if seed.gen() >= 4 {
        patches(&mut c, seed, cx, cz);
        bamboo_jungle(&mut c, seed, cx, cz, &hs);
        // G53 : les recifs, les herbiers puis les umi-hotaru, dans l'ordre de Minecraft.
        crate::sangosho::paint(&mut c, seed, cx, cz);
        sea_patches(&mut c, seed, cx, cz, &hs, &lands);
        crate::sangosho::pickles(&mut c, seed, cx, cz);
    }

    // Arbres : on parcourt aussi les colonnes voisines, aussi loin que le plus large des arbres peut s'etendre.
    let grounds = Grounds::new(seed, x0, z0);
    // Generation 2 : pas d'arbre sur les structures ni sur le terrain qui les epouse.
    let built = if seed.deep() { crate::structures::near_area(seed, x0 - FAR, z0 - FAR, x0 + 15 + FAR, z0 + 15 + FAR) } else { Vec::new() };
    for z in z0 - FAR..z0 + 16 + FAR {
        for x in x0 - FAR..x0 + 16 + FAR {
            let Some((h, kind, wood, r)) = sprout(seed, x, z) else { continue };
            if !built.is_empty() && crate::structures::claimed(&built, x, z) {
                continue;
            }
            // Les arbres tombes se posent a part (`fallen_trees`).
            if fallen_of(seed, x, z, kind).is_some() {
                continue;
            }
            // Trop loin pour deborder sur ce chunk ? (Un tronc de quatre buches s'etend d'une case de plus.)
            let (west, east) = (tr::reach(kind), tr::reach(kind) + tr::wide(kind) as i32);
            if x + east < x0 || x - west > x0 + 15 || z + east < z0 || z - west > z0 + 15 || shaded(seed, x, z, wood, r) {
                continue;
            }
            let Some((tree, mut rng)) = grow(seed, x, z, h, kind, &grounds) else { continue };
            let spot = |p: [i32; 3]| {
                let (lx, y, lz) = (x + p[0] - x0, h + 1 + p[1], z + p[2] - z0);
                ((0..16).contains(&lx) && (0..16).contains(&lz) && (1..H as i32).contains(&y)).then_some((lx as usize, y as usize, lz as usize))
            };
            // Sous le tronc, le sol devient de la terre (de la terre nebari sous l'arbre-satsuki).
            for s in &tree.soil {
                if let Some((ux, uy, uz)) = spot(*s) {
                    if tree.turns_soil(c.get(ux, uy, uz)) {
                        set_m(&mut c, ux, uy, uz, tree.soil_block(), 0);
                    }
                }
            }
            // Le feuillage ne prend que la place de l'air, des herbes et des fleurs ; une buche prend aussi celle
            // d'un feuillage, de l'eau et de ce qui pousse dessus.
            let soft = |b: B| matches!(b, AIR | TALLGRASS | BAMBOO | TSUTA | HIGENE | WARABI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HOTARUBUKURO) || crate::flowers::small(b) || crate::flowers::petals(b);
            for p in &tree.leaves {
                if let Some((ux, uy, uz)) = spot(*p) {
                    if soft(c.get(ux, uy, uz)) {
                        set_m(&mut c, ux, uy, uz, tree.leaf_at([x + p[0], h + 1 + p[1], z + p[2]]), crate::woods::LEAF_WILD);
                    }
                }
            }
            for (p, axis) in &tree.logs {
                if let Some((ux, uy, uz)) = spot(*p) {
                    let cur = c.get(ux, uy, uz);
                    if soft(cur) || foliage(cur) || crate::kusa::double(cur) || matches!(cur, WATER | LOTUS) {
                        set_m(&mut c, ux, uy, uz, tree.log(), *axis);
                    }
                }
            }
            // Les racines de l'arbre-satsuki des grottes moussues : la terre nebari dans la roche et la terre, les
            // racines higene dans l'air sous le plafond.
            if kind == tr::SATSUKI {
                for (q, b) in satsuki_roots(seed, x, z, h) {
                    let Some((ux, uy, uz)) = spot([q[0], q[1] - h - 1, q[2]]) else { continue };
                    let cur = c.get(ux, uy, uz);
                    let fits = if b == NE_TSUCHI {
                        matches!(cur, STONE | SLATE | DIRT | GRASS | MOSS | SAND | GRAVEL | NENDO | SNOW_BLOCK)
                    } else {
                        cur == AIR && uy + 1 < H && crate::tsuta::full_face(c.get(ux, uy + 1, uz), c.m[idx(ux, uy + 1, uz)], [0, -1, 0])
                    };
                    if fits {
                        set_m(&mut c, ux, uy, uz, b, 0);
                    }
                }
            }
            // Les blocs d'un champignon geant, les racines du hirugi (boueuses dans la boue) et leurs tapis de mousse
            // (a l'air libre).
            for (p, b, m) in &tree.extra {
                if let Some((ux, uy, uz)) = spot(*p) {
                    let cur = c.get(ux, uy, uz);
                    let fits = match *b {
                        DORO_NE => matches!(cur, DORO | DORO_NE),
                        MOSS_CARPET => cur == AIR,
                        _ => soft(cur) || foliage(cur) || cur == WATER,
                    };
                    if fits {
                        set_m(&mut c, ux, uy, uz, *b, *m);
                    }
                }
            }
            // Le nid de mitsubachi, contre le tronc, tourne vers le sud.
            if nested(seed, x, z, kind, wood) {
                let own: std::collections::HashSet<[i32; 3]> = tree.logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()).collect();
                if let Some((ux, uy, uz)) = tr::nest(&tree, &mut rng, &|q| q[1] >= 0 && !own.contains(&q)).and_then(spot) {
                    if c.get(ux, uy, uz) == AIR {
                        set_m(&mut c, ux, uy, uz, BEE_NEST, 2);
                    }
                }
            }
            // Ses lianes tsuta, la ou il n'y a que de l'air (ni le sol, ni l'eau).
            let air = |q: [i32; 3]| {
                let y = h + 1 + q[1];
                y > seed.sea() && y > grounds.at(x + q[0], z + q[2])
            };
            // Les saru-no-koshikake des kaede de l'erabliere, a leur propre hasard (sans deranger celui de l'arbre).
            if kaede_wood(wood) {
                let logs: Vec<[i32; 3]> = tree.logs.iter().map(|l| l.0).collect();
                let mut srng = Rng::new(hash(x, 41, z, seed.n) as u64);
                // G82 : en generation 4, la regle de ShelfMushroomDecorator (0,4 par peuplier).
                let found = if std::ptr::eq(wood, &KAEDE_WOOD4) { crate::saru::shelves_mc(kind, &logs, &mut srng, &air) } else { crate::saru::shelves(kind, &logs, &mut srng, &air) };
                for (q, m) in found {
                    if let Some((ux, uy, uz)) = spot(q) {
                        if c.get(ux, uy, uz) == AIR {
                            set_m(&mut c, ux, uy, uz, SARU, m);
                        }
                    }
                }
            }
            // Ses cabosses de kakao, avant ses lianes (l'ordre des decorateurs du kusu).
            for (q, m) in tr::pods(&tree, &mut rng, false, &air) {
                if let Some((ux, uy, uz)) = spot(q) {
                    if c.get(ux, uy, uz) == AIR {
                        set_m(&mut c, ux, uy, uz, KAKAO, m);
                    }
                }
            }
            let vines = tr::vines(&tree, &mut rng, false, &air);
            for &(q, face) in &vines {
                if let Some((ux, uy, uz)) = spot(q) {
                    if c.get(ux, uy, uz) == AIR {
                        set_m(&mut c, ux, uy, uz, TSUTA, face);
                    }
                }
            }
            // L'humus fuyodo au pied des sugi geants, sur la terre du relief.
            if matches!(kind, tr::GIANT_SUGI | tr::GIANT_SLIM_SUGI) {
                let ground = |q: [i32; 3]| h + 1 + q[1] == grounds.at(x + q[0], z + q[2]);
                let open = |q: [i32; 3]| {
                    let y = h + 1 + q[1];
                    y > seed.sea() && y > grounds.at(x + q[0], z + q[2])
                };
                for q in tr::podzol(&tree, &mut rng, &ground, &open) {
                    if let Some((ux, uy, uz)) = spot(q) {
                        if crate::blocks::is_dirt(c.get(ux, uy, uz)) {
                            set_m(&mut c, ux, uy, uz, FUYODO, 0);
                        }
                    }
                }
            }
            // Ses pousses pendues, apres ses lianes, la ou ni le relief ni l'arbre n'occupent la place.
            if matches!(kind, tr::HIRUGI | tr::TALL_HIRUGI) {
                let own: std::collections::HashSet<[i32; 3]> =
                    tree.logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()).chain(tree.extra.iter().map(|e| e.0)).chain(vines.iter().map(|v| v.0)).collect();
                for (q, age) in crate::hirugi::hanging(&tree.leaves, &mut rng, &|q| air(q) && !own.contains(&q)) {
                    if let Some((ux, uy, uz)) = spot(q) {
                        if c.get(ux, uy, uz) == AIR && uy + 1 < H && c.get(ux, uy + 1, uz) == crate::hirugi::leaves() {
                            set_m(&mut c, ux, uy, uz, HIRUGI_TSURI, age);
                        }
                    }
                }
            }
            // La litiere ochiba au pied des arbres des forets melees, des bois sombres de keyaki et des
            // erablieres (PlaceOnGroundDecorator : 96 essais dans la boite des buches du bas elargie de 4 cases et de
            // 2 en hauteur ; sur le sol a l'air libre, une a trois feuilles tournees au hasard).
            if [&MIXED_FOREST, &KEYAKI_WOOD, &KAEDE_WOOD, &KAEDE_WOOD4].iter().any(|w| std::ptr::eq(*w, wood)) {
                let low = tree.logs.iter().map(|l| l.0[1]).min().unwrap_or(0);
                let base: Vec<[i32; 3]> = tree.logs.iter().map(|l| l.0).filter(|p| p[1] == low).collect();
                let (x0b, x1b) = (base.iter().map(|p| p[0]).min().unwrap_or(0) - 4, base.iter().map(|p| p[0]).max().unwrap_or(0) + 4);
                let (z0b, z1b) = (base.iter().map(|p| p[2]).min().unwrap_or(0) - 4, base.iter().map(|p| p[2]).max().unwrap_or(0) + 4);
                for _ in 0..96 {
                    let q = [rng.range(x0b, x1b + 1), low + rng.range(-2, 3), rng.range(z0b, z1b + 1)];
                    let (n, facing) = (rng.range(0, 3) as u8, rng.range(0, 4) as u8);
                    let (Some((ux, uy, uz)), true) = (spot(q), h + 1 + q[1] == grounds.at(x + q[0], z + q[2])) else { continue };
                    if uy + 1 < H && opaque(c.get(ux, uy, uz)) && matches!(c.get(ux, uy + 1, uz), AIR | TSUTA) {
                        set_m(&mut c, ux, uy + 1, uz, OCHIBA, n | facing << 2);
                    }
                }
                // G82 : le peuplier de la generation 4 en a une seconde jonchee, plus serree (le second
                // PlaceOnGroundDecorator des *_poplar_leaf_litter : 150 essais a 2 cases du pied, une a quatre feuilles).
                if std::ptr::eq(wood, &KAEDE_WOOD4) {
                    for _ in 0..150 {
                        let q = [rng.range(x0b + 2, x1b - 1), low + rng.range(-2, 3), rng.range(z0b + 2, z1b - 1)];
                        let (n, facing) = (rng.range(0, 4) as u8, rng.range(0, 4) as u8);
                        let (Some((ux, uy, uz)), true) = (spot(q), h + 1 + q[1] == grounds.at(x + q[0], z + q[2])) else { continue };
                        if uy + 1 < H && opaque(c.get(ux, uy, uz)) && matches!(c.get(ux, uy + 1, uz), AIR | TSUTA) {
                            set_m(&mut c, ux, uy + 1, uz, OCHIBA, n | facing << 2);
                        }
                    }
                }
            }
            // La haigoke des yanagi du jardin pale (PaleMossDecorator : 0,15 sous les feuillages, 0,4 sous les buches,
            // 0,8 au sol) : une tache au pied du tronc, des pendantes sous ce qui surplombe l'air. Le terrain vu par
            // la tache et les pendantes est celui du relief et de l'arbre, le meme d'un chunk a l'autre.
            if kind == tr::YANAGI && std::ptr::eq(wood, &YANAGI_GARDEN) {
                // Un yanagi sur dix porte un coeur de kodama, endormi (CreakingHeartDecorator).
                if rng.f() < 0.1 {
                    let logs: Vec<[i32; 3]> = tree.logs.iter().map(|l| l.0).collect();
                    if let Some((ux, uy, uz)) = crate::kodama::spot(&logs, &mut rng).and_then(spot) {
                        if crate::kodama::yanagi_log(c.get(ux, uy, uz)) {
                            set_m(&mut c, ux, uy, uz, KODAMA, crate::kodama::with_state(crate::kodama::NATURAL, crate::kodama::DORMANT));
                        }
                    }
                }
                let own: std::collections::HashSet<[i32; 3]> = tree.logs.iter().map(|l| l.0).chain(tree.leaves.iter().copied()).collect();
                let relief = |q: [i32; 3]| {
                    let (y, g) = (h + 1 + q[1], grounds.at(x + q[0], z + q[2]));
                    if own.contains(&q) {
                        (STONE, 0)
                    } else if y <= g {
                        (if y == g { GRASS } else { DIRT }, 0)
                    } else if y <= seed.sea() {
                        (WATER, 0)
                    } else {
                        (AIR, 0)
                    }
                };
                let low = tree.logs.iter().map(|l| l.0[1]).min().unwrap_or(0);
                let origin = tree.logs.iter().map(|l| l.0).find(|p| p[1] == low).unwrap_or([0, 0, 0]);
                if rng.f() < 0.8 {
                    let out = crate::haigoke::patch(&relief, [origin[0], origin[1] + 1, origin[2]], &mut rng, (2, 4), HAIGOKE, 0.3, &crate::haigoke::vegetation);
                    for (q, b, _) in out {
                        let Some((ux, uy, uz)) = spot(q) else { continue };
                        let cur = c.get(ux, uy, uz);
                        if b == HAIGOKE {
                            // Le relief ne connait pas les autres arbres : pas sous un tronc ni sous ce qui couvre.
                            if crate::haigoke::replaceable(cur) && uy + 1 < H && !opaque(c.get(ux, uy + 1, uz)) && !crate::woods::is_log(c.get(ux, uy + 1, uz)) {
                                set_m(&mut c, ux, uy, uz, HAIGOKE, 0);
                            }
                            continue;
                        }
                        if cur != AIR || uy < 1 || c.get(ux, uy - 1, uz) != HAIGOKE || uy + 2 >= H {
                            continue;
                        }
                        match b {
                            HAIGOKE_SHIKI => {
                                // Ses pans contre les murs du chunk, et une fois sur deux par pan, un tapis du haut
                                // (MossyCarpetBlock.placeAt).
                                let at = |c: &Chunk, p: [i32; 3]| spot(p).map_or((AIR, 0), |(a, b, d)| (c.get(a, b, d), c.m[idx(a, b, d)]));
                                let m = crate::haigoke::updated(&|p| at(&c, p), q, b, 0, true);
                                set_m(&mut c, ux, uy, uz, b, m);
                                let mut side = Rng::new(hash(x + q[0], h + 1 + q[1], z + q[2], seed ^ 0x4a16) as u64);
                                if let Some(top) = crate::haigoke::topper(&|p| at(&c, p), q, m, &mut || side.f() < 0.5) {
                                    set_m(&mut c, ux, uy + 1, uz, HAIGOKE_SHIKI_UE, top);
                                    let n = crate::haigoke::updated(&|p| at(&c, p), q, b, m, false);
                                    set_m(&mut c, ux, uy, uz, b, n);
                                }
                            }
                            KAYA if c.get(ux, uy + 1, uz) == AIR => {
                                set_m(&mut c, ux, uy, uz, KAYA, 0);
                                set_m(&mut c, ux, uy + 1, uz, KAYA, crate::flowers::UPPER);
                            }
                            KAYA => {}
                            _ => set_m(&mut c, ux, uy, uz, b, 0),
                        }
                    }
                }
                let free = |q: [i32; 3]| relief(q).0 == AIR;
                let hangs: Vec<([i32; 3], f32)> = tree.logs.iter().map(|l| (l.0, 0.4)).chain(tree.leaves.iter().map(|l| (*l, 0.15))).collect();
                for (p, chance) in hangs {
                    if rng.f() >= chance {
                        continue;
                    }
                    let below = [p[0], p[1] - 1, p[2]];
                    if !free(below) {
                        continue;
                    }
                    for (q, m) in crate::haigoke::hanger(below, &mut rng, &free) {
                        match spot(q) {
                            Some((ux, uy, uz)) if c.get(ux, uy, uz) == AIR => set_m(&mut c, ux, uy, uz, HAIGOKE_TARE, m),
                            _ => break,
                        }
                    }
                }
            }
        }
    }
    fallen_trees(&mut c, seed, x0, z0, &grounds);
    jungle_vines(&mut c, seed, cx, cz, &biomes);
    surface_mushrooms(&mut c, seed, cx, cz);
    fruit_patches(&mut c, seed, cx, cz);
    if seed.deep() && seed.gen() < 4 {
        ice_features(&mut c, seed, cx, cz, &lands, &hs);
    }
    // Villages, sanctuaires, tombes, temples, ruines : par-dessus le paysage (en generation 4, a leurs etapes, plus
    // haut).
    if seed.gen() < 4 {
        crate::structures::build(&mut c, seed, cx, cz, &hs);
    }
    freeze_top(&mut c, seed, &biomes, &lands, &hs, (x0, z0));
    c
}

/// Les veines de calcite des pics de pierre : des bandes inclinees qui ondulent.
fn calcite_vein(seed: Seed, x: i32, y: i32, z: i32) -> bool {
    let w = noise2(x as f64 / 28.0, z as f64 / 28.0, seed.wrapping_add(77)) * 6.0;
    ((y as f32 + w + x as f32 * 0.15) as i32).rem_euclid(9) < 2
}

/// Les glaces des pays froids (generation 2) : les colonnes de glace tassee de la foret de juhyo (IceSpikeFeature :
/// trois par chunk, une grande colonne sur soixante) et les icebergs des mers d'Okhotsk (IcebergFeature : un chunk sur
/// seize, une glace bleue au coeur une fois sur douze), poses au milieu de leur chunk.
fn ice_features(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, lands: &[[Pays; 16]; 16], hs: &[[i32; 16]; 16]) {
    let mut rng = Rng::new(hash(cx, 19, cz, seed.wrapping_add(4711)) as u64);
    let disc = |c: &mut Chunk, lx: i32, y: i32, lz: i32, r: f32, b: B, only_air: bool| {
        let ri = r.ceil() as i32;
        for dz in -ri..=ri {
            for dx in -ri..=ri {
                let (x, z) = (lx + dx, lz + dz);
                if !(0..16).contains(&x) || !(0..16).contains(&z) || !(1..H as i32 - 1).contains(&y) || (dx * dx + dz * dz) as f32 > r * r + 0.3 {
                    continue;
                }
                let cur = c.get(x as usize, y as usize, z as usize);
                if !only_air || matches!(cur, AIR | SNOW_LAYER | TALLGRASS | WATER | ICE) {
                    c.set(x as usize, y as usize, z as usize, b);
                }
            }
        }
    };
    // G55 : en generation 4, les pics et les plaques de Minecraft (voir `hyochu`).
    if seed.gen() >= 4 {
        crate::hyochu::paint(c, seed, cx, cz);
    }
    for _ in 0..3 {
        let (lx, lz) = (rng.range(3, 13), rng.range(3, 13));
        if seed.gen() >= 4 || lands[lz as usize][lx as usize] != Pays::IceSpikes {
            continue;
        }
        let h = hs[lz as usize][lx as usize];
        if h <= seed.sea() {
            continue;
        }
        let big = rng.range(0, 60) == 0;
        let (height, base) = if big { (rng.range(18, 46), 2.6) } else { (rng.range(5, 11), 1.6 + rng.range(0, 2) as f32 * 0.5) };
        for dy in -2..height {
            let k = 1.0 - dy.max(0) as f32 / height as f32;
            disc(c, lx, h + 1 + dy, lz, (base * k).max(0.4), crate::kori::ASSHUKU, dy >= 0);
        }
    }
    let (lx, lz) = (8, 8);
    // G63 : en generation 4, les icebergs et la glace bleue de Minecraft (voir `ryuhyo`).
    if seed.gen() >= 4 {
        crate::ryuhyo::paint(c, seed, cx, cz);
    } else if matches!(lands[lz][lx], Pays::FrozenOcean | Pays::DeepFrozenOcean) && hs[lz][lx] < seed.sea() - 3 && rng.range(0, 16) == 0 {
        let blue = rng.range(0, 12) == 0;
        let (top, r0) = (rng.range(6, 16), 3.0 + rng.range(0, 3) as f32);
        let sea = seed.sea();
        for y in sea - 6..=sea + top {
            let k = if y <= sea { 1.0 - (sea - y) as f32 / 8.0 } else { 1.0 - (y - sea) as f32 / (top + 1) as f32 };
            let r = (r0 * k).max(0.5);
            disc(c, lx as i32, y, lz as i32, r, crate::kori::ASSHUKU, false);
            if blue && r > 1.5 {
                disc(c, lx as i32, y, lz as i32, r - 1.5, crate::kori::AOGORI, false);
            }
        }
    }
}

/// La neige du dessus (FreezeTopLayerFeature) : dans les plaines enneigees et sur les sommets, une couche de neige
/// sur ce qui depasse le sol enneige, la ou elle tient et ou l'air est libre (les feuillages, les troncs, la roche) ;
/// pas sur les herbes, qui prennent la place.
pub(crate) fn freeze_top(c: &mut Chunk, seed: Seed, biomes: &[[Biome; 16]; 16], lands: &[[Pays; 16]; 16], hs: &[[i32; 16]; 16], (x0, z0): (i32, i32)) {
    for lz in 0..16 {
        for lx in 0..16 {
            let Some(y) = (1..H - 1).rev().find(|y| c.get(lx, *y, lz) != AIR) else { continue };
            // En generation 2, la ou l'air gele a cette hauteur ; en generation 1, le pays de neige et le haut des Alpes.
            let cold = if seed.deep() {
                temperature_at(seed, lands[lz][lx], x0 + lx as i32, y as i32 + 1, z0 + lz as i32) < crate::pays::FREEZING
            } else {
                match biomes[lz][lx] {
                    Biome::Snow => true,
                    Biome::Mountain => hs[lz][lx] > 200,
                    _ => false,
                }
            };
            if !cold {
                continue;
            }
            let top = c.get(lx, y, lz);
            if top != SNOW && top != SNOW_LAYER && crate::items::support_ok(SNOW_LAYER, top) && (opaque(top) || foliage(top)) {
                set_m(c, lx, y + 1, lz, SNOW_LAYER, 0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E2c : chaque pays pose son sol et ses plantes : le canyon de Shigaraki ses strates et son sable rouge (et
    /// ses cheminees de fee quand il est erode), l'ile des shiitake son kinshi et ses champignons geants, la plaine
    /// de himawari ses tournesols.
    #[test]
    fn the_pays_lay_their_ground() {
        let seed = Seed::current(12345);
        let find = |want: Pays| (0..700).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 16, -r * 16), (a * 16, r * 16), (-r * 16, a * 16), (r * 16, a * 16)])).find(|&(x, z)| (-1..=1).all(|i| (-1..=1).all(|j| pays_at(seed, x + 16 * i, z + 16 * j) == want))).unwrap_or_else(|| panic!("pas de {want:?}"));
        let count = |want: Pays, test: &dyn Fn(B) -> bool| {
            let (x, z) = find(want);
            let c = generate(SURFACE, seed, x >> 4, z >> 4);
            c.b.iter().filter(|b| test(**b)).count()
        };
        let raku = |b: B| crate::dyes::terracotta_color(b).is_some() || b == SUYAKI;
        assert!(count(Pays::Badlands, &raku) > 500);
        assert!(count(Pays::Badlands, &|b| b == AKASUNA) + count(Pays::WoodedBadlands, &|b| b == AKASUNA || b == ARETSUCHI) > 0);
        // Les cheminees : de la terre cuite au-dessus du sol de la colonne.
        let (x, z) = find(Pays::ErodedBadlands);
        let spires = (-64..64).flat_map(|i| (-64..64).map(move |j| (x + i, z + j))).filter(|&(x, z)| hoodoo(seed, x, z, column(seed, x, z).0) > 4).count();
        assert!(spires > 0);
        // Au sec sur l'ile.
        let (mx, mz) = (0..1500).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 8, -r * 8), (a * 8, r * 8), (-r * 8, a * 8), (r * 8, a * 8)])).find(|&(x, z)| pays_at(seed, x, z) == Pays::MushroomFields && column(seed, x, z).0 > seed.sea() + 1).expect("une ile");
        let c = generate(SURFACE, seed, mx >> 4, mz >> 4);
        assert!(c.b.iter().filter(|b| **b == KINSHI).count() > 10);
        // Une touffe de himawari un chunk sur trois : on regarde les neuf chunks de la plaine.
        let (x, z) = find(Pays::SunflowerPlains);
        let himawari: usize = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).map(|(i, j)| generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j).b.iter().filter(|b| **b == crate::flowers::HIMAWARI).count()).sum();
        assert!(himawari > 0);
        assert!((0..40).map(|y| band(seed, 0, 150 + y, 0)).any(|b| b != SUYAKI));
    }

    /// G14 : la generation 3 suit les regles de surface de Minecraft : les champs de neige gardent leur herbe sous une
    /// couche de neige, les pentes raides des pics dentelés sont de roche nue ; ses bois propres ; et la graine de 64
    /// bits nourrit les bruits (deux graines de meme reduction donnent deux climats).
    #[test]
    fn the_third_generation_lays_minecraft_surfaces() {
        let seed = Seed::current(12345);
        assert!(seed.mc());
        let find = |want: Pays| (0..700).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 16, -r * 16), (a * 16, r * 16), (-r * 16, a * 16), (r * 16, a * 16)])).find(|&(x, z)| (-1..=1).all(|i| (-1..=1).all(|j| pays_at(seed, x + 16 * i, z + 16 * j) == want))).unwrap_or_else(|| panic!("pas de {want:?}"));
        let (x, z) = find(Pays::SnowyPlains);
        let c = generate(SURFACE, seed, x >> 4, z >> 4);
        let count = |c: &Chunk, b: B| c.b.iter().filter(|q| **q == b).count();
        assert!(count(&c, SNOW) == 0 && count(&c, SNOW_LAYER) > 100 && count(&c, GRASS) > 100, "neige {} couches {}", count(&c, SNOW), count(&c, SNOW_LAYER));
        let (x, z) = find(Pays::JaggedPeaks);
        let bare: usize = (-1..=1)
            .flat_map(|i| (-1..=1).map(move |j| (i, j)))
            .map(|(i, j)| {
                let c = generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j);
                (0..16).flat_map(|lz| (0..16).map(move |lx| (lx, lz))).filter(|&(lx, lz)| (0..H).rev().map(|y| c.get(lx, y, lz)).find(|b| *b != AIR && *b != SNOW_LAYER) == Some(STONE)).count()
            })
            .sum();
        assert!(bare > 0, "des pentes de roche nue");
        let (x, z) = find(Pays::FlowerForest);
        assert!(wood(seed, x, z, Biome::Forest).is_some_and(|w| std::ptr::eq(w, &FLOWER_FOREST)));
        assert!(Seed::new(12345, 2).deep() && wood(Seed::new(12345, 2), x, z, Biome::Forest).is_none_or(|w| !std::ptr::eq(w, &FLOWER_FOREST)));
        let big = Seed::new64(1 << 40, GEN);
        assert_ne!(crate::chikei::climate(big, 100, 100).c, crate::chikei::climate(Seed::new(big.n, GEN), 100, 100).c);
        assert_eq!(Seed::new64(77, GEN), Seed::current(77));
    }

    /// G15 : les grottes du routeur de Minecraft dans la densite de la generation 3 (salles, spaghetti, nouilles,
    /// piliers, entrees) : environ un dixieme du sous-sol est vide ; les nappes profondes ont leurs poches de lave.
    #[test]
    fn the_router_digs_minecraft_caves() {
        let seed = Seed::current(12345);
        let (mut voids, mut cells) = (0, 0);
        for i in 0..30 {
            for j in 0..30 {
                let (x, z) = (i * 37, j * 41);
                let h = crate::chikei::top_at(seed, x, z);
                let d = crate::chikei::column_density(seed, x, z);
                for y in 10..h - 5 {
                    cells += 1;
                    voids += (d[y as usize] <= 0.0) as usize;
                }
            }
        }
        let share = voids as f32 / cells as f32;
        assert!((0.03..0.2).contains(&share), "vides {share}");
        // Les poches : sous la cote 54, une nappe sur plusieurs est de lave la ou l'ancienne regle mettait de l'eau.
        let (mut pockets, mut wet) = (0, 0);
        for i in 0..60 {
            for j in 0..60 {
                let (x, z, y) = (i * 70, j * 70, 30);
                if crate::chikei::aquifer(seed.n, x, y, z, 250) == 1 {
                    wet += 1;
                    pockets += (crate::chikei::aquifer_of(seed, x, y, z, 250) == 2) as usize;
                }
            }
        }
        assert!(pockets > 0 && pockets < wet, "poches {pockets} sur {wet}");
        assert_eq!(crate::chikei::aquifer_of(Seed::new(12345, 2), 0, 30, 0, 250), crate::chikei::aquifer(12345, 0, 30, 0, 250));
    }

    /// E2d : les pics de glace tassee dans la plaine des pics, la glace tassee sur les pics geles, la calcite dans les
    /// pics pierreux, des icebergs dans les mers gelees.
    #[test]
    fn the_cold_pays_have_their_ice() {
        use crate::kori::{AOGORI, ASSHUKU};
        let hokai = crate::ishi::block(crate::ishi::HOKAI);
        let seed = Seed::current(12345);
        let find = |want: Pays| (0..700).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 16, -r * 16), (a * 16, r * 16), (-r * 16, a * 16), (r * 16, a * 16)])).find(|&(x, z)| (-1..=1).all(|i| (-1..=1).all(|j| pays_at(seed, x + 16 * i, z + 16 * j) == want))).unwrap_or_else(|| panic!("pas de {want:?}"));
        let around = |want: Pays, n: i32, test: &dyn Fn(B) -> bool| {
            let (x, z) = find(want);
            (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))).map(|(i, j)| generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j).b.iter().filter(|b| test(**b)).count()).sum::<usize>()
        };
        assert!(around(Pays::IceSpikes, 2, &|b| b == ASSHUKU) > 30);
        assert!(around(Pays::FrozenPeaks, 1, &|b| b == ASSHUKU) > 10);
        // G68 : la calcite de la generation 4 suit le bruit lent `calcite` : un chunk de pics pierreux que sa bande
        // traverse.
        let band = (0..2000).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 8, -r * 8), (a * 8, r * 8), (-r * 8, a * 8), (r * 8, a * 8)])).find(|&(x, z)| seed.noises().calcite.value(x as f64, 0.0, z as f64).abs() <= 0.004 && pays_at(seed, x, z) == Pays::StonyPeaks && column_pays(seed, x, z).0 > seed.sea() + 20).expect("une bande de calcite");
        assert!(generate(SURFACE, seed, band.0 >> 4, band.1 >> 4).b.iter().filter(|b| **b == hokai).count() > 0);
        // G84 : en generation 4, pas de terres volcaniques a la place des pics de pierre ; en generation 3, la moitie.
        let old = Seed::new(seed.n, 3);
        let (mut peaks, mut volcano, mut old_volcano) = (0, 0, 0);
        for i in -150..150 {
            for j in -150..150 {
                let (x, z) = (i * 64, j * 64);
                match pays_at(seed, x, z) {
                    Pays::StonyPeaks => peaks += 1,
                    Pays::Volcano => volcano += 1,
                    _ => {}
                }
                if pays_at(old, x, z) == Pays::Volcano {
                    old_volcano += 1;
                }
            }
        }
        assert!(peaks > 50 && volcano == 0 && old_volcano > 20, "{peaks} {volcano} {old_volcano}");
        // Les icebergs : un troncon sur seize des mers gelees, au-dessus de l'eau.
        let mut bergs = 0;
        'scan: for i in -60..60 {
            for j in -60..60 {
                let (x, z) = (i * 16 * 7 + 8, j * 16 * 7 + 8);
                if !matches!(pays_at(seed, x, z), Pays::FrozenOcean | Pays::DeepFrozenOcean) {
                    continue;
                }
                for k in 0..4 {
                    let c = generate(SURFACE, seed, (x >> 4) + k, z >> 4);
                    if (0..16).any(|y| c.get(8, (seed.sea() + 2 + y) as usize, 8) == ASSHUKU || c.get(8, (seed.sea() + 2 + y) as usize, 8) == AOGORI) {
                        bergs += 1;
                        if bergs >= 2 {
                            break 'scan;
                        }
                    }
                }
            }
        }
        assert!(bergs >= 2, "{bergs} icebergs");
    }

    /// E2f : chaque mer a ses fonds (pas de kelp dans les mers chaudes ni sous la banquise, de l'amamo partout ailleurs
    /// sauf sous la banquise) ; les hautes terres battues des vents d'Aso sont de terre aretsuchi.
    #[test]
    fn each_sea_has_its_floor() {
        // Les densites de la generation 3 (la generation 4 suit les comptes de Minecraft, voir
        // `seagrass_and_kelp_follow_minecraft_counts`).
        let seed = Seed::new(12345, 3);
        let find = |want: Pays| (0..400).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 16, -r * 16), (a * 16, r * 16), (-r * 16, a * 16), (r * 16, a * 16)])).find(|&(x, z)| (-1..=1).all(|i| (-1..=1).all(|j| pays_at(seed, x + 16 * i, z + 16 * j) == want))).unwrap_or_else(|| panic!("pas de {want:?}"));
        let count = |want: Pays, test: &dyn Fn(B, u8) -> bool| {
            let (x, z) = find(want);
            (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).map(|(i, j)| {
                let c = generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j);
                (0..c.b.len()).filter(|&k| test(c.b[k], c.m[k])).count()
            }).sum::<usize>()
        };
        let kelp = |b: B, m: u8| crate::blocks::is_kelp(b, m);
        let amamo = |b: B, m: u8| b == WATER && matches!(m, AMAMO_SHORT | AMAMO_LOW | AMAMO_HIGH);
        assert!(count(Pays::Ocean, &kelp) > 0 && count(Pays::ColdOcean, &kelp) > 0);
        assert_eq!(count(Pays::WarmOcean, &kelp) + count(Pays::FrozenOcean, &kelp), 0);
        assert!(count(Pays::WarmOcean, &amamo) > count(Pays::ColdOcean, &amamo) / 2 && count(Pays::FrozenOcean, &amamo) == 0);
        assert_eq!(sea_plants(Pays::Plains), (0, 0, 0));
        assert!(count(Pays::WindsweptSavanna, &|b, _| b == ARETSUCHI) > 50);
    }

    /// E4 : en generation 2, les minerais aux placements de Minecraft (chacun dans sa tranche), les veines geantes
    /// et leurs blocs bruts, les sources des parois ; le maizōkin des montagnes, l'or des canyons, les rochers
    /// moussus des vieilles forets de sugi, les lacs de lave.
    #[test]
    fn ores_and_decoration_follow_minecraft() {
        let seed = Seed::current(12345);
        let mut n = std::collections::HashMap::new();
        let mut springs = 0;
        let mut lakes = 0;
        for k in 0..60 {
            let c = generate(SURFACE, seed, k * 7 - 200, (k % 5) * 9 - 20);
            lakes += (0..16 * 16 * H).any(|i| c.b[i] == LAVA && i / 256 > 70 && c.m[i] == 0) as usize;
            for i in 0..16 * 16 * H {
                let (b, y) = (c.b[i], (i / 256) as i32);
                *n.entry(b).or_insert(0) += 1;
                springs += (c.m[i] == SPRING && matches!(b, WATER | LAVA)) as usize;
                match b {
                    DIAMOND_ORE => assert!(y <= 86, "diamant a {y}"),
                    COAL_ORE => assert!(y >= 56, "charbon a {y}"),
                    GUNJO_ORE => assert!(y <= 134, "gunjō a {y}"),
                    COPPER_ORE => assert!((40..=184).contains(&y), "akagane a {y}"),
                    _ => {}
                }
            }
        }
        let get = |b: B| n.get(&b).copied().unwrap_or(0);
        assert!(get(DIAMOND_ORE) > 60 * 8 && get(COAL_ORE) > 60 * 20 && get(IRON_ORE) > 60 * 20 && get(GOLD_ORE) > 60 * 5, "{n:?}");
        assert!(get(RAW_COPPER_BLOCK) + get(RAW_IRON_BLOCK) > 0, "des veines geantes");
        assert!(springs > 10, "sources {springs}, lacs {lakes}");
        // Un lac de lave dans la roche : la lave en bas, l'air en haut, le tout dans sa boite.
        let mut c = Chunk::new();
        for i in 0..16 * 16 * H {
            c.b[i] = if i / 256 < 200 { STONE } else { AIR };
        }
        lake(&mut c, &mut Rng::new(5), 100, LAVA);
        let at = |b: B, ys: std::ops::Range<usize>| (0..16 * 16 * H).filter(|&i| c.b[i] == b && ys.contains(&(i / 256))).count();
        assert!(at(LAVA, 96..100) > 20 && at(AIR, 100..104) > 10 && at(LAVA, 0..96) + at(LAVA, 100..H) + at(AIR, 0..100) + at(AIR, 104..200) == 0);
        // Les pays : on cherche un chunk de chacun.
        let find = |want: &[Pays]| (0..400).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).find(|&(cx, cz)| want.contains(&pays_at(seed, cx * 16 + 8, cz * 16 + 8))).unwrap();
        let count = |at: (i32, i32), what: &dyn Fn(B, usize) -> bool| (-1..=1).flat_map(|i| (-1..=1).map(move |j| (i, j))).map(|(i, j)| {
            let c = generate(SURFACE, seed, at.0 + i, at.1 + j);
            (0..16 * 16 * H).filter(|&q| what(c.b[q], q / 256)).count()
        }).sum::<usize>();
        let maizokin = crate::maizokin::MAIZOKIN;
        assert!(count(find(&[Pays::JaggedPeaks, Pays::StonyPeaks, Pays::FrozenPeaks]), &|b, _| b == maizokin) > 0, "du maizōkin dans les pics");
        assert_eq!(count(find(&[Pays::Plains]), &|b, _| b == maizokin), 0, "pas de maizōkin dans la plaine");
        assert!(count(find(&[Pays::Badlands, Pays::WoodedBadlands]), &|b, y| b == GOLD_ORE && y > 110) > 0, "l'or des canyons");
        let mossy = crate::ishi::block(crate::ishi::MURAILLE_MOUSSUE);
        assert!(count(find(&[Pays::OldGrowthPineTaiga, Pays::OldGrowthSpruceTaiga]), &|b, _| b == mossy) > 0, "des rochers moussus");
    }

    /// E3 : les grottes de la generation 2 : autant de vides qu'avant, des piliers ; les paysages souterrains selon
    /// le climat et la profondeur, avec Kurayami (la sasayaki-goke, le sakebi-goke qui appelle Kuraoni) et les grottes
    /// d'iō (iō-ishi, shinsha, iō-toge) ; les grandes concretions ; la generation 1 garde ses grottes.
    #[test]
    fn caves_have_pillars_and_their_own_lands() {
        let seed = Seed::current(12345);
        let mut n = [0usize; 5];
        let mut deep = 0;
        for i in 0..100 {
            for j in 0..100 {
                let cl = crate::chikei::climate(seed, i * 80 - 4000, j * 80 - 4000);
                n[cave_kind(&cl, 0.5) as usize] += 1;
                deep += (cave_kind(&cl, if seed.mc() { 1.2 } else { 1.05 }) == Cavern::Kurayami) as usize;
                assert_eq!(cave_kind(&cl, 0.1), Cavern::Plain, "pas de paysage souterrain pres du sol");
            }
        }
        assert!(n[Cavern::Mossy as usize] > 1000 && n[Cavern::Dripstone as usize] > 400 && n[Cavern::Io as usize] > 50 && deep > 800, "{n:?} {deep}");
        let (mut a, mut b, mut p, mut t) = (0, 0, 0, 0);
        for i in 0..30 {
            for j in 0..30 {
                let (x, z) = (i * 37, j * 41);
                let h = crate::chikei::top_at(seed, x, z);
                for y in 10..h - 5 {
                    t += 1;
                    a += cave(seed, x, y, z) as usize;
                    b += cave_deep(seed, x, y, z, h) as usize;
                    p += pillar(seed, x, y, z) as usize;
                }
            }
        }
        let (a, b, p) = (a as f32 / t as f32, b as f32 / t as f32, p as f32 / t as f32);
        assert!((b - a).abs() < 0.03 && p > 0.01, "vides {a} et {b}, piliers {p}");
        // Un chunk de chaque paysage : on cherche une colonne, on genere son chunk.
        // En generation 3, Kurayami ne se trouve que la ou la surface preliminaire est assez haute pour l'atteindre :
        // on lit alors la profondeur a douze blocs du fond.
        let kind_at = |x: i32, z: i32, depth: f32| {
            let cl = crate::chikei::climate(seed, x, z);
            let depth = if seed.mc() && depth > 1.0 { (crate::chikei::preliminary(&crate::chikei::shape_of(seed, &cl)) - 12) as f32 / 128.0 } else { depth };
            cave_kind(&cl, depth)
        };
        let find = |want: Cavern, depth: f32| {
            (0..40000).map(|k: i32| ((k % 199) * 48 - 4800, (k / 199) * 48 - 4800)).find(|&(x, z)| kind_at(x, z, depth) == want && (-8..=8).step_by(8).all(|d| kind_at(x + d, z - d, depth) == want)).unwrap_or_else(|| panic!("pas de {want:?}"))
        };
        let count = |x: i32, z: i32, what: &dyn Fn(B, u8) -> bool| {
            let mut k = 0;
            for (i, j) in [(0, 0), (1, 0), (0, 1), (-1, 0), (0, -1)] {
                let c = generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j);
                k += (0..16 * 16 * H).filter(|&q| what(c.b[q], c.m[q])).count();
            }
            k
        };
        let (x, z) = find(Cavern::Kurayami, 1.3);
        use crate::sasayaki::GOKE;
        assert!(count(x, z, &|b, _| b == GOKE) > 50, "de la sasayaki-goke");
        // G72 : les sakebi-goke qui appellent Kuraoni naissent des charges, voir `deep_dark_follows_minecraft`.
        let (x, z) = find(Cavern::Io, 0.4);
        let (io, shinsha) = (crate::ishi::block(crate::ishi::IO), crate::ishi::block(crate::ishi::SHINSHA));
        let (ni, ns) = (count(x, z, &|b, _| b == io), count(x, z, &|b, _| b == shinsha));
        assert!(ni > 30 && ns > 30, "iō-ishi {ni}, shinsha {ns}");
        assert!(count(x, z, &|b, _| b == crate::kanketsu::TOGE) > 0, "des iō-toge");
        let (x, z) = find(Cavern::Dripstone, 0.4);
        assert!(count(x, z, &|b, _| b == crate::shonyu::SHONYU) > 100, "de la roche de shōnyū");
        // La generation 1 n'a que ses trois paysages, par colonne.
        let old = Seed::v1(7);
        assert!((0..200).all(|k| cavern_at(old, k * 31, 20, k * 17, 150) == cavern(old, k * 31, k * 17)));
    }

    /// E2e : les pentes de Hakuba et le bosquet de Hakkoda ont leurs trainees de neige poudreuse, sur deux blocs au
    /// plus, jamais sous une couche de neige.
    #[test]
    fn the_slopes_hide_powder_snow() {
        use crate::kori::KONAYUKI;
        let seed = Seed::current(12345);
        for want in [Pays::SnowySlopes, Pays::Grove] {
            let (x, z) = (0..400).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 16, -r * 16), (a * 16, r * 16), (-r * 16, a * 16), (r * 16, a * 16)])).find(|&(x, z)| (-1..=1).all(|i| (-1..=1).all(|j| pays_at(seed, x + 16 * i, z + 16 * j) == want))).unwrap_or_else(|| panic!("pas de {want:?}"));
            let mut found = 0;
            for (i, j) in (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))) {
                let c = generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j);
                for lz in 0..16 {
                    for lx in 0..16 {
                        // Chaque masse a son dessus (les bouches des grottes en font plusieurs) : on compte la plus
                        // longue suite.
                        let longest = (0..H).fold((0, 0), |(best, cur), y| if c.get(lx, y, lz) == KONAYUKI { (best.max(cur + 1), cur + 1) } else { (best, 0) }).0;
                        assert!(longest <= 2, "{longest} blocs de neige poudreuse");
                        let run = (0..H).skip_while(|y| c.get(lx, *y, lz) != KONAYUKI).take_while(|y| c.get(lx, *y, lz) == KONAYUKI).count();
                        if let Some(y) = (0..H - 1).find(|y| c.get(lx, *y, lz) == KONAYUKI) {
                            assert_ne!(c.get(lx, y + run, lz), SNOW_LAYER);
                        }
                        found += run;
                    }
                }
            }
            assert!(found > 20, "{want:?} : {found}");
        }
    }

    /// E2a : les pays de la generation 2 suivent le climat : la plupart se rencontrent, les mers sont sous l'eau,
    /// les plages au ras, les pics en haut ; la generation 1 garde ses biomes.
    #[test]
    fn the_pays_follow_the_climate() {
        let seed = Seed::current(12345);
        let mut seen: std::collections::HashMap<Pays, (u32, i64)> = std::collections::HashMap::new();
        for i in -120..120 {
            for j in -120..120 {
                let (x, z) = (i * 56 + 13, j * 56 + 29);
                let p = pays_at(seed, x, z);
                let e = seen.entry(p).or_default();
                e.0 += 1;
                if e.0 <= 40 {
                    e.1 += crate::chikei::top_at(seed, x, z) as i64;
                }
            }
        }
        let mut list: Vec<_> = seen.iter().map(|(p, (n, h))| (*p, *n, *h / (*n).min(40) as i64)).collect();
        list.sort();
        eprintln!("{list:?}");
        let mean = |p: Pays| list.iter().find(|l| l.0 == p).map(|l| l.2 as i32);
        assert!(list.len() >= 38, "{} pays", list.len());
        assert!(mean(Pays::Ocean).unwrap() < seed.sea() - 5 && mean(Pays::DeepOcean).unwrap() < mean(Pays::Ocean).unwrap());
        // (Les bouches des grottes de la generation 3 abaissent quelques plages.)
        assert!((seed.sea() - 6..seed.sea() + 8).contains(&mean(Pays::Beach).unwrap()));
        assert!(mean(Pays::JaggedPeaks).unwrap() > seed.sea() + 60);
        assert_eq!(pays_at(Seed::v1(7), 0, 0), Pays::of_family(column(Seed::v1(7), 0, 0).1));
    }

    /// E1 : la generation 2 pose la mer a 127, la roche-mere au fond, son sol au sommet de la densite, avec des
    /// surplombs ; la generation 1 garde sa mer.
    #[test]
    fn the_second_generation_rises_from_density() {
        let seed = Seed::current(12345);
        assert_eq!((seed.sea(), Seed::v1(7).sea()), (127, 120));
        let t = std::time::Instant::now();
        let (mut sea, mut ground, mut cols, mut overhang) = (0, 0, 0, 0);
        // Un massif et une mer, cherches dans les environs.
        let spots: Vec<(i32, i32, i32)> = (-40..40).flat_map(|i| (-40..40).map(move |j| (i * 64, j * 64))).map(|(x, z)| (x, z, column(seed, x, z).0)).collect();
        let high = spots.iter().max_by_key(|s| s.2).unwrap();
        let low = spots.iter().min_by_key(|s| s.2).unwrap();
        assert!(high.2 > 200 && low.2 < 110, "massif {high:?}, fosse {low:?}");
        for (cx, cz) in (-2..2).flat_map(|i| (-2..2).map(move |j| (i, j))).flat_map(|(i, j)| [(high.0 / 16 + i, high.1 / 16 + j), (low.0 / 16 + i, low.1 / 16 + j)]) {
            {
                let c = generate(SURFACE, seed, cx, cz);
                for lz in 0..16 {
                    for lx in 0..16 {
                        let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
                        let (h, _) = column(seed, x, z);
                        cols += 1;
                        assert_eq!(c.get(lx, 0, lz), BEDROCK);
                        ground += (c.get(lx, h as usize, lz) != AIR) as i32;
                        if h < 127 {
                            sea += (c.get(lx, 127, lz) == WATER || c.get(lx, 127, lz) == ICE) as i32;
                            assert!(!matches!(c.get(lx, 128, lz), WATER | ICE), "eau au-dessus de la mer en {x}, {z}");
                        }
                        let d = crate::chikei::column_density(seed, x, z);
                        overhang += (h - 20..h).any(|y| d[y as usize] <= 0.0 && d[y as usize + 1] > 0.0) as i32;
                    }
                }
            }
        }
        println!("generation 2 : {:.1} ms par chunk, {sea} colonnes de mer, {overhang} surplombs sur {cols}", t.elapsed().as_secs_f64() * 1000.0 / 32.0);
        assert!(ground * 10 >= cols * 9, "sol {ground} sur {cols}");
        // En generation 3, comme dans Minecraft, les surplombs viennent surtout des grottes qui percent le relief.
        assert!(sea > cols / 4 && (overhang > 0 || seed.mc()), "mer {sea}, surplombs {overhang}");
    }
    use std::collections::HashSet;

    const SEED: Seed = Seed::v1(20251);

    fn count(c: &Chunk, b: B) -> usize {
        c.b.iter().filter(|x| **x == b).count()
    }

    #[test]
    fn deterministic_with_a_sealed_floor() {
        let (a, b) = (surface(SEED, 3, -5), surface(SEED, 3, -5));
        assert_eq!(a.b, b.b);
        assert_eq!(a.m, b.m);
        for z in 0..16 {
            for x in 0..16 {
                assert_eq!(a.get(x, 0, z), BEDROCK, "pas de trou dans la roche-mere");
            }
        }
        assert_ne!(surface(Seed::v1(SEED.n + 1), 3, -5).b, a.b);
    }

    #[test]
    fn terrain_stays_smooth_at_the_world_border() {
        // A 30 millions de blocs, un flottant simple avance par pas de 2 blocs : le bruit lu en simple
        // precision donnerait la meme valeur a deux colonnes voisines. Lu en double, chaque colonne a la sienne.
        let far = crate::WORLD_BORDER as i32 - 1000;
        let fine: Vec<f32> = (0..64).map(|i| fbm2((far + i) as f64 * 0.016, 0.5, SEED.n, 4)).collect();
        assert!(fine.windows(2).all(|w| w[0] != w[1]), "le relief ne se fige pas en marches");
        let coarse: Vec<f32> = (0..64).map(|i| fbm2(((far + i) as f32 * 0.016) as f64, 0.5, SEED.n, 4)).collect();
        assert!(coarse.windows(2).filter(|w| w[0] == w[1]).count() > 10, "c'est bien ce que la simple precision aurait donne");
        // Le terrain y est aussi doux qu'ailleurs, et les chunks s'y engendrent normalement.
        for i in 0..200 {
            let (a, b) = (column(SEED, far + i, -far).0, column(SEED, far + i + 1, -far).0);
            // (Un bord de marais ou de riviere peut faire une marche de quelques blocs, la comme ailleurs.)
            assert!((a - b).abs() <= 12, "falaise de {} blocs en x = {}", (a - b).abs(), far + i);
        }
        let c = surface(SEED, far >> 4, -far >> 4);
        assert_eq!(c.get(0, 0, 0), BEDROCK);
        assert!(c.b.iter().any(|b| *b == STONE) && c.b.iter().any(|b| *b == AIR));
        assert_eq!(c.b, surface(SEED, far >> 4, -far >> 4).b);
        // Les structures se placent aussi loin que pres.
        let found = (0..400).filter(|k| crate::structures::site(SEED, far / crate::structures::REGION - k, 7).is_some()).count();
        assert!(found > 10, "structures pres de la bordure : {found}");
    }

    #[test]
    fn many_biomes_and_rivers() {
        let mut seen = HashSet::new();
        let mut rivers = 0;
        for z in (-3000..3000).step_by(40) {
            for x in (-3000..3000).step_by(40) {
                let (h, biome) = column(SEED, x, z);
                seen.insert(biome);
                assert!((1..H as i32 - 8).contains(&h));
                rivers += (noise2(x as f64 * 0.0035, z as f64 * 0.0035, SEED + 6).abs() < 0.02 && h < SEA) as u32;
            }
        }
        assert!(seen.len() >= 9, "biomes rencontres : {seen:?}");
        assert!(rivers > 20, "les rivieres creusent leur lit : {rivers}");
    }

    #[test]
    fn rocks_lie_in_blobs_and_sagan_under_the_sand() {
        use crate::ishi::{block, ANZAN, HOKAI, MIKAGE, OYA, SAGAN, SENRYOKU};
        // Un amas de 64 : un boudin d'une quinzaine de blocs de long et de quelques centaines de blocs, qui ne
        // deborde jamais d'un chunk voisin.
        let (mut total, mut seeds) = (0, 0);
        for s in 0..200 {
            let b = rock_blob(&mut Rng::new(s), 64);
            assert!(b.iter().all(|p| p[0].abs() <= 13 && p[2].abs() <= 13 && p[1].abs() <= 7), "{b:?}");
            total += b.len();
            seeds += 1;
        }
        let mean = total / seeds;
        assert!((300..1000).contains(&mean), "{mean}");
        // Les amas : granite, diorite, andesite dans la pierre, l'oya-ishi dans l'ardoise.
        let mut n = [0; 4];
        let mut ore_in_rock = 0;
        for cz in 0..4 {
            for cx in 0..4 {
                let c = surface(SEED, cx, cz);
                for y in 0..H {
                    for z in 0..16 {
                        for x in 0..16 {
                            let b = c.get(x, y, z);
                            if let Some(k) = [MIKAGE, SENRYOKU, ANZAN, OYA].iter().position(|f| block(*f) == b) {
                                n[k] += 1;
                                if k == 3 {
                                    assert!(y < 70, "oya-ishi a y = {y}");
                                } else {
                                    assert!((57..200).contains(&y), "roche a y = {y}");
                                }
                            }
                        }
                    }
                }
                ore_in_rock += count(&c, COAL_ORE);
            }
        }
        assert!(n.iter().all(|k| *k > 16 * 40), "{n:?}");
        assert!(ore_in_rock > 0);
        // Sous le sable du desert, du sagan ; la geode a sa couche de hokai-seki.
        let (dx, dz) = (-200..200).flat_map(|x| (-200..200).map(move |z| (x * 16, z * 16))).find(|(x, z)| column(SEED, *x, *z).1 == Biome::Desert && (0..16).all(|k| column(SEED, x + k, z + k).1 == Biome::Desert)).expect("un desert");
        let c = surface(SEED, dx.div_euclid(16), dz.div_euclid(16));
        assert!(count(&c, block(SAGAN)) > 100, "sagan {}", count(&c, block(SAGAN)));
        for z in 0..16 {
            for x in 0..16 {
                for y in 1..H - 1 {
                    if c.get(x, y, z) == block(SAGAN) {
                        let up = c.get(x, y + 1, z);
                        assert!(matches!(up, SAND | AIR | WATER | CACTUS) || up == block(SAGAN), "au-dessus du sagan : {up}");
                    }
                }
            }
        }
        let (gx, gz) = (-20..20).flat_map(|rx| (-20..20).map(move |rz| (rx, rz))).find(|(rx, rz)| geode(SEED, *rx, *rz).is_some_and(|(g, r)| column(SEED, g[0], g[2]).0 > g[1] + r + 14)).unwrap();
        let (g, _) = geode(SEED, gx, gz).unwrap();
        assert!(count(&surface(SEED, g[0].div_euclid(16), g[2].div_euclid(16)), block(HOKAI)) > 10);
    }

    /// G52 : en generation 4, l'amamo d'une mer ordinaire, environ 48 essais par chunk (moins ceux qui tombent mal), et
    /// du kelp la ou le bruit le veut.
    #[test]
    fn seagrass_and_kelp_follow_minecraft_counts() {
        let seed = Seed::new(20251, 4);
        let oceans: Vec<(i32, i32)> = (-80..80)
            .flat_map(|cx| (-80..80).map(move |cz| (cx, cz)))
            .filter(|&(cx, cz)| (0..4).all(|k| pays_at(seed, cx * 16 + 4 + (k & 1) * 8, cz * 16 + 4 + (k >> 1) * 8) == Pays::Ocean))
            .take(12)
            .collect();
        assert!(oceans.len() >= 6, "{}", oceans.len());
        let (mut grass, mut kelp) = (0, 0);
        for &(cx, cz) in &oceans {
            let c = surface(seed, cx, cz);
            for i in 0..c.b.len() {
                if c.b[i] == WATER && matches!(c.m[i], AMAMO_SHORT | AMAMO_LOW) {
                    grass += 1;
                }
                if c.b[i] == WATER && (KELP + 20..=KELP + 23).contains(&c.m[i]) {
                    kelp += 1;
                }
            }
        }
        let per = grass as f64 / oceans.len() as f64;
        assert!((12.0..48.0).contains(&per), "amamo par chunk : {per}");
        assert!(kelp > 0, "du kelp");
    }

    /// G62 : en generation 4, les grottes moussues ont leurs plaques de mousse au plafond et au sol, leurs tapis
    /// d'argile et leurs kusudama, comme Minecraft.
    #[test]
    fn lush_caves_have_minecraft_patches() {
        let seed = Seed::new(20251, 4);
        let (mut roof, mut floor, mut clay, mut blossoms, mut seen) = (0usize, 0usize, 0usize, 0usize, 0);
        'search: for cz in (-60..60).step_by(3) {
            for cx in (-60..60).step_by(3) {
                let h = column_pays(seed, cx * 16 + 8, cz * 16 + 8).0;
                if !(30..h - 20).step_by(6).any(|y| cavern_at(seed, cx * 16 + 8, y, cz * 16 + 8, h) == Cavern::Mossy) {
                    continue;
                }
                let c = generate(SURFACE, seed, cx, cz);
                for y in 1..H - 1 {
                    for z in 0..16 {
                        for x in 0..16 {
                            match c.get(x, y, z) {
                                MOSS if c.get(x, y - 1, z) == AIR || c.get(x, y - 1, z) == HOZUKI || c.get(x, y - 1, z) == HOZUKI_PLANT => roof += 1,
                                MOSS if c.get(x, y + 1, z) != MOSS => floor += 1,
                                NENDO => clay += 1,
                                b if b == crate::flowers::KUSUDAMA => {
                                    blossoms += 1;
                                    assert!(crate::tsuta::full_face(c.get(x, y + 1, z), c.m[idx(x, y + 1, z)], [0, -1, 0]), "un kusudama pend sous un plafond");
                                }
                                _ => {}
                            }
                        }
                    }
                }
                seen += 1;
                if seen >= 40 {
                    break 'search;
                }
            }
        }
        assert!(seen > 0, "des grottes moussues");
        assert!(roof > 100 && floor > 100 && clay > 100 && blossoms > 0, "plafond {roof}, sol {floor}, argile {clay}, kusudama {blossoms}");
    }

    /// G64 : en generation 4, les lacs de lave debordent de leur chunk et les sources jaillissent aussi au bord du
    /// chunk, comme dans Minecraft.
    #[test]
    fn lava_lakes_and_springs_cross_chunks() {
        let seed = Seed::new(20251, 4);
        let (mut edge_lava, mut edge_springs, mut springs) = (0usize, 0usize, 0usize);
        for cz in 0..12 {
            for cx in 0..12 {
                let c = generate(SURFACE, seed, cx, cz);
                for y in 2..H - 2 {
                    for z in 0..16 {
                        for x in 0..16 {
                            let b = c.get(x, y, z);
                            if b != WATER && b != LAVA {
                                continue;
                            }
                            let edge = x == 0 || x == 15 || z == 0 || z == 15;
                            if c.m[idx(x, y, z)] == SPRING {
                                springs += 1;
                                edge_springs += edge as usize;
                            } else if b == LAVA && edge && y > 90 {
                                edge_lava += 1;
                            }
                        }
                    }
                }
            }
        }
        assert!(springs > 10 && edge_springs > 0 && edge_lava > 0, "sources {springs}, au bord {edge_springs}, lave au bord {edge_lava}");
    }

    /// G65 : le profil des grandes concretions de Minecraft, et des paires qui s'ancrent dans la roche des grottes a
    /// concretions, parfois au-dela de leur chunk.
    #[test]
    fn large_dripstones_follow_minecraft() {
        // Le profil : haut au centre, nul au bord ; plus emoussee, plus courte au centre.
        let (center, mid, rim) = (drip_height(0.0, 10.0, 1.0, 0.5), drip_height(5.0, 10.0, 1.0, 0.5), drip_height(10.0, 10.0, 1.0, 0.5));
        assert!(center > mid && mid > rim && rim < 0.5, "{center} {mid} {rim}");
        assert!(drip_height(0.0, 10.0, 1.0, 2.0) < center);
        let seed = Seed::new(20251, 4);
        let mut found = 0;
        'search: for cz in (-200..200).step_by(5) {
            for cx in (-200..200).step_by(5) {
                if crate::chikei::climate(seed, cx * 16 + 8, cz * 16 + 8).c < 0.8 {
                    continue;
                }
                let c = generate(SURFACE, seed, cx, cz);
                found += c.b.iter().filter(|&&b| b == crate::shonyu::SHONYU).count();
                if found > 200 {
                    break 'search;
                }
            }
        }
        assert!(found > 200, "{found}");
    }

    /// G72 : les sombres profondeurs de Minecraft : des plaques de sasayaki-goke nees de charges, avec leurs veines,
    /// leurs mimi-goke, des sakebi-goke qui appellent Kuraoni et des haha-goke ; les plaques passent d'un chunk a
    /// l'autre sans couture.
    #[test]
    fn deep_dark_follows_minecraft() {
        use crate::sasayaki::{GOKE, HAHA, MIMI, SAKEBI, SUMMON};
        let seed = Seed::new(20251, 4);
        let kind_at = |x: i32, z: i32| {
            let cl = crate::chikei::climate(seed, x, z);
            cave_kind(&cl, (crate::chikei::preliminary(&crate::chikei::shape_of(seed, &cl)) - 12) as f32 / 128.0)
        };
        let (x, z) = (0..40000).map(|k: i32| ((k % 199) * 48 - 4800, (k / 199) * 48 - 4800)).find(|&(x, z)| kind_at(x, z) == Cavern::Kurayami && kind_at(x + 16, z + 16) == Cavern::Kurayami).expect("Kurayami");
        // Ce que posent les chunks sources alentour (chacun simule seul), puis ce qui en reste dans les chunks.
        let mut tot: std::collections::BTreeMap<B, usize> = Default::default();
        for i in -7..=7 {
            for j in -7..=7 {
                for (_, b, m) in deep_dark_cells(seed, (x >> 4) + i, (z >> 4) + j).iter() {
                    let k = if *b == SAKEBI && m & SUMMON != 0 { B::MAX } else { *b };
                    *tot.entry(k).or_insert(0) += 1;
                }
            }
        }
        let n = |b: B| tot.get(&b).copied().unwrap_or(0);
        assert!(n(GOKE) > 1000 && n(crate::goke::SUJI) > 500 && n(MIMI) > 0 && n(HAHA) > 0 && n(B::MAX) > 0, "{tot:?}");
        let moss: usize = (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))).map(|(i, j)| generate(SURFACE, seed, (x >> 4) + i, (z >> 4) + j).b.iter().filter(|b| **b == GOKE).count()).sum();
        assert!(moss > 0, "la mousse arrive dans les chunks");
        // Le meme chunk regenere a l'identique (rien ne depend de l'ordre ou l'on visite les voisins).
        assert_eq!(generate(SURFACE, seed, x >> 4, z >> 4).b, generate(SURFACE, seed, x >> 4, z >> 4).b);
    }

    /// G67 : la bambouseraie de Minecraft : serree d'arbres (des kusu geants surtout) et de bambou par taches, avec
    /// son podzol.
    #[test]
    fn bamboo_jungle_follows_minecraft() {
        let seed = Seed::new(20251, 4);
        // Le bruit lent fait des taches sans bambou (sous -0,3) : une bambouseraie la ou il est haut.
        let found = (0..300).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 4, -r * 4), (a * 4, r * 4), (-r * 4, a * 4), (r * 4, a * 4)])).find(|&(cx, cz)| natural_pays(seed, cx * 16 + 8, cz * 16 + 8) == Pays::BambooJungle && noise2((cx * 16) as f64 / 80.0, (cz * 16) as f64 / 80.0, 2345) > 0.2);
        let (cx, cz) = found.expect("une bambouseraie");
        let (mut bamboo, mut tops, mut podzol, mut logs) = (0, 0, 0, 0);
        for dz in -2..=2 {
            for dx in -2..=2 {
                let c = generate(SURFACE, seed, cx + dx, cz + dz);
                for (i, b) in c.b.iter().enumerate() {
                    match *b {
                        BAMBOO => {
                            bamboo += 1;
                            tops += (c.m[i] == crate::blocks::bamboo_meta(true, crate::blocks::BAMBOO_LARGE, true)) as usize;
                        }
                        FUYODO => podzol += 1,
                        b if crate::woods::is_log(b) => logs += 1,
                        _ => {}
                    }
                }
            }
        }
        assert!(bamboo > 200 && tops > 10 && podzol > 5 && logs > 200, "bambou {bamboo}, sommets {tops}, podzol {podzol}, bois {logs}");
    }

    /// G59 : en generation 4, les terres battues des vents suivent les seuils de Minecraft sur le bruit de surface.
    #[test]
    fn windswept_grounds_follow_minecraft() {
        let seed = Seed::new(20251, 4);
        let mut seen = std::collections::HashSet::new();
        for x in (-3000..3000).step_by(11) {
            for z in (-300..300).step_by(13) {
                let v = seed.noises().surface.value(x as f64, 0.0, z as f64) * 8.25;
                let g = pays_ground(seed, Pays::WindsweptGravellyHills, x, z, 200).unwrap().0;
                let want = if v > 2.0 || v <= -1.0 { GRAVEL } else if v > 1.0 { STONE } else { GRASS };
                assert_eq!(g, want, "{v}");
                let s = pays_ground(seed, Pays::WindsweptSavanna, x, z, 200).unwrap().0;
                assert_eq!(s, if v > 1.75 { STONE } else if v > -0.5 { ARETSUCHI } else { GRASS });
                seen.insert(g);
                seen.insert(s);
            }
        }
        assert_eq!(seen.len(), 4, "{seen:?}");
    }

    /// G58 : en generation 4, les 192 strates de Minecraft : surtout de la terre cuite nue et orange, des bandes de
    /// chaque couleur, neuf a quinze couches blanches ; des cheminees dans le canyon erode.
    #[test]
    fn badlands_bands_follow_minecraft() {
        let seed = Seed::new(20251, 4);
        let clay = seed.noises().clay;
        let count = |c: u8| clay.iter().filter(|&&k| k == c).count();
        let whites = count(crate::dyes::WHITE);
        assert!((9..=15).contains(&whites), "{whites} blanches");
        assert!(count(crate::bruit::PLAIN) > 20 && count(crate::dyes::ORANGE) > 20);
        for c in [crate::dyes::YELLOW, crate::dyes::BROWN, crate::dyes::RED, crate::dyes::LIGHT_GRAY] {
            assert!(count(c) > 0, "couleur {c}");
        }
        let mut spires = 0;
        for x in (-2000..2000).step_by(7) {
            for z in (-2000..2000).step_by(7) {
                let t = hoodoo(seed, x, z, 130);
                // Au-dessus de la cote 128 + 24 au plus pour le toit le plus bas, jamais plus de 128 + 64 + 99 environ.
                assert!(130 + t <= 128 + 180, "{t}");
                spires += (t > 0) as usize;
            }
        }
        assert!(spires > 0);
    }

    /// G57 : le point vise par l'apparition est sur la terre hors des vallees, le meme pour une meme graine.
    #[test]
    fn spawn_targets_land_like_minecraft() {
        for n in [1u32, 20251, 777] {
            let seed = Seed::new(n, 4);
            let (x, z) = spawn_target(seed);
            assert_eq!((x, z), spawn_target(seed));
            let cl = crate::chikei::climate(seed, x >> 2 << 2, z >> 2 << 2);
            assert!(cl.c >= -0.11 && cl.w.abs() >= 0.16, "graine {n} : {x}, {z} : {} {}", cl.c, cl.w);
        }
        // Le sol : au-dessus du premier dessus plein, rien sur l'eau.
        assert_eq!(respawn_y(|y| if y <= 70 { (STONE, 0) } else { (AIR, 0) }), Some(71));
        assert_eq!(respawn_y(|y| if y <= 60 { (STONE, 0) } else if y <= 64 { (WATER, 0) } else { (AIR, 0) }), None);
        assert_eq!(respawn_y(|y| if y <= 70 { (GRASS, 0) } else if y == 71 { (TALLGRASS, 0) } else { (AIR, 0) }), Some(71));
    }

    /// G54 : en generation 4, les tanieres de Minecraft : une stele de zombie, de squelette ou d'araignee sur un sol
    /// de pierre, au plus deux coffres contre un mur, et une a cinq ouvertures sur l'air au pied des murs.
    #[test]
    fn dungeons_open_on_caves() {
        let seed = Seed::new(20251, 4);
        let mut rooms = 0;
        let mut chests = 0;
        for cx in -12..12 {
            for cz in -12..12 {
                let c = surface(seed, cx, cz);
                for y in 2..H - 6 {
                    for z in 3..13 {
                        for x in 3..13 {
                            // (Les steles des galeries de mine sont celles des jorogumo.)
                            if c.get(x, y, z) != SPAWNER || !matches!(c.m[idx(x, y, z)] as crate::mobs::Espece, crate::mobs::ZOMBIE | crate::mobs::SKELETON | crate::mobs::SPIDER) {
                                continue;
                            }
                            rooms += 1;
                            assert!(matches!(c.get(x, y - 1, z), COBBLE | MOSS | AIR), "sol : {}", c.get(x, y - 1, z));
                            let near = (x - 3..=x + 3).flat_map(|a| (z - 3..=z + 3).map(move |b| (a, b))).filter(|&(a, b)| c.get(a, y, b) == CHEST).count();
                            assert!(near <= 2, "{near} coffres");
                            chests += near;
                        }
                    }
                }
            }
        }
        assert!(rooms >= 3, "{rooms} tanieres dans 576 chunks");
        assert!(chests > 0, "des coffres");
    }

    /// G51 : en generation 4, les saboten du desert par touffes (un chunk sur six), jamais l'un contre l'autre, sur le
    /// sable ; les lotus du marais sur l'eau.
    #[test]
    fn cactus_and_lotus_come_in_patches() {
        let seed = Seed::new(20251, 4);
        let find = |b: Pays| (-300..300).step_by(5).flat_map(|cx| (-300..300).step_by(5).map(move |cz| (cx, cz))).filter(move |&(cx, cz)| column_pays(seed, cx * 16 + 8, cz * 16 + 8).1 == b);
        let (mut cacti, mut chunks) = (0, 0);
        for (cx, cz) in find(Pays::Desert).take(48) {
            let c = surface(seed, cx, cz);
            chunks += 1;
            for z in 0..16 {
                for x in 0..16 {
                    for y in 1..H - 1 {
                        if c.get(x, y, z) == CACTUS {
                            cacti += 1;
                            assert!(matches!(c.get(x, y - 1, z), SAND | AKASUNA | CACTUS));
                            for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                                let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                                if (0..16).contains(&nx) && (0..16).contains(&nz) {
                                    assert_ne!(c.get(nx as usize, y, nz as usize), CACTUS, "deux saboten l'un contre l'autre");
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(chunks > 10 && cacti > 5, "{cacti} saboten dans {chunks} chunks");
        let mut lotus = 0;
        for (cx, cz) in find(Pays::Swamp).take(24) {
            let c = surface(seed, cx, cz);
            for z in 0..16 {
                for x in 0..16 {
                    for y in 1..H - 1 {
                        if c.get(x, y, z) == LOTUS {
                            lotus += 1;
                            assert_eq!(c.get(x, y - 1, z), WATER);
                        }
                    }
                }
            }
        }
        assert!(lotus > 0, "des lotus");
    }

    /// D10j : les pierres a ishi-mushi ne naissent que dans les Alpes, dans la pierre et l'ardoise, sous 137.
    #[test]
    fn infested_stone_lives_in_the_alps() {
        let infested = |c: &Chunk| {
            let mut n = 0;
            for y in 0..H {
                for z in 0..16 {
                    for x in 0..16 {
                        let b = c.get(x, y, z);
                        if crate::mushi::is(b) {
                            assert!(y < 137 && matches!(crate::mushi::host(b), Some(STONE | SLATE)), "y = {y}");
                            n += 1;
                        }
                    }
                }
            }
            n
        };
        let mut found = (None, None);
        'search: for cz in (-400..400).step_by(9) {
            for cx in (-400..400).step_by(9) {
                match column(SEED, cx * 16 + 8, cz * 16 + 8).1 {
                    Biome::Mountain if found.0.is_none() => found.0 = Some((cx, cz)),
                    Biome::Plains if found.1.is_none() => found.1 = Some((cx, cz)),
                    _ => {}
                }
                if found.0.is_some() && found.1.is_some() {
                    break 'search;
                }
            }
        }
        let (alps, plain) = (found.0.expect("des Alpes"), found.1.expect("une plaine"));
        let n = infested(&surface(SEED, alps.0, alps.1));
        assert!((20..=126).contains(&n), "{n}");
        assert_eq!(infested(&surface(SEED, plain.0, plain.1)), 0);
    }

    #[test]
    fn ores_keep_to_their_depths() {
        let (mut coal, mut diamond, mut deep_ore, mut copper, mut gunjo) = (0, 0, 0, 0, 0);
        for cz in 0..6 {
            for cx in 0..6 {
                let c = surface(SEED, cx, cz);
                coal += count(&c, COAL_ORE);
                diamond += count(&c, DIAMOND_ORE);
                copper += count(&c, COPPER_ORE);
                gunjo += count(&c, GUNJO_ORE);
                for y in 0..H {
                    for z in 0..16 {
                        for x in 0..16 {
                            let b = c.get(x, y, z);
                            assert!(b != DIAMOND_ORE || y < 90, "diamant a y = {y}");
                            assert!(b != VOLT_ORE || y < 90, "reiseki a y = {y}");
                            // L'akagane : des filons partis de 48 a 176, qui s'en ecartent de 10 au plus.
                            assert!(b != COPPER_ORE || (38..186).contains(&y), "akagane a y = {y}");
                            // Le gunjo : des filons partis de 0 a 128, qui s'en ecartent de 7 au plus.
                            assert!(b != GUNJO_ORE || y < 136, "gunjo a y = {y}");
                            assert!(b != SLATE || y < (SLATE_Y + 8) as usize, "ardoise a y = {y}");
                            assert!(b != STONE || y >= SLATE_Y as usize, "pierre claire a y = {y}");
                            if matches!(b, DIAMOND_ORE | VOLT_ORE | GOLD_ORE | IRON_ORE | COAL_ORE | COPPER_ORE | GUNJO_ORE) && c.m[idx(x, y, z)] == 1 {
                                deep_ore += 1;
                                assert!(y < (SLATE_Y + 8) as usize);
                            }
                        }
                    }
                }
            }
        }
        assert!(coal > diamond * 8, "charbon {coal}, diamant {diamond}");
        assert!(diamond > 10 && deep_ore > 10, "diamant {diamond}, minerais dans l'ardoise {deep_ore}");
        assert!(copper > coal / 10, "akagane {copper}, charbon {coal}");
        // Six filons de 7 par chunk : plus que le diamant (deux de 4), moins que l'akagane (seize de 10).
        assert!(gunjo > diamond * 2 && gunjo * 2 < copper, "gunjo {gunjo}, diamant {diamond}, akagane {copper}");
    }

    #[test]
    fn caves_water_and_decor() {
        let (mut air, mut rock, mut lakes, mut moss, mut drip, mut glow) = (0usize, 0usize, 0, 0, 0, 0);
        let (mut tips, mut vines, mut lit) = (0usize, 0usize, 0usize);
        let (mut lichen, mut held) = (0usize, 0usize);
        let (mut bushes, mut blooming) = (0usize, 0usize);
        let (mut clay, mut small, mut heads, mut stems) = (0usize, 0usize, 0usize, 0usize);
        for cz in -8..8 {
            for cx in -8..8 {
                let c = surface(SEED, cx, cz);
                for y in 30..100 {
                    for z in 0..16 {
                        for x in 0..16 {
                            match c.get(x, y, z) {
                                AIR => air += 1,
                                WATER => lakes += 1,
                                _ => rock += 1,
                            }
                        }
                    }
                }
                moss += count(&c, MOSS);
                bushes += count(&c, SATSUKI);
                clay += count(&c, NENDO);
                blooming += count(&c, SATSUKI_HANA);
                glow += count(&c, GLOW_MOSS);
                drip += count(&c, STALACTITE);
                // Les lianes hozuki : chaque bout pend sous une liane ou sous un plafond plein, et la liane finit
                // toujours par un bout.
                for y in 1..H - 1 {
                    for z in 0..16 {
                        for x in 0..16 {
                            let b = c.get(x, y, z);
                            // Le lichen tient par chacune de ses faces (au bord du chunk, on ne sait pas).
                            if b == HOTARU {
                                lichen += 1;
                                let m = c.m[idx(x, y, z)];
                                let get = |q: [i32; 3]| if (0..16).contains(&q[0]) && (0..16).contains(&q[2]) { (c.get(q[0] as usize, q[1] as usize, q[2] as usize), c.m[idx(q[0] as usize, q[1] as usize, q[2] as usize)]) } else { (STONE, 0) };
                                let p = [x as i32, y as i32, z as i32];
                                held += (m != 0 && crate::hotaru::pruned(&get, p, m) == m) as usize;
                                assert!(y + 13 <= 330, "lichen trop haut");
                            }
                            // Les grandes feuilles : la tige porte une tige ou sa feuille, le fuki a sa moitie haute.
                            match b {
                                FUKI if c.m[idx(x, y, z)] & DOOR_UPPER == 0 => {
                                    small += 1;
                                    assert_eq!(c.get(x, y + 1, z), FUKI);
                                }
                                AKITABUKI => heads += 1,
                                AKITABUKI_E => {
                                    stems += 1;
                                    assert!(crate::fuki::is_big(c.get(x, y + 1, z)));
                                }
                                _ => {}
                            }
                            if !is_hozuki(b) {
                                continue;
                            }
                            let m = c.m[idx(x, y, z)];
                            lit += (m & HOZUKI_LIT != 0) as usize;
                            let (up, um) = (c.get(x, y + 1, z), c.m[idx(x, y + 1, z)]);
                            assert!(is_hozuki(up) || crate::tsuta::full_face(up, um, [0, -1, 0]), "hozuki en l'air en {cx} {cz} {x} {y} {z}");
                            if b == HOZUKI {
                                tips += 1;
                                assert!((23..=25).contains(&(m & 31)) && !is_hozuki(c.get(x, y - 1, z)));
                            } else {
                                vines += 1;
                                assert!(is_hozuki(c.get(x, y - 1, z)), "liane sans bout en {cx} {cz} {x} {y} {z}");
                            }
                        }
                    }
                }
            }
        }
        // De 104 a 156 essais par chunk, la plupart dans la pierre pleine : quelques cases par chunk.
        assert!(lichen > 256 && held * 20 >= lichen * 19, "lichen {lichen}, dont {held} accroches");
        assert!(tips > 20 && vines > tips && lit * 8 > tips + vines && lit * 3 < tips + vines, "bouts {tips}, lianes {vines}, mures {lit}");
        let open = air as f32 / (air + rock) as f32;
        assert!((0.04..0.3).contains(&open), "part de vide sous terre : {open}");
        assert!(lakes > 200, "lacs souterrains : {lakes}");
        assert!(moss > 100 && glow > 20 && drip > 100, "mousse {moss}, mousse lumineuse {glow}, concretions {drip}");
        // Les tapis d'argile, leurs fuki et leurs akita-buki (quatre pour un fuki).
        assert!(clay > 2000 && small > 3 && heads > small * 2 && stems * 2 > heads, "argile {clay}, fuki {small}, akita-buki {heads} sur {stems} tiges");
        // Sur la mousse, des satsuki : sept simples pour quatre en fleurs.
        assert!(blooming > 5 && bushes > blooming && bushes < blooming * 4, "satsuki {bushes}, en fleurs {blooming}");
    }

    /// D6f : au-dessus des grottes moussues, l'arbre-satsuki, sur sa terre nebari ; ses racines descendent dans la
    /// roche jusqu'a la grotte, ou pendent des racines higene.
    #[test]
    fn satsuki_trees_root_into_mossy_caves() {
        let spots: Vec<(i32, i32, i32)> = (-1500..1500)
            .flat_map(|z| (-1500..1500).map(move |x| (x, z)))
            .filter_map(|(x, z)| rooted_satsuki(SEED, x, z).map(|h| (x, z, h)))
            .filter(|(x, z, _)| tree_at(SEED, *x, *z).is_some_and(|t| t.1 == tr::SATSUKI))
            .take(6)
            .collect();
        assert!(spots.len() >= 4, "{spots:?}");
        let (mut grown, mut rooted, mut hanging) = (0, 0, 0);
        for (x, z, h) in spots {
            let c = surface(SEED, x.div_euclid(16), z.div_euclid(16));
            let (lx, lz) = (x.rem_euclid(16) as usize, z.rem_euclid(16) as usize);
            if c.get(lx, h as usize, lz) != NE_TSUCHI {
                continue;
            }
            grown += 1;
            let roof = cave_roof(SEED, x, z, h).unwrap();
            // La colonne sous l'arbre : de la terre nebari presque partout entre la grotte et le sol.
            let deep = (roof + 1..h).filter(|y| c.get(lx, *y as usize, lz) == NE_TSUCHI).count() as i32;
            rooted += (deep * 2 > h - roof - 1) as i32;
            hanging += (0..16).flat_map(|z| (0..16).map(move |x| (x, z))).filter(|(x, z)| (roof - 1..=roof).any(|y| c.get(*x, y as usize, *z) == HIGENE)).count();
            // Ses feuillages : un sur quatre en fleurs, sur un tronc de hinoki.
            let leafy = |b: B| b == crate::woods::SATSUKI_LEAVES || b == crate::woods::SATSUKI_HANA_LEAVES;
            assert!((h as usize + 1..H).any(|y| (0..16).any(|z| (0..16).any(|x| leafy(c.get(x, y, z))))));
            assert_eq!(c.get(lx, h as usize + 1, lz), LOG);
        }
        assert!(grown >= 3 && rooted * 3 >= grown * 2 && hanging > 0, "{grown} arbres, {rooted} enracines, {hanging} racines higene");
    }

    #[test]
    fn mineshafts_geodes_and_dens() {
        // Une region de galeries : les troncons restent dans la region, et le chunk du carrefour en porte la trace.
        let (rx, rz) = (-20..20).flat_map(|rx| (-20..20).map(move |rz| (rx, rz))).find(|(rx, rz)| !mineshaft(SEED, *rx, *rz).is_empty()).unwrap();
        let shafts = mineshaft(SEED, rx, rz);
        for g in &shafts {
            for end in [g.from, [g.from[0] + g.dir[0] * g.len, g.from[1], g.from[2] + g.dir[1] * g.len]] {
                assert_eq!((end[0].div_euclid(MINE_REGION), end[2].div_euclid(MINE_REGION)), (rx, rz), "galerie hors de sa region");
            }
        }
        let mut wood = 0;
        let mut rails = 0;
        let mut chests = Vec::new();
        for cz in rz * 6..rz * 6 + 6 {
            for cx in rx * 6..rx * 6 + 6 {
                let c = surface(SEED, cx, cz);
                for y in 30..110 {
                    for z in 0..16 {
                        for x in 0..16 {
                            match c.get(x, y, z) {
                                PLANKS | LOG => wood += 1,
                                RAIL => rails += 1,
                                CHEST => chests.push([cx * 16 + x as i32, y as i32, cz * 16 + z as i32]),
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
        // Certaines regions tombent sous la mer ou sous une vallee : on cherche plus loin si besoin.
        if hs_ok(rx, rz) {
            assert!(wood > 40 && rails > 10, "etais {wood}, rails {rails}");
        }
        for p in chests {
            let loot = chest_loot(SURFACE, SEED, p, 0);
            assert!(loot.iter().flatten().count() >= 1);
            assert_eq!(loot, chest_loot(SURFACE, SEED, p, 0), "le contenu ne depend que du coffre");
        }

        // Geodes : du cristal a l'interieur, du basalte autour.
        let (gx, gz) = (-20..20).flat_map(|rx| (-20..20).map(move |rz| (rx, rz))).find(|(rx, rz)| {
            geode(SEED, *rx, *rz).is_some_and(|(g, r)| column(SEED, g[0], g[2]).0 > g[1] + r + 14)
        }).unwrap();
        let (g, _) = geode(SEED, gx, gz).unwrap();
        let c = surface(SEED, g[0].div_euclid(16), g[2].div_euclid(16));
        let shell = count(&c, crate::suisho::SUISHO_BLOCK) + count(&c, crate::suisho::BUDDING);
        assert!(shell > 10, "suishō : {shell}");
        assert!(count(&c, crate::suisho::BUDDING) > 0, "des roches-meres");
        assert_eq!(c.get(g[0].rem_euclid(16) as usize, g[1] as usize, g[2].rem_euclid(16) as usize), AIR, "coeur creux");

        // Tanieres : une stele et deux coffres.
        let den = (0..40).flat_map(|cx| (0..40).map(move |cz| surface(SEED, cx, cz))).find(|c| count(c, SPAWNER) > 0).expect("au moins une taniere");
        assert_eq!(count(&den, SPAWNER), 1);
        assert!(count(&den, CHEST) >= 2);
    }

    /// Le carrefour de la region est-il sous une terre assez haute pour que les galeries existent ?
    fn hs_ok(rx: i32, rz: i32) -> bool {
        mineshaft(SEED, rx, rz).first().is_some_and(|g| column(SEED, g.from[0], g.from[2]).0 > g.from[1] + 14)
    }

    #[test]
    fn yomi_has_four_lands_a_fortress_and_iron_sand() {
        let mut lands = HashSet::new();
        for z in (-1500..1500).step_by(25) {
            for x in (-1500..1500).step_by(25) {
                lands.insert(yomi_biome(SEED, x, z));
            }
        }
        assert_eq!(lands.len(), 4, "contrees rencontrees : {lands:?}");
        let (mut moss, mut sand, mut flames, mut satetsu, mut gold, mut basalt) = (0, 0, 0, 0, 0, 0);
        for cz in -10..10 {
            for cx in -10..10 {
                let c = abyss(SEED, cx, cz);
                moss += count(&c, CRIMSON_MOSS);
                sand += count(&c, SOUL_SAND);
                flames += count(&c, ONIBI);
                gold += count(&c, GOLD_ORE);
                basalt += count(&c, BASALT);
                for y in 0..H {
                    for z in 0..16 {
                        for x in 0..16 {
                            if c.get(x, y, z) == SATETSU {
                                satetsu += 1;
                                assert!(y < 30, "sable de fer a y = {y}");
                                assert!(c.get(x, y + 1, z) != AIR && c.get(x, y - 1, z) != AIR, "sable de fer a l'air libre");
                            }
                        }
                    }
                }
                assert_eq!(c.get(0, 0, 0), BEDROCK);
                assert_eq!(c.get(0, YOMI_TOP as usize, 0), BEDROCK);
            }
        }
        assert!(moss > 200 && sand > 200 && flames > 5 && basalt > 1000, "mousse {moss}, sable {sand}, onibi {flames}, basalte {basalt}");
        assert!(gold > 400 && (20..gold / 6).contains(&satetsu), "or {gold}, sable de fer {satetsu}");

        // Forteresse (voir `toride`) : ses coffres tirent deux a quatre lots de la table de la forteresse, l'or le plus
        // souvent ; les anciens coffres de Yomi gardent leur table.
        let mut gold_lots = 0;
        let mut lots = 0;
        for i in 0..2000 {
            let l = chest_loot(ABYSS, SEED, [i, 60, 3], crate::toride::LOOT);
            let n = l.iter().flatten().count();
            assert!((1..=4).contains(&n), "{n}");
            lots += n;
            gold_lots += l.iter().flatten().filter(|s| s.id == items::GOLD_INGOT).count();
        }
        let share = gold_lots as f64 / lots as f64;
        assert!((share - 15.0 / 73.0).abs() < 0.03, "{share}");
        assert!(chest_loot(ABYSS, SEED, [0, 60, 0], 0).iter().flatten().count() >= 1);
    }

    #[test]
    fn takamagahara_has_crystals_and_a_pagoda() {
        // Dix places de cristal, chacune sur le socle de roche-mere d'une aiguille d'obsidienne.
        let crystals = zenith_crystals(SEED);
        assert_eq!(crystals.len(), 10);
        for p in &crystals {
            let c = zenith(SEED, p[0].div_euclid(16), p[2].div_euclid(16));
            let (lx, lz) = (p[0].rem_euclid(16) as usize, p[2].rem_euclid(16) as usize);
            assert_eq!(c.get(lx, p[1] as usize, lz), AIR);
            assert_eq!(c.get(lx, p[1] as usize - 1, lz), BEDROCK);
            assert_eq!(c.get(lx, p[1] as usize - 2, lz), OBSIDIAN);
        }
        // L'autel du retour, vide.
        let pod = podium(SEED);
        let c = zenith(SEED, 0, 0);
        assert_eq!(c.get(0, pod[1] as usize + 3, 0), BEDROCK);
        assert_eq!(c.get(1, pod[1] as usize, 1), AIR);
        assert_eq!(c.get(1, pod[1] as usize - 1, 1), BEDROCK);
        // L'ile de la pagode : la tour, sa stele, son coffre au dernier etage, la porte du retour.
        let (mut wood, mut tiles, mut chest, mut stele, mut gate) = (0, 0, 0, 0, 0);
        for cz in (PAGODA[1] - 16).div_euclid(16)..=(PAGODA[1] + 16).div_euclid(16) {
            for cx in -1..=0 {
                let c = zenith(SEED, cx, cz);
                wood += count(&c, PLANKS) + count(&c, LOG);
                tiles += count(&c, BRICK);
                chest += count(&c, CHEST);
                stele += count(&c, SPAWNER);
                gate += count(&c, GATEWAY);
            }
        }
        assert!(wood > 250 && tiles > 150, "bois {wood}, tuiles {tiles}");
        assert_eq!((chest, stele, gate), (1, 1, 1));
        // On peut monter : chaque marche est a un bloc au-dessus de la precedente, avec la place de passer.
        for (storey, dz, dir) in [(0, 2, 1), (1, -2, -1)] {
            for i in 0..4 {
                let (dx, dy) = ((i - 2) * dir, 1 + storey * 5 + i);
                assert_eq!(pagoda_block(dx, dy, dz), Some(PLANKS), "marche {i} de l'etage {storey}");
                assert_eq!(pagoda_block(dx, dy + 1, dz), Some(AIR));
                assert_eq!(pagoda_block(dx, dy + 2, dz), Some(AIR));
            }
        }
        assert_eq!(chest_loot(ZENITH, SEED, [0, 80, 380], 0)[13].map(|s| s.id), Some(items::HAGOROMO));
        // Des glycines sur les ilots lointains : des arbres de tiges, des boutons fanes au bout (D13p).
        let (mut wisteria, mut buds) = (0, 0);
        for cz in 10..40 {
            for cx in -15..15 {
                let c = zenith(SEED, cx, cz);
                wisteria += count(&c, WISTERIA);
                buds += count(&c, crate::glycine::BUD);
            }
        }
        assert!(wisteria > 50 && buds > 10, "glycines : {wisteria} tiges, {buds} boutons");
    }

    /// Le temps que prend un chunk a se generer, par monde, sur les 81 chunks autour de l'origine. A lancer pour
    /// mesurer : `cargo test --profile verif -p shared -- --ignored chrono --nocapture`.
    #[test]
    #[ignore]
    fn chrono() {
        for dim in [SURFACE, ABYSS, ZENITH] {
            let began = std::time::Instant::now();
            let mut worst = std::time::Duration::ZERO;
            for cz in -4..=4 {
                for cx in -4..=4 {
                    let one = std::time::Instant::now();
                    std::hint::black_box(generate(dim, Seed::v1(7), cx, cz));
                    worst = worst.max(one.elapsed());
                }
            }
            println!("monde {dim} : {:.1} ms par chunk, {:.1} ms au pire", began.elapsed().as_secs_f64() * 1000.0 / 81.0, worst.as_secs_f64() * 1000.0);
        }
        // La generation 2, a l'origine puis autour d'un village (les structures et leur barbe).
        let deep = Seed::current(12345);
        let v = crate::structures::find(deep, crate::structures::Kind::Village, 0, 0, 6000).unwrap();
        for (name, (x, z)) in [("origine", (0, 0)), ("village", (v.x, v.z))] {
            let began = std::time::Instant::now();
            for cz in -4..=4 {
                for cx in -4..=4 {
                    std::hint::black_box(generate(0, deep, (x >> 4) + cx, (z >> 4) + cz));
                }
            }
            println!("generation 2, {name} : {:.1} ms par chunk", began.elapsed().as_secs_f64() * 1000.0 / 81.0);
        }
    }

    /// n° 112 : les amas de roche sortent de la grille de bits tels qu'ils sortaient de la table hachee triee, et le
    /// hasard en ressort au meme point.
    #[test]
    fn amas_de_roche_identiques() {
        for s in 0..400u64 {
            for size in [8, 16, 33, 64] {
                let (mut a, mut b) = (Rng::new(s * 7919 + 1), Rng::new(s * 7919 + 1));
                assert_eq!(rock_blob(&mut a, size), rock_blob_ancien(&mut b, size), "amas {s}, taille {size}");
                assert_eq!(a.f(), b.f());
                // Decoupe dans une boite : les memes cases, celles de la boite.
                let clip = ([-3, -1, -5], [4, 2, 1]);
                let (mut e, mut f) = (Rng::new(s * 7919 + 1), Rng::new(s * 7919 + 1));
                let want: Vec<[i32; 3]> = rock_blob_ancien(&mut f, size).into_iter().filter(|p| (0..3).all(|k| p[k] >= clip.0[k] && p[k] <= clip.1[k])).collect();
                assert_eq!(rock_blob_dans(&mut e, size, Some(clip)), want, "amas {s} decoupe");
                assert_eq!(e.f(), f.f());
                // Sans le construire, le hasard en ressort au meme point.
                let mut c = Rng::new(s * 7919 + 1);
                rock_blob_passe(&mut c, size);
                let mut d = Rng::new(s * 7919 + 1);
                rock_blob(&mut d, size);
                assert_eq!(c.f(), d.f());
            }
        }
    }

    /// Les bois : la place de chacun parmi les terres boisees, et ses arbres par chunk (les essais gardes, puis ceux
    /// qui tiennent debout sur le relief). A lancer pour mesurer :
    /// `cargo test --release -p shared -- --ignored census --nocapture`.
    #[test]
    #[ignore]
    fn census() {
        use std::collections::BTreeMap;
        let mut area: BTreeMap<&str, (u32, u32, BTreeMap<tr::Forme, (u32, u32)>)> = BTreeMap::new();
        for cz in -150..150 {
            for cx in -150..150 {
                let (x, z) = (cx * 16 * 3, cz * 16 * 3);
                // Les terres seulement : un chunk dont le centre et les coins sont au sec, dans le meme bois.
                let land = |dx: i32, dz: i32| {
                    let (h, biome) = column(SEED, x + dx, z + dz);
                    (h > SEA + 1 || biome == Biome::Swamp).then(|| wood(SEED, x + dx, z + dz, biome).map(|w| w.name)).flatten()
                };
                if land(8, 8).is_none() || [(0, 0), (15, 0), (0, 15), (15, 15)].iter().any(|&(dx, dz)| land(dx, dz) != land(8, 8)) {
                    continue;
                }
                let Some(w) = wood(SEED, x + 8, z + 8, column(SEED, x + 8, z + 8).1) else { continue };
                let e = area.entry(w.name).or_default();
                e.0 += 1;
                if e.1 >= 40 {
                    continue;
                }
                e.1 += 1;
                let c = surface(SEED, cx * 3, cz * 3);
                for dz in 0..16 {
                    for dx in 0..16 {
                        if let Some((h, kind, _)) = tree_at(SEED, x + dx, z + dz) {
                            let k = e.2.entry(kind).or_default();
                            k.0 += 1;
                            k.1 += crate::woods::is_log(c.get(dx as usize, h as usize + 1, dz as usize)) as u32;
                        }
                    }
                }
            }
        }
        let all: u32 = area.values().map(|a| a.0).sum();
        for (name, (chunks, seen, kinds)) in &area {
            let (tried, stand): (u32, u32) = kinds.values().fold((0, 0), |n, k| (n.0 + k.0, n.1 + k.1));
            println!("{name} : {:.1} % des terres boisees ; par chunk, {:.2} essais, {:.2} arbres debout {kinds:?}", *chunks as f32 * 100.0 / all as f32, tried as f32 / *seen as f32, stand as f32 / *seen as f32);
        }
    }

    /// Un coin du monde tout entier dans ce bois : le centre d'un chunk dont les voisins y sont aussi.
    fn spot(wanted: &Wood) -> Option<(i32, i32)> {
        let here = |x: i32, z: i32| wood(SEED, x, z, column(SEED, x, z).1).is_some_and(|w| w.name == wanted.name);
        (0..500).flat_map(|r| (-r..=r).flat_map(move |i| [(i, -r), (i, r), (-r, i), (r, i)])).map(|(i, j)| (i * 16 + 8, j * 16 + 8)).find(|&(x, z)| {
            column(SEED, x, z).0 > SEA - 2 && [(0, 0), (20, 20), (-20, -20), (20, -20), (-20, 20)].iter().all(|(dx, dz)| here(x + dx, z + dz))
        })
    }

    /// Les neuf chunks autour d'une colonne.
    fn around(x: i32, z: i32) -> Vec<Chunk> {
        (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).map(|(dx, dz)| surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz)).collect()
    }

    /// D6 : la neige couvre les feuillages des forets enneigees de sugi, d'une couche, a l'air libre.
    #[test]
    fn snow_lies_on_the_leaves_of_snowy_woods() {
        let (x, z) = spot(&SNOWY_SUGI_FOREST).expect("une foret enneigee");
        let chunks: Vec<Chunk> = (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).map(|(dx, dz)| surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz)).collect();
        let mut on_leaves = 0;
        for c in &chunks {
            for i in 0..c.b.len() {
                if c.b[i] == SNOW_LAYER {
                    let below = c.b[i - 16 * 16];
                    assert!(below != AIR && below != SNOW && (i + 16 * 16 >= c.b.len() || c.b[i + 16 * 16] == AIR));
                    on_leaves += foliage(below) as usize;
                }
            }
        }
        assert!(on_leaves > 50, "{on_leaves}");
        // Ailleurs, pas de neige.
        let (x, z) = spot(&SUGI_FOREST).expect("une foret de sugi");
        assert_eq!(count(&surface(SEED, x.div_euclid(16), z.div_euclid(16)), SNOW_LAYER), 0);
    }

    /// D6 : le sol des vieilles forets de sugi : de l'humus fuyodo par grandes taches, de la terre aretsuchi au plus
    /// haut du bruit, de l'herbe ailleurs ; ailleurs dans les cedres, ni l'un ni l'autre.
    #[test]
    fn old_sugi_forests_lie_on_humus() {
        // Le bruit de surface depasse 1,75 / 8,25 sur un quart du monde environ, -0,95 / 8,25 sur deux tiers.
        let mut coarse = 0;
        for wood in [&OLD_SUGI_FOREST, &OLD_SLIM_FOREST] {
            let (x, z) = spot(wood).expect("une vieille foret de sugi");
            let chunks: Vec<Chunk> = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))).map(|(dx, dz)| surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz)).collect();
            let n = |b: B| chunks.iter().map(|c| count(c, b)).sum::<usize>();
            let (humus, grass) = (n(FUYODO), n(GRASS));
            coarse += n(ARETSUCHI);
            assert!(humus > 1000 && grass > 200, "{} : {humus} {grass}", wood.name);
        }
        assert!(coarse > 50, "{coarse}");
        let (x, z) = spot(&SUGI_FOREST).expect("une foret de sugi");
        let c = surface(SEED, x.div_euclid(16), z.div_euclid(16));
        assert_eq!(count(&c, ARETSUCHI), 0);
    }

    /// D6 : la mangrove de hirugi : un sol de boue, des racines qui y plongent (boueuses dedans), des tapis de mousse
    /// sur les racines, des pousses pendues sous les feuillages de hirugi.
    #[test]
    fn mangroves_stand_on_roots_in_the_mud() {
        let (x, z) = spot(&HIRUGI_MANGROVE).expect("une mangrove");
        let chunks: Vec<Chunk> = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))).map(|(dx, dz)| surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz)).collect();
        let n = |b: B| chunks.iter().map(|c| count(c, b)).sum::<usize>();
        let (mud, roots, muddy, carpets, hanging) = (n(DORO), n(HIRUGI_NE), n(DORO_NE), n(MOSS_CARPET), n(HIRUGI_TSURI));
        assert!(mud > 3000 && roots > 100 && muddy > 20 && carpets > 20 && hanging > 5, "{mud} {roots} {muddy} {carpets} {hanging}");
        for c in &chunks {
            for i in 0..c.b.len() {
                match c.b[i] {
                    // Mure ou non, elle pend sous un feuillage de hirugi.
                    HIRUGI_TSURI => assert!(c.b[i + 16 * 16] == crate::hirugi::leaves() && c.m[i] <= crate::hirugi::RIPE),
                    // Un tapis de mousse ne flotte pas.
                    MOSS_CARPET => assert!(c.b[i - 16 * 16] != AIR && c.b[i - 16 * 16] != WATER),
                    _ => {}
                }
            }
        }
        println!("boue {mud}, racines {roots}, boueuses {muddy}, tapis {carpets}, pousses pendues {hanging}");
    }

    /// D6 : les arbres tombes des forets de sugi : une souche debout, et souvent, a deux ou trois cases, un tronc
    /// couche de 6 a 10 buches sur le sol, le meme vu de chaque chunk.
    #[test]
    fn fallen_trees_lie_beside_their_stump() {
        let (x, z) = spot(&SUGI_FOREST).expect("une foret de sugi");
        let log = crate::woods::log(crate::woods::SUGI);
        let (mut stumps, mut trunks) = (0, 0);
        for dz in -64..64 {
            for dx in -64..64 {
                let (tx, tz) = (x + dx, z + dz);
                let Some((h, kind, wood, r)) = sprout(SEED, tx, tz) else { continue };
                if fallen_of(SEED, tx, tz, kind).is_none() || shaded(SEED, tx, tz, wood, r) || !std::ptr::eq(wood, &SUGI_FOREST) {
                    continue;
                }
                assert!(tree_at(SEED, tx, tz).is_none());
                let c = surface(SEED, tx.div_euclid(16), tz.div_euclid(16));
                let at = |q: [i32; 3]| (c.get(q[0].rem_euclid(16) as usize, q[1] as usize, q[2].rem_euclid(16) as usize), c.m[idx(q[0].rem_euclid(16) as usize, q[1] as usize, q[2].rem_euclid(16) as usize)]);
                if at([tx, h + 1, tz]) != (log, 0) {
                    continue;
                }
                stumps += 1;
                // Le tronc couche, dans l'une des quatre directions : sa premiere buche a deux ou trois cases.
                for d in crate::signal::DIRS4 {
                    for gap in 2..=3 {
                        let q = [tx + d[0] * gap, h + 1, tz + d[2] * gap];
                        if q[0].div_euclid(16) == tx.div_euclid(16) && q[2].div_euclid(16) == tz.div_euclid(16) && at(q).0 == log && at(q).1 & 3 != 0 {
                            trunks += 1;
                        }
                    }
                }
            }
        }
        assert!(stumps >= 3 && trunks >= 1, "{stumps} souches, {trunks} troncs");
    }

    /// D6f : un yanagi sur dix du jardin pale cache un coeur de kodama endormi, ne dans l'arbre, entre ses buches.
    #[test]
    fn pale_gardens_hide_kodama_hearts() {
        let (x, z) = spot(&YANAGI_GARDEN).expect("un jardin pale");
        let (mut hearts, mut trees) = (0, 0);
        for dz in -3..=3 {
            for dx in -3..=3 {
                let c = surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz);
                trees += count(&c, crate::woods::log(crate::woods::YANAGI)) / 20;
                for i in 0..c.b.len() {
                    if c.b[i] == KODAMA {
                        hearts += 1;
                        assert_eq!(c.m[i], crate::kodama::with_state(crate::kodama::NATURAL, crate::kodama::DORMANT));
                        let (lx, y, lz) = (i % 16, i / 256, i / 16 % 16);
                        assert!(crate::kodama::yanagi_log(c.get(lx, y + 1, lz)) && crate::kodama::yanagi_log(c.get(lx, y - 1, lz)));
                    }
                }
            }
        }
        assert!(hearts > 0 && hearts < trees, "{hearts} coeurs pour environ {trees} yanagi");
    }

    /// D6a : chaque bois porte ses arbres, tronc et feuillage de la bonne essence.
    #[test]
    fn each_wood_has_its_trees() {
        use crate::woods as w;
        let sugi = (w::log(w::SUGI), CEDAR_LEAVES);
        let woods: [(&Wood, (B, B)); 13] = [
            (&SAKURA_GROVE, (w::log(w::SAKURA), LEAVES)),
            (&MIXED_FOREST, (LOG, w::leaves(w::HINOKI))),
            (&SHIRAKABA_GROVE, (w::log(w::SHIRAKABA), w::leaves(w::SHIRAKABA))),
            (&KEYAKI_WOOD, (w::log(w::KEYAKI), w::leaves(w::KEYAKI))),
            (&YANAGI_GARDEN, (w::log(w::YANAGI), w::leaves(w::YANAGI))),
            (&SUGI_FOREST, sugi),
            (&OLD_SUGI_FOREST, sugi),
            (&OLD_SLIM_FOREST, sugi),
            (&KAEDE_WOOD, (w::log(w::KAEDE), MAPLE_LEAVES)),
            (&MATSU_SAVANNA, (w::log(w::MATSU), w::leaves(w::MATSU))),
            (&MARSH, (LOG, w::leaves(w::HINOKI))),
            (&HIRUGI_MANGROVE, (w::log(w::HIRUGI), w::leaves(w::HIRUGI))),
            (&KUSU_JUNGLE, (w::log(w::KUSU), w::leaves(w::KUSU))),
        ];
        for (wood, (log, leaf)) in woods {
            let (x, z) = spot(wood).unwrap_or_else(|| panic!("aucun coin de {}", wood.name));
            let chunks = around(x, z);
            let (logs, leaves): (usize, usize) = chunks.iter().fold((0, 0), |n, c| (n.0 + count(c, log), n.1 + count(c, leaf)));
            // La litiere ochiba au pied des arbres des forets melees, des bois de keyaki et des erablieres (un bois
            // voisin peut en jeter un peu sur les autres), posee sur un sol plein.
            let litter: usize = chunks.iter().map(|c| count(c, OCHIBA)).sum();
            let pale = std::ptr::eq(wood, &YANAGI_GARDEN);
            let (moss, hanging) = (chunks.iter().map(|c| count(c, HAIGOKE)).sum::<usize>(), chunks.iter().map(|c| count(c, HAIGOKE_TARE)).sum::<usize>());
            assert!(if pale { moss > 20 && hanging > 5 } else { moss + hanging == 0 || [&MIXED_FOREST, &KEYAKI_WOOD].iter().any(|w| std::ptr::eq(*w, wood)) }, "{} : {moss} haigoke, {hanging} pendantes", wood.name);
            let littered = [&MIXED_FOREST, &KEYAKI_WOOD, &KAEDE_WOOD].iter().any(|w| std::ptr::eq(*w, wood));
            assert!(!littered || litter > 5, "{} : {litter} litieres", wood.name);
            if std::ptr::eq(wood, &MATSU_SAVANNA) || std::ptr::eq(wood, &KUSU_JUNGLE) {
                assert_eq!(litter, 0, "{}", wood.name);
            }
            // Les champignons de surface : a l'ombre, sur un bloc plein, au-dessus de la mer ; nombreux dans les
            // vieilles forets de sugi.
            let mut shrooms = 0;
            for ch in &chunks {
                for i in 0..ch.b.len() {
                    let y = i / 256;
                    if matches!(ch.b[i], SHIITAKE | BENITENGU) && y as i32 > SEA {
                        let (lx, lz) = (i % 16, i / 16 % 16);
                        assert!(opaque(ch.b[i - 256]) && (y + 1..H).any(|k| ch.get(lx, k, lz) != AIR), "{}", wood.name);
                        shrooms += 1;
                    }
                }
            }
            if std::ptr::eq(wood, &OLD_SUGI_FOREST) {
                assert!(shrooms > 5, "{} : {shrooms} champignons", wood.name);
            }
            for c in &chunks {
                for i in 0..c.b.len() {
                    if c.b[i] == OCHIBA {
                        assert!(opaque(c.b[i - 16 * 16]) && c.m[i] >> 2 < 4 && c.m[i] & 3 < 3, "{}", c.b[i - 256]);
                    }
                }
            }
            // La savane est clairsemee : un arbre par chunk a peine.
            let few = if wood.tries < 100 { 4 } else { 30 };
            assert!(logs >= few && leaves >= few * 4, "{} : {logs} buches, {leaves} feuilles", wood.name);
        }
        // Les champignons geants du bois sombre : un pied debout, son chapeau au-dessus.
        let (x, z) = spot(&KEYAKI_WOOD).unwrap();
        for red in [false, true] {
            let kind = if red { tr::HUGE_BENITENGU } else { tr::HUGE_SHIITAKE };
            let (tx, tz, h) = (0..300).flat_map(|d| (-d..=d).flat_map(move |i| [(i, -d), (i, d), (-d, i), (d, i)])).find_map(|(i, j)| tree_at(SEED, x + i, z + j).filter(|t| t.1 == kind).map(|t| (x + i, z + j, t.0))).expect("un champignon geant");
            let c = surface(SEED, tx.div_euclid(16), tz.div_euclid(16));
            let (lx, lz) = (tx.rem_euclid(16) as usize, tz.rem_euclid(16) as usize);
            let stem = (h as usize + 1..).take_while(|y| c.get(lx, *y, lz) == KINOKO_E).count();
            assert!(stem >= 4, "pied de {stem} en {tx}, {tz}");
            let cap = if red { ONI_BENITENGU } else { ONI_SHIITAKE };
            assert_eq!(c.get(lx, h as usize + 1 + stem, lz), cap);
        }
        // Les geants des vieilles forets, et les trois couleurs de l'erabliere.
        let (x, z) = spot(&OLD_SUGI_FOREST).unwrap();
        assert!((-40..40).any(|d| (-40..40).any(|e| tree_at(SEED, x + d, z + e).is_some_and(|t| t.1 == tr::GIANT_SUGI))));
        let (x, z) = spot(&KAEDE_WOOD).unwrap();
        for leaf in [MAPLE_LEAVES, w::KAEDE_ORANGE, w::KAEDE_GOLD] {
            let n: usize = (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))).map(|(dx, dz)| count(&surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz), leaf)).sum();
            assert!(n > 20, "feuillage {leaf} de l'erabliere : {n}");
        }
        // Des saru-no-koshikake au flanc de ses kaede, tournes vers leur tronc.
        let mut shelves = 0;
        for (dx, dz) in (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))) {
            let c = surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz);
            for (lx, y, lz) in (1..15usize).flat_map(|lx| (1..15usize).flat_map(move |lz| (1..H).map(move |y| (lx, y, lz)))) {
                if c.get(lx, y, lz) == SARU {
                    shelves += 1;
                    let d = crate::signal::DIRS4[crate::saru::dir(c.m[idx(lx, y, lz)]) as usize];
                    let back = c.get((lx as i32 + d[0]) as usize, y, (lz as i32 + d[2]) as usize);
                    assert!(crate::woods::log_forms(crate::woods::KAEDE).contains(&back), "{back} derriere une console");
                }
            }
        }
        assert!(shelves > 3, "{shelves} saru-no-koshikake dans l'erabliere");
        // Rien ne pousse dans les dunes, ni sous le houppier d'un voisin.
        assert!(wood(SEED, 0, 0, Biome::Desert).is_none() && wood(SEED, 0, 0, Biome::Volcano).is_none());
        let (x, z) = spot(&SAKURA_GROVE).unwrap();
        let sakura = |tx: i32, tz: i32| wood(SEED, tx, tz, column(SEED, tx, tz).1).is_some_and(|w| w.name == SAKURA_GROVE.name) && tree_at(SEED, tx, tz).is_some();
        let trees: Vec<(i32, i32)> = (-48..48).flat_map(|dz| (-48..48).map(move |dx| (x + dx, z + dz))).filter(|&(tx, tz)| sakura(tx, tz)).collect();
        assert!(trees.len() > 10, "{} sakura", trees.len());
        for (i, a) in trees.iter().enumerate() {
            for b in &trees[i + 1..] {
                assert!((a.0 - b.0).abs().max((a.1 - b.1).abs()) > tr::crown(tr::SAKURA), "deux sakura trop pres : {a:?} et {b:?}");
            }
        }
    }

    /// Le feuillage du chunk (cx, cz), une fois ses voisins engendres : (buches des neuf chunks, buches couchees,
    /// feuilles du chunk, feuilles du chunk a plus de six cases de toute buche, de feuille en feuille).
    fn foliage_of(cx: i32, cz: i32) -> (u32, u32, u32, u32) {
        use crate::woods as w;
        use std::collections::{HashSet, VecDeque};
        let chunks: Vec<Chunk> = (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz))).map(|(dx, dz)| surface(SEED, cx + dx, cz + dz)).collect();
        let at = |p: [i32; 3]| -> (B, u8) {
            let (dx, dz) = (p[0].div_euclid(16) - cx + 1, p[2].div_euclid(16) - cz + 1);
            if !(0..3).contains(&dx) || !(0..3).contains(&dz) || !(0..H as i32).contains(&p[1]) {
                return (AIR, 0);
            }
            let c = &chunks[(dz * 3 + dx) as usize];
            let i = idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            (c.b[i], c.m[i])
        };
        let mut held: HashSet<[i32; 3]> = HashSet::new();
        let mut queue = VecDeque::new();
        let (mut logs, mut lying) = (0, 0);
        for y in SEA - 4..H as i32 {
            for pz in (cz - 1) * 16..(cz + 2) * 16 {
                for px in (cx - 1) * 16..(cx + 2) * 16 {
                    let (b, m) = at([px, y, pz]);
                    if w::is_log(b) {
                        queue.push_back(([px, y, pz], 0u8));
                        logs += 1;
                        lying += (m != 0) as u32;
                        assert!(m <= w::AXIS_Z, "axe {m}");
                    }
                }
            }
        }
        while let Some((p, d)) = queue.pop_front() {
            for n in crate::signal::DIRS6 {
                let q = [p[0] + n[0], p[1] + n[1], p[2] + n[2]];
                if d < w::LEAF_REACH && w::is_leaves(at(q).0) && held.insert(q) {
                    queue.push_back((q, d + 1));
                }
            }
        }
        let (mut leaves, mut lost) = (0, 0);
        for y in SEA - 4..H as i32 {
            for pz in cz * 16..cz * 16 + 16 {
                for px in cx * 16..cx * 16 + 16 {
                    let (b, m) = at([px, y, pz]);
                    if w::is_leaves(b) {
                        assert_eq!(m, w::LEAF_WILD, "un feuillage sauvage");
                        leaves += 1;
                        lost += !held.contains(&[px, y, pz]) as u32;
                    }
                }
            }
        }
        (logs, lying, leaves, lost)
    }

    /// Le feuillage qui ne tient a aucun tronc, bois par bois, sur des chunks pris au hasard (terrain en pente,
    /// lisieres, rivages) : `cargo test --release -p shared -- --ignored loose_leaves --nocapture`.
    #[test]
    #[ignore]
    fn loose_leaves() {
        use std::collections::BTreeMap;
        let mut by: BTreeMap<&str, (u32, u32, u32)> = BTreeMap::new();
        for k in 0..6000 {
            let (cx, cz) = ((hash(k, 1, 0, 99u32) % 600) as i32 - 300, (hash(k, 2, 0, 99u32) % 600) as i32 - 300);
            let (h, biome) = column(SEED, cx * 16 + 8, cz * 16 + 8);
            let Some(w) = wood(SEED, cx * 16 + 8, cz * 16 + 8, biome) else { continue };
            let e = by.entry(w.name).or_default();
            if (h <= SEA + 1 && biome != Biome::Swamp) || e.0 >= 60 {
                continue;
            }
            let (_, _, leaves, lost) = foliage_of(cx, cz);
            *e = (e.0 + 1, e.1 + leaves, e.2 + lost);
            if lost > 0 && w.name != HIRUGI_MANGROVE.name {
                println!("  {} : chunk {cx}, {cz} : {lost} feuilles sur {leaves}", w.name);
            }
        }
        for (name, (chunks, leaves, lost)) in by {
            println!("{name} : {chunks} chunks, {leaves} feuilles, {lost} perdues");
        }
    }

    /// D6f : chaque biome a ses herbes, par touffes (les `patch_*` de Minecraft).
    #[test]
    fn each_biome_grows_its_grasses() {
        let near = |x: i32, z: i32, r: i32| -> Vec<Chunk> { (-r..=r).flat_map(|dz| (-r..=r).map(move |dx| (dx, dz))).map(|(dx, dz)| surface(SEED, x.div_euclid(16) + dx, z.div_euclid(16) + dz)).collect() };
        let n = |chunks: &[Chunk], b: B| chunks.iter().map(|c| count(c, b)).sum::<usize>();
        let biome_spot = |want: Biome| (0..1500).flat_map(|r| (-r..=r).flat_map(move |i| [(i, -r), (i, r), (-r, i), (r, i)])).map(|(i, j)| (i * 16 + 8, j * 16 + 8)).find(|&(x, z)| [(0, 0), (16, 16), (-16, -16), (16, -16), (-16, 16)].iter().all(|(dx, dz)| column(SEED, x + dx, z + dz).1 == want) && column(SEED, x, z).0 > SEA - 3).expect("un coin du biome");
        let mut report = Vec::new();
        for (name, (x, z)) in [("sugi", spot(&OLD_SUGI_FOREST).unwrap()), ("sakura", spot(&SAKURA_GROVE).unwrap()), ("savane", spot(&MATSU_SAVANNA).unwrap()), ("dunes", biome_spot(Biome::Desert)), ("marais", biome_spot(Biome::Swamp)), ("bambous", biome_spot(Biome::Bamboo))] {
            let c = near(x, z, 2);
            let counts: Vec<usize> = [TALLGRASS, WARABI, KAYA, ZENMAI, KAREKI, SASA, KARESHIBA, KARE_SUSUKI, HOTARUBUKURO].iter().map(|b| n(&c, *b)).collect();
            report.push((name, counts.clone()));
            // Chaque plante de deux blocs est entiere.
            for ch in &c {
                for i in 0..ch.b.len() {
                    if crate::kusa::double(ch.b[i]) && ch.m[i] & crate::flowers::UPPER == 0 {
                        assert_eq!(ch.b[i + 16 * 16], ch.b[i], "{name} : plante de deux blocs sans sa moitie haute");
                    }
                }
            }
        }
        let get = |name: &str| report.iter().find(|r| r.0 == name).unwrap().1.clone();
        let (sugi, sakura, savane, dunes, marais, bambous) = (get("sugi"), get("sakura"), get("savane"), get("dunes"), get("marais"), get("bambous"));
        // Les touffes debordent d'un biome sur l'autre : on ne compte que ce que chacun apporte.
        assert!(sugi[1] > sugi[0] && sugi[3] > 0 && sugi[4] > 0, "{report:?}");
        assert!(sakura[0] > 20 && sakura[5] > 0, "{report:?}");
        assert!(savane[2] > 0 && savane[0] > 50, "{report:?}");
        assert!(dunes[4] > 0 && dunes[6] + dunes[7] > 0, "{report:?}");
        assert!(marais[0] > 0 && marais[8] > 0, "{report:?}");
        assert!(bambous[0] > bambous[1] && bambous[1] > 0, "{report:?}");
        println!("{report:?}");
    }

    /// D6a : un arbre est entier d'un chunk a l'autre, et son feuillage tient : chaque feuille est a six cases au
    /// plus d'une buche, de feuille en feuille. Les buches gardent leur axe, le sol devient de la terre sous le tronc.
    #[test]
    fn trees_are_whole_and_their_leaves_hold() {
        use crate::woods as w;
        for wood in [&SAKURA_GROVE, &MIXED_FOREST, &KEYAKI_WOOD, &OLD_SUGI_FOREST, &OLD_SLIM_FOREST, &KAEDE_WOOD, &MATSU_SAVANNA, &HIRUGI_MANGROVE, &KUSU_JUNGLE, &MARSH] {
            let (x, z) = spot(wood).unwrap_or_else(|| panic!("aucun coin de {}", wood.name));
            // Au pied d'un arbre de ce bois qui a pousse (la savane est clairsemee ; le hirugi ne pousse que si ses
            // racines trouvent le fond).
            let grows = |tx: i32, tz: i32| tree_at(SEED, tx, tz).is_some_and(|(h, kind, _)| grow(SEED, tx, tz, h, kind, &Grounds::new(SEED, tx.div_euclid(16) * 16, tz.div_euclid(16) * 16)).is_some());
            let (x, z) = (0..40).flat_map(|d| (-d..=d).flat_map(move |i| [(i, -d), (i, d), (-d, i), (d, i)])).map(|(i, j)| (x + i, z + j)).find(|&(tx, tz)| grows(tx, tz)).expect("un arbre");
            let (cx, cz) = (x.div_euclid(16), z.div_euclid(16));
            let (logs, lying, leaves, lost) = foliage_of(cx, cz);
            assert!(logs > 0 && leaves > 0, "{} : {logs} buches, {leaves} feuilles", wood.name);
            // Le hirugi seme son feuillage au hasard autour de ses branches : quelques feuilles restent isolees,
            // et tomberont, comme celles du paletuvier de Minecraft. Partout ailleurs, tout tient.
            let loose = if wood.name == HIRUGI_MANGROVE.name { leaves / 50 } else { 0 };
            assert!(lost <= loose, "{} : {lost} feuilles sur {leaves} loin de toute buche", wood.name);
            if matches!(wood.name, "Bois de sakura" | "Érablière") {
                assert!(lying > 0, "{} : des buches couchees", wood.name);
            }
            // Sous chaque tronc qui touche le sol, de la terre (nebari sous l'arbre-satsuki).
            let chunks = around(x, z);
            let at = |p: [i32; 3]| -> B {
                let (dx, dz) = (p[0].div_euclid(16) - cx + 1, p[2].div_euclid(16) - cz + 1);
                chunks[(dz * 3 + dx) as usize].get(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize)
            };
            for dz in -16..32 {
                for dx in -16..32 {
                    let (tx, tz) = (cx * 16 + dx, cz * 16 + dz);
                    if let Some((h, kind, _)) = tree_at(SEED, tx, tz) {
                        if !matches!(kind, tr::HIRUGI | tr::TALL_HIRUGI) && w::is_log(at([tx, h + 1, tz])) {
                            assert!(crate::blocks::is_dirt(at([tx, h, tz])) && !matches!(at([tx, h, tz]), GRASS | SNOW | KINSHI), "sous l'arbre {kind} en {tx}, {tz} : {}", at([tx, h, tz]));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn oceans_grow_kombu() {
        let seed = Seed::v1(7);
        let mut found = 0;
        'search: for r in 0..60 {
            for (cx, cz) in [(r, 0), (0, r), (-r, 0), (0, -r), (r, r), (-r, -r)] {
                if column(seed, cx * 16 + 8, cz * 16 + 8).0 + 6 < SEA {
                    let c = generate(0, seed, cx, cz);
                    found += (0..c.b.len()).filter(|&i| crate::blocks::is_kelp(c.b[i], c.m[i])).count();
                    if found > 0 {
                        break 'search;
                    }
                }
            }
        }
        assert!(found > 0, "du kombu au fond des mers");
    }

    /// D15a : des recifs de corail sango dans les mers chaudes ; leurs coraux et eventails dans des sources d'eau,
    /// chacun sur son appui.
    #[test]
    fn warm_seas_grow_sango_reefs() {
        let seed = Seed::v1(7);
        let (mut blocks, mut wet) = (0, 0);
        'search: for cz in -40..40 {
            for cx in -40..40 {
                let (h, biome) = column(seed, cx * 16 + 8, cz * 16 + 8);
                if reef(seed, cx * 16 + 8, cz * 16 + 8, h, biome).is_none() {
                    continue;
                }
                let c = generate(0, seed, cx, cz);
                for i in 0..c.b.len() {
                    if crate::sango::is(c.b[i]) {
                        blocks += 1;
                    }
                    if let Some(k) = crate::sango::of(c.b[i], c.m[i]).filter(|k| k.wet) {
                        assert!(!k.dead);
                        wet += 1;
                    }
                }
                if blocks > 20 && wet > 5 {
                    break 'search;
                }
            }
        }
        assert!(blocks > 20 && wet > 5, "des recifs : {blocks} blocs, {wet} coraux dans l'eau");
    }

    /// D5f : l'argile nendo, en disques de 2 ou 3 de rayon sous l'eau peu profonde ; jamais a l'air, jamais au fond
    /// des mers ; un disque a cheval sur deux chunks se retrouve des deux cotes.
    #[test]
    fn clay_disks_lie_under_shallow_water() {
        let seed = Seed::v1(7);
        let (mut clay, mut chunks, mut split) = (0usize, 0usize, 0usize);
        for cz in -14..14 {
            for cx in -14..14 {
                // Seuls les chunks ou l'eau passe peuvent en porter.
                if !(0..4).any(|k| column(seed, cx * 16 + 2 + (k % 2) * 12, cz * 16 + 2 + (k / 2) * 12).0 < SEA) {
                    continue;
                }
                let c = generate(0, seed, cx, cz);
                let mut here = 0;
                for lz in 0..16usize {
                    for lx in 0..16usize {
                        for y in 1..H - 1 {
                            // L'argile des grottes moussues, plus bas, est celle des mares (lush_caves_clay).
                            if c.get(lx, y, lz) != NENDO || (y as i32) <= SEA - 7 {
                                continue;
                            }
                            here += 1;
                            assert!((y as i32) < SEA, "argile a {y}");
                            // Au bord d'un disque, un fond plus haut que lui garde son sable par-dessus l'argile.
                            // (Ou un recif de corail sango, dans les mers chaudes.)
                            assert!(matches!(c.get(lx, y + 1, lz), WATER | NENDO | SAND | DIRT) || crate::sango::is(c.get(lx, y + 1, lz)), "au-dessus de l'argile : {}", c.get(lx, y + 1, lz));
                            if lx == 0 || lz == 0 || lx == 15 || lz == 15 {
                                split += 1;
                            }
                        }
                    }
                }
                // Un disque de 3 de rayon couvre 29 colonnes, sur trois blocs au plus ; un chunk voit au plus les
                // disques de ses voisins.
                assert!(here <= 9 * 29 * 3);
                clay += here;
                chunks += (here > 0) as usize;
            }
        }
        assert!(chunks >= 6 && clay >= 60, "de l'argile sous l'eau : {clay} blocs dans {chunks} chunks");
        assert!(split > 0, "des disques debordent d'un chunk");
        // Un disque coupe par un bord continue dans le chunk voisin.
        let mut joined = false;
        'search: for cz in -14..14 {
            for cx in -14..14 {
                let a = generate(0, seed, cx, cz);
                for lz in 0..16usize {
                    for y in (SEA - 6) as usize..SEA as usize {
                        if a.get(15, y, lz) == NENDO {
                            let b = generate(0, seed, cx + 1, cz);
                            if b.get(0, y, lz) == NENDO {
                                joined = true;
                                break 'search;
                            }
                        }
                    }
                }
            }
        }
        assert!(joined, "un disque passe d'un chunk a l'autre");
        // Ni l'Abime ni le Zenith n'en ont.
        assert!([ABYSS, ZENITH].iter().all(|dim| count(&generate(*dim, seed, 3, 3), NENDO) == 0));
    }

    /// Les fleurs naissent par touffes, celles de leur biome : la plaine (tanpopo surtout), l'erabliere (la foret de
    /// fleurs, toutes melees), le marais (kakitsubata) ; une touffe qui deborde d'un chunk se retrouve dans son voisin.
    #[test]
    fn suika_grows_in_patches_in_the_bamboo_lands() {
        // Un chunk sur six de la bambouseraie tire une touffe de suika : toujours sur l'herbe, dans l'air libre.
        let mut found = 0;
        let spots = (-150..150).flat_map(|i| (-150..150).map(move |j| (i, j))).filter(|(cx, cz)| column(SEED, cx * 16 + 8, cz * 16 + 8).1 == Biome::Bamboo).take(60);
        for (cx, cz) in spots {
            let c = surface(SEED, cx, cz);
            for (lx, y, lz) in (0..16).flat_map(|x| (1..H).flat_map(move |y| (0..16).map(move |z| (x, y, z)))) {
                let b = c.get(lx, y, lz);
                if matches!(b, SUIKA | KABOCHA | KOKEMOMO) {
                    assert_eq!(c.get(lx, y - 1, lz), GRASS);
                    found += (b == SUIKA) as usize;
                }
            }
        }
        assert!(found > 20, "{found} suika");
        // Dans les forets de sugi, des buissons de kokemomo murs.
        let mut bushes = 0;
        let spots = (-150..150).flat_map(|i| (-150..150).map(move |j| (i, j))).filter(|(cx, cz)| {
            let (x, z) = (cx * 16 + 8, cz * 16 + 8);
            let b = column(SEED, x, z).1;
            wood(SEED, x, z, b).is_some_and(|w| std::ptr::eq(w, &SUGI_FOREST))
        });
        for (cx, cz) in spots.take(80) {
            let c = surface(SEED, cx, cz);
            for (lx, y, lz) in (0..16).flat_map(|x| (1..H).flat_map(move |y| (0..16).map(move |z| (x, y, z)))) {
                if c.get(lx, y, lz) == KOKEMOMO {
                    assert!(c.get(lx, y - 1, lz) == GRASS && c.m[idx(lx, y, lz)] == 3);
                    bushes += 1;
                }
            }
        }
        assert!(bushes > 20, "{bushes} buissons");
    }

    #[test]
    fn flowers_grow_in_patches_of_their_biome() {
        use crate::flowers::{self, KAKITSUBATA, TANPOPO};
        let flowers_in = |biome: Biome, chunks: usize| -> std::collections::HashMap<B, usize> {
            let mut seen = std::collections::HashMap::new();
            let spots = (-120..120).flat_map(|i| (-120..120).map(move |j| (i, j))).filter(|(cx, cz)| column(SEED, cx * 16 + 8, cz * 16 + 8).1 == biome).take(chunks);
            for (cx, cz) in spots {
                let c = surface(SEED, cx, cz);
                for (lx, y, lz) in (0..16).flat_map(|x| (1..H).flat_map(move |y| (0..16).map(move |z| (x, y, z)))) {
                    let b = c.get(lx, y, lz);
                    if flowers::small(b) {
                        assert!(items::support_ok(b, c.get(lx, y - 1, lz)), "une fleur sur {}", c.get(lx, y - 1, lz));
                        *seen.entry(b).or_insert(0) += 1;
                    }
                }
            }
            seen
        };
        let plains = flowers_in(Biome::Plains, 120);
        assert!(plains.get(&TANPOPO).copied().unwrap_or(0) > 20, "{plains:?}");
        assert!(!plains.contains_key(&KAKITSUBATA));
        let maple = flowers_in(Biome::Maple, 40);
        assert!(maple.len() >= 5, "la foret de fleurs les mele : {maple:?}");
        let swamp = flowers_in(Biome::Swamp, 150);
        // Au bord du marais, des touffes voisines debordent : la kakitsubata reste la fleur du marais.
        let irises = swamp.get(&KAKITSUBATA).copied().unwrap_or(0);
        assert!(irises > 10 && irises * 2 > swamp.values().sum::<usize>(), "{swamp:?}");
        // Dans les dunes, seulement ce qui deborde des herbes voisines.
        let desert: usize = flowers_in(Biome::Desert, 120).values().sum();
        assert!(desert * 4 < plains.values().sum::<usize>(), "{desert} fleurs dans les dunes");
        // Les cerisiers se couvrent de petales ; l'erabliere a aussi ses grandes fleurs, la plaine ses himawari la ou
        // elle est plaine aux tournesols : toujours entieres, le haut sur le bas.
        let count = |biome: Biome, chunks: usize, what: fn(B) -> bool| -> usize {
            let mut n = 0;
            for (cx, cz) in (-200..200).flat_map(|i| (-200..200).map(move |j| (i, j))).filter(|(cx, cz)| column(SEED, cx * 16 + 8, cz * 16 + 8).1 == biome).take(chunks) {
                let c = surface(SEED, cx, cz);
                for (lx, y, lz) in (0..16).flat_map(|x| (1..H - 1).flat_map(move |y| (0..16).map(move |z| (x, y, z)))) {
                    let (b, m) = (c.get(lx, y, lz), c.m[idx(lx, y, lz)]);
                    if flowers::tall(b) && m & flowers::UPPER == 0 {
                        assert_eq!((c.get(lx, y + 1, lz), c.m[idx(lx, y + 1, lz)]), (b, flowers::UPPER), "une grande fleur entiere");
                    }
                    n += (what(b) && m & flowers::UPPER == 0) as usize;
                }
            }
            n
        };
        assert!(count(Biome::Forest, 20, flowers::petals) > 100, "des petales sous les cerisiers");
        assert!(count(Biome::Maple, 120, flowers::tall) > 0, "des grandes fleurs dans l'erabliere");
        assert!(count(Biome::Plains, 400, |b| b == flowers::HIMAWARI) > 0, "des himawari dans la plaine");
        // Les touffes enjambent les bords des chunks : les colonnes du bord ont leurs fleurs comme les autres.
        let (mut rim, mut inner) = (0, 0);
        for (cx, cz) in (-120..120).flat_map(|i| (-120..120).map(move |j| (i, j))).filter(|(cx, cz)| column(SEED, cx * 16 + 8, cz * 16 + 8).1 == Biome::Maple).take(40) {
            let c = surface(SEED, cx, cz);
            for (lx, y, lz) in (0..16).flat_map(|x| (1..H).flat_map(move |y| (0..16).map(move |z| (x, y, z)))) {
                if flowers::small(c.get(lx, y, lz)) {
                    if lx == 0 || lx == 15 || lz == 0 || lz == 15 {
                        rim += 1;
                    } else {
                        inner += 1;
                    }
                }
            }
        }
        // 60 colonnes de bord pour 196 dedans.
        assert!(rim * 196 * 2 > inner * 60, "{rim} au bord, {inner} dedans");
    }

    /// G82 : l'erabliere de la generation 4 suit la foret tachetee de Minecraft : les poids de ses arbres, ses
    /// peupliers couches (de deux a cinq buches, des consoles a leurs flancs), ses shiitake, sa jonchee de une a
    /// quatre feuilles, et ses teintes.
    #[test]
    fn dappled_forest_like_minecraft() {
        let seed = Seed::new(20251, 4);
        let maple = |x: i32, z: i32| natural_pays(seed, x, z) == Pays::DappledForest;
        let (x, z) = (0..300)
            .flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)]))
            .map(|(i, j)| (i * 64 + 8, j * 64 + 8))
            .find(|&(x, z)| column(seed, x, z).0 > seed.sea() && [(0, 0), (32, 32), (-32, -32), (32, -32), (-32, 32)].iter().all(|(dx, dz)| maple(x + dx, z + dz)))
            .expect("une erabliere");
        assert!(wood(seed, x, z, column(seed, x, z).1).is_some_and(|w| std::ptr::eq(w, &KAEDE_WOOD4)));
        // Les poids de trees_dappled_forest, sur les essais de la generation 4.
        let mut tally: std::collections::HashMap<tr::Forme, usize> = std::collections::HashMap::new();
        for dz in -128..128 {
            for dx in -128..128 {
                if let Some((_, kind, w, _)) = sprout(seed, x + dx, z + dz) {
                    if std::ptr::eq(w, &KAEDE_WOOD4) {
                        *tally.entry(kind).or_default() += 1;
                    }
                }
            }
        }
        let total: usize = tally.values().sum();
        assert!(total > 300, "{total} essais");
        let share = |k: tr::Forme| *tally.get(&k).unwrap_or(&0) as f64 / total as f64;
        for (k, w) in [(tr::KAEDE, 200.0), (tr::KAEDE_ORANGE, 240.0), (tr::KAEDE_GOLD, 90.0), (FALLEN_KAEDE, 120.0)] {
            assert!((share(k) - w / 677.0).abs() < 0.05, "{k} : {:.3} au lieu de {:.3}", share(k), w / 677.0);
        }
        // Dans les chunks : des peupliers couches, des consoles, des shiitake, des jonchees de quatre feuilles.
        let log = crate::woods::log(crate::woods::KAEDE);
        let (mut lying, mut shelves, mut shiitake, mut four, mut longest) = (0, 0, 0, 0, 0);
        for (dx, dz) in (-2..=2).flat_map(|dz| (-2..=2).map(move |dx| (dx, dz))) {
            let c = generate(SURFACE, seed, x.div_euclid(16) + dx, z.div_euclid(16) + dz);
            for y in 1..H {
                for lz in 0..16 {
                    let mut run = 0;
                    for lx in 0..16 {
                        let (b, m) = (c.get(lx, y, lz), c.m[idx(lx, y, lz)]);
                        lying += (b == log && m != 0) as usize;
                        shelves += (b == SARU) as usize;
                        shiitake += (b == SHIITAKE) as usize;
                        four += (b == OCHIBA && m & 3 == 3) as usize;
                        run = if b == log && m == crate::woods::AXIS_X { run + 1 } else { 0 };
                        longest = longest.max(run);
                    }
                }
            }
        }
        assert!(lying > 5 && shelves > 3 && shiitake > 3 && four > 5, "{lying} buches couchees, {shelves} consoles, {shiitake} shiitake, {four} jonchees de quatre");
        assert!(longest <= 5, "un tronc couche de {longest}");
        // Les teintes de la foret tachetee.
        assert_eq!((Pays::DappledForest.grass_color(), Pays::DappledForest.foliage_color()), ([0xdf, 0x68, 0x27], [0xe6, 0x8e, 0x30]));
    }
}

/// Le decor des grottes : mousse et mousse lumineuse, ou stalactites et stalagmites ; en generation 2, selon le
/// paysage souterrain de chaque case (voir `cave_kind`), avec Kurayami et les grottes d'iō. En generation 4, a l'etape
/// VEGETAL_DECORATION (G89) ; les grandes concretions et les sombres profondeurs ont leurs propres etapes.
fn cave_decor(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let (x0, z0) = (cx * 16, cz * 16);
    for lz in 0..16usize {
        for lx in 0..16usize {
            let (x, z) = (x0 + lx as i32, z0 + lz as i32);
            let column_kind = cavern(seed, x, z);
            let cl = seed.deep().then(|| crate::chikei::climate(seed, x, z));
            // G14 : en generation 3, la profondeur se compte sous la surface preliminaire (voir `cavern_at`).
            let ground = match &cl {
                Some(cl) if seed.mc() => crate::chikei::preliminary(&crate::chikei::shape_of(seed, cl)),
                _ => hs[lz][lx],
            };
            let top = if seed.deep() { hs[lz][lx] - 6 } else { (hs[lz][lx] - 6).clamp(5, 126) };
            for y in 5..top.max(5) as usize {
                if c.get(lx, y, lz) != AIR {
                    continue;
                }
                let kind = match &cl {
                    Some(cl) => cave_kind(cl, (ground - y as i32) as f32 / 128.0),
                    None => column_kind,
                };
                let rock = |b: B| b == STONE || b == SLATE;
                let (below, above) = (c.get(lx, y - 1, lz), c.get(lx, y + 1, lz));
                let r = hash(x, y as i32, z, seed.wrapping_add(33));
                match kind {
                    // G62 : en generation 4, les plaques de Minecraft (`lush_patches`) ; ici, la mousse lumineuse.
                    Cavern::Mossy if seed.gen() >= 4 => {
                        if rock(above) && r % 70 == 0 {
                            c.set(lx, y + 1, lz, GLOW_MOSS);
                        }
                    }
                    Cavern::Mossy if rock(below) && clay_patch(seed, x, z) > 0.0 => {
                        // Les tapis d'argile (lush_caves_clay) : trois cases d'argile sous le sol ; au coeur, une
                        // mare (une case d'eau sur l'argile, ses bords pleins) ; des fuki et des akita-buki y poussent
                        // (une fois sur vingt sur l'argile, une sur dix dans la mare).
                        for k in 1..=3 {
                            if y > k && rock(c.get(lx, y - k, lz)) {
                                c.set(lx, y - k, lz, NENDO);
                            }
                        }
                        let walled = |c: &Chunk| {
                            (1..15).contains(&lx) && (1..15).contains(&lz) && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().all(|(dx, dz)| c.get((lx as i32 + dx) as usize, y - 1, (lz as i32 + dz) as usize) != AIR)
                        };
                        let pool = clay_patch(seed, x, z) > 0.4 && walled(&c);
                        if pool {
                            c.set(lx, y - 1, lz, WATER);
                        }
                        let base = if pool { y - 1 } else { y };
                        if (r >> 12) % 100 < if pool { 10 } else { 5 } {
                            dripleaf(c, lx, base, lz, r >> 20);
                        }
                    }
                    Cavern::Mossy => {
                        // Sur la mousse, sept fois sur dix, ce qui y pousse (moss_vegetation, 96 fois sur 120) : un
                        // satsuki en fleurs 4 fois sur 96, un satsuki 7 fois, un tapis de mousse 25 fois, des herbes
                        // 50 fois, des hautes herbes 10 fois.
                        if rock(below) && r % 10 < 7 {
                            c.set(lx, y - 1, lz, MOSS);
                            match (r >> 12) % 120 {
                                0..4 => c.set(lx, y, lz, SATSUKI_HANA),
                                4..11 => c.set(lx, y, lz, SATSUKI),
                                11..36 => c.set(lx, y, lz, MOSS_CARPET),
                                36..86 => c.set(lx, y, lz, TALLGRASS),
                                86..96 if c.get(lx, y + 1, lz) == AIR => {
                                    c.set(lx, y, lz, KAYA);
                                    set_m(c, lx, y + 1, lz, KAYA, crate::flowers::UPPER);
                                }
                                _ => {}
                            }
                        }
                        if rock(above) && (r >> 8) % 9 == 0 {
                            c.set(lx, y + 1, lz, GLOW_MOSS);
                        }
                    }
                    // La roche de shōnyū en larges plaques au plafond et au sol ; des concretions d'une a quatre cases,
                    // qui s'affinent jusqu'a leur pointe (dripstone_cluster, pointed_dripstone).
                    Cavern::Dripstone => {
                        use crate::shonyu::{column as taper, meta as dmeta, SHONYU};
                        let patch = noise2(x as f64 * 0.13, z as f64 * 0.13, seed.wrapping_add(77)) > -0.15;
                        if rock(above) {
                            if patch {
                                c.set(lx, y + 1, lz, SHONYU);
                            }
                            if (r >> 8) % 5 == 0 {
                                let want = 1 + (r >> 16) as usize % 4;
                                let n = (0..want).take_while(|k| y > 5 + k && c.get(lx, y - k, lz) == AIR && c.get(lx, y - k - 1, lz) == AIR).count().max(1);
                                for (k, th) in taper(n).into_iter().enumerate() {
                                    set_m(c, lx, y - k, lz, STALACTITE, dmeta(true, th));
                                }
                            }
                        } else if rock(below) {
                            if patch {
                                c.set(lx, y - 1, lz, SHONYU);
                            }
                            if r % 7 == 0 {
                                let want = 1 + (r >> 18) as usize % 3;
                                let n = (0..want).take_while(|k| y + k + 2 < H && c.get(lx, y + k, lz) == AIR && c.get(lx, y + k + 1, lz) == AIR).count().max(1);
                                for (k, th) in taper(n).into_iter().enumerate() {
                                    set_m(c, lx, y + k, lz, STALACTITE, dmeta(false, th));
                                }
                            }
                        }
                    }
                    // G72 : en generation 4, la sasayaki-goke de Minecraft, par charges (`deep_dark`).
                    Cavern::Kurayami if seed.gen() < 4 => kurayami_decor(c, seed, [lx, y, lz], [x, z], r),
                    Cavern::Kurayami => {}
                    Cavern::Io => io_decor(c, seed, [lx, y, lz], [x, z], r),
                    // Partout ailleurs, un peu de mousse lumineuse de loin en loin, et des champignons a l'ombre.
                    Cavern::Plain => {
                        if rock(above) && r % 70 == 0 {
                            c.set(lx, y + 1, lz, GLOW_MOSS);
                        } else if rock(below) && (r >> 6) % 230 == 0 {
                            c.set(lx, y, lz, if (r >> 4) & 1 == 0 { SHIITAKE } else { BENITENGU });
                        }
                    }
                }
            }
        }
    }

    if seed.gen() >= 4 {
        lush_patches(c, seed, cx, cz, true);
    }
    hozuki_columns(c, seed, cx, cz, hs);
    if seed.gen() >= 4 {
        lush_patches(c, seed, cx, cz, false);
    }
    hotaru_lichen(c, seed, cx, cz, hs);
    // G65 : en generation 4, les grandes concretions de Minecraft (`large_dripstones`).
    if seed.gen() < 4 && seed.deep() {
        big_dripstones(c, seed, cx, cz, hs);
    }
}
