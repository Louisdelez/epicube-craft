//! Monde cote serveur : chunks, conteneurs et sauvegarde sur disque.
use crate::disque;
use serde::{Deserialize, Serialize};
use shared::blocks;
use shared::chunk::{Chunk, H};
use shared::gen;
use shared::items::Slot;
use shared::physics::BlockSource;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::{mpsc, Mutex};

/// Les chunks demandes a la reserve de generation par un monde, et leur retour.
pub struct Generation {
    back: mpsc::Sender<((i32, i32), Prepared)>,
    done: Mutex<mpsc::Receiver<((i32, i32), Prepared)>>,
    /// Demandes en cours.
    pub asked: HashSet<(i32, i32)>,
    /// Demandes depassees : le chunk a ete charge sur place entre-temps (et peut-etre change, puis sauve) ; ce qui
    /// arrivera pour lui ne vaut plus.
    stale: HashSet<(i32, i32)>,
}

impl Default for Generation {
    fn default() -> Self {
        let (back, done) = mpsc::channel();
        Generation { back, done: Mutex::new(done), asked: HashSet::new(), stale: HashSet::new() }
    }
}

/// Un chunk prepare hors du fil du jeu (n° 120 et 138 de l'audit Horizon, comme les chargements d'Horizon) : lu du
/// disque et repare (`saved`), ou genere ; avec les cases qu'`ensure` doit examiner (`marks_of`).
pub struct Prepared {
    pub c: Chunk,
    saved: bool,
    marks: Vec<u32>,
}

/// Les blocs qu'`ensure` examine a l'arrivee d'un chunk (circuits, lieux, coffres a garnir, sources, blocs
/// accroches) : une table, quelle que soit la metadonnee (elle ne fait que restreindre).
fn worth_a_look(b: blocks::B) -> bool {
    static TABLE: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    shared::registre::rangee(&TABLE, b, |b| {
        b != blocks::AIR
            && ((shared::tokonoma::TOKONOMA..=shared::kakejiku::KAKEJIKU).contains(&b)
                || matches!(b, blocks::WATER | blocks::LAVA | blocks::CHEST | blocks::BED | blocks::YAKUEN | blocks::TARU | shared::haniwa::HANIWA)
                || blocks::is_signal(b)
                || poi_block(b))
    })
}

/// Les cases d'un chunk a examiner en arrivant (voir `worth_a_look`), dans l'ordre ; les tranches uniformes d'un
/// bloc sans interet passent d'un coup.
pub fn marks_of(c: &Chunk) -> Vec<u32> {
    let mut out = Vec::new();
    let mut at = 0u32;
    c.b.runs(|v, len| {
        if worth_a_look(v) {
            out.extend(at..at + len as u32);
        }
        at += len as u32;
    });
    out
}

/// Lit le chunk sauve (repare), ou le genere ; et le parcourt (voir `Prepared`).
fn prepare(path: Option<PathBuf>, dim: shared::terre::Terre, seed: gen::Seed, key: (i32, i32)) -> Prepared {
    let shift = if dim == shared::terre::JAPON { shared::chunk::LEGACY_SHIFT } else { 0 };
    let saved = path.and_then(|p| disque::lire(&p, |d| Chunk::decode(d).or_else(|| Chunk::decode_legacy(d, shift))).ok());
    let (c, saved) = match saved {
        Some(mut c) => {
            c.mend_doors();
            c.mend_beds();
            (c, true)
        }
        None => (gen::generate(dim, seed, key.0, key.1), false),
    };
    let marks = marks_of(&c);
    Prepared { c, saved, marks }
}

/// Fichier qui signale un monde deja au format de 384 blocs de haut.
const FORMAT_MARK: &str = "format384";
/// Le fichier qui garde la version de generation du monde (absent : un monde d'avant, de la premiere).
const GEN_MARK: &str = "generation";

pub struct SChunk {
    pub c: Chunk,
    pub modified: bool,
    /// Au moins aussi haut que le plus haut bloc non vide (pour les cartes ezu, voir `map_column`).
    pub top: i32,
}

/// La plus haute couche non vide d'un chunk.
fn top_of(c: &Chunk) -> i32 {
    (0..H).rev().find(|y| c.b.any_in(y * 256..y * 256 + 256, |b| b != blocks::AIR)).unwrap_or(0) as i32
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Furnace {
    pub input: Slot,
    pub fuel: Slot,
    pub output: Slot,
    pub burn: f64,
    pub burn_max: f64,
    pub cook: f64,
}

/// Animal ou vehicule conserve d'une session a l'autre.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct MobSave {
    #[serde(with = "shared::registre::court")]
    pub kind: shared::mobs::Espece,
    pub pos: [f64; 3],
    pub hp: f64,
    pub age: f64,
    /// Depuis VX70 : son orientation ; ce que porte un vehicule (son coffre, le charbon et la poussee du kikansha,
    /// la meche du daihachi a poudre, l'entonnoir arrete).
    pub yaw: f64,
    pub cargo: Vec<Slot>,
    pub fuel: i32,
    pub push: [f64; 2],
    pub fuse: Option<i32>,
    pub off: bool,
    /// Pour les compagnons et les montures : le compte de son maitre, assis ou non, son harnachement (selle,
    /// armure...), sa robe, la couleur de son collier, sa confiance, ses qualites (vie, vitesse, saut) et son nom.
    pub owner: Option<String>,
    pub sitting: bool,
    pub gear: Vec<Slot>,
    pub variant: u8,
    pub collar: u8,
    pub temper: i32,
    pub stats: [f64; 3],
    pub name: Option<String>,
    /// Depuis VX71 : sa laisse, s'il en porte une.
    pub leash: Option<LeashSave>,
    /// Depuis VX72 : la vie d'un villageois (son metier, ses offres, son poste, voir `village`), que garde aussi le
    /// tsukimono qu'il est devenu.
    pub folk: Option<crate::village::Folk>,
}

/// Une creature des mondes VX72 (avant les ragots des villageois).
#[derive(Deserialize)]
struct MobSaveV72 {
    #[serde(with = "shared::registre::court")]
    kind: shared::mobs::Espece,
    pos: [f64; 3],
    hp: f64,
    age: f64,
    yaw: f64,
    cargo: Vec<Slot>,
    fuel: i32,
    push: [f64; 2],
    fuse: Option<i32>,
    off: bool,
    owner: Option<String>,
    sitting: bool,
    gear: Vec<Slot>,
    variant: u8,
    collar: u8,
    temper: i32,
    stats: [f64; 3],
    name: Option<String>,
    leash: Option<LeashSave>,
    folk: Option<crate::village::FolkV72>,
}

impl From<MobSaveV72> for MobSave {
    fn from(m: MobSaveV72) -> MobSave {
        let folk = m.folk.map(crate::village::Folk::from);
        MobSave { kind: m.kind, pos: m.pos, hp: m.hp, age: m.age, yaw: m.yaw, cargo: m.cargo, fuel: m.fuel, push: m.push, fuse: m.fuse, off: m.off, owner: m.owner, sitting: m.sitting, gear: m.gear, variant: m.variant, collar: m.collar, temper: m.temper, stats: m.stats, name: m.name, leash: m.leash, folk }
    }
}

/// Une creature des mondes VX71 (avant les metiers des villageois).
#[derive(Deserialize)]
struct MobSaveV71 {
    #[serde(with = "shared::registre::court")]
    kind: shared::mobs::Espece,
    pos: [f64; 3],
    hp: f64,
    age: f64,
    yaw: f64,
    cargo: Vec<Slot>,
    fuel: i32,
    push: [f64; 2],
    fuse: Option<i32>,
    off: bool,
    owner: Option<String>,
    sitting: bool,
    gear: Vec<Slot>,
    variant: u8,
    collar: u8,
    temper: i32,
    stats: [f64; 3],
    name: Option<String>,
    leash: Option<LeashSave>,
}

impl From<MobSaveV71> for MobSave {
    fn from(m: MobSaveV71) -> MobSave {
        // Le villageois d'avant les metiers tenait son metier (0 a 4) dans son age : il le garde, comme s'il avait
        // deja commerce (voir `village::Folk::legacy`).
        let folk = (m.kind == shared::mobs::VILLAGER).then(|| crate::village::Folk::legacy(m.age));
        let age = if folk.is_some() { 0.0 } else { m.age };
        MobSave { kind: m.kind, pos: m.pos, hp: m.hp, age, yaw: m.yaw, cargo: m.cargo, fuel: m.fuel, push: m.push, fuse: m.fuse, off: m.off, owner: m.owner, sitting: m.sitting, gear: m.gear, variant: m.variant, collar: m.collar, temper: m.temper, stats: m.stats, name: m.name, leash: m.leash, folk }
    }
}

/// Ce qui tenait la laisse d'une creature enregistree (Leashable.LeashData : l'UUID de qui la tient, ou la position
/// de son noeud) : le noeud d'une palissade, une creature du meme monde (son rang parmi les creatures enregistrees),
/// ou le compte du joueur.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum LeashSave {
    Knot([i32; 3]),
    Mob(u32),
    Player(String),
}

/// Une creature des mondes VX70 (avant la laisse).
#[derive(Deserialize)]
struct MobSaveV70 {
    #[serde(with = "shared::registre::court")]
    kind: shared::mobs::Espece,
    pos: [f64; 3],
    hp: f64,
    age: f64,
    yaw: f64,
    cargo: Vec<Slot>,
    fuel: i32,
    push: [f64; 2],
    fuse: Option<i32>,
    off: bool,
    owner: Option<String>,
    sitting: bool,
    gear: Vec<Slot>,
    variant: u8,
    collar: u8,
    temper: i32,
    stats: [f64; 3],
    name: Option<String>,
}

impl From<MobSaveV70> for MobSave {
    fn from(m: MobSaveV70) -> MobSave {
        MobSave {
            kind: m.kind,
            pos: m.pos,
            hp: m.hp,
            age: m.age,
            yaw: m.yaw,
            cargo: m.cargo,
            fuel: m.fuel,
            push: m.push,
            fuse: m.fuse,
            off: m.off,
            owner: m.owner,
            sitting: m.sitting,
            gear: m.gear,
            variant: m.variant,
            collar: m.collar,
            temper: m.temper,
            stats: m.stats,
            name: m.name,
            leash: None,
            folk: (m.kind == shared::mobs::VILLAGER).then(|| crate::village::Folk::legacy(m.age)),
        }
    }
}

/// Une creature des mondes d'avant VX70.
#[derive(Deserialize)]
struct MobSaveV1 {
    #[serde(with = "shared::registre::court")]
    kind: shared::mobs::Espece,
    pos: [f64; 3],
    hp: f64,
    age: f64,
}

impl From<MobSaveV1> for MobSave {
    fn from(m: MobSaveV1) -> MobSave {
        MobSave { kind: m.kind, pos: m.pos, hp: m.hp, age: m.age, ..Default::default() }
    }
}

fn up(mobs: Vec<MobSaveV1>) -> Vec<MobSave> {
    mobs.into_iter().map(MobSave::from).collect()
}

/// G24 : la cle de `extra` du temps passe dans un chunk : x et z sur 21 bits chacun, les ticks sur 22.
pub const INHABITED: u8 = 200;
pub const INHABITED_MAX: u32 = 3_600_000;

pub fn pack_inhabited(key: (i32, i32), t: u32) -> i64 {
    let m = (1i64 << 21) - 1;
    ((key.0 as i64 & m) << 43) | ((key.1 as i64 & m) << 22) | (t.min(INHABITED_MAX) as i64)
}

pub fn unpack_inhabited(v: i64) -> ((i32, i32), u32) {
    let side = |x: i64| ((x << 43) >> 43) as i32;
    ((side((v >> 43) & ((1 << 21) - 1)), side((v >> 22) & ((1 << 21) - 1))), (v & ((1 << 22) - 1)) as u32)
}

