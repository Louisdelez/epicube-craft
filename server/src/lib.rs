//! Serveur Epicube Craft : fait autorite sur le monde, les inventaires et la survie.
pub mod accounts;
mod air;
mod lieu;
mod gens;
mod mineraux;
mod cordee;
mod correspondances;
mod horlogerie;
mod heros;
mod croisees;
#[cfg(test)]
mod equilibre;
mod chrono;
mod akagane;
mod arbres;
mod astral;
mod banniere;
mod grille;
mod reseau;
mod bateau;
mod blessure;
mod champs;
mod fromage;
mod terroir;
mod etable;
mod organisme;
mod vivres;
mod gibier;
mod suisse_glace;
mod chat;
mod chaudron;
mod chute;
mod combat;
mod commandes;
mod croissance;
mod disque;
mod farm;
mod feu;
mod garde;
mod mains;
mod portes;
mod golem;
mod kanban;
mod lanceur;
mod lumiere;
mod maconnerie;
mod rangement;
mod ishikiri;
mod kendai;
mod shodana;
mod soshi;
mod jubako;
mod kinchaku;
mod nafuda;
mod toro;
mod sasayaki;
mod radio;
mod science;
mod ateliers;
mod engins;
mod celeste;
mod hagoromo;
mod hanabi;
mod ryujin_me;
mod shiren;
mod glycine;
mod hoiban;
mod ezu;
mod sango;
mod kaimen;
mod kanju;
mod awa;
mod shonyu;
mod suisho;
mod goke;
mod kanketsu;
mod hachi;
mod hakkutsu;
mod haniwa;
mod kagami;
mod makie;
mod kekkai;
mod emaki;
mod kiroku;
mod recueil;
mod kyokai;
mod ema;
mod hinagata;
mod meirei;
mod kazari;
mod repere;
mod kumiki;
mod kensa;
mod ashiba;
mod kubi;
mod donjons_suisses;
mod suisse_alpage;
mod suisse_objets;
mod epreuve;
mod fiche;
mod contenu;
mod paquets;
mod kakeru;
mod chikuonki;
mod bonsho;
mod shinbitsu;
mod meteo;
mod naissance;
mod naissance_terre;
mod pays;
mod peche;
mod mobs;
mod tour;
pub mod partage;
mod mods;
mod orbes;
mod remedes;
pub mod party;
mod attelage;
mod horaires;
mod trains;
mod commune;
mod bourgs;
mod reel;
mod contes;
mod fetes_alpes;
mod jeux_alpes;
mod passeurs;
mod table;
mod fetes;
mod jeux;
mod portail;
mod vie;
mod rails;
mod realms;
mod tamashii;
mod mizu;
mod signal;
mod tana;
mod nouka;
mod sommeil;
mod sim;
mod telesieges;
mod tempete;
mod avalanches;
mod verger;
mod village;
mod yomi;
#[cfg(test)]
mod recale;
mod wagons;
mod world;
mod cubes;
mod coutures;
mod vue_cubique;
pub mod planete;
mod ordres;
mod executer;
mod tableau;
mod equipes;
mod donnees;
mod outils;
mod fonctions;
#[cfg(test)]
mod geant;
#[cfg(test)]
mod temoin;
#[cfg(test)]
mod vieux_mondes_essais;
#[cfg(test)]
mod liens_essais;
mod admin;

use glam::DVec3 as Vec3;
use serde::{Deserialize, Serialize};
use shared::terre::{Terre, JAPON, TAKAMA, YOMI};
use shared::blocks::{self, AIR, CRAFT, FURNACE, LAVA, WATER};
use shared::chunk::H;
use shared::craft;
use shared::items::{self, add_to, Slot, Stack};
use shared::physics::d::step_drop;
use shared::proto::{act, queue_msg, read_msg, ClientMsg, ServerMsg, SlotRef, WindowKind, PROTOCOL_VERSION};
use shared::util::Rng;
use shared::{gen, TPS};
use std::collections::{HashMap, HashSet};
use std::io::{BufReader, BufWriter, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};
use world::World;

/// Chunks envoyes a chaque joueur par tick, au maximum.
const CHUNKS_PER_TICK: usize = 12;
/// n° 117 : les ticks sans joueur apres lesquels les entites d'une dimension dorment (Minecraft, Horizon : 300).
const EMPTY_TICKS: u32 = 300;
/// Comme Horizon : jusqu'a 128 chunks de vrais chunks autour du joueur d'une partie solo et de l'hote ; un serveur
/// dedie, ou chacun charge ses chunks, garde 32 par joueur.
const MAX_VIEW: i32 = 128;
const SHARED_VIEW: i32 = 32;
/// Dans une partie hebergee par un joueur (souvent un portable ou un telephone), les visiteurs voient et font vivre
/// au plus ces distances : un visiteur a 32 chargeait a lui seul 3 600 chunks (pres d'un gigaoctet) chez l'hote.
const HOSTED_VIEW: i32 = 12;
const HOSTED_SIM: i32 = 10;
const REACH: f64 = 7.0;
const DT: f64 = 1.0 / TPS as f64;

enum Event {
    Join(u32, TcpStream),
    Msg(u32, ClientMsg),
    Leave(u32),
    Shutdown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Win {
    None,
    Inventory,
    Table,
    Furnace([i32; 3]),
    Chest([i32; 3]),
    /// Echange avec le villageois de cet identifiant.
    Trade(u32),
    /// Autel d'enchantement pose a cet endroit.
    Enchant([i32; 3]),
    /// Enclume, et meule toishi, posees a cet endroit.
    Anvil([i32; 3]),
    Grindstone([i32; 3]),
    /// Alambic yakuen pose a cet endroit (ses cinq cases sont celles d'un coffre).
    Brewing([i32; 3]),
    /// Le coffre (ou la tremie) d'un vehicule : daihachi a malle, daihachi-entonnoir, fune a malle.
    Cart(u32),
    /// Le harnachement d'une monture : selle, bajo, malle (voir `mobs::montures`).
    Mount(u32),
    /// Metier hataori pose a cet endroit : la banniere, la teinture et le katagami dans les cases d'artisanat 0 a 2.
    Loom([i32; 3]),
    /// Ishikiri-dai pose a cet endroit : la pierre dans la case d'artisanat 0.
    Ishikiri([i32; 3]),
    /// Kajiba posee a cet endroit : le gabarit, la piece et le metal dans les cases d'artisanat 0 a 2.
    Kajiba([i32; 3]),
    /// Phare tōrō pose a cet endroit : le paiement dans la case d'artisanat 0.
    Toro([i32; 3]),
    /// Ezu-dai pose a cet endroit : l'ezu dessine et ce qu'on y ajoute dans les cases d'artisanat 0 et 1.
    Ezudai([i32; 3]),
    /// Shinbitsu pose a cet endroit : ses cases sont celles du joueur (`Client::ender`).
    Shinbitsu([i32; 3]),
    /// Malle jumelle posee a cet endroit : ses cases sont celles de sa paire (`vie.malles`).
    Jumelle([i32; 3], u64),
}

impl Win {
    fn kind(self) -> WindowKind {
        match self {
            Win::None => WindowKind::None,
            Win::Inventory => WindowKind::Inventory,
            Win::Table => WindowKind::Table,
            Win::Furnace(_) => WindowKind::Furnace,
            Win::Chest(_) => WindowKind::Chest,
            Win::Trade(_) => WindowKind::Trade,
            Win::Enchant(_) => WindowKind::Enchant,
            Win::Anvil(_) => WindowKind::Anvil,
            Win::Grindstone(_) => WindowKind::Grindstone,
            Win::Brewing(_) => WindowKind::Brewing,
            Win::Cart(_) => WindowKind::Chest,
            Win::Mount(_) => WindowKind::Mount,
            Win::Loom(_) => WindowKind::Loom,
            Win::Ishikiri(_) => WindowKind::Stonecutter,
            Win::Kajiba(_) => WindowKind::Smithing,
            Win::Toro(_) => WindowKind::Beacon,
            Win::Ezudai(_) => WindowKind::Cartography,
            Win::Shinbitsu(_) | Win::Jumelle(..) => WindowKind::Chest,
        }
    }
    fn pos(self) -> Option<[i32; 3]> {
        match self {
            Win::Furnace(p) | Win::Chest(p) | Win::Brewing(p) => Some(p),
            _ => None,
        }
    }
    /// Le conteneur a renvoyer quand il change : un bloc, ou le coffre d'un vehicule.
    fn dirty_key(self) -> Option<[i32; 3]> {
        match self {
            Win::Cart(v) | Win::Mount(v) => Some(wagons::cargo_key(v)),
            Win::Jumelle(_, k) => Some(cle_jumelle(k)),
            _ => self.pos(),
        }
    }
}

/// La cle d'une paire de malles parmi les conteneurs a renvoyer : hors de toute case du monde.
fn cle_jumelle(k: u64) -> [i32; 3] {
    [i32::MIN, k as i32, i32::MIN + 1]
}

#[derive(Serialize, Deserialize)]
struct PlayerSave {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    /// Point de reapparition choisi en dormant.
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    /// Points d'experience.
    xp: u32,
    /// Ce que Minecraft garde aussi : satiete, fatigue, souffle, effets, feu, coeurs dores.
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    /// Les ticks depuis le dernier passage au futon (la statistique TIME_SINCE_REST), depuis VX67.
    rest: u32,
    /// L'avertissement des sakebi-goke (WardenSpawnTracker), depuis VX68.
    warning: shared::sasayaki::Warning,
    /// Les 27 cases du shinbitsu, depuis VX69.
    ender: Vec<Slot>,
    /// Le lieu de la derniere mort (x, y, z, monde), pour la boussole des ames, depuis VX70.
    death: Option<[i32; 4]>,
    /// Le monde du point de reapparition (0 : un futon a la surface ; 1 : un tōrō de rappel a Yomi), depuis VX71.
    #[serde(with = "shared::registre::court")]
    home_dim: shared::terre::Terre,
    /// Ses attributs et son point de passage (`zokusei::Traits` en JSON, vide sans ecart), depuis VX72.
    traits: String,
    /// G21 : le generique de fin deja vu (seenCredits), depuis VX73.
    credits: bool,
}

/// Format d'avant le generique de fin (en-tete VX72).
#[derive(Deserialize)]
struct PlayerSaveV12 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    rest: u32,
    warning: shared::sasayaki::Warning,
    ender: Vec<Slot>,
    death: Option<[i32; 4]>,
    #[serde(with = "shared::registre::court")]
    home_dim: shared::terre::Terre,
    traits: String,
}

/// Format d'avant les attributs (en-tete VX71).
#[derive(Deserialize)]
struct PlayerSaveV11 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    rest: u32,
    warning: shared::sasayaki::Warning,
    ender: Vec<Slot>,
    death: Option<[i32; 4]>,
    #[serde(with = "shared::registre::court")]
    home_dim: shared::terre::Terre,
}

/// Format d'avant le monde du point de reapparition (en-tete VX70).
#[derive(Deserialize)]
struct PlayerSaveV10 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    rest: u32,
    warning: shared::sasayaki::Warning,
    ender: Vec<Slot>,
    death: Option<[i32; 4]>,
}

/// Format d'avant le lieu de la derniere mort (en-tete VX69).
#[derive(Deserialize)]
struct PlayerSaveV9 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    rest: u32,
    warning: shared::sasayaki::Warning,
    ender: Vec<Slot>,
}

/// Format d'avant le shinbitsu (en-tete VX68).
#[derive(Deserialize)]
struct PlayerSaveV8 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    rest: u32,
    warning: shared::sasayaki::Warning,
}

/// Format d'avant l'avertissement (en-tete VX67).
#[derive(Deserialize)]
struct PlayerSaveV7 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
    rest: u32,
}

/// Format d'avant le compte du repos (en-tete VX66).
#[derive(Deserialize)]
struct PlayerSaveV6 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
    saturation: f64,
    exhaustion: f64,
    air: f64,
    effects: shared::effects::Effects,
    fire: i32,
    absorb: f64,
}

/// Format d'avant les effets (en-tete VX65).
#[derive(Deserialize)]
struct PlayerSaveV5 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
    xp: u32,
}

impl PlayerSave {
    /// Un joueur d'un ancien format : le reste prend les valeurs d'un joueur neuf.
    fn base(pos: [f64; 3], hp: f64, hunger: f64, inv: Vec<Slot>, home: Option<[f64; 3]>, dim: lieu::Lieu, xp: u32) -> PlayerSave {
        PlayerSave { pos, hp, hunger, inv, home, dim, xp, saturation: 5.0, exhaustion: 0.0, air: 10.0, effects: Default::default(), fire: 0, absorb: 0.0, rest: 0, warning: Default::default(), ender: Vec::new(), death: None, home_dim: 0, traits: String::new(), credits: false }
    }
}

/// Format d'avant l'experience.
#[derive(Deserialize)]
struct PlayerSaveV4 {
    pos: [f64; 3],
    hp: f64,
    hunger: f64,
    inv: Vec<Slot>,
    home: Option<[f64; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
}

/// En-tete des mondes (monde.bin) en double precision.
pub(crate) const SAVE_MAGIC: &[u8; 4] = b"VX65";
/// En-tete des joueurs : avec les effets depuis VX66, le compte du repos depuis VX67, l'avertissement depuis VX68,
/// le shinbitsu depuis VX69, le lieu de la mort depuis VX70, le monde du point de reapparition depuis VX71. Les
/// fichiers sans en-tete sont les anciens.
const PLAYER_MAGIC: &[u8; 4] = b"VX73";
const PLAYER_MAGIC_V12: &[u8; 4] = b"VX72";
const PLAYER_MAGIC_V11: &[u8; 4] = b"VX71";
const PLAYER_MAGIC_V10: &[u8; 4] = b"VX70";
const PLAYER_MAGIC_V9: &[u8; 4] = b"VX69";
const PLAYER_MAGIC_V8: &[u8; 4] = b"VX68";
const PLAYER_MAGIC_V7: &[u8; 4] = b"VX67";
const PLAYER_MAGIC_V6: &[u8; 4] = b"VX66";

/// Le souffle se compte en bulles (dix) ; il en part deux tiers par seconde sous l'eau : quinze secondes,
/// comme les 300 ticks de Minecraft.
const AIR_PER_SECOND: f64 = 10.0 / 15.0;
const SAVE_MAGIC_V4: &[u8; 4] = b"VX64";

/// Format d'avant la double precision.
#[derive(Deserialize)]
struct PlayerSaveV3 {
    pos: [f32; 3],
    hp: f32,
    hunger: f32,
    inv: Vec<Slot>,
    home: Option<[f32; 3]>,
    #[serde(with = "lieu")]
    dim: lieu::Lieu,
}

/// Format d'avant les dimensions.
#[derive(Deserialize)]
struct PlayerSaveV2 {
    pos: [f32; 3],
    hp: f32,
    hunger: f32,
    inv: Vec<Slot>,
    home: Option<[f32; 3]>,
}

/// Format d'avant les lits, encore accepte a la lecture.
#[derive(Deserialize)]
struct PlayerSaveV1 {
    pos: [f32; 3],
    hp: f32,
    hunger: f32,
    inv: Vec<Slot>,
}

fn wide(p: [f32; 3]) -> [f64; 3] {
    [p[0] as f64, p[1] as f64, p[2] as f64]
}

fn encode_player(p: &PlayerSave) -> Option<Vec<u8>> {
    let mut data = PLAYER_MAGIC.to_vec();
    data.extend(bincode::serialize(p).ok()?);
    Some(data)
}

/// Les regles de jeu notees dans la sauvegarde (`regles_du_jeu.txt`), sinon celles de Minecraft.
fn save_dir_rules(dir: &Option<PathBuf>) -> shared::gamerules::GameRules {
    dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("regles_du_jeu.txt")).ok()).map_or_else(Default::default, |t| shared::gamerules::GameRules::from_text(&t))
}

/// Le tableau des scores note dans la sauvegarde (`tableau.txt`).
fn save_dir_scores(dir: &Option<PathBuf>) -> commandes::Scoreboard {
    dir.as_ref().and_then(|d| std::fs::read_to_string(d.join("tableau.txt")).ok()).map_or_else(Default::default, |t| commandes::Scoreboard::from_text(&t))
}

/// Remonte de 64 blocs les joueurs sauvegardes a la surface d'un ancien monde.
fn lift_players(world: &World) {
    let Some(dir) = world.dir.as_ref().map(|d| d.join("joueurs")) else { return };
    let Ok(files) = std::fs::read_dir(dir) else { return };
    let up = shared::chunk::LEGACY_SHIFT as f64;
    // Seulement les sauvegardes elles-memes, pas leurs copies (.prec, .illisible, .tmp).
    for f in files.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "bin")) {
        let Some(mut p) = std::fs::read(f.path()).ok().and_then(|d| read_player(&d)) else { continue };
        if lieu::monde(p.dim) == JAPON {
            p.pos[1] += up;
        }
        // Le point de reapparition (le futon) est toujours a la surface.
        if let Some(h) = p.home.as_mut() {
            h[1] += up;
        }
        if let Some(data) = encode_player(&p) {
            let _ = disque::ecrire_en_gardant(&f.path(), &data);
        }
    }
}

/// Les colonnes de la Terre ou un joueur absent a laisse ses pieds ou son lit : le terrain n'y change pas pendant qu'il
/// dort (voir `planete::editions`).
fn gens_de_la_terre(dossier: &std::path::Path) -> Vec<(i32, i32)> {
    let Ok(files) = std::fs::read_dir(dossier.join("joueurs")) else { return Vec::new() };
    let gens = files.flatten().filter(|f| f.path().extension().is_some_and(|e| e == "bin")).filter_map(|f| read_player(&std::fs::read(f.path()).ok()?));
    let lieux = gens.flat_map(|p| [Some(p.pos).filter(|_| shared::terre::globe(lieu::monde(p.dim))), p.home.filter(|_| shared::terre::globe(p.home_dim))]);
    lieux.flatten().filter_map(|p| shared::planete::globe::bloc(p.map(|v| v.floor() as i32))).filter(|q| shared::planete::globe::couche_de_z(q[2] as f64) == 0).map(|q| (q[0] >> 4, q[2] >> 4)).collect()
}

fn read_player(data: &[u8]) -> Option<PlayerSave> {
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC) {
        return bincode::deserialize::<PlayerSave>(body).ok();
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V12) {
        let v: PlayerSaveV12 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, rest: v.rest, warning: v.warning, ender: v.ender, death: v.death, home_dim: v.home_dim, traits: v.traits, ..base });
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V11) {
        let v: PlayerSaveV11 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, rest: v.rest, warning: v.warning, ender: v.ender, death: v.death, home_dim: v.home_dim, ..base });
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V10) {
        let v: PlayerSaveV10 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, rest: v.rest, warning: v.warning, ender: v.ender, death: v.death, ..base });
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V9) {
        let v: PlayerSaveV9 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, rest: v.rest, warning: v.warning, ender: v.ender, ..base });
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V8) {
        let v: PlayerSaveV8 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, rest: v.rest, warning: v.warning, ..base });
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V7) {
        let v: PlayerSaveV7 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, rest: v.rest, ..base });
    }
    if let Some(body) = data.strip_prefix(PLAYER_MAGIC_V6) {
        let v: PlayerSaveV6 = bincode::deserialize(body).ok()?;
        let base = PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp);
        return Some(PlayerSave { saturation: v.saturation, exhaustion: v.exhaustion, air: v.air, effects: v.effects, fire: v.fire, absorb: v.absorb, ..base });
    }
    if let Some(body) = data.strip_prefix(SAVE_MAGIC) {
        let v: PlayerSaveV5 = bincode::deserialize(body).ok()?;
        return Some(PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, v.xp));
    }
    if let Some(body) = data.strip_prefix(SAVE_MAGIC_V4) {
        let v: PlayerSaveV4 = bincode::deserialize(body).ok()?;
        return Some(PlayerSave::base(v.pos, v.hp, v.hunger, v.inv, v.home, v.dim, 0));
    }
    // Anciens formats, du plus recent au plus ancien.
    if let Ok(v) = bincode::deserialize::<PlayerSaveV3>(data) {
        return Some(PlayerSave::base(wide(v.pos), v.hp as f64, v.hunger as f64, v.inv, v.home.map(wide), v.dim, 0));
    }
    if let Ok(v) = bincode::deserialize::<PlayerSaveV2>(data) {
        return Some(PlayerSave::base(wide(v.pos), v.hp as f64, v.hunger as f64, v.inv, v.home.map(wide), 0, 0));
    }
    let v1: PlayerSaveV1 = bincode::deserialize(data).ok()?;
    Some(PlayerSave::base(wide(v1.pos), v1.hp as f64, v1.hunger as f64, v1.inv, None, 0, 0))
}

/// Joueur qui a presente un jeton valide et doit encore repondre au defi.
struct Pending {
    claims: shared::account::Claims,
    /// G111 : le jeton, que les autres joueurs recevront pour verifier ses messages signes.
    token: String,
    nonce: [u8; 32],
    view: u8,
}

/// Au-dela de ce que la file d'envoi d'un joueur retient (en octets), il ne lit plus : on le deconnecte, plutot que
/// de remplir la memoire de la partie.
const MAX_QUEUE: usize = 48 << 20;
/// Temps laisse a une connexion pour se presenter (et recevoir les mods de la partie).
const GREETING: Duration = Duration::from_secs(120);
/// Connexions pas encore admises venant d'une meme adresse, au plus (le relais en porte beaucoup).
const UNREADY_PER_IP: usize = 64;

/// Le poids d'un message dans la file d'envoi : ce qu'il porte de gros, plus un forfait.
/// n° 129 : un chunk compresse dans le fil d'un joueur sert aussi aux autres (il est compresse une fois, et non une
/// fois par joueur) ; on le retrouve a son contenu. Les 512 derniers sont gardes.
fn wire_shared(data: &[u8]) -> Vec<u8> {
    use std::hash::{Hash, Hasher};
    type Cache = (HashMap<u64, std::sync::Arc<Vec<u8>>>, std::collections::VecDeque<u64>);
    static CACHE: std::sync::OnceLock<std::sync::Mutex<Cache>> = std::sync::OnceLock::new();
    let mut h = std::collections::hash_map::DefaultHasher::new();
    data.hash(&mut h);
    let key = h.finish();
    let cache = CACHE.get_or_init(Default::default);
    if let Some(z) = cache.lock().ok().and_then(|c| c.0.get(&key).cloned()) {
        return Vec::clone(&z);
    }
    let z = shared::chunk::wire(data);
    if let Ok(mut c) = cache.lock() {
        if c.0.insert(key, std::sync::Arc::new(z.clone())).is_none() {
            c.1.push_back(key);
        }
        while c.1.len() > 512 {
            if let Some(old) = c.1.pop_front() {
                c.0.remove(&old);
            }
        }
    }
    z
}

/// n° 133 : un message pour plusieurs joueurs est encode une fois ; chacun recoit les memes octets. Les chunks non
/// (ils sont compresses dans le fil de chaque joueur, voir `wire_shared`).
fn shared_frame(msg: &ServerMsg, n: usize) -> Option<ServerMsg> {
    if n < 2 || matches!(msg, ServerMsg::Chunk { .. } | ServerMsg::Encoded(_)) {
        return None;
    }
    let mut f = Vec::new();
    queue_msg(&mut f, msg).ok()?;
    Some(ServerMsg::Encoded(std::sync::Arc::new(f)))
}

/// n° 46 : l'anneau lointain, en chunks autour du joueur (le terrain lointain detaille va jusqu'a 1 024 blocs), et
/// les chunks qui en partent par tick quand rien ne presse.
const FAR_RING: i32 = 64;
const FAR_PER_TICK: usize = 4;

/// Au-dela de tant de blocs changes dans un chunk en un tick, le chunk part en entier (n° 127).
const BULK_CHANGES: usize = 256;

fn weight(msg: &ServerMsg) -> usize {
    64 + match msg {
        ServerMsg::Chunk { data, .. } | ServerMsg::FarChunk { data, .. } | ServerMsg::ModPart { data, .. } | ServerMsg::PlayerSkin { data, .. } => data.len(),
        ServerMsg::Encoded(f) => f.len(),
        ServerMsg::Horizon { list } => list.iter().map(|t| t.1.len()).sum(),
        _ => 0,
    }
}

struct Client {
    tx: Sender<ServerMsg>,
    /// Octets en attente d'envoi (voir `weight`), et la connexion, pour la couper si le joueur ne lit plus.
    queued: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    stream: Option<TcpStream>,
    /// Le fil reseau qui lui ecrit, a reveiller a chaque message (n° 131) ; rien avec un fil a lui.
    sortie: Option<reseau::Sortie>,
    /// n° 84 : la fenetre de ce programme (le solo) : ses chunks passent par la memoire (`shared::solo`).
    same_process: bool,
    /// n° 135 : les lots de chunks sans accuse du client, et ce qu'il dit pouvoir prendre par tick ; None tant
    /// qu'il n'a jamais repondu (un client qui ne repond pas n'est pas retenu).
    batches_out: u32,
    chunk_rate: Option<u16>,
    /// n° 46 : l'anneau lointain : les chunks sauves deja envoyes au loin, ceux qui restent a envoyer (le plus proche
    /// a la fin), et le chunk d'ou la liste a ete faite.
    far_sent: rustc_hash::FxHashSet<(i32, i32)>,
    far_queue: Vec<(i32, i32)>,
    far_at: Option<(i32, i32)>,
    /// Arrivee de la connexion : sans s'etre presente a temps (`GREETING`), on la ferme.
    born: Instant,
    name: String,
    /// Le score de l'ecran de mort : les points d'experience ramasses depuis l'apparition.
    score: u32,
    /// Sa latence (ms, -1 inconnue), lissee comme celle de Minecraft ; le pouls en attente de reponse.
    ping_ms: i32,
    ping_sent: Option<(u32, Instant)>,
    /// D'ou il joue (voir `shared::proto::platform`).
    platform: u8,
    /// Identifiant du compte : celui du jeton, ou un identifiant hors ligne tire du pseudo.
    account: shared::account::Id,
    /// Le compte a ete verifie (jeton signe et defi releve).
    verified: bool,
    /// Ticks depuis le dernier passage au futon (TIME_SINCE_REST) : au-dela de trois jours, le makura-gaeshi vient.
    rest: u32,
    /// Le chemin marche depuis le dernier pas qui fait vibrer ; l'avertissement des sakebi-goke (voir `sasayaki`).
    stride: f64,
    warning: shared::sasayaki::Warning,
    /// Les 27 cases de son shinbitsu (PlayerEnderChestContainer).
    ender: Vec<Slot>,
    pending: Option<Pending>,
    /// Joueur identifie qui telecharge les mods du serveur avant d'entrer : compte, verifie, pseudo, vue.
    waiting: Option<(shared::account::Id, bool, String, u8)>,
    /// Dernier joueur a l'avoir frappe, et quand : c'est a lui que revient sa mort.
    hit_by: Option<(u32, Instant)>,
    /// Surveillance des deplacements (voir `garde`).
    garde: garde::Garde,
    /// Messages de mods recus pendant la seconde en cours, et debut de cette seconde.
    mod_n: u32,
    mod_t: Instant,
    pos: [f64; 3],
    /// La grille ou il se voit, pendant qu'un geste le fait agir dans une autre (voir `coutures`).
    grille: Option<coutures::Piece>,
    prev: [f64; 3],
    yaw: f64,
    pitch: f64,
    /// Le point vise dans le bloc au dernier clic droit (0 a 1 sur chaque axe).
    hit: [f64; 3],
    view: i32,
    /// G21 : sa distance de simulation (chunks), 12 par defaut comme le reglage de Minecraft.
    sim: i32,
    ready: bool,
    moved: bool,
    /// Il a bouge depuis la derniere fois que ceux qui sont loin de lui l'ont su (voir `dire_les_places`).
    moved_loin: bool,
    /// Les chunks qu'il a (un hachage rapide : lu a chaque pas de creature, `broadcast_near`). Dans un monde cubique,
    /// les colonnes dont il a au moins un cube.
    sent: rustc_hash::FxHashSet<(i32, i32)>,
    /// Lot C3 : dans un monde cubique, les cubes qu'il a, et les colonnes dont il a le toit.
    cubes: rustc_hash::FxHashSet<[i32; 3]>,
    toits: rustc_hash::FxHashSet<(i32, i32)>,
    /// La sphere de cubes qu'il veut, la plus proche d'abord, et d'ou elle a ete mesuree (refaite quand il bouge).
    sphere: Option<([f64; 3], i32, Vec<[i32; 3]>)>,
    /// Lot C5 : le bas de sa fenetre en hauteur (`shared::cube::fenetre`), fixe a chaque position annoncee.
    fenetre: i32,
    inv: [Slot; 36],
    /// Equipement porte : tete, torse, jambes, pieds.
    armor: [Slot; 4],
    /// Couche dans ce futon, depuis tant de ticks.
    sleeping: Option<([i32; 3], u32)>,
    /// Le monde de ce futon.
    sleep_dim: Terre,
    /// Ce qui l'a blesse en dernier (pour le message de mort).
    cause: Option<sommeil::Cause>,
    /// G24 : ses combats recents, pour dire sa mort.
    combat: sommeil::Combat,
    /// Le carnet du pelerin (ses statistiques, voir `kiroku`).
    kiroku: shared::kiroku::Stats,
    /// Son emaki des exploits (voir `emaki`).
    emaki: shared::emaki::Progress,
    /// G13 : son recueil de recettes (les cles de `shared::recueil`), et les objets deja vus dans ses mains.
    recueil: HashSet<u64>,
    recueil_seen: HashSet<shared::items::Id>,
    /// La main secondaire (la gauche), et ce que les autres en ont vu.
    offhand: Slot,
    off_sent: shared::items::Id,
    /// Derniere tenue annoncee aux autres joueurs.
    gear_sent: [shared::items::Id; 4],
    /// Les garnitures maki-e annoncees de sa tenue (`makie::code`).
    trims_sent: [u16; 4],
    /// Les couleurs annoncees de son cuir teint (`somekawa::code`).
    tints_sent: [u32; 4],
    /// Points d'experience, et la graine des offres de l'autel (elle change a chaque enchantement pose).
    xp: u32,
    xp_dirty: bool,
    /// G22 : le tick du dernier gong de palier (lastLevelUpTime).
    level_up_at: u64,
    xp_seed: u64,
    held_sent: shared::items::Id,
    /// Les motifs (des bannieres tenues) annonces avec la tenue.
    art_sent: [u64; 2],
    head_sent: u64,
    /// Ticks avant de pouvoir prendre l'orbe suivante (takeXpDelay).
    xp_delay: u32,
    /// Son skin (une image PNG), tel qu'il l'a envoye : les autres le recoivent.
    skin: Option<Vec<u8>>,
    /// Postures montrees aux autres : arc tendu, accroupi.
    aiming: bool,
    sneaking: bool,
    /// En train de courir (annonce par le client, refuse le ventre presque vide).
    sprinting: bool,
    cursor: Slot,
    craft: [Slot; 9],
    window: Win,
    /// Le motif choisi au metier hataori (voir `nobori::selection`).
    loom: Option<u8>,
    /// La recette choisie a l'ishikiri-dai, et la pierre pour laquelle elle l'a ete (voir `ishikiri`).
    cut: Option<u8>,
    cut_from: items::Id,
    /// Le panneau que le joueur est en train d'ecrire (voir `kanban`) : lui seul peut en changer le texte.
    editing: Option<[i32; 3]>,
    /// Le cahier que le joueur a ouvert (sa parure), et les soshi dont il connait le titre (voir `soshi`).
    reading: Option<u64>,
    titles: HashSet<u64>,
    /// Le kendai dont le joueur lit le livre.
    lectern: Option<[i32; 3]>,
    sel: usize,
    hp: f64,
    hunger: f64,
    exhaustion: f64,
    on_ground: bool,
    fly: bool,
    /// Mode de jeu (voir `shared::rules`).
    mode: u8,
    fall_peak: f64,
    /// Au chaud jusqu'a ce tick : le poele, la fondue (voir `table`).
    pub(crate) chaud: u64,
    dead: bool,
    regen_t: f64,
    last_dig: Instant,
    /// Envois de voix recus pendant la seconde en cours, et debut de cette seconde.
    voice_n: u32,
    voice_t: Instant,
    next_eat: Instant,
    /// G107 : ses derniers messages (la preuve jointe s'il est signale), et l'heure de son dernier signalement.
    pub(crate) said: Vec<String>,
    pub(crate) reported: Option<Instant>,
    /// G111 : sa session de chat (cle publique de session, jeton qui la porte) et le rang de son dernier message signe.
    pub(crate) chat_session: Option<([u8; 32], String)>,
    pub(crate) chat_index: Option<u32>,
    inv_dirty: bool,
    stats_dirty: bool,
    /// G16 : ce qu'on a dit au client de sa saturation (vide ou non).
    sat_empty: bool,
    /// La saturation et l'epuisement dits au joueur (au dixieme pres), pour les extensions.
    told_satiety: [f32; 2],
    /// G17 : la propriete choisie au shirabe-bo, par bloc.
    shirabe: HashMap<blocks::B, u8>,
    /// Dimension ou se trouve le joueur.
    dim: shared::terre::Terre,
    /// Secondes de souffle restantes sous l'eau.
    air: f64,
    /// Ticks de froid pris dans la neige poudreuse (voir `shared::kori`).
    frozen: u16,
    /// Le froid, le chaud et le manque d'air de la Terre (voir `air`).
    pub(crate) peau: air::Peau,
    /// Son vrai corps (voir `organisme`) ; None : l'ancienne faim.
    pub(crate) organisme: Option<Box<organisme::Organisme>>,
    /// Invulnerabilite juste apres un coup.
    inv_t: f64,
    home: Option<[f64; 3]>,
    /// Le monde de `home` : 0 pour un futon, 1 pour un tōrō de rappel a Yomi.
    home_dim: shared::terre::Terre,
    last_hit: Instant,
    /// Vehicule (chariot, barque) dans lequel le joueur est assis.
    riding: Option<u32>,
    /// G20 : ses attributs, l'aspect de son point de passage, et si sa barre de reperage montre quelque chose.
    attrs: shared::zokusei::Attrs,
    /// G99 : les modificateurs de ce qu'il porte (attribut, id), les cles des droits de ses six places, et celles dont
    /// l'objet porte ses propres modificateurs.
    gear: Vec<(usize, String)>,
    gear_keys: [u64; 6],
    gear_custom: [bool; 6],
    icon: shared::repere::Icon,
    waypoints_shown: bool,
    /// G21 : il a deja vu le generique de fin.
    credits: bool,
    /// Ses touches de deplacement pendant qu'il y est assis (voir `shared::proto::steer`).
    steer: u8,
    /// La vie de la monture vivante qu'il mene, telle qu'il l'a vue (voir `ServerMsg::Steed`).
    steed_hp: Option<[f32; 2]>,
    /// Reserve cachee qui se vide avant la faim.
    saturation: f64,
    /// Effets de statut en cours (voir `shared::effects`).
    effects: shared::effects::Effects,
    /// La perle d'esprit se relance une seconde apres.
    next_pearl: Instant,
    /// Le kazedama se relance une demi-seconde apres.
    next_wind: Instant,
    /// Envole par un kazedama : la hauteur de la rafale, sous laquelle seulement il se blessera en retombant
    /// (Player.currentImpulseImpactPos).
    wind_floor: Option<f64>,
    /// Quand le horagai pourra sonner de nouveau.
    next_horn: Instant,
    effects_dirty: bool,
    /// Ce que les autres voient de ses effets : bit 0 invisible, bit 1 lueur.
    look: u8,
    /// Ticks de feu restants : le joueur brule (un point toutes les 20 ticks), l'eau l'eteint.
    fire: i32,
    /// Coeurs dores de l'absorption, qui partent avant la vie.
    absorb: f64,
    fishing: Option<peche::Hook>,
    /// Bouclier leve, et depuis quand : il ne pare qu'un quart de seconde apres.
    blocking: bool,
    block_since: Instant,
    /// Secondes pendant lesquelles le bouclier, abattu par une hache, ne pare plus.
    shield_off: f64,
    /// Degats du dernier coup encaisse : pendant l'invulnerabilite, seul un coup plus fort passe, pour la difference.
    last_dmg: f64,
    /// Secondes passees dans le voile d'un torii (negatif : vient d'arriver, doit d'abord en sortir).
    veil_t: f64,
    /// Robe de plumes deployee.
    gliding: bool,
    /// L'oeil dans la tōmegane (`ClientMsg::Scope`).
    scoping: bool,
    /// Le nom tape a l'enclume ouverte (None : le champ n'a pas ete touche ; voir `nafuda`).
    anvil_name: Option<String>,
    /// L'objet choisi dans l'infobulle d'une bourse : sa case et son rang (voir `kinchaku`).
    bag_pick: Option<(SlotRef, usize)>,
    /// La bourse tenue qui se vide : le tick de la derniere demande, du debut de la serie, du dernier objet sorti.
    unbag: Option<(u64, u64, u64)>,
    /// Les mejiro poses sur ses epaules (gauche, droite), refaits a chaque tick des creatures.
    shoulders: [Option<u32>; 2],
    glide_acc: f64,
    /// Combien de motifs de fusees il connait (voir `hanabi::tell_hanabi`).
    hanabi_known: usize,
    /// Les plans de pieces qu'il connait (voir `science`).
    plans_connus: HashSet<u64>,
    /// Les ouvrages des ateliers qu'il connait deja (voir `ateliers`).
    ouvrages_connus: HashSet<u64>,
    /// Les compositions de lots qu'il connait.
    lots_connus: HashSet<u64>,
    /// Le lieu de la derniere mort (x, y, z, monde).
    death: Option<[i32; 4]>,
    /// Le point d'apparition et le lieu de mort deja dits au client (pour ses aiguilles).
    bearings: Option<([i32; 3], Option<[i32; 4]>, Option<[i32; 3]>)>,
    /// Les gestes des outils d'Amerique en cours (voir `mobs::gestes`).
    gestes: mobs::gestes::Gestes,
    /// Le poste qui a ouvert sa grille (l'etabli d'horloger : voir `horlogerie`) ; None, un etabli ordinaire.
    poste: Option<shared::blocks::B>,
    /// Sa corde, ses pitons, ses montres (voir `cordee`, `horlogerie`).
    cordee: cordee::Cordee,
    /// Le compteur de ses pas de dessin des cartes ; la revision de chaque carte qu'il a recue, et ses marques.
    ezu_step: u32,
    ezu_seen: HashMap<u32, u32>,
    ezu_marks: HashMap<u32, Vec<[u8; 4]>>,
    /// La carte du monde est ouverte devant lui : le lieu qu'il y choisit sera cru (voir `planete::Choix`).
    carte: planete::Choix,
    /// On lui a dit ou prendre l'horizon lui-meme.
    horizon_dit: bool,
    /// Sa vitesse annoncee, en blocs par seconde, et quand sa derniere position est arrivee.
    known: Vec3,
    pos_at: Instant,
    /// La charge du hoko tenu, en cours (voir `hoko`).
    charge: Option<mobs::hoko::Charge>,
}

impl Client {
    /// n° 46 : l'anneau lointain repart de zero (une autre dimension).
    fn forget_far(&mut self) {
        self.far_sent.clear();
        self.far_queue.clear();
        self.far_at = None;
    }
    /// Encaisse un coup de `dmg` a travers l'armure : les pieces s'usent (et cassent), le reste passe.
    /// Renvoie les degats subis. `roll` : un tirage de 0 a 1, pour la Solidite.
    /// Somme des niveaux de l'enchantement `e` sur les pieces portees.
    fn worn(&self, e: u8) -> u32 {
        self.armor.iter().flatten().map(|st| st.ench.level(e) as u32).sum()
    }

    /// Use l'objet tenu de `n` crans (il casse a zero). `roll` : un tirage de 0 a 1, pour la Solidite.
    fn wear(&mut self, n: u16, roll: f64) {
        // Le carnet compte chaque service de l'outil (Item.mineBlock, hurtEnemy : « utilise »).
        if let Some(st) = self.inv[self.sel].filter(|st| n > 0 && items::max_dur(st.id) > 0) {
            self.kiroku.item(st.id, shared::kiroku::USED, 1);
        }
        // En creatif, rien ne s'use (comme dans Minecraft).
        if self.mode == shared::rules::CREATIVE {
            return;
        }
        let Some(st) = self.inv[self.sel].as_mut().filter(|st| n > 0 && items::max_dur(st.id) > 0) else { return };
        if roll >= 1.0 / (st.ench.level(shared::ench::UNBREAKING) as f64 + 1.0) {
            return;
        }
        st.dur = st.dur.saturating_sub(n);
        if st.dur == 0 {
            let gone = st.id;
            self.inv[self.sel] = None;
            self.kiroku.item(gone, shared::kiroku::BROKEN, 1);
        }
        self.inv_dirty = true;
    }

    fn chunk(&self) -> (i32, i32) {
        ((self.pos[0].floor() as i32) >> 4, (self.pos[2].floor() as i32) >> 4)
    }
    fn eye(&self) -> Vec3 {
        Vec3::from(self.pos) + Vec3::Y * (1.62 * self.scale())
    }
    /// G27 : sa taille (attribut `scale`, de 1/16 a 16), qui grandit son corps et ses yeux comme dans Minecraft.
    fn scale(&self) -> f64 {
        self.attrs.value(shared::zokusei::SCALE, 1.0).clamp(0.0625, 16.0)
    }
    /// La demi-largeur et la hauteur de son corps.
    fn hw(&self) -> f64 {
        0.3 * self.scale()
    }
    fn h(&self) -> f64 {
        1.8 * self.scale()
    }
    fn held(&self) -> Option<shared::items::Id> {
        self.inv[self.sel].map(|s| s.id)
    }
    /// Les motifs de ce que tiennent la main droite puis la gauche (des bannieres) ; 0 sans.
    fn held_art(&self) -> [u64; 2] {
        [self.inv[self.sel].map_or(0, |s| s.art), self.offhand.map_or(0, |s| s.art)]
    }
    /// G49 : le profil de la tete de joueur qu'il porte.
    fn head_art(&self) -> u64 {
        self.armor[0].filter(|s| s.id == shared::dokuro::HITO as shared::items::Id).map_or(0, |s| s.art)
    }
    fn send(&self, mut msg: ServerMsg) {
        // La Terre : chacun recoit les lieux dans sa grille (voir `coutures`).
        if shared::terre::globe(self.dim) {
            coutures::traduire(&mut msg, self.sa_grille());
        }
        self.queued.fetch_add(weight(&msg), std::sync::atomic::Ordering::Relaxed);
        let _ = self.tx.send(msg);
        if let Some(s) = &self.sortie {
            s.reveiller();
        }
    }
}

pub(crate) struct Drop {
    id: u32,
    pos: Vec3,
    vel: Vec3,
    stack: Stack,
    age: f64,
    /// Delai avant de pouvoir etre ramasse.
    delay: f64,
    /// Sa vie : cinq points, que le feu ronge d'un par tick et la lave de quatre (ItemEntity.health).
    hp: f64,
}

struct Server {
    /// Regles du monde : difficulte, mode extreme, mode des nouveaux venus, droit de changer de mode.
    rules: shared::rules::Rules,
    /// Dossier de la sauvegarde, ou les regles sont notees.
    save_dir: Option<PathBuf>,
    /// La Terre de cette partie, ouverte au premier usage (voir `planete::editions`).
    terre: std::sync::OnceLock<Option<std::sync::Arc<dyn shared::planete::source::Source>>>,
    /// La Terre de l'Astral, avec ses lieux inventes (voir `astral`).
    lieux_astraux: Option<std::sync::Arc<shared::planete::astral::TerreAstrale>>,
    /// Ce que le serveur exige des comptes.
    accounts: accounts::Accounts,
    world: World,
    tick: u64,
    /// G12 : ce tick est gele (`/rythme geler`).
    frozen: bool,
    /// n° 117 de l'audit Horizon : depuis combien de ticks chaque dimension n'a plus de joueur ; au-dela de
    /// `EMPTY_TICKS` (des chunks forces la gardent chargee), ses entites dorment, comme dans Minecraft.
    empty: HashMap<Terre, u32>,
    /// La dimension active dort (voir `empty`).
    asleep: bool,
    /// Cadence mesuree (ticks par seconde) et duree moyenne d'un tick (ms), pour l'ecran d'informations des joueurs.
    tps: f64,
    mspt: f64,
    clients: HashMap<u32, Client>,
    spawn: [f64; 3],
    drops: Vec<Drop>,
    next_drop: u32,
    rng: Rng,
    /// Conteneurs dont le contenu doit etre renvoye a ceux qui les regardent.
    cont_dirty: HashSet<[i32; 3]>,
    mobs: Vec<mobs::Mob>,
    projs: Vec<mobs::Proj>,
    /// Les exploits gagnes pendant une mise a jour ou l'on ne peut pas les donner tout de suite (joueur, evenement).
    emaki_due: Vec<(u32, u16)>,
    /// Heure du jour, commune a toutes les dimensions.
    time: f64,
    /// Jours ecoules (la phase de la lune), et la meteo (voir `meteo`).
    day: u64,
    weather: meteo::Weather,
    /// La meteo des autres pays (celle du monde actif est `weather`, voir `enter`).
    ciels: std::collections::BTreeMap<Terre, meteo::Weather>,
    /// Les avalanches en cours du monde actif (voir `avalanches`).
    coulees: HashMap<u32, avalanches::Coulee>,
    /// Les erables entailles : jusqu'a quel tick ils ne donnent plus de seve (voir `verger`).
    seve: HashMap<(Terre, i32, i32), u64>,
    /// La meteo change toute seule (regle de jeu).
    weather_cycle: bool,
    /// Le pays ou la partie commence : le point d'apparition du monde y est.
    naissance: Terre,
    /// Les portails entre pays (voir `portail`) : leurs paires, ce qui est arrive dans un voile sans en etre
    /// encore sorti, les mondes tout juste ouverts, et s'il faut sauver d'un bloc.
    /// Lot S6 du plan de la Terre : les tuiles d'horizon demandees (voir `planete`).
    horizon: planete::Demandes,
    portails: portail::Paires,
    pub(crate) vie: vie::Vie,
    /// Les automates en mouvement, les cors qui ont sonne (voir `horlogerie`, `cordee`).
    pub(crate) atelier: horlogerie::Atelier,
    /// Ce qui pend aux cables (voir `telesieges`).
    pub(crate) telesieges: telesieges::Telesieges,
    /// Les troupeaux de Suisse et le foin donne a la main (voir `suisse_alpage`).
    pub(crate) alpage: suisse_alpage::Alpage,
    /// Les litres deja dans le seau de qui trait une petite bete (voir `etable`).
    pub(crate) seaux: HashMap<u32, f64>,
    /// Le cours du grain, par lieu et par annee (voir `vivres`).
    pub(crate) cours: HashMap<(shared::terre::Terre, i32, i32, u64), f64>,
    /// Ce qui se passe dans les villes d'Amerique pres des joueurs (voir `commune`, `fetes`, `contes`, `jeux`).
    pub(crate) ambiances: Vec<commune::Ambiance>,
    /// Ou l'on est sur la Terre, et ses vrais lieux (voir `bourgs`) ; vrai pendant ce qui se fait pays par pays.
    pub(crate) ici: bourgs::Ici,
    pub(crate) par_groupe: bool,
    pub(crate) bourgs: bourgs::Bourgs,
    /// Les horaires des vrais trains (voir `trains`).
    pub(crate) trains: trains::Trains,
    pub(crate) airs: Vec<fetes::EnCours>,
    pub(crate) portes: Vec<(String, u32, u64)>,
    pub(crate) conteurs: HashMap<String, (u32, Vec3)>,
    /// Les tornades prises au lasso de Pecos Bill (lot O9).
    pub(crate) tornades_domptees: HashSet<u32>,
    /// Les boites a musique qui jouent : la case du rouleau en cours, quand elle finit ; les parties de billes.
    pub(crate) musiques: HashMap<(Terre, [i32; 3]), (usize, u64)>,
    pub(crate) parties_de_billes: HashMap<u32, croisees::Partie>,
    pub(crate) recits: Vec<contes::Recit>,
    /// Le dernier bonjour entendu par chacun, et le village ou il est entre (G11).
    pub(crate) saluts: HashMap<u32, u64>,
    pub(crate) au_village: HashMap<u32, String>,
    /// Les jeux des bergers et la fete en cours (G12, G13).
    pub(crate) alpes: jeux_alpes::Jeux,
    pub(crate) parties: Vec<jeux::Partie>,
    pub(crate) fers: Vec<(u32, u32, Vec3)>,
    pub(crate) rodeos: HashMap<u32, (u32, u64)>,
    pub(crate) courses_a_cheval: HashMap<u32, jeux::Tour>,
    pub(crate) repos_de_course: HashMap<u32, u64>,
    arrives: HashSet<u32>,
    ouverts: HashSet<Terre>,
    traverse: bool,
    /// Dimension active : `world`, `drops`, `mobs`, `projs` et `cont_dirty` sont les siens.
    dim: shared::terre::Terre,
    /// Les autres dimensions, en attente de leur tour.
    parked: std::collections::BTreeMap<Terre, Realm>,
    /// Mods de la partie ; None le temps qu'un de leurs scripts s'execute.
    mods: Option<mods::Host>,
    /// Joueurs qu'un script vient d'exclure : ils sortent une fois le script revenu.
    mod_kicks: Vec<(u32, String)>,
    /// Evenements que les mods et plugins se lancent (`emit`) : (nom, texte, de qui), livres une fois l'appel fini.
    mod_bus: Vec<(String, String, String)>,
    /// Vrai pendant la livraison de ces evenements.
    mod_bus_busy: bool,
    /// Regles que les modes de jeu peuvent changer : combat entre joueurs, vie qui remonte toute
    /// seule, naissance naturelle des creatures.
    pvp: bool,
    /// Les contenus des livres ecrits, sous leur cle (voir `soshi`).
    books: HashMap<u64, shared::soshi::Book>,
    /// Les plans des pieces libres, sous leur cle (voir `science`).
    plans: std::collections::BTreeMap<u64, std::sync::Arc<shared::science::Analyse>>,
    /// Les ouvrages des ateliers, la machine que chacun a ouverte, la bibliotheque (voir `ateliers`).
    ouvrages: std::collections::BTreeSet<u64>,
    postes: HashMap<u32, [i32; 3]>,
    biblio: ateliers::Biblio,
    /// Le contenu des jūbako-objets, sous leur cle (voir `jubako`).
    jubako: HashMap<u64, Vec<Slot>>,
    /// Les noms donnes aux objets, sous leur cle (voir `nafuda`).
    names: HashMap<u64, String>,
    /// Le contenu des bourses kinchaku, sous leur cle (voir `kinchaku`).
    bags: HashMap<u64, Vec<Stack>>,
    /// Les cordes de harpon tendues : le pecheur, sa proie, les ticks qui restent.
    cordes: Vec<(u32, u32, i32)>,
    /// Les fusees hanabi en vol (voir `hanabi`).
    rockets: Vec<hanabi::Rocket>,
    /// Les Yeux de Ryūjin en vol (voir `ryujin_me`).
    eyes: Vec<ryujin_me::Eye>,
    /// Les cartes ezu de la partie, de tous les mondes (voir `ezu`).
    maps: ezu::Maps,
    regen: bool,
    spawning: bool,
    /// n° 122 : les chunks ou l'on fait naitre, gardes tant que les joueurs restent dans leur chunk et que les chunks
    /// charges ne changent pas (les chunks des joueurs, le nombre de chunks charges, la liste).
    spawn_area: (Vec<(i32, i32)>, usize, Vec<(i32, i32)>),
    /// n° 119 : depuis quand plus personne n'est connecte, et combien de fois la memoire a ete rendue depuis.
    empty_since: Option<(Instant, usize)>,
    /// Les permissions choisies par l'hote (`permissions.txt`) : difficulte, construction, protection du point
    /// d'apparition, commandes de triche donnees a tous.
    pub(crate) perms: shared::permissions::Perms,
    /// Les coeurs de kodama au repos apres avoir fait suinter l'urushi : le tick ou ils le peuvent de nouveau.
    kodama_rest: HashMap<[i32; 3], u64>,
    /// Ce que chaque coeur de kodama donne au kanshi (voir `mobs::kodama`).
    kodama_out: HashMap<[i32; 3], u8>,
    /// Les ticks avant que le makura-gaeshi ne cherche qui ne dort pas (voir `mobs::makura`).
    makura_tick: i32,
    /// Le compte a rebours des bandes de nobushi (PatrolSpawner.nextTick), et le pas que chaque chef donne aux siens
    /// (ou il est, ou aller).
    patrol_next: i32,
    patrol_marks: HashMap<u32, (glam::DVec3, glam::DVec3)>,
    /// Quand chaque joueur pourra entendre de nouveau un mineur fantome (voir `mobs::amerique`).
    mineur_next: HashMap<u32, u64>,
    /// Les raids des nobushi (voir `mobs::raid`).
    raids: mobs::raid::Raids,
    /// Partie privee : seuls y entrent celui qui l'heberge et ses amis.
    private: bool,
    host_account: Option<shared::account::Id>,
    /// G97 : une partie solo (son premier joueur l'heberge), et sa porte d'entree.
    local: bool,
    /// Partie hebergee par un joueur : son port d'ecoute (les preuves de compte doivent nommer l'une de ses
    /// adresses, voir `party::Status::addresses`).
    hosted: Option<u16>,
    door: Option<Door>,
    /// Places de la partie (0 : sans limite), et son etat partage avec le fil de l'annuaire.
    max_players: u16,
    status: std::sync::Arc<party::Status>,
    /// Creatures mortes pendant ce tick, a annoncer aux mods : (dimension, genre, position).
    mod_deaths: Vec<(Terre, shared::mobs::Espece, u32, Vec3)>,
    /// Experience a repandre en orbes : (ou, points).
    xp_due: Vec<(Vec3, u32)>,
    /// n° 120 : les passages de la boucle des creatures, d'ou vient le hasard de chaque tour (voir `tour`).
    tours: u64,
    /// Les panneaux a ouvrir a leur joueur (lui, la case, le derriere ?) : l'invitation part apres le bloc et son
    /// ecrit, pour que le client sache deja ce qu'il ouvre.
    sign_due: Vec<(u32, [i32; 3], bool)>,
    /// Les modeles des hinagata, par nom complet (voir `hinagata`).
    hinagata: HashMap<String, hinagata::Model>,
    /// Les epreuves en cours (voir `kensa`).
    trials: Vec<kensa::Running>,
    /// G98 : la serie que `/epreuve` fait tourner, et les epreuves echouees de la derniere (FailedTestTracker).
    series: Option<epreuve::Series>,
    failed_tests: Vec<(String, bool)>,
    /// Enchantements de l'outil qui casse le bloc en cours.
    dig_ench: shared::ench::Ench,
    /// L'objet que tient celui qui casse le bloc en cours (les ciseaux rendent le feuillage tel quel).
    dig_tool: Option<shared::items::Id>,
    /// Le joueur qui casse le bloc en cours (une ruche cassee le designe a ses abeilles).
    digger: Option<u32>,
    /// Breche du coup en cours (voir `blessure`).
    breach: u8,
    /// Qui porte le coup en cours (pour le message de mort).
    blame: Option<sommeil::Auteur>,
    /// L'arme nommee du coup en cours (une nafuda ou l'enclume lui ont donne un nom) : le message de mort la cite.
    blame_with: Option<String>,
    /// G24 : le message de mort du coup en cours, s'il n'est pas celui de son genre (trident, boule de feu...).
    blame_msg: Option<&'static str>,
    /// G26 : les fonctions de commandes lues (nom complet -> lignes) et les etiquettes de fonctions ; la valeur que
    /// /retour vient de rendre ; la profondeur des appels, ce qu'il reste de commandes a l'appel en cours, et si
    /// `#minecraft:load` est parti.
    fonctions: HashMap<String, Vec<String>>,
    fonction_tags: HashMap<String, Vec<String>>,
    /// Les etiquettes de fonctions qu'aucun paquet ne donne : `#minecraft:tick` est cherchee a chaque tick, et ses
    /// fichiers absents ne se recherchent plus sur le disque avant le rechargement des paquets.
    fonction_tags_absentes: std::collections::HashSet<String>,
    /// G101 : les paquets de donnees actifs et desactives.
    packs: paquets::Packs,
    fn_ret: Option<Result<i32, ()>>,
    fn_depth: u32,
    fn_budget: u32,
    fn_loaded: bool,
    /// G26 : les couleurs d'effets deja envoyees a chaque joueur, par (creature ?, numero).
    swirls_sent: HashMap<u32, HashMap<(bool, u32), Vec<u32>>>,
    /// Le genre de l'explosion en cours : 0 un bloc (futon), 1 un explosif, 2 une creature, 3 rien ne casse.
    blast: u8,
    /// L'explosion en cours est celle d'un chōchin charge (voir `dokuro`).
    charged: bool,
    /// L'explosion d'Orochi ou d'un de ses cranes : 1 noir, 2 bleu (voir `mobs::orochi`).
    blast_skull: u8,
    /// La barre de vie d'Orochi est montree.
    orochi_shown: bool,
    /// Les creatures de legende des USA (voir `mobs::legendes`).
    legendes: mobs::legendes::Legendes,
    rares: mobs::suisse_legendes::Rares,
    /// Ce que retiennent les objets faits a plusieurs pays (voir `suisse_objets`).
    pub(crate) liens: suisse_objets::Liens,
    /// Les vibrations du tick, celles en route vers un mimi-goke, les hurlements en cours (voir `sasayaki`).
    vibes: Vec<sasayaki::Vibe>,
    heard: HashMap<[i32; 3], sasayaki::Heard>,
    shrieks: HashMap<[i32; 3], sasayaki::Shriek>,
    /// Les charges de sasayaki-goke en route, par haha-goke (dimension, case ; voir `goke`). Non sauvees.
    goke: HashMap<(Terre, [i32; 3]), Vec<shared::goke::Cursor>>,
    /// Les funki-ishi sous l'eau : le temps qui reste a leur somnolence ou a leur jet (voir `kanketsu`). Non sauvees.
    funki: HashMap<(Terre, [i32; 3]), u32>,
    /// L'explosion en cours epargne les rails et les blocs qui les portent (le daihachi a poudre).
    spare_rails: bool,
    /// Les regles de jeu (`/regle`), et le tableau des scores (`/tableau`).
    game: shared::gamerules::GameRules,
    scores: commandes::Scoreboard,
    /// La bordure reglable (`/bordure`, voir `kyokai`).
    border: shared::kyokai::Border,
    /// L'etat des commandes de G12 (etiquettes, equipes, barres, source de `/executer`...).
    ordres: ordres::State,
    /// G107 : les signalements recus depuis le lancement (voir `chat::report`).
    pub(crate) reports: Vec<String>,
}

/// Le pays ou commence cette partie. Un monde neuf le tire au sort sur sa graine, ou prend celui qu'a demande son
/// createur (le fichier `pays_depart`, ou la ligne `pays=` de `regles.txt`), et l'ecrit ; un monde d'avant les pays a commence au Japon, et y reste.
fn pays_de_naissance(dir: Option<&std::path::Path>, graine: i64, vieux: bool) -> Terre {
    let Some(d) = dir else { return JAPON };
    let ecrit = std::fs::read_to_string(d.join(shared::terre::PAYS_DEPART)).ok();
    let connu = ecrit.as_deref().and_then(shared::terre::depart);
    let terre = match connu {
        Some(t) => t,
        None if vieux => JAPON,
        None => {
            let regles = std::fs::read_to_string(d.join("regles.txt")).unwrap_or_default();
            let voulu = regles.lines().filter_map(|l| l.split_once('=')).find(|(k, _)| k.trim() == "pays").and_then(|(_, v)| shared::terre::depart(v));
            shared::terre::naissance(graine, voulu)
        }
    };
    // Sans ses donnees, on ne nait pas sur la Terre : la partie commence ailleurs, et y reviendra.
    if shared::terre::globe(terre) && !planete::attendre() {
        return JAPON;
    }
    if connu.is_none() {
        if let Some(mot) = shared::terre::mot_depart(terre) {
            let _ = disque::ecrire(&d.join(shared::terre::PAYS_DEPART), mot.as_bytes());
        }
    }
    terre
}

/// Demande un pays de depart pour la partie du dossier `dir` (option `--pays` du serveur) : « hasard », ou le mot d'un
/// pays. Le pays d'une partie deja commencee ne change jamais. Renvoie ce qu'il faut dire a l'hote, s'il y a lieu.
pub fn demander_pays(dir: &std::path::Path, mot: &str) -> Result<Option<String>, String> {
    let fichier = dir.join(shared::terre::PAYS_DEPART);
    let voulu = shared::terre::depart(mot);
    if voulu.is_none() && !matches!(mot.trim().to_lowercase().as_str(), "hasard" | "aleatoire" | "aléatoire") {
        let mots: Vec<&str> = shared::terre::NATIONS.iter().map(|n| n.mot).collect();
        return Err(format!("pays inconnu : « {mot} ». Choix : hasard, {}, {}", mots.join(", "), shared::terre::MOT_GLOBE));
    }
    let ecrit = std::fs::read_to_string(&fichier).ok().and_then(|t| shared::terre::depart(&t));
    if ecrit.is_some() || disque::existe(&dir.join("monde.bin")) {
        let ici = ecrit.unwrap_or(JAPON);
        return Ok(voulu.filter(|v| *v != ici).map(|_| format!("ce monde a déjà commencé ({}) : son pays de départ ne change pas", shared::terre::nom(ici))));
    }
    if let Some(mot) = voulu.and_then(shared::terre::mot_depart) {
        std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&fichier, mot)).map_err(|e| format!("impossible d'écrire {} : {e}", fichier.display()))?;
    }
    Ok(None)
}

/// Tout ce qui appartient a une dimension.
struct Realm {
    world: World,
    drops: Vec<Drop>,
    mobs: Vec<mobs::Mob>,
    projs: Vec<mobs::Proj>,
    rockets: Vec<hanabi::Rocket>,
    /// Les Yeux de Ryūjin en vol (voir `ryujin_me`).
    eyes: Vec<ryujin_me::Eye>,
    cont_dirty: HashSet<[i32; 3]>,
}

impl Realm {
    fn new(world: World) -> Realm {
        Realm { world, drops: Vec::new(), mobs: Vec::new(), projs: Vec::new(), rockets: Vec::new(), eyes: Vec::new(), cont_dirty: HashSet::new() }
    }

    /// Plus rien n'y bouge : aucun chunk charge, rien par terre ni en l'air, aucune mise a jour en attente.
    fn idle(&self) -> bool {
        let w = &self.world;
        w.chunks.is_empty() && w.updates.is_empty() && w.ticks.is_empty() && self.drops.is_empty() && self.projs.is_empty() && self.rockets.is_empty() && self.eyes.is_empty()
    }
}

impl Server {
    #[cfg(test)]
    fn new(seed: u32, dir: Option<PathBuf>) -> Server {
        Server::with_accounts(seed, dir, accounts::Accounts::default())
    }

    #[cfg(test)]
    fn with_accounts(seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts) -> Server {
        Server::build(seed, dir, accounts, None)
    }

    /// `packs` : les mods de la partie. None laisse en l'etat les blocs de mods connus du programme.
    fn build(seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts, packs: Option<Vec<shared::mods::Pack>>) -> Server {
        Server::build_with(seed, dir, accounts, packs, true)
    }

    /// `contenu` : faux pour un serveur prepare d'avance (n° 140) : les blocs de ses mods ne deviennent ceux du
    /// programme qu'a son depart.
    fn build_with(seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts, packs: Option<Vec<shared::mods::Pack>>, contenu: bool) -> Server {
        // Une sauvegarde coupee en route se termine avant toute lecture.
        if let Some(d) = &dir {
            disque::reprendre(d);
        }
        // Les blocs des mods doivent etre connus avant que le monde ne soit lu.
        let mods = packs.map(|p| {
            let host = mods::Host::load(p, dir.as_deref());
            if contenu {
                shared::mods::set_content(host.content.clone());
            }
            host
        });
        // Regles : celles du fichier ; a defaut, un monde deja cree garde sa liberte d'avant, un monde neuf est en survie normale.
        let rules = match dir.as_ref().map(|d| (d.join("regles.txt"), disque::existe(&d.join("monde.bin")))) {
            Some((file, old)) => match std::fs::read_to_string(&file) {
                Ok(text) => shared::rules::Rules::parse(&text),
                Err(_) if old => shared::rules::Rules::legacy(),
                Err(_) => shared::rules::Rules::default(),
            },
            None => shared::rules::Rules::default(),
        };
        let save_dir = dir.clone();
        let save_dir_for_rules = dir.clone();
        let vieux = dir.as_ref().is_some_and(|d| disque::existe(&d.join("monde.bin")));
        let world = World::open(seed, dir.clone(), 0);
        if world.lifted {
            lift_players(&world);
        }
        let naissance = pays_de_naissance(dir.as_deref(), world.full, vieux);
        // Les autres mondes s'ouvrent a la premiere visite (voir `enter`).
        let parked = Default::default();
        let mut srv = Server {
            rng: Rng::new(world.seed as u64 ^ 0xABCD),
            time: world.time,
            day: world.day,
            weather: world.weather,
            ciels: Default::default(),
            coulees: Default::default(),
            seve: Default::default(),
            weather_cycle: true,
            naissance,
            horizon: Default::default(),
            portails: portail::Paires::lire(&save_dir),
            vie: vie::Vie::lire(&save_dir),
            atelier: Default::default(),
            telesieges: Default::default(),
            alpage: Default::default(),
            seaux: HashMap::new(),
            cours: HashMap::new(),
            ambiances: Vec::new(),
            ici: Default::default(),
            par_groupe: false,
            bourgs: Default::default(),
            trains: Default::default(),
            airs: Vec::new(),
            portes: Vec::new(),
            conteurs: HashMap::new(),
            tornades_domptees: HashSet::new(),
            musiques: HashMap::new(),
            parties_de_billes: HashMap::new(),
            recits: Vec::new(),
            saluts: HashMap::new(),
            au_village: HashMap::new(),
            alpes: Default::default(),
            parties: Vec::new(),
            fers: Vec::new(),
            rodeos: HashMap::new(),
            courses_a_cheval: HashMap::new(),
            repos_de_course: HashMap::new(),
            arrives: HashSet::new(),
            ouverts: HashSet::from([JAPON]),
            traverse: false,
            dim: 0,
            parked,
            rules,
            save_dir,
            terre: Default::default(),
            lieux_astraux: None,
            accounts,
            world,
            tick: 0,
            frozen: false,
            empty: HashMap::new(),
            asleep: false,
            tps: TPS as f64,
            mspt: 0.0,
            clients: HashMap::new(),
            spawn: [0.0; 3],
            drops: Vec::new(),
            next_drop: 1,
            cont_dirty: HashSet::new(),
            mobs: Vec::new(),
            projs: Vec::new(),
            emaki_due: Vec::new(),
            mods,
            mod_kicks: Vec::new(),
            mod_bus: Vec::new(),
            mod_bus_busy: false,
            mod_deaths: Vec::new(),
            xp_due: Vec::new(),
            tours: 0,
            sign_due: Vec::new(),
            hinagata: HashMap::new(),
            trials: Vec::new(),
            series: None,
            failed_tests: Vec::new(),
            breach: 0,
            blame: None,
            blame_with: None,
            blame_msg: None,
            fonctions: HashMap::new(),
            fonction_tags: HashMap::new(),
            fonction_tags_absentes: Default::default(),
            packs: Default::default(),
            fn_ret: None,
            fn_depth: 0,
            fn_budget: 0,
            fn_loaded: false,
            swirls_sent: HashMap::new(),
            blast: 0,
            charged: false,
            blast_skull: 0,
            orochi_shown: false,
            legendes: Default::default(),
            rares: Default::default(),
            liens: Default::default(),
            vibes: Vec::new(),
            heard: HashMap::new(),
            shrieks: HashMap::new(),
            goke: HashMap::new(),
            funki: HashMap::new(),
            spare_rails: false,
            game: save_dir_rules(&save_dir_for_rules),
            scores: save_dir_scores(&save_dir_for_rules),
            border: kyokai::load(&save_dir_for_rules),
            ordres: ordres::State::load(&save_dir_for_rules),
            reports: Vec::new(),
            dig_ench: shared::ench::Ench::NONE,
            dig_tool: None,
            digger: None,
            pvp: true,
            books: soshi::load(&save_dir_for_rules),
            plans: science::load(&save_dir_for_rules),
            ouvrages: ateliers::load(&save_dir_for_rules),
            postes: HashMap::new(),
            biblio: Default::default(),
            jubako: jubako::load(&save_dir_for_rules),
            names: nafuda::load(&save_dir_for_rules),
            bags: kinchaku::load(&save_dir_for_rules),
            cordes: Vec::new(),
            rockets: {
                hanabi::load(&save_dir_for_rules);
                Vec::new()
            },
            eyes: Vec::new(),
            maps: ezu::load(&save_dir_for_rules),
            regen: true,
            spawning: true,
            spawn_area: Default::default(),
            empty_since: None,
            perms: save_dir_for_rules.as_ref().and_then(|d| std::fs::read_to_string(d.join("permissions.txt")).ok()).map_or_else(Default::default, |t| shared::permissions::Perms::parse(&t)),
            kodama_rest: HashMap::new(),
            kodama_out: HashMap::new(),
            makura_tick: 0,
            patrol_next: 0,
            patrol_marks: HashMap::new(),
            mineur_next: HashMap::new(),
            raids: Default::default(),
            private: false,
            host_account: None,
            local: false,
            hosted: None,
            door: None,
            max_players: 0,
            status: Default::default(),
        };
        for (rule, on) in srv.mods.as_ref().map(|h| h.initial_rules()).unwrap_or_default() {
            srv.set_rule(&rule, on);
        }
        srv.install_pays();
        srv.spawn = srv.find_spawn();
        srv.wake_mobs();
        // Aide au developpement : EPICUBE_DEMO=zoo place une creature de chaque genre devant le joueur.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "zoo") {
            let o = Vec3::from(srv.spawn);
            for kind in 0..9 {
                let pos = o + Vec3::new((kind as f64 - 4.0) * 1.6, 6.0, 7.0);
                srv.spawn_mob(kind, pos, 0.0, shared::mobs::max_hp(kind));
            }
        }
        // Aide au developpement : EPICUBE_DEMO=grotte fait apparaitre le joueur dans une grotte moussue.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "grotte") {
            let seed = srv.world.graine();
            'search: for i in 0..4000 {
                let (x, z) = ((i % 63) * 9 - 280, (i / 63) * 9 - 280);
                if gen::cavern_here(seed, x, 28, z) != gen::Cavern::Mossy {
                    continue;
                }
                srv.world.ensure((x >> 4, z >> 4));
                for y in 16..40 {
                    let at = |dy: i32| srv.world.get([x, y + dy, z]).map(|b| b.0);
                    if at(-1) == Some(blocks::MOSS) && at(0) == Some(AIR) && at(1) == Some(AIR) && at(2) == Some(AIR) && at(3) == Some(AIR) {
                        srv.spawn = [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5];
                        // Quelques lanternes pour y voir.
                        srv.world.set([x, y, z + 1], blocks::TORCH, 0);
                        srv.world.set([x + 1, y, z], blocks::TORCH, 0);
                        for (dx, dz) in [(2, 3), (-3, 5), (4, 8), (-2, 10), (1, 14), (6, 4), (-6, 7)] {
                            for dy in -4..5 {
                                let q = [x + dx, y + dy, z + dz];
                                srv.world.ensure((q[0] >> 4, q[2] >> 4));
                                let solid = srv.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|b| blocks::opaque(b.0));
                                if solid && srv.world.get(q).is_some_and(|b| b.0 == AIR) {
                                    srv.world.set(q, blocks::TORCH, 0);
                                    break;
                                }
                            }
                        }
                        break 'search;
                    }
                }
            }
        }
        // Aide au developpement : EPICUBE_DEMO=sous:Kurayami (ou Io, Dripstone, Mossy) fait apparaitre le joueur dans le
        // paysage souterrain de ce nom le plus proche (generation 2), sur un sol, avec des lanternes autour.
        if let Some(name) = std::env::var("EPICUBE_DEMO").ok().and_then(|v| v.strip_prefix("sous:").map(str::to_string)) {
            let seed = srv.world.graine();
            let kinds = [gen::Cavern::Plain, gen::Cavern::Mossy, gen::Cavern::Dripstone, gen::Cavern::Kurayami, gen::Cavern::Io];
            if let Some(want) = kinds.into_iter().find(|k| format!("{k:?}") == name) {
                // D'abord le climat seul (au coeur d'une tache, a 4 800 blocs au plus), puis les trente plus proches.
                let fits = |x: i32, z: i32| {
                    let cl = shared::chikei::climate(seed, x, z);
                    gen::cave_kind(&cl, 0.5) == want || gen::cave_kind(&cl, 1.2) == want
                };
                let spots: Vec<(i32, i32)> = (0..200i32).flat_map(|r| (-r..=r).flat_map(move |a| [(a, -r), (a, r), (-r, a), (r, a)])).map(|(a, b)| (a * 24, b * 24)).filter(|&(x, z)| fits(x, z) && [(24, 0), (-24, 0), (0, 24), (0, -24)].iter().all(|(dx, dz)| fits(x + dx, z + dz))).take(30).collect();
                'found: for (x, z) in spots {
                    {
                        for (dx, dz) in [(-16, -16), (16, -16), (-16, 16), (16, 16)] {
                            srv.world.ensure(((x + dx) >> 4, (z + dz) >> 4));
                        }
                        // On fouille tout le chunk, une colonne sur deux.
                        let spot = (0..64).map(|k| ((x & !15) + (k % 8) * 2, (z & !15) + (k / 8) * 2)).find_map(|(x, z)| {
                            let h = gen::column_pays(seed, x, z).0;
                            (6..h - 20).find(|&y| {
                                let at = |dy: i32| srv.world.get([x, y + dy, z]).map(|b| b.0);
                                let floor = at(-1).is_some_and(blocks::opaque);
                                let room = || (-2..=2).all(|dx| (-2..=2).all(|dz| (1..3).all(|dy| srv.world.get([x + dx, y + dy, z + dz]).is_some_and(|b| b.0 == AIR))));
                                floor && (0..4).all(|dy| at(dy) == Some(AIR)) && gen::cavern_at(seed, x, y, z, h) == want && room()
                            }).map(|y| (x, y, z))
                        });
                        if let Some((x, y, z)) = spot {
                            {
                                srv.spawn = [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5];
                                for (dx, dz) in [(0, 1), (2, 3), (-3, 5), (4, 8), (-2, 10), (1, 14), (6, 4), (-6, 7), (3, -3), (-4, -2)] {
                                    for dy in -4..5 {
                                        let q = [x + dx, y + dy, z + dz];
                                        srv.world.ensure((q[0] >> 4, q[2] >> 4));
                                        let solid = srv.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|b| blocks::opaque(b.0));
                                        if solid && srv.world.get(q).is_some_and(|b| b.0 == AIR) {
                                            srv.world.set(q, blocks::TORCH, 0);
                                            break;
                                        }
                                    }
                                }
                                break 'found;
                            }
                        }
                    }
                }
            }
        }
        // Aide au developpement : EPICUBE_DEMO=village fait apparaitre le joueur a l'entree du village le plus proche.
        // EPICUBE_DEMO=village:<Plains|Desert|Savanna|Snowy|Taiga> : sur la place du plus proche village de ce style.
        if let Some(v) = std::env::var("EPICUBE_DEMO").ok().filter(|v| v.starts_with("village")) {
            use shared::structures::{self as st, Style};
            let seed = srv.world.graine();
            let style = [Style::Plains, Style::Desert, Style::Savanna, Style::Snowy, Style::Taiga].into_iter().find(|s| v.ends_with(&format!(":{s:?}")));
            let found = match style {
                Some(style) if seed.deep() => st::find_village(seed, style, 0, 0, 12000),
                _ => st::find(seed, st::Kind::Village, 0, 0, 6000),
            };
            if let Some(v) = found {
                // Generation 1 : a l'entree, sous le torii ; generation 2 : sur la place du puits.
                let (x, z) = if seed.deep() { (v.x + 3, v.z + 3) } else { (v.x + 7, v.z - 26) };
                let h = gen::generate(0, seed, x.div_euclid(16), z.div_euclid(16)).top(x.rem_euclid(16) as usize, z.rem_euclid(16) as usize).unwrap_or(v.y as usize);
                srv.spawn = [x as f64 + 0.5, h as f64 + 1.05, z as f64 + 0.5];
            }
        }
        // EPICUBE_DEMO=ouvrage:<Shrine|Kofun|Temple|Ruin|Hut|Kamakura|Yagura|Camp|Yashiki|Jingu|Ryugu|Kurayami|Dojo|Epave|Wako|Minasoko|Shukuba|Kozan> : devant le plus proche ouvrage de ce genre.
        if let Some(v) = std::env::var("EPICUBE_DEMO").ok().and_then(|v| v.strip_prefix("ouvrage:").map(str::to_string)) {
            use shared::structures::{self as st, Kind};
            let seed = srv.world.graine();
            let kind = [Kind::Shrine, Kind::Kofun, Kind::Temple, Kind::Ruin, Kind::Hut, Kind::Kamakura, Kind::Yagura, Kind::Camp, Kind::Yashiki, Kind::Jingu, Kind::Ryugu, Kind::Kurayami, Kind::Dojo, Kind::Epave, Kind::Wako, Kind::Minasoko, Kind::Shukuba, Kind::Kozan].into_iter().find(|k| format!("{k:?}") == v);
            if let Some(s) = kind.and_then(|k| st::find(seed, k, 0, 0, 12000)) {
                let back = match s.kind {
                    Kind::Yagura => 30,
                    Kind::Yashiki => 40,
                    _ => 12,
                };
                let (x, z) = (s.x + 2, s.z - back);
                let h = gen::generate(0, seed, x.div_euclid(16), z.div_euclid(16)).top(x.rem_euclid(16) as usize, z.rem_euclid(16) as usize).unwrap_or(s.y as usize);
                srv.spawn = [x as f64 + 0.5, h as f64 + 1.05, z as f64 + 0.5];
                // Le yashiki : dans la salle d'entree, ou devant la porte avec EPICUBE_DEHORS.
                // G91 : en generation 4, dans le genkan du manoir, ou devant sa porte.
                if s.kind == Kind::Yashiki && seed.gen() >= 4 {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    let m = shared::yakata::mansion(p.seed, p.origin, p.rot);
                    let e = m.pieces.iter().find(|q| q.kind == shared::yakata::kind::ENTRANCE).unwrap();
                    let out = std::env::var("EPICUBE_DEHORS").is_ok_and(|v| !v.is_empty());
                    let at = e.world(if out { [19, 1, 7] } else { [12, 1, 7] });
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("yashiki en {:?}, rotation {}", p.origin, p.rot);
                } else if s.kind == Kind::Yashiki {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    let plan = st::yashiki_plan(p.seed);
                    let out = std::env::var("EPICUBE_DEHORS").is_ok_and(|v| !v.is_empty());
                    let at = p.world([plan.door * 8 + 4, 1, if out { -14 } else { 4 }]);
                    let y = if out { gen::generate(0, seed, at[0].div_euclid(16), at[2].div_euclid(16)).top(at[0].rem_euclid(16) as usize, at[2].rem_euclid(16) as usize).map_or(at[1], |t| t as i32 + 1) } else { at[1] };
                    srv.spawn = [at[0] as f64 + 0.5, y as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("yashiki en {:?}, rotation {}", p.origin, p.rot);
                }
                // Le Chika-jingū : sur l'estrade de la salle du portail, dans son coin nord-ouest (regard 45 : le portail).
                // G86 : en generation 4, sur l'estrade de la salle du portail du fort.
                if s.kind == Kind::Jingu && seed.gen() >= 4 {
                    let f = shared::kairo::fort(seed, s.x.div_euclid(16), s.z.div_euclid(16)).unwrap();
                    let at = f.stage();
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("fort en {:?}, portail en {:?}", f.bb(), f.ring_center());
                } else if s.kind == Kind::Jingu {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    let plan = shared::jingu::plan(p.seed);
                    let (a, b) = plan.portal;
                    let (fx, fz) = plan.portal_door();
                    let at = p.world([a * 8 + 5, 3, b * 8 + 5]);
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("chika-jingu en {:?}, portail en {:?}, porte vers {:?}", p.origin, p.world([a * 8 + 8, 3, b * 8 + 8]), (fx, fz));
                }
                // Le Ryūgū-jō : dans la cour, devant la porte, face au donjon (il est tourne de `rot`).
                if s.kind == Kind::Ryugu {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    let at = p.world([28 - 29, 4, 52 - 29]);
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("ryugu-jo en {:?}, rotation {}, donjon en {:?}", p.origin, p.rot, p.world([0, 4, 0]));
                }
                // Le dōjō des épreuves : dans la grande salle, au sud de l'estrade (regard 180 : l'autel du kamaitachi).
                if s.kind == Kind::Dojo {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    // G95 : en generation 4, au milieu de la salle du bout.
                    let at = if p.t == st::P_DOJO4 { p.world([9, 1, 9]) } else { p.world([31, 1, 39]) };
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("dojo en {:?}", p.origin);
                }
                // Les galeries de mine : dans la salle de depart.
                if s.kind == Kind::Kozan {
                    srv.spawn = [s.x as f64 + 0.5, s.y as f64 + 1.05, s.z as f64 + 0.5];
                    eprintln!("galeries de mine en {:?}", (s.x, s.y, s.z));
                }
                // Le relais enseveli : sur la tete de sa tour, au ras du sol.
                if s.kind == Kind::Shukuba {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    // G93 : en generation 4, sur le sommet de la tour des ruines des pistes.
                    let at = if p.t == st::P_ISEKI { p.world([2, 17, 2]) } else { p.world([0, 16, 0]) };
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("relais enseveli en {:?}, rotation {}", p.origin, p.rot);
                }
                // Les torii engloutis : devant le torii du grand sanctuaire (ou au bord de la petite ruine), sous l'eau.
                if s.kind == Kind::Minasoko {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    let at = p.world([7, 2, -3]);
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("torii engloutis en {:?}, rotation {}, {} pieces, vers {:?}", p.origin, p.rot, st::layout_of(seed, &s).unwrap().pieces.len(), p.world([7, 2, 8]));
                }
                // L'epave : a son flanc, a mi-hauteur de la coque, face a elle (regard 90 selon `rot`).
                if s.kind == Kind::Epave {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    let at = p.world([-14, 13, 8]);
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("epave en {:?}, rotation {}, variante {:?}", p.origin, p.rot, shared::nanpa::VARIANTS[p.depth as usize]);
                }
                // La Cite de Kurayami : sur l'avenue, devant l'Ōmon (regard vers lui selon `rot`).
                if s.kind == Kind::Kurayami {
                    let p = st::layout_of(seed, &s).unwrap().pieces[0];
                    // G94 : en generation 4, dans le hall, devant l'Ōmon.
                    let at = if p.t == st::P_KODAI { p.world([5, 2, 20]) } else { p.world([20 - 40, 1, 36 - 40]) };
                    srv.spawn = [at[0] as f64 + 0.5, at[1] as f64 + 0.05, at[2] as f64 + 0.5];
                    eprintln!("cite de kurayami en {:?}, rotation {}, omon en {:?}", p.origin, p.rot, p.world([0, 10, 0]));
                }
            }
        }
        // EPICUBE_DEMO=torii:<Surface|Underground|Buried|Overgrown|Sunken|Mountain|Drowned> : devant le plus proche torii en
        // ruine de cette sorte (generation 2), a hauteur de son cadre.
        if let Some(v) = std::env::var("EPICUBE_DEMO").ok().and_then(|v| v.strip_prefix("torii:").map(str::to_string)) {
            use shared::structures as st;
            let seed = srv.world.graine();
            let found = st::sites_in(seed, &[shared::haichi::RUINED_PORTALS], 0, 0, 12000).into_iter().find(|l| format!("{:?}", st::RUIN_KINDS[l.pieces[0].depth as usize]) == v);
            if let Some(l) = found {
                let p = l.pieces[0];
                let pocket = st::RUIN_KINDS[p.depth as usize].pocket();
                let at = p.world([0, 1, if pocket { -2 } else { -9 }]);
                let y = if pocket { at[1] } else { gen::generate(0, seed, at[0].div_euclid(16), at[2].div_euclid(16)).top(at[0].rem_euclid(16) as usize, at[2].rem_euclid(16) as usize).map_or(at[1], |t| t as i32 + 1) };
                srv.spawn = [at[0] as f64 + 0.5, y as f64 + 0.05, at[2] as f64 + 0.5];
                eprintln!("torii {v} en {:?}, rotation {}", p.origin, p.rot);
            }
        }
        // Aide au developpement : EPICUBE_DEMO=lointain fait apparaitre le joueur tout pres de la bordure du monde.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "lointain") {
            let seed = srv.world.graine();
            let start = shared::WORLD_BORDER as i32 - 10_000;
            let open = |x: i32| {
                let h = gen::column(seed, x, 8).0;
                let c = gen::generate(0, seed, x >> 4, 0);
                (h > seed.sea() + 2 && h < 150 && c.top((x & 15) as usize, 8) == Some(h as usize)).then_some((x, h))
            };
            if let Some((x, h)) = (0..2000).find_map(|i| open(start + i * 3)) {
                srv.spawn = [x as f64 + 0.5, h as f64 + 1.05, 8.5];
            }
        }
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "ferme") {
            srv.demo_farm();
        }
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "circuits") {
            srv.demo_circuits();
        }
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "construction") {
            srv.demo_construction();
        }
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "bannieres") {
            srv.demo_banners();
        }
        match std::env::var("EPICUBE_DEMO").as_deref() {
            Ok("bois") => srv.demo_woods(None),
            Ok("menuiserie") => srv.demo_joinery(),
            Ok("barques") => srv.demo_boats(),
            Ok("panneaux" | "ecriture" | "ecriture-ema") => srv.demo_signs(),
            Ok("etageres") => srv.demo_shelves(),
            Ok("pierres") => srv.demo_stones(0),
            Ok("pierres2") => srv.demo_stones(1),
            Ok("rangement") => srv.demo_storage(),
            Ok("mer") => srv.demo_mer(),
            Ok("usagi") => srv.demo_usagi(),
            Ok("yagi") => srv.demo_yagi(),
            Ok("umigame") => srv.demo_umigame(),
            Ok("panda") => srv.demo_panda(),
            Ok("higuma") => srv.demo_higuma(),
            Ok("gama") => srv.demo_gama(),
            Ok("komori") => srv.demo_komori(),
            Ok("koke") => srv.demo_koke(),
            Ok("baku") => srv.demo_baku(),
            Ok("senzanko") => srv.demo_senzanko(),
            Ok("kitsune") => srv.demo_kitsune(),
            Ok("mejiro") => srv.demo_mejiro(),
            Ok("yamaneko") => srv.demo_yamaneko(),
            Ok("iruka") => srv.demo_iruka(),
            Ok("osanshouo") => srv.demo_osanshouo(),
            Ok("omugai") => srv.demo_omugai(),
            Ok("miira") => srv.demo_miira(),
            Ok("shachi") => srv.demo_shachi(),
            Ok("io") => srv.demo_io(),
            Ok("folk") => srv.demo_folk(),
            Ok("veillee") => srv.demo_night(),
            Ok("nio") => srv.demo_nio(),
            Ok("daruma") => srv.demo_daruma(),
            Ok("gyoshonin") => srv.demo_trader(),
            Ok("nobushi") => srv.demo_nobushi(),
            Ok("onmyoji") => srv.demo_onmyoji(),
            Ok("ushi") => srv.demo_ushi(),
            Ok("gaki") => srv.demo_gaki(),
            Ok("okubi") => srv.demo_okubi(),
            Ok("yogan") => srv.demo_yogan(),
            Ok("gashadokuro") => srv.demo_gashadokuro(),
            Ok("inoshishi") => srv.demo_inoshishi(),
            Ok("inoshishibito") => srv.demo_inoshishibito(),
            Ok("yogangani") => srv.demo_yogangani(),
            Ok("toride") => srv.demo_toride(),
            Ok("onigashima") => srv.demo_onigashima(),
            Ok("ryujin") => srv.demo_ryujin(),
            Ok("sazae") => srv.demo_sazae(),
            Ok("jubako") => srv.demo_jubako(),
            Ok("dokuro") => srv.demo_dokuro(),
            Ok("orochi") => srv.demo_orochi(),
            Ok("toro") => srv.demo_toro(),
            Ok("sasayaki") => srv.demo_sasayaki(),
            Ok("kuraoni") => srv.demo_kuraoni(),
            Ok("shinbitsu") => srv.demo_shinbitsu(),
            Ok("celeste") => srv.demo_celeste(),
            Ok("hanabi") => srv.demo_hanabi(),
            Ok("glycine") => srv.demo_glycine(),
            Ok("hoiban") => srv.demo_hoiban(),
            Ok("ezu" | "ezudai") => srv.demo_ezu(),
            Ok("sango") => srv.demo_sango(),
            Ok("ryugu") => srv.demo_ryugu(),
            Ok("kaimen") => srv.demo_kaimen(),
            Ok("kanju") => srv.demo_kanju(),
            Ok("bulles") => srv.demo_bulles(),
            Ok("shonyu") => srv.demo_shonyu(),
            Ok("suisho") => srv.demo_suisho(),
            Ok("goke") => srv.demo_goke(),
            Ok("kanketsu") => srv.demo_kanketsu(),
            Ok("hachi") => srv.demo_hachi(),
            Ok("hakkutsu") => srv.demo_hakkutsu(),
            Ok("haniwa") => srv.demo_haniwa(),
            Ok("kagami") => srv.demo_kagami(),
            Ok("yoroi-kake") => srv.demo_yoroi_kake(),
            Ok("kazari") => srv.demo_kazari(),
            Ok("tsubu") => srv.demo_tsubu(),
            Ok("makie") => srv.demo_makie(),
            Ok("kekkai") => srv.demo_kekkai(),
            Ok("ema") => srv.demo_ema(),
            Ok("hinagata") => srv.demo_hinagata(),
            Ok("kumiki") => srv.demo_kumiki(),
            Ok("kensa") => srv.demo_kensa(),
            Ok("ashiba") => srv.demo_ashiba(),
            Ok("kubi") => srv.demo_kubi(),
            Ok("tokonoma") => srv.demo_tokonoma(),
            Ok("kakejiku") => srv.demo_kakejiku(),
            Ok("bonsho") => srv.demo_bonsho(),
            Ok("chikuonki") => srv.demo_chikuonki(),
            Ok("raid") => srv.demo_raid(),
            Ok("kesaran") => srv.demo_kesaran(),
            Ok("oni") => srv.demo_oni(),
            Ok("yoroi") => srv.demo_yoroi(),
            Ok("bambou") => srv.demo_bamboo(),
            Ok("fleurs") => srv.demo_flowers(),
            Ok("tsuta") => srv.demo_vines(),
            Ok("kinoko") => srv.demo_mushrooms(),
            Ok("kusa") => srv.demo_grasses(),
            Ok("satsuki") => srv.demo_satsuki(),
            Ok("fuki") => srv.demo_fuki(),
            Ok("kakao") => srv.demo_kakao(),
            Ok("saru") => srv.demo_saru(),
            Ok("ochiba") => srv.demo_ochiba(),
            Ok("haigoke") => srv.demo_haigoke(),
            Ok("hotaru") => srv.demo_hotaru(),
            Ok("kodama") => srv.demo_kodama(),
            Ok("hirugi") => srv.demo_hirugi(),
            Ok("terres") => srv.demo_terres(),
            Ok("cultures") => srv.demo_cultures(),
            Ok("arbres") => srv.demo_woods(Some(std::env::var("EPICUBE_ARBRES").unwrap_or_default().split(',').filter_map(|k| k.trim().parse().ok()).collect())),
            _ => {}
        }
        // Aide au developpement : EPICUBE_DEMO=orage lance un orage qui dure ; EPICUBE_DEMO=neige, une averse
        // au pays de neige (le joueur y apparait).
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "orage" || v == "neige") {
            let snow = std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "neige");
            srv.set_weather(if snow { 1 } else { 2 }, 1_000_000);
            if snow {
                let seed = srv.world.graine();
                let found = (0..200).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 16, -r * 16), (a * 16, r * 16), (-r * 16, a * 16), (r * 16, a * 16)])).find(|&(x, z)| {
                    let h = gen::column(seed, x, z).0;
                    gen::precip_at(seed, x, h + 1, z) == 2
                });
                if let Some((x, z)) = found {
                    srv.world.ensure((x >> 4, z >> 4));
                    let y = srv.arrival_y(x, z);
                    srv.spawn = [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5];
                }
            }
        }
        // Aide au developpement : EPICUBE_DEMO=relief fait apparaitre le joueur pres du plus haut sommet des environs
        // (a moins de 1 500 blocs), pour voir le relief.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "relief") {
            let seed = srv.world.graine();
            let spots = (-24..=24).flat_map(|i| (-24..=24).map(move |j| (i * 64, j * 64)));
            if let Some((x, z)) = spots.max_by_key(|&(x, z)| gen::column(seed, x, z).0) {
                let (x, z) = (x - 24, z - 24);
                srv.world.ensure((x >> 4, z >> 4));
                let y = srv.arrival_y(x, z);
                srv.spawn = [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5];
            }
        }
        // Aide au developpement : EPICUBE_DEMO=pays:CherryGrove fait apparaitre le joueur dans le pays le plus proche
        // de ce nom (a moins de 4 000 blocs, au coeur d'une tache de 80 blocs), au-dessus du sol.
        if let Some(name) = std::env::var("EPICUBE_DEMO").ok().and_then(|v| v.strip_prefix("pays:").map(str::to_string)) {
            let seed = srv.world.graine();
            let want = shared::pays::ALL.into_iter().find(|p| format!("{p:?}") == name);
            let spot = want.and_then(|want| (0..125).flat_map(|r: i32| (-r..=r).flat_map(move |a| [(a * 32, -r * 32), (a * 32, r * 32), (-r * 32, a * 32), (r * 32, a * 32)])).find(|&(x, z)| [(0, 0), (40, 0), (-40, 0), (0, 40), (0, -40)].iter().all(|(dx, dz)| gen::pays_at(seed, x + dx, z + dz) == want)));
            if let Some((x, z)) = spot {
                srv.world.ensure((x >> 4, z >> 4));
                let y = srv.top_solid_any(x, z).map_or(seed.sea(), |y| y + 1).max(seed.sea() + 1);
                srv.spawn = [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5];
            }
        }
        // Aide au developpement : EPICUBE_DEMO=feu met le feu a une cabane de planches devant le joueur.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "feu") {
            let s0 = [srv.spawn[0].floor() as i32, srv.spawn[1].floor() as i32, srv.spawn[2].floor() as i32];
            // Un terrain degage de 13 x 13 devant le joueur, puis la cabane, a 6 blocs.
            for dx in -6..=6i32 {
                for dz in -2..=12i32 {
                    for dy in -1..9 {
                        let p = [s0[0] + dx, s0[1] + dy, s0[2] + dz];
                        srv.world.ensure((p[0] >> 4, p[2] >> 4));
                        srv.world.set(p, if dy == -1 { blocks::STONE } else { AIR }, 0);
                    }
                }
            }
            let o = [s0[0], s0[1], s0[2] + 8];
            for dx in -2..=2i32 {
                for dz in -2..=2i32 {
                    for dy in 0..4 {
                        if dx.abs() == 2 || dz.abs() == 2 || dy == 3 {
                            srv.world.set([o[0] + dx, o[1] + dy, o[2] + dz], blocks::PLANKS, 0);
                        }
                    }
                }
            }
            // Le feu au pied du mur de facade.
            for dx in -1..=1 {
                srv.world.set([o[0] + dx, o[1], o[2] - 3], blocks::FIRE, 0);
            }
        }
        // Aide au developpement : EPICUBE_DEMO=lave fait apparaitre le joueur dans un bassin de lave de deux
        // blocs de fond, bord de pierre a un bloc au-dessus de la lave.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "lave") {
            let o = [srv.spawn[0].floor() as i32, srv.spawn[1].floor() as i32, srv.spawn[2].floor() as i32];
            for dx in -4..=4i32 {
                for dz in -4..=4i32 {
                    for dy in -3..6 {
                        let p = [o[0] + dx, o[1] + dy, o[2] + dz];
                        srv.world.ensure((p[0] >> 4, p[2] >> 4));
                        let rim = dx.abs() == 4 || dz.abs() == 4;
                        let b = if dy == -3 || (rim && dy < 1) { blocks::STONE } else if !rim && dy < 0 { LAVA } else { AIR };
                        srv.world.set(p, b, 0);
                    }
                }
            }
            srv.spawn = [o[0] as f64 + 0.5, o[1] as f64 - 2.0, o[2] as f64 + 0.5];
        }
        srv
    }
}

impl Client {
    fn new(tx: Sender<ServerMsg>, spawn: [f64; 3]) -> Client {
        let now = Instant::now();
        Client {
                        tx,
                        queued: Default::default(),
                        stream: None,
                        sortie: None,
                        same_process: false,
                        batches_out: 0,
                        chunk_rate: None,
                        far_sent: Default::default(),
                        far_queue: Vec::new(),
                        far_at: None,
                        born: now,
                        name: String::new(),
                        score: 0,
                        ping_ms: -1,
                        ping_sent: None,
                        platform: 0,
                        account: [0; 16],
                        verified: false,
                        rest: 0,
                        stride: 0.0,
                        warning: Default::default(),
                        ender: vec![None; shared::shinbitsu::SLOTS],
                        pending: None,
            waiting: None,
            hit_by: None,
            garde: garde::Garde::default(),
            mod_n: 0,
            mod_t: Instant::now(),
                        pos: spawn,
                        grille: None,
                        prev: spawn,
                        yaw: 0.0,
                        pitch: 0.0,
                        hit: [0.5; 3],
                        view: 8,
                        sim: 12,
                        ready: false,
                        moved: false,
                        moved_loin: false,
                        sent: Default::default(),
                        cubes: Default::default(),
                        toits: Default::default(),
                        sphere: None,
                        fenetre: 0,
                        inv: [None; 36],
                        armor: [None; 4],
                        offhand: None,
                        off_sent: 0,
                        sleeping: None,
                        sleep_dim: JAPON,
                        cause: None,
                        combat: Default::default(),
                        kiroku: Default::default(),
                        emaki: Default::default(),
                        recueil: HashSet::new(),
                        recueil_seen: HashSet::new(),
                        gear_sent: [0; 4],
                        trims_sent: [0; 4],
                        tints_sent: [0; 4],
                        xp: 0,
                        xp_dirty: false,
                        level_up_at: 0,
                        xp_seed: 0,
                        held_sent: 0,
                        art_sent: [0; 2],
                        head_sent: 0,
                        xp_delay: 0,
                        skin: None,
                        aiming: false,
                        sneaking: false,
                        sprinting: false,
                        cursor: None,
                        craft: [None; 9],
                        window: Win::None,
                        loom: None,
                        cut: None,
                        cut_from: 0,
                        editing: None,
                        reading: None,
                        titles: HashSet::new(),
                        lectern: None,
                        sel: 0,
                        hp: 20.0,
                        hunger: 20.0,
                        exhaustion: 0.0,
                        on_ground: true,
                        fly: false,
                        mode: 0,
                        fall_peak: spawn[1],
                        chaud: 0,
                        dead: false,
                        regen_t: 0.0,
                        last_dig: now,
                        voice_n: 0,
                        voice_t: now,
                        next_eat: now,
                        said: Vec::new(),
                        reported: None,
                        chat_session: None,
                        chat_index: None,
                        inv_dirty: false,
                        stats_dirty: false,
                        sat_empty: false,
                        told_satiety: [f32::NAN; 2],
                        shirabe: HashMap::new(),
                        dim: 0,
                        air: 10.0,
                        frozen: 0,
                        peau: Default::default(),
                        organisme: None,
                        inv_t: 0.0,
                        home: None,
                        home_dim: 0,
                        last_hit: now,
                        riding: None,
                        attrs: Default::default(),
                        gear: Vec::new(),
                        gear_keys: [0; 6],
                        gear_custom: [false; 6],
                        icon: Default::default(),
                        waypoints_shown: false,
                        credits: false,
                        steer: 0,
                        steed_hp: None,
                        saturation: 5.0,
                        effects: shared::effects::Effects::default(),
                        next_pearl: Instant::now(),
                        next_wind: Instant::now(),
                        wind_floor: None,
                        next_horn: Instant::now(),
                        effects_dirty: false,
                        look: 0,
                        fire: 0,
                        absorb: 0.0,
                        fishing: None,
                        blocking: false,
                        block_since: now.checked_sub(Duration::from_secs(1)).unwrap_or(now),
                        shield_off: 0.0,
                        last_dmg: 0.0,
                        veil_t: 0.0,
                        gliding: false,
                        scoping: false,
                        anvil_name: None,
                        bag_pick: None,
                        unbag: None,
                        shoulders: [None; 2],
                        glide_acc: 0.0,
                        hanabi_known: 0,
                        plans_connus: HashSet::new(),
                        ouvrages_connus: HashSet::new(),
                        lots_connus: HashSet::new(),
                        death: None,
                        bearings: None,
                        gestes: Default::default(),
                        poste: None,
                        cordee: Default::default(),
                        ezu_step: 0,
                        ezu_seen: HashMap::new(),
                        ezu_marks: HashMap::new(),
                        carte: planete::Choix::Ferme,
                        horizon_dit: false,
                        known: Vec3::ZERO,
                        pos_at: now,
                        charge: None,
                    }
    }
}

/// Serveur lance dans un fil ; `stop` sauvegarde puis attend la fin.
pub struct ServerHandle {
    tx: Sender<Event>,
    join: Option<JoinHandle<()>>,
    pub port: u16,
    /// Nombre de joueurs et inscription a l'annuaire, pour l'afficher a celui qui heberge.
    pub status: std::sync::Arc<party::Status>,
    announcer: Option<party::Announcer>,
}

impl ServerHandle {
    pub fn stop(&mut self) {
        // La partie quitte l'annuaire avant de s'arreter.
        self.announcer = None;
        let _ = self.tx.send(Event::Shutdown);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
    /// Bloque jusqu'a l'arret du serveur.
    pub fn wait(&mut self) {
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
        self.announcer = None;
    }
    /// Fonction a appeler depuis un autre fil (Ctrl+C) pour demander l'arret.
    pub fn stopper(&self) -> impl Fn() + Send + 'static {
        let tx = self.tx.clone();
        move || {
            let _ = tx.send(Event::Shutdown);
        }
    }
}

/// Demarre un serveur local sur un port libre (mode solo), joignable de cette machine seulement.
/// `mods` : les mods installes par le joueur, qui s'appliquent a sa partie.
pub fn spawn_local(seed: u32, dir: Option<PathBuf>, mods: Vec<shared::mods::Pack>) -> std::io::Result<ServerHandle> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    launch(listener, seed, dir, accounts::Accounts::local(), Some(mods), None, true)
}

/// n° 140 : un monde du solo prepare pendant les menus. Son serveur est construit d'avance sur son propre fil
/// (monde et dimensions lus, point d'apparition trouve, creatures remises), puis attend : au clic sur Jouer, il
/// n'a plus qu'a partir. Il ne tourne pas avant (le temps du monde ne passe pas dans les menus) et n'ecrit rien
/// de plus que son ouverture normale. Un monde dont un fichier a change depuis (reglages, renommage, sauvegarde
/// d'une partie) est reconstruit au clic ; un monde avec des mods n'est pas construit d'avance (leurs programmes
/// tourneraient deja), seulement ses programmes compiles et ses fichiers lus.
mod pret {
    use super::*;
    use std::path::Path;
    use std::sync::Mutex;

    /// Ce qu'il reste a faire au depart : les reglages de la partie, puis la boucle du serveur.
    pub(super) type Depart = Box<dyn FnOnce(&mut Server) + Send>;

    pub(super) struct Pret {
        pub dir: PathBuf,
        pub seed: u32,
        /// Les fichiers du dossier (hors chunks), tels qu'apres la construction.
        pub empreinte: std::sync::Arc<Mutex<Option<Vec<(std::ffi::OsString, u64, Option<std::time::SystemTime>)>>>>,
        pub go: Sender<Option<Depart>>,
        pub join: JoinHandle<()>,
    }

    pub(super) static PRET: Mutex<Option<Pret>> = Mutex::new(None);

    /// Les fichiers du monde qui comptent pour son ouverture : tous sauf les chunks, relus a la demande.
    pub(super) fn empreinte(dir: &Path) -> Vec<(std::ffi::OsString, u64, Option<std::time::SystemTime>)> {
        let mut v: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|f| {
                let n = f.file_name();
                let n = n.to_string_lossy();
                !(n.starts_with("c_") || (n.starts_with('d') && n.contains("_c_")))
            })
            .map(|f| {
                let m = f.metadata().ok();
                (f.file_name(), m.as_ref().map_or(0, |m| m.len()), m.and_then(|m| m.modified().ok()))
            })
            .collect();
        v.sort();
        v
    }

    /// Laisse tomber le serveur prepare (son fil le defait sans rien ecrire).
    pub(super) fn annuler() {
        if let Some(p) = PRET.lock().unwrap_or_else(|e| e.into_inner()).take() {
            let _ = p.go.send(None);
        }
    }

    /// Le serveur prepare de ce monde, s'il est encore bon.
    pub(super) fn prendre(dir: Option<&Path>, seed: u32) -> Option<Pret> {
        let p = PRET.lock().unwrap_or_else(|e| e.into_inner()).take()?;
        // Encore en construction : on ne l'attend pas (la fenetre ne doit pas se figer) ; une construction neuve part.
        let fait = p.empreinte.lock().unwrap_or_else(|e| e.into_inner()).clone();
        if Some(p.dir.as_path()) == dir && p.seed == seed && fait.is_some_and(|f| f == empreinte(&p.dir)) {
            Some(p)
        } else {
            let _ = p.go.send(None);
            None
        }
    }
}

/// n° 140 : oublie le monde prepare (avant de supprimer un monde, par exemple).
pub fn oublier_prepare() {
    pret::annuler();
}

/// n° 140 : prepare le monde `dir` pendant les menus (voir `pret`). `seed` : celle que recevra `spawn_local` ou
/// `start_party` ; `mods` : les mods de la partie, lus par le fil de preparation. Deja prepare : rien a faire.
pub fn preparer(dir: PathBuf, seed: u32, mods: impl FnOnce() -> Vec<shared::mods::Pack> + Send + 'static) {
    {
        let pret = pret::PRET.lock().unwrap_or_else(|e| e.into_inner());
        if pret.as_ref().is_some_and(|p| p.dir == dir && p.seed == seed) {
            return;
        }
    }
    pret::annuler();
    let empreinte = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (go, go_rx) = mpsc::channel::<Option<pret::Depart>>();
    let (d, fait) = (dir.clone(), empreinte.clone());
    let join = thread::Builder::new().name("serveur".into()).spawn(move || {
        let t = Instant::now();
        let mods = mods();
        if !mods.is_empty() {
            // Des mods : leurs programmes compiles d'avance, et les fichiers du monde lus (cache du systeme).
            for pack in &mods {
                let file = if pack.plugin { Some("plugin.wasm") } else { ["serveur.wasm", "mod.wasm"].into_iter().find(|f| pack.file(f).is_some()) };
                if let Some(bytes) = file.and_then(|f| pack.file(f)) {
                    shared::script::preparer(bytes);
                }
            }
            for f in std::fs::read_dir(&d).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with("monde")) {
                let _ = std::fs::read(f.path());
            }
            return;
        }
        let mut srv = Server::build_with(seed, Some(d.clone()), accounts::Accounts::local(), Some(mods), false);
        // Ce que l'ouverture a confie au fil d'ecriture est sur le disque avant de relever l'empreinte.
        disque::attendre();
        *fait.lock().unwrap_or_else(|e| e.into_inner()) = Some(pret::empreinte(&d));
        if std::env::var_os("EPICUBE_DEMARRAGE").is_some() {
            println!("Serveur : monde prepare en {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
        }
        if let Ok(Some(depart)) = go_rx.recv() {
            if let Some(h) = &srv.mods {
                shared::mods::set_content(h.content.clone());
            }
            shared::fils::priorite_haute();
            depart(&mut srv);
        }
    });
    if let Ok(join) = join {
        *pret::PRET.lock().unwrap_or_else(|e| e.into_inner()) = Some(pret::Pret { dir, seed, empreinte, go, join });
    }
}

/// Demarre le serveur sur `listener`. `dir` = dossier de sauvegarde, `accounts` = regles d'entree.
pub fn start(listener: TcpListener, seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts) -> std::io::Result<ServerHandle> {
    launch(listener, seed, dir, accounts, None, None, false)
}

/// Demarre une partie ouverte aux autres : elle s'inscrit a l'annuaire d'Epicube Craft (si `party.annuaire`
/// est renseigne), tient son nombre de joueurs a jour et refuse l'entree quand elle est complete.
pub fn start_party(listener: TcpListener, seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts, mods: Vec<shared::mods::Pack>, party: party::Party) -> std::io::Result<ServerHandle> {
    launch(listener, seed, dir, accounts, Some(mods), Some(party), false)
}

/// Comme `start`, avec les mods de la partie : les joueurs qui ne les ont pas les recoivent a la connexion.
pub fn start_with_mods(listener: TcpListener, seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts, mods: Vec<shared::mods::Pack>) -> std::io::Result<ServerHandle> {
    launch(listener, seed, dir, accounts, Some(mods), None, false)
}

/// `local` : une partie solo.
fn launch(listener: TcpListener, seed: u32, dir: Option<PathBuf>, accounts: accounts::Accounts, mods: Option<Vec<shared::mods::Pack>>, party: Option<party::Party>, local: bool) -> std::io::Result<ServerHandle> {
    let port = listener.local_addr()?.port();
    let (ev_tx, ev_rx) = mpsc::channel::<Event>();
    let door = Door { tx: ev_tx.clone(), next_id: std::sync::Arc::new(std::sync::atomic::AtomicU32::new(1)) };
    let accept = door.clone();
    thread::spawn(move || accept_loop(listener, accept));
    let own = door.clone();
    let solo = local;
    let status = std::sync::Arc::new(party::Status::default());
    let (shared_status, max_players, mod_count) = (status.clone(), party.as_ref().map_or(0, |p| p.max_players), mods.as_ref().map_or(0, |m| m.iter().filter(|p| !p.plugin).count()) as u16);
    let (private, host_account) = (party.as_ref().is_some_and(|p| p.private), party.as_ref().and_then(|p| p.host));
    let hosted = (party.is_some() || local).then_some(port);
    let depart: pret::Depart = Box::new(move |srv: &mut Server| {
        (srv.max_players, srv.status) = (max_players, shared_status);
        (srv.private, srv.host_account) = (private, host_account);
        (srv.door, srv.local) = (Some(own), solo);
        srv.hosted = hosted;
        srv.run(ev_rx);
    });
    // n° 140 : le serveur de ce monde, prepare pendant les menus (sans mods, entree libre comme en solo).
    let prepared = if accounts == accounts::Accounts::local() && mods.as_ref().is_some_and(|m| m.is_empty()) {
        pret::prendre(dir.as_deref(), seed)
    } else {
        pret::annuler();
        None
    };
    let join = match prepared {
        Some(p) => {
            if std::env::var_os("EPICUBE_DEMARRAGE").is_some() {
                println!("Serveur : monde deja prepare");
            }
            let _ = p.go.send(Some(depart));
            p.join
        }
        None => thread::Builder::new().name("serveur".into()).spawn(move || {
            // Le tick passe devant les fils d'aide (voir `shared::fils`).
            shared::fils::priorite_haute();
            let t = Instant::now();
            let mut srv = Server::build(seed, dir, accounts, mods);
            if std::env::var_os("EPICUBE_DEMARRAGE").is_some() {
                println!("Serveur : monde ouvert en {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
            }
            depart(&mut srv);
        })?,
    };
    let announcer = party.filter(|p| !p.annuaire.is_empty()).map(|p| party::announce(p, port, mod_count, status.clone(), door));
    Ok(ServerHandle { tx: ev_tx, join: Some(join), port, status, announcer })
}


pub use shared::ench::anvil;

/// Degats qu'ajoute le Tranchant d'une lame.
/// Les morts-vivants (Chatiment) : oni, samourai squelette, yurei, hone-uma et kusare-uma.
pub(crate) fn undead(kind: shared::mobs::Espece) -> bool {
    matches!(kind, shared::mobs::ZOMBIE | shared::mobs::SUNA_ONI | shared::mobs::FUNAYUREI | shared::mobs::TSUKIMONO | shared::mobs::SHADE | shared::mobs::MAKURA | shared::mobs::GAKI | shared::mobs::GASHADOKURO | shared::mobs::TATARIGAMI | shared::mobs::OROCHI) || shared::mobs::bone_kind(kind) || shared::mobs::undead_steed(kind) || shared::mobs::kusare_omugai(kind)
}

/// Les arthropodes (Fleau des arthropodes) : tsuchigumo, lanterne hantee (un bombyx).
pub(crate) fn arthropod(kind: shared::mobs::Espece) -> bool {
    matches!(kind, shared::mobs::SPIDER | shared::mobs::JOROGUMO | shared::mobs::BOMBYX | shared::mobs::ISHI_MUSHI | shared::mobs::TAMA_MUSHI)
}

/// Le bonus d'une lame contre ce genre de creature : 2,5 par niveau de Chatiment contre les morts-vivants,
/// de Fleau des arthropodes contre les arthropodes. (Empalement vise les creatures aquatiques : il n'y en
/// a pas encore.)
pub(crate) fn bonus_vs(ench: shared::ench::Ench, kind: shared::mobs::Espece) -> f64 {
    use shared::ench as e;
    let l = if undead(kind) {
        ench.level(e::SMITE)
    } else if arthropod(kind) {
        ench.level(e::BANE_OF_ARTHROPODS)
    } else {
        0
    };
    // L'Empalement : +2,5 par niveau contre les creatures de la mer (le tag aquatic).
    let sea = shared::mobs::aquatic(kind) || kind == shared::mobs::UMIGAME || shared::mobs::shachi_kind(kind);
    2.5 * (l + if sea { ench.level(e::IMPALING) } else { 0 }) as f64
}

/// Le coup plongeant du tetsubo, plus la Densite : un demi-point par bloc de chute et par niveau.
pub(crate) fn smash(drop: f64, ench: shared::ench::Ench) -> f64 {
    let base = items::smash_bonus(drop);
    if base <= 0.0 {
        return 0.0;
    }
    base + 0.5 * ench.level(shared::ench::DENSITY) as f64 * drop
}

pub(crate) fn sharp(ench: shared::ench::Ench) -> f64 {
    match ench.level(shared::ench::SHARPNESS) {
        0 => 0.0,
        l => 0.5 * l as f64 + 0.5,
    }
}

/// Degats du fauchage d'une lame sur les voisins de la cible : 1, plus une part du coup selon le Fauchage.
/// G22 : `ratio`, l'attribut de balayage du joueur, s'ajoute a la part du Fauchage (SWEEPING_DAMAGE_RATIO).
pub(crate) fn swept(ench: shared::ench::Ench, dmg: f64, ratio: f64) -> f64 {
    let l = ench.level(shared::ench::SWEEPING) as f64;
    1.0 + dmg * (l / (l + 1.0) + ratio)
}

/// Ce qu'il advient d'un coup porte a un joueur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Struck {
    /// Rien : la cible etait hors d'atteinte du coup (morte, en creatif, encore invulnerable).
    Missed,
    /// Pare au bouclier.
    Blocked,
    Hurt,
}

/// Par ou les connexions des joueurs entrent dans le serveur : celles qu'il recoit lui-meme, et
/// celles qu'il va chercher au relais quand la partie est hebergee derriere une box.
#[derive(Clone)]
pub struct Door {
    tx: Sender<Event>,
    next_id: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

impl Door {
    /// Confie au serveur la connexion d'un joueur. Faux si le serveur est arrete.
    pub fn admit(&self, stream: TcpStream) -> bool {
        let _ = stream.set_nodelay(true);
        let id = self.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Ok(writer) = stream.try_clone() else { return true };
        if self.tx.send(Event::Join(id, writer)).is_err() {
            return false;
        }
        let tx = self.tx.clone();
        // n° 131 : la reserve de fils reseau lit pour tous les joueurs ; sinon (web), un fil a lui.
        let to = tx.clone();
        let stream = match reseau::lire(id, stream, move |id, msg| to.send(msg.map_or(Event::Leave(id), |m| Event::Msg(id, m))).is_ok()) {
            Ok(()) => return true,
            Err(s) => s,
        };
        thread::spawn(move || {
            let mut reader = BufReader::new(stream);
            loop {
                match read_msg::<_, ClientMsg>(&mut reader) {
                    Ok(msg) => {
                        if tx.send(Event::Msg(id, msg)).is_err() {
                            return;
                        }
                    }
                    Err(_) => {
                        let _ = tx.send(Event::Leave(id));
                        return;
                    }
                }
            }
        });
        true
    }
}

fn accept_loop(listener: TcpListener, door: Door) {
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        if !door.admit(stream) {
            return;
        }
    }
}

/// Clic sur une case avec la pile tenue par le curseur. `take_only` : case de sortie.
fn slot_click(t: &mut Slot, cur: &mut Slot, right: bool, take_only: bool) {
    match (*cur, *t) {
        (None, None) => {}
        (None, Some(s)) => {
            if right && s.n > 1 && !take_only {
                let half = s.n.div_ceil(2);
                *cur = Some(Stack { n: half, ..s });
                *t = Some(Stack { n: s.n - half, ..s });
            } else {
                *cur = Some(s);
                *t = None;
            }
        }
        (Some(c), None) => {
            if take_only {
                return;
            }
            if right && c.n > 1 {
                *t = Some(Stack { n: 1, ..c });
                *cur = Some(Stack { n: c.n - 1, ..c });
            } else {
                *t = Some(c);
                *cur = None;
            }
        }
        (Some(c), Some(s)) => {
            let max = items::max_stack(s.id);
            if items::same(&c, &s) && max > 1 {
                if take_only {
                    if c.n + s.n <= max {
                        *cur = Some(Stack { n: c.n + s.n, ..c });
                        *t = None;
                    }
                } else {
                    let mv = if right { 1 } else { c.n }.min(max - s.n);
                    *t = Some(Stack { n: s.n + mv, ..s });
                    *cur = if c.n > mv { Some(Stack { n: c.n - mv, ..c }) } else { None };
                }
            } else if !take_only {
                std::mem::swap(t, cur);
            }
        }
    }
}

/// Case designee par `slot` pour ce joueur, si elle est accessible dans sa fenetre.
fn slot_mut<'a>(c: &'a mut Client, world: &'a mut World, malles: &'a mut std::collections::BTreeMap<u64, Vec<Slot>>, slot: SlotRef) -> Option<&'a mut Slot> {
    let win = c.window;
    match slot {
        SlotRef::Inv(i) => c.inv.get_mut(i as usize),
        SlotRef::Armor(i) => c.armor.get_mut(i as usize),
        SlotRef::Craft(i) => {
            let ok = win == Win::Table || (win == Win::Inventory && [0, 1, 3, 4].contains(&i)) || (matches!(win, Win::Enchant(_) | Win::Anvil(_) | Win::Grindstone(_)) && i < 2) || (matches!(win, Win::Loom(_)) && i < 3) || (matches!(win, Win::Ishikiri(_) | Win::Toro(_)) && i == 0) || (matches!(win, Win::Kajiba(_)) && i < 3) || (matches!(win, Win::Ezudai(_)) && i < 2);
            if ok {
                c.craft.get_mut(i as usize)
            } else {
                None
            }
        }
        SlotRef::Cont(i) => match win {
            Win::Furnace(p) => world.furnaces.get_mut(&p).and_then(|f| match i {
                0 => Some(&mut f.input),
                1 => Some(&mut f.fuel),
                2 => Some(&mut f.output),
                _ => None,
            }),
            Win::Chest(p) => rangement::part_slot(world, p, i as usize),
            Win::Brewing(p) => world.chests.get_mut(&p).and_then(|v| v.get_mut(i as usize)).filter(|_| i < 5),
            Win::Cart(v) | Win::Mount(v) => world.cargo.get_mut(&v).and_then(|s| s.get_mut(i as usize)),
            Win::Shinbitsu(_) => c.ender.get_mut(i as usize),
            Win::Jumelle(_, k) => malles.get_mut(&k).and_then(|v| v.get_mut(i as usize)),
            _ => None,
        },
        SlotRef::CraftOut => None,
        SlotRef::Offhand => Some(&mut c.offhand),
    }
}

impl Server {
    fn run(&mut self, ev_rx: Receiver<Event>) {
        let mut tick_len = Duration::from_secs_f64(1.0 / TPS as f64);
        let mut next = Instant::now() + tick_len;
        let mut last_tick = Instant::now() - tick_len;
        loop {
            // G12 : `/arreter`.
            if self.ordres.stop {
                self.stop_now();
                return;
            }
            // G12 : `/rythme` : le rythme voulu ; une course ne dort pas.
            tick_len = Duration::from_secs_f64(1.0 / self.ordres.pace.tps());
            if self.ordres.pace.sprint > 0 {
                next = Instant::now();
            }
            loop {
                let now = Instant::now();
                if now >= next {
                    break;
                }
                match ev_rx.recv_timeout(next - now) {
                    Ok(Event::Shutdown) | Err(RecvTimeoutError::Disconnected) => {
                        self.close_all_windows();
                        self.save_all();
                        // Tout ce qui attend le fil d'ecriture est sur le disque avant que la partie se ferme.
                        disque::attendre();
                        return;
                    }
                    Ok(ev) => {
                        self.handle(ev);
                        self.flush();
                    }
                    Err(RecvTimeoutError::Timeout) => break,
                }
            }
            let began = Instant::now();
            self.tick();
            self.flush();
            // n° 119 : plus personne : la memoire libre est rendue au systeme 5 s, puis 30 s apres le depart du dernier
            // joueur (les chunks sont partis entre-temps).
            if self.clients.is_empty() {
                let (since, done) = self.empty_since.get_or_insert((began, 0));
                if [5, 30].get(*done).is_some_and(|&s| began.duration_since(*since).as_secs() >= s) {
                    *done += 1;
                    shared::memoire::rendre();
                }
            } else {
                self.empty_since = None;
            }
            if self.ordres.pace.sprint > 0 {
                self.ordres.pace.sprint -= 1;
                if self.ordres.pace.sprint == 0 {
                    let text = self.sprint_report();
                    self.broadcast_all(ServerMsg::Chat { text, kind: shared::proto::chat::INFO }, None);
                }
            }
            // Moyennes glissantes : le temps de calcul d'un tick, et le rythme reellement tenu.
            self.mspt += (began.elapsed().as_secs_f64() * 1000.0 - self.mspt) * 0.1;
            let gap = began.duration_since(last_tick).as_secs_f64();
            last_tick = began;
            if gap > 0.0 {
                self.tps += ((1.0 / gap).min(self.ordres.pace.tps() * 2.0) - self.tps) * 0.05;
            }
            next += tick_len;
            let now = Instant::now();
            if next < now {
                next = now + tick_len;
            }
        }
    }

    fn handle(&mut self, ev: Event) {
        match ev {
            Event::Join(id, stream) => {
                // G12 : son adresse, pour `/bannir_ip`.
                if let Ok(a) = stream.peer_addr() {
                    self.ordres.ips.insert(id, a.ip().to_string());
                }
                // Trop de connexions qui ne se presentent pas, depuis la meme adresse : refusee tout de suite.
                let ip = self.ordres.ips.get(&id).cloned();
                let unready = self.clients.iter().filter(|(i, c)| !c.ready && self.ordres.ips.get(i) == ip.as_ref()).count();
                if unready >= UNREADY_PER_IP {
                    self.ordres.ips.remove(&id);
                    let _ = stream.shutdown(std::net::Shutdown::Both);
                    return;
                }
                let (tx, rx) = mpsc::channel::<ServerMsg>();
                let queued = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
                let (count, cut) = (queued.clone(), stream.try_clone().ok());
                // n° 131 : la reserve de fils reseau ecrit pour tous les joueurs ; sinon (web), un fil a lui.
                let (sortie, stream, rx, count) = match reseau::ecrire(id, stream, rx, count) {
                    Ok(s) => (Some(s), None, None, None),
                    Err((s, rx, count)) => (None, Some(s), Some(rx), Some(count)),
                };
                if let (Some(stream), Some(rx), Some(count)) = (stream, rx, count) {
                thread::spawn(move || {
                    // Les messages en attente partent ensemble : un seul envoi pour tout ce qui est deja la.
                    let mut w = BufWriter::with_capacity(64 << 10, stream);
                    while let Ok(first) = rx.recv() {
                        let mut next = Some(first);
                        let mut ok = true;
                        while let Some(msg) = next {
                            // Jamais sous zero : la file passerait pour immense et le joueur serait deconnecte.
                            let size = weight(&msg);
                            let _ = count.fetch_update(std::sync::atomic::Ordering::Relaxed, std::sync::atomic::Ordering::Relaxed, |q| Some(q.saturating_sub(size)));
                            // Les chunks se compressent ici, dans le fil de ce joueur, pas dans celui du jeu.
                            let msg = match msg {
                                ServerMsg::Chunk { cx, cz, data } => ServerMsg::Chunk { cx, cz, data: wire_shared(&data) },
                                other => other,
                            };
                            let sent = match &msg {
                                ServerMsg::Encoded(f) => w.write_all(f),
                                _ => queue_msg(&mut w, &msg),
                            };
                            if let Err(e) = &sent {
                                eprintln!("Envoi au joueur {id} arrete : {e}");
                            }
                            ok = sent.is_ok();
                            next = if ok { rx.try_recv().ok() } else { None };
                        }
                        if !ok {
                            break;
                        }
                        if let Err(e) = w.flush() {
                            eprintln!("Envoi au joueur {id} arrete : {e}");
                            break;
                        }
                    }
                });
                }
                let mut c = Client::new(tx, self.spawn);
                (c.queued, c.stream, c.sortie) = (queued, cut, sortie);
                self.clients.insert(id, c);
            }
            Event::Msg(id, msg) => self.on_msg(id, msg),
            Event::Leave(id) => self.leave(id),
            Event::Shutdown => {}
        }
    }

    /// Un joueur s'en va : on range ses affaires et on previent les autres.
    fn leave(&mut self, id: u32) {
        // Son adresse ne sert plus (elle restait sinon a jamais, une par connexion, pings compris).
        self.ordres.ips.remove(&id);
        if let Some(dim) = self.clients.get(&id).map(|c| c.dim) {
            self.enter(dim);
        }
        if self.clients.get(&id).is_some_and(|c| c.ready) {
            self.mod_event("leave", Some(id), &[]);
        }
        // Qui part en dormant se releve d'abord : le futon redevient libre, la natte goza se defait.
        self.wake(id);
        if self.clients.get(&id).is_some_and(|c| c.ready) {
            self.stat(id, shared::kiroku::LEAVE_GAME, 1);
        }
        self.close_window(id);
        self.save_player(id);
        if let Some(c) = self.clients.remove(&id) {
            if c.ready {
                println!("{} a quitte la partie", c.name);
                self.broadcast_all(ServerMsg::PlayerLeave { id }, None);
                self.broadcast_all(ServerMsg::Roster { name: c.name.clone(), here: false }, None);
                self.announce(&format!("{} a quitté la partie", c.name), shared::proto::chat::INFO);
            }
        }
        self.count_players();
    }

    /// Un joueur en frappe un autre, selon les regles du combat (voir `combat`).
    fn hit_player(&mut self, id: u32, target: u32, sprint: bool) {
        use shared::proto::blow;
        let now = Instant::now();
        let Some(victim) = self.clients.get(&target).filter(|v| v.ready && !v.dead).map(|v| (Vec3::from(v.pos), v.dim, v.mode, v.on_ground)) else { return };
        let Some(c) = self.clients.get_mut(&id) else { return };
        let elapsed = now.duration_since(c.last_hit).as_secs_f64();
        if !self.pvp || !self.game.on(shared::gamerules::PVP) || id == target || c.dead || c.blocking || elapsed < 0.1 || c.dim != victim.1 || shared::rules::invulnerable(victim.2) {
            return;
        }
        // Deux coequipiers sans tir ami ne se blessent pas (G12, /equipe).
        if self.friendly_spared(id, target) {
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        let held = c.held();
        let w = c.weapon();
        if c.eye().distance(c.chez_lui(victim.0) + Vec3::Y * 0.9) > 5.5 + w.reach {
            return;
        }
        // Un mod peut retenir le coup : pas de coup entre coequipiers, pas de combat en zone sure.
        let victim_name = self.clients.get(&target).map(|v| v.name.clone()).unwrap_or_default();
        if !self.mod_event("hit", Some(id), &[mods::Arg::S(victim_name)]) {
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        let power = items::charge(elapsed, c.effects.attack_speed(w.speed + c.attrs.delta(shared::zokusei::ATTACK_SPEED, 4.0)));
        let ready = power > 0.85;
        // En courant, l'arme en garde : le coup repousse loin, mais n'est ni critique ni fauchant.
        let sprint = sprint && ready;
        let drop = c.fall_peak - c.pos[1];
        let falling = !c.on_ground && !c.fly && drop > 0.05;
        let crit = falling && ready && !sprint;
        let ench = c.inv[c.sel].map_or(shared::ench::Ench::NONE, |st| st.ench);
        // Comme Minecraft : l'arme (plus la force, moins la faiblesse) suit la charge au carre et le critique ;
        // l'enchantement suit la charge tout court.
        let t = ((power - 0.2) / 0.8).max(0.0).sqrt();
        let base = (w.dmg + c.effects.melee_bonus() + c.attrs.delta(shared::zokusei::ATTACK_DAMAGE, 1.0)).max(0.0);
        // La massue en tombant : le coup plongeant s'ajoute a l'arme avant le critique (et amortit la chute).
        let smash = if held == Some(items::TETSUBO) && falling { crate::smash(drop, ench) } else { 0.0 };
        if smash > 0.0 {
            c.fall_peak = c.pos[1];
        }
        let dmg = (base * power + smash) * if crit { 1.5 } else { 1.0 } + sharp(ench) * t;
        // Breche : l'armure de la cible retient moins (voir `blessure`).
        self.breach = ench.level(shared::ench::BREACH);
        let sweeping = ready && !crit && !sprint && c.on_ground && (matches!(held.and_then(items::tool), Some((items::SWORD, _))) || held == Some(items::NAGINATA));
        let axe = matches!(held.and_then(items::tool), Some((items::AXE, _)));
        c.last_hit = now;
        c.exhaustion += 0.1;
        let roll = self.rng.d();
        c.wear(w.wear, roll);
        let from = Vec3::from(c.pos);
        let away = Vec3::new(victim.0.x - from.x, 0.0, victim.0.z - from.z).normalize_or_zero();
        // Le recul souleve qui a les pieds au sol ; en l'air, il ne fait que pousser : c'est ce qui permet d'enchainer.
        let lift = if victim.3 { 4.5 } else { 1.2 };
        // G22 : le recul des coups de l'attribut (ATTACK_KNOCKBACK) compte comme des niveaux de Recul.
        let kb = ench.level(shared::ench::KNOCKBACK) as f64 + self.clients.get(&id).map_or(0.0, |c| c.attrs.value(shared::zokusei::ATTACK_KNOCKBACK, 0.0));
        let knock = (away * (if sprint { 12.5 } else { 7.0 } + 6.0 * kb) + Vec3::Y * lift) * w.knock;
        let kind = if crit { blow::CRIT } else if sprint { blow::SPRINT } else { blow::PLAIN };
        self.blame = self.clients.get(&id).map(|c| sommeil::Auteur::joueur(&c.name));
        self.blame_with = self.clients.get(&id).and_then(|c| c.inv[c.sel]).and_then(|st| self.names.get(&st.name).cloned());
        // G24 : le coup ecrasant du tetsubo a son message (mace_smash).
        self.blame_msg = (smash > 0.0).then_some("mace_smash");
        let struck = self.strike(target, dmg, knock, axe, kind);
        self.breach = 0;
        // Comme Minecraft : un coup critique fait jaillir ses etincelles autour de la cible, un coup enchante les
        // siennes, bleues (Player.crit, Player.magicCrit).
        if struck == Struck::Hurt {
            let mid = [victim.0.x, victim.0.y + 0.9, victim.0.z];
            if crit {
                self.puffs("critique", mid, [0.3, 0.45, 0.3], 0.2, 48);
            }
            if sharp(ench) * t > 0.0 {
                self.puffs("coup_enchante", mid, [0.3, 0.45, 0.3], 0.2, 48);
            }
        }
        self.after_blow(id, held, ench, smash > 0.0, ready);
        if struck == Struck::Hurt {
            // Aura de feu : 4 secondes de feu par niveau.
            let fire = ench.level(shared::ench::FIRE_ASPECT) as i32;
            if let Some(v) = self.clients.get_mut(&target).filter(|_| fire > 0) {
                v.set_fire(80 * fire);
            }
        }
        match struck {
            Struck::Missed => return,
            Struck::Blocked => {
                // Un coup pare renvoie un peu celui qui l'a porte.
                if let Some(c) = self.clients.get_mut(&id) {
                    let vel = -away * 3.5 + Vec3::Y * 2.0;
                    c.garde.elan(vel.length());
                    c.send(ServerMsg::Knock { vel: vel.to_array() });
                }
                return;
            }
            Struck::Hurt => {}
        }
        if let Some(v) = self.clients.get_mut(&target) {
            v.hit_by = Some((id, now));
        }
        // Les okami de chacun s'en melent (voir `compagnons`).
        self.pets_rally(target, mobs::compagnons::Foe::Player(id));
        self.pets_rally(id, mobs::compagnons::Foe::Player(target));
        // Epines : l'armure de la cible peut blesser qui la frappe.
        let back = self.thorns_reply(target);
        if back > 0.0 {
            self.hurt(id, back, blessure::Dmg::Thorns, Vec3::ZERO, false, blow::PLAIN);
        }
        if !sweeping {
            return;
        }
        // Fauchage : la lame effleure aussi les voisins de la cible, joueurs et creatures.
        let ratio = self.clients.get(&id).map_or(0.0, |c| c.attrs.value(shared::zokusei::SWEEPING_DAMAGE_RATIO, 0.0));
        let (radius, side) = if held == Some(items::NAGINATA) { (2.6, dmg * 0.5) } else { (1.6, swept(ench, dmg, ratio)) };
        let dim = victim.1;
        let near: Vec<(u32, Vec3)> = self
            .clients
            .iter()
            .filter(|(o, v)| **o != id && **o != target && v.ready && !v.dead && v.dim == dim && !self.friendly_spared(id, **o))
            .map(|(o, v)| (*o, Vec3::from(v.pos)))
            .filter(|(_, p)| p.distance(victim.0) < radius && p.distance(from) < 6.0)
            .collect();
        for (o, p) in near {
            let push = Vec3::new(p.x - from.x, 0.0, p.z - from.z).normalize_or_zero() * 4.0 + Vec3::Y * 3.0;
            if self.strike(o, side, push, false, blow::SWEEP) == Struck::Hurt {
                if let Some(v) = self.clients.get_mut(&o) {
                    v.hit_by = Some((id, now));
                }
            }
        }
        let mut swept = Vec::new();
        for o in self.mobs.iter_mut() {
            if !shared::mobs::vehicle(o.kind) && o.hurt_cd <= 0.0 && o.pos.distance(victim.0) < radius && o.pos.distance(from) < 6.0 {
                o.hp -= side;
                o.hurt_cd = 0.35;
                o.vel += Vec3::new(o.pos.x - from.x, 0.0, o.pos.z - from.z).normalize_or_zero() * 4.0 + Vec3::Y * 3.0;
                swept.push(o.id);
            }
        }
        for m in swept {
            self.broadcast(ServerMsg::MobHurt { id: m }, None);
        }
    }

    /// Tient a jour le nombre de joueurs que la partie annonce.
    fn count_players(&self) {
        let n = self.clients.values().filter(|c| c.ready).count() as u32;
        self.status.players.store(n, std::sync::atomic::Ordering::Relaxed);
    }

    /// Met un joueur dehors en lui disant pourquoi.
    /// Chaque seconde : un joueur qui ne lit plus (sa file depasse `MAX_QUEUE`) est deconnecte, et une connexion
    /// qui ne s'est pas presentee a temps est fermee. La connexion est coupee : son fil d'ecriture s'arrete et sa
    /// file est rendue a la memoire.
    fn check_connections(&mut self) {
        let late: Vec<(u32, bool)> = self
            .clients
            .iter()
            .filter_map(|(id, c)| {
                let stuck = c.queued.load(std::sync::atomic::Ordering::Relaxed) > MAX_QUEUE;
                let silent = !c.ready && c.born.elapsed() > GREETING;
                (stuck || silent).then_some((*id, c.ready))
            })
            .collect();
        for (id, ready) in late {
            if let Some(s) = self.clients.get(&id).and_then(|c| c.stream.as_ref()) {
                let _ = s.shutdown(std::net::Shutdown::Both);
            }
            if ready {
                let (name, queued) = self.clients.get(&id).map_or((String::new(), 0), |c| (c.name.clone(), c.queued.load(std::sync::atomic::Ordering::Relaxed)));
                println!("{name} ne recevait plus rien ({} Mo en attente) : déconnecté", queued >> 20);
                self.leave(id);
            } else {
                self.clients.remove(&id);
                self.ordres.ips.remove(&id);
            }
        }
    }

    fn kick(&mut self, id: u32, reason: &str) {
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Refused { reason: reason.to_string() });
        }
        self.leave(id);
    }

    fn on_msg(&mut self, id: u32, mut msg: ClientMsg) {
        // n° 93 de l'audit Horizon : le client efface le bloc qu'il casse, et pose un cube simple, sans attendre ; il
        // recoit toujours l'etat de la case, qu'on l'ait changee ou non (un refus, un mode, une protection la lui
        // rendent).
        let dug = match msg {
            ClientMsg::Dig { pos } => Some(pos),
            ClientMsg::Use { target: Some((_, place)), .. } => Some(place),
            _ => None,
        };
        match &msg {
            ClientMsg::Attack { id: m, .. } | ClientMsg::Interact { id: m } => self.amener(id, *m),
            _ => {}
        }
        match self.geste_vrai(id, &mut msg) {
            Some(la) => self.depuis(id, la, |s| s.on_msg_inner(id, msg)),
            None => self.on_msg_inner(id, msg),
        }
        if let Some(pos) = dug {
            if let (Some(c), Some((b, m))) = (self.clients.get(&id), self.world.get(pos)) {
                c.send(ServerMsg::BlockChange { pos, b, m });
            }
        }
    }

    fn on_msg_inner(&mut self, id: u32, mut msg: ClientMsg) {
        // Le ping se mesure aussi depuis la liste des parties, sans etre entre.
        if let ClientMsg::Ping { t } = msg {
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Pong { t, tps: self.tps, mspt: self.mspt });
            }
            return;
        }
        // n° 84 : la fenetre du meme programme se fait connaitre (avant ou apres s'etre presentee).
        // n° 135 : un lot de chunks est range ; le client dit ce qu'il peut prendre.
        if let ClientMsg::ChunkAck { per_tick } = msg {
            if let Some(c) = self.clients.get_mut(&id) {
                c.batches_out = c.batches_out.saturating_sub(1);
                c.chunk_rate = Some(per_tick.clamp(1, 3 * CHUNKS_PER_TICK as u16));
            }
            return;
        }
        if let ClientMsg::SameProcess { token } = msg {
            if let Some(c) = self.clients.get_mut(&id) {
                c.same_process = token == shared::solo::jeton();
            }
            return;
        }
        // Avant d'etre admis, un joueur ne peut que se presenter ; apres, il ne se presente plus.
        let greeting = matches!(msg, ClientMsg::Hello { .. } | ClientMsg::Proof { .. } | ClientMsg::ModWant { .. } | ClientMsg::ModsReady);
        if greeting == self.clients.get(&id).is_some_and(|c| c.ready) {
            return;
        }
        if self.verrou(id, &mut msg) {
            return;
        }
        // Un spectateur regarde : rien de ce qui touche au monde ne passe. En aventure, on ne creuse pas.
        let mode = self.clients.get(&id).map_or(0, |c| c.mode);
        let acts = matches!(
            msg,
            ClientMsg::Dig { .. }
                | ClientMsg::Use { .. }
                | ClientMsg::Attack { .. }
                | ClientMsg::Hit { .. }
                | ClientMsg::Swing { .. }
                | ClientMsg::Interact { .. }
                | ClientMsg::Click { .. }
                | ClientMsg::Craft { .. }
                | ClientMsg::FillGrid { .. }
                | ClientMsg::FillFurnace { .. }
                | ClientMsg::DropItem { .. }
                | ClientMsg::Shoot { .. }
                | ClientMsg::Block(_)
                | ClientMsg::Stab
                | ClientMsg::Charge(_)
                | ClientMsg::Trade { .. }
                | ClientMsg::OpenInventory
                | ClientMsg::Pick { .. }
                | ClientMsg::PickItem { .. }
                | ClientMsg::Loom { .. }
                | ClientMsg::Cut { .. }
                | ClientMsg::Toro { .. }
                | ClientMsg::SignText { .. }
                | ClientMsg::Hinagata { .. }
                | ClientMsg::Ouvrage { .. }
                | ClientMsg::Schema(_)
                | ClientMsg::Touches { .. }
                | ClientMsg::Engin { .. }
                | ClientMsg::Kumiki { .. }
                | ClientMsg::Kensa { .. }
                | ClientMsg::Shiken { .. }
                | ClientMsg::BookEdit { .. }
                | ClientMsg::LecternPage { .. }
                | ClientMsg::LecternTake
                // Le spectateur regarde dans les rangements sans rien deplacer (G11).
                | ClientMsg::SlotKey { .. }
                | ClientMsg::Collect { .. }
                | ClientMsg::ThrowSlot { .. }
                | ClientMsg::ThrowCursor { .. }
                | ClientMsg::Spread { .. }
                | ClientMsg::CloneSlot { .. }
                | ClientMsg::BagPick { .. }
        );
        // En aventure, on ne creuse que ce que l'objet tenu permet de casser (can_break, G11).
        let may_dig = |srv: &Server, pos: [i32; 3]| {
            if !srv.may_build(id, pos) {
                return false;
            }
            shared::rules::builds(mode) || (mode == shared::rules::ADVENTURE && srv.clients.get(&id).and_then(|c| c.inv[c.sel]).and_then(|st| srv.rights_of(&st)).is_some_and(|r| srv.world.get(pos).is_some_and(|(b, _)| r.breaks(b))))
        };
        // Le spectateur regarde dans les coffres, fours et alambics sans rien y toucher (ServerPlayerGameMode.useItemOn :
        // getMenuProvider) ; ses clics dans la fenetre s'arretent ici avec le reste (G11).
        if mode == shared::rules::SPECTATOR {
            if let ClientMsg::Use { target: Some((pos, _)), .. } = &msg {
                self.spectator_peek(id, *pos);
            }
        }
        if (acts && !shared::rules::touches(mode)) || matches!(msg, ClientMsg::Dig { pos } if !may_dig(self, pos)) {
            return;
        }
        if let Some(dim) = self.clients.get(&id).map(|c| c.dim) {
            // Au-dela de la bordure, on ne creuse ni ne touche aucun bloc (Level.mayInteract).
            let border = self.border_in(dim);
            let outside = |p: [i32; 3]| !border.untouched() && !border.holds(p);
            match &msg {
                ClientMsg::Dig { pos } if outside(*pos) => return,
                ClientMsg::Use { target: Some((a, b)), .. } if outside(*a) || outside(*b) => return,
                _ => {}
            }
            self.enter(dim);
            if let Some(p) = self.clients.get(&id).map(|c| Vec3::from(c.pos)) {
                self.aller_a(p);
            }
            // Dans le parc d'un pays, les arbres ne se coupent pas (voir `pays::Vivant::parc`).
            if let ClientMsg::Dig { pos } = &msg {
                if self.coupe_interdite(*pos) {
                    self.info(id, crate::pays::PARC);
                    return;
                }
            }
        }
        match msg {
            ClientMsg::Hello { version, name, view, account, platform } => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.platform = platform.min(shared::proto::platform::ROBLOX);
                }
                self.hello(id, version, name, view, account)
            }
            ClientMsg::Proof { address, sig } => self.proof(id, address, sig),
            // Les morceaux des mods ne s'envoient qu'a qui s'est presente et attend d'entrer (`offer_mods`).
            ClientMsg::ModWant { hash, offset } if self.clients.get(&id).is_some_and(|c| c.waiting.is_some()) => self.mod_part(id, hash, offset),
            ClientMsg::ModWant { .. } => {}
            ClientMsg::ModsReady => {
                // Le joueur a les mods : il entre, si personne n'a pris sa place entre-temps.
                let Some((account, verified, name, view)) = self.clients.get_mut(&id).and_then(|c| c.waiting.take()) else { return };
                if self.clients.values().any(|c| c.ready && (c.account == account || c.name == name)) {
                    return self.refuse(id, "ce joueur est déjà connecté à ce serveur".into());
                }
                self.admit(id, account, verified, name, view);
            }
            ClientMsg::ModMsg { mod_id, name, data } => {
                let Some(c) = self.clients.get_mut(&id) else { return };
                // Debit borne, comme pour la voix.
                let now = Instant::now();
                if now.duration_since(c.mod_t).as_secs_f64() >= 1.0 {
                    (c.mod_t, c.mod_n) = (now, 0);
                }
                c.mod_n += 1;
                if c.mod_n <= 40 && name.len() <= shared::mods::MSG_NAME && data.len() <= shared::mods::MSG_DATA {
                    self.mod_event_to(Some(&mod_id), "message", Some(id), &[mods::Arg::S(name), mods::Arg::S(data)]);
                }
            }
            ClientMsg::Pos { pos, yaw, pitch, on_ground } => self.on_pos(id, pos, yaw, pitch, on_ground),
            ClientMsg::Chat { text } => self.chat(id, text),
            ClientMsg::SignedChat { text, time, salt, index, sig } => self.signed_chat(id, text, time, salt, index, sig),
            ClientMsg::Report { name, reason } => self.report(id, &name, reason),
            ClientMsg::Voice { data } => self.voice(id, data),
            ClientMsg::SetMode(m) => {
                // Changer de mode en cours de partie est une triche : le monde doit l'autoriser.
                if self.rules.cheats && !self.rules.hardcore && m <= shared::rules::SPECTATOR {
                    self.set_mode(id, m);
                }
            }
            ClientMsg::SetDifficulty(d) => {
                let allowed = self.perms.difficulty_all || self.is_host(id) || self.is_op(id);
                if allowed && self.rules.difficulty_free() && d <= shared::rules::HARD {
                    self.rules.difficulty = d;
                    self.rules_changed();
                }
            }
            ClientMsg::Pick { id: item } => {
                // Inventaire creatif : tout objet, a volonte.
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode == shared::rules::CREATIVE && c.window == Win::Inventory) {
                    c.cursor = (item != 0 && c.cursor.is_none() && (items::place_block(item).is_some() || !blocks::is_block_item(item))).then(|| Stack::new(item, items::max_stack(item)));
                    c.inv_dirty = true;
                }
            }
            ClientMsg::SetFly(f) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.fly = f && self.rules.may_fly(c.mode);
                    c.fall_peak = c.pos[1];
                }
            }
            ClientMsg::SetView(v) => {
                let (most, _) = self.distance_caps(id);
                if let Some(c) = self.clients.get_mut(&id) {
                    c.view = (v as i32).clamp(2, most);
                }
            }
            ClientMsg::SimDistance(v) => {
                let (_, most) = self.distance_caps(id);
                if let Some(c) = self.clients.get_mut(&id) {
                    c.sim = (v as i32).clamp(5, most);
                }
            }
            ClientMsg::SpectatorTp(target) => {
                // G21 : la barre du spectateur : il rejoint le joueur choisi, son lieu et son regard (TeleportToPlayer).
                if target != id && self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::SPECTATOR) {
                    let dest = ordres::Ent::Player(target);
                    if let Some(to) = self.ent_pos(dest) {
                        let (dim, rot) = (self.ent_dim(dest), self.ent_rot(dest));
                        self.move_ent(ordres::Ent::Player(id), to, dim, Some(rot));
                    }
                }
            }
            ClientMsg::QuickActions => self.quick_actions(id),
            ClientMsg::Dig { pos } => self.dig(id, pos),
            ClientMsg::Use { target, hit } => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.hit = hit.map(|v| v as f64 / 255.0);
                }
                self.use_item(id, target)
            }
            ClientMsg::Select(s) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    let sel = (s as usize).min(8);
                    if sel != c.sel {
                        // Changer d'arme la remet en garde : pas de coup a pleine force en passant de l'une a l'autre.
                        c.sel = sel;
                        c.last_hit = Instant::now();
                        let lowered = std::mem::take(&mut c.blocking);
                        let eased = std::mem::take(&mut c.aiming);
                        if lowered {
                            self.act(id, act::GUARD_DOWN);
                        }
                        if eased {
                            self.act(id, act::RELEASE);
                        }
                    }
                }
            }
            // En selle sur sa monture apprivoisee, la touche d'inventaire ouvre son harnachement.
            ClientMsg::OpenInventory => match self.ridden_steed(id) {
                Some(v) => self.open_steed(id, v),
                None => self.open_window(id, Win::Inventory),
            },
            ClientMsg::CloseWindow => self.close_window(id),
            ClientMsg::Click { .. } | ClientMsg::SlotKey { .. } | ClientMsg::Collect { .. } | ClientMsg::ThrowSlot { .. } | ClientMsg::Spread { .. } => {
                // Prendre ce qui sort d'un four rend l'experience des cuissons.
                let watch = self.furnace_out(id);
                match msg {
                    ClientMsg::Click { slot, right, shift } => self.click(id, slot, right, shift),
                    ClientMsg::SlotKey { slot, key } => self.slot_key(id, slot, key),
                    ClientMsg::Collect { .. } => self.collect(id),
                    ClientMsg::ThrowSlot { slot, all } => self.throw_slot(id, slot, all),
                    ClientMsg::Spread { slots, mode } => self.spread(id, slots, mode),
                    _ => {}
                }
                if let Some((p, n)) = watch {
                    if self.world.furnaces.get(&p).map_or(0, |f| f.output.map_or(0, |s| s.n)) < n {
                        self.pop_furnace_xp(id, p);
                    }
                }
                self.loom_settle(id, None);
                self.cut_settle(id, None);
            }
            ClientMsg::Loom { pattern } => self.loom_settle(id, Some(pattern)),
            ClientMsg::Cut { recipe } => self.cut_settle(id, Some(recipe)),
            ClientMsg::Toro { primary, secondary } => self.toro_choose(id, primary, secondary),
            ClientMsg::Ouvrage { pos, ordre } => self.ouvrage_msg(id, pos, ordre),
            ClientMsg::Schema(d) => self.schema_msg(id, d),
            ClientMsg::Mesure { pos } => self.mesurer(id, pos),
            ClientMsg::Touches { pos, bits, fini } => self.toucher_clavier(id, pos, bits, fini),
            ClientMsg::Hinagata { pos, mode, data, action } => self.hinagata_msg(id, pos, mode, &data, action),
            ClientMsg::Kumiki { pos, data, generate } => self.kumiki_msg(id, pos, &data, generate),
            ClientMsg::Kensa { pos, mode, message } => self.kensa_msg(id, pos, mode, &message),
            ClientMsg::Shiken { pos, data, action } => self.shiken_msg(id, pos, &data, action),
            ClientMsg::SignText { pos, back, lines } => self.sign_write(id, pos, back, lines),
            ClientMsg::BookEdit { pages, title } => self.book_edit(id, pages, title),
            ClientMsg::LecternPage { page } => self.kendai_page(id, page),
            ClientMsg::LecternTake => self.kendai_take(id),
            ClientMsg::SwapHands => self.swap_hands(id),
            ClientMsg::LeaveBed => self.wake(id),
            ClientMsg::CloneSlot { slot } => self.clone_slot(id, slot),
            ClientMsg::Craft { recipe } => self.craft_recipe(id, recipe as usize),
            ClientMsg::FillGrid { recipe, all } => self.fill_grid(id, recipe as usize, all),
            ClientMsg::FillFurnace { input, all } => self.fill_furnace(id, input, all),
            ClientMsg::DropItem { all } => self.drop_selected(id, all),
            ClientMsg::Attack { id: mob, sprint } => {
                self.act(id, act::SWING);
                self.attack_with(id, mob, sprint)
            }
            ClientMsg::Hit { id: target, sprint } => {
                self.act(id, act::SWING);
                self.hit_player(id, target, sprint)
            }
            ClientMsg::Swing { miss } => {
                if let Some(c) = self.clients.get_mut(&id).filter(|_| miss) {
                    c.last_hit = Instant::now();
                }
                self.act(id, act::SWING);
                // Un coup dans le vide renvoie la boule de feu d'un okubi (voir `mobs::okubi`).
                if miss {
                    self.deflect_fireball(id);
                    self.batte(id);
                    self.lever_la_main(id);
                    // Et detruit la balle d'une sazae-oni (voir `mobs::sazae`).
                    self.strike_bullet(id);
                }
            }
            ClientMsg::Eating(on) => self.act(id, if on { act::EAT } else { act::UNEAT }),
            ClientMsg::Aim(on) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    // L'arc se tend dans la main droite, ou dans la gauche si la droite n'a pas d'arme de jet.
                    let bow = match c.ranged_hand() {
                        Some(false) => c.held(),
                        Some(true) => c.offhand.map(|s| s.id),
                        None => None,
                    };
                    let on = on && bow == Some(items::YUMI);
                    if on != c.aiming {
                        c.aiming = on;
                        self.act(id, if on { act::AIM } else { act::RELEASE });
                    }
                }
            }
            ClientMsg::Skin { data } => {
                // Une image PNG de taille raisonnable : le serveur la transmet sans la lire.
                if data.len() <= shared::proto::MAX_SKIN && data.starts_with(b"\x89PNG") {
                    if let Some(c) = self.clients.get_mut(&id) {
                        c.skin = Some(data.clone());
                    }
                    self.broadcast_all(ServerMsg::PlayerSkin { id, data }, Some(id));
                }
            }
            ClientMsg::Enchant { index } => self.enchant(id, index as usize),
            ClientMsg::Forge => self.forge(id),
            // Les touches d'un passager : elles conduisent son vehicule (voir `bateau`).
            ClientMsg::Steer { keys } => {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.riding.is_some()) {
                    c.steer = keys & 63;
                }
            }
            ClientMsg::Sneak(on) => {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.sneaking != on) {
                    c.sneaking = on;
                    self.act(id, if on { act::SNEAK } else { act::STAND });
                }
            }
            // Comme dans Minecraft, on ne court pas le ventre presque vide (6 points de faim ou moins).
            ClientMsg::Sprint(on) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.sprinting = on && c.hunger > 6.0;
                }
            }
            // Un saut coute 0,05 de fatigue, 0,2 en courant.
            ClientMsg::Jump => {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::SPECTATOR) {
                    c.kiroku.add(shared::kiroku::JUMP, 1);
                }
                if let Some(c) = self.clients.get_mut(&id).filter(|c| !shared::rules::invulnerable(c.mode)) {
                    c.exhaustion += if c.sprinting { 0.2 } else { 0.05 };
                }
            }
            ClientMsg::Interact { id: mob } if mob >= shared::science::ENGIN => {
                self.quitter_engin(id, mob);
            }
            ClientMsg::Interact { id: mob } => self.interact(id, mob),
            ClientMsg::Engin { id: engin, piece, face, ou, coup } => self.engin_use(id, engin, piece, face, ou, coup),
            ClientMsg::AnvilName { name } => {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| matches!(c.window, Win::Anvil(_))) {
                    c.anvil_name = Some(shared::nafuda::clean(&name));
                }
            }
            ClientMsg::Unbag => self.unbag(id),
            ClientMsg::BagPick { slot, index } => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.bag_pick = (index >= 0).then_some((slot, index as usize));
                }
            }
            ClientMsg::DialogChoice { button } => self.dialog_choice(id, button),
            ClientMsg::RideJump { power } => self.ride_jump(id, power),
            ClientMsg::AskStats => self.send_kiroku(id),
            ClientMsg::AskEmaki => self.send_emaki(id),
            ClientMsg::PickItem { id: item } => self.pick_item(id, item),
            ClientMsg::CreativeCursor { stack } => {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode == shared::rules::CREATIVE && c.window == Win::Inventory) {
                    c.cursor = if c.cursor.is_some() { None } else { stack.filter(|s| s.n > 0 && s.id != 0) };
                    c.inv_dirty = true;
                }
            }
            ClientMsg::CreativeSlot { slot, stack } => {
                if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode == shared::rules::CREATIVE && (slot as usize) < 9) {
                    c.inv[slot as usize] = stack.filter(|s| s.n > 0 && s.id != 0);
                    c.inv_dirty = true;
                }
            }
            ClientMsg::ThrowCursor { all } => self.throw_cursor(id, all),
            ClientMsg::Meirei { pos, cart, mode, cond, auto, track, command } => self.meirei_msg(id, pos, cart, mode, cond, auto, track, &command),
            ClientMsg::Scope(on) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    c.scoping = on;
                }
            }
            ClientMsg::Pong { n } => {
                if let Some(c) = self.clients.get_mut(&id) {
                    if let Some((sent, at)) = c.ping_sent.filter(|(k, _)| *k == n) {
                        let _ = sent;
                        let ms = at.elapsed().as_millis().min(60_000) as i32;
                        // Comme Minecraft : trois quarts de l'ancienne, un quart de la nouvelle.
                        c.ping_ms = if c.ping_ms < 0 { ms } else { (c.ping_ms * 3 + ms) / 4 };
                        c.ping_sent = None;
                    }
                }
            }
            ClientMsg::Respawn => {
                let was_dead = self.clients.get(&id).is_some_and(|c| c.dead);
                self.respawn(id);
                if was_dead && self.clients.get(&id).is_some_and(|c| !c.dead) {
                    self.mod_event("respawn", Some(id), &[]);
                }
            }
            ClientMsg::Shoot { charge } => {
                if self.clients.get_mut(&id).is_some_and(|c| std::mem::take(&mut c.aiming)) {
                    self.act(id, act::RELEASE);
                }
                self.act(id, act::SWING);
                match self.clients.get(&id).and_then(|c| c.ranged_hand()) {
                    Some(true) => self.with_offhand(id, |srv| srv.shoot(id, charge)),
                    _ => self.shoot(id, charge),
                }
            }
            ClientMsg::Trade { index } => self.trade(id, index),
            ClientMsg::Rebase => self.resync(id),
            ClientMsg::Horizon { list } => self.demander_horizon(id, list),
            ClientMsg::Naitre { lieu } => self.choisir_le_lieu(id, lieu),
            ClientMsg::Ping { .. } | ClientMsg::SameProcess { .. } | ClientMsg::ChunkAck { .. } => {}
            ClientMsg::Glide(on) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    // La robe se deploie portee sur le torse, encore bonne, hors de l'eau, sans monture ni levitation
                    // (LivingEntity.canGlide, Player.tryToStartFallFlying).
                    c.gliding = on && items::can_glide(c.armor[items::BODY as usize]) && c.riding.is_none() && !c.effects.has(shared::effects::LEVITATION);
                }
            }
            ClientMsg::Stab => {
                self.act(id, act::SWING);
                self.stab(id);
            }
            ClientMsg::Charge(on) => self.hold_charge(id, on),
            ClientMsg::Block(up) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    let up = up && c.has_shield() && c.shield_off <= 0.0;
                    if up && !c.blocking {
                        c.block_since = Instant::now();
                    }
                    let changed = up != c.blocking;
                    c.blocking = up;
                    if changed {
                        self.act(id, if up { act::GUARD_UP } else { act::GUARD_DOWN });
                    }
                }
            }
        }
    }

    /// Refuse l'entree a un joueur qui n'est pas encore admis.
    fn refuse(&mut self, id: u32, reason: String) {
        if let Some(c) = self.clients.remove(&id) {
            c.send(ServerMsg::Refused { reason });
        }
    }

    fn hello(&mut self, id: u32, version: u32, name: String, view: u8, token: Option<String>) {
        if version != PROTOCOL_VERSION {
            return self.refuse(id, format!("version du protocole {version}, attendu {PROTOCOL_VERSION}"));
        }
        // Un compte : on verifie le jeton, puis on lance un defi que seul son detenteur peut relever.
        if let (Some(token), Some(key)) = (token, self.accounts.key) {
            // Un jeton perime n'est accepte (partie solo, sans reseau) que pour celui qui heberge la partie : jamais
            // pour un visiteur.
            let now = (!self.accounts.lenient).then(shared::account::now);
            let checked = shared::account::verify(&token, &key, now).and_then(|claims| {
                let host = self.host_account.is_none_or(|h| h == claims.id);
                if self.accounts.lenient && !host {
                    shared::account::verify(&token, &key, Some(shared::account::now()))
                } else {
                    Ok(claims)
                }
            });
            match checked {
                Ok(claims) => {
                    let nonce = shared::account::random32();
                    if let Some(c) = self.clients.get_mut(&id) {
                        c.pending = Some(Pending { claims, nonce, view, token: token.clone() });
                        c.send(ServerMsg::Challenge { nonce });
                    }
                }
                Err(e) => self.refuse(id, e.to_string()),
            }
            return;
        }
        if self.accounts.required {
            return self.refuse(id, "ce serveur demande un compte Epicube Craft : lancez le jeu depuis le launcher".into());
        }
        // Sans compte, le joueur n'a que son pseudo ; s'il est pris (par un joueur present, ou par un compte deja venu
        // ici), on le distingue : personne ne prend ainsi les droits d'un operateur absent.
        let mut name = shared::account::clean_name(&name);
        if name.is_empty() || self.clients.values().any(|c| c.ready && c.name == name) || self.ordres.owners.contains_key(&name) {
            name = format!("{name}{id}");
        }
        self.enroll(id, shared::account::offline_id(&name), false, name, view);
    }

    /// Un joueur identifie : il recoit d'abord les mods du serveur, s'il y en a, puis il entre.
    fn enroll(&mut self, id: u32, account: shared::account::Id, verified: bool, name: String, view: u8) {
        // G97 : le premier a entrer dans une partie solo est celui qui l'heberge.
        if self.local && self.host_account.is_none() {
            self.host_account = Some(account);
        }
        // G12 : bannis, adresses bannies, liste blanche.
        if let Some(reason) = self.gate(id, &account, &name) {
            return self.refuse(id, reason);
        }
        if self.max_players > 0 && self.clients.values().filter(|c| c.ready || c.waiting.is_some()).count() >= self.max_players as usize {
            return self.refuse(id, "la partie est complète".into());
        }
        // Partie privee : celui qui l'heberge, et ceux que l'annuaire a admis (demande ou invitation acceptee).
        if self.private && self.host_account != Some(account) {
            let admitted = verified && self.status.allowed.lock().is_ok_and(|f| f.contains(&account));
            if !admitted {
                return self.refuse(id, "cette partie est privée : demandez à la rejoindre, ou faites-vous inviter".into());
            }
        }
        if self.offer_mods(id) {
            if let Some(c) = self.clients.get_mut(&id) {
                c.waiting = Some((account, verified, name, view));
            }
        } else {
            let t = Instant::now();
            self.admit(id, account, verified, name, view);
            if std::env::var_os("EPICUBE_DEMARRAGE").is_some() {
                println!("Serveur : joueur admis en {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
            }
        }
    }

    /// Une adresse (forme normale) qui mene bien a cette partie hebergee.
    fn own_address(&self, address: &str, port: u16) -> bool {
        let here = ["127.0.0.1", "localhost", "[::1]"].iter().any(|h| address == format!("{h}:{port}"));
        here || self.status.addresses.lock().is_ok_and(|known| known.contains(address))
    }

    /// Reponse au defi : la signature doit venir de la cle de session du jeton.
    fn proof(&mut self, id: u32, address: String, sig: Vec<u8>) {
        let Some(p) = self.clients.get_mut(&id).and_then(|c| c.pending.take()) else { return };
        if !shared::account::check_proof(&p.claims.key, &p.nonce, &address, &sig) {
            return self.refuse(id, "preuve de compte invalide".into());
        }
        // Le joueur a signe l'adresse qu'il a composee : si ce n'est pas la notre, quelqu'un relaie sa connexion.
        if !self.accounts.addresses.is_empty() && !self.accounts.addresses.contains(&shared::account::normal_address(&address)) {
            return self.refuse(id, format!("ce serveur n'est pas « {address} » : connexion relayée refusée"));
        }
        // Une partie hebergee : l'une des adresses que l'annuaire lui a donnees, ou la machine de l'hote elle-meme.
        if let Some(port) = self.hosted {
            if !self.own_address(&shared::account::normal_address(&address), port) {
                return self.refuse(id, format!("cette partie n'est pas « {address} » : connexion relayée refusée"));
            }
        }
        let (account, name) = (p.claims.id, p.claims.name);
        // G111 : sa session de chat : la cle qui signera ses messages, et le jeton qui la certifie.
        if let Some(c) = self.clients.get_mut(&id) {
            c.chat_session = Some((p.claims.key, p.token));
        }
        if self.clients.values().any(|c| c.ready && c.account == account) {
            return self.refuse(id, "ce compte est déjà connecté à ce serveur".into());
        }
        // Le pseudo d'un compte lui appartient : un joueur sans compte qui le porte lui cede la place.
        let squatters: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.name == name).map(|(i, _)| *i).collect();
        for other in squatters {
            self.kick(other, "ce pseudo appartient à un compte qui vient de se connecter");
        }
        self.enroll(id, account, true, name, p.view);
    }

    /// Fait entrer un joueur identifie dans la partie.
    fn admit(&mut self, id: u32, account: shared::account::Id, verified: bool, name: String, view: u8) {
        // La sauvegarde suit le compte. Celles d'avant les comptes portaient le pseudo : on les reprend.
        if let (Some(file), Some(old)) = (self.world.player_file(&account), self.world.player_path(&name)) {
            if !file.exists() && old.exists() {
                let _ = std::fs::rename(old, file);
            }
        }
        // Une sauvegarde illisible est mise de cote (sa version precedente la remplace si elle se lit) : le
        // joueur ne repart a zero qu'en dernier recours, et son ancien fichier reste sur le disque.
        let save: Option<PlayerSave> = self.world.player_file(&account).and_then(|p| disque::lire(&p, read_player).ok());
        // L'octet de dimension du fichier porte aussi le mode de jeu (quartet haut : mode + 1, 0 = jamais fixe).
        let saved_mode = save.as_ref().and_then(|s| lieu::mode(s.dim));
        let dim = save.as_ref().map_or(self.naissance, |s| lieu::monde(s.dim));
        self.enter(dim);
        // Les joueurs deja la se presentent ; leur position suivra au prochain tick.
        for c in self.clients.values_mut() {
            c.moved = true;
        }
        let others: Vec<ServerMsg> = self
            .clients
            .iter()
            .filter(|(oid, c)| **oid != id && c.ready)
            .flat_map(|(oid, c)| {
                let mut msgs = vec![ServerMsg::PlayerJoin { id: *oid, name: c.name.clone(), account: c.account, platform: c.platform }, ServerMsg::Gear { id: *oid, armor: c.armor.map(|s| s.map_or(0, |st| st.id)), held: c.held().unwrap_or(0), off: c.offhand.map_or(0, |st| st.id), art: c.held_art(), head: c.head_art() }];
                let trims = c.armor.map(shared::makie::code);
                if trims != [0; 4] {
                    msgs.push(ServerMsg::Trims { id: *oid, mob: false, trims });
                }
                let tints = c.armor.map(shared::somekawa::code);
                if tints != [0; 4] {
                    msgs.push(ServerMsg::Tints { id: *oid, mob: false, tints });
                }
                // Invisible ou lumineux : le nouveau venu le sait tout de suite.
                if c.look & 1 != 0 {
                    msgs.push(ServerMsg::PlayerAct { id: *oid, act: act::VEIL });
                }
                if c.look & 2 != 0 {
                    msgs.push(ServerMsg::PlayerAct { id: *oid, act: act::GLOW });
                }
                // Leur skin, s'ils en ont envoye un.
                msgs.extend(c.skin.clone().map(|data| ServerMsg::PlayerSkin { id: *oid, data }));
                // G111 : leur session de chat, pour verifier leurs messages signes.
                msgs.extend(c.chat_session.as_ref().map(|(_, token)| ServerMsg::ChatSession { name: c.name.clone(), token: token.clone() }));
                msgs
            })
            .collect();
        let drops: Vec<ServerMsg> = self
            .drops
            .iter()
            .map(|d| ServerMsg::DropSpawn { id: d.id, pos: d.pos.to_array(), vel: d.vel.to_array(), item: d.stack.id, art: d.stack.art })
            .collect();
        let courroies = std::iter::once(ServerMsg::Courroies { list: self.world.science.courroies.clone() });
        let drops: Vec<ServerMsg> = drops.into_iter().chain(courroies).chain(self.mob_msgs()).chain(self.attrs_msgs()).chain(self.seat_msgs()).chain(self.orb_msgs()).chain(self.cloud_msgs()).collect();
        let (seed, time, rules) = (self.world.seed, self.time, self.rules);
        let heure_du_corps = self.horloge_jours() * 24.0;
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.dim = dim;
        if let Some(s) = save {
            c.home = s.home;
            c.home_dim = s.home_dim;
            c.credits = s.credits;
            // G20 : ses attributs et son point de passage ; il apprend ceux qui s'ecartent de l'espece.
            let traits = shared::zokusei::Traits::decode(&s.traits);
            (c.attrs, c.icon) = (traits.attrs, traits.icon);
            c.organisme = organisme::Organisme::de_nombres(&traits.corps, heure_du_corps).map(Box::new);
            let list: Vec<(u8, f64)> = (0..shared::zokusei::DEFS.len()).filter(|a| c.attrs.touches(*a)).map(|a| (a as u8, c.attrs.value(a, shared::zokusei::player_base(a)))).collect();
            if !list.is_empty() {
                c.send(ServerMsg::Attributes { id, mob: false, list });
            }
            if s.pos.iter().all(|v| v.is_finite()) {
                c.pos = s.pos;
            }
            c.hp = s.hp.clamp(1.0, 20.0);
            c.hunger = s.hunger.clamp(0.0, 20.0);
            c.xp = s.xp;
            c.saturation = s.saturation.clamp(0.0, c.hunger);
            c.exhaustion = s.exhaustion.clamp(0.0, 40.0);
            c.air = s.air.clamp(0.0, 10.0);
            c.effects = s.effects;
            c.effects_dirty = !c.effects.list.is_empty();
            (c.fire, c.absorb) = (s.fire.max(0), s.absorb.max(0.0));
            c.rest = s.rest;
            c.warning = s.warning;
            c.death = s.death;
            for (dst, src) in c.ender.iter_mut().zip(s.ender) {
                *dst = src;
            }
            // Les quatre pieces portees suivent les 36 cases du sac dans le fichier.
            // L'inventaire, l'armure, puis la main gauche (absente des sauvegardes d'avant).
            for (dst, src) in c.inv.iter_mut().chain(c.armor.iter_mut()).chain(std::iter::once(&mut c.offhand)).zip(s.inv) {
                *dst = src;
            }
        }
        // G57 : un nouveau venu apparait, comme a la reapparition, a `rayon_apparition` blocs au plus du point
        // d'apparition du monde (ServerPlayer.adjustSpawnLocation).
        let neuf = c.pos == self.spawn;
        let first = neuf && std::env::var("EPICUBE_DEMO").is_err();
        // Sur la Terre, chacun nait ailleurs.
        let berceau = (neuf && shared::terre::globe(dim)).then(|| self.berceau(&mobs::compagnons::owner_key(&account))).flatten();
        if berceau.is_some() || first && self.world.gen >= 4 {
            let spot = berceau.unwrap_or_else(|| self.spawn_spot());
            if let Some(c) = self.clients.get_mut(&id) {
                c.pos = spot;
            }
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.prev = c.pos;
        c.fall_peak = c.pos[1];
        c.name = name.clone();
        c.account = account;
        c.verified = verified;
        let (most_view, most_sim) = self.distance_caps(id);
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.view = (view as i32).clamp(2, most_view);
        c.sim = c.sim.min(most_sim);
        c.ready = true;
        c.moved = true;
        c.xp_dirty = true;
        self.load_kiroku(id);
        self.load_emaki(id);
        self.load_recueil(id);
        // Un compte verifie reserve son pseudo sur ce serveur (voir `hello`).
        if verified {
            let owner = shared::account::format_id(&account);
            if self.ordres.owners.get(&name) != Some(&owner) {
                self.ordres.owners.insert(name.clone(), owner);
                self.save_ordres();
            }
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        // Aide au developpement : EPICUBE_DEMO=effets donne quelques effets a l'arrivee, et met le feu.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "effets") {
            use shared::effects::{self as fx, Effect};
            for e in [Effect::new(fx::SPEED, 1, 3600), Effect::new(fx::NIGHT_VISION, 0, 2400), Effect::new(fx::POISON, 0, 600), Effect::new(fx::ABSORPTION, 1, 2400), Effect::new(fx::RESISTANCE, 2, -1)] {
                c.effects.add(e);
            }
            (c.effects_dirty, c.absorb, c.fire) = (true, 8.0, 400);
        }
        // Aide au developpement : EPICUBE_DEMO=armes remplit l'inventaire d'armes et d'outils.
        // EPICUBE_DEMO=armure : une armure de fer sur le dos, les autres tenues dans le sac.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "armure") {
            for slot in 0..4u8 {
                c.armor[slot as usize] = Some(Stack::new(items::armor_id(slot, 2), 1));
            }
            for (k, tier) in [0u8, 1, 3, 4, 5].into_iter().enumerate() {
                for slot in 0..4u8 {
                    c.inv[9 + k * 4 + slot as usize] = Some(Stack::new(items::armor_id(slot, tier), 1));
                }
            }
            c.inv[0] = Some(Stack::new(items::tool_id(items::SWORD, 2), 1));
            c.inv[1] = Some(Stack::new(items::HAGOROMO, 1));
        }
        // EPICUBE_DEMO=equipement : une armure de fer plus ou moins usee, une pioche de fer presque finie en main
        // (l'extension « Equipement » en bas a droite).
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "equipement") {
            for (slot, left) in [(0u8, 1.0f32), (1, 0.7), (2, 0.4), (3, 0.12)] {
                let id = items::armor_id(slot, 2);
                c.armor[slot as usize] = Some(Stack { dur: (items::max_dur(id) as f32 * left) as u16, ..Stack::new(id, 1) });
            }
            let pick = items::tool_id(items::PICK, 2);
            c.inv[0] = Some(Stack { dur: 37, ..Stack::new(pick, 1) });
            c.inv[1] = Some(Stack::new(blocks::TORCH as items::Id, 48));
        }
        // G47 : EPICUBE_DEMO=braise : le baton et la poudre de braise, le cristal de braise, dans la barre.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "braise") {
            for (k, id) in [items::HONOO_BO, items::HONOO_KONA, items::EMBER_CRYSTAL, items::STICK, items::SPORE].into_iter().enumerate() {
                c.inv[k] = Some(Stack::new(id, 8));
            }
            // G49 : une tete de joueur a profil, une sans.
            c.inv[5] = Some(Stack { art: shared::dokuro::profile_key("Kuro"), ..Stack::new(shared::dokuro::HITO as items::Id, 1) });
            c.inv[6] = Some(Stack::new(shared::dokuro::HITO as items::Id, 1));
        }
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "armes" || v == "main") {
            let kit = [
                items::tool_id(items::SWORD, 2), items::YUMI, items::YARI, items::NAGINATA, items::TANTO, items::TETSUBO, items::SHIELD,
                items::tool_id(items::PICK, 4), items::tool_id(items::SWORD, 4), items::tool_id(items::SWORD, 0), items::tool_id(items::AXE, 4),
                items::tool_id(items::SHOVEL, 4), items::tool_id(items::HOE, 4), items::TAMAHAGANE, items::SHEARS, items::FISHING_ROD,
            ];
            for (slot, id) in kit.into_iter().enumerate() {
                c.inv[slot] = Some(Stack::new(id, 1));
            }
            c.inv[16] = Some(Stack::new(items::KUNAI, 16));
            c.inv[17] = Some(Stack::new(items::ARROW, 32));
            // Une lanterne dans la main gauche.
            c.offhand = Some(Stack::new(blocks::TORCH as items::Id, 16));
        }
        // EPICUBE_DEMO=hoiban : les objets de l'orientation, le hōi-ban aimante a la pierre de la photo en main.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "hoiban") {
            let stone = [self.spawn[0].floor() as i32 + 6, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 6];
            c.inv[0] = Some(Stack { art: shared::hoiban::lodestone_art(stone, JAPON).0, ..Stack::new(items::HOIBAN, 1) });
            c.inv[1] = Some(Stack::new(items::HOIBAN, 1));
            c.inv[2] = Some(Stack::new(items::TAMASHII_HOIBAN, 1));
            c.inv[3] = Some(Stack::new(items::WADOKEI, 1));
            c.inv[4] = Some(Stack::new(items::TOMEGANE, 1));
            c.inv[5] = Some(Stack::new(shared::hoiban::JISHAKU as items::Id, 1));
            c.inv[6] = Some(Stack::new(items::SUISHO, 4));
            c.inv[7] = Some(Stack::new(items::HIBIKI, 8));
            c.death = Some([stone[0] - 12, stone[1], stone[2] - 3, 0]);
        }
        // EPICUBE_DEMO=ezu : la carte de la photo en main (la premiere), un ezu vierge, de quoi en faire d'autres.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "ezu" || v == "ezudai") {
            c.inv[0] = Some(Stack { art: 0, ..Stack::new(items::EZU, 1) });
            c.inv[1] = Some(Stack::new(items::EZU_SHIRO, 3));
            c.inv[2] = Some(Stack::new(items::WASHI, 8));
            c.inv[3] = Some(Stack::new(items::HOIBAN, 1));
            // EPICUBE_DEMO=ezudai : l'ezu-dai de la photo ouvert, la carte et un washi dedans.
            if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "ezudai") {
                c.craft[0] = Some(Stack { art: 0, ..Stack::new(items::EZU, 1) });
                c.craft[1] = Some(Stack::new(items::WASHI, 3));
                c.window = Win::Ezudai([self.spawn[0].floor() as i32 - 2, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 3]);
                c.send(ServerMsg::Window { kind: WindowKind::Cartography });
            }
        }
        // EPICUBE_DEMO=bannieres : une banniere a motifs en main, de quoi en tisser d'autres.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "bannieres") {
            use shared::{dyes, nobori};
            let art = nobori::pack(&[(nobori::CIRCLE, dyes::RED), (nobori::BORDER, dyes::BLACK)]);
            c.inv[0] = Some(Stack { art, ..Stack::new(dyes::banner(dyes::WHITE) as items::Id, 4) });
            c.inv[1] = Some(Stack::new(blocks::LOOM as items::Id, 4));
            c.inv[2] = Some(Stack::new(dyes::banner(dyes::RED) as items::Id, 16));
            c.inv[3] = Some(Stack::new(dyes::dye(dyes::BLUE), 16));
            c.inv[4] = nobori::katagami_of(nobori::KIKU).map(|id| Stack::new(id, 1));
            // Deux boucliers pares d'une banniere (l'un en main gauche) et un bouclier nu.
            let shield = |base: u8, layers: &[(u8, u8)]| Stack { art: nobori::shield_art(base, nobori::pack(layers)), ..Stack::new(items::SHIELD, 1) };
            c.inv[5] = Some(shield(dyes::RED, &[(nobori::KIKU, dyes::YELLOW)]));
            c.inv[6] = Some(Stack::new(items::SHIELD, 1));
            c.offhand = Some(shield(dyes::BLUE, &[(nobori::GRADIENT, dyes::WHITE), (nobori::TOMOE, dyes::WHITE)]));
        }
        // EPICUBE_DEMO=construction : les blocs de charpente et de maconnerie en main.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "construction") {
            for (slot, b) in (blocks::PLANK_SLAB..=blocks::TATAMI).rev().enumerate() {
                c.inv[slot] = Some(Stack::new(b as items::Id, 64));
            }
        }
        c.inv_dirty = true;
        c.stats_dirty = true;
        c.mode = saved_mode.unwrap_or(rules.mode);
        // Aide au developpement : EPICUBE_DEMO=creatif ouvre la partie en mode creatif.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "creatif") {
            c.mode = shared::rules::CREATIVE;
        }
        // EPICUBE_DEMO=ema : en creatif, neuf ema dans la barre.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "ema") {
            c.mode = shared::rules::CREATIVE;
            for (k, kind) in ema::DEMO_BAR.iter().enumerate() {
                c.inv[k] = shared::ema::ema(*kind).map(|e| Stack::new(e, 1));
            }
        }
        // EPICUBE_DEMO=hinagata : en creatif, un hinagata et un kuhaku en main.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "hinagata") {
            c.mode = shared::rules::CREATIVE;
            c.inv[0] = Some(Stack::new(shared::hinagata::HINAGATA as items::Id, 1));
            c.inv[1] = Some(Stack::new(shared::hinagata::KUHAKU as items::Id, 64));
        }
        // EPICUBE_DEMO=kumiki : en creatif, un kumiki en main.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "kumiki") {
            c.mode = shared::rules::CREATIVE;
            c.inv[0] = Some(Stack::new(shared::kumiki::KUMIKI as items::Id, 1));
        }
        // EPICUBE_DEMO=kensa : en creatif, les quatre kensa et un shiken.
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "kensa") {
            c.mode = shared::rules::CREATIVE;
            c.inv[0] = Some(Stack::new(shared::kensa::KENSA as items::Id, 1));
            c.inv[1] = Some(Stack::new(shared::kensa::SHIKEN as items::Id, 1));
        }
        // EPICUBE_DEMO=kekkai : en creatif, un akari en main (ses reperes et ceux des kekkai se voient).
        if std::env::var("EPICUBE_DEMO").is_ok_and(|v| v == "kekkai") {
            c.mode = shared::rules::CREATIVE;
            c.inv[c.sel] = Some(Stack::new(shared::kekkai::AKARI as items::Id, 1));
        }
        let border = self.border_in(dim);
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.fenetre = shared::cube::fenetre(self.world.cubique && !shared::terre::planete(dim), c.pos[1]);
        c.send(ServerMsg::Welcome { id, seed, spawn: c.pos, time, dim, gen: self.world.gen });
        c.send(ServerMsg::Seed64 { full: self.world.full as u64 });
        c.send(ServerMsg::WorldPays { pays: self.world.pays });
        if let Some(text) = &self.world.flat {
            c.send(ServerMsg::WorldFlat { text: text.clone() });
        }
        c.send(ServerMsg::Rules { mode: c.mode, rules });
        c.send(ServerMsg::DebugInfo { reduced: self.game.on(shared::gamerules::REDUCED_DEBUG_INFO) });
        c.send(ServerMsg::ExtPolicy { actions: self.game.on(shared::gamerules::CLIENT_EXTENSION_ACTIONS) });
        c.send(ServerMsg::Time { time, day: self.day });
        c.send(self.weather.msg());
        if !border.untouched() {
            c.send(ServerMsg::Border { b: border });
        }
        for m in others.into_iter().chain(drops) {
            c.send(m);
        }
        let sidebar = self.sidebar_msg();
        if let Some(c) = self.clients.get(&id) {
            c.send(sidebar);
            c.send(ServerMsg::BossBars { bars: self.bars_for(&name) });
            c.send(self.pays_msg());
        }
        self.ordres.decor_dirty = true;
        println!("{name} a rejoint la partie ({}, {})", shared::account::format_id(&account), if verified { "compte vérifié" } else { "sans compte" });
        self.info(id, &format!("Bienvenue, {name} !"));
        if berceau.is_some() {
            self.proposer_la_carte(id);
        }
        // Le chat propose les noms des joueurs : le nouveau recoit ceux des presents, et tous recoivent le sien.
        for other in self.clients.values().filter(|c| c.ready && c.name != name) {
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Roster { name: other.name.clone(), here: true });
            }
        }
        self.broadcast_all(ServerMsg::Roster { name: name.clone(), here: true }, None);
        self.announce(&format!("{name} a rejoint la partie"), shared::proto::chat::INFO);
        let platform = self.clients.get(&id).map_or(0, |c| c.platform);
        // G111 : sa session de chat, aux autres (avant ses premiers messages).
        if let Some(token) = self.clients.get(&id).and_then(|c| c.chat_session.as_ref()).map(|s| s.1.clone()) {
            self.broadcast_all(ServerMsg::ChatSession { name: name.clone(), token }, Some(id));
        }
        self.broadcast_all(ServerMsg::PlayerJoin { id, name, account, platform }, Some(id));
        self.count_players();
        self.mod_event("join", Some(id), &[]);
        // Aide au developpement : EPICUBE_DEMO=abime, zenith ou planete envoie le joueur dans ce monde.
        match std::env::var("EPICUBE_DEMO").as_deref() {
            Ok("abime") => self.travel(id, 1),
            Ok("zenith") => self.travel(id, 2),
            // EPICUBE_DEMO=planete : la mini-planete du plan Terre.
            Ok("planete") => self.travel(id, shared::terre::PLANETE),
            // EPICUBE_DEMO=terre : la Terre a 1:1 ; EPICUBE_LIEU="45.9763 7.6586" dit ou.
            Ok("terre") => {
                let lieu = std::env::var("EPICUBE_LIEU").unwrap_or_default();
                let gps = lieu.split_whitespace().collect::<Vec<_>>();
                let r = match gps[..] {
                    [a, b, ..] => planete::lire_gps(a, b).map(|(a, b)| self.sur_terre(id, a, b, None)),
                    _ => None,
                };
                if let Err(e) = r.unwrap_or_else(|| self.naitre_sur_terre(id)) {
                    self.info(id, &e);
                }
            }
            _ => {}
        }
    }

    fn on_pos(&mut self, id: u32, pos: [f64; 3], yaw: f64, pitch: f64, on_ground: bool) {
        // Un regard invalide (NaN, infini) serait renvoye a tous les joueurs : il est ignore comme une position invalide.
        if !pos.iter().all(|v| v.is_finite()) || !yaw.is_finite() || !pitch.is_finite() {
            return;
        }
        // La Terre : loin au-dela d'une arete, le joueur passe sur la face voisine, la ou il est deja. Son client recoit
        // tout de nouveau autour de cette place (comme pour `Rebase`) et tourne avec elle ; ce qu'il avait envoye avant se
        // lit encore sur l'ancienne face.
        // Sur un engin, c'est lui qui l'emmene (`engins`) : il ne dit que son regard.
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.riding.is_some_and(|v| v >= shared::science::ENGIN)) {
            (c.yaw, c.pitch, c.moved) = (yaw, pitch, true);
            return;
        }
        let pos = match self.clients.get(&id).filter(|c| shared::terre::globe(c.dim)).map(|c| Vec3::from(c.pos)) {
            None => pos,
            Some(a) => {
                use shared::planete::globe;
                let b = Vec3::from(pos);
                let meme = globe::piece(a) == globe::piece(b);
                if !meme && (globe::monde(a) - globe::monde(b)).length() <= 200.0 {
                    // Encore l'ancienne face (ou couche), ou deja la nouvelle : sa vraie place, dans celle ou il est.
                    if let Some(q) = globe::dans_piece(b, globe::piece(a)) {
                        let c = self.clients.get_mut(&id).unwrap();
                        (c.pos, c.prev, c.pitch, c.moved) = (q.to_array(), q.to_array(), pitch, true);
                        return;
                    }
                }
                if let Some(t) = globe::traverser(b, globe::JEU).filter(|_| meme && (a - b).length() <= 200.0) {
                    let c = self.clients.get_mut(&id).unwrap();
                    c.pos = t.pos.to_array();
                    let (yaw, pitch, _) = t.regard(yaw, pitch);
                    (c.prev, c.yaw, c.pitch, c.moved) = (c.pos, yaw, pitch, true);
                    c.fall_peak += t.pos.y - b.y;
                    self.resync(id);
                    return;
                }
                pos
            }
        };
        // La mini-planete : passer une arete fait sauter le joueur d'un carre a l'autre du monde plat, mais ce n'est
        // qu'un pas sur la boule. Le pas est cru tel quel ; la garde reprend au suivant.
        if let Some(c) = self.clients.get_mut(&id).filter(|c| shared::terre::planete(c.dim)) {
            use shared::planete::mini;
            let (a, b) = (Vec3::from(c.pos), Vec3::from(pos));
            if mini::face_de_x(a.x) != mini::face_de_x(b.x) && (mini::monde(a) - mini::monde(b)).length() <= 10.0 {
                (c.pos, c.prev, c.yaw, c.pitch, c.moved) = (pos, pos, yaw, pitch, true);
                c.on_ground = on_ground;
                return;
            }
        }
        // La garde rejoue le deplacement : a travers un mur, trop vite ou en l'air trop longtemps, le joueur
        // est renvoye ; un sol annonce sans bloc dessous n'est pas cru.
        let on_ground = match if self.game.on(shared::gamerules::PLAYER_MOVEMENT_CHECK) { self.garde(id, pos, on_ground) } else { garde::Verdict::Accepte { sol: on_ground } } {
            garde::Verdict::Accepte { sol } => sol,
            garde::Verdict::Refuse(back) => {
                if let Some(c) = self.clients.get_mut(&id) {
                    if c.pos != back {
                        c.pos = back;
                        c.fall_peak = back[1];
                        c.moved = true;
                    }
                    c.send(ServerMsg::Teleport { pos: back });
                }
                return;
            }
        };
        let feet = [pos[0].floor() as i32, pos[1].floor() as i32, pos[2].floor() as i32];
        // L'eau et la lave freinent la chute : on n'y prend pas de degats en tombant dedans.
        let in_water = self.world.get(feet).is_some_and(|(b, _)| matches!(b, WATER | LAVA));
        // Une echelle retient : on n'y prend pas de vitesse de chute.
        let on_ladder = [feet, [feet[0], feet[1] + 1, feet[2]]].into_iter().any(|p| self.world.get(p).is_some_and(|(b, _)| blocks::climbable(b))) || self.au_piolet(id, pos);
        // G24 : la derniere prise ou il grimpait, oubliee au sol (lastClimbablePos).
        let grip = self.world.get(feet).map(|x| x.0).filter(|b| blocks::climbable(*b));
        if let Some(c) = self.clients.get_mut(&id) {
            if let Some(b) = grip {
                c.combat.climb = Some(sommeil::fell::of(b));
            } else if on_ground {
                c.combat.climb = None;
            }
        }
        // La neige poudreuse efface la chute (PowderSnowBlock.fallOn ne blesse pas).
        let k = self.clients.get(&id).map_or(1.0, |c| c.scale());
        let in_powder = shared::kori::in_powder(|q| self.world.get(q).map_or(AIR, |x| x.0), pos, 0.3 * k, 1.8 * k);
        // Retomber sur une terre labouree la pietine : chance = hauteur de chute - 0,5.
        let fall = self.clients.get(&id).filter(|c| on_ground && !c.on_ground && !c.fly && !c.dead).map(|c| c.fall_peak - pos[1]);
        if let Some(fall) = fall {
            let under = [feet[0], (pos[1] - 0.2).floor() as i32, feet[2]];
            if self.world.get(under).is_some_and(|(b, _)| b == blocks::FARMLAND) && self.rng.d() < fall - 0.5 {
                self.world.set(under, blocks::DIRT, 0);
            }
        }
        // Des oeufs d'umigame sous les pieds : s'y poser en ecrase un une fois sur trois, y marcher (sans se baisser)
        // une fois sur cent par pas.
        if on_ground && self.world.get(feet).is_some_and(|(b, _)| b == blocks::UMIGAME_TAMAGO) {
            let state = self.clients.get(&id).filter(|c| !c.dead && !c.fly && c.mode != shared::rules::SPECTATOR).map(|c| (!c.on_ground, c.sneaking));
            if let Some((fell, sneaking)) = state {
                if fell || !sneaking {
                    self.step_on_eggs(feet, fell, true);
                }
            }
        }
        // Un pont de neige sous les pieds cede (voir `suisse_glace`).
        if on_ground {
            self.pont_de_neige(id, pos);
        }
        let under_block = self.world.get([feet[0], (pos[1] - 0.2).floor() as i32, feet[2]]).map_or(AIR, |x| x.0);
        // Une pointe de concretion dressee sous les pieds (PointedDripstoneBlock.fallOn).
        let spike = self.world.get(feet).is_some_and(|s| s.0 == blocks::STALACTITE && shared::shonyu::pointed(s, false) && shared::shonyu::thickness(s.1) == shared::shonyu::TIP);
        // L'emaki : glisser contre un bloc de mizuame (honey_block_slide), marcher sur la konayuki en bottes de cuir.
        let mut feats: Vec<u16> = Vec::new();
        if let Some(c) = self.clients.get(&id).filter(|c| !c.dead) {
            if !on_ground && pos[1] < c.pos[1] - 0.05 {
                let side = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d: &[i32; 3]| {
                    let q = [(pos[0] + d[0] as f64 * 0.35).floor() as i32, feet[1], (pos[2] + d[2] as f64 * 0.35).floor() as i32];
                    q != feet && self.world.get(q).is_some_and(|(b, _)| b == blocks::MIZUAME_BLOCK)
                });
                if side {
                    feats.push(shared::emaki::ev::HONEY_SLIDE);
                }
            }
            // Envole par un kazedama a sept blocs au-dessus de la rafale, il commence a retomber (who_needs_rockets).
            if c.wind_floor.is_some_and(|floor| pos[1] < c.pos[1] && c.pos[1] - floor >= 7.0) {
                feats.push(shared::emaki::ev::WHO_NEEDS_ROCKETS);
            }
            if on_ground && under_block == shared::kori::KONAYUKI && c.armor[3].is_some_and(|st| st.id == items::armor_id(items::FEET, 0)) {
                feats.push(shared::emaki::ev::POWDER_SNOW_BOOTS);
            }
            // Du plafond du monde a son plancher (fall_from_height : 379 blocs dans Minecraft ; ici, 320).
            if (on_ground || in_water) && !c.fly && c.fall_peak >= H as f64 - 34.0 && pos[1] <= 30.0 {
                feats.push(shared::emaki::ev::FALL_FROM_HEIGHT);
            }
        }
        for f in feats {
            self.emaki_event(id, f);
        }
        // La corde tendue retient celui qui tombe (voir `cordee`).
        if self.corde_retient(id, pos) {
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead {
            return;
        }
        // Bordure du monde : on ne la franchit pas.
        let bord = shared::terre::bord(c.dim);
        if pos[0].abs() > bord || pos[2].abs() > bord {
            let b = bord - 0.5;
            c.pos = [pos[0].clamp(-b, b), c.pos[1], pos[2].clamp(-b, b)];
            c.send(ServerMsg::Teleport { pos: c.pos });
            return;
        }
        // La bordure reglable : qui etait dedans n'en sort pas.
        let (cdim, cpos) = (c.dim, c.pos);
        if let Some(back) = self.border_blocks(cdim, cpos, pos) {
            if let Some(c) = self.clients.get_mut(&id) {
                c.pos = back;
                c.send(ServerMsg::Teleport { pos: back });
            }
            return;
        }
        // Le carnet : le chemin de ce pas, selon la facon d'avancer.
        if let Some(from) = self.clients.get(&id).map(|c| c.pos).filter(|f| Vec3::from(*f).distance(Vec3::from(pos)) <= 10.0) {
            let head_wet = self.world.water([feet[0], (pos[1] + 1.62).floor() as i32, feet[2]]);
            self.kiroku_move(id, from, pos, on_ground, in_water, head_wet, on_ladder);
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        // Un deplacement impossible en un seul message est refuse : le client est remis a sa place.
        if Vec3::from(c.pos).distance(Vec3::from(pos)) > 10.0 {
            c.send(ServerMsg::Teleport { pos: c.pos });
            return;
        }
        // Sa vitesse : le chemin depuis la position precedente, sur le temps ecoule (un message par tick, au plus).
        let now = Instant::now();
        let dt = now.duration_since(c.pos_at).as_secs_f64().clamp(DT, 0.25);
        let before = c.known;
        c.known = (Vec3::from(pos) - Vec3::from(c.pos)) / dt;
        // En vol, heurter un mur coute ce que la vitesse a perdu (Entity.move, `fly_into_wall`) : (avant - apres) en
        // blocs par tick, fois 10, moins 3.
        let wall_hit = if c.gliding { crate::hagoromo::wall_hit(before, c.known) } else { 0.0 };
        // Les pas qui font vibrer : un tous les 1,7 bloc marches au sol ou nages, sauf accroupi (Entity.moveDist,
        // `ignore_vibrations_sneaking`).
        let ghost = c.mode == shared::rules::SPECTATOR;
        let quiet = c.sneaking || c.fly || ghost || c.riding.is_some();
        // Accroupi, le pas compte encore : il ne fait pas vibrer, mais ce qui ecoute l'aurait entendu (avoid_vibration).
        let careful = c.sneaking && !c.fly && !ghost && c.riding.is_none();
        if (on_ground || in_water) && (!quiet || careful) {
            c.stride += ((pos[0] - c.pos[0]).powi(2) + (pos[2] - c.pos[2]).powi(2)).sqrt();
        }
        let step = c.stride >= 1.0 / 0.6;
        if step {
            c.stride = 0.0;
        }
        c.pos_at = now;
        c.pos = pos;
        c.yaw = yaw;
        c.pitch = pitch;
        c.moved = true;
        // Degats de chute : hauteur perdue depuis le point le plus haut atteint en l'air.
        if on_ground {
            // Au sol, la robe de plumes se replie ; en vol, elle efface la chute.
            if c.gliding {
                c.fall_peak = pos[1];
            }
            c.gliding = false;
        }
        let mut landed = 0.0;
        // Sous Chute lente, la chute ne compte pas (LivingEntity.travel remet fallDistance a zero en descendant).
        if c.fly || in_water || on_ladder || in_powder || c.riding.is_some() || c.gliding || c.effects.has(shared::effects::SLOW_FALLING) {
            c.fall_peak = pos[1];
            c.wind_floor = None;
        } else if on_ground {
            // Envole par un kazedama, la chute ne compte que sous la rafale.
            if let Some(floor) = c.wind_floor.take().filter(|_| !c.on_ground) {
                c.fall_peak = c.fall_peak.min(floor);
            }
            if !c.on_ground {
                // Comme dans Minecraft : un point de vie par bloc au-dela des trois premiers (un de plus par
                // niveau de saut du lievre). Le mochi amortit tout (sauf accroupi) ; le mizuame et la botte de wara
                // (HayBlock.fallOn), 80 % ; le futon, la moitie de la hauteur ; arrondi par defaut, comme
                // calculateFallDamage.
                // G20 : la chute sans mal et le multiplicateur des degats de chute de ses attributs.
                let safe = c.attrs.value(shared::zokusei::SAFE_FALL_DISTANCE, 3.0) + shared::suisse::habits::chute(&c.armor);
                let raw = c.fall_peak - pos[1] - safe - c.effects.safe_fall_bonus();
                landed = match under_block {
                    _ if spike => shared::shonyu::spike(c.fall_peak - pos[1], c.effects.safe_fall_bonus()),
                    blocks::MOCHI_BLOCK if !c.sneaking => 0.0,
                    // Le futon retient la moitie de la hauteur de chute, avant les trois blocs sans mal (la natte goza,
                    // elle, ne retient rien).
                    // Le saru-no-koshikake aussi (comme un lit, dans Minecraft).
                    b if shared::dyes::futon_color(b).is_some() || b == blocks::SARU => ((c.fall_peak - pos[1]) * 0.5 - safe - c.effects.safe_fall_bonus() + 1e-6).floor().max(0.0),
                    blocks::MIZUAME_BLOCK | blocks::WARA => ((raw + 1e-6) * 0.2).floor().max(0.0),
                    _ => (raw + 1e-6).floor().max(0.0),
                };
                let pese = shared::planete::profondeur::pesanteur(c.dim, Vec3::from(pos));
                // Entre deux bords de la Terre, la difference ne se sent pas : seulement en altitude et pres du coeur.
                let pese = if pese > 0.95 { 1.0 } else { pese };
                landed = (landed * pese * c.attrs.value(shared::zokusei::FALL_DAMAGE_MULTIPLIER, 1.0) + 1e-6).floor();
            }
            c.fall_peak = pos[1];
        } else {
            c.fall_peak = c.fall_peak.max(pos[1]);
        }
        c.on_ground = on_ground;
        if landed > 0.0 && spike {
            self.hurt(id, landed, blessure::Dmg::Stalagmite, Vec3::ZERO, false, shared::proto::blow::PLAIN);
        } else if landed > 0.0 {
            self.fall_hurt(id, landed);
        }
        if wall_hit > 0.0 {
            self.fly_into_wall(id, pos, before, wall_hit);
        }
        // Le pas, la retombee (sauf sur de la fourrure ou un mosen) ; le mimi-goke et le sakebi-goke sous les pieds,
        // meme accroupi.
        let who = Some(sasayaki::Who::Player(id));
        let soft = shared::sasayaki::dampens(under_block);
        if step && !soft {
            if careful {
                self.careful_step(id, Vec3::from(pos));
            } else {
                self.vibrate(Vec3::from(pos), shared::sasayaki::STEP, who);
            }
        }
        if fall.is_some() && !quiet && !soft {
            self.vibrate(Vec3::from(pos), shared::sasayaki::LAND, who);
        }
        if on_ground && shared::sasayaki::is(under_block) && !ghost {
            self.step_on_sasayaki([feet[0], (pos[1] - 0.2).floor() as i32, feet[2]], sasayaki::Who::Player(id));
        }
    }

    /// Blesse un joueur qui vient de tomber : comme dans Minecraft, l'armure n'y fait rien mais la
    /// Protection et la Chute amortie oui (voir `blessure`).
    fn fall_hurt(&mut self, id: u32, dmg: f64) {
        self.hurt(id, dmg, blessure::Dmg::Fall, Vec3::ZERO, false, shared::proto::blow::PLAIN);
    }

    /// Rend la dimension `dim` active en echangeant son contenu avec celui de la dimension courante.
    fn enter(&mut self, dim: shared::terre::Terre) {
        if dim == self.dim {
            return;
        }
        let mut r = match self.parked.remove(&dim) {
            Some(r) => r,
            // Premiere visite : le monde se lit sur le disque, ou nait.
            None if shared::terre::existe(dim) && (!shared::terre::globe(dim) || self.terre().is_some()) => {
                let monde = if shared::terre::fige(dim) { self.monde_astral() } else { Some(World::open(self.world.seed, self.save_dir.clone(), dim)) };
                let Some(monde) = monde else { return };
                self.ouverts.insert(dim);
                Realm::new(monde)
            }
            None => return,
        };
        std::mem::swap(&mut self.world, &mut r.world);
        std::mem::swap(&mut self.drops, &mut r.drops);
        std::mem::swap(&mut self.mobs, &mut r.mobs);
        std::mem::swap(&mut self.projs, &mut r.projs);
        std::mem::swap(&mut self.rockets, &mut r.rockets);
        std::mem::swap(&mut self.eyes, &mut r.eyes);
        std::mem::swap(&mut self.cont_dirty, &mut r.cont_dirty);
        self.parked.insert(self.dim, r);
        let avant = std::mem::replace(&mut self.dim, dim);
        self.ici = Default::default();
        self.changer_de_ciel(avant);
        self.wake_mobs();
    }

    /// Les creatures sauvees du monde actif, a son ouverture, reprennent vie.
    fn wake_mobs(&mut self) {
        if self.world.saved_mobs.is_empty() {
            return;
        }
        for m in std::mem::take(&mut self.world.saved_mobs) {
            self.restore_mob(m);
        }
        self.restore_marks();
    }

    /// Les mondes ouverts, le Japon d'abord.
    pub(crate) fn opened(&self) -> Vec<Terre> {
        let mut all: Vec<Terre> = self.parked.keys().copied().chain([self.dim]).collect();
        all.sort_unstable();
        all
    }

    /// Ecrit le monde actif sur le disque.
    fn save_realm(&mut self) {
        // L'Astral n'a rien a lui : ses blocs sont ceux de la Terre.
        if shared::terre::fige(self.dim) {
            return;
        }
        if shared::terre::ciel(self.dim) == self.dim {
            self.world.time = self.time;
            (self.world.weather, self.world.day) = (self.weather, self.day);
        }
        let mobs = self.mob_saves();
        self.world.mob_marks = self.mob_marks();
        self.world.mob_traits = self.mob_traits();
        self.save_science();
        self.world.save(mobs);
    }

    /// Ferme les mondes ou plus rien ne se passe : sauves, ils quittent la memoire jusqu'a la prochaine visite. Le Japon,
    /// qui porte l'heure et la meteo de la partie, reste ouvert. Sans dossier ou les ecrire, aucun ne se ferme.
    fn close_realms(&mut self) {
        if self.save_dir.is_none() {
            return;
        }
        let idle: Vec<Terre> = self.parked.iter().filter(|(d, r)| **d != JAPON && !(**d == shared::terre::GLOBE && self.astral_ouvert()) && self.empty.get(d).is_some_and(|n| *n >= EMPTY_TICKS) && r.idle()).map(|(d, _)| *d).collect();
        // Une bete est passee d'un monde a l'autre depuis la derniere sauvegarde : les deux mondes s'ecrivent ensemble.
        if self.traverse && !idle.is_empty() {
            self.save_all();
        }
        for dim in idle {
            let back = self.dim;
            self.enter(dim);
            self.save_realm();
            self.enter(back);
            self.parked.remove(&dim);
            self.empty.remove(&dim);
            if let Some(t) = self.parked.get_mut(&shared::terre::GLOBE).filter(|_| shared::terre::fige(dim)) {
                t.world.reprendre();
            }
        }
    }

    /// Fait entendre un son a ceux qui sont assez pres pour l'entendre (voir `shared::proto::sound` ; le plus
    /// lointain porte a 90 blocs). Le chikuonki, qui laisse un air en cours chez chacun, va a tout ce monde.
    pub(crate) fn sound(&self, pos: [i32; 3], kind: u8, pitch: u8) {
        if kind == shared::proto::sound::CHIKUONKI {
            return self.broadcast(ServerMsg::Sound { pos, kind, pitch }, None);
        }
        const HEARD: f64 = 128.0;
        let (x, z) = (pos[0] as f64 + 0.5, pos[2] as f64 + 0.5);
        for c in self.clients.values().filter(|c| c.ready && c.dim == self.dim) {
            let p = c.chez_lui(Vec3::new(x, pos[1] as f64 + 0.5, z));
            if (c.pos[0] - p.x).powi(2) + (c.pos[2] - p.z).powi(2) <= HEARD * HEARD {
                c.send(ServerMsg::Sound { pos, kind, pitch });
            }
        }
    }

    /// Un son de boss ou de porte (ServerLevel.globalLevelEvent) : sous la regle `sons_pour_tous`, chaque joueur du
    /// monde l'entend, venu de sa direction a deux blocs de lui quand il est loin ; sinon, un son ordinaire.
    pub(crate) fn global_sound(&self, pos: [i32; 3], kind: u8, pitch: u8) {
        if !self.game.on(shared::gamerules::GLOBAL_SOUND_EVENTS) {
            self.sound(pos, kind, pitch);
            return;
        }
        let src = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        for c in self.clients.values().filter(|c| c.ready && c.dim == self.dim) {
            let eye = c.eye();
            let d = src - eye;
            let at = if d.length() > 32.0 { eye + d.normalize() * 2.0 } else { src };
            c.send(ServerMsg::Sound { pos: [at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32], kind, pitch });
        }
    }

    /// Donne de l'experience a un joueur (le Raccommodage ne joue que sur les orbes, voir `orbes`).
    pub(crate) fn give_xp(&mut self, id: u32, points: u32) {
        let tick = self.tick;
        let Some(c) = self.clients.get_mut(&id).filter(|c| points > 0 && !c.dead) else { return };
        let left = points;
        c.xp = c.xp.saturating_add(left);
        c.score = c.score.saturating_add(left);
        c.xp_dirty = true;
        let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32 + 1, c.pos[2].floor() as i32];
        c.send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::XP, pitch: 0 });
        // G22 : un gong quand on gagne de l'experience a un niveau multiple de cinq, au plus toutes les cinq secondes, d'autant plus fort que le
        // niveau est haut (Player.giveExperiencePoints : niveau / 30, 1 au-dela, x 0,75).
        let level = shared::ench::level_of(c.xp).0;
        if level % 5 == 0 && level > 0 && tick > c.level_up_at + 100 {
            c.level_up_at = tick;
            let vol = if level > 30 { 1.0 } else { level as f32 / 30.0 } * 0.75;
            c.send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::XP, pitch: (vol * 100.0).round().max(1.0) as u8 });
        }
    }

    /// Retire `levels` niveaux a un joueur, en gardant sa part du niveau en cours.
    fn pay_levels(&mut self, id: u32, levels: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let (level, progress) = shared::ench::level_of(c.xp);
        let new = level.saturating_sub(levels);
        c.xp = shared::ench::points_for(new) + (progress * shared::ench::to_next(new) as f32) as u32;
        c.xp_dirty = true;
    }

    /// Bibliotheques qui entourent un autel : celles a deux blocs de lui, a sa hauteur ou juste au-dessus.
    fn shelves(&self, at: [i32; 3]) -> u8 {
        let mut n = 0;
        for dy in 0..2 {
            for dz in -2..=2i32 {
                for dx in -2..=2i32 {
                    let ring = dx.abs() == 2 || dz.abs() == 2;
                    // G22 : entre l'autel et l'etagere, de l'air (ou un bloc remplacable) : EnchantingTableBlock.
                    let between = self.world.get([at[0] + dx / 2, at[1] + dy, at[2] + dz / 2]).is_none_or(|(b, _)| items::replaceable(b));
                    if ring && between && self.world.get([at[0] + dx, at[1] + dy, at[2] + dz]).is_some_and(|(b, _)| b == blocks::BOOKSHELF) {
                        n += 1;
                    }
                }
            }
        }
        n.min(15)
    }

    /// Ce que l'autel propose au joueur pour l'objet qu'il y a pose (rien s'il est deja enchante).
    fn altar_offers(&self, id: u32, at: [i32; 3]) -> (Vec<shared::ench::Offer>, u8) {
        let shelves = self.shelves(at);
        let offers = match self.clients.get(&id).and_then(|c| c.craft[0].map(|st| (st, c.xp_seed))) {
            Some((st, seed)) if st.ench.is_empty() && st.n == 1 => shared::ench::offers(st.id, shelves, seed),
            _ => Vec::new(),
        };
        (offers, shelves)
    }

    /// Accepte une offre de l'autel : elle coute ses gunjo et ses niveaux (1, 2 ou 3 selon son rang),
    /// et demande d'avoir atteint le niveau qu'elle affiche.
    fn enchant(&mut self, id: u32, index: usize) {
        let Some(Win::Enchant(at)) = self.clients.get(&id).map(|c| c.window) else { return };
        let (offers, _) = self.altar_offers(id, at);
        let Some(offer) = offers.get(index) else { return };
        let fresh = (self.rng.d() * 9.0e18) as u64;
        let Some(c) = self.clients.get_mut(&id) else { return };
        let price = index as u32 + 1;
        let free = c.mode == shared::rules::CREATIVE;
        let gunjo = c.craft[1].filter(|st| st.id == items::GUNJO).map_or(0, |st| st.n as u32);
        if !free && (shared::ench::level_of(c.xp).0 < offer.cost as u32 || gunjo < price) {
            return;
        }
        if let Some(st) = c.craft[0].as_mut() {
            // Un livre enchante devient un makimono.
            if st.id == items::BOOK {
                *st = Stack::new(items::MAKIMONO, 1);
            }
            st.ench = offer.ench;
        }
        if !free {
            c.craft[1] = c.craft[1].filter(|st| st.n as u32 > price).map(|st| Stack { n: st.n - price as u8, ..st });
        }
        c.xp_seed = fresh;
        c.inv_dirty = true;
        c.kiroku.add(shared::kiroku::ENCHANT_ITEM, 1);
        if !free {
            self.pay_levels(id, price);
        }
        self.emaki_event(id, shared::emaki::ev::ENCHANT);
        self.sound(at, shared::proto::sound::ENCHANT, 0);
    }

    /// Forge sur l'enclume, comme AnvilMenu : l'objet de gauche recoit la matiere qui le repare, ou un objet
    /// pareil, ou un makimono ; le prix suit les enchantements et les passages precedents. L'enclume s'abime
    /// une fois sur huit environ (12 %) : ebrechee, endommagee, puis elle casse.
    fn forge(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Win::Anvil(at) = c.window else { return };
        let free = c.mode == shared::rules::CREATIVE;
        let rename = self.anvil_rename(id);
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(f) = shared::ench::anvil_named(c.craft[0], c.craft[1], free, rename) else { return };
        if !free && shared::ench::level_of(c.xp).0 < f.cost {
            return;
        }
        let right = c.craft[1].filter(|st| st.n > f.used).map(|st| Stack { n: st.n - f.used, ..st });
        (c.craft[0], c.craft[1], c.inv_dirty) = (Some(f.out), right, true);
        if f.out.name != 0 {
            self.keep_anvil_name(id);
        }
        if !free {
            self.pay_levels(id, f.cost);
        }
        let roll = self.rng.d();
        if !free && roll < 0.12 {
            match self.world.get(at) {
                Some((blocks::ANVIL, m)) if m >= 2 => {
                    self.world.set(at, AIR, 0);
                    self.close_window(id);
                    self.sound(at, shared::proto::sound::ANVIL, 1);
                    return;
                }
                Some((blocks::ANVIL, m)) => {
                    self.world.set(at, blocks::ANVIL, m + 1);
                }
                _ => {}
            }
        }
        self.sound(at, shared::proto::sound::ANVIL, 0);
    }

    /// Montre aux autres joueurs de sa dimension le geste ou la posture d'un joueur.
    pub(crate) fn act(&self, id: u32, act: u8) {
        let Some(dim) = self.clients.get(&id).filter(|c| c.ready).map(|c| c.dim) else { return };
        for (o, c) in &self.clients {
            if *o != id && c.ready && c.dim == dim {
                c.send(ServerMsg::PlayerAct { id, act });
            }
        }
    }

    fn broadcast_all(&self, msg: ServerMsg, except: Option<u32>) {
        for (id, c) in &self.clients {
            if c.ready && Some(*id) != except {
                c.send(msg.clone());
            }
        }
    }

    /// G26 : des tsubu du genre `name` (voir `particle::NAMES`) en `pos`, pour les joueurs de la dimension active a 32
    /// blocs (ServerLevel.sendParticles) : etincelles des coups, etoiles de l'engrais...
    pub(crate) fn puffs(&self, name: &str, pos: [f64; 3], delta: [f32; 3], speed: f32, count: u16) {
        let Some(kind) = shared::proto::particle::find(name) else { return };
        for c in self.clients.values().filter(|c| c.ready && c.dim == self.dim) {
            if (Vec3::from(c.pos) - c.chez_lui(Vec3::from(pos))).length() <= 32.0 {
                c.send(ServerMsg::Particles { kind, pos, delta, speed, count });
            }
        }
    }

    /// G26 : les couleurs des effets de chacun (joueurs et creatures de la dimension active), envoyees a chaque joueur
    /// quand elles changent (deux fois par seconde), pour qu'il voie tourner les tourbillons des autres.
    fn swirl_tick(&mut self) {
        if self.tick % 10 != 0 {
            return;
        }
        let colors = |e: &shared::effects::Effects| {
            let mut v: Vec<u32> = e.list.iter().filter_map(|x| shared::effects::DEFS.get(x.kind as usize).map(|d| d.color)).collect();
            v.sort_unstable();
            v.dedup();
            v
        };
        let mut now: HashMap<(bool, u32), Vec<u32>> = HashMap::new();
        for (id, c) in &self.clients {
            if c.ready && c.dim == self.dim && !c.dead && !c.effects.list.is_empty() {
                now.insert((false, *id), colors(&c.effects));
            }
        }
        for m in &self.mobs {
            if m.hp > 0.0 && !m.fx.list.is_empty() {
                now.insert((true, m.id), colors(&m.fx));
            }
        }
        let viewers: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == self.dim).map(|(id, _)| *id).collect();
        for cid in viewers {
            let sent = self.swirls_sent.entry(cid).or_default();
            let mut msgs = Vec::new();
            for (k, v) in &now {
                if *k != (false, cid) && sent.get(k) != Some(v) {
                    sent.insert(*k, v.clone());
                    msgs.push(ServerMsg::Swirls { id: k.1, mob: k.0, colors: v.clone() });
                }
            }
            sent.retain(|k, _| {
                let keep = now.contains_key(k);
                if !keep {
                    msgs.push(ServerMsg::Swirls { id: k.1, mob: k.0, colors: Vec::new() });
                }
                keep
            });
            if let Some(c) = self.clients.get(&cid) {
                for m in msgs {
                    c.send(m);
                }
            }
        }
        let clients = &self.clients;
        self.swirls_sent.retain(|cid, _| clients.contains_key(cid));
    }

    /// Sur la Terre, la piece ou se passe ce message : qui en voit une autre le recoit traduit.
    fn piece_du_message(&self, msg: &ServerMsg) -> Option<coutures::Piece> {
        if !shared::terre::globe(self.dim) {
            return None;
        }
        let p = match msg {
            ServerMsg::Sound { pos, .. } => pos.map(|v| v as f64 + 0.5),
            _ => *msg.clone().lieu()?.0,
        };
        Some(shared::planete::globe::piece(p.into()))
    }

    /// Envoie aux joueurs de la dimension active.
    fn broadcast(&self, msg: ServerMsg, except: Option<u32>) {
        self.broadcast_a(msg, |id, _| Some(id) != except);
    }

    /// Aux joueurs de la dimension que choisit `qui`.
    fn broadcast_a(&self, msg: ServerMsg, qui: impl Fn(u32, &Client) -> bool) {
        let gens: Vec<&Client> = self.clients.iter().filter(|(id, c)| c.ready && c.dim == self.dim && qui(**id, c)).map(|(_, c)| c).collect();
        let shared = shared_frame(&msg, gens.iter().filter(|c| c.stream.is_some()).count());
        let ou = self.piece_du_message(&msg);
        for c in gens {
            c.send(match (&shared, c.stream.is_some() && ou.is_none_or(|p| p == c.sa_grille())) {
                (Some(f), true) => f.clone(),
                _ => msg.clone(),
            });
        }
    }

    /// Les distances de vue et de simulation permises a ce joueur : un visiteur d'une partie hebergee est plafonne
    /// (`HOSTED_VIEW`, `HOSTED_SIM`) ; l'hote (le joueur d'une partie solo) va jusqu'a 128 chunks de vue, les autres
    /// (serveur dedie, visiteurs d'une partie solo ouverte) jusqu'a 32 ; tous jusqu'a 32 de simulation.
    fn distance_caps(&self, id: u32) -> (i32, i32) {
        if self.is_host(id) {
            (MAX_VIEW, 32)
        } else if self.hosted.is_some() && !self.local {
            (HOSTED_VIEW, HOSTED_SIM)
        } else {
            (SHARED_VIEW, 32)
        }
    }

    /// Aux joueurs de la dimension qui ont recu le chunk de `pos`.
    fn broadcast_near(&self, msg: ServerMsg, pos: [f64; 3]) {
        let key = (pos[0].floor() as i32 >> 4, pos[2].floor() as i32 >> 4);
        let ou = self.piece_du_message(&msg);
        // Le vehicule qui nous porte, on le suit toujours : un train va parfois plus vite que le terrain n'arrive.
        let porteur = if let ServerMsg::MobPos { id, .. } = &msg { Some(*id) } else { None };
        // Ce lieu, lu dans la grille de chacun : une fois par grille, pas une fois par joueur.
        let mut lus: Vec<(coutures::Piece, (i32, i32))> = Vec::new();
        let gens: Vec<&Client> = self
            .clients
            .values()
            .filter(|c| c.ready && c.dim == self.dim)
            .filter(|c| {
                if porteur.is_some() && c.riding == porteur {
                    return true;
                }
                let g = c.sa_grille();
                if ou.is_none_or(|p| p == g) {
                    return c.sent.contains(&key);
                }
                let deja = lus.iter().find(|l| l.0 == g).map(|l| l.1);
                let k = deja.unwrap_or_else(|| {
                    let p = shared::planete::globe::vers_piece(Vec3::from(pos), g).map_or(Vec3::from(pos), |t| t.pos);
                    let k = (p.x.floor() as i32 >> 4, p.z.floor() as i32 >> 4);
                    lus.push((g, k));
                    k
                });
                c.sent.contains(&k)
            })
            .collect();
        let shared = shared_frame(&msg, gens.iter().filter(|c| c.stream.is_some()).count());
        for c in gens {
            c.send(match (&shared, c.stream.is_some() && ou.is_none_or(|p| p == c.sa_grille())) {
                (Some(f), true) => f.clone(),
                _ => msg.clone(),
            });
        }
    }

    fn info(&self, id: u32, text: &str) {
        if let Some(c) = self.clients.get(&id) {
            c.send(ServerMsg::Info { text: text.to_string() });
        }
    }

    // ---------------------------------------------------------------- objets au sol

    fn spawn_drop(&mut self, pos: Vec3, vel: Vec3, stack: Stack, delay: f64) {
        let id = self.next_drop;
        self.next_drop += 1;
        self.broadcast(ServerMsg::DropSpawn { id, pos: pos.to_array(), vel: vel.to_array(), item: stack.id, art: stack.art }, None);
        self.drops.push(Drop { id, pos, vel, stack, age: 0.0, delay, hp: 5.0 });
    }

    /// Fait tomber une pile a l'emplacement d'un bloc.
    fn drop_at_block(&mut self, p: [i32; 3], stack: Stack) {
        let pos = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.4, p[2] as f64 + 0.5);
        let vel = Vec3::new(self.rng.d() - 0.5, 2.0 + self.rng.d(), self.rng.d() - 0.5) * 1.5;
        // Dix ticks avant de pouvoir le ramasser (ItemEntity : setDefaultPickUpDelay).
        self.spawn_drop(pos, vel, stack, 0.5);
    }

    /// Donne une pile au joueur ; ce qui ne rentre pas tombe a ses pieds.
    fn give(&mut self, id: u32, stack: Stack) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.inv_dirty = true;
        if let Some(left) = add_to(&mut c.inv, stack) {
            let pos = c.eye() - Vec3::Y * 0.4;
            self.spawn_drop(pos, Vec3::ZERO, left, 1.0);
        }
    }

    fn drop_selected(&mut self, id: u32, all: bool) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead {
            return;
        }
        let Some(st) = c.inv[c.sel] else { return };
        let n = if all { st.n } else { 1 };
        c.inv[c.sel] = if st.n > n { Some(Stack { n: st.n - n, ..st }) } else { None };
        c.inv_dirty = true;
        c.kiroku.add(shared::kiroku::DROP, 1);
        c.kiroku.item(st.id, shared::kiroku::DROPPED, n as u32);
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let pos = c.eye() - Vec3::Y * 0.3;
        // Quarante ticks avant qu'on puisse le reprendre (Player.drop).
        self.spawn_drop(pos, dir * 6.0 + Vec3::Y * 1.5, Stack { n, ..st }, 2.0);
    }

    fn tick_drops(&mut self) {
        let dim = self.dim;
        // n° 125 : les joueurs qui peuvent ramasser, en grille (dans l'ordre de `clients`).
        let taker_ids: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && shared::rules::touches(c.mode)).map(|(id, _)| *id).collect();
        let takers = grille::Grille::new(8.0, taker_ids.iter().enumerate().map(|(k, id)| (k, Vec3::from(self.clients[id].pos))));
        let mut removed = Vec::new();
        let mut spilled: Vec<(Vec3, Stack)> = Vec::new();
        let mut drops = std::mem::take(&mut self.drops);
        for d in drops.iter_mut() {
            d.age += DT;
            // Le courant emporte les objets (0,014 bloc par tick a chaque tick, comme Minecraft).
            let flow = shared::physics::fluid_flow(&self.world, d.pos.x.floor() as i32, d.pos.y.floor() as i32, d.pos.z.floor() as i32);
            d.vel += flow * 5.6 * DT;
            // Le courant de la mer aussi, a sa vitesse.
            let mer = self.courant_marin(d.pos);
            if mer != [0.0; 2] {
                d.vel.x += (mer[0] - d.vel.x) * 0.1;
                d.vel.z += (mer[1] - d.vel.z) * 0.1;
            }
            // Les colonnes de bulles portent les objets (Entity.onInsideBubbleColumn : +0,1 par tick jusqu'a 1,8 vers le
            // haut, -0,03 jusqu'a -0,9 vers le bas ; au sommet, sous l'air, onAboveBubbleColumn : +0,06 jusqu'a 0,7, -0,03
            // jusqu'a -0,3) ; la pesanteur d'un objet de Minecraft (0,04 par tick) est un peu plus faible que celle-ci.
            let at = [d.pos.x.floor() as i32, d.pos.y.floor() as i32, d.pos.z.floor() as i32];
            if let Some(up) = self.world.get(at).and_then(|(b, bm)| shared::awa::column(b, bm)) {
                let top = self.world.get([at[0], at[1] + 1, at[2]]).is_some_and(|(b, _)| b == AIR);
                let v = d.vel.y;
                d.vel.y = match (up, top) {
                    (true, false) => (v + 2.0).min(36.0),
                    (true, true) => (v + 1.2).min(14.0),
                    (false, false) => (v - 0.6).max(-18.0),
                    (false, true) => (v - 0.6).max(-6.0),
                } + (22.0 - 16.0) * DT;
            }
            step_drop(&self.world, &mut d.pos, &mut d.vel, DT);
            // Un objet qui touche un cactus est detruit, comme dans Minecraft.
            let in_lava_kama = self.in_kama(d.pos).is_some_and(|(_, km)| chaudron::kama_kind(km) == chaudron::KAMA_LAVA);
            // L'etoile d'Orochi ne disparait jamais (ItemEntity.setExtendedLifetime).
            // Le feu et la lave le consument, sauf le tamahagane.
            if !items::fireproof(d.stack.id) {
                match self.world.get([d.pos.x.floor() as i32, d.pos.y.floor() as i32, d.pos.z.floor() as i32]).map(|x| x.0) {
                    Some(blocks::LAVA) => d.hp -= 4.0,
                    Some(blocks::FIRE | blocks::ONIBI) => d.hp -= 1.0,
                    _ => {}
                }
            }
            let destroyed = d.hp <= 0.0 || (in_lava_kama && !items::fireproof(d.stack.id)) || self.touches_cactus(d.pos - Vec3::Y * 0.125, 0.125, 0.25);
            if (d.age > 300.0 && d.stack.id != items::OROCHI_HOSHI) || d.pos.y < shared::terre::sous_tout(dim, 10.0) || destroyed {
                // Une bourse detruite repand son contenu (BundleItem.onDestroyed).
                if destroyed && shared::kinchaku::is(d.stack.id) {
                    spilled.push((d.pos, d.stack));
                }
                removed.push(d.id);
                continue;
            }
            if d.age < d.delay {
                continue;
            }
            // n° 125 : seuls les joueurs proches (la grille), dans l'ordre ou on les parcourait tous.
            for k in takers.near(d.pos, 1.425) {
                let Some(c) = self.clients.get_mut(&taker_ids[k]) else { continue };
                // La boite du joueur elargie d'un bloc de cote et d'un demi en hauteur touche celle de l'objet
                // (Player.aiStep, touch) : un quart de bloc de cote et de haut.
                let p = Vec3::from(c.pos);
                if (d.pos.x - p.x).abs() < 1.425 && (d.pos.z - p.z).abs() < 1.425 && d.pos.y < p.y + 2.3 && d.pos.y + 0.25 > p.y - 0.5 {
                    match c.add_item(d.stack) {
                        None => {
                            c.inv_dirty = true;
                            c.kiroku.item(d.stack.id, shared::kiroku::PICKED_UP, d.stack.n as u32);
                            removed.push(d.id);
                            break;
                        }
                        Some(left) if left.n < d.stack.n => {
                            c.inv_dirty = true;
                            c.kiroku.item(d.stack.id, shared::kiroku::PICKED_UP, (d.stack.n - left.n) as u32);
                            d.stack = left;
                        }
                        Some(_) => {}
                    }
                }
            }
        }
        // Deux piles pareilles qui se touchent n'en font qu'une, la petite versee dans la grande, tous les deux
        // ticks (ItemEntity.mergeWithNeighbours : un demi-bloc de cote, jusqu'a la pile pleine).
        if self.tick % 2 == 0 {
            // Balayage le long de x : seules les piles a moins de 0,75 en x se comparent (au lieu de toutes les paires).
            let mut order: Vec<usize> = (0..drops.len()).collect();
            order.sort_unstable_by(|&a, &b| drops[a].pos.x.total_cmp(&drops[b].pos.x));
            // Les piles deja parties (ramassees, brulees) ne se fondent plus.
            let early: HashSet<u32> = removed.iter().copied().collect();
            let mut gone: Vec<bool> = drops.iter().map(|d| early.contains(&d.id)).collect();
            for (k, &oi) in order.iter().enumerate() {
                for &oj in &order[k + 1..] {
                    if drops[oj].pos.x - drops[oi].pos.x >= 0.75 {
                        break;
                    }
                    let (i, j) = (oi.min(oj), oi.max(oj));
                    if gone[i] || gone[j] {
                        continue;
                    }
                    let (a, b) = (&drops[i], &drops[j]);
                    let max = items::max_stack(a.stack.id);
                    let near = (a.pos.x - b.pos.x).abs() < 0.75 && (a.pos.z - b.pos.z).abs() < 0.75 && (a.pos.y - b.pos.y).abs() < 0.25;
                    if !near || !items::same(&a.stack, &b.stack) || a.stack.n as u16 + b.stack.n as u16 > max as u16 || a.age > 300.0 || b.age > 300.0 || a.delay.max(b.delay) > 1e9 {
                        continue;
                    }
                    let (big, small) = if b.stack.n > a.stack.n { (j, i) } else { (i, j) };
                    let (n, age, delay) = (drops[small].stack.n, drops[small].age, drops[small].delay);
                    let d = &mut drops[big];
                    d.stack.n += n;
                    d.age = d.age.min(age);
                    d.delay = d.delay.max(delay);
                    gone[small] = true;
                    removed.push(drops[small].id);
                }
            }
        }
        let removed_set: HashSet<u32> = removed.iter().copied().collect();
        drops.retain(|d| !removed_set.contains(&d.id));
        drops.append(&mut self.drops);
        self.drops = drops;
        for id in removed {
            self.broadcast(ServerMsg::DropRemove { id }, None);
        }
        for (pos, st) in spilled {
            self.spill_bag(pos, &st);
        }
    }

    // ---------------------------------------------------------------- blocs

    fn in_reach(&self, id: u32, p: [i32; 3]) -> bool {
        self.clients.get(&id).is_some_and(|c| {
            let center = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            !c.dead && c.eye().distance(c.chez_lui(center)) <= REACH
        })
    }

    /// Fait passer un joueur dans un autre mode de jeu et le lui annonce.
    pub(crate) fn set_mode(&mut self, id: u32, mode: u8) {
        let rules = self.rules;
        let Some(c) = self.clients.get_mut(&id) else { return };
        let was = c.mode;
        c.mode = mode;
        if !rules.may_fly(mode) {
            c.fly = false;
        }
        c.fall_peak = c.pos[1];
        c.moved = true;
        c.stats_dirty = true;
        c.send(ServerMsg::Rules { mode, rules });
        // Un spectateur disparait aux yeux des autres ; il reparait en quittant ce mode.
        if mode == shared::rules::SPECTATOR && was != mode {
            self.close_window(id);
            self.broadcast_all(ServerMsg::PlayerHide { id }, Some(id));
        }
    }

    /// Les regles du monde ont change : on les note dans la sauvegarde et on previent tout le monde.
    fn rules_changed(&mut self) {
        self.rules = self.rules.checked();
        if self.rules.difficulty == shared::rules::PEACEFUL {
            // Paisible : les creatures hostiles deja la s'evanouissent.
            let gone: Vec<u32> = self.mobs.iter().filter(|m| shared::mobs::hostile(m.kind) && m.kind != shared::mobs::WYRM).map(|m| m.id).collect();
            self.mobs.retain(|m| !gone.contains(&m.id));
            for id in gone {
                self.broadcast(ServerMsg::MobRemove { id }, None);
            }
        }
        if let Some(dir) = &self.save_dir {
            let _ = disque::ecrire(&dir.join("regles.txt"), self.rules.to_text().as_bytes());
        }
        let rules = self.rules;
        for c in self.clients.values().filter(|c| c.ready) {
            c.send(ServerMsg::Rules { mode: c.mode, rules });
        }
    }

    fn dig(&mut self, id: u32, pos: [i32; 3]) {
        if !self.in_reach(id, pos) {
            return;
        }
        // G17 : le shirabe-bo ne casse pas, il choisit la propriete suivante.
        if self.shirabe(id, pos, false) {
            return;
        }
        let Some((b, m)) = self.world.get(pos) else { return };
        // Dans l'eau, c'est le kombu qu'on coupe.
        let b = if blocks::is_kelp(b, m) {
            blocks::KOMBU
        } else if blocks::is_amamo(b, m) {
            blocks::AMAMO
        } else if let Some(c) = shared::sango::of(b, m).filter(|c| c.wet) {
            shared::sango::block(c.form, c.color, c.dead)
        } else if shared::umihotaru::of(b, m).is_some() {
            shared::umihotaru::UMIHOTARU
        } else {
            b
        };
        // Une corde coupee sans cisailles fait sonner ses piquets ; coupee, elle se detache.
        if b == blocks::TRIPWIRE && self.clients.get(&id).is_some_and(|c| c.held() != Some(items::SHEARS)) {
            self.trip_hooks(pos);
        }
        if b == blocks::TRIPWIRE {
            self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHIMENAWA_DETACHE);
        }
        // La tama du Ryujin frappee saute ailleurs (DragonEggBlock.attack) ; seul le mode creatif la casse.
        if b == blocks::RYU_TAMA && self.clients.get(&id).is_some_and(|c| c.mode != shared::rules::CREATIVE) {
            self.egg_hop(pos);
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.mode == shared::rules::CREATIVE {
            // Creatif : tout casse d'un coup, sans user l'outil ni rien laisser tomber.
            let now = Instant::now();
            if now.duration_since(c.last_dig).as_secs_f64() < 0.05 {
                return;
            }
            c.last_dig = now;
            if !self.mod_allows("break", id, pos, b) {
                return;
            }
            return self.break_block(pos, false);
        }
        let held = c.held();
        let tool_ench = c.inv[c.sel].map_or(shared::ench::Ench::NONE, |st| st.ench);
        let zk = |a: usize, base: f64| c.attrs.value(a, base);
        let Some(time) = items::break_time_attr(b, m, held, tool_ench.level(shared::ench::EFFICIENCY), zk(shared::zokusei::MINING_EFFICIENCY, 0.0)) else { return };
        let eye = [c.pos[0].floor() as i32, (c.pos[1] + 1.62 * c.scale()).floor() as i32, c.pos[2].floor() as i32];
        let under = self.world.water(eye);
        // Un joueur suspendu (echelle) ou qui vient de sauter mine plus lentement : le client mesure de son
        // cote, la tolerance couvre l'ecart.
        let factor = items::dig_factor_attr(c.effects.dig_factor(), true, under, c.wearing(0, shared::ench::AQUA_AFFINITY) > 0, zk(shared::zokusei::SUBMERGED_MINING_SPEED, 0.2), zk(shared::zokusei::BLOCK_BREAK_SPEED, 1.0));
        let time = time / factor.max(1e-6);
        // Tolerance sur la duree : le client mesure le temps de son cote.
        let now = Instant::now();
        if now.duration_since(c.last_dig).as_secs_f64() < time.max(0.15) * 0.7 {
            return;
        }
        c.last_dig = now;
        if !self.mod_allows("break", id, pos, b) {
            return;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.exhaustion += 0.005 * shared::usa::habits::labeur(&c.armor);
        if time > 0.0 || held == Some(items::SHEARS) {
            // Un outil s'use d'un cran par bloc ; une arme detournee en outil, de deux ; les ciseaux, d'un cran
            // quel que soit le bloc, meme casse d'un coup (ShearsItem.mineBlock).
            let wear = match c.held().and_then(items::tool) {
                Some((items::SWORD, _)) => 2,
                Some(_) => 1,
                None if held == Some(items::SHEARS) => 1,
                None => c.weapon().wear * 2,
            };
            let roll = self.rng.d();
            c.wear(wear, roll);
        }
        let harvest = items::can_harvest_at(b, m, held);
        // Casser un rangement ou de l'or fache les inoshishi-bito alentour, qu'ils le voient ou non (guarded_by_piglins).
        if blocks::is_store(b) || matches!(b, blocks::GOLD_ORE | blocks::GOLD_BLOCK | blocks::RAW_GOLD_BLOCK) || b == shared::ishi::block(shared::ishi::SUMI_DORE) {
            self.hito_anger(id, false);
        }
        self.dig_ench = tool_ench;
        self.dig_tool = held;
        self.digger = Some(id);
        self.break_block(pos, harvest);
        self.stat_item(id, b, shared::kiroku::MINED, 1);
        self.abattre(id, pos, b);
        self.casse_pour_quete(id, b);
        self.percer(id, pos, b, m);
        self.creuser_le_rivage(id, pos, b);
        self.dig_ench = shared::ench::Ench::NONE;
        self.dig_tool = None;
        self.digger = None;
        // Un minerai qui lache sa gemme donne un peu d'experience ; rendu tel quel par le Toucher de soie, non.
        if harvest && tool_ench.level(shared::ench::SILK_TOUCH) == 0 {
            let xp = items::block_xp(b, m, &mut self.rng);
            self.spawn_xp(Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5), xp);
        }
    }

    /// Demande aux mods s'ils laissent le joueur casser ou poser ce bloc. Sur un refus, le joueur
    /// revoit le bloc tel qu'il est reste.
    fn mod_allows(&mut self, event: &str, id: u32, pos: [i32; 3], b: blocks::B) -> bool {
        use mods::Arg::{N, S};
        if self.mod_event(event, Some(id), &[N(pos[0] as f64), N(pos[1] as f64), N(pos[2] as f64), S(mods::block_word(b))]) {
            return true;
        }
        if let (Some(c), Some((b, m))) = (self.clients.get(&id), self.world.get(pos)) {
            c.send(ServerMsg::BlockChange { pos, b, m });
        }
        false
    }

    /// Retire un bloc, fait tomber son butin et ce qui reposait dessus.
    fn break_block(&mut self, pos: [i32; 3], harvest: bool) {
        // Un sac de couchage deroule n'est pas une natte a ramasser.
        let harvest = harvest && !self.sac_ici(pos);
        if self.world.fige() {
            return;
        }
        let Some((b, m)) = self.world.get(pos) else { return };
        if b == AIR {
            return;
        }
        if b == blocks::FIRE {
            self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_FEU_ETEINT);
        }
        self.vibrate_at(pos, shared::sasayaki::DESTROY, self.digger.map(sasayaki::Who::Player));
        // Le kombu coupe laisse son eau.
        if blocks::is_kelp(b, m) {
            return self.cut_kelp(pos, harvest);
        }
        if blocks::is_amamo(b, m) {
            return self.cut_amamo(pos, harvest);
        }
        // Le corail dans l'eau aussi, et les umi-hotaru.
        if shared::sango::is_wet(b, m) || shared::umihotaru::of(b, m).is_some_and(|x| x.1) {
            return self.cut_sango(pos, harvest);
        }
        // Le jūbako tombe avec son contenu (voir `jubako`).
        if shared::jubako::is(b) {
            return self.break_jubako(pos, b, harvest);
        }
        // Le chikuonki casse se tait ; sa rekōdo tombe avec le reste.
        if b == shared::chikuonki::CHIKUONKI {
            self.chikuonki_stop(pos);
        }
        if b == shared::apport::BOITE_MUSIQUE && m & shared::usa::meubles::ALLUME != 0 {
            self.musique_tait(pos);
        }
        let mut loot: Vec<Stack> = Vec::new();
        // Un four casse rend l'experience de ce qu'il a cuit.
        if let Some(xp) = self.world.furnace_xp.remove(&pos) {
            let n = xp.floor() as u32 + (self.rng.d() < xp.fract()) as u32;
            self.spawn_xp(Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5), n);
        }
        if let Some(f) = self.world.furnaces.remove(&pos) {
            loot.extend([f.input, f.fuel, f.output].into_iter().flatten());
        }
        if let Some(ch) = self.world.chests.remove(&pos) {
            // Les verrous de l'artisan ne sont pas des objets.
            loot.extend(ch.into_iter().flatten().filter(|st| st.id != items::LOCKED_SLOT));
        }
        self.world.brewers.remove(&pos);
        // Une ruche cassee libere ses abeilles, furieuses contre qui l'a cassee.
        let mut hive_art = 0;
        if matches!(b, blocks::BEE_NEST | blocks::BEEHIVE) {
            let who = self.digger;
            // L'emaki : un nid emporte au Toucher de soie (silk_touch_nest).
            let silk = who.and_then(|w| self.clients.get(&w)).and_then(|c| c.inv[c.sel]).is_some_and(|st| st.ench.level(shared::ench::SILK_TOUCH) > 0);
            if let Some(w) = who.filter(|_| silk && b == blocks::BEE_NEST) {
                self.emaki_due.push((w, shared::emaki::ev::SILK_NEST));
            }
            // G23 : au Toucher de soie, les abeilles restent dedans, rien ne s'echappe ni ne se fache.
            if silk && harvest {
                hive_art = self.hive_pack(pos, blocks::honey(m));
            } else {
                self.rouse_hive(pos, who);
            }
        }
        if let Some(grid) = self.world.irori.remove(&pos) {
            loot.extend(grid.into_iter().map(|x| x.0));
        }
        // Les motifs d'une banniere, que son objet garde.
        let art = self.world.art(pos);
        let entiere = b != shared::apport::PIECE || self.piece_rendue(pos);
        // Le kanju pose dans l'eau la laisse en partant.
        let wet = b == shared::kanju::KANJU && m & shared::kanju::WET != 0;
        self.world.set(pos, if wet { WATER } else { AIR }, 0);
        if shared::signal::is_rail(b) {
            self.fix_rails_around(pos);
        }
        // Un poussoir et sa tete partent ensemble.
        let d = shared::signal::facing6(m);
        match b {
            blocks::PISTON | blocks::STICKY_PISTON if m & 8 != 0 => {
                let head = shared::signal::add(pos, d);
                if self.world.get(head).is_some_and(|(hb, _)| hb == blocks::PISTON_HEAD) {
                    self.world.set(head, AIR, 0);
                }
            }
            blocks::PISTON_HEAD => {
                let body = shared::signal::add(pos, shared::signal::neg(d));
                if self.world.get(body).is_some_and(|(bb, bm)| matches!(bb, blocks::PISTON | blocks::STICKY_PISTON) && bm & 8 != 0) {
                    self.break_block(body, harvest);
                }
            }
            // Les deux moities d'une porte (ou d'une grande fleur) partent ensemble : la basse seule donne la porte,
            // qu'on ait casse le haut ou le bas ; en creatif (ou sans pouvoir la ramasser), rien ne tombe.
            _ if blocks::shape(b) == blocks::Shape::Door || shared::kusa::double(b) || shared::usa::meubles::double(b) || shared::usa::cultures::double_des(b).is_some() => {
                let upper = m & blocks::DOOR_UPPER != 0;
                let other = [pos[0], pos[1] + if upper { -1 } else { 1 }, pos[2]];
                if self.world.get(other).is_some_and(|(ob, om)| ob == b && (om & blocks::DOOR_UPPER != 0) != upper) {
                    if upper {
                        self.break_block(other, harvest);
                    } else {
                        self.world.set(other, AIR, 0);
                    }
                }
            }
            // Les deux moities d'un futon (ou d'une natte goza) partent ensemble : le chevet seul donne le futon, qu'on
            // ait casse le pied ou le chevet.
            _ if blocks::is_bed(b) && m & blocks::BED_PAIR != 0 => {
                let head = m & blocks::BED_HEAD != 0;
                let other = shared::signal::add(pos, blocks::bed_other(m));
                if self.world.get(other).is_some_and(|(ob, om)| ob == b && om & blocks::BED_PAIR != 0 && (om & blocks::BED_HEAD != 0) != head) {
                    if head {
                        self.world.set(other, AIR, 0);
                    } else {
                        self.break_block(other, harvest);
                    }
                }
            }
            _ => {}
        }
        if harvest && self.game.on(shared::gamerules::BLOCK_DROPS) {
            let mut won = items::drops_by(b, m, &mut self.rng, self.dig_ench, self.dig_tool);
            for st in won.iter_mut().filter(|st| blocks::is_banner(b) && shared::nobori::banner(st.id).is_some()) {
                st.art = art;
            }
            // G23 : la ruche emportee au Toucher de soie garde son miel et ses abeilles.
            for st in won.iter_mut().filter(|st| hive_art != 0 && st.id == b as shared::items::Id) {
                st.art = hive_art;
            }
            // Une piece garde son plan (abimee, elle ne vaut plus rien) ; une batterie, ce qu'elle a deja donne.
            if b == shared::apport::PIECE && !entiere {
                won.clear();
            }
            for st in won.iter_mut().filter(|st| matches!(b, shared::apport::PIECE | blocks::VOLT_BLOCK) && st.id == b as shared::items::Id) {
                st.art = if b == shared::apport::PIECE { shared::science::cle_de(art) } else { art };
            }
            // G49 : la tete de joueur garde son profil.
            for st in won.iter_mut().filter(|st| (b == shared::dokuro::HITO || croisees::numerote(b)) && st.id == b as shared::items::Id) {
                st.art = art;
            }
            // La jarre haniwa eclate sous ce qui la brise, ou tombe entiere avec ses ornements.
            if b == shared::haniwa::HANIWA {
                won = shared::haniwa::drops(art, self.dig_tool, self.dig_ench.level(shared::ench::SILK_TOUCH) > 0);
            }
            self.mineraux_de(pos, b, m, &mut won);
            // S8 : une culture suivie rend ce qu'elle a vraiment fait, et la terre reprend sa paille.
            self.recolte_vivante(pos, b, m, &mut won);
            loot.extend(won);
            loot.extend(self.herbe_suisse(pos, b));
        }
        // La glace cassee sans Toucher de soie laisse de l'eau, si quelque chose la portait.
        if harvest && b == blocks::ICE && m == 0 && self.dig_ench.level(shared::ench::SILK_TOUCH) == 0 {
            self.ice_broken(pos);
        }
        // La pierre a ishi-mushi brisee sans Toucher de soie libere son ver (InfestedBlock.spawnAfterBreak).
        if harvest && shared::mushi::is(b) && self.game.on(shared::gamerules::BLOCK_DROPS) && self.dig_ench.level(shared::ench::SILK_TOUCH) == 0 {
            self.mushi_release(pos);
        }
        for st in loot {
            self.drop_at_block(pos, st);
        }
        // Ce qui tenait dessus tombe (pas ce qui s'accroche ailleurs : un levier au mur, un tsuri-doro pendu).
        let up = [pos[0], pos[1] + 1, pos[2]];
        if self.world.get(up).is_some_and(|(ub, um)| items::needs_support(ub) && items::support_dir(ub, um) == [0, -1, 0]) {
            self.break_block(up, true);
        }
    }

    /// Enfile la piece tenue en main ; celle qui etait portee revient dans la main. Vrai si c'est fait.
    pub(crate) fn don_held(&mut self, id: u32) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(slot) = c.inv[c.sel].and_then(|st| items::wear_slot(st.id)) else { return false };
        std::mem::swap(&mut c.inv[c.sel], &mut c.armor[slot as usize]);
        c.inv_dirty = true;
        true
    }

    /// Clic droit, comme dans Minecraft : la main principale d'abord ; si elle ne fait rien, la main
    /// secondaire essaie a son tour (une lanterne a gauche se pose quand on tient une pioche).
    fn use_item(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) {
        // La main vide sur l'eau : on boit (voir `organisme`).
        if target.is_some_and(|(p, _)| self.in_reach(id, p) && self.boire_a_meme(id, p)) {
            return;
        }
        // G17 : le shirabe-bo change la valeur de la propriete choisie.
        if let Some((pos, _)) = target {
            if self.in_reach(id, pos) && self.shirabe(id, pos, true) {
                return;
            }
        }
        // G18 : le densho apprend ses recettes.
        if self.densho_use(id) {
            return;
        }
        if self.use_hand(id, target) {
            return;
        }
        if self.clients.get(&id).is_some_and(|c| c.offhand.is_some() && !c.dead && c.window == Win::None) {
            self.with_offhand(id, |srv| srv.use_hand(id, target));
        }
    }

    /// Le clic droit avec l'objet de la case tenue. Renvoie faux si rien ne s'est passe.
    /// Le spectateur ouvre la fenetre d'un bloc qui en a une (rangements, distributeurs, entonnoirs, fours, alambic).
    fn spectator_peek(&mut self, id: u32, pos: [i32; 3]) {
        if self.clients.get(&id).is_none_or(|c| c.window != Win::None) {
            return;
        }
        let Some((b, _)) = self.world.get(pos) else { return };
        match b {
            _ if blocks::is_store(b) => self.open_store(id, pos),
            blocks::DROPPER | blocks::DISPENSER | blocks::HOPPER | blocks::ARTISAN => {
                self.fit_container(pos, b);
                self.open_window(id, Win::Chest(pos));
            }
            _ if shared::ro::is_oven(b) => self.open_oven(id, pos),
            blocks::YAKUEN => {
                self.world.chests.entry(pos).or_insert_with(|| vec![None; 5]).resize(5, None);
                self.world.brewers.entry(pos).or_insert((0, 0));
                self.open_window(id, Win::Brewing(pos));
            }
            _ => {}
        }
    }

    fn use_hand(&mut self, id: u32, target: Option<([i32; 3], [i32; 3])>) -> bool {
        if self.clients.get(&id).is_none_or(|c| c.dead || c.window != Win::None) {
            return true;
        }
        // Une piece d'armure en main : le clic droit l'enfile, a moins de viser un bloc qui s'utilise.
        let busy = target.and_then(|(pos, _)| self.world.get(pos)).is_some_and(|(b, _)| {
            use blocks::*;
            shared::apport::machine_de(b) || shared::usa::meubles::siege(b).is_some() || b == shared::apport::FESTIN || matches!(b, CRAFT | FURNACE | SMOKER | TATARA | TARU | ISHIKIRI | KAJIBA | SHODANA | KENDAI | BONSHO | shared::apport::CLOCHE | LEVER | BUTTON | DROPPER | DISPENSER | ARTISAN | HOPPER | NOTE | REPEATER | COMPARATOR | COMPOSTER | ABYSS_PORTAL | ZENITH_PORTAL | GATEWAY | KAMA)
                || is_button(b)
                || b == shared::ezu::EZUDAI
                || shared::woods::is_sign(b)
                || shared::woods::is_shelf(b)
                || opens_by_hand(b)
                || is_chest(b)
                || is_bed(b)
                || shared::copper::form(b) == Some(shared::copper::STATUE)
                || b == RYU_TAMA
                || shared::jubako::is(b)
        });
        // Les mods voient le geste avant le jeu : le bloc vise, puis l'objet tenu. Un refus l'annule.
        if self.mods.is_some() {
            use mods::Arg::{N, S};
            if let Some((pos, _)) = target {
                if let Some((b, _)) = self.world.get(pos).filter(|_| self.in_reach(id, pos)) {
                    if !self.mod_event("interact", Some(id), &[N(pos[0] as f64), N(pos[1] as f64), N(pos[2] as f64), S(mods::block_word(b))]) {
                        return true;
                    }
                }
            }
            if let Some(held) = self.clients.get(&id).and_then(|c| c.held()) {
                if !self.mod_event("use", Some(id), &[S(mods::item_word(held))]) {
                    return true;
                }
            }
            if self.clients.get(&id).is_none_or(|c| c.dead || c.window != Win::None) {
                return true;
            }
        }
        // La tama du Ryujin touchee saute ailleurs (DragonEggBlock.useItemOn).
        if let Some((pos, _)) = target.filter(|(pos, _)| self.in_reach(id, *pos)) {
            if self.egg_hop(pos) {
                return true;
            }
        }
        if !busy && self.geste(id, target) {
            return true;
        }
        // Les montres, la corde, le piolet, le cor (voir `horlogerie`, `cordee`).
        if !busy && (self.montre(id) || self.outil_de_montagne(id, target)) {
            return true;
        }
        if !busy && self.don_held(id) {
            return true;
        }
        // Un ouvrage de l'atelier se pose, a sa vraie taille.
        if !busy && self.clients.get(&id).is_some_and(|c| c.held() == Some(shared::apport::OUVRAGE)) && self.ouvrage_use(id, target) {
            return true;
        }
        // La canne lance ou ramene son flotteur, ou que l'on vise.
        // La fune se pose la ou l'on vise, sur l'eau comme sur un bloc.
        if !busy && self.clients.get(&id).is_some_and(|c| c.held().is_some_and(|h| items::fune_of(h).is_some() || matches!(shared::mobs::vehicle_of_item(h), Some(shared::mobs::CANOE | shared::mobs::CANOE_LAQUE | shared::mobs::LUGE | shared::mobs::BOB | shared::mobs::MONTGOLFIERE | shared::mobs::CHARIOT)))) {
            self.place_boat(id);
            return true;
        }
        // Un livre ecrit s'ouvre, pour y ecrire ou le lire.
        if !busy && self.clients.get(&id).is_some_and(|c| c.held().is_some_and(shared::soshi::is_writing)) && self.book_open(id) {
            return true;
        }
        // Une fusee hanabi part, pousse la robe ; le hidama allume.
        if self.clients.get(&id).is_some_and(|c| c.held() == Some(items::HOIBAN)) && self.hoiban_use(id, target) {
            return true;
        }
        // L'ezu dessine marque une banniere.
        if self.clients.get(&id).is_some_and(|c| c.held() == Some(items::EZU)) && self.ezu_banner(id, target) {
            return true;
        }
        // L'ezu vierge devient une carte.
        if !busy && self.clients.get(&id).is_some_and(|c| c.held() == Some(items::EZU_SHIRO)) && self.ezu_use(id) {
            return true;
        }
        if !busy && self.clients.get(&id).is_some_and(|c| matches!(c.held(), Some(items::HANABI | items::HIDAMA | shared::apport::HANABI_VERT))) && self.hanabi_use(id, target) {
            return true;
        }
        // Le horagai sonne.
        if !busy && self.clients.get(&id).is_some_and(|c| c.held() == Some(items::HORAGAI)) && self.horn_use(id) {
            return true;
        }
        if !busy && self.clients.get(&id).is_some_and(|c| c.held() == Some(items::FISHING_ROD)) {
            self.rod_use(id);
            return true;
        }
        // Le daikon au bout d'un baton emballe le sanglier selle que l'on mene, le reishi le yōgan-gani.
        if !busy && self.clients.get(&id).is_some_and(|c| matches!(c.held(), Some(items::DAIKON_STICK | items::REISHI_STICK))) && self.stick_boost(id) {
            return true;
        }
        if let Some((pos, place)) = target {
            if !self.in_reach(id, pos) {
                return true;
            }
            let Some((b, bm)) = self.world.get(pos) else { return true };
            if !self.clients.get(&id).is_some_and(|c| c.sneaking) && self.sans_pouvoir(id, b) {
                return true;
            }
            // Toucher la blende la fait luire.
            if b == blocks::VOLT_ORE {
                self.light_ore(pos);
            }
            // La palissade : y nouer ses creatures, reprendre celles qui y sont nouees.
            if blocks::shape(b) == blocks::Shape::Fence && self.fence_leash(id, pos) {
                return true;
            }
            if self.cueille(id, pos, place, b, bm) || self.farm_use(id, pos, place, b, bm) {
                return true;
            }
            if b == blocks::KAMA && self.kama_use(id, pos, bm) {
                return true;
            }
            if b == blocks::KAMA && chaudron::kama_kind(bm) == chaudron::KAMA_WATER && self.jubako_wash(id, pos, chaudron::kama_level(bm)) {
                return true;
            }
            if b == blocks::KAMA && chaudron::kama_kind(bm) == chaudron::KAMA_WATER && self.leather_wash(id, pos, chaudron::kama_level(bm)) {
                return true;
            }
            if matches!(b, blocks::BEE_NEST | blocks::BEEHIVE) && self.hive_use(id, pos, bm) {
                return true;
            }
            // De la neige sur la neige : une couche de plus (huit au plus).
            if b == blocks::SNOW_LAYER && bm & 7 < 7 && self.clients.get(&id).is_some_and(|c| c.held() == Some(blocks::SNOW_LAYER as shared::items::Id) && shared::rules::builds(c.mode)) {
                self.world.set(pos, b, bm + 1);
                if let Some(c) = self.clients.get_mut(&id) {
                    if c.mode != shared::rules::CREATIVE {
                        c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    }
                    c.inv_dirty = true;
                }
                return true;
            }
            // Le hake brosse le sable ou le gravier a fouiller (voir `hakkutsu`).
            if shared::hakkutsu::is(b) && self.hakkutsu_brush(id, pos, [place[0] - pos[0], place[1] - pos[1], place[2] - pos[2]]) {
                return true;
            }
            // Les cisailles sculptent la kabocha : un visage tourne vers la face visee (vers le joueur si l'on vise le
            // dessus ou le dessous) et quatre graines qui tombent devant (PumpkinBlock).
            if b == blocks::KABOCHA && self.clients.get(&id).is_some_and(|c| c.held() == Some(items::SHEARS)) {
                self.carve_kabocha(id, pos, place);
                return true;
            }
            // Accroupi, un objet en main, on ne se sert pas du bloc : l'objet agit (cirer une porte ou un tansu
            // d'akagane, poser un bloc contre un coffre), comme le « second usage » de Minecraft.
            let secondary = self.clients.get(&id).is_some_and(|c| c.sneaking && (c.inv[c.sel].is_some() || c.offhand.is_some()));
            match b {
                _ if secondary => {}
                // Une bougie allumee se mouche d'un geste de la main vide (AbstractCandleBlock.useItemOn).
                _ if blocks::is_candle(b) && bm & blocks::CANDLE_LIT != 0 && self.clients.get(&id).is_some_and(|c| c.inv[c.sel].is_none() && shared::rules::builds(c.mode)) => {
                    self.snuff_candle(pos);
                    return true;
                }
                // Le tōrō de rappel : la braise le charge ; charge, il garde le point de reapparition a Yomi, et
                // explose ailleurs (voir `tamashii`).
                shared::tamashii::ANCHOR if self.anchor_use(id, pos, bm) => return true,
                // La statue de karakuri : une autre pose, ou la hache qui la ranime (voir `mobs::karakuri`).
                _ if shared::copper::form(b) == Some(shared::copper::STATUE) && self.statue_use(id, pos, b, bm) => return true,
                _ if blocks::is_button(b) => {
                    self.press_button(pos, bm);
                    return true;
                }
                // Un panneau : la teinture, l'encre ou la cire que l'on tient, sinon on l'ecrit.
                _ if shared::woods::is_sign(b) && self.sign_use(id, pos, b, bm) => return true,
                // Un tana : la place visee s'echange avec la main, ou, charge, sa rangee avec la barre d'objets.
                _ if shared::woods::is_shelf(b) && self.shelf_use(id, pos, b, bm) => return true,
                // Un shodana : un livre dans la case visee, ou le livre de la case visee rendu.
                blocks::SHODANA if self.shodana_use(id, pos, bm) => return true,
                // Un kendai : le livre tenu s'y pose, ou son livre s'ouvre.
                blocks::KENDAI if self.kendai_use(id, pos, bm) => return true,
                // Un daiza vide : l'Œil de Ryūjin tenu s'y loge (voir `ryujin_me`).
                shared::jingu::DAIZA if self.daiza_use(id, pos, bm) => return true,
                shared::shiren::HOKO if self.vault_use(id, pos, bm) => return true,
                // Un hachi : la plante tenue y va, ou la sienne revient (voir `hachi`).
                shared::hachi::HACHI if self.hachi_use(id, pos, bm) => return true,
                // Un chikuonki : la rekōdo tenue y va, ou la sienne saute (voir `chikuonki`).
                _ if b == shared::chikuonki::CHIKUONKI && self.chikuonki_use(id, pos) => return true,
                // Une jarre haniwa : l'objet tenu y entre, ou elle tressaille de refus (voir `haniwa`).
                shared::haniwa::HANIWA if self.haniwa_use(id, pos) => return true,
                // Un kagami-mochi : une part mangee, une bougie piquee, mouchee (voir `kagami`).
                _ if shared::kagami::is(b) && self.kagami_use(id, pos, b, bm) => return true,
                // Un akari, un akari en main, en creatif : un cran de lumiere de plus (voir `kekkai`).
                shared::kekkai::AKARI if self.akari_use(id, pos, bm) => return true,
                // Un hinagata, en creatif : son ecran (voir `hinagata`).
                shared::hinagata::HINAGATA if self.hinagata_use(id, pos) => return true,
                // G17 : un bloc de commande, en createur : son ecran.
                x if shared::meirei::is(x) && self.meirei_use(id, pos) => return true,
                // Un kumiki, en creatif : son ecran (voir `kumiki`).
                shared::kumiki::KUMIKI if self.kumiki_use(id, pos) => return true,
                // Un kensa ou un shiken, en creatif : son ecran (voir `kensa`).
                _ if shared::kensa::is(b) && self.kensa_use(id, pos, b) => return true,
                // Le bonsho sonne, frappe la ou il le faut (BellBlock.isProperHit) ; ailleurs, rien.
                _ if shared::bonsho::est(b) && place != pos => {
                    let n = [place[0] - pos[0], place[1] - pos[1], place[2] - pos[2]];
                    if shared::bonsho::proper_hit(bm, n, self.clients.get(&id).map_or(0.5, |c| c.hit[1])) {
                        self.ring_bell_from(pos, Some(n));
                        self.sonner_le_pont(id, pos);
                        self.stat(id, shared::kiroku::BELL_RING, 1);
                        return true;
                    }
                }
                // Un bloc plein ou un neko assis sur un coffre l'empeche de s'ouvrir.
                _ if blocks::is_chest(b) && self.store_blocked(pos) => return true,
                // Un bloc devant son couvercle empeche le jūbako de s'ouvrir.
                _ if shared::jubako::is(b) && self.jubako_blocked(pos, bm) => return true,
                // Les tansu (doubles ou non) et le taru.
                _ if blocks::is_store(b) => {
                    self.open_store(id, pos);
                    return true;
                }
                // L'atelier s'ouvre ; une piece se tourne, ou son rotor (voir `science`).
                _ if shared::ateliers::machine(b).is_some() => {
                    self.ouvrir_machine(id, pos);
                    return true;
                }
                shared::apport::PIECE if self.piece_use(id, pos, [place[0] - pos[0], place[1] - pos[1], place[2] - pos[2]]) => return true,
                // Tambour : chaque clic monte la note d'un demi-ton (25 notes), et la joue.
                blocks::NOTE => {
                    let nm = (bm & 32) | ((bm & 31) + 1) % 25;
                    self.world.set(pos, b, nm);
                    self.drum(pos, nm);
                    self.stat(id, shared::kiroku::PLAY_NOTEBLOCK, 1);
                    return true;
                }
                _ if shared::signal::is_rail(b) && self.place_cart(id, pos) => return true,
                blocks::DROPPER | blocks::DISPENSER | blocks::HOPPER | blocks::ARTISAN => {
                    self.fit_container(pos, b);
                    self.open_window(id, Win::Chest(pos));
                    return true;
                }
                CRAFT => {
                    self.open_window(id, Win::Table);
                    return true;
                }
                blocks::ENCHANT_TABLE => {
                    self.open_window(id, Win::Enchant(pos));
                    return true;
                }
                blocks::ANVIL => {
                    self.open_window(id, Win::Anvil(pos));
                    return true;
                }
                blocks::TOISHI => {
                    self.open_window(id, Win::Grindstone(pos));
                    return true;
                }
                blocks::LOOM => {
                    self.open_window(id, Win::Loom(pos));
                    return true;
                }
                blocks::ISHIKIRI => {
                    self.open_window(id, Win::Ishikiri(pos));
                    return true;
                }
                // Le shinbitsu ne s'ouvre pas sous un bloc plein (EnderChestBlock.useWithoutItem).
                shared::shinbitsu::SHINBITSU => {
                    if !self.world.get([pos[0], pos[1] + 1, pos[2]]).is_some_and(|(b, _)| shared::signal::conductor(b)) {
                        self.open_window(id, Win::Shinbitsu(pos));
                    }
                    return true;
                }
                shared::toro::TORO => {
                    self.open_window(id, Win::Toro(pos));
                    self.toro_state(id, pos);
                    return true;
                }
                blocks::KAJIBA => {
                    self.open_window(id, Win::Kajiba(pos));
                    return true;
                }
                shared::ezu::EZUDAI => {
                    self.open_window(id, Win::Ezudai(pos));
                    return true;
                }
                blocks::YAKUEN => {
                    self.world.chests.entry(pos).or_insert_with(|| vec![None; 5]).resize(5, None);
                    self.world.brewers.entry(pos).or_insert((0, 0));
                    self.open_window(id, Win::Brewing(pos));
                    return true;
                }
                blocks::TATARA => {
                    self.refaire_tatara(id, pos);
                    return true;
                }
                _ if b == FURNACE || shared::apport::machine_de(b) => {
                    self.open_oven(id, pos);
                    return true;
                }
                shared::apport::ASCENSEUR if self.prendre_l_ascenseur(id, pos) => return true,
                shared::apport::BOITE_SECRET if self.boite_use(id, pos) => return true,
                _ if shared::apport::meuble_de(b) && self.meuble_use(id, pos, b) => return true,
                _ if shared::apport::poste_de(b) && self.poste_use(id, pos, b) => return true,
                _ if blocks::is_bed(b) => {
                    self.sleep(id, pos);
                    return true;
                }
                blocks::ABYSS_PORTAL => {
                    self.travel(id, if self.dim == YOMI { JAPON } else { YOMI });
                    return true;
                }
                blocks::ZENITH_PORTAL => {
                    // G21 : la premiere sortie de Takamagahara deroule le generique de fin.
                    if self.dim == TAKAMA {
                        if let Some(c) = self.clients.get_mut(&id).filter(|c| !c.credits) {
                            c.credits = true;
                            c.send(ServerMsg::Credits);
                        }
                    }
                    self.travel(id, if self.dim == TAKAMA { JAPON } else { TAKAMA });
                    return true;
                }
                blocks::GATEWAY => {
                    self.use_gateway(id);
                    return true;
                }
                blocks::LEVER => {
                    self.sound(pos, shared::proto::sound::LEVER, 0);
                    self.world.set(pos, b, bm ^ 1);
                    let freq = if bm & 1 == 0 { shared::sasayaki::OPEN } else { shared::sasayaki::CLOSE };
                    self.vibrate_at(pos, freq, Some(sasayaki::Who::Player(id)));
                    return true;
                }
                // Le kido s'ouvre a la main, en s'eloignant de qui le pousse.
                _ if blocks::shape(b) == blocks::Shape::Gate => {
                    self.toggle_gate(id, pos, b, bm);
                    return true;
                }
                // Portes et trappes de bois ou d'akagane s'ouvrent a la main ; celles de fer attendent le ki.
                _ if blocks::opens_by_hand(b) => {
                    self.toggle_door(pos, b, bm);
                    self.ouvrir_aux_masques(id, pos);
                    return true;
                }
                _ => {}
            }
            if self.use_tool(id, pos, place) {
                return true;
            }
            if self.aider_le_chantier(id, place) {
                return true;
            }
            let held = self.clients.get(&id).and_then(|c| c.held());
            if self.place(id, pos, place) {
                if let Some(h) = held {
                    self.stat_item(id, h, shared::kiroku::USED, 1);
                    self.plante_pour_quete(id, h as blocks::B);
                    self.pont_avance(id, place);
                }
                self.vibrate_at(place, shared::sasayaki::PLACE, Some(sasayaki::Who::Player(id)));
                return true;
            }
        }
        // Manger : le client l'annonce sans viser de bloc, apres 1,6 s de clic droit tenu.
        // L'Œil de Ryūjin, ailleurs que dans un daiza vide : il s'envole vers le sanctuaire.
        if self.clients.get(&id).and_then(|c| c.held()) == Some(shared::jingu::RYUJIN_ME) && self.throw_eye(id) {
            return true;
        }
        let ate = target.is_none() && (self.eat(id) || self.drink(id) || self.bottle_breath(id));
        if let Some(at) = self.clients.get(&id).filter(|_| ate).map(|c| Vec3::from(c.pos)) {
            self.vibrate(at, shared::sasayaki::EAT, Some(sasayaki::Who::Player(id)));
        }
        ate
    }

    /// Franchit un portail vers la dimension `to`.
    fn travel(&mut self, id: u32, to: Terre) {
        // La regle entree_dans_yomi ferme les torii.
        if to == YOMI && !self.game.on(shared::gamerules::ALLOW_ENTERING_YOMI) {
            return;
        }
        // La Terre : on y nait en terre temperee.
        if shared::terre::globe(to) {
            self.close_window(id);
            if let Err(e) = self.naitre_sur_terre(id) {
                self.info(id, &e);
            }
            return;
        }
        let from = self.dim;
        self.close_window(id);
        let Some(c) = self.clients.get(&id) else { return };
        // Rentrer de Takamagahara : pres de son futon, ou du point d'apparition, s'ils sont dans ce monde-la.
        let home = c.home.filter(|_| c.home_dim == to).or(Some(self.spawn).filter(|_| self.naissance == to)).unwrap_or_default();
        let p = c.pos;
        self.enter(to);
        if self.dim != to {
            return;
        }
        let (px, pz) = (p[0].floor() as i32, p[2].floor() as i32);
        let (x, z) = match (from, to) {
            (_, TAKAMA) => (0, 12),
            (TAKAMA, _) => (home[0].floor() as i32, home[2].floor() as i32),
            // Un pas dans Yomi en vaut huit a la surface.
            _ => {
                let (a, b) = (shared::terre::echelle(from), shared::terre::echelle(to));
                ((px * a).div_euclid(b), (pz * a).div_euclid(b))
            }
        };
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.world.ensure(((x >> 4) + dx, (z >> 4) + dz));
            }
        }
        // Takamagahara de la generation 2 : on arrive sur la plate-forme d'obsidienne de cinq sur cinq, en (100, 49, 0),
        // degagee de trois cases d'air (ServerPlayer.createEndPlatform).
        if to == TAKAMA && self.world.graine().deep() {
            for dz in -2..=2 {
                for dx in -2..=2 {
                    self.world.ensure(((100 + dx) >> 4, dz >> 4));
                    self.world.set([100 + dx, 48, dz], blocks::OBSIDIAN, 0);
                    for dy in 1..=3 {
                        self.world.set([100 + dx, 48 + dy, dz], AIR, 0);
                    }
                }
            }
            self.move_to_dim(id, to, [100.5, 49.05, 0.5]);
            return;
        }
        // Entre la surface et Yomi, on ressort par le torii le plus proche, ou par un torii neuf.
        if to == YOMI || from == YOMI {
            let pos = self.arrive_torii(x, z);
            self.move_to_dim(id, to, pos);
            if let Some(c) = self.clients.get_mut(&id) {
                c.veil_t = -1.0;
            }
            return;
        }
        // La mini-planete : on arrive au milieu de la face du haut.
        if shared::terre::planete(to) {
            use shared::planete::mini;
            let (x, z) = (2 * mini::PAS + mini::COTE / 2, mini::COTE / 2);
            let y = self.dessus(x, z).map_or(mini::MER + 2, |d| d.0);
            self.move_to_dim(id, to, [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5]);
            return;
        }
        let (x, z) = self.terre_ferme(x, z);
        let y = self.dessus(x, z).map_or(80, |d| d.0);
        self.move_to_dim(id, to, [x as f64 + 0.5, y as f64 + 0.05, z as f64 + 0.5]);
    }

    /// Le dessus d'une colonne ou se poser : sa hauteur, et si c'est de l'eau (ou de la lave).
    fn dessus(&mut self, x: i32, z: i32) -> Option<(i32, bool)> {
        (1..self.world.haut(x, z)).rev().find_map(|y| {
            let (b, m) = self.world.get([x, y, z])?;
            let fluide = blocks::shape(b) == blocks::Shape::Fluid;
            (fluide || blocks::solid(b, m)).then_some((y + 1, fluide))
        })
    }

    /// La colonne au sec la plus proche de (x, z), a seize blocs au plus ; (x, z) s'il n'y a que de l'eau.
    fn terre_ferme(&mut self, x: i32, z: i32) -> (i32, i32) {
        if self.dessus(x, z).is_none_or(|d| !d.1) {
            return (x, z);
        }
        let mut autour: Vec<(i32, i32)> = (-16..=16).flat_map(|dx| (-16..=16).map(move |dz| (dx, dz))).collect();
        autour.sort_by_key(|(dx, dz)| dx * dx + dz * dz);
        autour.into_iter().map(|(dx, dz)| (x + dx, z + dz)).find(|&(a, b)| self.dessus(a, b).is_some_and(|d| !d.1)).unwrap_or((x, z))
    }

    /// Hauteur ou poser un voyageur dans la dimension active.
    fn arrival_y(&mut self, x: i32, z: i32) -> i32 {
        let air = |w: &World, y: i32| w.get([x, y, z]).is_some_and(|(b, _)| b == AIR);
        if self.dim == YOMI {
            let spot = (34..108).find(|&y| {
                air(&self.world, y) && air(&self.world, y + 1) && self.world.get([x, y - 1, z]).is_some_and(|(b, m)| blocks::solid(b, m))
            });
            if let Some(y) = spot {
                return y;
            }
            // Rien de libre : on creuse une petite salle.
            for dy in -1..=2 {
                for dz in -1..=1 {
                    for dx in -1..=2 {
                        let b = if dy < 0 { blocks::ABYSS_ROCK } else { AIR };
                        self.world.set([x + dx, 64 + dy, z + dz], b, 0);
                    }
                }
            }
            return 64;
        }
        (1..self.world.haut(x, z))
            .rev()
            .find(|&y| self.world.get([x, y, z]).is_some_and(|(b, m)| blocks::solid(b, m)))
            .map(|y| y + 1)
            .unwrap_or(80)
    }

    /// Renvoie a un joueur tout ce qui l'entoure, sans le deplacer : son client vient de changer
    /// d'origine d'affichage et a tout oublie.
    fn resync(&mut self, id: u32) {
        let Some(dim) = self.clients.get(&id).map(|c| c.dim) else { return };
        self.enter(dim);
        let mut msgs: Vec<ServerMsg> = self
            .drops
            .iter()
            .map(|d| ServerMsg::DropSpawn { id: d.id, pos: d.pos.to_array(), vel: d.vel.to_array(), item: d.stack.id, art: d.stack.art })
            .collect();
        msgs.extend(self.mob_msgs());
        msgs.extend(self.orb_msgs());
        msgs.extend(self.cloud_msgs());
        for c in self.clients.values_mut().filter(|c| c.dim == dim) {
            c.moved = true;
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.sent.clear();
        c.cubes.clear();
        c.toits.clear();
        c.sphere = None;
        c.forget_far();
        self.world.science.engins.iter_mut().for_each(|v| v.oublier(id));
        c.fenetre = shared::cube::fenetre(self.world.cubique && !shared::terre::planete(dim), c.pos[1]);
        c.send(ServerMsg::Dimension { dim, pos: c.pos });
        c.send(ServerMsg::Courroies { list: self.world.science.courroies.clone() });
        for m in msgs {
            c.send(m);
        }
    }

    /// Place le joueur dans la dimension active (deja rendue courante) et lui envoie son contenu.
    fn move_to_dim(&mut self, id: u32, to: Terre, pos: [f64; 3]) {
        self.broadcast_all(ServerMsg::PlayerHide { id }, Some(id));
        let mut msgs: Vec<ServerMsg> = self
            .drops
            .iter()
            .map(|d| ServerMsg::DropSpawn { id: d.id, pos: d.pos.to_array(), vel: d.vel.to_array(), item: d.stack.id, art: d.stack.art })
            .collect();
        msgs.extend(self.mob_msgs());
        msgs.extend(self.orb_msgs());
        msgs.extend(self.cloud_msgs());
        for c in self.clients.values_mut().filter(|c| c.dim == to) {
            c.moved = true;
        }
        if let Some(p) = self.clients.get(&id).filter(|c| c.dim == shared::terre::GLOBE && to != c.dim).map(|c| c.pos) {
            if let Some(qui) = self.compte_de(id) {
                self.vie.adieux.insert(qui, p);
            }
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.dim = to;
        c.pos = pos;
        c.prev = pos;
        c.fall_peak = pos[1];
        c.on_ground = true;
        c.air = 10.0;
        c.sent.clear();
        c.cubes.clear();
        c.toits.clear();
        c.sphere = None;
        c.forget_far();
        c.moved = true;
        c.stats_dirty = true;
        c.fenetre = shared::cube::fenetre(self.world.cubique && !shared::terre::planete(to), pos[1]);
        c.send(ServerMsg::Dimension { dim: to, pos });
        c.send(ServerMsg::Time { time: self.time, day: self.day });
        c.send(self.weather.msg());
        c.send(ServerMsg::Boss { hp: None, kind: 0 });
        c.send(ServerMsg::Courroies { list: self.world.science.courroies.clone() });
        self.world.science.engins.iter_mut().for_each(|v| v.oublier(id));
        for m in msgs {
            c.send(m);
        }
        self.send_border(id);
        self.emaki_enter(id, to);
    }

    /// Dormir : fixe le point de reapparition et, la nuit, passe au matin.
    fn sleep(&mut self, id: u32, bed: [i32; 3]) {
        // Une moitie de futon sans l'autre ne sert a rien.
        let Some((head, foot)) = self.bed_halves(bed) else { return };
        // Hors de la surface, nul repos (la regle des lits de chaque monde) : le futon explose, la natte goza se
        // defait sans bruit.
        if !shared::terre::lits(self.dim) {
            let goza = self.world.get(head).is_some_and(|(b, _)| b == blocks::GOZA);
            self.world.set(head, AIR, 0);
            self.world.set(foot, AIR, 0);
            if goza {
                self.sound(head, shared::proto::sound::BLOC, shared::proto::sound::BLOC_GOZA_QUITTEE);
            }
            if !goza {
                // Comme le lit de Minecraft ailleurs qu'en surface : puissance 5, avec le feu.
                self.explode_with(Vec3::new(head[0] as f64 + 0.5, head[1] as f64 + 0.5, head[2] as f64 + 0.5), 5.0, true);
            }
            return;
        }
        self.lie_down(id, head);
    }

    /// Houe et seaux. Renvoie vrai si l'objet tenu a servi.
    fn use_tool(&mut self, id: u32, pos: [i32; 3], place: [i32; 3]) -> bool {
        if self.work_copper(id, pos) || self.strip_log(id, pos) {
            return true;
        }
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        let Some((b, m)) = self.world.get(pos) else { return false };
        let up = [pos[0], pos[1] + 1, pos[2]];
        let mut wear = false;
        let new_item = match st.id {
            // La pelle eteint le foyer irori allume (ShovelItem.useOn).
            _ if matches!(items::tool(st.id), Some((items::SHOVEL, _))) && shared::tamashii::is_irori(b) && m & 1 == 1 => {
                self.douse_irori(pos);
                wear = true;
                st.id
            }
            // G7 : la pelle trace un chemin de terre battue sur l'herbe ou la terre, sous de l'air, par une autre face
            // que le dessous (ShovelItem.useOn).
            _ if matches!(items::tool(st.id), Some((items::SHOVEL, _))) && shared::tsuika::flattens(b) && place[1] >= pos[1] && self.world.get(up).is_some_and(|(a, _)| a == AIR) => {
                self.world.set(pos, shared::tsuika::MICHI, 0);
                wear = true;
                st.id
            }
            _ if matches!(items::tool(st.id), Some((items::HOE, _))) => {
                // S8 : la houe sur une terre labouree ou un champ en dit l'etat, et n'use rien.
                if self.vrai_vivant() && (b == blocks::FARMLAND || crate::terroir::culture_de(b).is_some()) {
                    for ligne in self.fiche_du_champ(if b == blocks::FARMLAND { pos } else { [pos[0], pos[1] - 1, pos[2]] }) {
                        self.tell(id, &ligne, shared::proto::chat::INFO);
                    }
                    return true;
                }
                // La terre nebari redevient terre et lache ses racines higene, sans demander d'air dessus
                // (HoeItem.TILLABLES).
                if b == blocks::NE_TSUCHI {
                    self.world.set(pos, blocks::DIRT, 0);
                    self.drop_at_block(place, Stack::new(blocks::HIGENE as items::Id, 1));
                } else {
                    let free = self.world.get(up).is_some_and(|(a, _)| a == AIR);
                    if !matches!(b, blocks::GRASS | blocks::DIRT | blocks::ARETSUCHI | shared::tsuika::MICHI) || !free {
                        return false;
                    }
                    // La terre aretsuchi redevient de la terre ; l'herbe et la terre se labourent.
                    self.world.set(pos, if b == blocks::ARETSUCHI { blocks::DIRT } else { blocks::FARMLAND }, 0);
                }
                wear = true;
                st.id
            }
            items::TOKKURI => return self.fill_tokkuri(id, b),
            items::REISEKI => return self.place_crystal(id, pos),
            // Le yoroi-kake se pose sur la face visee (voir `mobs::yoroikake`).
            shared::yoroikake::YOROI_KAKE => return self.place_yoroi(id, pos, place),
            x if shared::zabuton::is(x) => return self.place_zabuton(id, pos, place),
            // Un ema d'invocation : sa creature parait (voir `ema`).
            _ if shared::ema::kind_of(st.id).is_some() => return self.ema_use(id, pos, place, shared::ema::kind_of(st.id).unwrap_or(0)),
            // Une fiole d'eau versee sur la terre, par-dessus ou par un cote, la change en boue et rend le tokkuri vide
            // (PotionItem.useOn).
            items::POTION if place[1] >= pos[1] && shared::hirugi::to_mud(b) && shared::potion::of(&st) == Some(shared::potion::WATER) => {
                self.world.set(pos, blocks::DORO, 0);
                items::TOKKURI
            }
            // La neige poudreuse se prend au seau (PowderSnowBlock.pickupBlock).
            items::BUCKET if b == shared::kori::KONAYUKI => {
                self.world.set(pos, AIR, 0);
                shared::kori::KONAYUKI_BUCKET
            }
            // Le seau de konayuki la repose (SolidBucketItem), sur la case visee si elle se remplace, sinon devant.
            shared::kori::KONAYUKI_BUCKET => {
                let cell = if items::replaceable(b) { pos } else { place };
                if !self.world.get(cell).is_some_and(|(cb, _)| items::replaceable(cb)) {
                    return false;
                }
                self.world.set(cell, shared::kori::KONAYUKI, 0);
                items::BUCKET
            }
            _ if shared::portail::ouvre(st.id).is_some() => return self.sceller(id, pos, place),
            // Le seau vide reprend l'eau gardee dans un bloc (BucketPickup) ; le seau d'eau en gorge un bloc qui peut
            // la garder (LiquidBlockContainer), et y eteint l'irori ou les bougies ; a Yomi, elle s'evapore avant.
            items::BUCKET if self.world.wet(pos) => {
                self.world.set_wet(pos, false);
                self.sound(pos, shared::proto::sound::SPLASH, 0);
                items::WATER_BUCKET
            }
            items::WATER_BUCKET if !shared::terre::chaud(self.dim) && !self.world.wet(pos) && shared::mizu::holds(b, m) => {
                self.waterlog(pos);
                items::BUCKET
            }
            items::BUCKET => {
                if !matches!(b, WATER | LAVA) || m != 0 {
                    return false;
                }
                if self.fer_liquide(pos) {
                    self.info(id, "Le fer du noyau fondrait le seau");
                    return false;
                }
                self.world.set(pos, AIR, 0);
                if b == WATER {
                    items::WATER_BUCKET
                } else {
                    items::LAVA_BUCKET
                }
            }
            items::LIGHTER => {
                if self.light_candle(pos) {
                    // Une bougie eteinte s'allume, avant tout feu (FlintAndSteelItem.useOn).
                } else if b == blocks::EXPLOSIVE && m == 0 {
                    self.prime(pos, 4.0);
                } else if !(b == blocks::OBSIDIAN && self.light_torii(place)) && !self.ignite(place) {
                    // Le briquet allume aussi un torii d'obsidienne, par l'interieur du cadre, et sinon un feu
                    // sur la face visee.
                    return false;
                }
                wear = true;
                st.id
            }
            // Un seau d'io-mochi : le gros relache, avec son bloc (voir `iomochi`).
            items::IO_MOCHI_BUCKET => {
                let cell = if items::replaceable(b) { pos } else { place };
                if !self.world.get(cell).is_some_and(|(cb, _)| items::replaceable(cb)) {
                    return false;
                }
                self.release_io(st, cell);
                items::BUCKET
            }
            // Un seau ou nage un poisson : son eau, puis le poisson relache (MobBucketItem).
            x if items::fish_bucket(x).is_some() => {
                let cell = if items::replaceable(b) { pos } else { place };
                let dist: i32 = (0..3).map(|a| (cell[a] - pos[a]).abs()).sum();
                if dist > 1 || !self.world.get(cell).is_some_and(|(cb, cm)| items::replaceable(cb) && !blocks::is_kelp(cb, cm)) {
                    return false;
                }
                if shared::terre::chaud(self.dim) {
                    self.info(id, "L'eau s'evapore dans un sifflement");
                } else {
                    self.world.set(cell, WATER, 0);
                }
                self.release_fish(st, cell);
                items::BUCKET
            }
            items::WATER_BUCKET | items::LAVA_BUCKET => {
                let cell = if items::replaceable(b) { pos } else { place };
                let dist: i32 = (0..3).map(|a| (cell[a] - pos[a]).abs()).sum();
                if dist > 1 || !self.world.get(cell).is_some_and(|(cb, cm)| items::replaceable(cb) && !blocks::is_kelp(cb, cm)) {
                    return false;
                }
                if st.id == items::WATER_BUCKET && shared::terre::chaud(self.dim) {
                    // A Yomi, l'eau s'evapore avant de toucher le sol.
                    self.info(id, "L'eau s'evapore dans un sifflement");
                } else {
                    self.world.set(cell, if st.id == items::WATER_BUCKET { WATER } else { LAVA }, 0);
                }
                items::BUCKET
            }
            _ => return false,
        };
        if let Some(c) = self.clients.get_mut(&id) {
            if c.mode == shared::rules::CREATIVE {
                // En creatif, l'objet tenu ne change pas ; un seau rempli s'ajoute au sac s'il n'y est pas.
                if st.id == items::BUCKET && new_item != st.id && items::count(&c.inv, new_item) == 0 {
                    let _ = items::add_to(&mut c.inv, Stack::new(new_item, 1));
                    c.inv_dirty = true;
                }
                return true;
            }
            let mut held = Stack { id: new_item, ..st };
            if new_item != st.id {
                held.dur = items::max_dur(new_item);
                held.art = 0;
            }
            if wear {
                held.dur = held.dur.saturating_sub(1);
            }
            c.inv[c.sel] = (!wear || held.dur > 0).then_some(held);
            c.inv_dirty = true;
        }
        true
    }

    /// Pose le bloc tenu. Renvoie vrai si un bloc a ete pose.
    fn place(&mut self, id: u32, pos: [i32; 3], place: [i32; 3]) -> bool {
        // En aventure, on ne pose que contre un bloc que l'objet tenu nomme (can_place_on, G11).
        let adventure_ok = self.clients.get(&id).filter(|c| c.mode == shared::rules::ADVENTURE).and_then(|c| c.inv[c.sel]).and_then(|st| self.rights_of(&st)).is_some_and(|r| self.world.get(pos).is_some_and(|(b, _)| r.places_on(b)));
        if (!self.clients.get(&id).is_some_and(|c| shared::rules::builds(c.mode)) && !adventure_ok) || !self.may_build(id, place) {
            return false;
        }
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        let Some(nb) = items::place_block(st.id) else { return false };
        let Some((target, tm)) = self.world.get(pos) else { return false };
        // L'ashiba pose sur un ashiba va au bout de sa colonne, ou, vise par-dessus, au bout de sa rangee dans le
        // sens du regard ; accroupi, contre la face visee (voir `shared::ashiba::extend`).
        let (pos, place) = if nb == shared::ashiba::ASHIBA && target == shared::ashiba::ASHIBA && !self.clients.get(&id).is_some_and(|c| c.sneaking) {
            let (sx, sz) = self.clients.get(&id).map_or((0.0, 1.0), |c| (c.yaw.sin(), c.yaw.cos()));
            let facing = if sx.abs() > sz.abs() { [sx.signum() as i32, 0, 0] } else { [0, 0, sz.signum() as i32] };
            let top = place == [pos[0], pos[1] + 1, pos[2]];
            let d = if top { facing } else { [0, 1, 0] };
            match shared::ashiba::extend(|q| self.world.get(q).unwrap_or((blocks::STONE, 0)), pos, top, facing, H as i32) {
                Some(q) => ([q[0] - d[0], q[1] - d[1], q[2] - d[2]], q),
                None => return false,
            }
        } else {
            (pos, place)
        };
        // La case annoncee touche le bloc vise (ou l'est) : sinon un client pourrait completer un demi-bloc ou une
        // bougie n'importe ou, a travers les murs et hors de portee.
        if (0..3).map(|a| (place[a] - pos[a]).abs()).sum::<i32>() > 1 {
            return false;
        }
        // Un demi-bloc pose sur son pareil, par la face libre, le complete en bloc plein ; de meme dans la case
        // voisine, si elle tient deja un demi-bloc pareil (SlabBlock.canBeReplaced).
        let face = [place[0] - pos[0], place[1] - pos[1], place[2] - pos[2]];
        let half = |b: blocks::B, m: u8| b == nb && blocks::shape(b) == blocks::Shape::Slab && m & 3 < 2;
        let merge = if half(target, tm) && ((tm & 3 == 0 && face == [0, 1, 0]) || (tm & 3 == 1 && face == [0, -1, 0])) {
            Some(pos)
        } else if !items::replaceable(target) && !half(target, tm) && self.world.get(place).is_some_and(|(b, m)| half(b, m)) {
            Some(place)
        } else {
            None
        };
        // Des petales de sakura poses sur leurs pareils qui en ont moins de quatre : un de plus
        // (FlowerBedBlock.canBeReplaced) ; de meme une bougie sur ses pareilles (CandleBlock.canBeReplaced), qui
        // restent allumees si elles l'etaient.
        // Les umi-hotaru aussi, dans l'eau ou non (SeaPickleBlock.canBeReplaced).
        let bed = |b: blocks::B, m: u8| {
            (b == nb && ((blocks::segmented(b) && shared::flowers::petal_count(m) < 4) || (blocks::is_candle(b) && blocks::candle_count(m) < 4) || (b == blocks::UMIGAME_TAMAGO && shared::umigame::eggs(m) < 4)))
                || (nb == shared::umihotaru::UMIHOTARU && shared::umihotaru::of(b, m).is_some_and(|(n, _)| n < 4))
        };
        let bed_at = if bed(target, tm) { Some((pos, target, tm)) } else { self.world.get(place).filter(|(b, m)| !items::replaceable(target) && bed(*b, *m)).map(|(b, m)| (place, b, m)) };
        if let Some((at, bb, m)) = bed_at {
            if !self.mod_allows("place", id, at, nb) || !self.world.set(at, bb, m + 1) {
                return false;
            }
            if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
                c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                c.inv_dirty = true;
            }
            return true;
        }
        if let Some(at) = merge {
            if !self.mod_allows("place", id, at, nb) || !self.world.set(at, nb, 2) {
                return false;
            }
            if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
                c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                c.inv_dirty = true;
            }
            return true;
        }
        // Une liane visee avec une liane s'y ajoute tant qu'il lui reste une face (VineBlock.canBeReplaced).
        let full_vine = target == blocks::TSUTA && nb == blocks::TSUTA && !shared::tsuta::room(tm);
        // Un lichen vise avec un lichen s'y ajoute tant qu'il lui reste une face (MultifaceBlock.canBeReplaced).
        let full_vine = full_vine || (matches!(target, blocks::HOTARU | blocks::URUSHI_KAI | shared::goke::SUJI) && nb == target && tm & shared::hotaru::ALL == shared::hotaru::ALL);
        // Une litiere pleine visee avec une litiere ne se remplace pas : la nouvelle va a cote (canBeReplaced).
        let full_vine = full_vine || (target == blocks::OCHIBA && nb == blocks::OCHIBA);
        // Les plantes que l'eau porte (kombu, amamo, corail) ne se remplacent pas.
        let cell = if items::replaceable(target) && !full_vine && !blocks::sea_plant(target, tm) { pos } else { place };
        let dist: i32 = (0..3).map(|a| (cell[a] - pos[a]).abs()).sum();
        if dist > 1 {
            return false;
        }
        let Some((cur, _)) = self.world.get(cell) else { return false };
        // Orientation : la face visee pour ce qui s'accroche, le regard du joueur pour le reste.
        let normal = if cell == pos { [0, 1, 0] } else { [cell[0] - pos[0], cell[1] - pos[1], cell[2] - pos[2]] };
        // G105 : le kakejiku et les tokonoma s'accrochent en entites (voir `kakeru`).
        if shared::kakeru::of_item(st.id).is_some() && nb as items::Id == st.id {
            return cell != pos && self.hang_place(id, st, cell, normal);
        }
        let look = self.clients.get(&id).map(|c| [c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos()]).unwrap_or([0.0, 0.0, 1.0]);
        let back = [-look[0], -look[1], -look[2]];
        let attach = shared::signal::attach_index(shared::signal::neg(normal));
        // Le point vise, dans la case ou le bloc se pose (de 0 a 1 ; hors de la case sur la face cliquee).
        let hit = self.clients.get(&id).map_or([0.5; 3], |c| c.hit);
        let click: [f64; 3] = std::array::from_fn(|a| (pos[a] - cell[a]) as f64 + hit[a]);
        // Contre un cote, au-dessus du milieu de la face : en haut, comme sous un plafond.
        let upper = normal == [0, -1, 0] || (normal[1] == 0 && click[1] > 0.5);
        let powered = |p: [i32; 3]| {
            let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
            self.world.science.sous_tension.contains(&p) || shared::signal::powered(&get, p) > 0
        };
        // La banniere nobori : debout sur le bloc du dessous ou accrochee a un mur, selon ce que le regard suit le
        // mieux (StandingAndWallBlockItem.getPlacementState) ; elle garde les motifs de son objet.
        let banner = if blocks::is_banner(nb) {
            let yaw = self.clients.get(&id).map_or(0.0, |c| c.yaw);
            match self.banner_state(cell, (cell != pos).then_some(normal), look, yaw, nb) {
                Some(state) => Some(state),
                None => return false,
            }
        } else {
            None
        };
        // Le kanban et l'ema : debout ou plaque, pendu ou a sa potence, selon le regard et ce qui peut le porter.
        let sign = if shared::woods::is_sign(nb) {
            let (yaw, sneaking) = self.clients.get(&id).map_or((0.0, false), |c| (c.yaw, c.sneaking));
            match self.sign_state(cell, (cell != pos).then_some(normal), look, yaw, sneaking, nb) {
                Some(state) => Some(state),
                None => return false,
            }
        } else {
            None
        };
        let nb = banner.or(sign).map_or(nb, |s| s.0);
        let meta = match nb {
            // L'akari pose eclaire de 15.
            shared::kekkai::AKARI => shared::kekkai::PLACED,
            // Le hinagata ne se pose qu'en creatif (GameMasterBlockItem), en mode Charger.
            shared::hinagata::HINAGATA if !self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) => return false,
            shared::hinagata::HINAGATA => shared::hinagata::LOAD,
            // G17 : les blocs de commande, en createur ; tournes vers qui les pose (CommandBlock.getStateForPlacement).
            x if shared::meirei::is(x) && !self.meirei_allowed(id) => return false,
            x if shared::meirei::is(x) => shared::meirei::meta(shared::signal::index6(back), false),
            // Le kumiki aussi, tourne vers la face cliquee, son haut vers le joueur.
            shared::kumiki::KUMIKI if !self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) => return false,
            shared::kumiki::KUMIKI => shared::kumiki::placed(normal, look),
            // Le kensa (en mode Depart) et le shiken aussi.
            b if shared::kensa::is(b) && !self.clients.get(&id).is_some_and(|c| c.mode == shared::rules::CREATIVE) => return false,
            b if shared::kensa::is(b) => 0,
            _ if banner.is_some() => banner.map_or(0, |s| s.1),
            _ if sign.is_some() => sign.map_or(0, |s| s.1),
            // Le tana tourne sa facade vers qui le pose.
            _ if shared::woods::is_shelf(nb) => shared::signal::index4(back),
            // Le shodana aussi.
            blocks::SHODANA => shared::shodana::meta(shared::signal::index4(back) as usize, 0),
            blocks::KENDAI => shared::kendai::meta(shared::signal::index4(back) as usize, false, false),
            // La jarre haniwa tourne sa face vers qui la pose.
            shared::haniwa::HANIWA => shared::signal::index4(back),
            // Le hoshi-momen aussi (DriedGhastBlock.getStateForPlacement).
            shared::momen::HOSHI_MOMEN => shared::momen::meta(shared::signal::index4(back), 0),
            // Le daiza regarde qui le pose (EndPortalFrameBlock : l'oppose du regard).
            shared::jingu::DAIZA => shared::jingu::meta(shared::signal::index4(back), false),
            shared::shiren::HOKO => shared::shiren::vault_meta(shared::signal::index4(back), false, 0),
            // Le bonsho : sur un sol, sous un plafond, contre un ou entre deux murs (BellBlock.getStateForPlacement).
            b if shared::bonsho::est(b) => {
                let l = shared::signal::DIRS4[shared::signal::index4(look) as usize];
                let sturdy = |d: [i32; 3]| self.world.get(shared::signal::add(cell, d)).is_some_and(|(b, _)| blocks::opaque(b));
                match shared::bonsho::placement(if cell == pos { [0, 1, 0] } else { normal }, l, sturdy) {
                    Some(m) => m,
                    None => return false,
                }
            }
            // Une lanterne ne tient pas au plafond ; contre un mur, elle s'y accroche (WallTorchBlock).
            blocks::SIGTORCH if attach == 5 => return false,
            // Contre un mur, une torche demande une face pleine ; au sol, un appui en son milieu suffit (palissade...).
            blocks::TORCH | blocks::COPPER_TORCH | blocks::SIGTORCH | shared::tamashii::TORCH
                if attach != 0 && !self.world.get(shared::signal::add(cell, shared::signal::neg(normal))).is_some_and(|(s, _)| blocks::opaque(s) || shared::dyes::is_glass(s)) =>
            {
                return false
            }
            blocks::SIGTORCH => attach << 1,
            // Le plus d'une batterie part devant ; celui d'un panneau aussi. Une piece se tourne comme le regard.
            blocks::VOLT_BLOCK => shared::signal::index6(look),
            blocks::SUNDIAL => shared::signal::index4(look),
            shared::apport::PIECE => {
                let art = self.clients.get(&id).and_then(|c| c.inv[c.sel]).map_or(0, |s| s.art);
                match self.plans.get(&shared::science::cle_de(art)) {
                    Some(a) => shared::science::meta(&a.plan),
                    None => return false,
                }
            }
            // Le foyer irori se pose allume, sauf dans l'eau (CampfireBlock.getStateForPlacement).
            b if shared::tamashii::is_irori(b) => (self.world.get(cell).map_or(AIR, |x| x.0) != WATER) as u8,
            blocks::TORCH | blocks::COPPER_TORCH | shared::tamashii::TORCH if attach == 5 => return false,
            blocks::TORCH | blocks::COPPER_TORCH | shared::tamashii::TORCH => attach << 1,
            blocks::LEVER => attach << 1,
            // La meule : au sol ou au plafond tournee comme le joueur, au mur la roue loin du mur (GrindstoneBlock).
            blocks::TOISHI => match attach {
                0 => shared::signal::index4(look),
                5 => 2 << 2 | shared::signal::index4(look),
                _ => 1 << 2 | shared::signal::index4([normal[0] as f64, 0.0, normal[2] as f64]),
            },
            // Un sceau, de pierre ou de bois, se colle au sol, au mur ou au plafond.
            _ if blocks::is_button(nb) => attach << 1,
            // Un piquet de shimenawa ne se plante que dans un mur.
            blocks::HOOK if attach == 0 || attach == 5 => return false,
            blocks::HOOK => attach << 1,
            // L'echelle de corde ne pend qu'a un mur.
            blocks::ROPE_LADDER if attach == 0 || attach == 5 => return false,
            blocks::ROPE_LADDER => attach << 1,
            // Un bloc de champignon geant montre sa chair face a ses pareils.
            b if shared::kinoko::is_block(b) => shared::kinoko::joined(|q| self.world.get(q).map_or(AIR, |x| x.0), cell, b, 0),
            // La cabosse de kakao se pose contre le flanc d'un tronc de kusu, tournee vers lui, au premier age
            // (CocoaBlock.getStateForPlacement).
            blocks::KAKAO if cell == pos || normal[1] != 0 || !shared::kakao::holds(target) => return false,
            blocks::KAKAO => shared::kakao::meta(shared::signal::index4([-normal[0] as f64, 0.0, -normal[2] as f64]), 0),
            // Le saru-no-koshikake se colle au flanc plein qu'on vise, tourne vers lui, petit.
            blocks::SARU if cell == pos => return false,
            blocks::SARU => match shared::saru::placement((target, tm), normal) {
                Some(m) => m,
                None => return false,
            },
            // Le tapis de haigoke monte contre les murs qu'il touche (MossyCarpetBlock.getStateForPlacement).
            // Le tansu regarde le joueur et se joint a un tansu seul voisin (ChestBlock.getStateForPlacement) ; le taru
            // regarde vers lui, de face, d'en haut ou d'en bas (BarrelBlock).
            b if blocks::is_chest(b) => {
                let sneaking = self.clients.get(&id).is_some_and(|c| c.sneaking);
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                let n = if cell != pos { normal } else { [0, 1, 0] };
                shared::kura::placement(b, cell, shared::signal::index4(back) as usize, n, sneaking, &get)
            }
            blocks::TARU => shared::signal::index6(back),
            // Le shinbitsu regarde le joueur (EnderChestBlock.getStateForPlacement).
            shared::shinbitsu::SHINBITSU => shared::kura::meta(shared::signal::index4(back) as usize, shared::kura::SINGLE),
            // Le jūbako s'ouvre vers la face ou on le pose (ShulkerBoxBlock.getStateForPlacement).
            b if shared::jubako::is(b) => shared::jubako::meta(shared::signal::index6(normal.map(|v| v as f64)), false),
            blocks::ISHIKIRI => shared::signal::index4(back),
            // Un meuble se tourne vers celui qui le pose ; l'horloge, l'epouvantail, le derrick veulent deux cases libres.
            b if shared::usa::meubles::double(b) && !self.world.get([cell[0], cell[1] + 1, cell[2]]).is_some_and(|(a, _)| items::replaceable(a)) => return false,
            b if shared::apport::genre(b) == Some(shared::apport::Genre::Meuble) => shared::signal::index4(back),
            // Les fours regardent le joueur (AbstractFurnaceBlock.getStateForPlacement).
            b if shared::ro::is_oven(b) => shared::ro::meta(shared::signal::index4(back) as usize, false),
            // Le muret prend ses cotes hauts et son poteau du bloc du dessus (WallBlock.getStateForPlacement).
            b if shared::ishi::is_wall(b) => {
                let (a, am) = self.world.get([cell[0], cell[1] + 1, cell[2]]).unwrap_or((AIR, 0));
                shared::ishi::wall_meta(a, am)
            }
            blocks::HAIGOKE_SHIKI => {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                shared::haigoke::updated(&get, cell, nb, 0, true)
            }
            // La pendante : son bout, sauf si une autre pend deja dessous (HangingMossBlock.updateShape).
            blocks::HAIGOKE_TARE => (self.world.get([cell[0], cell[1] - 1, cell[2]]).map(|x| x.0) != Some(blocks::HAIGOKE_TARE)) as u8,
            // Le bout d'une liane hozuki prend un age au hasard (GrowingPlantHeadBlock.getStateForPlacement).
            blocks::HOZUKI => self.rng.range(0, blocks::HOZUKI_AGE_MAX as i32) as u8,
            // La liane : la premiere face qui tient dans l'ordre du regard, ajoutee a celle deja la.
            // Le lichen : la premiere face qui tient dans l'ordre du regard, ajoutee a celle deja la.
            // L'ashiba prend sa distance ; trop loin de tout appui, il ne se pose pas.
            shared::ashiba::ASHIBA => {
                let m = shared::ashiba::state(|q| self.world.get(q).unwrap_or((AIR, 0)), cell);
                if shared::ashiba::distance_of(m) >= shared::ashiba::FAR {
                    return false;
                }
                m
            }
            blocks::HOTARU | blocks::URUSHI_KAI | shared::goke::SUJI => {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                match shared::hotaru::placement_of(&get, cell, look, nb) {
                    Some(m) => m,
                    None => return false,
                }
            }
            // La glycine celeste ne se pose que la ou elle tient ; la tige se relie a ses voisines.
            blocks::WISTERIA | shared::glycine::BUD => {
                let get = |q: [i32; 3]| self.world.get(q).map_or(blocks::STONE, |x| x.0);
                let ok = if nb == blocks::WISTERIA { shared::glycine::stem_survives(get, cell) } else { shared::glycine::bud_survives(get, cell) };
                if !ok {
                    return false;
                }
                if nb == blocks::WISTERIA {
                    shared::glycine::connections(get, cell)
                } else {
                    0
                }
            }
            b if shared::apport::liane_de(b) => {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                match shared::usa::plantes::faces_du_kuzu(&get, cell) {
                    0 => return false,
                    m => m,
                }
            }
            blocks::TSUTA => {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                match shared::tsuta::placement(&get, cell, look) {
                    Some(m) => m,
                    None => return false,
                }
            }
            // Sous un plafond, ou contre le haut d'un cote, le demi-bloc et la marche se posent en haut, renverses.
            b if blocks::shape(b) == blocks::Shape::Slab => upper as u8,
            b if blocks::shape(b) == blocks::Shape::Stairs => shared::signal::index4(look) | if upper { 4 } else { 0 },
            // Le fuki : deux cases libres, tourne vers celui qui le pose (SmallDripleafBlock.getStateForPlacement).
            blocks::FUKI => {
                if !self.world.get([cell[0], cell[1] + 1, cell[2]]).is_some_and(|(a, _)| items::replaceable(a)) {
                    return false;
                }
                shared::signal::index4([-look[0], -look[1], -look[2]])
            }
            // L'akita-buki regarde celui qui le pose (BigDripleafBlock.getStateForPlacement).
            blocks::AKITABUKI => shared::signal::index4([-look[0], -look[1], -look[2]]),
            // La grande fleur : deux cases libres (DoublePlantBlock.getStateForPlacement).
            b if shared::kusa::double(b) => {
                if !self.world.get([cell[0], cell[1] + 1, cell[2]]).is_some_and(|(a, _)| items::replaceable(a)) {
                    return false;
                }
                0
            }
            // Les petales et la litiere se tournent comme le joueur.
            b if blocks::segmented(b) => shared::signal::index4(look) << 2,
            // Le futon et la natte goza : le pied dans la case visee, le chevet dans la suivante, dans le sens du
            // regard ; il faut que cette case soit libre (AbstractBedBlock.getStateForPlacement).
            b if blocks::is_bed(b) => {
                let f = shared::signal::index4(look);
                let head = shared::signal::add(cell, shared::signal::DIRS4[f as usize]);
                if !self.world.get(head).is_some_and(|(a, _)| items::replaceable(a)) {
                    return false;
                }
                blocks::bed_meta(f, false)
            }
            // La porte : deux cases libres et un dessus plein dessous ; elle regarde ou regarde le joueur, sa
            // charniere se met du cote du mur ; ouverte d'emblee si le ki la touche (DoorBlock).
            b if blocks::shape(b) == blocks::Shape::Door => {
                let above = [cell[0], cell[1] + 1, cell[2]];
                if !self.world.get(above).is_some_and(|(a, _)| items::replaceable(a)) {
                    return false;
                }
                if !self.world.get([cell[0], cell[1] - 1, cell[2]]).is_some_and(|(u, um)| blocks::sturdy_up(u, um)) {
                    return false;
                }
                let f = shared::signal::index4(look);
                let right = self.door_hinge(cell, shared::signal::DIRS4[f as usize], click);
                let on = powered(cell) || powered(above);
                f << blocks::DOOR_FACING | if right { blocks::DOOR_HINGE } else { 0 } | if on { blocks::DOOR_OPEN | blocks::DOOR_POWERED } else { 0 }
            }
            // La trappe : contre un cote, elle s'y adosse, en haut ou en bas selon le point vise ; sur un dessus ou
            // un dessous, elle se tourne vers le joueur, en bas sur un sol, en haut sous un plafond (TrapDoorBlock).
            b if blocks::shape(b) == blocks::Shape::Trapdoor => {
                let (f, top) = if cell != pos && normal[1] == 0 {
                    (shared::signal::index4([normal[0] as f64, 0.0, normal[2] as f64]), click[1] > 0.5)
                } else {
                    (shared::signal::index4(back), normal != [0, 1, 0])
                };
                let on = powered(cell);
                f << blocks::DOOR_FACING | if top { blocks::DOOR_HINGE } else { 0 } | if on { blocks::DOOR_OPEN | blocks::DOOR_POWERED } else { 0 }
            }
            // Le kido se tourne comme le joueur ; ouvert d'emblee si le ki le touche (FenceGateBlock).
            b if blocks::shape(b) == blocks::Shape::Gate => {
                let on = powered(cell);
                shared::signal::index4(look) << blocks::DOOR_FACING | if on { blocks::DOOR_OPEN | blocks::DOOR_POWERED } else { 0 }
            }
            blocks::TATAMI => (shared::signal::index4(look) >= 2) as u8,
            // La tremie se deverse vers le bloc vise, jamais vers le haut.
            blocks::HOPPER => {
                let a = shared::signal::neg(normal);
                if a[1] != 0 {
                    3
                } else {
                    shared::signal::index6([a[0] as f64, 0.0, a[2] as f64])
                }
            }
            blocks::REPEATER | blocks::COMPARATOR => shared::signal::index4(look),
            blocks::PISTON | blocks::STICKY_PISTON | blocks::DROPPER | blocks::DISPENSER | blocks::ARTISAN => shared::signal::index6(back),
            // Le daruma regarde qui le pose.
            blocks::OBSERVER => shared::signal::index6(back),
            // L'entree d'une ruche regarde le joueur.
            blocks::BEE_NEST | blocks::BEEHIVE => shared::signal::index4(back),
            // La chaine suit l'axe de la face visee ; le hiraishin s'y adosse et pointe vers le joueur.
            // Le tronc prolonge la face visee : debout sur un sol ou sous un plafond, couche contre un cote
            // (RotatedPillarBlock.getStateForPlacement).
            b if shared::woods::is_pillar(b) || b == blocks::DORO_NE || b == blocks::WARA || shared::ishi::is_pillar(b) || shared::tsuika::is_froglight(b) || b == blocks::BASALT => shared::woods::axis_meta(normal),
            // Le shakujo celeste pointe vers la face visee ; sur le bout d'un shakujo tourne de meme, a l'inverse.
            shared::shakujo::SHAKUJO => {
                let behind = self.world.get(shared::signal::add(cell, shared::signal::neg(normal))).filter(|(b, _)| *b == shared::shakujo::SHAKUJO).map(|x| x.1);
                shared::shakujo::meta(normal, behind)
            }
            // Le coeur de kodama se pose comme une buche ; il dort ou s'eveille s'il est entre deux buches de yanagi.
            blocks::KODAMA => {
                let m = shared::woods::axis_meta(normal);
                let get = |q: [i32; 3]| self.world.get(q).map_or(AIR, |x| x.0);
                shared::kodama::with_state(m, shared::kodama::wanted(shared::kodama::rooted(&get, cell, m), shared::kodama::night(self.time)))
            }
            b if blocks::is_chain(b) => match normal {
                [_, 0, 0] => 1,
                [0, 0, _] => 2,
                _ => 0,
            },
            b if shared::copper::is_rod(b) => attach << 1,
            // Les pousses de suishō et le cristal pointent hors de la face visee (AmethystClusterBlock.getStateForPlacement).
            b if shared::suisho::is_crystal(b) => shared::suisho::facing(normal),
            // La tokonoma regarde hors de la face visee (HangingEntityItem.useOn).
            b if shared::tokonoma::is(b) => shared::tokonoma::meta(normal, 0),
            // La concretion pend si l'on regarde en haut et qu'elle le peut, sinon elle se dresse, et l'inverse ; son
            // epaisseur d'apres ses voisines, soudee a une pointe opposee sauf en se baissant
            // (PointedDripstoneBlock.getStateForPlacement).
            blocks::STALACTITE | shared::kanketsu::TOGE => {
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                let first = look[1] > 0.0;
                let down = [first, !first].into_iter().find(|d| shared::shonyu::holds(*d, get([cell[0], cell[1] + if *d { 1 } else { -1 }, cell[2]]))).unwrap_or(first);
                let sneak = self.clients.get(&id).is_some_and(|c| c.sneaking);
                shared::shonyu::meta(down, shared::shonyu::thickness_at(cell, down, !sneak, get))
            }
            // Le kanju pose dans une source d'eau la garde (ConduitBlock.getStateForPlacement).
            shared::kanju::KANJU => (self.world.get(cell) == Some((WATER, 0))) as u8 * shared::kanju::WET,
            // L'eventail de corail s'accroche au mur vise.
            b if shared::sango::is(b) => Server::sango_meta(b, normal),
            // Le crane regarde le joueur au sol, ou s'adosse au cote vise (WitherSkullBlock, RotationSegment).
            b if shared::dokuro::is(b) => {
                if normal[1] == 0 {
                    shared::dokuro::wall_meta(shared::signal::index4([normal[0] as f64, 0.0, normal[2] as f64]))
                } else {
                    shared::dokuro::floor_meta(back)
                }
            }
            // La kabocha sculptee regarde le joueur.
            blocks::CARVED_KABOCHA | blocks::KABOCHA_LANTERN => shared::signal::index4(back),
            // Le mimi-goke accorde prend son ki du cote de qui le pose.
            shared::sasayaki::MIMI_CHOSEI => shared::sasayaki::meta(0, shared::sasayaki::IDLE, shared::signal::index4(back) as usize),
            // Le carreau d'Arita aussi : son motif se tourne vers celui qui le pose (GlazedTerracottaBlock).
            b if shared::dyes::glazed_color(b).is_some() => shared::signal::index4(back),
            // La statue de karakuri aussi, dans la pose qu'elle avait (gardee par l'objet).
            b if shared::copper::form(b) == Some(shared::copper::STATUE) => shared::signal::index4(back) | ((st.dur & 3) as u8) << 2,
            // Le tsuri-doro pend si l'on regarde en haut et qu'il le peut, sinon il se pose ; et l'inverse.
            b if blocks::is_lantern(b) => {
                let holds = |hang: bool| {
                    let d = if hang { [0, 1, 0] } else { [0, -1, 0] };
                    self.world.get(shared::signal::add(cell, d)).is_some_and(|(s, _)| items::support_ok(b, s))
                };
                let first = look[1] > 0.0;
                match [first, !first].into_iter().find(|h| holds(*h)) {
                    Some(hang) => hang as u8,
                    None => return false,
                }
            }
            _ => 0,
        };
        let (below, below_meta) = self.world.get(shared::signal::add(cell, items::support_dir(nb, meta))).unwrap_or((AIR, 0));
        // Le bambou (BambooStalkBlock.getStateForPlacement) : sur un bambou, une tige de plus, epaisse si celle du
        // dessous l'est ; sur sa pousse, une tige fine ; en terre, une pousse.
        let (nb, meta) = match nb {
            blocks::BAMBOO if below == blocks::BAMBOO => (nb, below_meta & blocks::BAMBOO_THICK),
            blocks::BAMBOO if below == blocks::TAKENOKO => (nb, 0),
            blocks::BAMBOO => (blocks::TAKENOKO, 0),
            // Au-dessus d'une liane hozuki, la liane plutot que son bout (GrowingPlantBlock.getStateForPlacement).
            blocks::HOZUKI if self.world.get([cell[0], cell[1] - 1, cell[2]]).is_some_and(|x| blocks::is_hozuki(x.0)) => (blocks::HOZUKI_PLANT, 0),
            _ => (nb, meta),
        };
        if !items::replaceable(cur) || nb != shared::apport::SAGUARO && !items::support_ok_at(nb, below, below_meta) {
            return false;
        }
        // Le kombu se pose dans une source d'eau : l'eau garde la plante, d'un age tire au hasard (0 a 24) ;
        // l'amamo aussi, petit.
        if nb == blocks::KOMBU || nb == blocks::AMAMO {
            let ok = if nb == blocks::KOMBU { self.kelp_ok(cell) } else { self.amamo_ok(cell, blocks::AMAMO_SHORT) };
            if self.world.get(cell) != Some((WATER, 0)) || !ok {
                return false;
            }
            let meta = if nb == blocks::KOMBU { blocks::KELP + self.rng.range(0, 25) as u8 } else { blocks::AMAMO_SHORT };
            self.world.set(cell, WATER, meta);
            if let Some(c) = self.clients.get_mut(&id) {
                if c.mode != shared::rules::CREATIVE {
                    c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                }
                c.inv_dirty = true;
            }
            return true;
        }
        // Une umi-hotaru posee dans une source d'eau : l'eau la porte, et elle luit.
        if nb == shared::umihotaru::UMIHOTARU && self.world.get(cell) == Some((WATER, 0)) {
            let (wb, wm) = shared::umihotaru::place(1, true);
            if !self.mod_allows("place", id, cell, nb) || !self.world.set(cell, wb, wm) {
                return false;
            }
            if let Some(c) = self.clients.get_mut(&id) {
                if c.mode != shared::rules::CREATIVE {
                    c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                }
                c.inv_dirty = true;
            }
            return true;
        }
        // Le corail et l'eventail poses dans une source d'eau : l'eau les porte.
        if self.world.get(cell) == Some((WATER, 0)) && shared::sango::of(nb, meta).is_some_and(|c| c.form != shared::sango::Form::Block) {
            if !self.place_wet_sango(cell, nb, meta) {
                return false;
            }
            if let Some(c) = self.clients.get_mut(&id) {
                if c.mode != shared::rules::CREATIVE {
                    c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                }
                c.inv_dirty = true;
            }
            return true;
        }
        // Cactus, satokibi et champignons ne se posent que la ou ils tiendraient.
        if (matches!(nb, blocks::CACTUS | blocks::SATOKIBI | blocks::SHIITAKE | blocks::BENITENGU) || nb == shared::apport::SAGUARO) && self.plant_holds(cell, nb) == Some(false) {
            return false;
        }
        if blocks::solid(nb, meta) {
            // Pas de bloc dans un joueur : sa forme exacte (une trappe, une porte, un demi-bloc), sinon le cube.
            let near = |dx: i32, dz: i32| self.world.get([cell[0] + dx, cell[1], cell[2] + dz]).unwrap_or((AIR, 0));
            let mut shape = blocks::boxes_in(nb, meta, true, near);
            if shape.is_empty() {
                shape.push([0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
            }
            let o = cell.map(|v| v as f64);
            let blocked = self.clients.values().any(|c| {
                let p = c.pos;
                c.ready
                    && !c.dead
                    && c.dim == self.dim
                    && shape.iter().any(|x| {
                        p[0] + 0.3 > o[0] + x[0] as f64
                            && p[0] - 0.3 < o[0] + x[3] as f64
                            && p[1] + 1.8 > o[1] + x[1] as f64
                            && p[1] < o[1] + x[4] as f64
                            && p[2] + 0.3 > o[2] + x[2] as f64
                            && p[2] - 0.3 < o[2] + x[5] as f64
                    })
            });
            if blocked {
                return false;
            }
        }
        // Une terre trop froide, trop chaude ou trop seche : la graine reste en main, et la raison se dit.
        if self.clients.get(&id).is_some_and(|c| c.mode != shared::rules::CREATIVE) {
            if let Some(dit) = self.terre_refuse(cell, nb) {
                self.tell(id, dit, shared::proto::chat::INFO);
                return false;
            }
        }
        if !self.mod_allows("place", id, cell, nb) {
            return false;
        }
        // La poudre de shikkui posee dans l'eau, ou contre elle, durcit aussitot (ConcretePowderBlock.getStateForPlacement).
        let nb = match shared::dyes::powder_color(nb) {
            Some(c) if cur == WATER || self.powder_wet(cell) => shared::dyes::concrete(c),
            _ => nb,
        };
        // Le chemin de terre battue se pose en terre sous un bloc plein (DirtPathBlock.getStateForPlacement).
        let nb = if nb == shared::tsuika::MICHI && self.world.get([cell[0], cell[1] + 1, cell[2]]).is_some_and(|(a, am)| path_crushed_by(a, am)) { blocks::DIRT } else { nb };
        // Pose dans une source d'eau, un bloc qui peut la garder s'en gorge (voir `shared::mizu`).
        let source = self.world.get(cell) == Some((WATER, 0));
        // La corde de shimenawa tendue entre deux piquets, ou un piquet pose : elle s'attache.
        if matches!(nb, blocks::TRIPWIRE | blocks::HOOK) {
            self.sound(cell, shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHIMENAWA_ATTACHE);
        }
        if !self.world.set(cell, nb, meta) {
            return false;
        }
        // S8 : une graine semee part de la vraie terre, sous elle.
        if self.vrai_vivant() {
            if let Some(culture) = crate::terroir::culture_de(nb) {
                self.semer_champ([cell[0], cell[1] - 1, cell[2]], culture);
            }
        }
        // Un bloc plein pose sur le chemin le refait terre (DirtPathBlock.updateShape).
        let under = [cell[0], cell[1] - 1, cell[2]];
        if path_crushed_by(nb, meta) && self.world.get(under).is_some_and(|(u, _)| u == shared::tsuika::MICHI) {
            self.world.set(under, blocks::DIRT, 0);
        }
        if source {
            self.world.set_wet(cell, true);
        }
        if banner.is_some() {
            self.world.set_art(cell, st.art);
        }
        // Les jumeaux gardent le numero de leur paire.
        if nb == shared::apport::BOITE_SECRET && st.art != 0 {
            self.world.set_art(cell, st.art);
        }
        if croisees::jumeau(nb) {
            let paire = self.paire_posee(id, nb, st.art);
            self.world.set_art(cell, paire);
            if nb == shared::apport::TELEGRAPHE_PORTAILS {
                self.telegraphe_pose(cell, paire);
            }
        }
        // Une piece garde son plan, une batterie ce qu'elle a deja donne.
        if nb == shared::apport::PIECE {
            self.world.set_art(cell, shared::science::parure(st.art, Server::tour_pose(look)));
        } else if nb == blocks::VOLT_BLOCK {
            self.world.set_art(cell, st.art);
        }
        if shared::jubako::is(nb) {
            self.jubako_placed(cell, st.art);
        }
        // G99 : le butin que porte l'objet (container_loot).
        if st.rights != 0 {
            self.container_loot_placed(cell, nb, &st);
        }
        // La jarre haniwa garde les ornements de son objet ; G49 : la tete de joueur, son profil.
        if nb == shared::haniwa::HANIWA || (nb == shared::dokuro::HITO && st.art != 0) {
            self.world.set_art(cell, st.art);
        }
        // G23 : la ruche gardee au Toucher de soie rend son miel et ses abeilles.
        if matches!(nb, blocks::BEE_NEST | blocks::BEEHIVE) {
            self.hive_unpack(cell, st.art);
        }
        if nb == shared::hinagata::HINAGATA {
            self.hinagata_placed(id, cell);
        }
        if nb == shared::momen::HOSHI_MOMEN {
            self.roll_placed(id, cell);
        }
        if nb == shared::kumiki::KUMIKI {
            self.kumiki_placed(cell);
        }
        if nb == shared::kensa::SHIKEN {
            self.shiken_placed(cell);
        }
        // Le dernier crane d'un T de sable des ames eveille Orochi.
        if shared::dokuro::is(nb) {
            self.orochi_summon(cell);
        }
        // Une tige posee sur sa pousse la change en tige.
        if nb == blocks::BAMBOO && below == blocks::TAKENOKO {
            self.world.set(shared::signal::add(cell, [0, -1, 0]), blocks::BAMBOO, 0);
        }
        // Un panneau pose est vierge, et celui qui le pose en ecrit aussitot le devant (SignItem).
        if sign.is_some() {
            self.world.set_text(cell, &shared::kanban::Sign::default().encode());
            self.open_sign(id, cell, false);
        }
        // La moitie haute de la porte (DoorBlock.setPlacedBy) et de la grande fleur (DoublePlantBlock.setPlacedBy).
        if blocks::shape(nb) == blocks::Shape::Door || shared::kusa::double(nb) || shared::usa::meubles::double(nb) {
            self.world.set([cell[0], cell[1] + 1, cell[2]], nb, meta | blocks::DOOR_UPPER);
        }
        // Un tapis de haigoke contre un mur en porte un second une fois sur deux par pan (MossyCarpetBlock.setPlacedBy).
        if nb == blocks::HAIGOKE_SHIKI {
            self.haigoke_topper(cell, meta, false);
        }
        // Le chevet du futon, dans la case suivante (AbstractBedBlock.setPlacedBy).
        if blocks::is_bed(nb) {
            self.world.set(shared::signal::add(cell, blocks::bed_other(meta)), nb, meta | blocks::BED_HEAD);
        }
        if shared::signal::is_rail(nb) {
            self.fix_rails_around(cell);
            self.rail_pose(id, cell);
        }
        // En creatif, la pile ne diminue pas.
        if let Some(c) = self.clients.get_mut(&id).filter(|c| c.mode != shared::rules::CREATIVE) {
            c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
            c.inv_dirty = true;
        }
        // Une kabocha sculptee sur un bloc d'akagane : un karakuri s'eveille.
        let mut feats: Vec<u16> = Vec::new();
        if matches!(nb, blocks::CARVED_KABOCHA | blocks::KABOCHA_LANTERN) {
            if self.try_nio(cell) {
                feats.push(shared::emaki::ev::SUMMON_GOLEM);
            } else if !self.try_daruma(cell) {
                self.try_karakuri(cell);
            }
        }
        // L'emaki : Orochi appele (le T est parti), un coeur de kodama entre deux yanagi, une balance qui lit un shodana.
        if shared::dokuro::is(nb) && self.world.get(cell).map(|x| x.0) != Some(nb) {
            feats.push(shared::emaki::ev::SUMMON_WITHER);
        }
        let get = |q: [i32; 3]| self.world.get(q).map_or(AIR, |x| x.0);
        if nb == blocks::KODAMA && [[1, 0, 0], [0, 1, 0], [0, 0, 1]].iter().any(|d| shared::kodama::yanagi_log(get(shared::signal::add(cell, *d))) && shared::kodama::yanagi_log(get(shared::signal::add(cell, shared::signal::neg(*d))))) {
            feats.push(shared::emaki::ev::HEART_TRANSPLANT);
        }
        if nb == blocks::COMPARATOR && shared::signal::DIRS4.iter().any(|d| get(shared::signal::add(cell, *d)) == blocks::SHODANA) {
            feats.push(shared::emaki::ev::CHISELED_BOOKSHELF);
        }
        for f in feats {
            self.emaki_event(id, f);
        }
        self.emaki_place(id, nb);
        true
    }

    // ---------------------------------------------------------------- fenetres

    fn open_window(&mut self, id: u32, win: Win) {
        self.close_window(id);
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead {
            return;
        }
        c.window = win;
        c.loom = None;
        c.anvil_name = None;
        c.poste = None;
        self.kiroku_window(id, win);
        // Un rangement ouvert sous les yeux des inoshishi-bito les fache (voir `mobs::inoshishibito`).
        let guarded = match win {
            Win::Chest(p) => self.world.get(p).is_some_and(|(b, _)| blocks::is_store(b)),
            Win::Cart(_) | Win::Shinbitsu(_) => true,
            _ => false,
        };
        let Some(c) = self.clients.get_mut(&id) else { return };
        (c.cut, c.cut_from) = (None, 0);
        c.inv_dirty = true;
        // Distributeurs et tremie ont leurs propres fenetres (neuf et cinq cases), le daihachi-entonnoir aussi.
        let kind = match win {
            Win::Chest(p) => match self.world.get(p).map(|x| x.0) {
                Some(blocks::DROPPER | blocks::DISPENSER | shared::apport::BOITE_MUSIQUE) => WindowKind::Dispenser,
                Some(blocks::HOPPER) => WindowKind::Hopper,
                Some(blocks::ARTISAN) => WindowKind::Crafter,
                _ if rangement::chest_parts(&self.world, p).len() == 2 => WindowKind::BigChest,
                _ => WindowKind::Chest,
            },
            Win::Cart(v) if self.mobs.iter().any(|m| m.id == v && m.kind == shared::mobs::HOPPER_CART) => WindowKind::Hopper,
            // La roba et le raba : la selle et la malle, sans bajo ; la kamoshika : sa parure et sa malle ; le rakuda :
            // sa selle.
            Win::Mount(v) => match self.mobs.iter().find(|m| m.id == v).map(|m| m.kind) {
                Some(shared::mobs::KAMOSHIKA) => WindowKind::Llama,
                Some(k) if shared::mobs::camel_kind(k) => WindowKind::Camel,
                Some(k) if shared::mobs::chested(k) => WindowKind::Pack,
                _ => WindowKind::Mount,
            },
            _ => win.kind(),
        };
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.send(ServerMsg::Window { kind });
        // Le spectateur regarde sans bruit : ni couvercle, ni son, ni vibration (G11).
        let ghost = c.mode == shared::rules::SPECTATOR;
        if let Some(p) = win.dirty_key() {
            self.cont_dirty.insert(p);
        }
        if ghost {
            return;
        }
        if let Some(p) = win.pos() {
            self.trapped_viewers(p);
        }
        if let Win::Chest(p) | Win::Shinbitsu(p) | Win::Jumelle(p, _) = win {
            self.vibrate_at(p, shared::sasayaki::OPEN, Some(sasayaki::Who::Player(id)));
        }
        if let Some(p) = self.chest_sound_at(win) {
            let tone = self.chest_tone(p);
            self.sound(p, shared::proto::sound::CHEST_OPEN, tone);
        }
        if guarded {
            self.hito_anger(id, true);
        }
    }

    /// Le coffre ne s'ouvre pas sous un bloc qui conduit le ki (un bloc plein), ni sous un neko assis
    /// (ChestBlock.isChestBlockedAt).
    fn chest_blocked(&self, p: [i32; 3]) -> bool {
        self.world.get([p[0], p[1] + 1, p[2]]).is_some_and(|(b, _)| shared::signal::conductor(b)) || self.cat_on_chest(p)
    }

    /// Le son d'un coffre : 0 pour le bois, 1 a 4 pour le tansu d'akagane selon sa patine (CopperChestBlock).
    fn chest_tone(&self, p: [i32; 3]) -> u8 {
        self.world.get(p).and_then(|(b, _)| shared::copper::of(b).filter(|c| c.form == shared::copper::CHEST)).map_or(0, |c| 1 + c.age)
    }

    /// Ou s'entend le coffre de cette fenetre qui s'ouvre ou se ferme : un coffre pose, ou le vehicule qui le porte.
    fn chest_sound_at(&self, win: Win) -> Option<[i32; 3]> {
        match win {
            Win::Chest(p) | Win::Shinbitsu(p) | Win::Jumelle(p, _) => Some(p),
            Win::Cart(v) => self.mobs.iter().find(|m| m.id == v).map(|m| [m.pos.x.floor() as i32, m.pos.y.floor() as i32, m.pos.z.floor() as i32]),
            _ => None,
        }
    }

    /// Ferme la fenetre : la grille d'artisanat et le curseur retournent a l'inventaire.
    /// Pipette (clic molette) : l'objet voulu passe dans la case tenue (le client l'a deja choisie, voir
    /// `items::pick_slot`). Pris dans le sac, il y echange sa place ; en creatif, une piece neuve s'il manque,
    /// et ce que la case tenait part dans une case libre du sac (Inventory.addAndPickItem).
    fn pick_item(&mut self, id: u32, item: shared::items::Id) {
        let Some(c) = self.clients.get_mut(&id).filter(|c| c.window == Win::None && !c.dead && item != 0) else { return };
        let sel = c.sel;
        match items::find_slot(&c.inv, item) {
            Some(k) if k < 9 => return,
            Some(k) => c.inv.swap(sel, k),
            None if c.mode == shared::rules::CREATIVE && (items::place_block(item).is_some() || !blocks::is_block_item(item)) => {
                if let Some(old) = c.inv[sel] {
                    if let Some(free) = (9..36).find(|k| c.inv[*k].is_none()) {
                        c.inv[free] = Some(old);
                    }
                }
                c.inv[sel] = Some(Stack::new(item, 1));
            }
            None => return,
        }
        c.inv_dirty = true;
    }

    /// A l'arret : chaque grille et chaque curseur rendent leurs objets (au sac, ou au sol s'il est plein), pour que
    /// rien ne se perde a l'enregistrement. Chacun dans sa dimension, la ou ses objets tomberaient.
    fn close_all_windows(&mut self) {
        let back = self.dim;
        let ids: Vec<(u32, Terre)> = self.clients.iter().map(|(id, c)| (*id, c.dim)).collect();
        for (id, dim) in ids {
            self.enter(dim);
            self.close_window(id);
        }
        self.enter(back);
    }

    fn close_window(&mut self, id: u32) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.window == Win::None && c.cursor.is_none() {
            return;
        }
        let win = c.window;
        let ghost = c.mode == shared::rules::SPECTATOR;
        let chest = if let Win::Chest(p) = win { Some(p) } else { None };
        c.window = Win::None;
        if let Some(p) = chest.filter(|_| !ghost) {
            self.trapped_viewers(p);
        }
        if let Win::Chest(p) | Win::Shinbitsu(p) | Win::Jumelle(p, _) = win {
            if !ghost {
                self.vibrate_at(p, shared::sasayaki::CLOSE, Some(sasayaki::Who::Player(id)));
            }
        }
        let heard = self.chest_sound_at(win).filter(|_| !ghost);
        let Some(c) = self.clients.get_mut(&id) else { return };
        let back: Vec<Stack> = c.craft.iter_mut().chain(std::iter::once(&mut c.cursor)).filter_map(|s| s.take()).collect();
        c.send(ServerMsg::Window { kind: WindowKind::None });
        for st in back {
            self.give(id, st);
        }
        if let Some(p) = heard {
            let tone = self.chest_tone(p);
            self.sound(p, shared::proto::sound::CHEST_CLOSE, tone);
        }
        if let Some(p) = chest {
            self.musique_fermee(p);
        }
    }

    fn click(&mut self, id: u32, slot: SlotRef, right: bool, shift: bool) {
        // On ne met pas un jūbako dans un jūbako : ni du curseur, ni d'un deplacement rapide.
        if let Some(c) = self.clients.get(&id) {
            let moved = match slot {
                SlotRef::Cont(_) if !shift => c.cursor,
                SlotRef::Inv(k) if shift => c.inv.get(k as usize).copied().flatten(),
                _ => None,
            };
            if moved.is_some_and(|st| self.into_jubako(c.window, &st)) {
                return;
            }
            let boite = matches!(c.window, Win::Chest(p) if self.world.bloc_de(p) == shared::apport::BOITE_MUSIQUE);
            if boite && moved.is_some_and(|st| shared::chikuonki::disc(st.id).is_none()) {
                return;
            }
        }
        // G13 : la recette de la grille, que l'on apprend en la fabriquant ; la regle `fabrication_limitee`
        // refuse celles que l'on ne connait pas.
        let (blocked, made_from) = match self.clients.get(&id).filter(|_| slot == SlotRef::CraftOut) {
            Some(c) => (self.game.on(shared::gamerules::LIMITED_CRAFTING) && !recueil::may_craft(c), craft::match_grid(&c.craft).and_then(shared::recueil::index)),
            None => (false, None),
        };
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead || c.window == Win::None {
            return;
        }
        let win = c.window;
        c.inv_dirty = true;
        if let Some(p) = win.dirty_key() {
            self.cont_dirty.insert(p);
        }

        if slot == SlotRef::CraftOut {
            // La meule : on prend l'objet desenchante, les deux cases se vident, l'experience s'en echappe.
            if let Win::Grindstone(at) = win {
                let Some((out, points)) = shared::ench::grind(c.craft[0], c.craft[1]) else { return };
                if shift {
                    let mut test = c.inv;
                    if add_to(&mut test, out).is_some() {
                        return;
                    }
                    c.inv = test;
                } else if c.cursor.is_some() {
                    return;
                } else {
                    c.cursor = Some(out);
                }
                (c.craft[0], c.craft[1]) = (None, None);
                let xp = shared::ench::grind_xp(points, self.rng.d());
                self.spawn_xp(Vec3::new(at[0] as f64 + 0.5, at[1] as f64 + 0.5, at[2] as f64 + 0.5), xp);
                self.sound(at, shared::proto::sound::ANVIL, 0);
                return;
            }
            // Le metier hataori : on prend la banniere tissee, une banniere et une teinture s'en vont ; le katagami
            // reste. Maj : autant que possible, vers l'inventaire (LoomMenu).
            if let Win::Loom(at) = win {
                let mut woven = false;
                loop {
                    let Some(out) = shared::nobori::woven(c.craft[0], c.craft[1], c.loom) else { break };
                    if shift {
                        let mut test = c.inv;
                        if add_to(&mut test, out).is_some() {
                            break;
                        }
                        c.inv = test;
                    } else {
                        match c.cursor {
                            None => c.cursor = Some(out),
                            Some(cur) if items::same(&cur, &out) && cur.n + out.n <= items::max_stack(out.id) => {
                                c.cursor = Some(Stack { n: cur.n + out.n, ..cur });
                            }
                            _ => break,
                        }
                    }
                    for k in 0..2 {
                        c.craft[k] = c.craft[k].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    }
                    woven = true;
                    if !shift {
                        break;
                    }
                }
                if woven {
                    self.sound(at, shared::proto::sound::LOOM, 0);
                }
                return;
            }
            // L'ishikiri-dai : on prend la pierre taillee, une pierre s'en va. Maj : autant que possible, vers
            // l'inventaire (StonecutterMenu.quickMoveStack).
            if let Win::Ishikiri(at) = win {
                let mut cut = false;
                loop {
                    let Some(out) = shared::ishikiri::result(c.craft[0], c.cut) else { break };
                    if shift {
                        let mut test = c.inv;
                        if add_to(&mut test, out).is_some() {
                            break;
                        }
                        c.inv = test;
                    } else {
                        match c.cursor {
                            None => c.cursor = Some(out),
                            Some(cur) if items::same(&cur, &out) && cur.n + out.n <= items::max_stack(out.id) => {
                                c.cursor = Some(Stack { n: cur.n + out.n, ..cur });
                            }
                            _ => break,
                        }
                    }
                    c.craft[0] = c.craft[0].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                    cut = true;
                    if !shift {
                        break;
                    }
                }
                if cut {
                    self.sound(at, shared::proto::sound::SAW, 0);
                }
                return;
            }
            // La kajiba : on prend la piece forgee ; le gabarit, la piece et le metal s'en vont (SmithingMenu.onTake).
            if let Win::Kajiba(at) = win {
                let Some(out) = shared::kajiba::result(c.craft[0], c.craft[1], c.craft[2]) else { return };
                if shift {
                    let mut test = c.inv;
                    if add_to(&mut test, out).is_some() {
                        return;
                    }
                    c.inv = test;
                } else if c.cursor.is_none() {
                    c.cursor = Some(out);
                } else {
                    return;
                }
                let pattern = c.craft[0].and_then(|t| shared::makie::pattern_of(t.id));
                for k in 0..3 {
                    c.craft[k] = c.craft[k].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                }
                self.sound(at, shared::proto::sound::SMITH, 0);
                // L'emaki : une armure ornee d'un maki-e, et les huit rares.
                if let Some(k) = pattern {
                    self.emaki_event(id, shared::emaki::ev::ARMOR_TRIM);
                    if let Some(bit) = shared::emaki::set::RARE_TRIMS.iter().position(|r| *r == k) {
                        self.emaki_set(id, shared::emaki::set::TRIMS, bit);
                    }
                }
                return;
            }
            // L'ezu-dai : on prend l'ezu obtenu ; l'ezu et ce qu'on y a ajoute s'en vont, un de chaque
            // (CartographyTableMenu.onTake).
            if let Win::Ezudai(at) = win {
                let info = c.craft[0].and_then(|m| self.maps.all.get(&(m.art as u32))).map(|m| (m.data.scale, m.data.locked));
                let Some(out) = shared::ezu::table(c.craft[0], c.craft[1], info) else { return };
                if shift {
                    let mut test = c.inv;
                    if add_to(&mut test, out).is_some() {
                        return;
                    }
                    c.inv = test;
                } else if c.cursor.is_none() {
                    c.cursor = Some(out);
                } else {
                    return;
                }
                for k in 0..2 {
                    c.craft[k] = c.craft[k].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                }
                self.sound(at, shared::proto::sound::EZU, 1);
                return;
            }
            if !matches!(win, Win::Inventory | Win::Table) {
                return;
            }
            // Clic simple : une fabrication. Maj : autant que possible, vers l'inventaire.
            let mut made = false;
            let mut chutes = Vec::new();
            loop {
                let Some(out) = craft::result_at(&c.craft, self.world.graine().deep(), c.poste).filter(|_| !blocked) else { break };
                // Le fabricant signe sa montre (voir `horlogerie`).
                let out = horlogerie::signer(&mut self.names, &c.name, out);
                if shift {
                    let mut test = c.inv;
                    if add_to(&mut test, out).is_some() {
                        break;
                    }
                    c.inv = test;
                } else {
                    match c.cursor {
                        None => c.cursor = Some(out),
                        Some(cur) if items::same(&cur, &out) && cur.n + out.n <= items::max_stack(out.id) => {
                            c.cursor = Some(Stack { n: cur.n + out.n, ..cur });
                        }
                        _ => break,
                    }
                }
                c.kiroku.item(out.id, shared::kiroku::CRAFTED, out.n as u32);
                made = true;
                if out.id == shared::haniwa::HANIWA as shared::items::Id && shared::haniwa::sides(out.art).iter().all(|k| k.is_some()) {
                    self.emaki_due.push((id, shared::emaki::ev::DECORATED_POT_SHERDS));
                }
                // La banniere a motifs que l'on copie reste dans sa case.
                let kept = craft::kept(&c.craft);
                // Le lot qu'on forge laisse sa chute, a sa place si elle est libre.
                let mut chute = craft::chute(&c.craft);
                for (k, s) in c.craft.iter_mut().enumerate() {
                    if let Some(st) = s.as_mut().filter(|_| kept != Some(k)) {
                        let rend = craft::remainder(st.id).map(|r| Stack::new(r, 1));
                        st.n -= 1;
                        if st.n == 0 {
                            *s = chute.take().or(rend);
                        } else {
                            chutes.extend(rend);
                        }
                    }
                }
                chutes.extend(chute);
                if !shift {
                    break;
                }
            }
            chutes.into_iter().for_each(|s| self.give(id, s));
            if let (true, Some(i)) = (made, made_from) {
                self.recueil_learn(id, vec![i], Vec::new(), true);
            }
            return;
        }

        if let SlotRef::Armor(i) = slot {
            // L'equipement ne se touche que depuis l'inventaire, et chaque case n'accepte que sa piece.
            let i = i as usize;
            if win != Win::Inventory || i >= 4 {
                return;
            }
            // Malediction du lien : la piece ne s'ote plus (sauf en creatif).
            if c.armor[i].is_some_and(|st| st.ench.level(shared::ench::BINDING_CURSE) > 0) && c.mode != shared::rules::CREATIVE {
                return;
            }
            if shift {
                if let Some(st) = c.armor[i].take() {
                    c.armor[i] = add_to(&mut c.inv, st);
                }
            } else if c.cursor.is_none_or(|st| items::armor_slot_of(st.id) == Some(i as u8)) {
                std::mem::swap(&mut c.cursor, &mut c.armor[i]);
            }
            return;
        }
        if slot == SlotRef::Offhand {
            // La main gauche ne se voit que dans l'inventaire ; Maj-clic la vide dans le sac.
            if win != Win::Inventory {
                return;
            }
            if shift {
                if let Some(st) = c.offhand.take() {
                    c.offhand = add_to(&mut c.inv, st);
                }
            } else {
                let mut cur = c.cursor.take();
                slot_click(&mut c.offhand, &mut cur, right, false);
                c.cursor = cur;
            }
            return;
        }
        if let (true, Win::Inventory, SlotRef::Inv(i)) = (shift, win, slot) {
            // Maj-clic sur une piece d'armure : elle s'enfile si sa place est libre ; sur un bouclier, il
            // passe dans la main gauche si elle est libre (comme l'emplacement d'equipement de Minecraft).
            let i = i as usize;
            if let Some(w) = c.inv.get(i).copied().flatten().and_then(|st| items::armor_slot_of(st.id)) {
                if c.armor[w as usize].is_none() {
                    c.armor[w as usize] = c.inv[i].take();
                    return;
                }
            }
            if c.inv.get(i).copied().flatten().is_some_and(|st| st.id == items::SHIELD) && c.offhand.is_none() {
                c.offhand = c.inv[i].take();
                return;
            }
        }
        // L'artisan karakuri : un clic, la main vide, sur une case vide la condamne, sur un verrou la rouvre ; rien
        // ne se pose sur un verrou, rien ne l'emporte.
        if let (Win::Chest(p), SlotRef::Cont(k)) = (win, slot) {
            if self.world.get(p).is_some_and(|(b, _)| b == blocks::ARTISAN) {
                let locked = |w: &World| w.chests.get(&p).and_then(|v| v.get(k as usize).copied().flatten()).is_some_and(|st| st.id == items::LOCKED_SLOT);
                let empty = self.world.chests.get(&p).and_then(|v| v.get(k as usize)).is_some_and(|s| s.is_none());
                if locked(&self.world) {
                    if c.cursor.is_none() && !shift {
                        if let Some(v) = self.world.chests.get_mut(&p) {
                            v[k as usize] = None;
                        }
                        self.cont_dirty.insert(p);
                        self.world.signal_dirty = true;
                    }
                    return;
                }
                if empty && c.cursor.is_none() && !shift {
                    if let Some(v) = self.world.chests.get_mut(&p) {
                        v[k as usize] = Some(Stack::new(items::LOCKED_SLOT, 1));
                    }
                    self.cont_dirty.insert(p);
                    self.world.signal_dirty = true;
                    return;
                }
            }
        }
        // L'alambic : chaque case n'accepte que ce qui lui revient, et une seule fiole par case.
        if let (Win::Brewing(_), SlotRef::Cont(k), false) = (win, slot, shift) {
            if let Some(cur) = c.cursor {
                if !Server::brewer_accepts(k, &cur) {
                    return;
                }
                if k < 3 {
                    let Some(t) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot) else { return };
                    match *t {
                        None => {
                            *t = Some(Stack { n: 1, ..cur });
                            c.cursor = (cur.n > 1).then_some(Stack { n: cur.n - 1, ..cur });
                        }
                        Some(here) if cur.n == 1 => {
                            *t = Some(cur);
                            c.cursor = Some(here);
                        }
                        _ => {}
                    }
                    return;
                }
            }
        }
        // L'autel d'enchantement (EnchantmentMenu) : un seul objet dans la case du haut, du gunjo seulement dessous.
        if let (Win::Enchant(_), SlotRef::Craft(k), false) = (win, slot, shift) {
            if let Some(cur) = c.cursor {
                if k == 1 && cur.id != items::GUNJO {
                    return;
                }
                if k == 0 {
                    let Some(t) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot) else { return };
                    match *t {
                        None => {
                            *t = Some(Stack { n: 1, ..cur });
                            c.cursor = (cur.n > 1).then_some(Stack { n: cur.n - 1, ..cur });
                        }
                        Some(here) if cur.n == 1 => {
                            *t = Some(cur);
                            c.cursor = Some(here);
                        }
                        _ => {}
                    }
                    return;
                }
            }
        }
        // Le phare tōrō (BeaconMenu.PaymentSlot) : un seul paiement dans sa case.
        if let (Win::Toro(_), SlotRef::Craft(_), false) = (win, slot, shift) {
            if let Some(cur) = c.cursor {
                if !shared::toro::payment(cur.id) {
                    return;
                }
                let Some(t) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot) else { return };
                match *t {
                    None => {
                        *t = Some(Stack { n: 1, ..cur });
                        c.cursor = (cur.n > 1).then_some(Stack { n: cur.n - 1, ..cur });
                    }
                    Some(here) if cur.n == 1 => {
                        *t = Some(cur);
                        c.cursor = Some(here);
                    }
                    _ => {}
                }
                return;
            }
        }
        // Le metier hataori : chaque case n'accepte que ce qu'elle attend (la banniere, la teinture, le katagami).
        if let (Win::Loom(_), SlotRef::Craft(k), false) = (win, slot, shift) {
            if c.cursor.is_some_and(|cur| !shared::nobori::loom_accepts(k, cur.id)) {
                return;
            }
        }
        // La kajiba : chaque case n'accepte que ce qu'elle attend (le gabarit, la piece, le metal).
        if let (Win::Kajiba(_), SlotRef::Craft(k), false) = (win, slot, shift) {
            if c.cursor.is_some_and(|cur| !shared::kajiba::accepts(k, cur.id)) {
                return;
            }
        }
        // L'ezu-dai : l'ezu dessine en haut ; en bas le washi, l'ezu vierge ou la cloison shoji.
        if let (Win::Ezudai(_), SlotRef::Craft(k), false) = (win, slot, shift) {
            if c.cursor.is_some_and(|cur| !shared::ezu::table_accepts(k, cur.id)) {
                return;
            }
        }
        // L'ishikiri-dai : sa case n'accepte que la pierre qu'il sait tailler.
        if let (Win::Ishikiri(_), SlotRef::Craft(_), false) = (win, slot, shift) {
            if c.cursor.is_some_and(|cur| !shared::ishikiri::accepts(cur.id)) {
                return;
            }
        }
        // Le harnachement : la selle en 0, le bajo en 1 (l'uma seul), le reste dans la malle.
        let mount = if let Win::Mount(v) = win { self.mobs.iter().find(|m| m.id == v).map(|m| m.kind) } else { None };
        if let (Some(kind), SlotRef::Cont(k), false) = (mount, slot, shift) {
            if c.cursor.is_some_and(|cur| !mobs::montures::gear_accepts(kind, k as usize, cur.id)) {
                return;
            }
        }
        let take_only = matches!((slot, win), (SlotRef::Cont(2), Win::Furnace(_)));
        if shift {
            // Deplacement rapide vers l'autre zone.
            let Some(st) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot).and_then(|s| s.take()) else { return };
            let left = match (slot, win) {
                // La boite a musique ne prend que des rekōdo.
                (SlotRef::Inv(_), Win::Chest(p)) if self.world.bloc_de(p) == shared::apport::BOITE_MUSIQUE && shared::chikuonki::disc(st.id).is_none() => Some(st),
                (SlotRef::Inv(_), Win::Chest(p)) if self.world.chests.contains_key(&p) => rangement::add_parts(&mut self.world, p, st),
                (SlotRef::Inv(_), Win::Chest(_)) => Some(st),
                (SlotRef::Inv(_), Win::Shinbitsu(_)) => add_to(&mut c.ender, st),
                (SlotRef::Inv(_), Win::Jumelle(_, k)) => match self.vie.malles.get_mut(&k) {
                    Some(v) => add_to(v, st),
                    None => Some(st),
                },
                (SlotRef::Inv(_), Win::Cart(v)) => match self.world.cargo.get_mut(&v) {
                    Some(ch) => add_to(ch, st),
                    None => Some(st),
                },
                (SlotRef::Inv(_), Win::Mount(v)) => match (self.world.cargo.get_mut(&v), mount) {
                    (Some(g), Some(kind)) => {
                        use mobs::montures::{gear_accepts, ARMOR_SLOT, SADDLE_SLOT};
                        match [SADDLE_SLOT, ARMOR_SLOT].into_iter().find(|&k| g.get(k).is_some_and(|s| s.is_none()) && gear_accepts(kind, k, st.id)) {
                            Some(k) => {
                                g[k] = Some(st);
                                None
                            }
                            None if g.len() > 2 => add_to(&mut g[2..], st),
                            None => Some(st),
                        }
                    }
                    _ => Some(st),
                },
                // Vers l'alambic : les fioles en bas (une par case), le cristal de braise a la chaleur, puis
                // l'ingredient en haut.
                (SlotRef::Inv(_), Win::Brewing(p)) => match self.world.chests.get_mut(&p) {
                    Some(v) if v.len() >= 5 => {
                        let mut st = st;
                        if shared::potion::is_bottle(st.id) {
                            for k in 0..3 {
                                if v[k].is_none() && st.n > 0 {
                                    v[k] = Some(Stack { n: 1, ..st });
                                    st.n -= 1;
                                }
                            }
                            (st.n > 0).then_some(st)
                        } else if st.id == shared::potion::ing::FUEL && v[4].is_none_or(|f| f.id == st.id && f.n < 64) {
                            add_to(&mut v[4..5], st)
                        } else if shared::potion::is_ingredient(st.id) {
                            add_to(&mut v[3..4], st)
                        } else {
                            Some(st)
                        }
                    }
                    _ => Some(st),
                },
                // Vers l'autel : le gunjo dans sa case ; un seul objet a enchanter, si sa case est libre.
                (SlotRef::Inv(_), Win::Enchant(_)) => {
                    if st.id == items::GUNJO {
                        add_to(&mut c.craft[1..2], st)
                    } else if c.craft[0].is_none() {
                        c.craft[0] = Some(Stack { n: 1, ..st });
                        (st.n > 1).then_some(Stack { n: st.n - 1, ..st })
                    } else {
                        Some(st)
                    }
                }
                // Vers le metier : chaque objet dans la case qui l'attend (LoomMenu.quickMoveStack).
                (SlotRef::Inv(_), Win::Loom(_)) => match (0..3u8).find(|k| shared::nobori::loom_accepts(*k, st.id)) {
                    Some(k) => add_to(&mut c.craft[k as usize..k as usize + 1], st),
                    None if matches!(slot, SlotRef::Inv(i) if i < 9) => add_to(&mut c.inv[9..], st),
                    None => add_to(&mut c.inv[..9], st),
                },
                // Vers l'ezu-dai : l'ezu dessine en haut, le reste en bas (CartographyTableMenu.quickMoveStack).
                (SlotRef::Inv(_), Win::Ezudai(_)) if (0..2u8).any(|k| shared::ezu::table_accepts(k, st.id)) => {
                    let k = (0..2u8).find(|k| shared::ezu::table_accepts(*k, st.id)).unwrap_or(0) as usize;
                    add_to(&mut c.craft[k..k + 1], st)
                }
                // Vers la kajiba : chaque objet dans la case qui l'attend (SmithingMenu.quickMoveStack).
                (SlotRef::Inv(_), Win::Kajiba(_)) if (0..3u8).any(|k| shared::kajiba::accepts(k, st.id)) => {
                    let k = (0..3u8).find(|k| shared::kajiba::accepts(*k, st.id)).unwrap_or(0) as usize;
                    add_to(&mut c.craft[k..k + 1], st)
                }
                // Vers le phare : un seul paiement.
                (SlotRef::Inv(_), Win::Toro(_)) if shared::toro::payment(st.id) && c.craft[0].is_none() => {
                    c.craft[0] = Some(Stack { n: 1, ..st });
                    (st.n > 1).then_some(Stack { n: st.n - 1, ..st })
                }
                // Vers la tailleuse : la pierre dans sa case.
                (SlotRef::Inv(_), Win::Ishikiri(_)) if shared::ishikiri::accepts(st.id) => add_to(&mut c.craft[0..1], st),
                (SlotRef::Inv(_), Win::Furnace(p)) => match (shared::ro::accepte(self.world.bloc_de(p), st.id), self.world.furnaces.get_mut(&p)) {
                    (true, Some(f)) => add_to(std::slice::from_mut(&mut f.input), st),
                    (_, Some(f)) if craft::fuel(st.id) > 0.0 => add_to(std::slice::from_mut(&mut f.fuel), st),
                    _ => Some(st),
                },
                (SlotRef::Inv(i), _) if i < 9 => add_to(&mut c.inv[9..], st),
                (SlotRef::Inv(_), _) => add_to(&mut c.inv[..9], st),
                _ => add_to(&mut c.inv, st),
            };
            if let Some(s) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot) {
                *s = left;
            }
        } else {
            let mut cur = c.cursor.take();
            let pick = c.bag_pick.filter(|(s, _)| *s == slot).map(|(_, k)| k);
            let mut heard = None;
            if let Some(t) = slot_mut(c, &mut self.world, &mut self.vie.malles, slot) {
                match kinchaku::click(&mut self.bags, t, &mut cur, right, take_only, pick) {
                    Some(s) => heard = Some(s),
                    None => slot_click(t, &mut cur, right, take_only),
                }
            }
            c.cursor = cur;
            if let Some(s) = heard {
                c.bag_pick = None;
                let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32];
                c.send(ServerMsg::Sound { pos: at, kind: shared::proto::sound::KINCHAKU, pitch: s });
            }
        }
    }

    /// Fabrique une recette directement depuis l'inventaire (liste des recettes).
    fn craft_recipe(&mut self, id: u32, index: usize) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(r) = craft::recipes().get(index) else { return };
        let allowed = match c.window {
            Win::Table => true,
            Win::Inventory => r.w <= 2 && r.h <= 2,
            _ => false,
        };
        // Les ya enduites se font dans la grille (elles prennent le remede de la fiole qu'on y pose).
        let unknown = self.game.on(shared::gamerules::LIMITED_CRAFTING) && !c.recueil.contains(&shared::recueil::key(r));
        if c.dead || !allowed || unknown || !craft::can_craft(r, &c.inv) || r.out == items::TIPPED_ARROW || r.out == items::AYASHI_JIRU || (shared::kinchaku::is(r.out) && r.out != items::KINCHAKU) {
            return;
        }
        craft::take(r, &mut c.inv);
        c.kiroku.item(r.out, shared::kiroku::CRAFTED, r.n as u32);
        self.give(id, Stack::new(r.out, r.n));
    }

    fn tick_furnaces(&mut self) {
        let mut lit_changes = Vec::new();
        // Le gril shichirin ne cuit que la cuisine, mais deux fois plus vite (et brule d'autant) ; voir `shared::ro`.
        let kinds: HashMap<[i32; 3], blocks::B> = self.world.furnaces.keys().map(|p| (*p, self.world.get(*p).map(|(b, _)| b).unwrap_or(FURNACE))).collect();
        // Les derricks qui ont du petrole sous eux : on ne cherche qu'une fois par seconde, le reste du temps on s'en souvient.
        let pompes: HashSet<[i32; 3]> = kinds.iter().filter(|(p, b)| **b == shared::apport::DERRICK && self.suintement_sous(**p)).map(|(p, _)| *p).collect();
        // Une manivelle tourne si quelqu'un la tient, ou si du vrai courant arrive a son moteur ; un sechoir seche s'il ne pleut pas
        // dessus, moitie moins la nuit.
        use shared::usa::machines as ma;
        let bras: HashSet<[i32; 3]> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == self.dim).filter_map(|c| if let Win::Furnace(p) = c.window { Some(p) } else { None }).collect();
        let jour = self.is_day();
        let efforts: HashMap<[i32; 3], f64> = kinds.iter().filter(|(_, b)| shared::apport::machine_de(**b) && ma::sans_feu(**b)).map(|(p, b)| (*p, if ma::a_bras(*b) {
            (self.world.science.watts(*p) * ma::MOTEUR / ma::BRAS).min(8.0).max(bras.contains(p) as u8 as f64)
        } else if self.precip_at([p[0], p[1] + 1, p[2]]) != meteo::Precip::None {
            0.0
        } else if jour { 1.0 } else { 0.5 })).collect();
        for (pos, f) in self.world.furnaces.iter_mut() {
            let kind = kinds.get(pos).copied().unwrap_or(FURNACE);
            let effort = efforts.get(pos).copied().unwrap_or(1.0);
            let dt = DT * shared::ro::speed(kind) * effort;
            let was_lit = f.burn > 0.0;
            let machine = shared::apport::machine_de(kind);
            let result = if kind == shared::apport::DERRICK { pompes.contains(pos).then_some((shared::apport::PETROLE, 1, shared::usa::machines::POMPE_TEMPS)) } else { f.input.and_then(|s| shared::ro::donne(kind, s.id)) };
            let can_cook = result.is_some_and(|(r, n, _)| match f.output {
                None => true,
                Some(o) => o.id == r && o.n + n <= items::max_stack(r),
            });
            // Une machine qu'on tourne a la main, ou que le soleil travaille, n'a pas besoin de feu.
            if machine && ma::sans_feu(kind) {
                (f.burn, f.burn_max) = if can_cook && effort > 0.0 { (1.0, 1.0) } else { (0.0, 1.0) };
            }
            if f.burn > 0.0 {
                f.burn -= dt;
            }
            if f.burn <= 0.0 && can_cook && kind != shared::apport::DERRICK {
                if let Some(fu) = f.fuel.filter(|s| craft::fuel(s.id) > 0.0) {
                    f.burn = craft::fuel(fu.id);
                    f.burn_max = f.burn;
                    f.fuel = if fu.id == items::LAVA_BUCKET {
                        Some(Stack::new(items::BUCKET, 1))
                    } else if fu.n > 1 {
                        Some(Stack { n: fu.n - 1, ..fu })
                    } else {
                        None
                    };
                }
            }
            if f.burn > 0.0 && can_cook {
                f.cook += dt;
                if f.cook >= result.map_or(craft::COOK_TIME, |r| r.2) {
                    f.cook = 0.0;
                    let sort = |f: &mut shared::items::Slot, r, n| {
                        *f = Some(match *f {
                            Some(o) => Stack { n: o.n + n, ..o },
                            None => Stack::new(r, n),
                        })
                    };
                    if let (Some((r, n, _)), shared::apport::DERRICK) = (result, kind) {
                        sort(&mut f.output, r, n);
                    } else if let (Some(inp), Some((r, n, _))) = (f.input, result) {
                        *self.world.furnace_xp.entry(*pos).or_default() += craft::smelt_xp(inp.id);
                        // Le kaimen gorge d'eau qui seche remplit le seau pose a la place du combustible.
                        if inp.id == shared::kaimen::NURE as items::Id && f.fuel.is_some_and(|x| x.id == items::BUCKET) {
                            f.fuel = Some(Stack::new(items::WATER_BUCKET, 1));
                        }
                        // Le seau de seve bout, le sirop reste, et le seau se rend.
                        let seau = (machine || inp.id == shared::apport::SEAU_SEVE).then(|| shared::usa::machines::rendu(inp.id)).flatten().map(|x| Stack::new(x, 1));
                        f.input = if inp.n > 1 { Some(Stack { n: inp.n - 1, ..inp }) } else { seau };
                        sort(&mut f.output, r, n);
                    }
                }
            } else if !can_cook || effort > 0.0 {
                f.cook = 0.0;
            }
            let lit = f.burn > 0.0;
            if lit != was_lit {
                lit_changes.push((*pos, lit));
            }
            if lit || was_lit {
                self.cont_dirty.insert(*pos);
            }
        }
        for (pos, lit) in lit_changes {
            if let Some((b, m)) = self.world.get(pos).filter(|(b, _)| shared::ro::is_oven(*b)) {
                self.world.set(pos, b, (m & !shared::ro::LIT) | lit as u8);
            }
        }
    }

    // ---------------------------------------------------------------- survie

    fn tick_survival(&mut self) {
        let (dim, regen) = (self.dim, self.regen && self.game.on(shared::gamerules::NATURAL_REGENERATION));
        let dim = dim;
        let (difficulty, second, half) = (self.rules.difficulty, self.tick % TPS as u64 == 0, self.tick % (TPS as u64 / 2) == 0);
        use shared::effects as fx;
        let mut hurts: Vec<(u32, f64, blessure::Dmg)> = Vec::new();
        let border = self.border_in(dim);
        self.kiroku_tick(dim);
        for (who, e) in std::mem::take(&mut self.emaki_due) {
            self.emaki_event(who, e);
        }
        if second {
            self.emaki_second(dim);
        }
        // Le temps sans repos court pour qui ne dort pas (Player.tick, TIME_SINCE_REST).
        for c in self.clients.values_mut().filter(|c| c.ready && !c.dead && c.dim == dim && c.sleeping.is_none()) {
            c.rest = c.rest.saturating_add(1);
        }
        // Ceux que le blizzard gele.
        let transis: HashSet<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && (self.gele_dehors(c) || self.transi(Vec3::from(c.pos)))).map(|(id, _)| *id).collect();
        // Ceux que la pluie mouille : leur feu s'eteint.
        let rainy: HashSet<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && c.dim == dim && c.fire > 0)
            .filter(|(_, c)| self.precip_at([c.pos[0].floor() as i32, (c.pos[1] + 1.0).floor() as i32, c.pos[2].floor() as i32]) == meteo::Precip::Rain)
            .map(|(id, _)| *id)
            .collect();
        // Ceux qui ont les pieds dans un kama, et les kamas qu'un joueur en feu vient d'eteindre.
        let kama: HashMap<u32, ([i32; 3], u8)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim)
            .filter_map(|(id, c)| self.in_kama(Vec3::from(c.pos)).map(|k| (*id, k)))
            .collect();
        let chaleur = if half { self.chaleur() } else { HashMap::new() };
        let mut doused: Vec<[i32; 3]> = Vec::new();
        let mut melted: Vec<[i32; 3]> = Vec::new();
        // Ceux qui touchent un cactus (en mode qui peut etre blesse).
        let cactus: HashSet<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && !shared::rules::invulnerable(c.mode))
            .filter(|(_, c)| self.touches_cactus(Vec3::from(c.pos), c.hw(), c.h()) || self.touches_block(Vec3::from(c.pos), c.hw(), c.h(), shared::apport::BARBELE))
            .map(|(id, _)| *id)
            .collect();
        // Ceux qui marchent sur la roche ardente, sans se baisser ni bottes de givre (MagmaBlock.stepOn).
        let hot: HashSet<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && !shared::rules::invulnerable(c.mode) && c.on_ground && !c.sneaking)
            .filter(|(_, c)| c.wearing(3, shared::ench::FROST_WALKER) == 0)
            .filter(|(_, c)| self.world.get([c.pos[0].floor() as i32, (c.pos[1] - 0.5).floor() as i32, c.pos[2].floor() as i32]).is_some_and(|(b, _)| b == shared::awa::ARDENT))
            .map(|(id, _)| *id)
            .collect();
        // Ceux qui marchent sur un foyer irori allume : 1 point, 2 sur celui d'onibi (CampfireBlock.entityInside).
        let campfire: HashMap<u32, f64> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && !shared::rules::invulnerable(c.mode))
            .filter_map(|(id, c)| {
                let (b, m) = self.world.get([c.pos[0].floor() as i32, (c.pos[1] - 0.5).floor() as i32, c.pos[2].floor() as i32])?;
                (shared::tamashii::is_irori(b) && m & 1 == 1).then(|| (*id, shared::tamashii::irori_damage(b) as f64))
            })
            .collect();
        // Ceux qui sont dans un buisson de kokemomo epineux.
        let thorns: HashSet<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && !shared::rules::invulnerable(c.mode))
            .filter(|(_, c)| self.in_thorns(Vec3::from(c.pos), c.hw(), c.h()))
            .map(|(id, _)| *id)
            .collect();
        // Ceux qui touchent un kuro-higanbana se fanent une seconde (WitherRoseBlock.entityInside), sauf en paisible.
        let withering: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && !shared::rules::invulnerable(c.mode))
            .filter(|(_, c)| self.rules.difficulty != shared::rules::PEACEFUL && self.touches_block(Vec3::from(c.pos), c.hw(), c.h(), shared::flowers::KURO_HIGANBANA))
            .map(|(id, _)| *id)
            .collect();
        for id in withering {
            self.give_effect(id, fx::Effect::new(fx::WITHER, 0, 40));
        }
        // G40 : les creatures aussi (pas le yoroi-kake, que les remedes ne touchent pas), et la mitsubachi dans un
        // gekka bijin eclos s'empoisonne si elle ne l'est pas deja (EyeblossomBlock.entityInside) ; rien en paisible.
        if self.rules.difficulty != shared::rules::PEACEFUL {
            let mut hit: Vec<(u32, fx::Effect)> = Vec::new();
            // Seules celles qui vivent ce tick (Entity.checkInsideBlocks, dans son tick).
            let sim = self.simulated();
            for m in self.mobs.iter().filter(|m| m.hp > 0.0 && !shared::mobs::vehicle(m.kind) && !matches!(m.kind, shared::mobs::YOROI_KAKE | shared::mobs::REISEKI) && Self::lives_in(&sim, m.pos)) {
                let (hw, h) = m.dims();
                if self.touches_block(m.pos, hw, h, shared::flowers::KURO_HIGANBANA) {
                    hit.push((m.id, fx::Effect::new(fx::WITHER, 0, 40)));
                }
                if m.kind == shared::mobs::BEE && m.fx.amp(fx::POISON).is_none() && self.touches_block(m.pos, hw, h, shared::flowers::GEKKA) {
                    hit.push((m.id, fx::Effect::new(fx::POISON, 0, 25)));
                }
            }
            for (id, e) in hit {
                self.mob_take_effect(id, e);
            }
        }
        self.frost_walk();
        // Le temps qu'il fait sur la tete de qui porte un chapeau ou un impermeable : grand soleil en pays chaud, pluie.
        let ciel: HashMap<u32, (bool, bool)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == dim && c.armor.iter().flatten().any(|s| matches!(s.id, shared::apport::CHAPEAU | shared::apport::IMPERMEABLE)))
            .map(|(id, c)| {
                let p = [c.pos[0].floor() as i32, (c.pos[1] + 1.62).floor() as i32, c.pos[2].floor() as i32];
                let pluie = self.precip_at(p) == meteo::Precip::Rain;
                let ouvert = self.top_solid_any(p[0], p[2]).is_none_or(|top| top < p[1]);
                let chaud = shared::gen::temperature_at(self.world.graine(), shared::gen::pays_at(self.world.graine(), p[0], p[2]), p[0], p[1], p[2]) >= 1.0;
                (*id, (!pluie && ouvert && chaud && (0.0..0.5).contains(&(self.time % 1.0)), pluie))
            })
            .collect();
        for (id, c) in self.clients.iter_mut() {
            if !c.ready || c.dead || c.dim != dim {
                continue;
            }
            let (p, q) = (Vec3::from(c.pos), Vec3::from(c.prev));
            c.prev = c.pos;
            // Agilite des ames : les bottes s'usent (4 % par tick) quand on court sur le sable des ames.
            let moved = Vec3::new(p.x - q.x, 0.0, p.z - q.z).length() > 1e-3;
            let soul = self.world.get([p.x.floor() as i32, (p.y - 0.1).floor() as i32, p.z.floor() as i32]).is_some_and(|(b, _)| b == blocks::SOUL_SAND);
            if moved && soul && c.on_ground && c.wearing(3, shared::ench::SOUL_SPEED) > 0 && !shared::rules::invulnerable(c.mode) && self.rng.d() < 0.04 {
                if let Some(st) = c.armor[3].as_mut() {
                    st.dur = st.dur.saturating_sub(1);
                    if st.dur == 0 {
                        c.armor[3] = None;
                    }
                    c.inv_dirty = true;
                }
            }
            if !shared::rules::invulnerable(c.mode) {
                // Fatigue, comme dans Minecraft : marcher et s'accroupir ne coutent rien ; courir au sol coute
                // 0,1 par bloc ; nager (ou marcher sous l'eau) 0,01 par bloc parcouru, en tous sens ; avancer
                // les pieds dans l'eau, 0,01 par bloc a plat. Les sauts sont comptes a part (`ClientMsg::Jump`).
                let flat = Vec3::new(p.x - q.x, 0.0, p.z - q.z).length();
                let whole = (p - q).length();
                let at = |dy: f64| [p.x.floor() as i32, (p.y + dy).floor() as i32, p.z.floor() as i32];
                let wet = |dy: f64| self.world.water(at(dy));
                if whole < 2.0 && c.riding.is_none() {
                    let (soleil, pluie) = ciel.get(id).copied().unwrap_or_default();
                    let repos = shared::usa::habits::fatigue(&c.armor, soleil, pluie || wet(0.1)) * c.repos_des_alpes(pluie);
                    c.exhaustion += repos * if wet(1.62) {
                        0.01 * whole
                    } else if wet(0.1) {
                        0.01 * flat
                    } else if c.on_ground && c.sprinting {
                        0.1 * flat
                    } else {
                        0.0
                    };
                }
                // La fatigue entame d'abord la saturation, puis la faim (en Paisible, la saturation seulement).
                // Comme dans Minecraft, quatre points au plus par tick.
                // (Un vrai corps compte ses efforts lui-meme : voir `organisme`.)
                let vrai = c.organisme.is_some();
                if c.exhaustion > 4.0 && !vrai {
                    c.exhaustion -= 4.0;
                    if c.saturation > 0.0 {
                        c.saturation = (c.saturation - 1.0).max(0.0);
                    } else if difficulty != shared::rules::PEACEFUL {
                        c.hunger = (c.hunger - 1.0).max(0.0);
                        c.stats_dirty = true;
                    }
                }
                // La vie qui remonte, comme dans Minecraft. Une partie peut la couper (UHC) : la faim, elle,
                // continue de blesser.
                //   - bien nourri (faim 20, saturation) : toutes les 0,5 s, min(saturation, 6) / 6 point, pour
                //     autant de fatigue ;
                //   - faim 18 ou plus : un point toutes les 4 s, pour 6 de fatigue ;
                //   - le ventre vide : un point perdu toutes les 4 s, sans descendre sous le plancher de la
                //     difficulte.
                let top = c.max_hp();
                let hurt = c.hp < top;
                if regen && c.saturation > 0.0 && hurt && c.hunger >= 20.0 {
                    c.regen_t += DT;
                    if c.regen_t >= 0.5 - 1e-9 {
                        let spent = c.saturation.min(6.0);
                        c.hp = (c.hp + spent / 6.0).min(top);
                        c.exhaustion += spent;
                        c.regen_t = 0.0;
                        c.stats_dirty = true;
                    }
                } else if regen && c.hunger >= if vrai { 6.0 } else { 18.0 } && hurt && c.organisme.as_deref().is_none_or(|o| o.eau() > 8.0) {
                    c.regen_t += DT;
                    if c.regen_t >= 4.0 - 1e-9 {
                        c.hp = (c.hp + 1.0).min(top);
                        c.exhaustion += 6.0;
                        c.regen_t = 0.0;
                        c.stats_dirty = true;
                    }
                } else if c.hunger <= 0.0 && !vrai {
                    c.regen_t += DT;
                    if c.regen_t >= 4.0 - 1e-9 {
                        if c.hp > shared::rules::starve_floor(difficulty) {
                            hurts.push((*id, 1.0, blessure::Dmg::Starve));
                        }
                        c.regen_t = 0.0;
                    }
                } else {
                    c.regen_t = 0.0;
                }
                // Paisible : chaque seconde un point de vie et un de saturation, chaque demi-seconde un point
                // de faim.
                if difficulty == shared::rules::PEACEFUL && regen {
                    if second {
                        if c.hp < top {
                            c.hp = (c.hp + 1.0).min(top);
                            c.stats_dirty = true;
                        }
                        if c.saturation < 20.0 {
                            c.saturation += 1.0;
                        }
                    }
                    if half && c.hunger < 20.0 {
                        c.hunger = (c.hunger + 1.0).min(20.0);
                        c.stats_dirty = true;
                    }
                }
                // Souffle : quinze secondes sous l'eau (dix bulles d'une seconde et demie), puis deux points de
                // degats par seconde. Hors de l'eau, il revient quatre fois plus vite qu'il ne part.
                c.inv_t -= DT;
                c.shield_off = (c.shield_off - DT).max(0.0);
                let head = [p.x.floor() as i32, (p.y + 1.62).floor() as i32, p.z.floor() as i32];
                let before = c.air;
                // Sous l'eau sans souffle de kappa : le souffle s'use ; dans une colonne de bulles, il revient.
                if self.world.liquid(head).is_some_and(|(b, m)| b == WATER && shared::awa::column(b, m).is_none()) && !c.effects.breathes_water() {
                    // G22 : le souffle de l'attribut (OXYGEN_BONUS, que la Respiration nourrit) espace la perte.
                    c.air -= AIR_PER_SECOND * DT / (1.0 + c.worn(shared::ench::RESPIRATION) as f64 + c.attrs.value(shared::zokusei::OXYGEN_BONUS, 0.0));
                    if c.air <= -AIR_PER_SECOND {
                        c.air = 0.0;
                        hurts.push((*id, 2.0, blessure::Dmg::Drown));
                    }
                } else {
                    c.air = (c.air + AIR_PER_SECOND * DT * 4.0).min(10.0);
                }
                if before.ceil() != c.air.ceil() {
                    c.stats_dirty = true;
                }
            }
            // Ce qui suit vaut aussi en creatif : les effets s'ecoulent, le feu brule (sans blesser), et le
            // vide tue tout le monde.
            let at = |dy: f64| [p.x.floor() as i32, (p.y + dy).floor() as i32, p.z.floor() as i32];
            let block = |dy: f64| self.world.liquid(at(dy)).map(|x| x.0);
            let in_lava = block(0.2) == Some(LAVA);
            let wet = block(0.2) == Some(WATER) || block(1.62) == Some(WATER) || rainy.contains(id);
            // La carapace de kappa : hors de l'eau, dix secondes de souffle sous l'eau, sans cesse rendues.
            if c.armor.first().copied().flatten().is_some_and(|st| st.id == items::KAPPA_SHELL) && block(1.62) != Some(WATER) {
                let left = c.effects.list.iter().find(|e| e.kind == shared::effects::WATER_BREATHING).map_or(0, |e| e.ticks);
                if left < 190 && left >= 0 && c.effects.add(shared::effects::Effect::new(shared::effects::WATER_BREATHING, 0, 200)) {
                    c.effects_dirty = true;
                }
            }
            // Effets de statut : leur action, puis leur decompte (voir `shared::effects`).
            let mut i = 0;
            while i < c.effects.list.len() {
                let e = &c.effects.list[i];
                if e.acts_now() {
                    let n = e.amp as f64 + 1.0;
                    match e.kind {
                        fx::REGENERATION if c.hp < c.max_hp() => {
                            c.hp = (c.hp + 1.0).min(c.max_hp());
                            c.stats_dirty = true;
                        }
                        fx::POISON if c.hp > 1.0 => hurts.push((*id, 1.0, blessure::Dmg::Magic)),
                        fx::WITHER => hurts.push((*id, 1.0, blessure::Dmg::Wither)),
                        fx::HUNGER => c.exhaustion += 0.005 * n,
                        fx::SATURATION => {
                            c.hunger = (c.hunger + n).min(20.0);
                            c.saturation = (c.saturation + 2.0 * n).min(c.hunger);
                            c.stats_dirty = true;
                        }
                        _ => {}
                    }
                }
                let (alive, shown) = c.effects.list[i].tick_down();
                c.effects_dirty |= shown;
                if alive {
                    i += 1;
                } else if c.effects.list.remove(i).kind == fx::ABSORPTION {
                    c.absorb = c.absorb.min(c.attrs.value(shared::zokusei::MAX_ABSORPTION, 0.0));
                    c.stats_dirty = true;
                }
            }
            // La lave : 4 points a chaque tick (l'invulnerabilite n'en laisse passer qu'une fois par
            // demi-seconde), et le joueur prend feu pour 15 secondes.
            if in_lava {
                hurts.push((*id, 4.0, blessure::Dmg::Lava));
                c.set_fire(300);
            }
            // En feu : un point toutes les 20 ticks (hors de la lave) ; l'eau eteint.
            if c.fire > 0 {
                if wet {
                    c.fire = 0;
                    c.stats_dirty = true;
                } else {
                    if c.fire % 20 == 0 && !in_lava {
                        hurts.push((*id, 1.0, blessure::Dmg::OnFire));
                    }
                    c.fire -= 1;
                    c.stats_dirty |= c.fire == 0;
                }
            }
            // Dans un kama : l'eau ou la neige eteint (un niveau de moins), la lave brule comme la lave.
            if let Some((k, km)) = kama.get(id) {
                if chaudron::kama_kind(*km) == chaudron::KAMA_LAVA {
                    hurts.push((*id, 4.0, blessure::Dmg::Lava));
                    c.set_fire(300);
                } else if c.fire > 0 {
                    c.fire = 0;
                    c.stats_dirty = true;
                    doused.push(*k);
                }
            }
            // Le cactus pique : 1 point (l'invulnerabilite n'en laisse passer qu'un par demi-seconde).
            if cactus.contains(id) {
                hurts.push((*id, 1.0, blessure::Dmg::Cactus));
            }
            if hot.contains(id) {
                hurts.push((*id, 1.0, blessure::Dmg::HotFloor));
            }
            if let Some(d) = campfire.get(id) {
                hurts.push((*id, *d, blessure::Dmg::InFire));
            }
            // Les epines du kokemomo : 1 point a qui y bouge d'au moins 0,003 bloc en x ou en z dans le tick.
            if thorns.contains(id) && ((p.x - q.x).abs() >= 0.003 || (p.z - q.z).abs() >= 0.003) {
                hurts.push((*id, 1.0, blessure::Dmg::Kokemomo));
            }
            // Dans le feu : 1 point (2 dans l'onibi), et l'on brule au moins 8 secondes.
            let flames = [block(0.2), block(1.2)];
            if flames.contains(&Some(blocks::FIRE)) || flames.contains(&Some(blocks::ONIBI)) {
                let soul = flames.contains(&Some(blocks::ONIBI));
                hurts.push((*id, if soul { 2.0 } else { 1.0 }, blessure::Dmg::InFire));
                c.set_fire(160);
            }
            // La chaleur de la Terre (decision 13) : deux fois par seconde, de plus en plus en descendant.
            if let Some(d) = chaleur.get(id) {
                hurts.push((*id, *d, blessure::Dmg::Chaleur));
            }
            // Dehors, au-dela de la marge de la bordure : 0,2 point par bloc de trop, au moins 1 (l'invulnerabilite
            // n'en laisse passer qu'un par demi-seconde).
            let out = border.hurt(p.x, p.z);
            if out > 0.0 {
                hurts.push((*id, out as f64, blessure::Dmg::Border));
            }
            // Le vide, 64 blocs sous le fond du monde : 4 points a chaque tick (que la demi-seconde d'invulnerabilite
            // espace), sans armure ni resistance.
            if p.y < shared::terre::sous_tout(dim, 64.0) {
                hurts.push((*id, 4.0, blessure::Dmg::Void));
            }
            // La tete dans un bloc plein (LivingEntity.baseTick, isInWall) : 1 point, a la meme cadence. On regarde la
            // tranche a hauteur des yeux, large de 0,8 fois le corps.
            if c.mode != shared::rules::SPECTATOR && c.riding.is_none() && c.sleeping.is_none() {
                let eye = p.y + (if c.sneaking { 1.27 } else if c.gliding { 0.4 } else { 1.62 }) * c.scale();
                let f = 0.24 * c.scale();
                let walled = [(-f, -f), (f, -f), (-f, f), (f, f)].iter().any(|(dx, dz)| {
                    let q = [(p.x + dx).floor() as i32, eye.floor() as i32, (p.z + dz).floor() as i32];
                    self.world.get(q).is_some_and(|(b, m)| blocks::opaque(b) && blocks::solid(b, m))
                });
                if walled {
                    hurts.push((*id, 1.0, blessure::Dmg::InWall));
                }
            }
            // La neige poudreuse (voir `shared::kori`) : le froid monte dedans et redescend dehors, sauf vetu de cuir ;
            // gele, un point toutes les 40 ticks ; qui y entre en feu s'y eteint, et elle fond.
            let powder = shared::kori::powder_at(|q| self.world.get(q).map_or(AIR, |x| x.0), [p.x, p.y, p.z], c.hw(), c.h());
            // Le grand froid de la Terre a deja compte les habits (`air`).
            let grand_froid = c.peau.froid >= 1.0 && dim == shared::terre::GLOBE;
            let can_freeze = !shared::rules::invulnerable(c.mode) && (grand_froid || !shared::kori::warm(&c.armor)) && self.tick >= c.chaud;
            let was = c.frozen;
            c.frozen = shared::kori::chill(c.frozen, powder.is_some() || transis.contains(id) || self.liens.geles.contains(id), can_freeze);
            if was / 10 != c.frozen / 10 || (was == 0) != (c.frozen == 0) || shared::kori::frozen(was) != shared::kori::frozen(c.frozen) {
                c.stats_dirty = true;
            }
            if shared::kori::frozen(c.frozen) && self.tick % shared::kori::FREEZE_EVERY == 0 {
                hurts.push((*id, shared::kori::FREEZE_DAMAGE, blessure::Dmg::Freeze));
            }
            if let Some(q) = powder.filter(|_| c.fire > 0) {
                c.fire = 0;
                c.stats_dirty = true;
                melted.push(q);
            }
        }
        for q in melted {
            if self.world.get(q).is_some_and(|(b, _)| b == shared::kori::KONAYUKI) {
                self.world.set(q, AIR, 0);
            }
        }
        for (id, amount, kind) in hurts {
            self.hurt(id, amount, kind, Vec3::ZERO, false, shared::proto::blow::PLAIN);
        }
        for k in doused {
            if let Some((blocks::KAMA, km)) = self.world.get(k) {
                self.world.set(k, blocks::KAMA, chaudron::kama_meta(chaudron::kama_kind(km), chaudron::kama_level(km).saturating_sub(1)));
            }
        }
        let dead: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && c.hp <= 0.0).map(|(id, _)| *id).collect();
        for id in dead {
            self.kill(id);
        }
    }

    fn kill(&mut self, id: u32) {
        self.close_window(id);
        if let Some(at) = self.clients.get(&id).filter(|c| !c.dead).map(|c| Vec3::from(c.pos)) {
            self.vibrate(at, shared::sasayaki::DIE, Some(sasayaki::Who::Player(id)));
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead {
            return;
        }
        c.dead = true;
        c.hp = 0.0;
        c.stats_dirty = true;
        c.death = Some([c.pos[0].floor() as i32, c.pos[1].floor() as i32, c.pos[2].floor() as i32, c.dim as i32]);
        c.inv_dirty = true;
        let dim = c.dim;
        // Les neutres pardonnent (ou non) ; ses perles disparaissent (G11).
        if dim == self.dim {
            self.neutrals_see_death(id);
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        // Comme Minecraft : 7 points par niveau, 100 au plus, en orbes la ou l'on tombe ; le reste est perdu.
        // La regle garder_inventaire garde tout : objets et experience.
        let keep = self.game.on(shared::gamerules::KEEP_INVENTORY);
        let dropped = if c.mode == shared::rules::SPECTATOR || keep { 0 } else { (shared::ench::level_of(c.xp).0 * 7).min(100) };
        if !keep {
            (c.xp, c.xp_dirty) = (0, true);
        }
        let pos = Vec3::from(c.pos) + Vec3::Y * 0.8;
        self.xp_due.push((Vec3::from(c.pos), dropped));
        // Malediction de disparition : l'objet s'efface au lieu de tomber.
        let stuff: Vec<Stack> = if keep {
            Vec::new()
        } else {
            c.inv
                .iter_mut()
                .chain(c.armor.iter_mut())
                .chain(std::iter::once(&mut c.offhand))
                .filter_map(|s| s.take())
                .filter(|st| st.ench.level(shared::ench::VANISHING_CURSE) == 0)
                .collect()
        };
        println!("{} est mort", c.name);
        let name = c.name.clone();
        // Charge de vent, Tissage, Suintement : ce que laisse sa mort (voir `mobs::kusuri`).
        let death_fx = crate::mobs::kusuri::DeathFx::of(&c.effects, Vec3::from(c.pos), 1.8, true);
        for st in stuff {
            let vel = Vec3::new(self.rng.d() - 0.5, 1.0 + self.rng.d(), self.rng.d() - 0.5) * 3.0;
            self.spawn_drop(pos, vel, st, 1.5);
        }
        if let Some(d) = death_fx {
            self.death_fx(d);
        }
        let now = self.tick;
        let message = self.clients.get(&id).map_or_else(|| format!("{name} meurt"), |c| sommeil::death_line(&name, &c.combat, now));
        if self.game.on(shared::gamerules::SHOW_DEATH_MESSAGES) {
            // Selon son equipe, tous, les siens, les autres ou personne ne le lisent (G12).
            self.announce_death(id, &message);
        }
        // L'ecran de mort : la cause et le score ; le score repart de zero a l'apparition suivante.
        if let Some(c) = self.clients.get_mut(&id) {
            c.send(ServerMsg::Died { message, score: c.score });
            c.score = 0;
        }
        // La mort revient au dernier joueur qui l'a frappe, s'il l'a fait dans les dix dernieres secondes.
        let killer_id = self.clients.get(&id).and_then(|c| c.hit_by).filter(|(_, at)| at.elapsed().as_secs_f64() < 10.0).map(|(k, _)| k).filter(|k| self.clients.contains_key(k));
        let killer = killer_id.and_then(|k| self.clients.get(&k)).map(|k| k.name.clone()).unwrap_or_default();
        // Le carnet : une mort de plus, le temps depuis la mort repart, et la creature qui l'a emporte ; le joueur qui
        // a frappe compte un joueur tue.
        let by_mob = self.clients.get(&id).and_then(|c| c.cause.as_ref()).and_then(|c| c.espece);
        if let Some(c) = self.clients.get_mut(&id) {
            c.kiroku.add(shared::kiroku::DEATHS, 1);
            c.kiroku.set(shared::kiroku::TIME_SINCE_DEATH, 0);
            if let Some(kind) = by_mob {
                c.kiroku.mob(kind, true);
            }
        }
        if let Some(k) = killer_id {
            self.stat(k, shared::kiroku::PLAYER_KILLS, 1);
        }
        // Tuer ou etre tue ouvre le rouleau de l'aventure.
        if by_mob.is_some() || killer_id.is_some() {
            self.emaki_event(id, shared::emaki::ev::KILL_ANY);
        }
        if let Some(k) = killer_id {
            self.emaki_event(k, shared::emaki::ev::KILL_ANY);
        }
        self.mod_event("death", Some(id), &[mods::Arg::S(killer)]);
        // La regle reapparition_immediate saute l'ecran de la mort.
        if self.game.on(shared::gamerules::IMMEDIATE_RESPAWN) {
            self.respawn(id);
        }
    }

    fn respawn(&mut self, id: u32) {
        let spawn = self.spawn;
        let Some(c) = self.clients.get_mut(&id) else { return };
        if !c.dead {
            return;
        }
        if self.rules.hardcore {
            // Mode extreme : pas de seconde vie. On revient en spectateur, la ou l'on est tombe.
            c.dead = false;
            c.hp = 20.0;
            c.hunger = 20.0;
            c.air = 10.0;
            return self.set_mode(id, shared::rules::SPECTATOR);
        }
        let _ = spawn;
        // Le point fixe par /apparition (G12) ; sinon un tōrō de rappel charge a Yomi, le futon ou le point
        // d'apparition du monde, avec le regard que lui donne /pointmonde.
        let forced = self.forced_spawn(id);
        let at_world = forced.is_none() && self.clients.get(&id).is_some_and(|c| c.home.is_none());
        let (spawn, to) = match forced {
            Some((p, d, _)) => (p, d),
            None => match self.anchor_respawn(id) {
                Some(at) => (at, tamashii::ANCHOR_DIM),
                None => self.respawn_point(id),
            },
        };
        let look = forced.map(|f| f.2).or(self.ordres.spawns.world_rot.filter(|_| at_world));
        if let (Some(r), Some(c)) = (look, self.clients.get_mut(&id)) {
            let (yaw, pitch) = ordres::from_mc(r);
            (c.yaw, c.pitch) = (yaw, pitch);
            c.send(ServerMsg::Look { yaw, pitch });
        }
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.cause = None;
        c.combat = Default::default();
        c.air = 10.0;
        c.dead = false;
        c.hp = 20.0;
        c.hunger = 20.0;
        c.saturation = 5.0;
        c.organisme = None;
        // La mort emporte les effets, le feu et l'absorption.
        c.effects_dirty |= c.effects.clear();
        (c.fire, c.absorb) = (0, 0.0);
        c.exhaustion = 0.0;
        // La mort remet a zero le temps sans repos.
        c.rest = 0;
        c.pos = spawn;
        c.prev = spawn;
        c.fall_peak = spawn[1];
        c.on_ground = true;
        c.moved = true;
        c.stats_dirty = true;
        if c.dim == to {
            c.send(ServerMsg::Teleport { pos: spawn });
            return;
        }
        // Mort dans un autre monde : retour a celui du point de reapparition.
        self.enter(to);
        self.move_to_dim(id, to, spawn);
    }

    // ---------------------------------------------------------------- boucle

    fn tick(&mut self) {
        let start = std::time::Instant::now();
        crate::chrono::debut();
        self.tick += 1;
        // G12 : `/rythme geler` : ni le temps, ni la meteo, ni les creatures, ni les blocs n'avancent (sauf un pas).
        self.frozen = self.frozen_now();
        let before = self.time;
        // La regle cycle_du_jour arrete le soleil.
        if self.game.on(shared::gamerules::ADVANCE_TIME) && !self.frozen {
            self.time = (self.time + 1.0 / (self.game.get(shared::gamerules::DUREE_DU_JOUR).max(1) as f64 * 60.0 * TPS as f64)).fract();
            if self.time < before {
                self.day += 1;
            }
        }
        if !self.frozen {
            self.tick_weather();
            crate::chrono::mark("tick_weather");
        }
        self.border_tick();
        crate::chrono::mark("border_tick");
        self.functions_tick();
        crate::chrono::mark("functions_tick");
        self.swirl_tick();
        crate::chrono::mark("swirl_tick");
        self.tab_tick();
        crate::chrono::mark("tab_tick");
        self.spectate_tick();
        crate::chrono::mark("spectate_tick");
        if self.tick % TPS as u64 == 5 {
            self.idle_tick();
            crate::chrono::mark("idle_tick");
        }
        // G12 : les criteres du tableau, le decor des noms.
        if self.tick % TPS as u64 == 3 {
            self.scores_tick();
            crate::chrono::mark("scores_tick");
        }
        if self.tick % TPS as u64 == 11 {
            self.check_connections();
            crate::chrono::mark("check_connections");
        }
        self.decor_tick();
        crate::chrono::mark("decor_tick");
        self.tick_sleep();
        crate::chrono::mark("tick_sleep");
        self.suivre_la_terre();
        for dim in self.opened() {
            let used = self.clients.values().any(|c| c.ready && c.dim == dim);
            let empty = self.empty.entry(dim).or_default();
            *empty = if used { 0 } else { empty.saturating_add(1) };
            self.asleep = *empty >= EMPTY_TICKS;
            self.enter(dim);
            if used || !self.world.chunks.is_empty() || !self.world.updates.is_empty() || !self.world.ticks.is_empty() {
                self.tick_realm();
                crate::chrono::mark("tick_realm");
                self.flush();
                crate::chrono::mark("flush");
            }
        }
        self.tick_hooks();
        crate::chrono::mark("tick_hooks");
        self.tick_gliders();
        crate::chrono::mark("tick_gliders");
        if self.tick % TPS as u64 == 7 {
            self.tell_hanabi();
            self.tell_plans();
            self.tell_ouvrages();
            self.tell_lots();
            crate::chrono::mark("tell_hanabi");
            self.tell_bearings();
            crate::chrono::mark("tell_bearings");
        }
        self.tick_veils();
        crate::chrono::mark("tick_veils");
        self.tick_portails();
        crate::chrono::mark("tick_portails");
        if self.mods.is_some() {
            for (dim, kind, skin, pos) in std::mem::take(&mut self.mod_deaths) {
                self.enter(dim);
                let word = shared::mods::with_mob(skin, |d| d.key.clone())
                    .unwrap_or_else(|| shared::commands::MOBS.iter().find(|m| m.1 == kind).map_or("creature", |m| m.0).to_string());
                self.mod_event("mob_death", None, &[mods::Arg::S(word), mods::Arg::N(pos.x), mods::Arg::N(pos.y), mods::Arg::N(pos.z)]);
            }
            self.enter(JAPON);
            self.mod_event("tick", None, &[]);
        }
        if self.tick % TPS as u64 == 13 {
            self.close_realms();
            crate::chrono::mark("close_realms");
        }
        if self.tick % TPS as u64 == 0 {
            self.dire_l_heure();
            self.dire_le_temps_de_la_terre();
        }
        if self.tick % (30 * TPS as u64) == 0 && !self.ordres.autosave_off {
            self.save_all();
            crate::chrono::mark("save_all");
        }
        crate::chrono::mark("sauvegarde et heure");
        crate::chrono::fin();
        // n° 120 : en auto, le partage du tick suivant se decide ici (voir `partage`).
        crate::partage::apres_tick(start.elapsed().as_secs_f32() * 1000.0);
    }

    /// La mini-planete (lot P6 du plan Terre) : les creatures et les objets sortis de leur face passent sur la
    /// voisine, comme le joueur (voir `shared::planete::mini::traverser`).
    fn planete_tick(&mut self) {
        use shared::planete::mini;
        if shared::terre::globe(self.dim) {
            // Ce qui tombe a deja pris sa chute ordinaire dans ce tick : on rend ce que la gravite d'ici n'a pas tire.
            let dim = self.dim;
            let rendu = |p: Vec3| (1.0 - shared::planete::profondeur::pesanteur(dim, p)) * DT;
            for m in self.mobs.iter_mut().filter(|m| m.vel.y < 0.0) {
                m.vel.y += 28.0 * rendu(m.pos);
            }
            for d in &mut self.drops {
                d.vel.y += 22.0 * rendu(d.pos);
            }
            return;
        }
        if !shared::terre::planete(self.dim) {
            return;
        }
        for m in &mut self.mobs {
            if let Some(t) = mini::traverser(m.pos) {
                (m.pos, m.vel, m.yaw) = (t.pos, t.m * m.vel, t.lacet(m.yaw));
            }
        }
        for d in &mut self.drops {
            if let Some(t) = mini::traverser(d.pos) {
                (d.pos, d.vel) = (t.pos, t.m * d.vel);
            }
        }
    }

    /// Un tick de la dimension active.
    fn tick_realm(&mut self) {
        self.tick_coutures();
        if shared::terre::fige(self.dim) && !self.frozen {
            self.tick_astral();
        } else if self.frozen {
            self.tick_survival();
        } else {
            self.tick_sim();
        }
        self.planete_tick();
        self.tick_presence();
    }

    /// Ce qui vit dans la dimension active : vehicules, blocs, creatures, objets (ce que gele `/rythme geler`).
    fn tick_sim(&mut self) {
        // n° 117 : une dimension sans joueur depuis `EMPTY_TICKS` ne fait plus vivre ses entites ; ses blocs (fours,
        // circuits, ticks programmes et aleatoires) continuent.
        if self.asleep {
            self.tick_blocks();
            crate::chrono::mark("tick_blocks");
            return;
        }
        self.tick_rockets();
        crate::chrono::mark("tick_rockets");
        self.tick_eyes();
        crate::chrono::mark("tick_eyes");
        self.tick_dojo();
        crate::chrono::mark("tick_dojo");
        self.gear_tick();
        crate::chrono::mark("gear_tick");
        // G105 : les anciens blocs accroches deviennent des entites ; chacune verifie qu'elle tient.
        self.settle_hangings();
        crate::chrono::mark("settle_hangings");
        self.tick_hanging();
        crate::chrono::mark("tick_hanging");
        if self.tick % TPS as u64 == 7 {
            self.check_lodestones();
            crate::chrono::mark("check_lodestones");
        }
        self.tick_ezu();
        crate::chrono::mark("tick_ezu");
        self.tick_furnaces();
        crate::chrono::mark("tick_furnaces");
        self.tick_brewers();
        crate::chrono::mark("tick_brewers");
        self.tick_clouds();
        crate::chrono::mark("tick_clouds");
        self.tick_irori();
        crate::chrono::mark("tick_irori");
        self.tick_drops();
        crate::chrono::mark("tick_drops");
        self.tick_orbs();
        crate::chrono::mark("tick_orbs");
        self.tick_survival();
        crate::chrono::mark("tick_survival");
        self.tick_leashes();
        crate::chrono::mark("tick_leashes");
        self.tick_attelages();
        self.tick_alpage();
        self.mener_les_corteges();
        self.tick_mobs();
        crate::chrono::mark("tick_mobs");
        self.tick_engins();
        self.tick_machines();
        crate::chrono::mark("tick_engins");
        self.place_attelages();
        self.tick_horaires();
        self.tick_trains();
        self.tick_telesieges();
        crate::chrono::mark("tick_horaires");
        self.tick_besaces();
        self.tick_bourgs();
        self.par_pays(|s| {
            s.tick_commune();
            s.tick_contes();
        });
        self.tick_du_pays();
        self.tick_jeux();
        self.tick_jeux_alpes();
        self.par_pays(Server::tick_passeurs);
        self.tick_tables();
        crate::chrono::mark("tick_commune");
        self.cram();
        crate::chrono::mark("cram");
        self.cart_push();
        self.tirer_les_wagons();
        self.tick_croisees();
        self.tick_liens();
        self.tick_horlogerie();
        self.tick_cordee();
        crate::chrono::mark("cart_push");
        self.orochi_bar();
        crate::chrono::mark("orochi_bar");
        self.tick_toro();
        crate::chrono::mark("tick_toro");
        self.tick_kanju();
        crate::chrono::mark("tick_kanju");
        self.tick_vibrations();
        crate::chrono::mark("tick_vibrations");
        self.tick_goke();
        crate::chrono::mark("tick_goke");
        self.tick_funki();
        crate::chrono::mark("tick_funki");
        self.tick_tempetes();
        self.tick_air();
        self.tick_corps();
        self.tick_vivres();
        crate::chrono::mark("tick_tempetes");
        self.tick_avalanches();
        crate::chrono::mark("tick_avalanches");
        self.tick_raids();
        crate::chrono::mark("tick_raids");
        self.tick_charges();
        crate::chrono::mark("tick_charges");
        self.tick_seats();
        crate::chrono::mark("tick_seats");
        self.steed_hud();
        crate::chrono::mark("steed_hud");
        self.tick_wagons();
        crate::chrono::mark("tick_wagons");
        self.tick_hives();
        crate::chrono::mark("tick_hives");
        if !self.trials.is_empty() {
            self.tick_trials();
            crate::chrono::mark("tick_trials");
        }
        if self.series.is_some() {
            self.tick_series();
            crate::chrono::mark("tick_series");
        }
        self.natural_spawn();
        crate::chrono::mark("natural_spawn");
        self.tick_gestes();
        crate::chrono::mark("tick_gestes");
        self.tick_projs();
        crate::chrono::mark("tick_projs");
        self.random_ticks();
        crate::chrono::mark("random_ticks");
        self.tick_updates();
        crate::chrono::mark("tick_updates");
        self.tick_falling();
        crate::chrono::mark("tick_falling");
        self.tick_circuits();
        crate::chrono::mark("tick_circuits");
        self.tick_primed();
        crate::chrono::mark("tick_primed");
        if self.tick % TPS as u64 == 0 {
            self.spawn_cycle();
            crate::chrono::mark("spawn_cycle");
            self.send_waypoints();
            crate::chrono::mark("send_waypoints");
            self.breed_cycle();
            crate::chrono::mark("breed_cycle");
            self.etable_cycle();
            crate::chrono::mark("etable_cycle");
        }
    }

    /// n° 117 : ce qui vit encore dans une dimension qui dort : ses blocs.
    fn tick_blocks(&mut self) {
        self.gear_tick();
        self.tick_furnaces();
        self.tick_brewers();
        self.tick_irori();
        self.tick_hives();
        self.random_ticks();
        self.tick_updates();
        self.tick_circuits();
    }

    fn tick_circuits(&mut self) {
        if self.tick % 2 != 0 {
            // Entre deux battements, ce qui a change (un levier, un bloc pose) se propage aussitot dans les fils.
            let rt = self.world.rt;
            self.signal_pass(rt);
        }
        if self.tick % 2 == 0 {
            self.tick_signal();
        }
        self.tick_shoves();
    }


    /// Ce qui suit les joueurs de la dimension active : fenetres, positions, chunks.
    fn tick_presence(&mut self) {
        // Ferme les fenetres dont le bloc a disparu ou est trop loin.
        let mut stale: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| {
                c.dim == self.dim
                    && c.window.pos().is_some_and(|p| {
                    let gone = !self.world.furnaces.contains_key(&p) && !self.world.chests.contains_key(&p);
                    let center = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                    gone || c.eye().distance(c.chez_lui(center)) > REACH + 2.0
                })
            })
            .map(|(id, _)| *id)
            .collect();
        // Et les coffres des vehicules partis, brises ou trop loin.
        stale.extend(
            self.clients
                .iter()
                .filter(|(_, c)| {
                    let (Win::Cart(v) | Win::Mount(v)) = c.window else { return false };
                    c.dim == self.dim && self.mobs.iter().find(|m| m.id == v && m.hp > 0.0).is_none_or(|m| c.eye().distance(c.chez_lui(m.pos)) > REACH + 2.0)
                })
                .map(|(id, _)| *id),
        );
        // Et les echanges dont le villageois s'est eloigne ou n'est plus.
        stale.extend(self.clients.iter().filter(|(_, c)| matches!(c.window, Win::Trade(_)) && c.dim == self.dim && self.trade_partner(c).is_none()).map(|(id, _)| *id));
        // Et l'autel, l'enclume, la meule et le metier dont le bloc n'est plus la, ou dont on s'est eloigne
        // (AbstractContainerMenu.stillValid).
        stale.extend(
            self.clients
                .iter()
                .filter(|(_, c)| {
                    let (p, bench) = match c.window {
                        Win::Enchant(p) => (p, blocks::ENCHANT_TABLE),
                        Win::Anvil(p) => (p, blocks::ANVIL),
                        Win::Grindstone(p) => (p, blocks::TOISHI),
                        Win::Loom(p) => (p, blocks::LOOM),
                        Win::Ishikiri(p) => (p, blocks::ISHIKIRI),
                        Win::Toro(p) => (p, shared::toro::TORO),
                        Win::Shinbitsu(p) => (p, shared::shinbitsu::SHINBITSU),
                        Win::Jumelle(p, _) => (p, self.world.get(p).map(|b| b.0).filter(|b| croisees::ouvre_une_paire(*b)).unwrap_or(shared::apport::MALLE_JUMELLE)),
                        Win::Kajiba(p) => (p, blocks::KAJIBA),
                        Win::Ezudai(p) => (p, shared::ezu::EZUDAI),
                        _ => return false,
                    };
                    let center = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                    c.dim == self.dim && (self.world.get(p).is_some_and(|(b, _)| b != bench) || c.eye().distance(c.chez_lui(center)) > REACH + 2.0)
                })
                .map(|(id, _)| *id),
        );
        for id in stale {
            self.close_window(id);
        }

        // Positions des joueurs.
        let dim = self.dim;
        crate::chrono::mark("presence : avant");
        self.dire_les_places();
        crate::chrono::mark("presence : les places");

        // Chunks : les plus proches d'abord. Sous la regle `spectateurs_explorent` coupee, un spectateur ne charge ni
        // ne cree rien : il ne recoit que les chunks deja en memoire (ChunkMap.skipPlayer).
        let mut ids: Vec<u32> = self.clients.keys().copied().collect();
        // Chacun son tour en premier : ce qu'un tick peut faire se partage.
        let premier = self.tick as usize % ids.len().max(1);
        ids.rotate_left(premier);
        let ghosts_explore = self.game.on(shared::gamerules::SPECTATORS_GENERATE_CHUNKS);
        self.world.cubes.sur_place = Default::default();
        for id in ids {
            let (center, view, ghost) = match self.clients.get(&id) {
                Some(c) if c.ready && c.dim == dim => (c.chunk(), c.view, c.mode == shared::rules::SPECTATOR && !ghosts_explore),
                _ => continue,
            };
            // Lot C3 : un monde cubique se charge en sphere, cube par cube.
            if self.world.cubique {
                self.vue_cubique(id, view, ghost);
                continue;
            }
            let mut wanted: Vec<(i32, (i32, i32))> = Vec::new();
            if shared::terre::planete(dim) {
                // La mini-planete se charge entiere : ses six faces sont loin l'une de l'autre dans le monde plat, mais
                // voisines sur la boule. Les plus proches sur la boule d'abord (en chunks, au carre).
                use shared::planete::mini;
                let c = &self.clients[&id];
                let ici = mini::monde(Vec3::from(c.pos));
                for key in mini::chunks() {
                    let centre = Vec3::new(key.0 as f64 * 16.0 + 8.0, ici.length(), key.1 as f64 * 16.0 + 8.0);
                    let d = ((mini::monde(centre) - ici).length() / 16.0).powi(2) as i32;
                    if !c.sent.contains(&key) {
                        wanted.push((d, key));
                    }
                }
            } else {
                let c = &self.clients[&id];
                for dz in -view..=view {
                    for dx in -view..=view {
                        let d = dx * dx + dz * dz;
                        let key = (center.0 + dx, center.1 + dz);
                        if d <= view * view && !c.sent.contains(&key) && (!ghost || self.world.chunks.contains_key(&key)) {
                            wanted.push((d, key));
                        }
                    }
                }
            }
            wanted.sort_unstable();
            // Les chunks tout autour du joueur viennent tout de suite (generes en parallele, on les attend) ; les
            // autres sont demandes a la reserve, qui les lit du disque ou les genere (n° 120 : jamais dans le fil du
            // jeu), et partent des qu'ils sont prets, sans faire attendre le jeu.
            self.world.take_generated();
            let near: Vec<(i32, i32)> = wanted.iter().filter(|w| w.0 <= 2).map(|w| w.1).take(CHUNKS_PER_TICK).collect();
            self.world.pregenerate(&near);
            // n° 135 : le rythme suit ce que la connexion du joueur absorbe : ce qui attend encore d'etre ecrit vers
            // lui (le reseau qui n'avance pas le retient). Une file vide en laisse partir trois fois plus.
            let budget = match &self.clients[&id] {
                c if c.stream.is_none() => CHUNKS_PER_TICK,
                c => match c.queued.load(std::sync::atomic::Ordering::Relaxed) {
                    q if q < 256 << 10 => 3 * CHUNKS_PER_TICK,
                    q if q < 1 << 20 => CHUNKS_PER_TICK,
                    q if q < 4 << 20 => 4,
                    _ => 1,
                },
            };
            // Et, comme Horizon (les lots de Minecraft), ce que le client dit pouvoir ranger : deux lots au plus sans
            // reponse, de la taille qu'il a demandee.
            let budget = match &self.clients[&id] {
                c if c.batches_out >= 2 && c.chunk_rate.is_some() => 0,
                c => c.chunk_rate.map_or(budget, |r| budget.min(r.max(1) as usize)),
            };
            let mut ready = Vec::with_capacity(budget);
            let mut looked = 0;
            for &(d, key) in &wanted {
                if ready.len() >= budget || looked >= 4 * budget {
                    break;
                }
                if self.world.generation.asked.contains(&key) {
                    continue;
                }
                looked += 1;
                if d <= 2 || self.world.at_hand(key) {
                    ready.push((d, key));
                } else if self.world.generation.asked.len() < 2 * CHUNKS_PER_TICK {
                    self.world.ask(key);
                }
            }
            if !ready.is_empty() {
                let c = self.clients.get_mut(&id).unwrap();
                c.batches_out += 1;
            }
            let batch = ready.len() as u16;
            for (_, key) in ready {
                // n° 84 : la fenetre du meme programme recoit une copie en memoire, ni encodee ni compressee.
                let msg = if self.clients.get(&id).is_some_and(|c| c.same_process) {
                    let ticket = shared::solo::deposer(self.world.ensure(key).c.clone());
                    ServerMsg::ChunkShared { cx: key.0, cz: key.1, ticket }
                } else {
                    ServerMsg::Chunk { cx: key.0, cz: key.1, data: Vec::clone(&self.world.encoded(key)) }
                };
                let c = self.clients.get_mut(&id).unwrap();
                c.sent.insert(key);
                c.send(msg);
                // Ses creatures a leur place du moment : leurs pas n'etaient pas envoyes tant que le joueur n'avait
                // pas le chunk.
                let c = &self.clients[&id];
                for m in self.mobs.iter().filter(|m| (m.pos.x.floor() as i32 >> 4, m.pos.z.floor() as i32 >> 4) == key) {
                    c.send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw });
                }
            }
            let c = self.clients.get_mut(&id).unwrap();
            if batch > 0 {
                c.send(ServerMsg::ChunkBatch { n: batch });
            }
            let far = if shared::terre::planete(dim) { i32::MAX } else { (view + 2) * (view + 2) };
            // Les chunks trop loin s'oublient. Comptes dans la file comme tout message (`Client::send`) : le fil
            // d'ecriture les en retire, et un message non compte faisait passer la file sous zero, donc a une taille
            // immense, et le joueur etait deconnecte (« Connexion au serveur perdue » en se deplacant).
            let mut gone = Vec::new();
            c.sent.retain(|&(cx, cz)| {
                let (dx, dz) = ((cx - center.0) as i64, (cz - center.1) as i64);
                let keep = dx * dx + dz * dz <= far as i64;
                if !keep {
                    gone.push((cx, cz));
                }
                keep
            });
            // n° 32 de l'audit Horizon : tous ceux du tick en un message.
            match gone.len() {
                0 => {}
                1 => c.send(ServerMsg::Unload { cx: gone[0].0, cz: gone[0].1 }),
                _ => c.send(ServerMsg::UnloadMany { list: gone.clone() }),
            }
            // n° 46 : l'anneau lointain, quand les vrais chunks ne pressent pas (rien parti ce tick, la file courte).
            if shared::terre::jour(dim) && !shared::terre::planete(dim) && !self.world.cubique {
                // Un chunk sorti de la vue peut avoir change pendant que le joueur l'avait : il repart au loin.
                for k in gone {
                    c.far_sent.remove(&k);
                    c.far_queue.push(k);
                }
                let idle = batch == 0 && c.queued.load(std::sync::atomic::Ordering::Relaxed) < 256 << 10;
                self.far_ring(id, center, view, idle);
            }
        }
        self.world.far_changed.clear();
        self.world.cubes.toits_changes.clear();
        crate::chrono::mark("presence : les cubes");
        self.envoyer_horizon();

        if self.tick % TPS as u64 == 0 {
            let clients = &self.clients;
            let forced = &self.ordres.forced;
            if self.world.cubique {
                let tick = self.tick;
                self.world.cubes.tenus.retain(|_, t| *t + 100 > tick);
                // Les cubes que quelqu'un voit, une fois pour tous : chercher joueur par joueur coutait leur nombre au carre.
                let vus: rustc_hash::FxHashSet<[i32; 3]> = clients.values().filter(|c| c.dim == dim).flat_map(|c| c.cubes.iter().copied()).collect();
                let mut tenus: HashSet<[i32; 3]> = self.world.cubes.tenus.keys().copied().collect();
                tenus.extend(self.world.cubes.derriere.iter().filter(|(k, _)| vus.contains(*k)).flat_map(|(_, v)| v.iter().copied()));
                for k in &tenus {
                    self.world.charger_cube(*k);
                }
                self.world.decharger_cubes(|k| tenus.contains(k) || vus.contains(k) || forced.contains(&(dim, k[0], k[2])));
            } else {
                self.world.unload_unused(|key| forced.contains(&(dim, key.0, key.1)) || clients.values().any(|c| c.dim == dim && c.sent.contains(key)));
            }
            crate::chrono::mark("presence : decharger");
        }
    }

    /// Dit aux autres ou est chaque joueur qui a bouge. Sur la Terre, ou mille joueurs peuvent etre partout, ceux qui sont a
    /// plus de mille blocs ne l'apprennent que toutes les cinq secondes : chacun pour chacun, a chaque pas, coutait leur
    /// nombre au carre.
    fn dire_les_places(&mut self) {
        const PRES: f64 = 1024.0;
        let (dim, tick, globe) = (self.dim, self.tick, shared::terre::globe(self.dim));
        // Dans l'espace (d'une face a l'autre aussi, on est pres ou loin), ranges par case de mille blocs : ses voisins se
        // trouvent sans regarder tout le monde.
        let espace: HashMap<u32, Vec3> = self.clients.iter().filter(|(_, c)| globe && c.ready && c.dim == dim).map(|(id, c)| (*id, shared::planete::globe::monde(Vec3::from(c.pos)))).collect();
        let case = |p: Vec3| (p / PRES).floor().as_i64vec3().to_array();
        let mut cases: HashMap<[i64; 3], Vec<(u32, Vec3)>> = HashMap::new();
        for (id, p) in &espace {
            cases.entry(case(*p)).or_default().push((*id, *p));
        }
        // Un joueur dit sa place : aux siens s'il vient de bouger, aux lointains quand vient son tour.
        let disent: Vec<(u32, [f64; 3], bool, bool)> = self
            .clients
            .iter_mut()
            .filter(|(_, c)| c.ready && c.dim == dim && c.mode != shared::rules::SPECTATOR)
            .filter_map(|(id, c)| {
                let pres = std::mem::take(&mut c.moved);
                c.moved_loin |= pres && globe;
                let loin = c.moved_loin && (tick + *id as u64) % (5 * TPS as u64) == 0;
                c.moved_loin &= !loin;
                (pres || loin).then_some((*id, c.pos, pres, loin))
            })
            .collect();
        for (id, pos, pres, loin) in disent {
            let voisins: Option<Vec<u32>> = espace.get(&id).map(|p| {
                let c = case(*p);
                (0..27)
                    .filter_map(|k| cases.get(&[c[0] + k % 3 - 1, c[1] + k / 3 % 3 - 1, c[2] + k / 9 - 1]))
                    .flatten()
                    .filter(|(autre, q)| *autre != id && p.distance_squared(*q) <= PRES * PRES)
                    .map(|v| v.0)
                    .collect()
            });
            if !loin && voisins.as_ref().is_some_and(|v| v.is_empty()) {
                continue;
            }
            let c = &self.clients[&id];
            self.broadcast_a(ServerMsg::PlayerPos { id, pos, yaw: c.yaw, pitch: c.pitch }, |autre, _| autre != id && if voisins.as_ref().is_some_and(|v| !v.contains(&autre)) { loin } else { pres });
        }
    }

    /// n° 46 de l'audit Horizon, l'anneau lointain : les chunks sauves (ceux que le monde a changes) au-dela de la
    /// vue du joueur, jusqu'a `FAR_RING` chunks, les plus proches d'abord, `FAR_PER_TICK` par tick quand rien ne
    /// presse ; lus tels quels, jamais charges ni simules. Son terrain lointain les montre a la place de la graine.
    fn far_ring(&mut self, id: u32, center: (i32, i32), view: i32, idle: bool) {
        let outside = |k: &(i32, i32)| {
            let (dx, dz) = (k.0 - center.0, k.1 - center.1);
            let d = dx * dx + dz * dz;
            d > view * view && d <= FAR_RING * FAR_RING
        };
        let changed = std::mem::take(&mut self.world.far_changed);
        let Some(c) = self.clients.get_mut(&id) else { return };
        for &k in &changed {
            if c.far_sent.remove(&k) || (c.far_at.is_some() && outside(&k)) {
                c.far_queue.push(k);
            }
        }
        let moved = c.far_at.map_or(true, |a| (a.0 - center.0).abs().max((a.1 - center.1).abs()) > 8);
        if moved {
            let sent = c.far_sent.clone();
            let mut list: Vec<(i32, (i32, i32))> =
                self.world.saved_chunks().iter().filter(|k| outside(k) && !sent.contains(k)).map(|&k| ((k.0 - center.0).pow(2) + (k.1 - center.1).pow(2), k)).collect();
            list.sort_unstable_by_key(|e| std::cmp::Reverse(*e));
            let c = self.clients.get_mut(&id).unwrap();
            c.far_queue = list.into_iter().map(|e| e.1).collect();
            c.far_at = Some(center);
        }
        self.world.far_changed = changed;
        if !idle {
            return;
        }
        for _ in 0..FAR_PER_TICK {
            let Some(c) = self.clients.get_mut(&id) else { return };
            let Some(k) = c.far_queue.pop() else { return };
            if c.far_sent.contains(&k) || c.sent.contains(&k) || !outside(&k) || !self.world.saved_chunks().contains(&k) {
                continue;
            }
            let c = self.clients.get_mut(&id).unwrap();
            c.far_sent.insert(k);
            if let Some(data) = self.world.far_data(k) {
                self.clients[&id].send(ServerMsg::FarChunk { cx: k.0, cz: k.1, data });
            }
        }
    }

    /// Envoie aux clients tout ce qui a change depuis le dernier appel.
    fn flush(&mut self) {
        // Les meules posees ou cassees (voir `fromage`).
        self.suivre_les_meules();
        // Ce que portent les tanas se voit : leur parure suit leur contenu, avant que les conteneurs s'oublient.
        self.shelf_art();
        self.shodana_sync();
        // n° 127 : un chunk qui change en masse dans le tick (un remplissage, une explosion) part en entier, encode une
        // fois, plutot qu'un message par bloc et par joueur.
        let changes = std::mem::take(&mut self.world.changes);
        let mut per: HashMap<(i32, i32), usize> = HashMap::new();
        for (pos, ..) in &changes {
            *per.entry((pos[0] >> 4, pos[2] >> 4)).or_default() += 1;
            self.world.encoded.remove(&(pos[0] >> 4, pos[2] >> 4));
        }
        // Lot C4 : dans un monde cubique, ce sont les cubes changes en masse qui partent entiers.
        let bulk: HashSet<(i32, i32)> = per.into_iter().filter(|(k, n)| *n >= BULK_CHANGES && self.world.chunks.contains_key(k) && !self.world.cubique).map(|(k, _)| k).collect();
        let mut par_cube: HashMap<[i32; 3], usize> = HashMap::new();
        if self.world.cubique {
            for (pos, ..) in &changes {
                *par_cube.entry(crate::cubes::cle_de(*pos)).or_default() += 1;
            }
        }
        let cubes_entiers: HashSet<[i32; 3]> = par_cube.into_iter().filter(|(k, n)| *n >= BULK_CHANGES && self.world.cube_charge(*k)).map(|(k, _)| k).collect();
        for &k in &cubes_entiers {
            let data = self.world.octets_cube(k);
            for c in self.clients.values() {
                if c.dim == self.dim && c.cubes.contains(&k) {
                    c.send(ServerMsg::Cube { cx: k[0], cy: k[1], cz: k[2], data: Vec::clone(&data) });
                }
            }
        }
        for &key in &bulk {
            let data = self.world.encoded(key);
            for c in self.clients.values() {
                if c.dim == self.dim && c.sent.contains(&key) {
                    c.send(ServerMsg::Chunk { cx: key.0, cz: key.1, data: Vec::clone(&data) });
                }
            }
        }
        for (pos, b, m) in changes {
            let key = (pos[0] >> 4, pos[2] >> 4);
            if bulk.contains(&key) || cubes_entiers.contains(&crate::cubes::cle_de(pos)) {
                continue;
            }
            for c in self.clients.values() {
                if c.dim == self.dim && c.sent.contains(&key) {
                    c.send(ServerMsg::BlockChange { pos, b, m });
                }
            }
        }
        // Les parures (les motifs des bannieres), apres les blocs qui les portent.
        for (pos, art) in std::mem::take(&mut self.world.art_changes) {
            let key = (pos[0] >> 4, pos[2] >> 4);
            for c in self.clients.values() {
                if c.dim == self.dim && c.sent.contains(&key) {
                    c.send(ServerMsg::Art { pos, art });
                }
            }
        }
        // Les blocs qu'un poussoir vient de deplacer glissent, apres leur arrivee.
        for (pos, d, b, m) in std::mem::take(&mut self.world.slides) {
            let key = (pos[0] >> 4, pos[2] >> 4);
            for c in self.clients.values() {
                if c.dim == self.dim && c.sent.contains(&key) {
                    c.send(ServerMsg::Slide { pos, d, b, m });
                }
            }
        }
        // Les ecrits (le texte des panneaux), de meme.
        for (pos, text) in std::mem::take(&mut self.world.text_changes) {
            let key = (pos[0] >> 4, pos[2] >> 4);
            for c in self.clients.values() {
                if c.dim == self.dim && c.sent.contains(&key) {
                    c.send(ServerMsg::Text { pos, text: text.clone() });
                }
            }
        }
        for (id, pos, back) in std::mem::take(&mut self.sign_due) {
            if let Some(c) = self.clients.get(&id).filter(|c| c.editing == Some(pos)) {
                c.send(ServerMsg::EditSign { pos, back });
            }
        }
        // Un conteneur qui change peut faire bouger une balance onmyo : seul le reseau autour de lui se recalcule (un
        // four allume changeait a chaque tick et faisait recalculer tout le circuit charge).
        self.world.signal_spots.extend(self.cont_dirty.iter().copied());
        let dirty = std::mem::take(&mut self.cont_dirty);
        // Tenues qui ont change : tout le monde doit voir la nouvelle.
        let mut gear = Vec::new();
        for (id, c) in self.clients.iter_mut().filter(|(_, c)| c.ready) {
            let (worn, held, off, art, head) = (c.armor.map(|s| s.map_or(0, |st| st.id)), c.held().unwrap_or(0), c.offhand.map_or(0, |st| st.id), c.held_art(), c.head_art());
            if worn != c.gear_sent || held != c.held_sent || off != c.off_sent || art != c.art_sent || head != c.head_sent {
                (c.gear_sent, c.held_sent, c.off_sent, c.art_sent, c.head_sent) = (worn, held, off, art, head);
                gear.push(ServerMsg::Gear { id: *id, armor: worn, held, off, art, head });
            }
            let trims = c.armor.map(shared::makie::code);
            if trims != c.trims_sent {
                c.trims_sent = trims;
                gear.push(ServerMsg::Trims { id: *id, mob: false, trims });
            }
            let tints = c.armor.map(shared::somekawa::code);
            if tints != c.tints_sent {
                c.tints_sent = tints;
                gear.push(ServerMsg::Tints { id: *id, mob: false, tints });
            }
        }
        for msg in gear {
            self.broadcast_all(msg, None);
        }
        for (at, points) in std::mem::take(&mut self.xp_due) {
            // Une haha-goke proche recueille l'experience des morts (D15h).
            if !self.goke_bloom(at, points) {
                self.spawn_xp(at, points);
            }
        }
        // Devant un autel, ce qui change dans les cases change ce qu'il propose.
        let altars: Vec<(u32, [i32; 3])> = self.clients.iter().filter(|(_, c)| c.inv_dirty).filter_map(|(id, c)| if let Win::Enchant(at) = c.window { Some((*id, at)) } else { None }).collect();
        for (id, at) in altars {
            let (offers, shelves) = self.altar_offers(id, at);
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Offers { offers, shelves });
            }
        }
        // Ce qui change dans les sacs : les exploits « avoir » (inventory_changed).
        let changed: Vec<u32> = self.clients.iter().filter(|(_, c)| c.inv_dirty && c.ready).map(|(id, _)| *id).collect();
        for id in changed {
            self.numeroter(id);
            self.emaki_inventory(id);
        }
        let mut looks: Vec<(u32, u8, u8)> = Vec::new();
        // G13 : les objets nouveaux dans les mains de chacun, qui lui apprennent des recettes.
        let mut taught: Vec<(u32, Vec<shared::items::Id>)> = Vec::new();
        let limited = self.game.on(shared::gamerules::LIMITED_CRAFTING);
        for (id, c) in self.clients.iter_mut() {
            if c.inv_dirty {
                c.inv_dirty = false;
                let stacks: Vec<Slot> = c.inv.iter().chain(&c.craft).chain([&c.cursor, &c.offhand]).copied().collect();
                let fresh: Vec<shared::items::Id> = stacks.iter().chain(c.armor.iter()).flatten().map(|s| s.id).filter(|i| c.recueil_seen.insert(*i)).collect();
                if !fresh.is_empty() {
                    taught.push((*id, fresh));
                }
                nafuda::tell((&self.books, &self.names, &self.bags, &self.jubako), c, stacks.iter());
                c.send(ServerMsg::Inventory {
                    inv: c.inv.to_vec(),
                    armor: c.armor.to_vec(),
                    cursor: c.cursor,
                    craft: c.craft.to_vec(),
                    craft_out: match c.window {
                        Win::Enchant(_) | Win::Anvil(_) => None,
                        Win::Grindstone(_) => shared::ench::grind(c.craft[0], c.craft[1]).map(|g| g.0),
                        Win::Loom(_) => shared::nobori::woven(c.craft[0], c.craft[1], c.loom),
                        Win::Ishikiri(_) => shared::ishikiri::result(c.craft[0], c.cut),
                        Win::Kajiba(_) => shared::kajiba::result(c.craft[0], c.craft[1], c.craft[2]),
                        Win::Ezudai(_) => shared::ezu::table(c.craft[0], c.craft[1], c.craft[0].and_then(|m| self.maps.all.get(&(m.art as u32))).map(|m| (m.data.scale, m.data.locked))),
                        _ => craft::result_at(&c.craft, self.world.graine().deep(), c.poste).filter(|_| !limited || recueil::may_craft(c)),
                    },
                    offhand: c.offhand,
                });
                // Le shinbitsu ouvert : ses cases suivent l'inventaire.
                if let Win::Shinbitsu(_) = c.window {
                    let slots = c.ender.clone();
                    nafuda::tell((&self.books, &self.names, &self.bags, &self.jubako), c, slots.iter());
                    c.send(ServerMsg::Container { slots, progress: [0.0; 2] });
                }
            }
            if c.xp_dirty {
                c.xp_dirty = false;
                let (level, progress) = shared::ench::level_of(c.xp);
                c.send(ServerMsg::Xp { level, progress });
            }
            // G16 : sans saturation, les onigiris du client tremblent (Gui.renderFood).
            let empty = c.saturation <= 0.0;
            if empty != c.sat_empty {
                c.sat_empty = empty;
                c.send(ServerMsg::Starving { empty });
            }
            // La saturation et l'epuisement, pour les extensions : au dixieme pres, quatre fois par seconde au plus.
            if self.tick % 5 == 0 {
                let now = [(c.saturation as f32 * 10.0).round() / 10.0, (c.exhaustion as f32 * 10.0).round() / 10.0];
                if now != c.told_satiety {
                    c.told_satiety = now;
                    c.send(ServerMsg::Satiety { saturation: now[0], exhaustion: now[1] });
                }
            }
            if c.stats_dirty {
                c.stats_dirty = false;
                c.send(ServerMsg::Stats { hp: c.hp.max(0.0), hunger: c.hunger, air: c.air, absorb: c.absorb, fire: c.fire > 0, frozen: c.frozen });
            }
            if c.effects_dirty {
                c.effects_dirty = false;
                c.send(ServerMsg::Effects { list: c.effects.shown() });
                // La vie renforcee finie, la vie redescend au plafond.
                if c.hp > c.max_hp() {
                    c.hp = c.max_hp();
                    c.stats_dirty = true;
                }
                let look = (c.effects.has(shared::effects::INVISIBILITY) as u8) | ((c.effects.has(shared::effects::GLOWING) as u8) << 1);
                if look != c.look {
                    looks.push((*id, look ^ c.look, look));
                    c.look = look;
                }
            }
            // La malle jumelle ouverte, quel que soit le monde d'ou l'on y touche.
            if let Win::Jumelle(_, k) = c.window {
                if dirty.contains(&cle_jumelle(k)) {
                    if let Some(v) = self.vie.malles.get(&k) {
                        nafuda::tell((&self.books, &self.names, &self.bags, &self.jubako), c, v.iter());
                        c.send(ServerMsg::Container { slots: v.clone(), progress: [0.0; 2] });
                    }
                }
            }
            if c.dim != self.dim {
                continue;
            }
            match c.window {
                Win::Furnace(p) if dirty.contains(&p) => {
                    if let Some(f) = self.world.furnaces.get(&p) {
                        let flame = if f.burn_max > 0.0 { (f.burn / f.burn_max).clamp(0.0, 1.0) } else { 0.0 };
                        c.send(ServerMsg::Container {
                            slots: vec![f.input, f.fuel, f.output],
                            progress: [flame, f.cook / shared::ro::duree(self.world.bloc_de(p), f.input.map(|s| s.id))],
                        });
                    }
                }
                Win::Chest(p) if rangement::chest_parts(&self.world, p).iter().any(|q| dirty.contains(q)) => {
                    if self.world.chests.contains_key(&p) {
                        let slots = rangement::all_slots(&self.world, p);
                        nafuda::tell((&self.books, &self.names, &self.bags, &self.jubako), c, slots.iter());
                        c.send(ServerMsg::Container { slots, progress: [0.0; 2] });
                    }
                }
                Win::Cart(v) | Win::Mount(v) if dirty.contains(&wagons::cargo_key(v)) => {
                    if let Some(ch) = self.world.cargo.get(&v) {
                        c.send(ServerMsg::Container { slots: ch.clone(), progress: [0.0; 2] });
                    }
                }
                Win::Brewing(p) if dirty.contains(&p) => {
                    if let Some(ch) = self.world.chests.get(&p) {
                        // La chaleur qui reste, et l'avancement de l'infusion.
                        let (fuel, time) = self.world.brewers.get(&p).copied().unwrap_or((0, 0));
                        let brew = if time > 0 { 1.0 - time as f64 / shared::potion::BREW_TICKS as f64 } else { 0.0 };
                        c.send(ServerMsg::Container { slots: ch.clone(), progress: [fuel as f64 / shared::potion::FUEL_USES as f64, brew] });
                    }
                }
                _ => {}
            }
        }
        // Invisible, visible, lumineux ou non : les autres le voient.
        for (id, fresh) in taught {
            let cooks: Vec<shared::items::Id> = fresh.iter().copied().filter(|i| craft::smelt(*i).is_some()).collect();
            let lessons: Vec<usize> = fresh.into_iter().flat_map(shared::recueil::taught_by).collect();
            self.recueil_learn(id, lessons, cooks, true);
        }
        for (id, changed, look) in looks {
            if changed & 1 != 0 {
                self.act(id, if look & 1 != 0 { act::VEIL } else { act::UNVEIL });
            }
            if changed & 2 != 0 {
                self.act(id, if look & 2 != 0 { act::GLOW } else { act::UNGLOW });
            }
        }
    }

    fn save_player(&self, id: u32) {
        self.save_kiroku(id);
        self.save_emaki(id);
        self.save_recueil(id);
        let Some(c) = self.clients.get(&id).filter(|c| c.ready) else { return };
        let Some(path) = self.world.player_file(&c.account) else { return };
        // Un joueur mort reapparaitra au point de depart, en pleine forme.
        let save = if c.dead {
            let pos = c.home.unwrap_or(self.spawn);
            let dim = if c.home.is_some() { c.home_dim } else { self.naissance };
            // Mort, il garde les bases de ses attributs, pas leurs modificateurs (ServerPlayer.restoreFrom).
            let traits = shared::zokusei::Traits { attrs: shared::zokusei::Attrs { base: c.attrs.base.clone(), mods: Default::default() }, icon: c.icon.clone(), ..Default::default() }.encode();
            PlayerSave { warning: c.warning, ender: c.ender.clone(), death: c.death, home_dim: c.home_dim, traits, credits: c.credits, ..PlayerSave::base(pos, 20.0, 20.0, c.inv.iter().chain(c.armor.iter()).chain(std::iter::once(&c.offhand)).copied().collect(), c.home, lieu::de(dim, c.mode), 0) }
        } else {
            PlayerSave {
                pos: c.pos,
                hp: c.hp,
                hunger: c.hunger,
                inv: c.inv.iter().chain(c.armor.iter()).chain(std::iter::once(&c.offhand)).copied().collect(),
                home: c.home,
                dim: lieu::de(c.dim, c.mode),
                xp: c.xp,
                saturation: c.saturation,
                exhaustion: c.exhaustion,
                air: c.air,
                effects: c.effects.clone(),
                fire: c.fire,
                absorb: c.absorb,
                rest: c.rest,
                warning: c.warning,
                ender: c.ender.clone(),
                death: c.death,
                home_dim: c.home_dim,
                traits: shared::zokusei::Traits { attrs: c.kept_attrs(), icon: c.icon.clone(), corps: c.organisme.as_deref().map(|o| o.en_nombres()).unwrap_or_default(), ..Default::default() }.encode(),
                credits: c.credits,
            }
        };
        match encode_player(&save) {
            Some(data) => disque::ecrire_en_gardant_plus_tard(path, data),
            None => eprintln!("Echec de la sauvegarde de {}", c.name),
        }
    }

    fn save_all(&mut self) {
        // G16 : l'indicateur de sauvegarde des joueurs.
        for c in self.clients.values() {
            c.send(ServerMsg::Saving);
        }
        // Ce qui a change de monde s'ecrit d'un bloc (voir `disque::fin_ensemble`).
        let ensemble = self.save_dir.clone().filter(|_| std::mem::take(&mut self.traverse));
        if ensemble.is_some() {
            disque::debut_ensemble();
        }
        // Rien ne doit rester dans une grille ou un curseur au moment d'ecrire.
        let ids: Vec<u32> = self.clients.keys().copied().collect();
        for id in &ids {
            self.save_player(*id);
        }
        let back = self.dim;
        for dim in self.opened() {
            self.enter(dim);
            self.save_realm();
        }
        self.enter(back);
        self.save_portails();
        self.save_vie();
        if let Some(d) = ensemble {
            disque::fin_ensemble(&d);
        }
        self.save_books();
        self.save_plans();
        self.save_ouvrages();
        self.save_lots();
        self.save_jubako();
        self.save_names();
        self.save_bags();
        self.save_hanabi();
        self.save_ezu();
        if let (Some(host), Some(dir)) = (&self.mods, &self.save_dir) {
            host.save(dir);
        }
    }

    /// Cherche un point d'apparition sur la terre ferme pres de l'origine.
    fn find_spawn(&mut self) -> [f64; 3] {
        let terre = self.naissance;
        if shared::terre::globe(terre) {
            return self.berceau("").unwrap_or([0.5, 170.0, 0.5]);
        }
        let seed = shared::terre::graine(self.world.graine(), terre);
        // Un monde tatami : au milieu du premier chunk, sur ses couches (ou sur la plate-forme du vide).
        if let Some(y) = shared::sekai::flat_spawn_of(seed).filter(|_| terre == JAPON) {
            return [8.5, y as f64 + 1.05, 8.5];
        }
        // G15 : le monde-grotte : sur un sol de pierre, sous trois blocs d'air, sous son toit.
        if seed.kind() == shared::sekai::GROTTE && terre == JAPON {
            for i in 0..400 {
                let (x, z) = (8 + i * 13, 8 + (i * 7) % 31);
                let d = shared::chikei::column_density(seed, x, z);
                if let Some(y) = (40..shared::sekai::ROOF - 12).rev().find(|&y| d[y as usize] > 0.0 && (1..=3).all(|k| d[(y + k) as usize] <= 0.0)) {
                    let chunk = gen::generate(terre, seed, x >> 4, z >> 4);
                    let (lx, lz) = ((x & 15) as usize, (z & 15) as usize);
                    if chunk.get(lx, y as usize, lz) == blocks::STONE && (1..=3).all(|k| chunk.get(lx, y as usize + k, lz) == blocks::AIR) {
                        return [x as f64 + 0.5, y as f64 + 1.05, z as f64 + 0.5];
                    }
                }
            }
        }
        let clouds = seed.kind() == shared::sekai::NUAGES;
        // G57 : en generation 4, comme Minecraft (ServerLevel.setInitialSpawn) : le chunk du point vise
        // (`gen::spawn_target`), puis en spirale ses voisins a cinq chunks au plus ; dans chacun, colonne par colonne
        // (x puis z), la premiere ou l'on tient (`gen::respawn_y`).
        if seed.gen() >= 4 && !clouds {
            let (tx, tz) = gen::spawn_target(seed);
            let (ccx, ccz) = (tx >> 4, tz >> 4);
            let (mut j, mut k, mut l, mut i1) = (0i32, 0i32, 0i32, -1i32);
            for _ in 0..121 {
                if (-5..=5).contains(&j) && (-5..=5).contains(&k) {
                    let chunk = gen::generate(terre, seed, ccx + j, ccz + k);
                    for lx in 0..16usize {
                        for lz in 0..16usize {
                            if let Some(y) = gen::respawn_y(|y| (chunk.get(lx, y, lz), chunk.m[shared::chunk::idx(lx, y, lz)])) {
                                return [((ccx + j) * 16 + lx as i32) as f64 + 0.5, y as f64 + 0.05, ((ccz + k) * 16 + lz as i32) as f64 + 0.5];
                            }
                        }
                    }
                }
                if j == k || (j < 0 && j == -k) || (j > 0 && j == 1 - k) {
                    (l, i1) = (-i1, l);
                }
                j += l;
                k += i1;
            }
        }
        for i in 0..400 {
            let (x, z) = (8 + i * 13, 8 + (i * 7) % 31);
            let (h, _) = gen::column(seed, x, z);
            if h > seed.sea() + 1 && (h < 160 || clouds) {
                // Sur le sol nu : ni au sommet d'un arbre, ni sur un toit, ni au bord d'une grotte.
                let chunk = gen::generate(terre, seed, x >> 4, z >> 4);
                let (lx, lz, y) = ((x & 15) as usize, (z & 15) as usize, h as usize);
                let ground = matches!(chunk.get(lx, y, lz), blocks::GRASS | blocks::SAND | blocks::SNOW | blocks::DIRT | blocks::STONE);
                if ground && chunk.top(lx, lz) == Some(y) && y + 3 < H {
                    return [x as f64 + 0.5, y as f64 + 1.05, z as f64 + 0.5];
                }
            }
        }
        [8.5, 170.0, 8.5]
    }
}

impl Server {
    /// Aide au developpement : EPICUBE_DEMO=construction dresse devant le joueur les blocs de charpente et de
    /// maconnerie (demi-blocs, marches, palissade, cloisons shoji, echelle, tatamis).
    fn demo_construction(&mut self) {
        use shared::blocks::*;
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let put = |srv: &mut Server, x: i32, dy: i32, z: i32, b: B, m: u8| {
            let p = [o[0] + x, o[1] + dy, o[2] + z];
            srv.world.ensure((p[0] >> 4, p[2] >> 4));
            srv.world.set(p, b, m);
        };
        for z in -8..=12 {
            for x in -1..=13 {
                put(self, x, -1, z, GRASS, 0);
                for dy in 0..9 {
                    put(self, x, dy, z, AIR, 0);
                }
            }
        }
        // Demi-blocs des cinq matieres, puis un double et un demi-bloc du haut.
        let slabs = [PLANK_SLAB, STONE_SLAB, COBBLE_SLAB, KAWARA_SLAB, VERMILION_SLAB];
        let stairs = [PLANK_STAIRS, STONE_STAIRS, COBBLE_STAIRS, KAWARA_STAIRS, VERMILION_STAIRS];
        for (k, b) in slabs.into_iter().enumerate() {
            put(self, 2 * k as i32, 0, 0, b, 0);
        }
        put(self, 10, 0, 0, PLANK_SLAB, 2);
        put(self, 12, 1, 0, STONE_SLAB, 1);
        // Marches des cinq matieres, tournees vers le joueur, et une marche renversee.
        for (k, b) in stairs.into_iter().enumerate() {
            put(self, 2 * k as i32, 0, 2, b, 2);
        }
        put(self, 10, 1, 2, STONE_STAIRS, 2 | 4);
        // Un escalier de sanctuaire qui monte sur une terrasse.
        for (k, x) in (0..4).enumerate() {
            for dy in 0..k as i32 {
                put(self, 12, dy, 2 + x, STONE, 0);
            }
            put(self, 12, k as i32, 2 + x, STONE_STAIRS, 2);
        }
        // Une palissade en equerre, une cloison shoji entre deux poteaux.
        for x in 0..6 {
            put(self, x, 0, 5, PALISADE, 0);
        }
        for z in 6..8 {
            put(self, 5, 0, z, PALISADE, 0);
        }
        for dy in 0..2 {
            put(self, 7, dy, 5, PLANKS, 0);
            put(self, 11, dy, 5, PLANKS, 0);
            for x in 8..11 {
                put(self, x, dy, 5, SHOJI, 0);
            }
        }
        // Un mur, une echelle de corde contre lui ; des tatamis croises.
        for x in 0..3 {
            for dy in 0..4 {
                put(self, x, dy, 10, PLANKS, 0);
            }
        }
        for dy in 0..4 {
            put(self, 1, dy, 9, ROPE_LADDER, 3 << 1);
        }
        for x in 7..11 {
            for z in 7..10 {
                put(self, x, 0, z, TATAMI, ((x + z) & 1) as u8);
            }
        }
        self.world.updates.clear();
        // Le joueur arrive devant la vitrine, tourne vers elle.
        self.spawn = [o[0] as f64 + 6.5, o[1] as f64, o[2] as f64 - 4.5];
    }
}

/// Ce qui, pose sur le chemin de terre battue, le refait terre : un bloc qui arrete les corps, hors des minces (dalles,
/// sceaux, tapis, bougies).
fn path_crushed_by(b: blocks::B, m: u8) -> bool {
    use blocks::Shape;
    blocks::solid(b, m) && !matches!(blocks::shape(b), Shape::Thin | Shape::Mat | Shape::Candle | Shape::Flat | Shape::Cross)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// n° 140 : un monde prepare pendant les menus sert au depart s'il n'a pas change ; un fichier modifie depuis
    /// (ici ses regles) le fait reconstruire.
    #[test]
    fn monde_prepare_pendant_les_menus() {
        // Un vrai serveur sans mods vide leur liste pour tout le programme.
        let _alone = mods::ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!("epicube-pret-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let mut h = spawn_local(11, Some(dir.clone()), Vec::new()).unwrap();
        h.stop();
        assert!(dir.join("monde.bin").exists());
        let attendre = || {
            let t = Instant::now();
            while pret::PRET.lock().unwrap().as_ref().is_some_and(|p| p.empreinte.lock().unwrap().is_none()) {
                assert!(t.elapsed() < Duration::from_secs(60), "la preparation n'aboutit pas");
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        preparer(dir.clone(), 11, Vec::new);
        attendre();
        // Une autre graine ou un autre monde : pas celui-la.
        assert!(pret::prendre(Some(&dir), 12).is_none());
        preparer(dir.clone(), 11, Vec::new);
        attendre();
        let p = pret::prendre(Some(&dir), 11).expect("le monde prepare sert");
        let _ = p.go.send(None);
        let _ = p.join.join();
        // Ses regles changent dans les menus : le monde prepare ne sert plus.
        preparer(dir.clone(), 11, Vec::new);
        attendre();
        std::thread::sleep(Duration::from_millis(20));
        std::fs::write(dir.join("regles.txt"), "mode=1\n").unwrap();
        assert!(pret::prendre(Some(&dir), 11).is_none());
        // Et le depart complet par le monde prepare fonctionne : on y entre, on le quitte.
        preparer(dir.clone(), 11, Vec::new);
        attendre();
        let mut h = spawn_local(11, Some(dir.clone()), Vec::new()).unwrap();
        assert!(pret::PRET.lock().unwrap().is_none(), "le monde prepare a ete pris");
        let mut s = TcpStream::connect(("127.0.0.1", h.port)).unwrap();
        shared::proto::write_msg(&mut s, &ClientMsg::Hello { version: PROTOCOL_VERSION, name: "Pret".into(), view: 2, account: None, platform: Default::default() }).unwrap();
        let mut r = BufReader::new(s);
        let welcomed = (0..200).any(|_| matches!(read_msg::<_, ServerMsg>(&mut r), Ok(ServerMsg::Welcome { .. })));
        assert!(welcomed, "le serveur prepare accueille le joueur");
        h.stop();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Un joueur qui s'eloigne fait oublier des chunks (`Unload`) : chacun compte dans sa file d'envoi, comme tout
    /// message. Le fil d'ecriture retire ce que chaque message pese ; un message non compte faisait passer la file
    /// sous zero, donc a une taille immense, et le joueur etait deconnecte (« Connexion au serveur perdue »).
    #[test]
    fn la_file_compte_les_chunks_oublies() {
        let mut srv = Server::new(7, None);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 120.0, 0.5]);
        c.ready = true;
        c.view = 2;
        srv.clients.insert(1, c);
        for _ in 0..20 {
            srv.tick_presence();
        }
        // Loin : les premiers chunks s'oublient.
        srv.clients.get_mut(&1).unwrap().pos = [400.5, 120.0, 0.5];
        for _ in 0..20 {
            srv.tick_presence();
        }
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Unload { .. } | ServerMsg::UnloadMany { .. })), "des chunks oublies");
        let weighed: usize = msgs.iter().map(weight).sum();
        assert_eq!(srv.clients[&1].queued.load(std::sync::atomic::Ordering::Relaxed), weighed);
    }

    /// n° 135 de l'audit Horizon : les chunks partent par lots, chacun suivi de sa fin ; un client qui a repondu une
    /// fois recoit la taille demandee, et rien de plus tant que deux lots attendent sa reponse.
    #[test]
    fn les_chunks_partent_par_lots_accuses() {
        let mut srv = Server::new(7, None);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 120.0, 0.5]);
        c.ready = true;
        // Les cinq chunks autour du joueur, faits sur place a la demande.
        c.view = 1;
        srv.clients.insert(1, c);
        let chunks = |rx: &std::sync::mpsc::Receiver<ServerMsg>| {
            let msgs: Vec<ServerMsg> = rx.try_iter().collect();
            let n = msgs.iter().filter(|m| matches!(m, ServerMsg::Chunk { .. } | ServerMsg::ChunkShared { .. })).count();
            let ends: Vec<u16> = msgs.iter().filter_map(|m| if let ServerMsg::ChunkBatch { n } = m { Some(*n) } else { None }).collect();
            (n, ends)
        };
        srv.on_msg(1, ClientMsg::ChunkAck { per_tick: 2 });
        srv.tick_presence();
        assert_eq!(chunks(&rx), (2, vec![2]), "un lot de la taille demandee, et sa fin");
        srv.tick_presence();
        assert_eq!(chunks(&rx), (2, vec![2]));
        srv.tick_presence();
        assert_eq!(chunks(&rx), (0, vec![]), "deux lots sans reponse : on attend");
        srv.on_msg(1, ClientMsg::ChunkAck { per_tick: 2 });
        srv.tick_presence();
        assert_eq!(chunks(&rx), (1, vec![1]), "le dernier chunk");
    }

    /// n° 46 de l'audit Horizon : les chunks sauves au-dela de la vue partent au loin, une fois, et de nouveau quand
    /// ils changent ; jamais ceux de la vue, ni ceux que le monde n'a pas touches.
    #[test]
    fn l_anneau_lointain_envoie_les_chunks_sauves() {
        let dir = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../target/essais-anneau-lointain"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut srv = Server::new(7, Some(dir.clone()));
        let mark = |srv: &mut Server, key: (i32, i32), b: blocks::B| {
            srv.world.ensure(key);
            srv.world.set([key.0 * 16 + 3, 300, key.1 * 16 + 5], b, 0);
            srv.world.unload_unused(|k| *k != key);
        };
        mark(&mut srv, (20, 0), blocks::STONE);
        mark(&mut srv, (1, 0), blocks::STONE);
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 120.0, 0.5]);
        c.ready = true;
        c.view = 2;
        srv.clients.insert(1, c);
        let far = |srv: &mut Server| {
            let mut got = Vec::new();
            for _ in 0..30 {
                srv.tick_presence();
                for m in rx.try_iter() {
                    if let ServerMsg::FarChunk { cx, cz, data } = m {
                        got.push(((cx, cz), shared::chunk::Chunk::decode(&data).map(|c| c.get(3, 300, 5))));
                    }
                }
            }
            got
        };
        assert_eq!(far(&mut srv), vec![((20, 0), Some(blocks::STONE))], "le chunk sauve au loin, pas celui de la vue");
        assert_eq!(far(&mut srv), vec![], "une seule fois");
        mark(&mut srv, (20, 0), blocks::GOLD_BLOCK);
        assert_eq!(far(&mut srv), vec![((20, 0), Some(blocks::GOLD_BLOCK))], "de nouveau quand il change");
        disque::attendre();
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Lot F6 : la pipette prend dans le sac en survie, cree en creatif, ne cree rien en survie.
    #[test]
    fn the_pick_block_swaps_and_creates() {
        let mut srv = Server::new(7, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv = [None; 36];
        c.inv[0] = Some(Stack::new(items::SEEDS, 4));
        c.inv[20] = Some(Stack::new(blocks::STONE, 30));
        c.sel = 0;
        srv.clients.insert(1, c);
        // Survie : la pierre du sac vient dans la case tenue, les graines prennent sa place.
        srv.on_msg(1, ClientMsg::PickItem { id: blocks::STONE });
        let c = &srv.clients[&1];
        assert_eq!((c.inv[0].map(|s| (s.id, s.n)), c.inv[20].map(|s| s.id)), (Some((blocks::STONE, 30)), Some(items::SEEDS)));
        // Rien a prendre en survie : rien ne change.
        srv.on_msg(1, ClientMsg::PickItem { id: items::CARROT_ITEM });
        assert!(items::find_slot(&srv.clients[&1].inv, items::CARROT_ITEM).is_none());
        // Creatif : une carotte neuve dans la case tenue ; la pierre part dans une case libre du sac.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        srv.on_msg(1, ClientMsg::PickItem { id: items::CARROT_ITEM });
        let c = &srv.clients[&1];
        assert_eq!(c.inv[0].map(|s| (s.id, s.n)), Some((items::CARROT_ITEM, 1)));
        assert_eq!(items::find_slot(&c.inv, blocks::STONE).map(|k| k >= 9), Some(true));
    }

    #[test]
    fn drops_merge_and_burn() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([8 + dx, 300, 8 + dz], blocks::STONE, 0);
                for dy in 1..=3 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        // Deux pierres pres l'une de l'autre n'en font qu'une pile ; une troisieme, loin, reste seule.
        srv.spawn_drop(Vec3::new(8.5, 301.0, 8.5), Vec3::ZERO, Stack::new(blocks::COBBLE as items::Id, 3), 5.0);
        srv.spawn_drop(Vec3::new(8.9, 301.0, 8.6), Vec3::ZERO, Stack::new(blocks::COBBLE as items::Id, 5), 5.0);
        srv.spawn_drop(Vec3::new(11.5, 301.0, 8.5), Vec3::ZERO, Stack::new(blocks::COBBLE as items::Id, 1), 5.0);
        for _ in 0..4 {
            srv.tick_drops();
        }
        let mut n: Vec<u8> = srv.drops.iter().map(|d| d.stack.n).collect();
        n.sort();
        assert_eq!(n, vec![1, 8]);
        assert!((srv.drops.iter().find(|d| d.stack.n == 8).unwrap().pos.x - 8.9).abs() < 1e-6, "versee dans la plus grande");
        // Le feu consume un objet en cinq ticks ; la lave en deux ; le tamahagane n'y craint rien.
        srv.drops.clear();
        srv.world.set([5, 301, 5], blocks::FIRE, 0);
        srv.world.set([11, 301, 11], LAVA, 0);
        srv.spawn_drop(Vec3::new(5.5, 301.0, 5.5), Vec3::ZERO, Stack::new(items::COAL, 1), 5.0);
        srv.spawn_drop(Vec3::new(11.5, 301.0, 11.5), Vec3::ZERO, Stack::new(items::COAL, 1), 5.0);
        srv.spawn_drop(Vec3::new(11.5, 301.0, 11.5), Vec3::ZERO, Stack::new(items::TAMAHAGANE, 1), 5.0);
        srv.tick_drops();
        assert_eq!(srv.drops.len(), 3);
        srv.tick_drops();
        assert_eq!(srv.drops.len(), 2, "la lave a pris le charbon");
        for _ in 0..3 {
            srv.tick_drops();
        }
        assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<_>>(), vec![items::TAMAHAGANE]);
        // Une explosion fait sauter les objets a decouvert ; l'etoile d'Orochi y resiste.
        srv.drops.clear();
        srv.spawn_drop(Vec3::new(7.5, 301.0, 8.5), Vec3::ZERO, Stack::new(items::COAL, 1), 5.0);
        srv.spawn_drop(Vec3::new(9.5, 301.0, 8.5), Vec3::ZERO, Stack::new(items::OROCHI_HOSHI, 1), 5.0);
        srv.explode(Vec3::new(8.5, 301.5, 8.5), 1.0);
        assert_eq!(srv.drops.iter().map(|d| d.stack.id).collect::<Vec<_>>(), vec![items::OROCHI_HOSHI]);
    }

    /// n° 117 : sans joueur depuis 300 ticks, une dimension gardee chargee (chunk force) ne fait plus vivre ses
    /// entites ; ses blocs, si.
    #[test]
    fn an_empty_world_sleeps_after_300_ticks() {
        let mut srv = Server::new(7, None);
        srv.ordres.forced.insert((0, 0, 0));
        srv.world.ensure((0, 0));
        srv.world.set([8, 300, 8], blocks::STONE, 0);
        srv.world.set([8, 301, 8], AIR, 0);
        srv.spawn_drop(Vec3::new(8.5, 301.0, 8.5), Vec3::ZERO, Stack::new(blocks::COBBLE as items::Id, 1), 5.0);
        for _ in 0..200 {
            srv.tick();
        }
        srv.enter(0);
        let young = srv.drops[0].age;
        assert!(young > 0.0, "l'objet vit tant que le monde ne dort pas");
        for _ in 0..200 {
            srv.tick();
        }
        srv.enter(0);
        let old = srv.drops[0].age;
        assert!(old > young && old < young + 150.0, "{young} puis {old} : il dort apres 300 ticks");
        for _ in 0..50 {
            srv.tick();
        }
        srv.enter(0);
        assert_eq!(srv.drops[0].age, old);
    }

    #[test]
    fn physics_is_exact_at_the_world_border() {
        // Une dalle a 29 999 000 blocs de l'origine : la ou un flottant simple avance par pas de 2 blocs.
        let far = shared::WORLD_BORDER as i32 - 984;
        let mut srv = Server::new(7, None);
        srv.world.ensure((far >> 4, far >> 4));
        let y = 320;
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.set([far + dx, y, far + dz], blocks::STONE, 0);
            }
        }
        // Un objet lache un quart de bloc a cote du centre retombe exactement sur la dalle, sans glisser.
        let start = Vec3::new(far as f64 + 0.25, y as f64 + 4.0, far as f64 + 0.75);
        srv.spawn_drop(start, Vec3::ZERO, Stack::new(items::COAL, 1), 5.0);
        for _ in 0..80 {
            srv.tick_drops();
        }
        let p = srv.drops[0].pos;
        assert!((p.y - (y as f64 + 1.0)).abs() < 1e-6, "pose sur la dalle : y = {}", p.y);
        assert!((p.x - start.x).abs() < 1e-6 && (p.z - start.z).abs() < 1e-6, "tombe droit : {p:?}");
        // Une creature y marche par petits pas, pas par bonds de deux blocs.
        srv.spawn_mob(shared::mobs::COW, Vec3::new(far as f64 + 0.5, y as f64 + 1.0, far as f64 + 0.5), 0.0, 10.0);
        let mut steps = Vec::new();
        let mut last = srv.mobs[0].pos;
        for _ in 0..200 {
            srv.tick_mobs();
            let now = srv.mobs[0].pos;
            steps.push((now.x - last.x).hypot(now.z - last.z));
            last = now;
        }
        assert!(steps.iter().all(|d| *d < 0.5), "aucun bond : {:?}", steps.iter().cloned().fold(0.0, f64::max));
        assert!((last.y - (y as f64 + 1.0)).abs() < 1e-6 || last.y < y as f64, "elle tient sur la dalle (ou en est tombee)");

        // La bordure ne se franchit pas.
        let (tx, rx) = mpsc::channel();
        let edge = shared::WORLD_BORDER - 2.0;
        let mut c = Client::new(tx, [edge, y as f64 + 1.0, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.on_pos(1, [edge + 5.0, y as f64 + 1.0, 0.5], 0.0, 0.0, true);
        assert!(srv.clients[&1].pos[0] <= shared::WORLD_BORDER);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Teleport { .. })));
        srv.on_pos(1, [edge + 1.0, y as f64 + 1.0, 0.5], 0.0, 0.0, true);
        assert_eq!(srv.clients[&1].pos[0], edge + 1.0, "juste avant la bordure, on avance librement");
    }

    #[test]
    fn ping_is_echoed_with_server_pace() {
        let mut srv = Server::new(7, None);
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [0.5, 200.0, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.on_msg(1, ClientMsg::Ping { t: 123_456 });
        let (t, tps, mspt) = rx
            .try_iter()
            .find_map(|m| match m {
                ServerMsg::Pong { t, tps, mspt } => Some((t, tps, mspt)),
                _ => None,
            })
            .expect("le serveur repond aussitot");
        assert_eq!(t, 123_456, "l'horodatage revient tel quel");
        assert!(tps > 0.0 && tps <= 40.0 && mspt >= 0.0);
    }

    #[test]
    fn ping_is_answered_before_entering() {
        // La liste des parties mesure le ping sans se presenter.
        let mut srv = Server::new(7, None);
        let (tx, rx) = mpsc::channel();
        srv.clients.insert(1, Client::new(tx, [0.5, 200.0, 0.5]));
        srv.on_msg(1, ClientMsg::Ping { t: 9 });
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Pong { t: 9, .. })));
    }

    #[test]
    fn old_player_files_still_load() {
        // Fichier d'avant la double precision : memes champs, en f32, sans en-tete.
        let inv: Vec<Slot> = vec![Some(Stack::new(items::COAL, 5)); 36];
        let old = bincode::serialize(&([10.5f32, 70.0f32, -3.25f32], 17.0f32, 12.0f32, inv.clone(), Some([1.0f32, 2.0f32, 3.0f32]), 1u8)).unwrap();
        let p = read_player(&old).expect("ancien format");
        assert_eq!((p.pos, p.hp, p.hunger, p.dim), ([10.5, 70.0, -3.25], 17.0, 12.0, 1));
        assert_eq!(p.home, Some([1.0, 2.0, 3.0]));
        assert_eq!(p.inv, inv);
        // Reecrit, il porte l'en-tete et garde toute la precision, meme tres loin de l'origine.
        let far = PlayerSave { pos: [29_999_900.125, 140.0, -29_999_900.875], ..p };
        let data = encode_player(&far).unwrap();
        assert!(data.starts_with(PLAYER_MAGIC));
        // Le format d'avant les effets (VX65) se relit aussi.
        let v5 = bincode::serialize(&(far.pos, far.hp, far.hunger, far.inv.clone(), far.home, far.dim as u8, 7u32)).unwrap();
        let p5 = read_player(&[SAVE_MAGIC.to_vec(), v5].concat()).expect("format VX65");
        assert_eq!((p5.xp, p5.air, p5.effects.list.len()), (7, 10.0, 0));
        assert_eq!(read_player(&data).unwrap().pos, [29_999_900.125, 140.0, -29_999_900.875]);
        // Le temps sans repos se garde ; le format d'avant (VX66) se relit sans lui.
        let tired = PlayerSave { rest: 80_000, absorb: 2.0, ..read_player(&data).unwrap() };
        assert_eq!(read_player(&encode_player(&tired).unwrap()).map(|p| (p.rest, p.absorb)), Some((80_000, 2.0)));
        // L'avertissement des sakebi-goke se garde ; le format d'avant (VX67) se relit sans lui.
        let warned = PlayerSave { warning: shared::sasayaki::Warning { level: 3, cooldown: 0, calm: 40 }, ..read_player(&data).unwrap() };
        assert_eq!(read_player(&encode_player(&warned).unwrap()).map(|p| p.warning.level), Some(3));
        let v7 = bincode::serialize(&(far.pos, far.hp, far.hunger, far.inv.clone(), far.home, far.dim as u8, 7u32, 3.0f64, 1.0f64, 9.0f64, shared::effects::Effects::default(), 0i32, 2.0f64, 500u32)).unwrap();
        let p7 = read_player(&[PLAYER_MAGIC_V7.to_vec(), v7].concat()).expect("format VX67");
        assert_eq!((p7.rest, p7.warning.level), (500, 0));
        let v6 = bincode::serialize(&(far.pos, far.hp, far.hunger, far.inv.clone(), far.home, far.dim as u8, 7u32, 3.0f64, 1.0f64, 9.0f64, shared::effects::Effects::default(), 0i32, 2.0f64)).unwrap();
        let p6 = read_player(&[PLAYER_MAGIC_V6.to_vec(), v6].concat()).expect("format VX66");
        assert_eq!((p6.xp, p6.saturation, p6.air, p6.absorb, p6.rest), (7, 3.0, 9.0, 2.0, 0));
        // Un fichier illisible n'est pas pris pour un joueur.
        assert!(read_player(&[1, 2, 3]).is_none());
        // G21 : le generique deja vu se garde ; le format d'avant (VX72) se relit sans lui, ses attributs compris.
        let seen = PlayerSave { credits: true, traits: "x".into(), ..read_player(&data).unwrap() };
        assert_eq!(read_player(&encode_player(&seen).unwrap()).map(|p| p.credits), Some(true));
        let body = bincode::serialize(&PlayerSave { credits: false, ..read_player(&data).unwrap() }).unwrap();
        // Le corps d'un VX73 sans son dernier octet (le booleen) est exactement un VX72.
        let p12 = read_player(&[PLAYER_MAGIC_V12.to_vec(), body[..body.len() - 1].to_vec()].concat()).expect("format VX72");
        assert!(!p12.credits);
        assert_eq!(p12.pos, [29_999_900.125, 140.0, -29_999_900.875]);
    }

    #[test]
    fn click_rules() {
        let dirt = |n| Some(Stack::new(blocks::DIRT as shared::items::Id, n));
        // Clic droit sur une pile : on en prend la moitie arrondie au-dessus.
        let (mut t, mut cur) = (dirt(5), None);
        slot_click(&mut t, &mut cur, true, false);
        assert_eq!((t, cur), (dirt(2), dirt(3)));
        // Clic droit avec une pile en main : on en pose un seul.
        slot_click(&mut t, &mut cur, true, false);
        assert_eq!((t, cur), (dirt(3), dirt(2)));
        // Clic gauche : fusion limitee a 64.
        let (mut t, mut cur) = (dirt(60), dirt(10));
        slot_click(&mut t, &mut cur, false, false);
        assert_eq!((t, cur), (dirt(64), dirt(6)));
        // Case de sortie : impossible d'y poser.
        let (mut t, mut cur) = (None, dirt(1));
        slot_click(&mut t, &mut cur, false, true);
        assert_eq!((t, cur), (None, dirt(1)));
    }
}

#[cfg(test)]
mod sim_tests {
    use super::*;
    use shared::blocks::*;
    use shared::mobs as mk;

    /// Serveur sans reseau, avec une dalle de pierre en l'air pour experimenter.
    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> (u32, Receiver<ServerMsg>) {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        (1, rx)
    }

    /// n° 93 : chaque cube simple (`blocks::plain_cube`) que le client pose d'avance, le serveur le pose exactement
    /// ainsi (meme bloc, metadonnee 0, rien d'autre autour), quel que soit le regard et la face visee ; et vise avec
    /// un bloc en main, il ne fait rien d'autre que laisser poser contre lui. Le serveur renvoie l'etat de la case.
    #[test]
    fn les_cubes_simples_se_posent_comme_le_client_le_predit() {
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 - 2.5]);
        srv.clients.get_mut(&id).unwrap().mode = shared::rules::CREATIVE;
        let mut items_of: Vec<(items::Id, B)> = (0..shared::registre::PAYS).filter_map(|i| items::place_block(i).filter(|&b| plain_cube(b)).map(|b| (i, b))).collect();
        items_of.sort();
        assert!(items_of.len() > 50, "{} cubes simples", items_of.len());
        let stone_item = (0..shared::registre::PAYS).find(|&i| items::place_block(i) == Some(STONE)).unwrap();
        let mut wrong = Vec::new();
        // Dessus de la dalle, et le flanc de son bord.
        let tries = [([c[0], c[1], c[2]], [c[0], c[1] + 1, c[2]]), ([c[0] + 3, c[1], c[2]], [c[0] + 4, c[1], c[2]])];
        for &(item, b) in &items_of {
            for (k, &(pos, place)) in tries.iter().enumerate() {
                for yaw in [0.0f64, 1.6, 3.1, 4.7] {
                    {
                        let cl = srv.clients.get_mut(&id).unwrap();
                        cl.inv[cl.sel] = Some(Stack::new(item, 64));
                        (cl.yaw, cl.pitch, cl.window) = (yaw, -0.6, Win::None);
                    }
                    srv.world.updates.clear();
                    while rx.try_recv().is_ok() {}
                    let hit = [128u8, if k == 0 { 255 } else { 64 }, 128];
                    srv.on_msg(id, ClientMsg::Use { target: Some((pos, place)), hit });
                    let got = srv.world.get(place);
                    let echoed = rx.try_iter().any(|m| matches!(m, ServerMsg::BlockChange { pos: q, .. } if q == place));
                    let neighbours_ok = shared::signal::DIRS6.iter().all(|d| {
                        let q = shared::signal::add(place, *d);
                        q == pos || srv.world.get(q).is_some_and(|(x, _)| x == AIR || x == STONE)
                    });
                    if got != Some((b, 0)) || !echoed || !neighbours_ok || srv.clients[&id].window != Win::None {
                        wrong.push(format!("{b} ({}) : {got:?}, renvoi {echoed}, voisins {neighbours_ok}", items::name(item)));
                    }
                    srv.world.set(place, AIR, 0);
                    for d in shared::signal::DIRS6 {
                        let q = shared::signal::add(place, d);
                        if q != pos && srv.world.get(q).is_some_and(|(x, _)| x != STONE) {
                            srv.world.set(q, AIR, 0);
                        }
                    }
                }
            }
            // Vise avec un bloc en main, il laisse poser contre lui (pas de fenetre, pas d'usage).
            let target = [c[0] + 1, c[1] + 1, c[2]];
            srv.world.set(target, b, 0);
            {
                let cl = srv.clients.get_mut(&id).unwrap();
                cl.inv[cl.sel] = Some(Stack::new(stone_item, 64));
                cl.window = Win::None;
            }
            let above = [target[0], target[1] + 1, target[2]];
            srv.on_msg(id, ClientMsg::Use { target: Some((target, above)), hit: [128, 255, 128] });
            if srv.world.get(above) != Some((STONE, 0)) || srv.world.get(target) != Some((b, 0)) || srv.clients[&id].window != Win::None {
                wrong.push(format!("{b} ({}) vise : {:?} dessus", items::name(item), srv.world.get(above)));
            }
            srv.world.set(above, AIR, 0);
            srv.world.set(target, AIR, 0);
        }
        wrong.dedup();
        assert!(wrong.is_empty(), "{} : {}", wrong.len(), wrong.join("\n"));
    }

    /// Le pseudo d'un compte deja venu est reserve : un joueur sans compte qui le prend est renomme, et n'a donc pas
    /// les droits d'operateur attaches a ce pseudo.
    #[test]
    fn un_pseudo_de_compte_ne_se_prend_pas_sans_compte() {
        let mut srv = Server::new(5, None);
        srv.ordres.owners.insert("Ren".into(), "compte".into());
        srv.ordres.ops.insert("Ren".into());
        let (tx, _rx) = mpsc::channel();
        srv.clients.insert(7, Client::new(tx, [0.5, 300.0, 0.5]));
        srv.hello(7, PROTOCOL_VERSION, "Ren".into(), 4, None);
        assert_ne!(srv.clients[&7].name, "Ren");
        assert!(!srv.is_op(7));
    }

    /// A l'arret, la grille de fabrication et le curseur rendent leurs objets avant l'enregistrement.
    #[test]
    fn shutdown_returns_grid_and_cursor_items() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.inv.iter_mut().for_each(|s| *s = None);
            cl.craft[4] = Some(Stack::new(items::DIAMOND, 3));
            cl.cursor = Some(Stack::new(items::DIAMOND, 2));
        }
        srv.close_all_windows();
        let cl = &srv.clients[&id];
        assert!(cl.craft.iter().all(|s| s.is_none()) && cl.cursor.is_none());
        let n: u32 = cl.inv.iter().flatten().filter(|s| s.id == items::DIAMOND).map(|s| s.n as u32).sum();
        assert_eq!(n, 5, "les cinq diamants sont revenus au sac");
    }

    /// `n` cycles de l'ancien rythme (un quart de seconde chacun).
    fn cycles(srv: &mut Server, n: usize) {
        srv.run_updates(5 * n as u64);
    }

    /// Les reactions du monde au tick pres, comme dans Minecraft : l'eau avance d'un bloc toutes les 5 ticks,
    /// la lave toutes les 30 (10 dans l'Abime, ou elle va a 7 blocs au lieu de 3), le sable tombe d'un bloc
    /// toutes les 2 ; une lanterne posee sur un bloc tombe dans le tick ou on retire son support.
    #[test]
    fn world_reacts_on_minecraft_ticks() {
        // Un bloc pose pendant un tick : le monde y reagit dans ce meme tick, comme quand un joueur le pose.
        let put = |srv: &mut Server, p: [i32; 3], b: blocks::B| {
            srv.world.set(p, b, 0);
            srv.tick_updates();
        };
        let (mut srv, c) = lab();
        let at = |dx: i32, dy: i32| [c[0] + dx, c[1] + dy, c[2]];
        // De l'eau posee sur la dalle : rien avant 5 ticks, un bloc a 5, deux a 10.
        put(&mut srv, at(0, 1), WATER);
        srv.run_updates(4);
        assert_eq!(srv.world.get(at(1, 1)).map(|x| x.0), Some(AIR));
        srv.run_updates(1);
        assert_eq!(srv.world.get(at(1, 1)).map(|x| x.0), Some(WATER));
        assert_eq!(srv.world.get(at(2, 1)).map(|x| x.0), Some(AIR));
        srv.run_updates(5);
        assert_eq!(srv.world.get(at(2, 1)).map(|x| x.0), Some(WATER));

        // Le sable attend 2 ticks, puis tombe en chute libre et se repose sur la dalle.
        let (mut srv, c) = lab();
        let top = [c[0] - 2, c[1] + 6, c[2] - 2];
        put(&mut srv, top, SAND);
        srv.run_updates(1);
        assert_eq!(srv.world.get(top).map(|x| x.0), Some(SAND));
        srv.run_updates(1);
        assert_eq!(srv.world.get(top).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.falling.len(), 1);
        srv.run_updates(40);
        assert!(srv.world.falling.is_empty());
        assert_eq!(srv.world.get([top[0], c[1] + 1, top[2]]).map(|x| x.0), Some(SAND));

        // Une lanterne sur un bloc : le bloc retire, elle tombe dans le meme tick.
        let (mut srv, c) = lab();
        let stand = [c[0] + 2, c[1] + 1, c[2] + 2];
        srv.world.set(stand, STONE, 0);
        srv.world.set([stand[0], stand[1] + 1, stand[2]], blocks::TORCH, 0);
        srv.run_updates(1);
        put(&mut srv, stand, AIR);
        assert_eq!(srv.world.get([stand[0], stand[1] + 1, stand[2]]).map(|x| x.0), Some(AIR));

        // La lave : 30 ticks par bloc ici, 10 dans l'Abime, ou elle va plus loin.
        for (dim, step, reach) in [(JAPON, 30u64, 3), (YOMI, 10, 7)] {
            let (mut srv, c) = lab();
            srv.dim = dim;
            // Un sol large : aucun trou a portee, la lave s'etale de tous les cotes.
            wide_floor(&mut srv, c, 12);
            put(&mut srv, [c[0], c[1] + 1, c[2]], LAVA);
            srv.run_updates(step - 1);
            assert_eq!(srv.world.get([c[0] + 1, c[1] + 1, c[2]]).map(|x| x.0), Some(AIR), "dimension {dim}");
            srv.run_updates(1);
            assert_eq!(srv.world.get([c[0] + 1, c[1] + 1, c[2]]).map(|x| x.0), Some(LAVA), "dimension {dim}");
            srv.run_updates(step * 10);
            let far = (1..=8).take_while(|k| srv.world.get([c[0] + k, c[1] + 1, c[2]]).is_some_and(|x| x.0 == LAVA)).count();
            assert_eq!(far, reach, "portee de la lave, dimension {dim}");
        }
    }

    /// Mesure, pas un vrai test : `cargo test --release -p server -- --ignored --nocapture vitesse`.
    #[test]
    #[ignore]
    fn vitesse_de_generation() {
        let mut srv = Server::new(5, None);
        let t = Instant::now();
        let mut n = 0;
        for cz in -6..6 {
            for cx in -6..6 {
                srv.world.ensure((cx, cz));
                n += 1;
            }
        }
        let gen = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        let t = Instant::now();
        let mut bytes = 0;
        for cz in -6..6 {
            for cx in -6..6 {
                bytes += srv.world.ensure((cx, cz)).c.encode().len();
            }
        }
        println!("generation : {gen:.2} ms par chunk ; encodage : {:.2} ms, {} octets en moyenne", t.elapsed().as_secs_f64() * 1000.0 / n as f64, bytes / n);
    }

    #[test]
    fn slabs_merge_and_ladders_hang_on_walls() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let give = |srv: &mut Server, b: B| {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.sel = 0;
            cl.inv[0] = Some(Stack::new(b as shared::items::Id, 8));
        };
        // Un demi-bloc pose sur le sol, puis un second par-dessus : un bloc plein, pour deux demi-blocs.
        let floor = [c[0] + 2, c[1], c[2]];
        let up = [floor[0], floor[1] + 1, floor[2]];
        give(&mut srv, STONE_SLAB);
        assert!(srv.place(id, floor, up));
        assert_eq!(srv.world.get(up), Some((STONE_SLAB, 0)));
        assert!(srv.place(id, up, [up[0], up[1] + 1, up[2]]));
        assert_eq!(srv.world.get(up), Some((STONE_SLAB, 2)));
        assert_eq!(srv.clients[&id].inv[0].map(|s| s.n), Some(6));
        // Une echelle de corde ne se pose pas au sol, mais contre un mur.
        give(&mut srv, ROPE_LADDER);
        let spot = [c[0] - 2, c[1] + 1, c[2]];
        assert!(!srv.place(id, [spot[0], c[1], spot[2]], spot));
        let wall = [spot[0] - 1, spot[1], spot[2]];
        srv.world.set(wall, STONE, 0);
        assert!(srv.place(id, wall, spot));
        assert_eq!(srv.world.get(spot).map(|x| x.0), Some(ROPE_LADDER));
    }

    #[test]
    fn vines_hang_merge_fall_and_spread() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(blocks::TSUTA, 8));
        // Un mur de pierre a l'est d'une case libre, sous un plafond.
        let spot = [c[0] - 2, c[1] + 3, c[2]];
        let wall = [spot[0] + 1, spot[1], spot[2]];
        let roof = [spot[0], spot[1] + 1, spot[2]];
        srv.world.set(wall, STONE, 0);
        srv.world.set(roof, STONE, 0);
        // Viser le mur en regardant vers l'est : la face est (bit 0).
        {
            let cl = srv.clients.get_mut(&id).unwrap();
            cl.yaw = std::f64::consts::FRAC_PI_2;
            cl.pitch = 0.0;
        }
        assert!(srv.place(id, wall, spot));
        assert_eq!(srv.world.get(spot), Some((blocks::TSUTA, 1)));
        // Viser la liane elle-meme en regardant en l'air : le plafond s'y ajoute.
        srv.clients.get_mut(&id).unwrap().pitch = 1.4;
        assert!(srv.place(id, spot, spot));
        assert_eq!(srv.world.get(spot), Some((blocks::TSUTA, 1 | shared::tsuta::UP)));
        // Rien d'autre ne tient : la liane ne prend plus rien.
        assert!(!srv.place(id, spot, spot));
        // Une liane pendue dessous, a l'est, sans mur.
        let low = [spot[0], spot[1] - 1, spot[2]];
        srv.world.set(low, blocks::TSUTA, 1);
        srv.world.updates.clear();
        // Le plafond retire, la liane garde l'est ; le mur retire, elle tombe, et celle du dessous avec elle.
        srv.world.set(roof, AIR, 0);
        srv.run_updates(3);
        assert_eq!(srv.world.get(spot), Some((blocks::TSUTA, 1)));
        srv.world.set(wall, AIR, 0);
        srv.run_updates(3);
        assert_eq!((srv.world.get(spot).map(|x| x.0), srv.world.get(low).map(|x| x.0)), (Some(AIR), Some(AIR)));
        // Elle ne se recolte qu'aux ciseaux, et l'on y grimpe.
        let mut rng = shared::util::Rng::new(3);
        assert!(items::drops_by(blocks::TSUTA, 1, &mut rng, Default::default(), None).is_empty());
        assert_eq!(items::drops_by(blocks::TSUTA, 1, &mut rng, Default::default(), Some(items::SHEARS)).len(), 1);
        assert!(blocks::climbable(blocks::TSUTA) && items::replaceable(blocks::TSUTA));
        // Au tick aleatoire, contre un grand mur, elle s'etend ; pas si la regle l'interdit.
        for y in 0..6 {
            for z in -4..=4 {
                srv.world.set([c[0] + 3, c[1] + 1 + y, c[2] + z], STONE, 0);
            }
        }
        let seed = [c[0] + 2, c[1] + 3, c[2]];
        srv.world.set(seed, blocks::TSUTA, 1);
        let count = |srv: &Server| (-1..=8).flat_map(|y| (-5..=5).map(move |z| (y, z))).filter(|(y, z)| srv.world.get([c[0] + 2, c[1] + y, c[2] + z]).is_some_and(|x| x.0 == blocks::TSUTA)).count();
        srv.game.0[shared::gamerules::SPREAD_VINES] = 0;
        for _ in 0..200 {
            srv.tick_vine(seed, 1);
        }
        assert_eq!(count(&srv), 1);
        srv.game.0[shared::gamerules::SPREAD_VINES] = 1;
        for _ in 0..400 {
            for y in 0..8 {
                for z in -4..=4 {
                    let p = [c[0] + 2, c[1] + y, c[2] + z];
                    if srv.world.get(p).is_some_and(|x| x.0 == blocks::TSUTA) {
                        srv.random_tick(p);
                    }
                }
            }
        }
        assert!(count(&srv) > 3, "{}", count(&srv));
    }

    #[test]
    fn creative_bars_thrown_cursor_and_saturation() {
        use shared::rules::*;
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let st = Stack::new(items::TAMAHAGANE, 5);
        // G16 : une barre sauvegardee ne se recharge qu'en creatif, et seulement dans la barre rapide.
        srv.on_msg(id, ClientMsg::CreativeSlot { slot: 2, stack: Some(st) });
        assert_ne!(srv.clients[&id].inv[2], Some(st), "pas en survie");
        srv.clients.get_mut(&id).unwrap().mode = CREATIVE;
        srv.on_msg(id, ClientMsg::CreativeSlot { slot: 2, stack: Some(st) });
        assert_eq!(srv.clients[&id].inv[2], Some(st));
        srv.on_msg(id, ClientMsg::CreativeSlot { slot: 9, stack: Some(st) });
        assert_ne!(srv.clients[&id].inv[9], Some(st), "hors de la barre rapide");
        srv.on_msg(id, ClientMsg::CreativeSlot { slot: 2, stack: None });
        assert_eq!(srv.clients[&id].inv[2], None, "une case vide se recharge aussi");
        // G24 : l'onglet des barres gardees met la pile telle quelle au curseur, inventaire ouvert ; un second clic
        // vide le curseur.
        srv.clients.get_mut(&id).unwrap().window = Win::Inventory;
        srv.on_msg(id, ClientMsg::CreativeCursor { stack: Some(st) });
        assert_eq!(srv.clients[&id].cursor, Some(st));
        srv.on_msg(id, ClientMsg::CreativeCursor { stack: Some(st) });
        assert_eq!(srv.clients[&id].cursor, None);
        srv.clients.get_mut(&id).unwrap().window = Win::None;

        // Un clic hors de la fenetre : le clic droit jette une unite du curseur, le gauche tout le reste.
        srv.clients.get_mut(&id).unwrap().mode = SURVIVAL;
        srv.on_msg(id, ClientMsg::OpenInventory);
        srv.clients.get_mut(&id).unwrap().cursor = Some(st);
        srv.drops.clear();
        srv.on_msg(id, ClientMsg::ThrowCursor { all: false });
        assert_eq!(srv.clients[&id].cursor.map(|s| s.n), Some(4));
        srv.on_msg(id, ClientMsg::ThrowCursor { all: true });
        assert_eq!(srv.clients[&id].cursor, None);
        assert_eq!(srv.drops.iter().map(|d| d.stack.n).collect::<Vec<_>>(), vec![1, 4]);

        // Plus de saturation : le client le sait (ses onigiris tremblent), puis de nouveau quand il mange.
        let _ = rx.try_iter().count();
        srv.clients.get_mut(&id).unwrap().saturation = 0.0;
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Starving { empty: true })));
        srv.clients.get_mut(&id).unwrap().saturation = 3.0;
        srv.flush();
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Starving { empty: false })));
    }

    #[test]
    fn the_party_permissions_hold() {
        use shared::rules::*;
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        // Le vol : refuse en survie, sauf si la partie le permet.
        srv.on_msg(id, ClientMsg::SetFly(true));
        assert!(!srv.clients[&id].fly);
        srv.rules.fly = true;
        srv.on_msg(id, ClientMsg::SetFly(true));
        assert!(srv.clients[&id].fly);
        // Les commandes de triche donnees une a une.
        assert!(!srv.may_run(id, "tp"));
        srv.perms.commands.insert("tp".into());
        assert!(srv.may_run(id, "tp") && !srv.may_run(id, "donner") && !srv.may_run(id, "bannir"));
        // La difficulte : a tous, ou a l'hote et aux operateurs.
        srv.perms.difficulty_all = false;
        srv.on_msg(id, ClientMsg::SetDifficulty(HARD));
        assert_eq!(srv.rules.difficulty, NORMAL);
        srv.perms.difficulty_all = true;
        srv.on_msg(id, ClientMsg::SetDifficulty(HARD));
        assert_eq!(srv.rules.difficulty, HARD);
        // La construction : interdite aux invites, ou pres du point d'apparition quand il y a un operateur.
        let here = [c[0] + 2, c[1], c[2]];
        assert!(srv.may_build(id, here));
        srv.perms.guests_build = false;
        assert!(!srv.may_build(id, here));
        srv.perms.guests_build = true;
        srv.perms.spawn_protection = 8;
        srv.spawn = [here[0] as f64, here[1] as f64, here[2] as f64];
        assert!(srv.may_build(id, here), "sans operateur ni hote, pas de protection");
        srv.ordres.ops.insert("quelqu'un".into());
        assert!(!srv.may_build(id, here));
        assert!(srv.may_build(id, [here[0] + 9, here[1], here[2]]));
        let name = srv.clients[&id].name.clone();
        srv.ordres.ops.insert(name);
        assert!(srv.may_build(id, here), "un operateur construit partout");
    }

    #[test]
    fn game_modes_and_difficulty() {
        use shared::rules::*;
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let stone = [c[0] + 1, c[1], c[2]];
        let give = |srv: &mut Server, st: Stack| srv.clients.get_mut(&1).unwrap().inv[0] = Some(st);
        // Sans triche, on ne change pas de mode.
        srv.on_msg(id, ClientMsg::SetMode(CREATIVE));
        assert_eq!(srv.clients[&id].mode, SURVIVAL);
        srv.rules.cheats = true;

        // Aventure : ni casser, ni poser.
        srv.on_msg(id, ClientMsg::SetMode(ADVENTURE));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Rules { mode: ADVENTURE, .. })), "le mode est annonce");
        srv.clients.get_mut(&id).unwrap().last_dig = Instant::now() - Duration::from_secs(60);
        srv.on_msg(id, ClientMsg::Dig { pos: stone });
        assert_eq!(srv.world.get(stone).map(|x| x.0), Some(STONE));
        // n° 93 : le client, qui l'avait effacee d'avance, recoit la pierre restee.
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::BlockChange { pos, b: STONE, .. } if pos == stone)), "la case est rendue");
        give(&mut srv, Stack::new(DIRT as shared::items::Id, 4));
        assert!(!srv.place(id, stone, [stone[0], stone[1] + 1, stone[2]]));
        // Avec des droits (G11, can_break et can_place_on) : la pioche qui peut casser la pierre la casse, pas la
        // terre ; la terre qui se pose sur la pierre s'y pose, pas sur la terre.
        let (rock, soil) = ([c[0] - 2, c[1], c[2]], [c[0] - 3, c[1], c[2]]);
        srv.world.set(rock, STONE, 0);
        srv.world.set(soil, DIRT, 0);
        let pick = srv.with_rights(Stack::new(items::tool_id(items::PICK, 2), 1), &shared::aventure::parse("casser=pierre").unwrap());
        give(&mut srv, pick);
        for p in [soil, rock] {
            srv.clients.get_mut(&id).unwrap().last_dig = Instant::now() - Duration::from_secs(60);
            srv.on_msg(id, ClientMsg::Dig { pos: p });
        }
        assert_eq!((srv.world.get(rock).map(|x| x.0), srv.world.get(soil).map(|x| x.0)), (Some(AIR), Some(DIRT)));
        let dirt = srv.with_rights(Stack::new(DIRT as shared::items::Id, 4), &shared::aventure::parse("poser_sur=pierre").unwrap());
        give(&mut srv, dirt);
        assert!(!srv.place(id, soil, [soil[0], soil[1] + 1, soil[2]]));
        srv.world.set(rock, STONE, 0);
        assert!(srv.place(id, rock, [rock[0], rock[1] + 1, rock[2]]));
        assert_eq!(srv.world.get([rock[0], rock[1] + 1, rock[2]]).map(|x| x.0), Some(DIRT));
        give(&mut srv, Stack::new(DIRT as shared::items::Id, 4));

        // Creatif : la pierre casse d'un coup et ne laisse rien ; poser ne coute rien ; on vole ; on ne craint rien.
        srv.on_msg(id, ClientMsg::SetMode(CREATIVE));
        srv.clients.get_mut(&id).unwrap().last_dig = Instant::now() - Duration::from_secs(60);
        let before = srv.drops.len();
        srv.on_msg(id, ClientMsg::Dig { pos: stone });
        assert_eq!(srv.world.get(stone).map(|x| x.0), Some(AIR));
        assert_eq!(srv.drops.len(), before, "rien ne tombe");
        assert!(srv.place(id, [c[0] + 2, c[1], c[2]], [c[0] + 2, c[1] + 1, c[2]]));
        assert_eq!(srv.clients[&id].inv[0].map(|s| s.n), Some(4), "la pile ne diminue pas");
        srv.on_msg(id, ClientMsg::SetFly(true));
        assert!(srv.clients[&id].fly);
        srv.hurt_player(id, 8.0, Vec3::ZERO);
        assert_eq!(srv.clients[&id].hp, 20.0);
        // Inventaire creatif : n'importe quel objet, par pile entiere ; un second clic vide le curseur.
        srv.open_window(id, Win::Inventory);
        srv.on_msg(id, ClientMsg::Pick { id: items::DIAMOND });
        assert_eq!(srv.clients[&id].cursor, Some(Stack::new(items::DIAMOND, 64)));
        srv.on_msg(id, ClientMsg::Pick { id: 0 });
        assert!(srv.clients[&id].cursor.is_none());
        srv.close_window(id);

        // Spectateur : rien ne passe, et le vol cesse en revenant en survie.
        srv.on_msg(id, ClientMsg::SetMode(SPECTATOR));
        srv.on_msg(id, ClientMsg::OpenInventory);
        assert_eq!(srv.clients[&id].window, Win::None);
        // Il regarde dans un taru sans rien y prendre (G11).
        let barrel = [c[0] + 4, c[1] + 1, c[2]];
        srv.world.set(barrel, blocks::TARU, 0);
        let mut inside = vec![None; 27];
        inside[0] = Some(Stack::new(items::DIAMOND, 1));
        srv.world.chests.insert(barrel, inside);
        srv.on_msg(id, ClientMsg::Use { target: Some((barrel, [barrel[0], barrel[1] + 1, barrel[2]])), hit: [128; 3] });
        assert_eq!(srv.clients[&id].window, Win::Chest(barrel));
        srv.on_msg(id, ClientMsg::Click { slot: SlotRef::Cont(0), right: false, shift: true });
        srv.on_msg(id, ClientMsg::SlotKey { slot: SlotRef::Cont(0), key: 0 });
        assert_eq!(srv.world.chests[&barrel][0].map(|s| s.id), Some(items::DIAMOND));
        assert_eq!(srv.store_viewers(barrel), 0, "le spectateur n'ouvre pas le couvercle");
        srv.on_msg(id, ClientMsg::CloseWindow);
        srv.hurt_player(id, 8.0, Vec3::ZERO);
        assert_eq!(srv.clients[&id].hp, 20.0);
        srv.on_msg(id, ClientMsg::SetMode(SURVIVAL));
        assert!(!srv.clients[&id].fly);
        srv.on_msg(id, ClientMsg::Pick { id: items::DIAMOND });
        assert!(srv.clients[&id].cursor.is_none(), "pas d'objets gratuits en survie");

        // Difficulte : le meme coup de 6 coute 4, 6 ou 9 ; en paisible, rien.
        for (d, cost) in [(EASY, 4.0), (NORMAL, 6.0), (HARD, 9.0), (PEACEFUL, 0.0)] {
            srv.on_msg(id, ClientMsg::SetDifficulty(d));
            let cl = srv.clients.get_mut(&id).unwrap();
            (cl.hp, cl.inv_t) = (20.0, 0.0);
            srv.hurt_player(id, 6.0, Vec3::ZERO);
            assert_eq!(20.0 - srv.clients[&id].hp, cost, "difficulte {d}");
        }
        // Paisible : aucune creature hostile ne nait, les autres si.
        let at = Vec3::new(c[0] as f64, c[1] as f64 + 1.0, c[2] as f64);
        let n = srv.mobs.len();
        srv.spawn_mob(mk::ZOMBIE, at, 0.0, 20.0);
        assert_eq!(srv.mobs.len(), n);
        srv.spawn_mob(mk::COW, at, 0.0, 10.0);
        assert_eq!(srv.mobs.len(), n + 1);

        // Le cadenas (G11) : verrouillee, la difficulte ne change plus, ni par le menu ni par la commande.
        srv.chat(id, "/difficulte verrouiller".into());
        assert!(srv.rules.locked);
        let d = srv.rules.difficulty;
        let other = if d == EASY { HARD } else { EASY };
        srv.on_msg(id, ClientMsg::SetDifficulty(other));
        srv.chat(id, "/difficulte difficile".into());
        srv.chat(id, "/difficulte facile".into());
        assert_eq!(srv.rules.difficulty, d);
        assert!(shared::rules::Rules::parse(&srv.rules.to_text()).locked, "le verrou se garde");
        srv.rules.locked = false;

        // Mode extreme : difficile impose, plus de triche ; apres la mort on reste spectateur.
        srv.rules.hardcore = true;
        srv.rules_changed();
        assert_eq!((srv.rules.difficulty, srv.rules.cheats), (HARD, false));
        srv.on_msg(id, ClientMsg::SetDifficulty(EASY));
        assert_eq!(srv.rules.difficulty, HARD, "la difficulte est verrouillee");
        srv.kill(id);
        srv.respawn(id);
        let cl = &srv.clients[&id];
        assert!(!cl.dead && cl.mode == SPECTATOR);
        srv.on_msg(id, ClientMsg::SetMode(SURVIVAL));
        assert_eq!(srv.clients[&id].mode, SPECTATOR, "pas de retour a la vie");
    }

    #[test]
    fn armor_is_worn_protects_and_wears_out() {
        let (mut srv, c) = lab();
        let (id, rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let iron = |slot: u8| items::armor_id(slot, 2);
        // Clic droit, piece en main : elle s'enfile ; la suivante prend sa place et l'ancienne revient en main.
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(iron(items::BODY), 1));
        srv.use_item(id, None);
        assert_eq!(srv.clients[&id].armor[1].map(|s| s.id), Some(iron(items::BODY)));
        assert!(srv.clients[&id].inv[0].is_none());
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::armor_id(items::BODY, 4), 1));
        srv.use_item(id, None);
        assert_eq!(srv.clients[&id].armor[1].map(|s| s.id), Some(items::armor_id(items::BODY, 4)));
        assert_eq!(srv.clients[&id].inv[0].map(|s| s.id), Some(iron(items::BODY)));
        // Dans l'inventaire : chaque case n'accepte que sa piece ; Maj-clic enfile et retire.
        srv.open_window(id, Win::Inventory);
        srv.clients.get_mut(&id).unwrap().cursor = Some(Stack::new(iron(items::HEAD), 1));
        srv.click(id, SlotRef::Armor(3), false, false);
        assert!(srv.clients[&id].armor[3].is_none(), "un casque ne se met pas aux pieds");
        srv.click(id, SlotRef::Armor(0), false, false);
        assert_eq!(srv.clients[&id].armor[0].map(|s| s.id), Some(iron(items::HEAD)));
        assert!(srv.clients[&id].cursor.is_none());
        srv.clients.get_mut(&id).unwrap().inv[5] = Some(Stack::new(iron(items::FEET), 1));
        srv.click(id, SlotRef::Inv(5), false, true);
        assert_eq!(srv.clients[&id].armor[3].map(|s| s.id), Some(iron(items::FEET)));
        srv.click(id, SlotRef::Armor(1), false, true);
        assert!(srv.clients[&id].armor[1].is_none(), "Maj-clic retire la piece");
        srv.close_window(id);
        // Tenue de fer complete : 15 points.
        for slot in 0..4u8 {
            srv.clients.get_mut(&id).unwrap().armor[slot as usize] = Some(Stack::new(iron(slot), 1));
        }
        srv.flush();
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Gear { armor, .. } if armor[0] == iron(0) && armor[3] == iron(3))), "la tenue est annoncee");
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Inventory { armor, .. } if armor.iter().flatten().count() == 4)));
        // Un coup de 5 : sans armure il coute 5 coeurs-demis, en fer nettement moins, et chaque piece s'use.
        srv.hurt_player(id, 5.0, Vec3::ZERO);
        let taken = 20.0 - srv.clients[&id].hp;
        assert!((taken - items::mitigate(5.0, 15.0, 0.0)).abs() < 1e-9 && taken < 2.6, "degats subis : {taken}");
        for slot in 0..4u8 {
            assert_eq!(srv.clients[&id].armor[slot as usize].map(|s| s.dur), Some(items::max_dur(iron(slot)) - 1));
        }
        // Une piece a bout de souffle casse au coup suivant.
        let cl = srv.clients.get_mut(&id).unwrap();
        cl.armor[0].as_mut().unwrap().dur = 1;
        cl.inv_t = 0.0;
        srv.hurt_player(id, 5.0, Vec3::ZERO);
        assert!(srv.clients[&id].armor[0].is_none(), "le casque use se brise");
        // La chute, elle, ignore l'armure ; et a la mort tout tombe au sol, armure comprise.
        let before = srv.drops.len();
        srv.kill(id);
        assert!(srv.clients[&id].armor.iter().all(|s| s.is_none()));
        assert!(srv.drops.len() >= before + 3);
    }

    #[test]
    fn water_spreads_then_drains() {
        let (mut srv, c) = lab();
        let src = [c[0], c[1] + 1, c[2]];
        srv.world.set(src, WATER, 0);
        cycles(&mut srv, 40);
        assert_eq!(srv.world.get([src[0] + 1, src[1], src[2]]), Some((WATER, 1)));
        assert_eq!(srv.world.get([src[0] + 3, src[1], src[2]]), Some((WATER, 3)));
        // Au bord de la dalle, l'eau tombe.
        assert_eq!(srv.world.get([src[0] + 4, src[1] - 1, src[2]]), Some((WATER, 8)));
        // Sans source, tout finit par disparaitre.
        srv.world.set(src, AIR, 0);
        cycles(&mut srv, 400);
        for dx in -4..=4 {
            assert_ne!(srv.world.get([src[0] + dx, src[1], src[2]]).unwrap().0, WATER, "reste de l'eau en {dx}");
        }
    }

    /// Un sol plein et large autour de `c` : aucun trou a portee, un fluide s'y etale de tous les cotes.
    fn wide_floor(srv: &mut Server, c: [i32; 3], r: i32) {
        for cx in -1..=2 {
            for cz in -1..=2 {
                srv.world.ensure((cx, cz));
            }
        }
        for dz in -r..=r {
            for dx in -r..=r {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
                for dy in 1..4 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
    }

    /// Comme dans Minecraft : l'eau ne part que vers le trou le plus proche ; elle emporte une lanterne (qui
    /// tombe en objet) ; la lave qui tombe dans l'eau donne de la pierre lisse ; l'eau qui touche une source
    /// de lave la fige en obsidienne.
    #[test]
    fn water_seeks_the_slope_and_lava_meets_water() {
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 9);
        let y = c[1] + 1;
        // Un trou a trois blocs a l'est.
        srv.world.set([c[0] + 3, c[1], c[2]], AIR, 0);
        srv.world.set([c[0] + 3, c[1] - 1, c[2]], STONE, 0);
        // Une lanterne sur le chemin.
        srv.world.set([c[0] + 1, y, c[2]], blocks::TORCH, 0);
        srv.world.updates.clear();
        srv.world.set([c[0], y, c[2]], WATER, 0);
        cycles(&mut srv, 30);
        assert_eq!(srv.world.get([c[0] + 1, y, c[2]]).map(|x| x.0), Some(WATER), "l'eau va vers le trou");
        assert_ne!(srv.world.get([c[0] - 1, y, c[2]]).map(|x| x.0), Some(WATER), "pas a l'oppose");
        assert!(srv.drops.iter().any(|d| d.stack.id == blocks::TORCH as shared::items::Id), "la lanterne est emportee en objet");

        // La lave qui tombe dans l'eau : de la pierre lisse.
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 5);
        let y = c[1] + 1;
        srv.world.set([c[0], y, c[2]], WATER, 0);
        srv.world.set([c[0], y + 2, c[2]], LAVA, 0);
        cycles(&mut srv, 40);
        assert!(srv.world.get([c[0], y, c[2]]).is_some_and(|x| x.0 == STONE), "pierre lisse : {:?}", srv.world.get([c[0], y, c[2]]));
        // Une source de lave touchee par l'eau sur le cote : de l'obsidienne.
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 5);
        srv.world.set([c[0] + 1, y, c[2]], LAVA, 0);
        srv.world.set([c[0], y, c[2]], WATER, 0);
        cycles(&mut srv, 4);
        assert_eq!(srv.world.get([c[0] + 1, y, c[2]]).map(|x| x.0), Some(OBSIDIAN));
    }

    /// Du sable qui tombe sur une lanterne tombe en objet (la lanterne reste) ; une enclume lachee de 5 blocs
    /// sur un joueur lui retire 2 x 4 points.
    #[test]
    fn falling_blocks_break_on_torches_and_anvils_crush() {
        let (mut srv, c) = lab();
        let y = c[1] + 1;
        srv.world.set([c[0], y, c[2]], blocks::TORCH, 0);
        srv.world.updates.clear();
        srv.world.set([c[0], y + 4, c[2]], SAND, 0);
        srv.run_updates(60);
        assert_eq!(srv.world.get([c[0], y, c[2]]).map(|x| x.0), Some(blocks::TORCH));
        assert!(srv.drops.iter().any(|d| d.stack.id == SAND as shared::items::Id), "le sable tombe en objet");

        let (mut srv, c) = lab();
        let (_, _rx) = player(&mut srv, [c[0] as f64 + 0.5, (c[1] + 1) as f64, c[2] as f64 + 0.5]);
        srv.clients.get_mut(&1).unwrap().hunger = 17.0;
        srv.world.set([c[0], c[1] + 6, c[2]], blocks::ANVIL, 0);
        srv.run_updates(60);
        assert_eq!(srv.clients[&1].hp, 12.0, "enclume : 2 x 4 points");
    }

    /// Le feu de Minecraft : sur la pierre il s'eteint, sur la roche de Yomi il brule sans fin, il devore des
    /// planches, et qui marche dedans brule.
    #[test]
    fn fire_burns_spreads_and_dies() {
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 6);
        let (_, _rx) = player(&mut srv, [c[0] as f64 + 5.5, (c[1] + 1) as f64, c[2] as f64 + 5.5]);
        srv.world.set([c[0], c[1] + 1, c[2]], blocks::FIRE, 0);
        srv.world.set([c[0] - 3, c[1], c[2]], blocks::ABYSS_ROCK, 0);
        srv.world.set([c[0] - 3, c[1] + 1, c[2]], blocks::FIRE, 0);
        srv.run_updates(1200);
        assert_eq!(srv.world.get([c[0], c[1] + 1, c[2]]).map(|x| x.0), Some(AIR), "sur la pierre, le feu s'eteint");
        assert_eq!(srv.world.get([c[0] - 3, c[1] + 1, c[2]]).map(|x| x.0), Some(blocks::FIRE), "sur la roche de Yomi, il dure");

        // Une cabane de planches : le feu la devore.
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 6);
        let (_, _rx) = player(&mut srv, [c[0] as f64 + 5.5, (c[1] + 1) as f64, c[2] as f64 + 5.5]);
        let mut planks = Vec::new();
        for dx in 0..3 {
            for dz in 0..3 {
                for dy in 1..3 {
                    let q = [c[0] + dx, c[1] + dy, c[2] + dz];
                    srv.world.set(q, blocks::PLANKS, 0);
                    planks.push(q);
                }
            }
        }
        srv.world.set([c[0] - 1, c[1] + 1, c[2]], blocks::FIRE, 0);
        srv.run_updates(6000);
        let left = planks.iter().filter(|q| srv.world.get(**q).is_some_and(|x| x.0 == blocks::PLANKS)).count();
        assert!(left < planks.len() / 2, "le feu devore les planches : {left} restantes");

        // Dans le feu : on se blesse et l'on brule.
        let (mut srv, c) = lab();
        let (_, _rx) = player(&mut srv, [c[0] as f64 + 0.5, (c[1] + 1) as f64, c[2] as f64 + 0.5]);
        srv.clients.get_mut(&1).unwrap().hunger = 17.0;
        srv.world.set([c[0], c[1] + 1, c[2]], blocks::FIRE, 0);
        srv.tick_survival();
        assert!(srv.clients[&1].hp < 20.0 && srv.clients[&1].fire >= 150);
    }

    /// Les explosions de Minecraft : la pierre saute autour du centre, pas l'obsidienne ; sous l'eau, rien ne
    /// saute ; derriere un mur d'obsidienne, on est a l'abri ; a decouvert, on est durement touche.
    #[test]
    fn explosions_follow_resistance_and_cover() {
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 9);
        let centre = Vec3::new(c[0] as f64 + 0.5, (c[1] + 1) as f64 + 0.5, c[2] as f64 + 0.5);
        srv.world.set([c[0] + 2, c[1] + 1, c[2]], blocks::OBSIDIAN, 0);
        srv.explode(centre, 4.0);
        assert_eq!(srv.world.get([c[0], c[1], c[2]]).map(|x| x.0), Some(AIR), "la pierre sous l'explosif saute");
        assert_eq!(srv.world.get([c[0] + 2, c[1] + 1, c[2]]).map(|x| x.0), Some(blocks::OBSIDIAN), "l'obsidienne tient");

        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 9);
        for dx in -2..=2 {
            for dz in -2..=2 {
                for dy in 1..=3 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], WATER, 0);
                }
            }
        }
        srv.explode(Vec3::new(c[0] as f64 + 0.5, (c[1] + 2) as f64 + 0.5, c[2] as f64 + 0.5), 4.0);
        assert_eq!(srv.world.get([c[0], c[1], c[2]]).map(|x| x.0), Some(STONE), "sous l'eau, rien ne saute");

        // A l'abri derriere un mur d'obsidienne, ou a decouvert.
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 9);
        let (_, _rx) = player(&mut srv, [c[0] as f64 + 4.5, (c[1] + 1) as f64, c[2] as f64 + 0.5]);
        for dz in -3..=3 {
            for dy in 1..=4 {
                srv.world.set([c[0] + 2, c[1] + dy, c[2] + dz], blocks::OBSIDIAN, 0);
            }
        }
        srv.explode(Vec3::new(c[0] as f64 + 0.5, (c[1] + 1) as f64 + 0.5, c[2] as f64 + 0.5), 4.0);
        let sheltered = 20.0 - srv.clients[&1].hp;
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 9);
        let (_, _rx) = player(&mut srv, [c[0] as f64 + 4.5, (c[1] + 1) as f64, c[2] as f64 + 0.5]);
        srv.explode(Vec3::new(c[0] as f64 + 0.5, (c[1] + 1) as f64 + 0.5, c[2] as f64 + 0.5), 4.0);
        let open = 20.0 - srv.clients[&1].hp;
        assert!(sheltered <= 1.0 + 1e-9 && open > 10.0, "abri {sheltered}, decouvert {open}");
    }

    #[test]
    fn two_sources_make_a_third() {
        let (mut srv, c) = lab();
        wide_floor(&mut srv, c, 9);
        let y = c[1] + 1;
        srv.world.set([c[0] - 1, y, c[2]], WATER, 0);
        srv.world.set([c[0] + 1, y, c[2]], WATER, 0);
        cycles(&mut srv, 10);
        assert_eq!(srv.world.get([c[0], y, c[2]]), Some((WATER, 0)));
    }

    #[test]
    fn sand_falls_and_lava_meets_water() {
        let (mut srv, c) = lab();
        srv.world.set([c[0] - 2, c[1] + 9, c[2]], SAND, 0);
        cycles(&mut srv, 20);
        assert_eq!(srv.world.get([c[0] - 2, c[1] + 1, c[2]]).unwrap().0, SAND);
        assert_eq!(srv.world.get([c[0] - 2, c[1] + 9, c[2]]).unwrap().0, AIR);

        srv.world.set([c[0] + 2, c[1] + 1, c[2] + 2], LAVA, 0);
        srv.world.set([c[0] + 1, c[1] + 1, c[2] + 2], WATER, 0);
        cycles(&mut srv, 8);
        assert_eq!(srv.world.get([c[0] + 2, c[1] + 1, c[2] + 2]).unwrap().0, OBSIDIAN);
    }

    #[test]
    fn crops_and_trees_grow() {
        let (mut srv, c) = lab();
        // (L'ancienne regle des stades, repli de `vrai_vivant` ; la vraie terre a ses essais dans `terroir`.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        let soil = [c[0], c[1], c[2]];
        srv.world.set(soil, FARMLAND, 0);
        let crop = [c[0], c[1] + 1, c[2]];
        srv.world.set(crop, WHEAT, 0);
        for _ in 0..400 {
            srv.random_tick(crop);
        }
        assert_eq!(srv.world.get(crop), Some((WHEAT, blocks::crop_meta(blocks::CROP_RIPE))));
        // Sans la terre labouree, la plante tombe.
        srv.world.set(soil, STONE, 0);
        cycles(&mut srv, 2);
        assert_eq!(srv.world.get(crop).unwrap().0, AIR);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::WHEAT_ITEM));

        let base = [c[0] + 2, c[1] + 1, c[2] - 2];
        srv.world.set([base[0], base[1] - 1, base[2]], DIRT, 0);
        srv.world.set(base, SAPLING, 0);
        assert!(srv.grow_tree(base));
        // La pousse du sakura donne un sakura : son tronc de 7 ou 8 buches, et son feuillage rose alentour.
        let log = shared::woods::log(shared::woods::SAKURA);
        assert_eq!(srv.world.get(base).unwrap().0, log);
        let trunk = (0..12).take_while(|dy| srv.world.get([base[0], base[1] + dy, base[2]]).unwrap().0 == log).count();
        assert!((4..=8).contains(&trunk), "un tronc de {trunk} buches");
        let leaves = (-8..=8).flat_map(|dx| (-8..=8).flat_map(move |dz| (0..14).map(move |dy| [dx, dy, dz]))).filter(|d| srv.world.get([base[0] + d[0], base[1] + d[1], base[2] + d[2]]).is_some_and(|x| x.0 == LEAVES)).count();
        assert!(leaves > 40, "{leaves} feuilles");
    }

    /// La pelle trace le chemin sur l'herbe sous de l'air ; la houe le laboure ; un bloc plein pose dessus le refait
    /// terre ; il se casse en terre.
    #[test]
    fn the_shovel_makes_a_path() {
        use shared::tsuika::MICHI;
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let g = [c[0] + 1, c[1], c[2]];
        srv.world.set(g, GRASS, 0);
        srv.world.set([g[0], g[1] + 1, g[2]], AIR, 0);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::SHOVEL, 0), 1));
        srv.use_item(id, Some((g, [g[0], g[1] + 1, g[2]])));
        assert_eq!(srv.world.get(g).unwrap().0, MICHI);
        assert_eq!(blocks::boxes(MICHI, 0, true, |_, _| AIR)[0][4], shared::tsuika::PATH_HEIGHT);
        // Sous un bloc, la pelle ne trace rien.
        let h = [c[0] + 1, c[1], c[2] + 1];
        srv.world.set(h, GRASS, 0);
        srv.world.set([h[0], h[1] + 1, h[2]], STONE, 0);
        srv.use_item(id, Some((h, [h[0], h[1] + 1, h[2]])));
        assert_eq!(srv.world.get(h).unwrap().0, GRASS);
        // La houe le laboure.
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::HOE, 0), 1));
        srv.use_item(id, Some((g, [g[0], g[1] + 1, g[2]])));
        assert_eq!(srv.world.get(g).unwrap().0, FARMLAND);
        assert_eq!(shared::items::drops(MICHI, 0, &mut shared::util::Rng::new(1)).first().map(|s| s.id), Some(DIRT as items::Id));
        assert!(super::path_crushed_by(STONE, 0) && !super::path_crushed_by(blocks::STONE_PLATE, 0) && !super::path_crushed_by(AIR, 0));
    }

    #[test]
    fn hoe_and_bucket() {
        let (mut srv, c) = lab();
        let (id, _rx) = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        let dirt = [c[0] + 1, c[1], c[2]];
        srv.world.set(dirt, DIRT, 0);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::HOE, 0), 1));
        srv.use_item(id, Some((dirt, [dirt[0], dirt[1] + 1, dirt[2]])));
        assert_eq!(srv.world.get(dirt).unwrap().0, FARMLAND);
        assert_eq!(srv.clients[&id].inv[0].unwrap().dur, items::max_dur(items::tool_id(items::HOE, 0)) - 1);
        // La terre nebari redevient terre et lache ses racines higene du cote vise, meme couverte.
        let rooted = [c[0] + 2, c[1], c[2]];
        srv.world.set(rooted, NE_TSUCHI, 0);
        srv.world.set([rooted[0], rooted[1] + 1, rooted[2]], STONE, 0);
        srv.use_item(id, Some((rooted, [rooted[0] - 1, rooted[1], rooted[2]])));
        assert_eq!(srv.world.get(rooted).unwrap().0, DIRT);
        assert!(srv.drops.iter().any(|d| d.stack.id == HIGENE as items::Id));
        assert_eq!(srv.clients[&id].inv[0].unwrap().dur, items::max_dur(items::tool_id(items::HOE, 0)) - 2);

        let pool = [c[0] - 1, c[1] + 1, c[2]];
        srv.world.set(pool, WATER, 0);
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
        srv.use_item(id, Some((pool, pool)));
        assert_eq!(srv.world.get(pool).unwrap().0, AIR);
        assert_eq!(srv.clients[&id].inv[0].unwrap().id, items::WATER_BUCKET);
        srv.use_item(id, Some(([pool[0], pool[1] - 1, pool[2]], pool)));
        assert_eq!(srv.world.get(pool), Some((WATER, 0)));
        assert_eq!(srv.clients[&id].inv[0].unwrap().id, items::BUCKET);
    }

    #[test]
    fn combat_and_breeding() {
        let (mut srv, c) = lab();
        let stand = Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5);
        let (id, rx) = player(&mut srv, stand.to_array());

        // Un zombie au contact blesse le joueur et le repousse.
        srv.spawn_mob(mk::ZOMBIE, stand + Vec3::X * 1.2, 0.0, mk::max_hp(mk::ZOMBIE));
        srv.time = 0.75; // minuit : il ne brule pas
        for _ in 0..40 {
            srv.tick_mobs();
        }
        assert!(srv.clients[&id].hp < 20.0, "le zombie aurait du frapper");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Knock { .. })));

        // Le joueur le tue a l'epee ; il laisse (parfois) du butin et disparait.
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::SWORD, 3), 1));
        let zid = srv.mobs[0].id;
        for _ in 0..12 {
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == zid) {
                m.pos = stand + Vec3::X * 1.2;
            }
            srv.clients.get_mut(&id).unwrap().last_hit = Instant::now() - Duration::from_secs(1);
            srv.attack(id, zid);
            for _ in 0..8 {
                srv.tick_mobs();
            }
        }
        assert!(srv.mobs.iter().all(|m| m.id != zid), "le zombie devrait etre mort");
        assert!(srv.clients[&id].inv[0].unwrap().dur < 1562, "l'epee s'use");

        // Deux cerfs nourris au riz font un faon, apres 3 s cote a cote.
        srv.clients.get_mut(&id).unwrap().inv[0] = Some(Stack::new(items::WHEAT_ITEM, 2));
        srv.spawn_mob(mk::COW, stand + Vec3::Z * 1.0, 0.0, 10.0);
        srv.spawn_mob(mk::COW, stand - Vec3::Z * 1.0, 0.0, 10.0);
        let cows: Vec<u32> = srv.mobs.iter().map(|m| m.id).collect();
        for cow in &cows {
            srv.interact(id, *cow);
        }
        assert!(srv.clients[&id].inv[0].is_none(), "le riz est consomme");
        srv.breed_cycle();
        srv.breed_cycle();
        assert_eq!(srv.mobs.len(), 2, "pas encore : il faut 3 s");
        srv.breed_cycle();
        assert_eq!(srv.mobs.len(), 3);
        let baby = srv.mobs.iter().find(|m| m.age < 0.0).expect("un petit est ne");
        assert_eq!(baby.age, -mk::BABY_TIME, "20 minutes pour grandir");
        assert!(srv.mobs.iter().filter(|m| m.age >= 0.0).all(|m| m.breed_cd == mk::BREED_REST), "5 minutes de repos");
        // Pas de second petit tout de suite.
        for _ in 0..5 {
            srv.breed_cycle();
        }
        assert_eq!(srv.mobs.len(), 3);
    }
}

#[cfg(test)]
mod dim_tests {
    use super::*;
    use shared::blocks::*;
    use shared::mobs as mk;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    fn player(srv: &mut Server, pos: [f64; 3]) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        rx
    }

    fn settle(srv: &mut Server) {
        for _ in 0..12 {
            srv.tick_signal();
        }
    }

    #[test]
    fn powered_explosive_blows_up() {
        let (mut srv, c) = lab();
        let y = c[1] + 1;
        let (lever, bomb) = ([c[0] - 1, y, c[2]], [c[0], y, c[2]]);
        srv.world.set(bomb, EXPLOSIVE, 0);
        srv.world.set(lever, LEVER, 1);
        settle(&mut srv);
        // Amorce : le bloc devient une charge qui saute un peu et retombe, et n'eclate qu'au bout de 80 ticks.
        assert_eq!(srv.world.get(bomb).unwrap().0, AIR);
        assert!(srv.world.falling.iter().any(|f| f.fuse.is_some()), "amorce, pas encore explose");
        for _ in 0..4 {
            srv.tick_falling();
        }
        let f = srv.world.falling.iter().find(|f| f.fuse.is_some()).unwrap();
        assert!(f.pos.y > y as f64 + 0.3, "elle saute : {}", f.pos.y);
        for _ in 0..66 {
            srv.tick_falling();
        }
        assert!(srv.world.falling.iter().any(|f| f.fuse.is_some()), "la meche brule encore");
        assert_eq!(srv.world.get([c[0], c[1], c[2]]).unwrap().0, STONE);
        for _ in 0..12 {
            srv.tick_falling();
        }
        assert!(srv.world.falling.is_empty());
        assert_eq!(srv.world.get([c[0], c[1], c[2]]).unwrap().0, AIR, "la dalle sous l'explosif est detruite");
    }

    #[test]
    fn portals_and_boss() {
        let (mut srv, c) = lab();
        let start = [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5];
        let rx = player(&mut srv, start);

        // Aller a Yomi : on arrive dans le voile d'un torii neuf, les pieds sur son seuil.
        srv.travel(1, 1);
        let cl = &srv.clients[&1];
        assert_eq!((cl.dim, srv.dim), (1, 1));
        let p = [cl.pos[0].floor() as i32, cl.pos[1].floor() as i32, cl.pos[2].floor() as i32];
        assert_eq!(srv.world.get(p), Some((ABYSS_PORTAL, 2)));
        assert_eq!(srv.world.get([p[0], p[1] - 1, p[2]]).unwrap().0, OBSIDIAN);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Dimension { dim: 1, .. })));

        // Un clic sur le voile ramene a la surface, au meme endroit (a huit blocs pres).
        srv.use_item(1, Some((p, p)));
        assert_eq!((srv.clients[&1].dim, srv.dim), (0, 0));
        assert_eq!(srv.clients[&1].pos[0].floor() as i32, c[0]);

        // Zenith : arrivee sur l'ile, le Wyrm s'eveille et sa barre de vie est envoyee.
        srv.travel(1, 2);
        let pos = Vec3::from(srv.clients[&1].pos);
        assert_eq!(srv.clients[&1].dim, 2);
        assert_eq!(srv.world.get([0, pos.y.floor() as i32 - 1, 12]).unwrap().0, ZENITH_STONE);
        srv.spawn_cycle();
        assert!(srv.mobs.iter().any(|m| m.kind == mk::WYRM));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Boss { hp: Some(_), .. })));

        // Il vole sans tomber, puis meurt : butin au centre et plus jamais de reapparition.
        let start = srv.mobs.iter().find(|m| m.kind == mk::WYRM).unwrap().pos;
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let wyrm = srv.mobs.iter_mut().find(|m| m.kind == mk::WYRM).unwrap();
        assert!(wyrm.pos.y > 70.0, "le Wyrm doit rester en l'air");
        assert!(wyrm.pos.distance(start) > 5.0, "le Wyrm doit se deplacer");
        wyrm.hp = 0.0;
        for _ in 0..(mobs::ryujin::DEATH_TICKS + 2) {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(srv.world.boss_dead);
        assert!((1..H as i32).any(|y| srv.world.get([0, y, 0]).is_some_and(|(b, _)| b == blocks::RYU_TAMA)));
        srv.spawn_cycle();
        assert!(!srv.mobs.iter().any(|m| m.kind == mk::WYRM));

        // Le portail central ramene a la surface.
        let top = (1..H as i32).rev().find(|&y| srv.world.get([2, y, 0]).is_some_and(|(b, _)| b == ZENITH_PORTAL)).unwrap();
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            (cl.dead, cl.hp, cl.pos) = (false, 20.0, [2.5, top as f64, 2.5]);
        }
        srv.use_item(1, Some(([2, top, 0], [2, top, 1])));
        assert_eq!(srv.clients[&1].dim, 0);
    }

    #[test]
    fn dens_hold_loot_and_summon_oni() {
        const SEED: shared::gen::Seed = shared::gen::Seed::current(20251);
        let mut srv = Server::new(SEED.n, None);
        let (cx, cz) = (0..40)
            .flat_map(|cx| (0..40).map(move |cz| (cx, cz)))
            .find(|(cx, cz)| {
                // Une taniere : sa stele et ses deux coffres (pas le repaire de jorogumo d'une galerie de mine).
                let c = shared::gen::generate(0, SEED, *cx, *cz);
                // G74 : une taniere d'oni (la stele tire son yokai au hasard, comme le donjon de Minecraft).
                c.b.iter().zip(&c.m).any(|(b, m)| *b == SPAWNER && *m == mk::ZOMBIE as u8) && c.b.iter().filter(|b| **b == shared::blocks::CHEST).count() >= 2
            })
            .expect("une taniere");
        srv.world.ensure((cx, cz));
        // Les coffres poses par la generation sont garnis des que le chunk existe.
        assert!(srv.world.chests.len() >= 2);
        assert!(srv.world.chests.values().all(|c| c.iter().flatten().count() >= 1));
        // Un coffre vide par un joueur ne se regarnit pas.
        let key = *srv.world.chests.keys().next().unwrap();
        srv.world.chests.insert(key, vec![None; 27]);
        srv.world.chunks.remove(&(cx, cz));
        srv.world.ensure((cx, cz));
        assert_eq!(srv.world.chests[&key].iter().flatten().count(), 0);

        // La stele fait surgir des oni tant qu'un joueur est proche, quatre au plus autour d'elle.
        let stele = *srv.world.signal.iter().find(|p| srv.world.get(**p).is_some_and(|x| x.0 == SPAWNER)).expect("stele recensee");
        let at = Vec3::new(stele[0] as f64 + 0.5, stele[1] as f64, stele[2] as f64 + 0.5);
        let near = |srv: &Server| srv.mobs.iter().filter(|m| m.kind == mk::ZOMBIE && m.pos.distance(at) < 9.0).count();
        for _ in 0..100 {
            srv.spawn_cycle();
        }
        assert_eq!(near(&srv), 0, "personne autour : rien ne sort");
        let _rx = player(&mut srv, [at.x + 1.0, at.y, at.z]);
        for _ in 0..300 {
            srv.spawn_cycle();
        }
        assert!((1..=4).contains(&near(&srv)), "oni autour de la stele : {}", near(&srv));
    }

    /// D12h : la stele du trone de la forteresse de Yomi fait surgir des wanyudo ; ses coffres sont garnis.
    #[test]
    fn the_fortress_throne_summons_wanyudo() {
        const SEED: shared::gen::Seed = shared::gen::Seed::current(12345);
        let mut srv = Server::new(SEED.n, None);
        srv.enter(1);
        let (throne, turn) = (-6..6)
            .flat_map(|i| (-6..6).map(move |j| (i, j)))
            .filter_map(|(i, j)| shared::toride::fortress(SEED, i, j))
            .find_map(|f| {
                let t = f.pieces.iter().find(|p| p.kind == shared::toride::Kind::Throne)?;
                let c = f.pieces.iter().find(|p| p.chest)?;
                Some((t.bb, c.bb))
            })
            .expect("une forteresse avec un trone et un coffre");
        for bb in [throne, turn] {
            for cz in bb.z0.div_euclid(16)..=bb.z1.div_euclid(16) {
                for cx in bb.x0.div_euclid(16)..=bb.x1.div_euclid(16) {
                    srv.world.ensure((cx, cz));
                }
            }
        }
        let chest = *srv.world.chests.keys().find(|p| turn.inside(**p)).expect("le coffre du tournant");
        assert!((1..=4).contains(&srv.world.chests[&chest].iter().flatten().count()));
        let stele = *srv.world.signal.iter().find(|p| srv.world.get(**p).is_some_and(|x| x.0 == SPAWNER && x.1 == mk::BRAISIER as u8)).expect("stele du trone");
        let at = Vec3::new(stele[0] as f64 + 0.5, stele[1] as f64, stele[2] as f64 + 0.5);
        let _rx = player(&mut srv, [at.x + 1.0, at.y, at.z]);
        srv.clients.get_mut(&1).unwrap().dim = 1;
        for _ in 0..300 {
            srv.spawn_cycle();
        }
        let near = srv.mobs.iter().filter(|m| m.kind == mk::BRAISIER && m.pos.distance(at) < 9.0).count();
        assert!((1..=4).contains(&near), "{near}");
    }

    /// D12i : un bastion de Yomi se peuple a sa naissance (inoshishi-bito, inoshishi-musha, yama-inoshishi aux
    /// etables), et ses gardes restent ; ses coffres tirent leurs tables.
    #[test]
    fn bastions_are_guarded() {
        const SEED: shared::gen::Seed = shared::gen::Seed::current(12345);
        let mut srv = Server::new(SEED.n, None);
        srv.enter(1);
        let mut kinds = std::collections::HashSet::new();
        // G96 : en generation 4, les bastions de Minecraft (`shiro`) : les logis (depart 73) et les etables (74).
        let bastions: Vec<_> = (-6..6).flat_map(|i| (-6..6).map(move |j| (i, j))).filter_map(|(i, j)| shared::onigashima::bastion4(SEED, i, j)).collect();
        for start in [73u16, 74] {
            let b = bastions.iter().filter(|b| b.parts[0].id == start).max_by_key(|b| b.parts.len()).expect("cette forme");
            for cz in b.lo[2].div_euclid(16)..=b.hi[2].div_euclid(16) {
                for cx in b.lo[0].div_euclid(16)..=b.hi[0].div_euclid(16) {
                    srv.world.ensure((cx, cz));
                }
            }
            let chests: Vec<_> = srv.world.chests.iter().filter(|(p, _)| b.boxes.iter().any(|(lo, hi)| shared::kumitate::inside(**p, *lo, *hi))).collect();
            assert!(chests.len() >= 2 && chests.iter().all(|(_, s)| s.iter().flatten().count() >= 2), "{start} : {} coffres", chests.len());
        }
        srv.settle_guards();
        assert!(srv.world.new_guards.is_empty());
        for m in &srv.mobs {
            assert!(m.pet.kept);
            kinds.insert(m.kind);
        }
        for k in [mk::INOSHISHI_BITO, mk::INOSHISHI_MUSHA, mk::YAMA_INOSHISHI] {
            assert!(kinds.contains(&k), "{k}");
        }
        // Le musha a sa hache d'or.
        let musha = srv.mobs.iter().find(|m| m.kind == mk::INOSHISHI_MUSHA).unwrap();
        assert!(musha.hand.is_some_and(|s| s.id == shared::items::tool_id(shared::items::AXE, 6)));
    }

    #[test]
    fn dimensions_generate_differently() {
        let abyss = shared::gen::generate(1, shared::gen::Seed::current(7), 0, 0);
        let count = |c: &shared::chunk::Chunk, b: blocks::B| c.b.iter().filter(|x| **x == b).count();
        // La roche de Yomi (ou le basalte des coulees, qui la remplace) et ses cavernes.
        let solid = (0..16 * 16 * 128).filter(|i| !matches!(abyss.b[*i], AIR | LAVA)).count();
        let open = (0..16 * 16 * 128).filter(|i| abyss.b[*i] == AIR).count();
        assert!(solid > 5000 && open > 2000, "{solid} {open}");
        assert_eq!(abyss.get(3, 127, 3), BEDROCK);
        let zenith = shared::gen::generate(2, shared::gen::Seed::current(7), 0, 0);
        // L'autel du retour reste vide tant que le Ryujin vit ; deux de ses quatre torches sont dans ce chunk.
        assert_eq!(count(&zenith, ZENITH_PORTAL), 0);
        assert_eq!(count(&zenith, TORCH), 2);
        assert!(count(&zenith, ZENITH_STONE) > 1000);
        // Loin de l'ile centrale mais avant les ilots : le vide.
        assert_eq!(count(&shared::gen::generate(2, shared::gen::Seed::current(7), 7, 0), AIR), shared::chunk::VOL);
    }
}