#[derive(Serialize, Deserialize, Default)]
struct WorldSave {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSave>,
    /// La meteo et les jours ecoules (depuis l'en-tete VX67).
    weather: crate::meteo::Weather,
    day: u64,
    /// Les alambics (chaleur, infusion) et l'experience amassee par les fours (depuis VX68).
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    /// Les abeilles dans leurs ruches (depuis VX69).
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
    /// Le reste de l'etat du monde, par cle (depuis VX74) : voir `World::extra`.
    extra: Vec<(u8, i64)>,
    /// Les etiquettes et l'equipe des creatures, par rang dans `mobs` (depuis VX75, G12).
    marks: Vec<(u32, Vec<String>, Option<String>)>,
    /// Les attributs et le point de passage des creatures, par rang dans `mobs` (depuis VX76, G20).
    traits: Vec<(u32, String)>,
}

/// Le monde d'avant les attributs des creatures (en-tete VX75).
#[derive(Deserialize)]
struct WorldSaveV15 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSave>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
    extra: Vec<(u8, i64)>,
    marks: Vec<(u32, Vec<String>, Option<String>)>,
}

/// Le monde d'avant les etiquettes des creatures (en-tete VX74).
#[derive(Deserialize)]
struct WorldSaveV14 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSave>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
    extra: Vec<(u8, i64)>,
}

/// Le monde d'avant l'etat par cle (en-tete VX73).
#[derive(Deserialize)]
struct WorldSaveV13 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSave>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
}

/// Le monde d'avant les ragots des villageois (en-tete VX72).
#[derive(Deserialize)]
struct WorldSaveV12 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV72>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
}

/// Le monde d'avant les metiers des villageois (en-tete VX71).
#[derive(Deserialize)]
struct WorldSaveV11 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV71>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
}

/// Le monde d'avant la laisse (en-tete VX70).
#[derive(Deserialize)]
struct WorldSaveV10 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV70>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
}

/// Le monde d'avant les vehicules a coffre (en-tete VX69).
#[derive(Deserialize)]
struct WorldSaveV9 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV1>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
    hives: Vec<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>,
}

/// Le monde d'avant les ruches (en-tete VX68).
#[derive(Deserialize)]
struct WorldSaveV8 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV1>,
    weather: crate::meteo::Weather,
    day: u64,
    brewers: Vec<([i32; 3], crate::remedes::Brewer)>,
    furnace_xp: Vec<([i32; 3], f64)>,
}

/// Le monde d'avant les alambics (en-tete VX67).
#[derive(Deserialize)]
struct WorldSaveV7 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV1>,
    weather: crate::meteo::Weather,
    day: u64,
}

/// Le monde d'avant la meteo (en-tetes VX65 et VX64).
#[derive(Deserialize)]
struct WorldSaveV5 {
    seed: u32,
    time: f64,
    furnaces: Vec<([i32; 3], Furnace)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSaveV1>,
}

/// En-tete des mondes : avec l'etat par cle depuis VX74, les ragots des villageois depuis VX73, les metiers des villageois depuis VX72, la laisse depuis VX71, les vehicules a coffre depuis VX70, les ruches depuis VX69, les alambics depuis VX68,
/// la meteo depuis VX67 (VX65 : double precision, voir `SAVE_MAGIC` du serveur).
const MAGIC: &[u8; 4] = b"VX76";
const MAGIC_V15: &[u8; 4] = b"VX75";
const MAGIC_V14: &[u8; 4] = b"VX74";
const MAGIC_V13: &[u8; 4] = b"VX73";
const MAGIC_V12: &[u8; 4] = b"VX72";
const MAGIC_V11: &[u8; 4] = b"VX71";
const MAGIC_V10: &[u8; 4] = b"VX70";
const MAGIC_V9: &[u8; 4] = b"VX69";
const MAGIC_V8: &[u8; 4] = b"VX68";
const MAGIC_V7: &[u8; 4] = b"VX67";
const MAGIC_V5: &[u8; 4] = crate::SAVE_MAGIC;

/// Four, creature et monde des sauvegardes en simple precision.
#[derive(Deserialize)]
struct Furnace32 {
    input: Slot,
    fuel: Slot,
    output: Slot,
    burn: f32,
    burn_max: f32,
    cook: f32,
}

#[derive(Deserialize)]
struct MobSave32 {
    #[serde(with = "shared::registre::court")]
    kind: shared::mobs::Espece,
    pos: [f32; 3],
    hp: f32,
    age: f32,
}

#[derive(Deserialize)]
struct WorldSaveV2 {
    seed: u32,
    time: f32,
    furnaces: Vec<([i32; 3], Furnace32)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
    mobs: Vec<MobSave32>,
}

/// Format d'avant les creatures, encore accepte a la lecture.
#[derive(Deserialize)]
struct WorldSaveV1 {
    seed: u32,
    time: f32,
    furnaces: Vec<([i32; 3], Furnace32)>,
    chests: Vec<([i32; 3], Vec<Slot>)>,
}

/// En-tete des mondes ecrits avant la version 0.14 : le format du monde n'a pas change avec elle, seul
/// celui des joueurs ; l'en-tete du monde a suivi, et l'ancien doit donc encore se lire.
const MAGIC_V4: &[u8; 4] = b"VX64";

fn read_save(data: &[u8]) -> Option<WorldSave> {
    if let Some(body) = data.strip_prefix(MAGIC) {
        return bincode::deserialize::<WorldSave>(body).ok();
    }
    if let Some(body) = data.strip_prefix(MAGIC_V15) {
        let v: WorldSaveV15 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: v.mobs, weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: v.extra, marks: v.marks, traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V14) {
        let v: WorldSaveV14 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: v.mobs, weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: v.extra, marks: Vec::new(), traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V13) {
        let v: WorldSaveV13 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: v.mobs, weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: Vec::new(), marks: Vec::new(), traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V12) {
        let v: WorldSaveV12 = bincode::deserialize(body).ok()?;
        let mobs = v.mobs.into_iter().map(MobSave::from).collect();
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs, weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: Vec::new(), marks: Vec::new(), traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V11) {
        let v: WorldSaveV11 = bincode::deserialize(body).ok()?;
        let mobs = v.mobs.into_iter().map(MobSave::from).collect();
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs, weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: Vec::new(), marks: Vec::new(), traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V10) {
        let v: WorldSaveV10 = bincode::deserialize(body).ok()?;
        let mobs = v.mobs.into_iter().map(MobSave::from).collect();
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs, weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: Vec::new(), marks: Vec::new(), traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V9) {
        let v: WorldSaveV9 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: up(v.mobs), weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, hives: v.hives, extra: Vec::new(), marks: Vec::new(), traits: Vec::new() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V8) {
        let v: WorldSaveV8 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: up(v.mobs), weather: v.weather, day: v.day, brewers: v.brewers, furnace_xp: v.furnace_xp, ..Default::default() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V7) {
        let v: WorldSaveV7 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: up(v.mobs), weather: v.weather, day: v.day, ..Default::default() });
    }
    if let Some(body) = data.strip_prefix(MAGIC_V5).or_else(|| data.strip_prefix(MAGIC_V4)) {
        let v: WorldSaveV5 = bincode::deserialize(body).ok()?;
        return Some(WorldSave { seed: v.seed, time: v.time, furnaces: v.furnaces, chests: v.chests, mobs: up(v.mobs), ..Default::default() });
    }
    let old = |f: Vec<([i32; 3], Furnace32)>| {
        f.into_iter()
            .map(|(p, x)| (p, Furnace { input: x.input, fuel: x.fuel, output: x.output, burn: x.burn as f64, burn_max: x.burn_max as f64, cook: x.cook as f64 }))
            .collect()
    };
    if let Ok(v) = bincode::deserialize::<WorldSaveV2>(data) {
        let mobs = v.mobs.into_iter().map(|m| MobSave { kind: m.kind, pos: [m.pos[0] as f64, m.pos[1] as f64, m.pos[2] as f64], hp: m.hp as f64, age: m.age as f64, ..Default::default() }).collect();
        return Some(WorldSave { seed: v.seed, time: v.time as f64, furnaces: old(v.furnaces), chests: v.chests, mobs, ..Default::default() });
    }
    let v1: WorldSaveV1 = bincode::deserialize(data).ok()?;
    Some(WorldSave { seed: v1.seed, time: v1.time as f64, furnaces: old(v1.furnaces), chests: v1.chests, ..Default::default() })
}

/// Changement de circuit programme pour un battement a venir.
#[derive(Clone, Copy)]
pub struct Pending {
    pub due: u64,
    pub pos: [i32; 3],
    pub kind: u8,
    pub val: u8,
}

pub struct World {
    pub seed: u32,
    /// G14 : la graine entiere de 64 bits (`graine.txt`), dont `seed` est la reduction.
    pub full: i64,
    /// Les voiles de portail qui viennent de tomber (voir `portail`).
    pub voiles_tombes: Vec<[i32; 3]>,
    /// Les meules qui s'affinent, par case (voir `fromage`) ; gardees dans leur propre fichier.
    pub caves: crate::fromage::Caves,
    /// L'eau et la lave qui bougent (voir `eaux`), et si c'est elles qui ecrivent en ce moment.
    pub eaux: crate::eaux::Eaux,
    /// Ce qu'il reste a bruler (J) dans chaque foyer qu'un joueur a pose. (Les autres, les gens du pays les nourrissent.)
    pub foyers: HashMap<[i32; 3], f64>,
    /// Les bacs a compost pleins : le jour ou ils seront murs, ou (negatif) les doses qui restent (voir `compost`).
    pub composts: HashMap<[i32; 3], f64>,
    pub eaux_coulent: bool,
    /// La neige de la saison (voir `hiver`).
    pub hiver: crate::hiver::Hiver,
    /// Le feu qui court dans l'herbe (voir `brulis`).
    pub brulis: crate::brulis::Brulis,
    /// Ce que chaque lieu a vecu (voir `temps`).
    pub vecu: crate::temps::Vecu,
    /// La vraie terre des champs, par case (voir `terroir`) ; gardee dans son propre fichier.
    pub champs: crate::terroir::Champs,
    /// Ce que la chasse a laisse de gibier, par region et par espece (voir `gibier`) ; garde dans son propre fichier.
    pub gibier: crate::gibier::Gibier,
    /// G15 : la contree du monde d'un seul biome (`pays_unique`, rang dans `pays::ALL`).
    pub pays: u8,
    /// G71 : le texte du monde tatami personnalise (`couches_tatami`).
    pub flat: Option<String>,
    /// La version de generation du monde (`shared::gen::GEN` pour un monde neuf).
    pub gen: u8,
    pub time: f64,
    /// Dossier de sauvegarde ; None = monde en memoire seulement.
    pub dir: Option<PathBuf>,
    /// Les chunks charges : un hachage rapide (FxHash), la table etant lue a chaque acces a un bloc.
    pub chunks: rustc_hash::FxHashMap<(i32, i32), SChunk>,
    /// Lot C3 du plan de la Terre : un monde cubique (`shared::terre::cubique`) charge ses colonnes cube par cube, sans
    /// plafond ni plancher (voir `cubes`). Les pays gardent leurs colonnes entieres de 384 blocs.
    pub cubique: bool,
    /// Ce qui va avec, dans un monde cubique : les cubes changes depuis leur derniere sauvegarde, leurs octets pour
    /// le reseau, la base ou ils dorment, les cubes demandes a la reserve (voir `cubes`).
    pub cubes: crate::cubes::Etat,
    /// Dans l'Astral : ce qu'on ecrit vient de la Terre (voir `cubes::suivre`).
    pub(crate) libre: bool,
    /// La Terre de cette partie, dans ses versions a elle (voir `planete::editions`) ; None ailleurs.
    pub terre: Option<std::sync::Arc<dyn shared::planete::source::Source>>,
    /// Chunks generes d'avance, en attente d'etre charges par `ensure`.
    pub pregen: rustc_hash::FxHashMap<(i32, i32), Prepared>,
    /// Les chunks generes en fond, par la reserve de fils (`ask`, `take_generated`).
    pub generation: Generation,
    pub furnaces: HashMap<[i32; 3], Furnace>,
    /// L'experience que chaque four a amassee en cuisant, rendue a qui en prend la sortie.
    pub furnace_xp: HashMap<[i32; 3], f64>,
    pub chests: HashMap<[i32; 3], Vec<Slot>>,
    /// Le dernier jour ou l'on a fait le tour des vivres (non sauvegarde : voir `vivres`).
    pub jour_vivres: Option<u64>,
    /// Foyers irori : aliments en train de cuire et secondes ecoulees (non sauvegarde).
    pub irori: HashMap<[i32; 3], Vec<(shared::items::Stack, f64)>>,
    /// Changements de blocs a diffuser aux clients.
    pub changes: Vec<([i32; 3], blocks::B, u8)>,
    /// Les parures qui ont change (les motifs d'une banniere posee ou retiree), a envoyer aux clients.
    pub art_changes: Vec<([i32; 3], u64)>,
    /// Les ecrits qui viennent de changer (le texte d'un panneau), a annoncer aux joueurs ; vide : retire.
    pub text_changes: Vec<([i32; 3], String)>,
    /// Blocs qui viennent de changer, dans l'ordre : leurs voisins vont reagir (voir `sim`).
    pub updates: std::collections::VecDeque<[i32; 3]>,
    /// Ticks planifies, comme dans Minecraft : (echeance, priorite, ordre d'arrivee) -> (position, bloc).
    pub ticks: std::collections::BTreeMap<(u64, i8, u64), ([i32; 3], blocks::B)>,
    /// Ce qui est deja planifie : un bloc n'a jamais deux ticks en attente.
    pub ticked: HashSet<([i32; 3], blocks::B)>,
    /// Ticks arrives a echeance dans un chunk decharge : mis de cote avec leur priorite, rendus quand le chunk revient
    /// (voir `ensure`). Avant, ils etaient repousses de 20 ticks pour toujours et tenaient le monde eveille.
    pub parked: rustc_hash::FxHashMap<(i32, i32), Vec<(i8, [i32; 3], blocks::B)>>,
    /// Les chunks encodes pour le reseau, gardes tant qu'ils ne changent pas : un chunk n'est encode qu'une fois
    /// pour tous les joueurs qui le recoivent (n° 128). Tout ce qui change un chunk l'oublie ici.
    pub encoded: rustc_hash::FxHashMap<(i32, i32), std::sync::Arc<Vec<u8>>>,
    /// n° 46 de l'audit Horizon (l'anneau lointain) : les chunks sauves sur le disque, ceux que le monde a changes
    /// (batis, creuses, peuples) ; lus du dossier au premier usage. Et ceux qui viennent d'etre ecrits : les joueurs
    /// qui les ont au loin les recoivent de nouveau.
    saved: Option<HashSet<(i32, i32)>>,
    pub far_changed: Vec<(i32, i32)>,
    /// Ordre d'arrivee du prochain tick planifie.
    pub tick_seq: u64,
    /// Tick en cours (pour planifier).
    pub now: u64,
    /// Blocs en chute libre (voir `chute`).
    pub falling: Vec<crate::chute::Falling>,
    /// Le battement ou chaque poussoir a fini de sortir : rentre au battement suivant, le poussoir gluant crache son
    /// bloc (voir `signal::move_piston`).
    pub piston_out: HashMap<[i32; 3], u64>,
    /// G18 : les cases ou glisse un bloc pousse, jusqu'a quel tick elles sont « en mouvement » (moving_piston).
    pub moving: HashMap<[i32; 3], u64>,
    /// Les blocs qu'un poussoir vient de deplacer (case d'arrivee, sens, bloc, meta), que les clients voient glisser.
    pub slides: Vec<([i32; 3], [i32; 3], blocks::B, u8)>,
    /// La seconde moitie des poussees de poussoir (tick, joueurs, creatures, sens).
    pub shoves: Vec<(u64, Vec<u32>, Vec<u32>, [i32; 3])>,
    /// Orbes d'experience (voir `orbes`).
    pub orbs: Vec<crate::orbes::Orb>,
    /// Brumes de remede (voir `remedes`), et alambics : (chaleur, infusion en cours).
    pub clouds: Vec<crate::remedes::Cloud>,
    pub brewers: HashMap<[i32; 3], crate::remedes::Brewer>,
    /// Les abeilles dans leurs ruches et leurs nids.
    pub hives: HashMap<[i32; 3], Vec<crate::mobs::abeilles::Occupant>>,
    /// Ce que portent les vehicules a coffre (daihachi a malle, daihachi-entonnoir, fune a malle), par numero de
    /// vehicule ; sauvegarde avec eux.
    pub cargo: HashMap<u32, Vec<Slot>>,
    /// La meteo et les jours ecoules, gardes dans le monde de la surface.
    pub weather: crate::meteo::Weather,
    /// Le reste de l'etat du monde, par cle : 1 les ticks avant le prochain gyoshonin, 2 sa chance (en %).
    pub extra: Vec<(u8, i64)>,
    /// G24 : le temps passe dans chaque chunk (InhabitedTime), en ticks, jusqu'a 50 heures (au-dela, rien ne
    /// change) ; garde dans `extra` sous la cle `INHABITED`.
    pub inhabited: rustc_hash::FxHashMap<(i32, i32), u32>,
    pub day: u64,
    /// Animaux lus dans la sauvegarde, a faire reapparaitre au demarrage ; les numeros qu'ils ont pris, dans l'ordre
    /// (pour renouer les laisses d'une creature a l'autre).
    pub saved_mobs: Vec<MobSave>,
    pub restored: Vec<u32>,
    /// Les etiquettes et l'equipe des creatures (rang dans la sauvegarde, etiquettes, equipe) : lues au demarrage,
    /// ou a ecrire avec elles (G12).
    pub mob_marks: Vec<(u32, Vec<String>, Option<String>)>,
    /// G20 : les attributs et le point de passage des creatures (rang, `zokusei::Traits` en JSON).
    pub mob_traits: Vec<(u32, String)>,
    /// 0 surface, 1 Abime, 2 Zenith.
    pub dim: shared::terre::Terre,
    /// Blocs de circuit charges, et drapeau "a recalculer".
    pub signal: HashSet<[i32; 3]>,
    pub signal_dirty: bool,
    /// G34 : les cases de circuit changees depuis le dernier calcul ; seul le reseau qui les touche est recalcule.
    pub signal_spots: Vec<[i32; 3]>,
    /// Battements de circuit ecoules (un toutes les 0,1 s).
    pub rt: u64,
    pub pending: Vec<Pending>,
    /// Dalles enfoncees et battement du dernier passage.
    pub plates: HashMap<[i32; 3], u64>,
    /// Les chikuonki qui jouent, et les ticks qui restent a leur morceau (voir `chikuonki`).
    pub songs: HashMap<[i32; 3], u64>,
    /// Les blocs a fouiller en cours de brossage (voir `hakkutsu`) ; non enregistre.
    pub brushing: HashMap<[i32; 3], crate::hakkutsu::Brushing>,
    /// Les vrais circuits (voir `science`).
    pub science: crate::science::Science,
    /// Futons des maisons que la generation vient de poser : un villageois nait pres de chacun.
    pub new_homes: Vec<[i32; 3]>,
    /// Bonsho des puits que la generation vient de poser : un Nio garde chaque village.
    pub new_bells: Vec<[i32; 3]>,
    /// Les gardes des bastions que la generation vient de poser (voir `onigashima`) : (position, creature).
    pub new_guards: Vec<([f64; 3], shared::mobs::Espece)>,
    /// G105 : les anciens blocs de kakejiku et de tokonoma, a changer en entites (voir `kakeru`) : (case, bloc,
    /// meta, parure si le bloc est deja retire du chunk ; None : posee a l'instant, a lire sur place).
    pub old_hangings: Vec<([i32; 3], blocks::B, u8, Option<u64>)>,
    /// Les autels des épreuves en eveil, les coffres scellés qui s'ouvrent, les ofuda maudits (non gardes).
    pub trials: HashMap<[i32; 3], crate::shiren::Trial>,
    pub vault_runs: HashMap<[i32; 3], crate::shiren::Run>,
    pub omen_drops: Vec<crate::shiren::OmenDrop>,
    /// Ce qui attend par terre, trop lourd pour un corps (voir `tas`).
    pub(crate) tas: crate::tas::LesTas,
    /// Les lieux que les villageois recherchent (postes de travail, futons), par chunk charge (le PoiManager de
    /// Minecraft) : recenses au chargement, tenus a jour a chaque bloc pose ou retire.
    pub pois: rustc_hash::FxHashMap<(i32, i32), Vec<[i32; 3]>>,
    /// Chunks neufs du monde d'en haut : ils peuvent naitre avec un troupeau.
    pub new_chunks: Vec<(i32, i32)>,
    /// Explosifs amorces : (position, secondes restantes).
    pub primed: Vec<([i32; 3], f64)>,
    /// Le boss du Zenith a ete vaincu (au moins une fois).
    pub boss_dead: bool,
    /// Un Ryujin rappele vole encore (voir `mobs::ryujin`) : il renait au retour si le serveur s'est arrete.
    pub recalled: bool,
    /// Le rappel du Ryujin en cours (DragonRespawnAnimation).
    pub recall: Option<Recall>,
    /// Sauvegarde d'avant le monde de 384 blocs, qui vient d'etre remontee : les joueurs restent a remonter.
    pub lifted: bool,
}

/// Le rappel du Ryujin : son etape (0 l'appel, 1 la preparation, 2 les aiguilles, 3 l'invocation), les ticks
/// passes dans l'etape, et les quatre cristaux poses au bord de l'autel.
#[derive(Clone, Debug, Default)]
pub struct Recall {
    pub stage: u8,
    pub t: u32,
    pub crystals: Vec<u32>,
}

fn key_of(p: [i32; 3]) -> (i32, i32) {
    (p[0] >> 4, p[2] >> 4)
}

impl World {
    /// Ouvre le monde du dossier s'il existe ; sinon en cree un avec `seed`.
    pub fn open(seed: u32, dir: Option<PathBuf>, dim: shared::terre::Terre) -> World {
        let terre = if shared::terre::globe(dim) { crate::planete::editions::source_de(dir.as_deref()).map_err(|e| eprintln!("la Terre reste fermee : {e}")).ok() } else { None };
        let mut w = World {
            terre,
            seed,
            full: seed as i64,
            pays: 0,
            flat: None,
            gen: shared::gen::GEN,
            time: 0.05,
            dir,
            chunks: Default::default(),
            cubique: shared::terre::cubique(dim),
            cubes: Default::default(),
            libre: false,
            pregen: Default::default(),
            generation: Generation::default(),
            furnaces: HashMap::new(),
            chests: HashMap::new(),
            jour_vivres: None,
            irori: HashMap::new(),
            changes: Vec::new(),
            art_changes: Vec::new(),
            text_changes: Vec::new(),
            updates: std::collections::VecDeque::new(),
            ticks: std::collections::BTreeMap::new(),
            ticked: HashSet::new(),
            parked: Default::default(),
            encoded: Default::default(),
            saved: None,
            far_changed: Vec::new(),
            tick_seq: 0,
            now: 0,
            falling: Vec::new(),
            piston_out: HashMap::new(),
            moving: HashMap::new(),
            slides: Vec::new(),
            shoves: Vec::new(),
            orbs: Vec::new(),
            furnace_xp: HashMap::new(),
            clouds: Vec::new(),
            brewers: HashMap::new(),
            hives: HashMap::new(),
            extra: Vec::new(),
            inhabited: Default::default(),
            cargo: HashMap::new(),
            weather: Default::default(),
            day: 0,
            saved_mobs: Vec::new(),
            voiles_tombes: Vec::new(),
            caves: Default::default(),
            eaux: Default::default(),
            foyers: HashMap::new(),
            composts: HashMap::new(),
            eaux_coulent: false,
            hiver: Default::default(),
            brulis: Default::default(),
            vecu: Default::default(),
            champs: Default::default(),
            gibier: Default::default(),
            restored: Vec::new(),
            mob_marks: Vec::new(),
            mob_traits: Vec::new(),
            dim,
            signal: HashSet::new(),
            signal_dirty: false,
            signal_spots: Vec::new(),
            rt: 0,
            pending: Vec::new(),
            plates: HashMap::new(),
            songs: HashMap::new(),
            brushing: HashMap::new(),
            science: Default::default(),
            new_homes: Vec::new(),
            new_bells: Vec::new(),
            new_guards: Vec::new(),
            old_hangings: Vec::new(),
            trials: HashMap::new(),
            vault_runs: HashMap::new(),
            omen_drops: Vec::new(),
            tas: Default::default(),
            pois: Default::default(),
            new_chunks: Vec::new(),
            primed: Vec::new(),
            boss_dead: false,
            recalled: false,
            recall: None,
            lifted: false,
        };
        if let Some(d) = w.dir.clone() {
            if let Err(e) = fs::create_dir_all(d.join("joueurs")) {
                eprintln!("Sauvegarde desactivee ({}) : {e}", d.display());
                w.dir = None;
            } else if let Some(s) = match disque::lire(&d.join(Self::meta_name(dim)), read_save) {
                disque::Lu::Bon(s) => Some(s),
                disque::Lu::Absent => None,
                disque::Lu::Perdu => {
                    eprintln!("Le fichier du monde est illisible et n'a pas de version precedente : les coffres, fours et creatures repartent de zero.");
                    None
                }
            } {
                w.boss_dead = d.join("wyrm_vaincu").exists();
                w.recalled = d.join("wyrm_rappele").exists();
                w.saved_mobs = s.mobs;
                w.seed = s.seed;
                w.time = s.time;
                w.weather = s.weather;
                w.day = s.day;
                w.furnaces = s.furnaces.into_iter().collect();
                w.chests = s.chests.into_iter().collect();
                w.brewers = s.brewers.into_iter().collect();
                w.hives = s.hives.into_iter().collect();
                w.extra = s.extra;
                w.caves = crate::fromage::lire(&d, dim);
                w.lire_les_laves(&d);
                w.foyers = crate::tamashii::lire_des_cases(&d, "foyers", dim);
                w.composts = crate::tamashii::lire_des_cases(&d, "composts", dim);
                w.vecu = crate::temps::lire(&d, dim).map_or_else(Default::default, |m| crate::temps::Vecu::de(&m));
                w.champs = crate::terroir::lire(&d, dim);
                w.gibier = crate::gibier::lire(&d, dim);
                // G24 : le temps passe dans les chunks, range dans `extra`.
                for (_, v) in w.extra.iter().filter(|x| x.0 == INHABITED) {
                    let (key, t) = unpack_inhabited(*v);
                    w.inhabited.insert(key, t);
                }
                w.extra.retain(|x| x.0 != INHABITED);
                w.mob_marks = s.marks;
                w.mob_traits = s.traits;
                w.furnace_xp = s.furnace_xp.into_iter().collect();
                // Monde d'avant les 384 blocs de haut : tout ce qui est a la surface remonte de 64 blocs,
                // comme les chunks eux-memes au moment ou ils sont relus.
                if dim == shared::terre::JAPON && !d.join(FORMAT_MARK).exists() {
                    let up = shared::chunk::LEGACY_SHIFT as i32;
                    w.furnaces = w.furnaces.drain().map(|(p, f)| ([p[0], p[1] + up, p[2]], f)).collect();
                    w.chests = w.chests.drain().map(|(p, c)| ([p[0], p[1] + up, p[2]], c)).collect();
                    for m in w.saved_mobs.iter_mut() {
                        m.pos[1] += up as f64;
                    }
                    w.lifted = true;
                }
            }
            if dim == shared::terre::JAPON && w.dir.is_some() {
                let _ = disque::ecrire(&d.join(FORMAT_MARK), b"384");
            }
            // La version de generation : celle qu'il a gardee ; un monde d'avant est de la premiere ; un neuf, de
            // la derniere.
            let known = std::fs::read_to_string(d.join(GEN_MARK)).ok().and_then(|t| t.trim().parse::<u8>().ok());
            let old = disque::existe(&d.join(Self::meta_name(0)));
            w.gen = known.unwrap_or(if old { 1 } else { shared::gen::GEN });
            if known.is_none() && w.dir.is_some() {
                let _ = disque::ecrire(&d.join(GEN_MARK), w.gen.to_string().as_bytes());
            }
            // G15 : le pays du monde d'un seul pays.
            if let Some(p) = std::fs::read_to_string(d.join("pays_unique")).ok().and_then(|t| t.trim().parse::<u8>().ok()) {
                w.pays = p.min(shared::pays::ALL.len() as u8 - 1);
            }
            // G14 : la graine saisie, entiere ; on ne la garde que si elle se reduit bien a celle du monde.
            if let Some(full) = std::fs::read_to_string(d.join("graine.txt")).ok().and_then(|t| t.trim().parse::<i64>().ok()) {
                if shared::seed::fold(full) == w.seed {
                    w.full = full;
                }
            }
            // G71 : les couches d'un monde tatami personnalise.
            if let Ok(t) = std::fs::read_to_string(d.join("couches_tatami")) {
                if shared::sekai::set_custom(w.graine(), t.trim()).is_ok() {
                    w.flat = Some(t.trim().to_string());
                }
            }
        }
        shared::terre::preparer(w.graine_du_japon(), dim);
        w
    }

    /// La graine de la generation de ce monde, avec sa version.
    pub fn graine(&self) -> shared::gen::Seed {
        shared::terre::graine(self.graine_du_japon(), self.dim)
    }

    /// Celle de la partie, dont les autres mondes tirent la leur.
    fn graine_du_japon(&self) -> shared::gen::Seed {
        if self.gen >= 3 {
            shared::gen::Seed::new64(self.full, self.gen).with_pays(self.pays)
        } else {
            shared::gen::Seed::new(self.seed, self.gen)
        }
    }

    fn meta_name(dim: shared::terre::Terre) -> String {
        if dim == shared::terre::JAPON {
            "monde.bin".to_string()
        } else {
            format!("monde_d{dim}.bin")
        }
    }

    /// Un chunk deja sauve sur le disque (sans le charger).
    pub fn on_disk(&self, key: (i32, i32)) -> bool {
        self.chunk_path(key).is_some_and(|p| p.exists())
    }

    /// n° 46 : les chunks sauves sur le disque (lus du dossier la premiere fois).
    pub fn saved_chunks(&mut self) -> &HashSet<(i32, i32)> {
        if self.saved.is_none() {
            let prefix = format!("{}c_", shared::terre::prefixe(self.dim));
            let mut set = HashSet::new();
            if let Some(entries) = self.dir.as_ref().and_then(|d| std::fs::read_dir(d).ok()) {
                for e in entries.flatten() {
                    let name = e.file_name();
                    let Some(rest) = name.to_str().and_then(|n| n.strip_prefix(prefix.as_str())).and_then(|n| n.strip_suffix(".bin")) else { continue };
                    let mut it = rest.split('_');
                    if let (Some(Ok(x)), Some(Ok(z)), None) = (it.next().map(str::parse), it.next().map(str::parse), it.next()) {
                        set.insert((x, z));
                    }
                }
            }
            self.saved = Some(set);
        }
        self.saved.get_or_insert_with(HashSet::new)
    }

    /// n° 46 : un chunk tel que le monde le garde, compresse pour le reseau, sans le charger ni le simuler : de la
    /// memoire s'il y est (la version la plus recente), sinon du disque.
    pub fn far_data(&mut self, key: (i32, i32)) -> Option<Vec<u8>> {
        if self.chunks.contains_key(&key) {
            return Some(shared::chunk::wire(&self.encoded(key)));
        }
        let data = disque::lire_seulement(&self.chunk_path(key)?)?;
        if shared::chunk::is_wire(&data) {
            return Some(data);
        }
        let shift = if self.dim == shared::terre::JAPON { shared::chunk::LEGACY_SHIFT } else { 0 };
        let c = Chunk::decode(&data).or_else(|| Chunk::decode_legacy(&data, shift))?;
        Some(shared::chunk::wire(&c.encode()))
    }

    /// Un chunk vient d'etre ecrit : il est sauve, et ceux qui l'ont au loin le recevront de nouveau.
    fn note_written(&mut self, key: (i32, i32)) {
        if self.dir.is_some() {
            // La liste d'abord (le fichier n'est peut-etre pas encore sur le disque).
            self.saved_chunks();
            if let Some(s) = self.saved.as_mut() {
                s.insert(key);
            }
            self.far_changed.push(key);
        }
    }

    fn chunk_path(&self, key: (i32, i32)) -> Option<PathBuf> {
        let prefix = shared::terre::prefixe(self.dim);
        self.dir.as_ref().map(|d| d.join(format!("{prefix}c_{}_{}.bin", key.0, key.1)))
    }

    pub fn set_boss_dead(&mut self) {
        self.boss_dead = true;
        if let Some(d) = &self.dir {
            let _ = disque::ecrire(&d.join("wyrm_vaincu"), b"1");
        }
        self.set_recalled(false);
    }

    /// Un Ryujin rappele vole (ou ne vole plus).
    pub fn set_recalled(&mut self, on: bool) {
        self.recalled = on;
        if let Some(d) = &self.dir {
            let path = d.join("wyrm_rappele");
            if on {
                let _ = disque::ecrire(&path, b"1");
            } else {
                let _ = std::fs::remove_file(path);
            }
        }
    }

    /// Charge le chunk depuis le disque, ou le genere.
    /// Genere d'avance, sur plusieurs coeurs, ceux de ces chunks qui n'existent pas encore (ni en memoire,
    /// ni sur le disque). `ensure` les trouvera prets : le tick du serveur n'attend plus la generation.
    /// Demande ce chunk a la reserve, sans attendre : lu du disque, ou genere, il arrive dans `pregen`
    /// (`take_generated`).
    pub fn ask(&mut self, key: (i32, i32)) {
        if self.generation.asked.insert(key) {
            // n° 100 : la reserve de fils commune (`shared::fils`), ou les fils gardent leurs caches de generation
            // chauds d'un chunk a l'autre. Sans fils (le web), le chunk sera lu ou genere sur place par `ensure`.
            let (dim, seed, back, path) = (self.dim, self.graine(), self.generation.back.clone(), self.chunk_path(key));
            if !shared::fils::confier(shared::fils::Urgence::Proche, move || {
                let _ = back.send((key, prepare(path, dim, seed, key)));
            }) {
                self.generation.asked.remove(&key);
            }
        }
    }

    /// Range les chunks que la reserve a finis de generer.
    pub fn take_generated(&mut self) {
        let done: Vec<((i32, i32), Prepared)> = self.generation.done.lock().unwrap_or_else(|e| e.into_inner()).try_iter().collect();
        for (key, c) in done {
            self.generation.asked.remove(&key);
            if !self.generation.stale.remove(&key) && !self.chunks.contains_key(&key) {
                self.pregen.insert(key, c);
            }
        }
    }

    /// Le chunk est la tout de suite : charge, ou prepare d'avance (lu ou genere).
    pub fn at_hand(&self, key: (i32, i32)) -> bool {
        self.chunks.contains_key(&key) || self.pregen.contains_key(&key)
    }

    pub fn pregenerate(&mut self, keys: &[(i32, i32)]) {
        let missing: Vec<(i32, i32)> = keys
            .iter()
            .copied()
            .filter(|k| !self.chunks.contains_key(k) && !self.pregen.contains_key(k) && !self.chunk_path(*k).is_some_and(|p| p.exists()))
            .collect();
        if missing.len() < 2 {
            return;
        }
        let (dim, seed) = (self.dim, self.graine());
        let made: Vec<((i32, i32), Prepared)> = std::thread::scope(|s| {
            let jobs: Vec<_> = missing.iter().map(|&k| s.spawn(move || (k, prepare(None, dim, seed, k)))).collect();
            jobs.into_iter().filter_map(|j| j.join().ok()).collect()
        });
        self.pregen.extend(made);
    }

    /// Le chunk encode pour le reseau (voir `encoded`), charge ou genere au besoin.
    pub fn encoded(&mut self, key: (i32, i32)) -> std::sync::Arc<Vec<u8>> {
        if let Some(e) = self.encoded.get(&key) {
            return e.clone();
        }
        let e = std::sync::Arc::new(self.ensure(key).c.encode());
        self.encoded.insert(key, e.clone());
        e
    }

    /// Charge ce qui tient ces hauteurs d'une colonne : ses cubes seulement dans un monde cubique (le reste est a des kilometres), toute la
    /// colonne dans un pays.
    pub fn ouvrir(&mut self, x: i32, z: i32, (bas, haut): (i32, i32)) {
        if self.cubique {
            for cy in bas >> 4..=haut >> 4 {
                self.charger_cube([x >> 4, cy, z >> 4]);
            }
        } else {
            self.ensure((x >> 4, z >> 4));
        }
    }
    pub fn ensure(&mut self, key: (i32, i32)) -> &SChunk {
        // Lot C3 : dans un monde cubique, la colonne est la hauteur generee (0 a 384), cube par cube, avec ce que la
        // base en garde.
        if self.cubique {
            for cy in 0..shared::cube::CUBES_PAYS {
                self.charger_cube([key.0, cy, key.1]);
            }
            return &self.chunks[&key];
        }
        if !self.chunks.contains_key(&key) {
            // Prepare d'avance par la reserve (lu du disque ou genere, et parcouru) : rien a lire ni a parcourir ici.
            // Ce qui arrivera encore pour lui ne vaut plus (il peut changer, puis etre sauve).
            let ahead = self.pregen.remove(&key);
            if self.generation.asked.contains(&key) {
                self.generation.stale.insert(key);
            }
            let (mut c, fresh, marks) = match ahead {
                Some(p) if p.saved => (p.c, false, Some(p.marks)),
                ahead => {
                    // Sauvegarde d'avant le monde de 384 blocs : la surface est remontee de 64, pas les autres mondes.
                    let shift = if self.dim == shared::terre::JAPON { shared::chunk::LEGACY_SHIFT } else { 0 };
                    // Un chunk illisible est mis de cote (jamais ecrase) avant d'etre regenere.
                    let saved = self.chunk_path(key).and_then(|p| disque::lire(&p, |d| Chunk::decode(d).or_else(|| Chunk::decode_legacy(d, shift))).ok());
                    match (saved, ahead) {
                        // Les portes d'une ancienne sauvegarde prennent leurs deux moities.
                        (Some(mut c), _) => {
                            c.mend_doors();
                            c.mend_beds();
                            (c, false, None)
                        }
                        // Genere d'avance, en parallele (`pregenerate`, `ask`).
                        (None, Some(p)) => (p.c, true, Some(p.marks)),
                        (None, None) => (gen::generate(self.dim, self.graine(), key.0, key.1), true, None),
                    }
                }
            };
            if fresh && (self.dim == shared::terre::JAPON || shared::terre::sol(self.dim).is_some()) {
                self.new_chunks.push(key);
            }
            let marks = marks.unwrap_or_else(|| marks_of(&c));
            // On recense les blocs de circuit, et sur un chunk neuf on garnit ce que la generation a pose :
            // coffres (leur metadonnee dit quel butin), distributeurs des pieges, maisons a peupler.
            let (seed, dim) = (self.graine(), self.dim);
            let mut settled = false;
            let mut pois = Vec::new();
            let mut springs = Vec::new();
            // G105 : les anciens blocs accroches (et ceux que pose la generation) deviennent des entites.
            for &i in &marks {
                let i = i as usize;
                let b = c.b[i];
                if (shared::tokonoma::TOKONOMA..=shared::kakejiku::KAKEJIKU).contains(&b) {
                    let p = [key.0 * 16 + (i % 16) as i32, (i / 256) as i32, key.1 * 16 + ((i / 16) % 16) as i32];
                    let art = c.art.remove(&(i as u32)).unwrap_or(0);
                    self.old_hangings.push((p, b, c.m[i], Some(art)));
                    c.b[i] = blocks::AIR;
                    c.m[i] = 0;
                    settled = true;
                }
            }
            for &i in &marks {
                let i = i as usize;
                let b = c.b[i];
                // Une source posee par la generation (E4) : elle coulera des le prochain tick.
                if fresh && matches!(b, blocks::WATER | blocks::LAVA) && c.m[i] == gen::SPRING {
                    springs.push(i);
                    continue;
                }
                let poi = is_poi(b, c.m[i]);
                if b == 0 || !(poi || blocks::is_signal(b) || (fresh && (matches!(b, blocks::CHEST | blocks::BED | blocks::YAKUEN) || (b == shared::haniwa::HANIWA && c.m[i] & shared::shiren::POT_LOOT != 0) || (b == blocks::TARU && matches!(c.m[i] >> 4, shared::nojuku::BARREL_LOOT | shared::dojo::BARREL_CORRIDOR | shared::dojo::BARREL_INTERSECTION))))) {
                    continue;
                }
                let (x, z, y) = ((i % 16) as i32, ((i / 16) % 16) as i32, (i / 256) as i32);
                let p = [key.0 * 16 + x, y, key.1 * 16 + z];
                if poi {
                    pois.push(p);
                }
                if blocks::is_signal(b) {
                    self.signal.insert(p);
                    // Seul le reseau de ce chunk se calcule (et ce qu'il touche), pas tout le circuit charge.
                    self.signal_spots.push(p);
                    if shared::science::electrique(b) {
                        self.science.sales.push(p);
                    }
                }
                if !fresh {
                    continue;
                }
                match b {
                    // Un coffre deja connu (ouvert, vide) garde son contenu.
                    blocks::CHEST => {
                        let table = c.m[i];
                        self.chests.entry(p).or_insert_with(|| gen::chest_loot(dim, seed, p, table));
                    }
                    // G36 : l'alambic de la cave de la kamakura tient une fiole eclatante de faiblesse.
                    blocks::YAKUEN if c.m[i] == shared::structures::IGLOO_BREW => {
                        self.chests.entry(p).or_insert_with(|| {
                            let mut slots = vec![None; 5];
                            slots[1] = Some(shared::items::Stack { dur: shared::potion::WEAKNESS as u16, ..shared::items::Stack::new(shared::items::SPLASH_POTION, 1) });
                            slots
                        });
                    }
                    // Les lanceurs des pieges des temples sont charges de fleches ; G80 : en generation 4, comme la
                    // table jungle_temple_dispenser de Minecraft, une ou deux piles de 2 a 7 fleches, en cases tirees.
                    // G90 : la jarre garnie du dojo des epreuves, a la table des pots de couloir.
                    // G92 : le tonneau du campement, a la table abandoned_camp_barrel ; G95 : ceux du dōjō, du couloir et
                    // du carrefour.
                    blocks::TARU => {
                        let table = c.m[i] >> 4;
                        self.chests.entry(p).or_insert_with(|| {
                            let mut rng = shared::util::Rng::new(shared::util::hash(p[0], p[1], p[2], seed.n ^ 0x7072) as u64);
                            shared::rangement::cale(&shared::rangement::TONNEAU, if table == shared::nojuku::BARREL_LOOT {
                                shared::nojuku::barrel_loot(&mut rng)
                            } else {
                                shared::dojo::barrel_loot(table, &mut rng)
                            })
                        });
                    }
                    shared::haniwa::HANIWA => {
                        self.chests.entry(p).or_insert_with(|| {
                            let mut rng = shared::util::Rng::new(shared::util::hash(p[0], p[1], p[2], seed.n ^ 0x7070) as u64);
                            shared::rangement::cale(&shared::rangement::JARRE, vec![Some(shared::shiren::pot_loot(&mut rng))])
                        });
                    }
                    blocks::DISPENSER => {
                        self.chests.entry(p).or_insert_with(|| {
                            let mut slots = vec![None; 9];
                            let table = c.m[i] >> 4 & 3;
                            if seed.gen() >= 4 && table != 0 {
                                // G90 : les pieges du dojo des epreuves, une pile de leur table dans une case tiree.
                                let mut rng = shared::util::Rng::new(shared::util::hash(p[0], p[1], p[2], seed.n ^ 0x7071) as u64);
                                let slot = rng.range(0, 9) as usize;
                                slots[slot] = Some(shared::shiren::trap_loot(table, &mut rng));
                                shared::rangement::caler(&shared::rangement::LANCEUR, &mut slots);
                            } else if seed.gen() >= 4 {
                                let h = shared::util::hash(p[0], p[1], p[2], seed.n ^ 0xA770);
                                for k in 0..1 + h % 2 {
                                    let r = shared::util::hash(p[0], p[1] + k as i32 * 7, p[2], seed.n ^ 0xA771);
                                    let slot = (r % 9) as usize;
                                    let n = 2 + (r / 9) % 6;
                                    let had = slots[slot].as_ref().map_or(0, |s: &shared::items::Stack| s.n as u32);
                                    slots[slot] = Some(shared::items::Stack::new(shared::items::ARROW, (had + n) as u8));
                                }
                            } else {
                                slots[4] = Some(shared::items::Stack::new(shared::items::ARROW, 16));
                            }
                            slots
                        });
                    }
                    // Un foyer par futon : on le compte a son chevet.
                    b if (b == blocks::BED && dim == shared::terre::JAPON || shared::apport::lit_de(b) && shared::terre::sol(dim).is_some()) && c.m[i] & blocks::BED_HEAD != 0 => {
                        self.new_homes.push(p);
                        settled = true;
                    }
                    b if shared::bonsho::est(b) && shared::terre::nation(dim).is_some() => {
                        self.new_bells.push(p);
                        settled = true;
                    }
                    // Un nid de la generation abrite deux ou trois mitsubachi.
                    blocks::BEE_NEST => {
                        self.hives.entry(p).or_insert_with(|| {
                            let n = 2 + (shared::util::hash(p[0], p[1], p[2], seed.n) % 2) as usize;
                            (0..n).map(|k| crate::mobs::abeilles::Occupant { nectar: false, ticks: 300 * k as u32, min: 600, hp: shared::mobs::max_hp(shared::mobs::BEE) }).collect()
                        });
                    }
                    _ => {}
                }
            }
            // Les habitants des structures de la generation 2 : la yamauba et son neko, les captifs de la kamakura.
            if fresh && dim == shared::terre::JAPON {
                let folk = shared::structures::residents(seed, key.0, key.1);
                settled |= !folk.is_empty();
                self.new_guards.extend(folk);
            }
            // Les betes des villages d'un autre pays.
            if let Some(sol) = shared::terre::sol(dim).filter(|_| fresh) {
                let betes = (sol.betes)(seed, key.0, key.1);
                settled |= !betes.is_empty();
                self.new_guards.extend(betes);
            }
            // Les gardes des bastions de Yomi.
            if fresh && dim == shared::terre::YOMI {
                let guards = shared::onigashima::guards(seed, key.0, key.1);
                settled |= !guards.is_empty();
                self.new_guards.extend(guards);
            }
            // Les cristaux reiseki au sommet des aiguilles du Zenith.
            if fresh && dim == shared::terre::TAKAMA {
                for s in shared::ryujin::spikes(seed).iter().filter(|s| s.x.div_euclid(16) == key.0 && s.z.div_euclid(16) == key.1) {
                    let [x, y, z] = s.crystal();
                    self.new_guards.push(([x as f64 + 0.5, y as f64, z as f64 + 0.5], shared::mobs::REISEKI));
                    settled = true;
                }
                // Les sazae-oni de la pagode.
                let sazae = shared::gen::pagoda_guards(seed, key.0, key.1);
                settled |= !sazae.is_empty();
                self.new_guards.extend(sazae);
            }
            for i in springs {
                c.m[i] = 0;
                let p = [key.0 * 16 + (i % 16) as i32, (i / 256) as i32, key.1 * 16 + ((i / 16) % 16) as i32];
                self.eaux.brut.push(p);
            }
            self.reveiller_les_eaux(&c, key);
            for s in (0..shared::chunk::H / 16).filter(|s| c.b.may_hold(*s, |b| b == blocks::FIRE)) {
                for i in (s * 4096..(s + 1) * 4096).filter(|i| c.b[*i] == blocks::FIRE) {
                    self.reveiller_feu([key.0 * 16 + (i % 16) as i32, (i / 256) as i32, key.1 * 16 + ((i / 16) % 16) as i32]);
                }
            }
            // Un chunk peuple est aussitot tenu pour modifie : relu du disque, il ne repeuplera pas.
            let top = top_of(&c);
            self.chunks.insert(key, SChunk { c, modified: settled, top });
            for cy in 0..shared::chunk::H as i32 / 16 {
                self.reveiller_le_bord([key.0, cy, key.1]);
            }
            self.ticks_reviennent(key, |_| true);
            if !pois.is_empty() {
                self.pois.insert(key, pois);
            }
        }
        &self.chunks[&key]
    }

    /// Le haut d'une colonne vu d'au-dessus, pour les cartes ezu (`shared::ezu::column`) : (bloc, hauteur, epaisseur
    /// d'eau), ou None si elle n'est pas chargee.
    pub fn map_column(&self, x: i32, z: i32) -> Option<(blocks::B, i32, i32)> {
        let c = self.chunks.get(&key_of([x, 0, z]))?;
        let (lx, lz) = ((x & 15) as usize, (z & 15) as usize);
        let bloc = |y| c.c.at(lx, y, lz).map_or(blocks::AIR, |b| b.0);
        // Un monde cubique n'a pas de fond : la colonne s'arrete a ses cubes charges, et peut n'avoir rien a montrer.
        if self.cubique {
            // Sous terre, la surface n'est pas chargee : la carte garde ce qu'elle en sait.
            if self.cubes.toits.get(&(x >> 4, z >> 4)).is_some_and(|t| !c.c.a_le_cube(t[lz << 4 | lx].div_euclid(16))) {
                return None;
            }
            return shared::ezu::column_from(bloc, c.top, c.c.y0());
        }
        Some(shared::ezu::column(bloc, c.top))
    }

    /// Le bloc seul ; l'air si la zone n'est pas chargee.
    pub fn bloc_de(&self, p: [i32; 3]) -> blocks::B {
        self.get(p).map_or(blocks::AIR, |x| x.0)
    }

    /// (bloc, metadonnee), ou None si la zone n'est pas chargee.
    pub fn get(&self, p: [i32; 3]) -> Option<(blocks::B, u8)> {
        // La mini-planete : juste au-dela d'une arete, on lit la face voisine.
        let p = if shared::terre::planete(self.dim) && !shared::planete::mini::sur_face(p[0], p[2]) { shared::planete::mini::bloc(p)? } else { p };
        let c = self.chunks.get(&key_of(p))?;
        // Lot C3 : la colonne sait ses bornes (0 a 384 pour un pays, ses cubes charges pour un monde cubique).
        let i = c.c.i((p[0] & 15) as usize, p[1], (p[2] & 15) as usize)?;
        Some((c.c.b[i], c.c.m[i]))
    }

    /// Le bloc `b` (pas l'air) est-il dans la boite de `lo` a `hi` (bornes comprises) ? n° 120 : le chunk n'est cherche qu'une fois par colonne, et une tranche dont la palette ne tient pas
    /// `b` n'est pas lue.
    pub fn box_has(&self, lo: [i32; 3], hi: [i32; 3], b: blocks::B) -> bool {
        debug_assert!(b != blocks::AIR, "l'air hors du monde n'est pas compte");
        for x in lo[0]..=hi[0] {
            for z in lo[2]..=hi[2] {
                let Some(c) = self.chunks.get(&key_of([x, 0, z])) else { continue };
                let (y0, y1) = (lo[1].max(c.c.y0()), hi[1].min(c.c.y1() - 1));
                for cy in y0.div_euclid(16)..=y1.div_euclid(16) {
                    if !c.c.a_le_cube(cy) || !c.c.b.may_hold((cy - c.c.bas) as usize, |k| k == b) {
                        continue;
                    }
                    for y in (cy * 16).max(y0)..=(cy * 16 + 15).min(y1) {
                        if c.c.at((x & 15) as usize, y, (z & 15) as usize).is_some_and(|k| k.0 == b) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// Le plus haut bloc de la colonne (x, z), de H - 1 a 1, qui satisfait `f` : n° 120, le chunk n'est cherche
    /// qu'une fois (et non a chaque bloc, comme le ferait `get`).
    pub fn column_find(&self, x: i32, z: i32, f: impl Fn(blocks::B, u8) -> bool) -> Option<i32> {
        let c = self.chunks.get(&key_of([x, 0, z]))?;
        let (lx, lz) = ((x & 15) as usize, (z & 15) as usize);
        // Un pays s'arrete au-dessus de sa roche-mere (y = 0) ; un monde cubique va jusqu'au bas de ses cubes.
        let bas = if self.cubique { c.c.y0() } else { 1 };
        (bas..c.c.y1()).rev().find(|&y| c.c.at(lx, y, lz).is_some_and(|(b, m)| f(b, m)))
    }

    /// Rien ne change dans l'Astral, sauf ce qui y suit la Terre.
    #[inline]
    pub fn fige(&self) -> bool {
        shared::terre::fige(self.dim) && !self.libre
    }

    pub fn set(&mut self, p: [i32; 3], b: blocks::B, m: u8) -> bool {
        if self.fige() {
            return false;
        }
        // La Terre, pres d'une arete ou du bord d'une couche : la case s'ecrit la ou elle est vraiment, et partout ou on la
        // voit d'ailleurs. Sous le bord d'une couche, un bloc en est quatre de la couche du dessus.
        if shared::terre::globe(self.dim) && shared::planete::globe::pres_du_bord(crate::cubes::cle_de(p)) {
            use shared::planete::globe;
            let mut fait = false;
            for vraie in globe::cases(p) {
                if vraie != p {
                    self.charger_cube(crate::cubes::cle_de(vraie));
                }
                // Un escalier, un rail, une porte : tourne comme la grille ou on le lit.
                let vu = |de: [i32; 3], vers: [i32; 3], m: u8| shared::hinagata::turn_couture(b, m, globe::quarts(de, vers));
                let m = vu(p, vraie, m);
                fait |= self.set_ici(vraie, b, m);
                for q in globe::reflets(vraie) {
                    if self.cube_charge(crate::cubes::cle_de(q)) {
                        self.set_ici(q, b, vu(vraie, q, m));
                        let derriere = self.cubes.derriere.entry(crate::cubes::cle_de(q)).or_default();
                        if !derriere.contains(&crate::cubes::cle_de(vraie)) {
                            derriere.push(crate::cubes::cle_de(vraie));
                        }
                    }
                }
            }
            return fait;
        }
        self.set_ici(p, b, m)
    }

    fn set_ici(&mut self, p: [i32; 3], b: blocks::B, m: u8) -> bool {
        // La roche-mere d'un pays (y = 0) ne se change pas ; un monde cubique n'a pas de fond.
        if p[1] < 1 && !self.cubique {
            return false;
        }
        let Some(p) = (if shared::terre::planete(self.dim) && !shared::planete::mini::sur_face(p[0], p[2]) { shared::planete::mini::bloc(p) } else { Some(p) }) else { return false };
        self.encoded.remove(&key_of(p));
        let Some(c) = self.chunks.get_mut(&key_of(p)) else { return false };
        let Some(i) = c.c.i((p[0] & 15) as usize, p[1], (p[2] & 15) as usize) else { return false };
        // Un bloc gorge d'eau qui s'en va laisse sa source (Level.removeBlock) ; celui qui le remplace et ne garde pas
        // l'eau la chasse (voir `shared::mizu`).
        let dried = c.c.wet_i(i) && !shared::mizu::holds(b, m);
        let (b, m) = if dried && b == blocks::AIR { (blocks::WATER, 0) } else { (b, m) };
        if c.c.b[i] == b && c.c.m[i] == m && !dried {
            return true;
        }
        let old = c.c.b[i];
        // L'eau d'a cote l'apprend ; celle qui etait la doit passer ailleurs (voir `eaux`).
        if !self.eaux_coulent && !self.hiver.pose {
            self.eaux.brut.push(p);
            if shared::liquide::liquide(old) && old != b && !blocks::holds_fluid(b) && shared::liquide::hauteur(old, c.c.m[i]) > 0.0 {
                self.eaux.chasse.push((p, old, c.c.m[i]));
            }
        }
        if b != blocks::AIR && p[1] > c.top {
            c.top = p[1];
        }
        c.c.b[i] = b;
        c.c.m[i] = m;
        c.modified = true;
        if self.cubique {
            let k = [p[0] >> 4, p[1].div_euclid(16), p[2] >> 4];
            // (La neige de la saison se recalcule : elle ne se sauve pas.)
            if self.hiver.pose {
                self.cubes.emballes.remove(&k);
            } else {
                self.cubes.change(k);
            }
        }
        // G105 : un ancien bloc accroche pose (une commande, un hinagata) deviendra une entite (voir `kakeru`).
        if (shared::tokonoma::TOKONOMA..=shared::kakejiku::KAKEJIKU).contains(&b) {
            self.old_hangings.push((p, b, m, None));
        }
        // Un autre bloc a cette place : la parure de l'ancien (les motifs d'une banniere) s'en va avec lui ; l'eau qu'il
        // gardait reste si le nouveau la garde.
        let art_gone = old != b && c.c.clear_art(i);
        if (dried && c.c.set_wet_i(i, false)) || art_gone {
            self.art_changes.push((p, c.c.raw_art(i)));
        }
        // De meme l'ecrit d'un panneau ; le kanban qui passe du pied au mur n'existe pas, tout autre bloc l'efface.
        if old != b && c.c.text.remove(&(i as u32)).is_some() {
            self.text_changes.push((p, String::new()));
        }
        if old != b && shared::portail::mene(old).is_some() {
            self.voiles_tombes.push(p);
        }
        // Un circuit, un poste de travail n'ont qu'une adresse : la vraie (voir `coutures`).
        let ici = !shared::terre::globe(self.dim) || shared::planete::globe::bloc(p) == Some(p);
        if ici && (is_poi(old, 255) || is_poi(b, m)) {
            let list = self.pois.entry(key_of(p)).or_default();
            list.retain(|q| *q != p);
            if is_poi(b, m) {
                list.push(p);
            }
        }
        if ici && (blocks::is_signal(old) || blocks::is_signal(b)) {
            if blocks::is_signal(b) {
                self.signal.insert(p);
            } else {
                self.signal.remove(&p);
            }
            self.signal_spots.push(p);
        }
        if ici {
            self.science.change(p, old, b);
        }
        self.changes.push((p, b, m));
        // L'eau qui monte ou baisse dans sa case ne regarde pas ses voisins.
        if !(self.eaux_coulent && old == b || self.hiver.pose) {
            self.updates.push_back(p);
        }
        if self.cubique {
            self.toit_suit(p, b);
        }
        true
    }

    /// Lot C7 : la couche juste au-dessus de la plus haute qu'on puisse lire dans la colonne (x, z) : H dans un pays, le
    /// haut de ses cubes charges dans un monde cubique (0 s'il n'y en a aucun). Ce qui cherche le dessus d'une colonne
    /// part de la, en descendant.
    pub fn haut(&self, x: i32, z: i32) -> i32 {
        if !self.cubique {
            return H as i32;
        }
        self.chunks.get(&(x >> 4, z >> 4)).filter(|c| !c.c.presents.is_empty()).map_or(0, |c| c.c.y1())
    }

    /// Lot C7 : la couche juste au-dessus de la plus haute ou une plante peut pousser : H dans un pays ; sans fin dans
    /// un monde cubique, ou c'est un cube non charge (illisible, compte pour plein) qui l'arrete.
    pub fn plafond(&self) -> i32 {
        if self.cubique {
            1 << 30
        } else {
            H as i32
        }
    }

    /// Lot C7 : la plus basse couche du monde : 0 dans un pays, sans fin dans un monde cubique.
    pub fn plancher(&self) -> i32 {
        if self.cubique {
            -(1 << 30)
        } else {
            0
        }
    }

    /// Lot C7 : la couche `y` est-elle dans la hauteur du monde ? Toujours dans un monde cubique.
    pub fn dans_la_hauteur(&self, y: i32) -> bool {
        self.cubique || (0..H as i32).contains(&y)
    }

    /// L'indice de la case `p` dans sa colonne chargee (lot C7 : a n'importe quelle hauteur dans un monde cubique ; de 0 a
    /// H dans un pays), si son cube est la.
    fn case(&self, p: [i32; 3]) -> Option<(&SChunk, usize)> {
        let c = self.chunks.get(&key_of(p))?;
        Some((c, c.c.i((p[0] & 15) as usize, p[1], (p[2] & 15) as usize)?))
    }

    /// Une parure, une eau gardee ou un ecrit a change dans la case `p` : sa colonne est a sauver (son cube, dans un monde
    /// cubique) et a renvoyer.
    fn case_changee(&mut self, p: [i32; 3]) {
        self.encoded.remove(&key_of(p));
        if let Some(c) = self.chunks.get_mut(&key_of(p)) {
            c.modified = true;
        }
        if self.cubique {
            let k = [p[0] >> 4, p[1].div_euclid(16), p[2] >> 4];
            if self.hiver.pose {
                self.cubes.emballes.remove(&k);
            } else {
                self.cubes.change(k);
            }
        }
    }

    /// La parure du bloc pose en `p` (les motifs d'une banniere nobori ; 0 : aucune).
    pub fn art(&self, p: [i32; 3]) -> u64 {
        self.case(p).map_or(0, |(c, i)| c.c.raw_art(i) & !shared::mizu::WET)
    }

    /// Donne sa parure au bloc pose en `p`, ou la lui retire (0).
    pub fn set_art(&mut self, p: [i32; 3], art: u64) {
        if self.fige() {
            return;
        }
        let Some((_, i)) = self.case(p) else { return };
        let c = self.chunks.get_mut(&key_of(p)).unwrap();
        let raw = (art & !shared::mizu::WET) | (c.c.raw_art(i) & shared::mizu::WET);
        if c.c.put_raw(i, raw) {
            self.case_changee(p);
            self.art_changes.push((p, raw));
        }
    }

    /// Le bloc pose en `p` garde de l'eau dans sa case (voir `shared::mizu`).
    pub fn wet(&self, p: [i32; 3]) -> bool {
        self.case(p).is_some_and(|(c, i)| c.c.wet_i(i))
    }

    /// Gorge d'eau le bloc pose en `p`, s'il peut la garder, ou l'en vide. Ses voisins l'apprennent comme d'un bloc
    /// change. Vrai si quelque chose a change.
    pub fn set_wet(&mut self, p: [i32; 3], wet: bool) -> bool {
        if p[1] < 1 && !self.cubique || self.fige() {
            return false;
        }
        let Some((_, i)) = self.case(p) else { return false };
        let c = self.chunks.get_mut(&key_of(p)).unwrap();
        if wet && !shared::mizu::holds(c.c.b[i], c.c.m[i]) {
            return false;
        }
        if !c.c.set_wet_i(i, wet) {
            return false;
        }
        let raw = c.c.raw_art(i);
        self.case_changee(p);
        self.art_changes.push((p, raw));
        self.updates.push_back(p);
        self.eaux.brut.push(p);
        if wet {
            self.eaux.chasse.retain(|x| x.0 != p);
        }
        true
    }

    /// La case telle que les corps et les fluides la sentent : un bloc gorge d'eau y compte pour une source d'eau.
    pub fn liquid(&self, p: [i32; 3]) -> Option<(blocks::B, u8)> {
        if self.wet(p) {
            Some((blocks::WATER, 0))
        } else {
            self.get(p)
        }
    }

    /// De l'eau dans cette case, libre ou gardee dans un bloc.
    pub fn water(&self, p: [i32; 3]) -> bool {
        self.liquid(p).is_some_and(|(b, _)| b == blocks::WATER)
    }

    /// L'ecrit du bloc pose en `p` (le texte d'un panneau, voir `shared::kanban`), s'il en porte un.
    pub fn text(&self, p: [i32; 3]) -> Option<&str> {
        self.case(p).and_then(|(c, i)| c.c.text.get(&(i as u32)).map(String::as_str))
    }

    /// Donne son ecrit au bloc pose en `p`, ou le lui retire (vide).
    pub fn set_text(&mut self, p: [i32; 3], text: &str) {
        if self.fige() {
            return;
        }
        let Some((_, i)) = self.case(p) else { return };
        let c = self.chunks.get_mut(&key_of(p)).unwrap();
        let i = i as u32;
        let change = if text.is_empty() {
            c.c.text.remove(&i).is_some()
        } else if c.c.text.get(&i).is_some_and(|t| t == text) {
            false
        } else {
            c.c.text.insert(i, text.to_string());
            true
        };
        if change {
            self.case_changee(p);
            self.text_changes.push((p, text.to_string()));
        }
    }

    /// Planifie un tick du bloc `b` en `p` dans `delay` ticks (priorite 0 normale, negative plus tot dans le
    /// meme tick), sauf s'il en a deja un en attente.
    pub fn schedule(&mut self, p: [i32; 3], b: blocks::B, delay: u64, priority: i8) {
        if !shared::terre::fige(self.dim) && self.ticked.insert((p, b)) {
            self.tick_seq += 1;
            self.ticks.insert((self.now + delay.max(1), priority, self.tick_seq), (p, b));
        }
    }

    /// Les ticks mis de cote pendant l'absence de ces hauteurs d'une colonne reprennent au tick suivant.
    pub(crate) fn ticks_reviennent(&mut self, key: (i32, i32), ici: impl Fn(i32) -> bool) {
        let Some(l) = self.parked.get_mut(&key) else { return };
        let retour: Vec<_> = l.extract_if(.., |t| ici(t.1[1])).collect();
        if l.is_empty() {
            self.parked.remove(&key);
        }
        for (priority, p, b) in retour {
            self.tick_seq += 1;
            self.ticks.insert((self.now + 1, priority, self.tick_seq), (p, b));
        }
    }

    /// Un feu relu du disque brule encore : son prochain tick ne s'y trouvait pas.
    pub(crate) fn reveiller_feu(&mut self, p: [i32; 3]) {
        self.schedule(p, blocks::FIRE, 30 + (p[0] ^ p[1] ^ p[2]).rem_euclid(10) as u64, 0);
    }

    /// Confie le chunk au fil d'ecriture : le jeu n'attend pas le disque (voir `disque::ecrire_chunk_plus_tard`).
    fn write_chunk(&self, key: (i32, i32), c: &SChunk) {
        if let Some(p) = self.chunk_path(key) {
            // L'encodage deja fait pour le reseau sert aussi ; sinon (n° 138), le fil d'ecriture encode une copie du
            // chunk (ses tranches partagees) ; la compression se fait la-bas aussi.
            match self.encoded.get(&key) {
                Some(e) => disque::ecrire_chunk_plus_tard(p, e.clone()),
                None => disque::ecrire_chunk_copie_plus_tard(p, c.c.clone()),
            }
        }
    }

    /// Libere les chunks que personne ne regarde, en sauvant ceux qui ont change.
    pub fn unload_unused(&mut self, mut used: impl FnMut(&(i32, i32)) -> bool) {
        // Un monde cubique se decharge cube par cube (`decharger_cubes`).
        if self.cubique {
            return;
        }
        let drop: Vec<(i32, i32)> = self.chunks.keys().filter(|k| !used(k)).copied().collect();
        if !drop.is_empty() && !self.eaux_dorment() {
            let gone: HashSet<(i32, i32)> = drop.iter().copied().collect();
            self.eaux_rendre(|p| gone.contains(&(p[0] >> 4, p[2] >> 4)));
        }
        // Les chunks generes d'avance que plus personne n'attend s'en vont aussi.
        self.pregen.retain(|k, _| used(k));
        // Les blocs de circuit des chunks qui partent ne sont plus parcourus (la liste ne faisait que grandir) ; ils
        // reviennent avec leur chunk (voir `ensure`).
        if !drop.is_empty() {
            let gone: HashSet<(i32, i32)> = drop.iter().copied().collect();
            self.signal.retain(|p| !gone.contains(&(p[0] >> 4, p[2] >> 4)));
        }
        for key in drop {
            self.pois.remove(&key);
            self.encoded.remove(&key);
            if let Some(c) = self.chunks.remove(&key) {
                if c.modified {
                    self.write_chunk(key, &c);
                    self.note_written(key);
                }
            }
        }
    }

    /// Ecrit tout ce qui a change depuis la derniere sauvegarde.
    pub fn save(&mut self, mobs: Vec<MobSave>) {
        let Some(dir) = self.dir.clone() else { return };
        self.eaux_au_net();
        self.ecrire_les_laves(&dir);
        crate::tamashii::ecrire_des_cases(&dir, "foyers", self.dim, &self.foyers);
        crate::tamashii::ecrire_des_cases(&dir, "composts", self.dim, &self.composts);
        // Lot C6 : un monde cubique sauve ses cubes changes dans sa base, pas ses colonnes.
        if self.cubique {
            self.sauver_cubes();
        }
        let keys: Vec<(i32, i32)> = self.chunks.iter().filter(|(_, c)| c.modified && !self.cubique).map(|(k, _)| *k).collect();
        for key in keys {
            if let Some(c) = self.chunks.get_mut(&key) {
                // Ce qui a ete deplie par les changements et redevenu uniforme se replie.
                c.c.compact();
            }
            self.write_chunk(key, &self.chunks[&key]);
            self.note_written(key);
            if let Some(c) = self.chunks.get_mut(&key) {
                c.modified = false;
            }
        }
        crate::fromage::ecrire(&dir, self.dim, &self.caves);
        crate::terroir::ecrire(&dir, self.dim, &self.champs);
        crate::gibier::ecrire(&dir, self.dim, &self.gibier);
        let save = WorldSave {
            weather: self.weather,
            day: self.day,
            seed: self.seed,
            time: self.time,
            furnaces: self.furnaces.iter().map(|(k, v)| (*k, v.clone())).collect(),
            chests: self.chests.iter().map(|(k, v)| (*k, v.clone())).collect(),
            mobs,
            brewers: self.brewers.iter().map(|(k, v)| (*k, *v)).collect(),
            hives: self.hives.iter().map(|(k, v)| (*k, v.clone())).collect(),
            furnace_xp: self.furnace_xp.iter().map(|(k, v)| (*k, *v)).collect(),
            extra: self.extra.iter().copied().chain(self.inhabited.iter().filter(|(_, t)| **t > 0).map(|(k, t)| (INHABITED, pack_inhabited(*k, *t)))).collect(),
            marks: std::mem::take(&mut self.mob_marks),
            traits: std::mem::take(&mut self.mob_traits),
        };
        match bincode::serialize(&save) {
            Ok(body) => {
                let mut data = MAGIC.to_vec();
                data.extend(body);
                disque::ecrire_en_gardant_plus_tard(dir.join(Self::meta_name(self.dim)), data);
            }
            Err(e) => eprintln!("Echec de la sauvegarde du monde : {e}"),
        }
    }

    /// Sauvegarde d'un joueur, rangee sous l'identifiant de son compte.
    pub fn player_file(&self, account: &shared::account::Id) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join("joueurs").join(format!("{}.bin", shared::account::format_id(account))))
    }

    /// Ancien emplacement, du temps ou un joueur n'etait connu que par son pseudo.
    pub fn player_path(&self, name: &str) -> Option<PathBuf> {
        let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        self.dir.as_ref().map(|d| d.join("joueurs").join(format!("{safe}.bin")))
    }
}

impl BlockSource for World {
    fn cell(&self, x: i32, y: i32, z: i32) -> Option<(blocks::B, u8)> {
        if !self.cubique && (y < 0 || y >= H as i32) {
            return Some((blocks::AIR, 0));
        }
        self.get([x, y, z])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// n° 120 : `box_has`, qui saute les tranches dont la palette ne tient pas le bloc, trouve ce que trouve la
    /// lecture de chaque case.
    #[test]
    fn box_has_trouve_ce_que_trouve_chaque_case() {
        let mut w = World::open(77, None, 0);
        for dz in -1..=1 {
            for dx in -1..=1 {
                w.ensure((dx, dz));
            }
        }
        let rare = shared::flowers::KURO_HIGANBANA;
        for i in 0..30 {
            let (x, z) = ((i * 7) % 40 - 20, (i * 11) % 40 - 20);
            let top = w.column_find(x, z, |b, _| b != blocks::AIR).unwrap_or(64);
            w.set([x, top + 1, z], rare, 0);
        }
        let mut rng = shared::util::Rng::new(3);
        for _ in 0..3000 {
            let (x, z) = (rng.range(-24, 24), rng.range(-24, 24));
            let top = w.column_find(x, z, |b, _| b != blocks::AIR).unwrap_or(64);
            let lo = [x, top + rng.range(-3, 3), z];
            let hi = [x + rng.range(0, 3), lo[1] + rng.range(0, 3), z + rng.range(0, 3)];
            for b in [rare, blocks::STONE, blocks::WATER] {
                let naive = (lo[1]..=hi[1]).any(|y| (lo[2]..=hi[2]).any(|z| (lo[0]..=hi[0]).any(|x| w.get([x, y, z]).unwrap_or((blocks::AIR, 0)).0 == b)));
                assert_eq!(w.box_has(lo, hi, b), naive, "{lo:?} {hi:?} {b}");
            }
        }
    }

    /// n° 120 : les cases qu'`ensure` examine (`marks_of`) couvrent tout ce que son ancien parcours de chaque bloc
    /// retenait, quelle que soit la metadonnee.
    #[test]
    fn les_cases_a_examiner_couvrent_l_ancien_parcours() {
        let old = |b: blocks::B, m: u8| {
            (shared::tokonoma::TOKONOMA..=shared::kakejiku::KAKEJIKU).contains(&b)
                || (matches!(b, blocks::WATER | blocks::LAVA) && m == gen::SPRING)
                || (b != 0
                    && (is_poi(b, m)
                        || blocks::is_signal(b)
                        || matches!(b, blocks::CHEST | blocks::BED | blocks::YAKUEN)
                        || (b == shared::haniwa::HANIWA && m & shared::shiren::POT_LOOT != 0)
                        || (b == blocks::TARU && matches!(m >> 4, shared::nojuku::BARREL_LOOT | shared::dojo::BARREL_CORRIDOR | shared::dojo::BARREL_INTERSECTION))))
        };
        for b in 0..4096 {
            for m in 0..=255u8 {
                assert!(!old(b, m) || worth_a_look(b), "bloc {b}, meta {m}");
            }
        }
        // Et dans un chunk : les cases retenues, dans l'ordre.
        let mut c = gen::generate(0, gen::Seed::current(7), 2, 3);
        c.set(4, 150, 6, blocks::LEVER);
        let m = marks_of(&c);
        assert!(m.windows(2).all(|w| w[0] < w[1]));
        let all: Vec<u32> = (0..c.b.len() as u32).filter(|&i| old(c.b[i as usize], c.m[i as usize])).collect();
        assert!(!all.is_empty() && all.iter().all(|i| m.binary_search(i).is_ok()));
    }

    /// n° 120 : un chunk sauve, lu par la reserve hors du fil du jeu, arrive comme lu sur place.
    #[test]
    fn un_chunk_lu_par_la_reserve_arrive_comme_lu_sur_place() {
        let d = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-chunk-reserve"));
        let _ = fs::remove_dir_all(&d);
        let mut w = World::open(1234, Some(d.clone()), 0);
        w.ensure((1, 1));
        assert!(w.set([20, 150, 21], blocks::LEVER, 0));
        assert!(w.set([22, 150, 21], blocks::GOLD_BLOCK, 0));
        w.unload_unused(|_| false);
        disque::attendre();
        // Sur place.
        let mut a = World::open(1234, Some(d.clone()), 0);
        a.ensure((1, 1));
        // Par la reserve.
        let mut b = World::open(1234, Some(d.clone()), 0);
        b.ask((1, 1));
        let t = std::time::Instant::now();
        while !b.at_hand((1, 1)) && t.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            b.take_generated();
        }
        assert!(b.at_hand((1, 1)), "prepare par la reserve");
        b.ensure((1, 1));
        assert_eq!(b.get([22, 150, 21]), Some((blocks::GOLD_BLOCK, 0)));
        assert_eq!(a.chunks[&(1, 1)].c.encode(), b.chunks[&(1, 1)].c.encode());
        assert_eq!(a.signal, b.signal);
        assert!(b.signal.contains(&[20, 150, 21]));
        let _ = fs::remove_dir_all(&d);
    }

    /// Un monde sauve, abime sur le disque puis rouvert : rien n'est ecrase sans laisser de trace, et le
    /// fichier du monde repart de sa version precedente.
    #[test]
    fn sauvegarde_abimee_jamais_ecrasee() {
        let d = std::env::temp_dir().join(format!("epicube-monde-abime-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let mut w = World::open(1234, Some(d.clone()), 0);
        w.ensure((0, 0));
        let p = [3, 200, 5];
        assert!(w.set(p, blocks::STONE, 0));
        w.save(Vec::new());
        // Le fil d'ecriture n'ecrit que la derniere version d'un fichier : la premiere doit etre sur le disque.
        disque::attendre();
        // Deuxieme sauvegarde : la premiere version du fichier du monde est gardee de cote.
        w.time = 0.3;
        w.save(Vec::new());
        // Les chunks partent au fil d'ecriture : on les attend sur le disque avant de l'abimer.
        disque::attendre();
        assert!(d.join("monde.bin.prec").exists());
        assert!(fs::read_dir(&d).unwrap().flatten().all(|f| !f.file_name().to_string_lossy().ends_with(".tmp")));

        // Le disque abime le chunk et le fichier du monde.
        let chunk = d.join("c_0_0.bin");
        fs::write(&chunk, b"abime").unwrap();
        fs::write(d.join("monde.bin"), b"abime").unwrap();
        let mut w = World::open(999, Some(d.clone()), 0);
        assert_eq!(w.seed, 1234, "la graine doit venir de la version precedente du monde");
        w.ensure((0, 0));
        assert_eq!(fs::read(d.join("c_0_0.bin.illisible")).unwrap(), b"abime", "le chunk abime doit etre garde");
        assert_eq!(fs::read(d.join("monde.bin.illisible")).unwrap(), b"abime");
        let _ = fs::remove_dir_all(&d);
    }

    /// E1 : un monde neuf est de la generation 2 et la garde ; un monde d'avant (sans fichier de generation) reste de
    /// la premiere.
    #[test]
    fn each_world_keeps_its_generation() {
        let d = std::env::temp_dir().join(format!("epicube-monde-generation-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let mut w = World::open(55, Some(d.clone()), 0);
        assert_eq!((w.gen, w.graine().sea()), (shared::gen::GEN, 127));
        w.save(Vec::new());
        assert_eq!(World::open(55, Some(d.clone()), 0).gen, shared::gen::GEN);
        fs::remove_file(d.join(GEN_MARK)).unwrap();
        let w = World::open(55, Some(d.clone()), 0);
        assert_eq!((w.gen, w.graine().sea()), (1, 120));
        assert_eq!(fs::read_to_string(d.join(GEN_MARK)).unwrap(), "1");
        let _ = fs::remove_dir_all(&d);
    }

    /// G14 : la graine saisie entiere (`graine.txt`, 64 bits) nourrit la generation 3 ; celle d'un autre monde (qui ne
    /// se reduit pas a la sienne) est ignoree.
    #[test]
    fn the_world_reads_its_whole_seed() {
        let d = std::env::temp_dir().join(format!("epicube-monde-graine-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let full: i64 = -4_172_144_997_891_541_234;
        let n = shared::seed::fold(full);
        fs::write(d.join("graine.txt"), full.to_string()).unwrap();
        let w = World::open(n, Some(d.clone()), 0);
        assert_eq!((w.full, w.graine().full, w.graine().n), (full, full as u64, n));
        let w = World::open(n.wrapping_add(1), Some(d.clone()), 0);
        assert_eq!(w.full, n.wrapping_add(1) as i64);
        let _ = fs::remove_dir_all(&d);
    }

    /// E4 : les sources posees par la generation perdent leur marque au chargement, et le moteur des eaux les prend : elles coulent.
    #[test]
    fn springs_flow_when_their_chunk_loads() {
        let mut w = World::open(7, None, 0);
        let key = (0..40)
            .map(|k| (k * 3 - 60, k % 7 - 3))
            .find(|&(cx, cz)| shared::gen::generate(0, w.graine(), cx, cz).m.iter().zip(shared::gen::generate(0, w.graine(), cx, cz).b.iter()).any(|(m, b)| *m == shared::gen::SPRING && *b == blocks::WATER))
            .expect("une source");
        w.ensure(key);
        let c = &w.chunks[&key].c;
        assert!(!c.m.iter().any(|m| *m == shared::gen::SPRING));
        assert!(!w.eaux.brut.is_empty() || w.eaux_actives() > 0);
    }

    /// Un monde ecrit avant la version 0.14 porte l'en-tete VX64 : il se lit toujours.
    #[test]
    fn mondes_d_avant_la_014() {
        let chests: Vec<([i32; 3], Vec<Slot>)> = vec![([1, 2, 3], vec![None; 27])];
        let old = (4242u32, 0.4f64, Vec::<([i32; 3], Furnace)>::new(), chests, Vec::<MobSave>::new());
        let mut data = MAGIC_V4.to_vec();
        data.extend(bincode::serialize(&old).unwrap());
        let s = read_save(&data).expect("monde VX64");
        assert_eq!((s.seed, s.chests.len()), (4242, 1));
    }

    /// Un monde VX70 (avant la laisse) se lit toujours : ses creatures n'ont pas de laisse.
    #[test]
    fn mondes_d_avant_la_laisse() {
        let head = (13u8, [1.5f64, 70.0, 2.5], 20.0f64, 0.0f64, 0.5f64, Vec::<Slot>::new(), 3i32, [0.0f64; 2], None::<i32>, false, Some("ab".to_string()), false, Vec::<Slot>::new(), 2u8, 0u8, 7i32);
        let mob = (head, ([20.0f64, 0.2, 0.7], None::<String>));
        let old = (
            99u32,
            0.25f64,
            Vec::<([i32; 3], Furnace)>::new(),
            Vec::<([i32; 3], Vec<Slot>)>::new(),
            vec![mob],
            crate::meteo::Weather::default(),
            4u64,
            Vec::<([i32; 3], crate::remedes::Brewer)>::new(),
            Vec::<([i32; 3], f64)>::new(),
            Vec::<([i32; 3], Vec<crate::mobs::abeilles::Occupant>)>::new(),
        );
        let mut data = MAGIC_V10.to_vec();
        data.extend(bincode::serialize(&old).unwrap());
        let s = read_save(&data).expect("monde VX70");
        assert_eq!((s.seed, s.day, s.mobs.len()), (99, 4, 1));
        let m = &s.mobs[0];
        assert_eq!((m.kind, m.fuel, m.owner.as_deref(), m.variant, m.temper, m.stats, m.leash.clone()), (13, 3, Some("ab"), 2, 7, [20.0, 0.2, 0.7], None));
    }
}

/// Un lieu que les villageois recherchent : un poste de travail, la tete d'un futon (la meta de l'ancien bloc
/// n'est plus connue quand il est remplace : 255 laisse passer tout futon) ; et le phare tōrō, qui agit dans les
/// chunks charges (voir `toro`).
/// Un bloc qui peut etre un lieu (`is_poi`), quelle que soit sa metadonnee.
fn poi_block(b: blocks::B) -> bool {
    shared::trade::profession_of_site(b).is_some() || b == blocks::ABYSS_PORTAL || shared::bonsho::est(b) || b == shared::toro::TORO || b == shared::kanju::KANJU || shared::sasayaki::is_sensor(b) || b == shared::sasayaki::SAKEBI || shared::dyes::futon_color(b).is_some() || b == blocks::BED || shared::apport::lit_de(b)
}

pub fn is_poi(b: blocks::B, m: u8) -> bool {
    // Le voile des torii aussi, que l'on cherche en arrivant d'un autre monde (PoiTypes.NETHER_PORTAL).
    shared::trade::profession_of_site(b).is_some() || b == blocks::ABYSS_PORTAL || shared::bonsho::est(b) || b == shared::toro::TORO || b == shared::kanju::KANJU || shared::sasayaki::is_sensor(b) || b == shared::sasayaki::SAKEBI || (shared::dyes::futon_color(b).is_some() || b == blocks::BED || shared::apport::lit_de(b)) && (m == 255 || m & blocks::BED_HEAD != 0 || m & blocks::BED_PAIR == 0)
}

/// Un lieu de travail recense de ce bloc.
pub fn is_job_site(b: blocks::B) -> bool {
    shared::trade::profession_of_site(b).is_some()
}
