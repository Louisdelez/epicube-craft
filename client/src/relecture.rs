//! Vague 6 des extensions : la relecture (ReplayMod, Flashback). Pendant une partie, tout ce que le serveur envoie
//! au jeu est ecrit dans un fichier du dossier `relectures`, avec l'heure de son arrivee, et l'etat du joueur local
//! (ou il est, ou il regarde, ce qu'il tient...) que le serveur ne lui renvoie pas. Plus tard, l'ecran
//! « Relectures » rejoue ce fichier a la place d'un serveur : le monde revit tel qu'il etait, le joueur enregistre
//! y est un corps parmi les autres, et l'on regarde d'une camera libre, a la vitesse que l'on veut.
//!
//! Le fichier :
//! - une entete : `EPICREL\0`, le format (u16), la version du protocole (u32), le debut (secondes depuis 1970, u64),
//!   la duree en millisecondes (u64, ecrite a la fin ; 0 si la partie s'est mal terminee), puis le nom du joueur et
//!   le lieu (u16 de longueur, puis le texte) ;
//! - des blocs : longueur compressee (u32), longueur brute (u32), heure de la derniere entree (u32, en ms), puis les
//!   octets compresses (deflate). Un bloc tient au plus 256 Ko bruts ou cinq secondes : le fichier s'ecrit au fil de
//!   la partie, rien n'est garde en memoire, et un arret brutal ne perd que le dernier bloc ;
//! - dans un bloc, des entrees : heure (u32, ms depuis le debut), sorte (u8), longueur (u32) et contenu. Un message du
//!   serveur est garde tel qu'il voyage (bincode) ; l'etat du joueur local tient en 73 octets (`Moi`).
//!
//! Un fichier d'une autre version du protocole est refuse, avec un message clair : ses messages ne se reliraient pas.
use crate::net::Net;
use crate::ui::Ui;
use crate::{App, Input};
use glam::Vec3;
use shared::chunk::Chunk;
use shared::proto::{act, queue_msg, read_msg, ServerMsg, PROTOCOL_VERSION};
use std::io::{self, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender, SyncSender};
use std::sync::{Arc, Mutex};
use web_time::Instant;
use winit::keyboard::KeyCode;

/// Le dossier des relectures, a cote de celui des sauvegardes.
pub const DIR: &str = "relectures";
pub const EXT: &str = "relecture";
const MAGIC: &[u8; 8] = b"EPICREL\0";
const FORMAT: u16 = 1;
/// Ou se trouve la duree dans l'entete (apres la magie, le format, le protocole et le debut).
const OFF_DUREE: u64 = 8 + 2 + 4 + 8;
/// Un bloc se ferme a 256 Ko bruts, ou apres cinq secondes.
const BLOC: usize = 256 * 1024;
const BLOC_MS: u32 = 5000;
/// Un bloc illisible (fichier abime) : au-dela, on s'arrete.
const BLOC_MAX: usize = 64 << 20;
/// Le nom d'une relecture : au plus tant de lettres.
pub const NOM_MAX: usize = 40;

/// Les sortes d'entrees.
pub mod sorte {
    /// Un message du serveur, tel qu'il voyage.
    pub const SERVEUR: u8 = 0;
    /// L'etat du joueur local (`Moi`), vingt fois par seconde.
    pub const MOI: u8 = 1;
    /// Le skin du joueur local.
    pub const SKIN: u8 = 2;
}

/// L'identifiant du spectateur de la relecture : le joueur enregistre garde le sien et devient un autre joueur.
pub const SPECTATEUR: u32 = u32::MAX - 1;

/// Les vitesses de lecture.
pub const VITESSES: [f32; 6] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0];

/// Pourquoi une relecture ne se lit pas.
#[derive(Debug, PartialEq)]
pub enum Erreur {
    /// Ce n'est pas une relecture, ou elle est abimee.
    Illisible(String),
    /// Elle vient d'une autre version du jeu.
    Version(u32),
}

impl std::fmt::Display for Erreur {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Erreur::Illisible(why) => write!(f, "Relecture illisible : {why}"),
            Erreur::Version(p) => write!(f, "Cette relecture vient d'une autre version du jeu (protocole {p}, celui-ci : {PROTOCOL_VERSION}) : elle ne peut pas être lue."),
        }
    }
}

impl From<io::Error> for Erreur {
    fn from(e: io::Error) -> Erreur {
        Erreur::Illisible(e.to_string())
    }
}

/// L'entete d'une relecture.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Entete {
    pub protocole: u32,
    /// Le debut de l'enregistrement, en secondes depuis 1970.
    pub debut: u64,
    /// Sa duree en millisecondes (0 : inconnue, la partie s'est mal terminee).
    pub duree_ms: u64,
    pub joueur: String,
    pub lieu: String,
}

fn ecrire_texte<W: Write>(w: &mut W, t: &str) -> io::Result<()> {
    let b = &t.as_bytes()[..t.len().min(1024)];
    w.write_all(&(b.len() as u16).to_le_bytes())?;
    w.write_all(b)
}

fn lire_u16<R: Read>(r: &mut R) -> io::Result<u16> {
    let mut b = [0u8; 2];
    r.read_exact(&mut b)?;
    Ok(u16::from_le_bytes(b))
}

fn lire_u32<R: Read>(r: &mut R) -> io::Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_le_bytes(b))
}

fn lire_u64<R: Read>(r: &mut R) -> io::Result<u64> {
    let mut b = [0u8; 8];
    r.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

fn lire_texte<R: Read>(r: &mut R) -> io::Result<String> {
    let n = lire_u16(r)? as usize;
    let mut b = vec![0u8; n];
    r.read_exact(&mut b)?;
    Ok(String::from_utf8_lossy(&b).into_owned())
}

impl Entete {
    fn ecrire<W: Write>(&self, w: &mut W) -> io::Result<()> {
        w.write_all(MAGIC)?;
        w.write_all(&FORMAT.to_le_bytes())?;
        w.write_all(&self.protocole.to_le_bytes())?;
        w.write_all(&self.debut.to_le_bytes())?;
        w.write_all(&self.duree_ms.to_le_bytes())?;
        ecrire_texte(w, &self.joueur)?;
        ecrire_texte(w, &self.lieu)
    }

    /// Lit l'entete ; refuse ce qui n'est pas une relecture, ou une relecture d'une autre version du protocole.
    pub fn lire<R: Read>(r: &mut R) -> Result<Entete, Erreur> {
        let mut magic = [0u8; 8];
        r.read_exact(&mut magic).map_err(|_| Erreur::Illisible("fichier trop court".into()))?;
        if &magic != MAGIC {
            return Err(Erreur::Illisible("ce n'est pas une relecture".into()));
        }
        let format = lire_u16(r)?;
        if format != FORMAT {
            return Err(Erreur::Illisible(format!("format {format} inconnu")));
        }
        let protocole = lire_u32(r)?;
        if protocole != PROTOCOL_VERSION {
            return Err(Erreur::Version(protocole));
        }
        let debut = lire_u64(r)?;
        let duree_ms = lire_u64(r)?;
        let joueur = lire_texte(r)?;
        let lieu = lire_texte(r)?;
        Ok(Entete { protocole, debut, duree_ms, joueur, lieu })
    }
}

/// Ecrit une relecture au fil de l'eau : les entrees s'accumulent dans un bloc, qui part compresse quand il est plein.
pub struct Ecrivain<W: Write + Seek> {
    w: W,
    brut: Vec<u8>,
    /// L'heure de la premiere et de la derniere entree du bloc en cours, et de la derniere ecrite.
    t_bloc: Option<u32>,
    t_fin: u32,
}

impl<W: Write + Seek> Ecrivain<W> {
    pub fn new(mut w: W, entete: &Entete) -> io::Result<Self> {
        entete.ecrire(&mut w)?;
        Ok(Ecrivain { w, brut: Vec::with_capacity(BLOC + 4096), t_bloc: None, t_fin: 0 })
    }

    /// Ajoute une entree. Les heures ne reculent jamais (deux fils ecrivent : le reseau et le jeu).
    pub fn ajouter(&mut self, t: u32, sorte: u8, data: &[u8]) -> io::Result<()> {
        let t = t.max(self.t_fin);
        self.t_fin = t;
        let debut = *self.t_bloc.get_or_insert(t);
        self.brut.extend_from_slice(&t.to_le_bytes());
        self.brut.push(sorte);
        self.brut.extend_from_slice(&(data.len() as u32).to_le_bytes());
        self.brut.extend_from_slice(data);
        if self.brut.len() >= BLOC || t.saturating_sub(debut) >= BLOC_MS {
            self.vider()?;
        }
        Ok(())
    }

    /// Ferme le bloc en cours et l'ecrit.
    pub fn vider(&mut self) -> io::Result<()> {
        if self.brut.is_empty() {
            return Ok(());
        }
        let z = miniz_oxide::deflate::compress_to_vec(&self.brut, 3);
        self.w.write_all(&(z.len() as u32).to_le_bytes())?;
        self.w.write_all(&(self.brut.len() as u32).to_le_bytes())?;
        self.w.write_all(&self.t_fin.to_le_bytes())?;
        self.w.write_all(&z)?;
        self.w.flush()?;
        self.brut.clear();
        self.t_bloc = None;
        Ok(())
    }

    /// Termine : le dernier bloc, puis la duree dans l'entete.
    pub fn finir(mut self) -> io::Result<W> {
        self.vider()?;
        self.w.seek(SeekFrom::Start(OFF_DUREE))?;
        self.w.write_all(&(self.t_fin.max(1) as u64).to_le_bytes())?;
        self.w.seek(SeekFrom::End(0))?;
        self.w.flush()?;
        Ok(self.w)
    }
}

/// Une entree relue.
#[derive(Debug, PartialEq, Clone)]
pub struct Entree {
    pub t: u32,
    pub sorte: u8,
    pub data: Vec<u8>,
}

/// Relit une relecture bloc par bloc : un seul bloc decompresse en memoire.
pub struct Lecteur<R: Read> {
    r: R,
    brut: Vec<u8>,
    at: usize,
}

impl<R: Read> Lecteur<R> {
    /// Ouvre une relecture : son entete, puis le lecteur de ses entrees.
    pub fn ouvrir(mut r: R) -> Result<(Entete, Lecteur<R>), Erreur> {
        let e = Entete::lire(&mut r)?;
        Ok((e, Lecteur { r, brut: Vec::new(), at: 0 }))
    }

    /// Le bloc suivant ; faux a la fin du fichier, ou sur un bloc coupe (la partie s'est mal terminee).
    fn bloc(&mut self) -> bool {
        let mut tete = [0u8; 12];
        if self.r.read_exact(&mut tete).is_err() {
            return false;
        }
        let clen = u32::from_le_bytes(tete[0..4].try_into().unwrap_or_default()) as usize;
        let rlen = u32::from_le_bytes(tete[4..8].try_into().unwrap_or_default()) as usize;
        if clen > BLOC_MAX || rlen > BLOC_MAX {
            return false;
        }
        let mut z = vec![0u8; clen];
        if self.r.read_exact(&mut z).is_err() {
            return false;
        }
        match miniz_oxide::inflate::decompress_to_vec_with_limit(&z, rlen.max(1)) {
            Ok(b) => {
                self.brut = b;
                self.at = 0;
                true
            }
            Err(_) => false,
        }
    }

    /// L'entree suivante ; None a la fin.
    pub fn suivante(&mut self) -> Option<Entree> {
        loop {
            if self.at + 9 <= self.brut.len() {
                let b = &self.brut[self.at..];
                let t = u32::from_le_bytes(b[0..4].try_into().ok()?);
                let sorte = b[4];
                let n = u32::from_le_bytes(b[5..9].try_into().ok()?) as usize;
                if 9 + n > b.len() {
                    // Une entree coupee : le bloc est abime, on passe au suivant.
                    self.at = self.brut.len();
                    continue;
                }
                let data = b[9..9 + n].to_vec();
                self.at += 9 + n;
                return Some(Entree { t, sorte, data });
            }
            if !self.bloc() {
                return None;
            }
        }
    }
}

/// La duree d'une relecture mal terminee : la derniere heure de ses blocs, lus en sautant leur contenu.
fn duree_par_blocs<R: Read + Seek>(r: &mut R) -> u64 {
    let mut fin = 0u32;
    let (Ok(at), Ok(len)) = (r.stream_position(), r.seek(SeekFrom::End(0))) else { return 0 };
    if r.seek(SeekFrom::Start(at)).is_err() {
        return 0;
    }
    loop {
        let mut tete = [0u8; 12];
        if r.read_exact(&mut tete).is_err() {
            return fin as u64;
        }
        let clen = u32::from_le_bytes(tete[0..4].try_into().unwrap_or_default()) as i64;
        // Un bloc coupe (la partie s'est arretee net) ne compte pas.
        match r.seek(SeekFrom::Current(clen)) {
            Ok(p) if clen as usize <= BLOC_MAX && p <= len => {}
            _ => return fin as u64,
        }
        fin = fin.max(u32::from_le_bytes(tete[8..12].try_into().unwrap_or_default()));
    }
}

/// L'etat du joueur local a un instant : de quoi le montrer comme un autre joueur a la relecture.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Moi {
    /// La position des pieds, dans les coordonnees du monde.
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Voir `drapeau`.
    pub drapeaux: u8,
    pub tenu: shared::items::Id,
    pub second: shared::items::Id,
    pub armure: [shared::items::Id; 4],
    pub motifs: [u64; 2],
}

pub mod drapeau {
    pub const ACCROUPI: u8 = 1;
    /// Un coup de bras commence depuis l'etat precedent.
    pub const BRAS: u8 = 2;
    pub const COUCHE: u8 = 4;
    pub const GARDE: u8 = 8;
    pub const VISE: u8 = 16;
    pub const CHARGE: u8 = 32;
    pub const MANGE: u8 = 64;
}

const MOI_LEN: usize = 24 + 8 + 1 + 4 + 4 + 16 + 16;

impl Moi {
    pub fn encode(&self) -> Vec<u8> {
        let mut v = Vec::with_capacity(MOI_LEN);
        for p in self.pos {
            v.extend_from_slice(&p.to_le_bytes());
        }
        v.extend_from_slice(&self.yaw.to_le_bytes());
        v.extend_from_slice(&self.pitch.to_le_bytes());
        v.push(self.drapeaux);
        v.extend_from_slice(&self.tenu.to_le_bytes());
        v.extend_from_slice(&self.second.to_le_bytes());
        for a in self.armure {
            v.extend_from_slice(&a.to_le_bytes());
        }
        for m in self.motifs {
            v.extend_from_slice(&m.to_le_bytes());
        }
        v
    }

    pub fn decode(b: &[u8]) -> Option<Moi> {
        if b.len() < MOI_LEN {
            return None;
        }
        let f64_at = |i: usize| f64::from_le_bytes(b[i..i + 8].try_into().unwrap_or_default());
        let f32_at = |i: usize| f32::from_le_bytes(b[i..i + 4].try_into().unwrap_or_default());
        let id_at = |i: usize| shared::items::Id::from_le_bytes(b[i..i + 4].try_into().unwrap_or_default());
        let u64_at = |i: usize| u64::from_le_bytes(b[i..i + 8].try_into().unwrap_or_default());
        Some(Moi {
            pos: [f64_at(0), f64_at(8), f64_at(16)],
            yaw: f32_at(24),
            pitch: f32_at(28),
            drapeaux: b[32],
            tenu: id_at(33),
            second: id_at(37),
            armure: [id_at(41), id_at(45), id_at(49), id_at(53)],
            motifs: [u64_at(57), u64_at(65)],
        })
    }

    fn tenue(&self) -> ([shared::items::Id; 4], shared::items::Id, shared::items::Id, [u64; 2]) {
        (self.armure, self.tenu, self.second, self.motifs)
    }
}

/// Les messages qui ne concernent que le joueur enregistre (ses fenetres, sa vie, ses deplacements imposes) : a la
/// relecture, ils derangeraient la camera libre ou ouvriraient des ecrans.
pub fn garder(msg: &ServerMsg) -> bool {
    use ServerMsg as S;
    !matches!(
        msg,
        S::Refused { .. }
            | S::Challenge { .. }
            | S::Teleport { .. }
            | S::Look { .. }
            | S::Knock { .. }
            | S::Window { .. }
            | S::Container { .. }
            | S::Inventory { .. }
            | S::Stats { .. }
            | S::Died { .. }
            | S::Sleep { .. }
            | S::Ride { .. }
            | S::Spectate { .. }
            | S::Rules { .. }
            | S::Effects { .. }
            | S::PostEffect { .. }
            | S::Dialog { .. }
            | S::Transfer { .. }
            | S::Credits
            | S::Ping { .. }
            | S::Pong { .. }
            | S::EditSign { .. }
            | S::EditMeirei { .. }
            | S::EditHinagata { .. }
            | S::EditKumiki { .. }
            | S::EditKensa { .. }
            | S::EditShiken { .. }
            | S::OpenBook { .. }
            | S::Trades { .. }
            | S::Offers { .. }
            | S::ShieldDown { .. }
            | S::Steed { .. }
            | S::Starving { .. }
            | S::Saving
            | S::ChunkShared { .. }
            | S::Encoded(_)
    )
}

/// Change les entrees relues en messages du serveur pour le jeu : le joueur enregistre devient un autre joueur
/// (le spectateur prend l'identifiant `SPECTATEUR`), ses etats deviennent ses positions, sa tenue et ses gestes.
pub struct Traduction {
    nom: String,
    moi: Option<u32>,
    skin: Option<Vec<u8>>,
    avant: Option<Moi>,
}

impl Traduction {
    pub fn new(nom: &str) -> Traduction {
        Traduction { nom: if nom.is_empty() { "Joueur".into() } else { nom.to_string() }, moi: None, skin: None, avant: None }
    }

    pub fn traduire(&mut self, e: &Entree, out: &mut Vec<ServerMsg>) {
        match e.sorte {
            sorte::SERVEUR => {
                let Ok(msg) = read_msg::<_, ServerMsg>(&mut &e.data[..]) else { return };
                match msg {
                    ServerMsg::Welcome { id, seed, spawn, time, dim, gen } => {
                        self.moi = Some(id);
                        self.avant = None;
                        out.push(ServerMsg::Welcome { id: SPECTATEUR, seed, spawn, time, dim, gen });
                        out.push(ServerMsg::PlayerJoin { id, name: self.nom.clone(), account: [0; 16], platform: 0 });
                        if let Some(data) = &self.skin {
                            out.push(ServerMsg::PlayerSkin { id, data: data.clone() });
                        }
                    }
                    m if garder(&m) => out.push(m),
                    _ => {}
                }
            }
            sorte::MOI => {
                let (Some(id), Some(m)) = (self.moi, Moi::decode(&e.data)) else { return };
                out.push(ServerMsg::PlayerPos { id, pos: m.pos, yaw: m.yaw as f64, pitch: m.pitch as f64 });
                if self.avant.map(|a| a.tenue()) != Some(m.tenue()) {
                    out.push(ServerMsg::Gear { id, armor: m.armure, held: m.tenu, off: m.second, art: m.motifs, head: 0 });
                }
                let avant = self.avant.map_or(0, |a| a.drapeaux);
                let bascules = [
                    (drapeau::ACCROUPI, act::SNEAK, act::STAND),
                    (drapeau::COUCHE, act::SLEEP, act::WAKE),
                    (drapeau::GARDE, act::GUARD_UP, act::GUARD_DOWN),
                    (drapeau::VISE, act::AIM, act::RELEASE),
                    (drapeau::CHARGE, act::CHARGE, act::UNCHARGE),
                    (drapeau::MANGE, act::EAT, act::UNEAT),
                ];
                for (bit, on, off) in bascules {
                    let (a, b) = (avant & bit != 0, m.drapeaux & bit != 0);
                    if a != b {
                        out.push(ServerMsg::PlayerAct { id, act: if b { on } else { off } });
                    }
                }
                if m.drapeaux & drapeau::BRAS != 0 {
                    out.push(ServerMsg::PlayerAct { id, act: act::SWING });
                }
                self.avant = Some(m);
            }
            sorte::SKIN => {
                self.skin = Some(e.data.clone());
                if let Some(id) = self.moi {
                    out.push(ServerMsg::PlayerSkin { id, data: e.data.clone() });
                }
            }
            _ => {}
        }
    }
}

/// L'heure de lecture : elle avance avec le temps reel multiplie par la vitesse, sauf en pause ; aller plus loin
/// saute ; revenir en arriere demande de tout reprendre depuis le debut (le monde ne se defait pas).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Horloge {
    /// En millisecondes de partie.
    pub t: f64,
}

/// Ce que demande un deplacement sur la frise.
#[derive(Debug, PartialEq)]
pub enum Saut {
    /// En avant : on y va en rejouant vite ce qui separe.
    Avance(u64),
    /// En arriere : la relecture repart du debut et rejoue vite jusque-la.
    Recommence(u64),
}

impl Horloge {
    pub fn avancer(&mut self, reel_ms: f64, pause: bool, vitesse: f32, duree: Option<u64>) {
        if !pause {
            self.t += reel_ms.max(0.0) * vitesse as f64;
        }
        if let Some(d) = duree {
            self.t = self.t.min(d as f64);
        }
    }

    pub fn viser(&self, cible: u64) -> Saut {
        if cible as f64 >= self.t {
            Saut::Avance(cible)
        } else {
            Saut::Recommence(cible)
        }
    }
}

/// La vitesse suivante (ou precedente) de la liste.
pub fn vitesse_suivante(v: f32, plus: bool) -> f32 {
    let k = VITESSES.iter().position(|x| (*x - v).abs() < 1e-3).unwrap_or(2);
    let k = if plus { (k + 1).min(VITESSES.len() - 1) } else { k.saturating_sub(1) };
    VITESSES[k]
}

// ---------------------------------------------------------------------------------------------------------------
// L'enregistrement.

/// Ce qui part vers le fil d'ecriture.
enum Envoi {
    Entree(u32, u8, Vec<u8>),
    /// Un chunk passe par la memoire (le solo) : le fil d'ecriture l'encode comme s'il avait voyage.
    Chunk(u32, i32, i32, Chunk),
}

/// De quoi ajouter a l'enregistrement en cours, depuis n'importe quel fil.
#[derive(Clone)]
pub struct Prise {
    tx: Sender<Envoi>,
    debut: Instant,
}

impl Prise {
    fn ms(&self) -> u32 {
        self.debut.elapsed().as_millis().min(u32::MAX as u128) as u32
    }

    /// Un message du serveur, tel qu'il est arrive.
    pub fn serveur(&self, msg: &ServerMsg) {
        let mut v = Vec::new();
        if queue_msg(&mut v, msg).is_ok() {
            let _ = self.tx.send(Envoi::Entree(self.ms(), sorte::SERVEUR, v));
        }
    }

    pub fn chunk(&self, cx: i32, cz: i32, c: Chunk) {
        let _ = self.tx.send(Envoi::Chunk(self.ms(), cx, cz, c));
    }

    fn brut(&self, s: u8, data: Vec<u8>) {
        let _ = self.tx.send(Envoi::Entree(self.ms(), s, data));
    }
}

/// Partagee entre le jeu et le fil de lecture du reseau : l'enregistrement en cours, s'il y en a un.
pub type Branche = Arc<Mutex<Option<Prise>>>;

/// L'enregistrement de la partie en cours. Il se termine quand on le laisse tomber (la partie quittee).
pub struct Enregistrement {
    branche: Branche,
    prise: Option<Prise>,
    fil: Option<std::thread::JoinHandle<()>>,
    pub chemin: PathBuf,
    /// Le temps depuis le dernier etat du joueur, et le coup de bras de l'image d'avant.
    pas: f32,
    bras: f32,
    bras_vu: bool,
}

/// Un nom de fichier libre dans le dossier des relectures : « 2026-12-18_14.03.22 », « ..._2 »...
fn chemin_libre(dir: &Path, base: &str) -> PathBuf {
    let mut p = dir.join(format!("{base}.{EXT}"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{base}_{n}.{EXT}"));
        n += 1;
    }
    p
}

impl Enregistrement {
    /// Commence a enregistrer ce qui arrive par cette connexion.
    pub fn commencer(branche: &Branche, joueur: &str, lieu: &str, skin: Vec<u8>) -> io::Result<Enregistrement> {
        let dir = PathBuf::from(DIR);
        std::fs::create_dir_all(&dir)?;
        let debut = crate::saves::now();
        let chemin = chemin_libre(&dir, &crate::stamp(debut as i64));
        let fichier = std::fs::File::create(&chemin)?;
        let entete = Entete { protocole: PROTOCOL_VERSION, debut, duree_ms: 0, joueur: joueur.to_string(), lieu: lieu.to_string() };
        let mut ecrivain = Ecrivain::new(BufWriter::with_capacity(1 << 16, fichier), &entete)?;
        let (tx, rx) = mpsc::channel::<Envoi>();
        let nom = chemin.display().to_string();
        let fil = std::thread::Builder::new().name("relecture-ecriture".into()).spawn(move || {
            let mut panne = false;
            for e in rx {
                if panne {
                    continue;
                }
                let r = match e {
                    Envoi::Entree(t, s, data) => ecrivain.ajouter(t, s, &data),
                    Envoi::Chunk(t, cx, cz, c) => {
                        let msg = ServerMsg::Chunk { cx, cz, data: shared::chunk::wire(&c.encode()) };
                        let mut v = Vec::new();
                        match queue_msg(&mut v, &msg) {
                            Ok(()) => ecrivain.ajouter(t, sorte::SERVEUR, &v),
                            Err(e) => Err(e),
                        }
                    }
                };
                if let Err(e) = r {
                    eprintln!("Relecture : écriture impossible ({nom}) : {e}");
                    panne = true;
                }
            }
            if let Err(e) = ecrivain.finir() {
                eprintln!("Relecture : fin d'écriture impossible ({nom}) : {e}");
            }
        })?;
        let prise = Prise { tx, debut: Instant::now() };
        prise.brut(sorte::SKIN, skin);
        if let Ok(mut b) = branche.lock() {
            *b = Some(prise.clone());
        }
        println!("Relecture : enregistrement dans {}", chemin.display());
        Ok(Enregistrement { branche: branche.clone(), prise: Some(prise), fil: Some(fil), chemin, pas: 0.0, bras: 0.0, bras_vu: false })
    }
}

impl Drop for Enregistrement {
    fn drop(&mut self) {
        if let Ok(mut b) = self.branche.lock() {
            *b = None;
        }
        self.prise = None;
        if let Some(f) = self.fil.take() {
            let _ = f.join();
            println!("Relecture enregistrée : {}", self.chemin.display());
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// La lecture.

/// Partage entre le jeu et le fil de lecture : ce que demande le spectateur, et ou en est la lecture.
#[derive(Debug)]
pub struct Pilote {
    pub pause: bool,
    pub vitesse: f32,
    /// Aller plus loin (en ms).
    pub aller: Option<u64>,
    /// Ou en est la lecture (ms), et sa duree.
    pub temps: u64,
    pub duree: u64,
    /// La fin est atteinte.
    pub fin: bool,
    /// La lecture rattrape un saut : elle rejoue tout, aussi vite qu'elle peut.
    pub rattrape: bool,
}

/// Ce que l'on garde du spectateur quand la relecture repart du debut.
#[derive(Clone, Copy, Debug)]
pub struct Garde {
    pub cam: ([f64; 3], f32, f32),
    pub vitesse_cam: f32,
    pub pause: bool,
    pub vitesse: f32,
    pub cache: bool,
    pub nuit: bool,
}

/// La relecture regardee : rangee dans la partie (`App::relecture`).
pub struct Vue {
    pub chemin: PathBuf,
    pub nom: String,
    pub pilote: Arc<Mutex<Pilote>>,
    /// La vitesse de la camera libre, en blocs par seconde (la molette).
    pub vitesse_cam: f32,
    /// La souris est rendue (Tab) : on clique sur la frise et les boutons.
    pub souris_libre: bool,
    /// Les commandes sont masquees (H).
    pub cache: bool,
    /// Revenir en arriere : la relecture repart du debut, jusqu'a cette heure (`Shell` s'en charge).
    pub relancer: Option<u64>,
    /// Apres un retour en arriere : la camera reste ou elle etait pendant que la relecture rattrape.
    pub garde_cam: Option<([f64; 3], f32, f32)>,
    /// La poignee de la frise, tenue a la souris (fraction de la duree).
    pub glisse: Option<f32>,
    /// Le nom du joueur enregistre, et depuis quand la camera attend de se placer derriere lui (voir
    /// `relecture_placer`).
    pub joueur: String,
    pub placer: Option<f32>,
    /// La vision nocturne du spectateur (N) : le monde se voit la nuit et sous terre.
    pub nuit: bool,
}

/// La lecture d'un fichier, a la place d'un serveur : un fil lit le fichier au rythme demande et envoie les messages
/// au jeu par les memes canaux que la connexion. Ce que le jeu envoie est oublie.
pub fn ouvrir(chemin: &Path, depart: u64) -> Result<(Net, Arc<Mutex<Pilote>>, Entete), Erreur> {
    let mut f = std::fs::File::open(chemin)?;
    let mut entete = Entete::lire(&mut BufReader::new(&mut f))?;
    if entete.duree_ms == 0 {
        // Mal terminee : sa duree se lit dans ses blocs.
        let mut r = BufReader::new(std::fs::File::open(chemin)?);
        Entete::lire(&mut r)?;
        entete.duree_ms = duree_par_blocs(&mut r);
    }
    let (_, lecteur) = Lecteur::ouvrir(BufReader::with_capacity(1 << 16, std::fs::File::open(chemin)?))?;
    // Une file bornee : quand le jeu a du retard (un saut en avant), la lecture l'attend au lieu de tout decoder
    // d'avance en memoire.
    let (in_tx, in_rx) = mpsc::sync_channel::<ServerMsg>(256);
    let (dec_tx, dec_rx) = mpsc::channel();
    let (out_tx, _) = mpsc::channel();
    let pilote = Arc::new(Mutex::new(Pilote { pause: false, vitesse: 1.0, aller: (depart > 0).then_some(depart), temps: 0, duree: entete.duree_ms, fin: false, rattrape: depart > 0 }));
    let ctl = pilote.clone();
    let (nom, duree) = (entete.joueur.clone(), entete.duree_ms);
    std::thread::Builder::new().name("relecture-lecture".into()).spawn(move || lire(lecteur, &nom, duree, ctl, in_tx, dec_tx))?;
    let net = Net { tx: out_tx, rx: in_rx, pong_at: Arc::new(Mutex::new(None)), decoded: Some(dec_rx), why: Arc::new(Mutex::new(None)), rec: Default::default(), recus: Default::default() };
    Ok((net, pilote, entete))
}

/// Le fil de lecture : il suit l'horloge et envoie au jeu tout ce qui est arrive avant elle.
fn lire<R: Read>(mut lecteur: Lecteur<R>, nom: &str, duree: u64, ctl: Arc<Mutex<Pilote>>, tx: SyncSender<ServerMsg>, dec: Sender<Option<crate::Decoded>>) {
    let mut tr = Traduction::new(nom);
    let mut horloge = Horloge::default();
    let mut attente: Option<Entree> = None;
    let mut fini = false;
    let mut dernier = Instant::now();
    let mut out = Vec::new();
    let envoyer = |mut msg: ServerMsg| -> Result<(), ()> {
        if let ServerMsg::Chunk { data, .. } = &mut msg {
            dec.send(crate::decode_chunk(&std::mem::take(data))).map_err(|_| ())?;
        }
        tx.send(msg).map_err(|_| ())
    };
    loop {
        // La partie quittee : plus personne ne tient le pilote.
        if Arc::strong_count(&ctl) <= 1 {
            return;
        }
        let (pause, vitesse, aller) = match ctl.lock() {
            Ok(mut c) => (c.pause, c.vitesse, c.aller.take()),
            Err(_) => return,
        };
        let now = Instant::now();
        let reel = now.duration_since(dernier).as_secs_f64() * 1000.0;
        dernier = now;
        if let Some(a) = aller {
            horloge.t = horloge.t.max(a as f64);
        }
        horloge.avancer(reel, pause, vitesse, fini.then_some(duree));
        // Tout ce qui est arrive avant l'heure part ; par paquets, pour suivre le pilote pendant un long saut.
        let mut n = 0;
        while n < 4000 {
            let e = match attente.take() {
                Some(e) => e,
                None if fini => break,
                None => match lecteur.suivante() {
                    Some(e) => e,
                    None => {
                        fini = true;
                        break;
                    }
                },
            };
            if e.t as f64 > horloge.t {
                attente = Some(e);
                break;
            }
            tr.traduire(&e, &mut out);
            for msg in out.drain(..) {
                if envoyer(msg).is_err() {
                    return;
                }
            }
            n += 1;
        }
        if fini {
            horloge.t = horloge.t.min(duree as f64);
        }
        if let Ok(mut c) = ctl.lock() {
            c.temps = horloge.t as u64;
            c.fin = fini && horloge.t >= duree as f64;
            c.rattrape = n >= 4000;
        }
        if n < 4000 {
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// La liste des relectures.

/// Une relecture du dossier, pour l'ecran « Relectures ».
#[derive(Clone, Debug)]
pub struct Fiche {
    pub chemin: PathBuf,
    /// Le nom montre (celui du fichier, sans son extension).
    pub nom: String,
    pub entete: Option<Entete>,
    pub taille: u64,
    /// Pourquoi elle ne se lit pas.
    pub erreur: Option<String>,
}

/// L'ecran « Relectures » ouvert : la liste, son defilement, celle que l'on renomme (et le nom tape), celle que
/// l'on s'apprete a supprimer, et un message (une erreur).
#[derive(Default)]
pub struct Liste {
    pub fiches: Vec<Fiche>,
    pub scroll: usize,
    pub renommer: Option<(PathBuf, String)>,
    pub condamnee: Option<PathBuf>,
    pub message: Option<String>,
}

impl Liste {
    pub fn ouvrir() -> Liste {
        Liste { fiches: lister(), ..Default::default() }
    }

    pub fn relire(&mut self) {
        self.fiches = lister();
    }
}

pub fn lister() -> Vec<Fiche> {
    lister_dans(Path::new(DIR))
}

fn lister_dans(dir: &Path) -> Vec<Fiche> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut out: Vec<Fiche> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == EXT) && p.is_file())
        .map(|chemin| {
            let nom = chemin.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let taille = std::fs::metadata(&chemin).map_or(0, |m| m.len());
            let lu = std::fs::File::open(&chemin).map_err(Erreur::from).and_then(|f| {
                let mut r = BufReader::new(f);
                let mut e = Entete::lire(&mut r)?;
                if e.duree_ms == 0 {
                    e.duree_ms = duree_par_blocs(&mut r);
                }
                Ok(e)
            });
            match lu {
                Ok(e) => Fiche { chemin, nom, entete: Some(e), taille, erreur: None },
                Err(e) => Fiche { chemin, nom, entete: None, taille, erreur: Some(e.to_string()) },
            }
        })
        .collect();
    // La plus recente d'abord.
    out.sort_by(|a, b| b.entete.as_ref().map_or(0, |e| e.debut).cmp(&a.entete.as_ref().map_or(0, |e| e.debut)).then(a.nom.cmp(&b.nom)));
    out
}

/// Un nom de fichier sans danger : ni dossier, ni caractere interdit.
pub fn nom_propre(nom: &str) -> String {
    let n: String = nom.trim().chars().filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') && !c.is_control()).take(NOM_MAX).collect();
    n.trim().trim_start_matches('.').to_string()
}

/// Renomme une relecture ; rend le message d'erreur, s'il y en a un.
pub fn renommer(chemin: &Path, nom: &str) -> Result<(), String> {
    let nom = nom_propre(nom);
    if nom.is_empty() {
        return Err("Nom vide".into());
    }
    let dir = chemin.parent().unwrap_or(Path::new(DIR));
    let cible = dir.join(format!("{nom}.{EXT}"));
    if cible == chemin {
        return Ok(());
    }
    if cible.exists() {
        return Err(format!("Une relecture s'appelle déjà « {nom} »"));
    }
    std::fs::rename(chemin, cible).map_err(|e| format!("Renommage impossible : {e}"))
}

/// Supprime une relecture (seulement un fichier du dossier des relectures).
pub fn supprimer(chemin: &Path) -> bool {
    chemin.extension().is_some_and(|x| x == EXT) && std::fs::remove_file(chemin).is_ok()
}

/// « 1:05 », « 1:02:03 ».
pub fn temps(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

/// « 840 Ko », « 12,4 Mo ».
pub fn taille(octets: u64) -> String {
    if octets < 1024 * 1024 {
        format!("{} Ko", octets.div_ceil(1024))
    } else {
        format!("{:.1} Mo", octets as f64 / (1024.0 * 1024.0)).replace('.', ",")
    }
}

/// « x1 », « x0,25 ».
pub fn vitesse_texte(v: f32) -> String {
    let t = format!("{v}");
    format!("x{}", t.replace('.', ","))
}

// ---------------------------------------------------------------------------------------------------------------
// Dans la partie : l'enregistrement du joueur local, la camera libre, les commandes a l'ecran.

impl App {
    /// Vingt fois par seconde, l'etat du joueur local part dans l'enregistrement.
    pub(crate) fn rec_tick(&mut self, dt: f32) {
        if !self.joined || self.relecture.is_some() || self.rec.is_none() {
            return;
        }
        let swing = self.swing;
        let pos = self.abs(self.pos);
        let Some(rec) = self.rec.as_mut() else { return };
        // Un coup de bras : son compteur remonte.
        if swing > rec.bras + 1e-4 {
            rec.bras_vu = true;
        }
        rec.bras = swing;
        rec.pas += dt;
        if rec.pas < 0.05 {
            return;
        }
        rec.pas = 0.0;
        let id = |s: &shared::items::Slot| s.map_or(0, |st| st.id);
        let art = |s: &shared::items::Slot| s.map_or(0, |st| st.art);
        let main = self.inv.get(self.sel).copied().flatten();
        let mut armure = [0; 4];
        for (k, a) in armure.iter_mut().enumerate() {
            *a = self.armor.get(k).map_or(0, id);
        }
        let mut d = 0u8;
        for (on, bit) in [
            (self.sneaking, drapeau::ACCROUPI),
            (rec.bras_vu, drapeau::BRAS),
            (self.sleep_at.is_some(), drapeau::COUCHE),
            (self.blocking, drapeau::GARDE),
            (self.aiming, drapeau::VISE),
            (self.charging, drapeau::CHARGE),
            (self.eat_t > 0.0, drapeau::MANGE),
        ] {
            if on {
                d |= bit;
            }
        }
        rec.bras_vu = false;
        let m = Moi { pos, yaw: self.yaw, pitch: self.pitch, drapeaux: d, tenu: id(&main), second: id(&self.offhand), armure, motifs: [art(&main), art(&self.offhand)] };
        if let Some(p) = &rec.prise {
            p.brut(sorte::MOI, m.encode());
        }
    }

    /// Avant les messages relus : la camera, dans le monde.
    pub(crate) fn relecture_avant(&self) -> Option<(shared::terre::Terre, [f64; 3])> {
        self.relecture.as_ref().filter(|_| self.joined).map(|_| (self.dim, self.abs(self.pos)))
    }

    /// Apres les messages relus : la camera reste ou elle est (un changement de monde l'emmene) ; apres un retour en
    /// arriere, elle reste a sa place jusqu'a ce que la relecture ait rattrape.
    pub(crate) fn relecture_apres(&mut self, avant: Option<(shared::terre::Terre, [f64; 3])>) {
        let Some(v) = self.relecture.as_mut() else { return };
        self.mode = shared::rules::SPECTATOR;
        self.hide_hud = true;
        self.vel = Vec3::ZERO;
        // Les effets du joueur enregistre ne sont pas ceux du spectateur : seule sa vision nocturne, s'il la veut.
        let nv = shared::effects::NIGHT_VISION;
        self.effects.retain(|e| e.0 != nv);
        if v.nuit {
            self.effects.push((nv, 0, -1.0));
        }
        if !self.joined {
            return;
        }
        if let Some((p, yaw, pitch)) = v.garde_cam {
            let rattrape = v.pilote.lock().map_or(false, |c| c.rattrape || c.aller.is_some());
            if !rattrape && self.inbox.len() < 64 {
                v.garde_cam = None;
            }
            self.pos = self.loc(p);
            (self.yaw, self.pitch) = (yaw, pitch);
            return;
        }
        match avant {
            Some((dim, p)) if dim == self.dim => self.pos = self.loc(p),
            // L'accueil vient d'arriver, ou le joueur enregistre a change de monde : la camera l'y suit, et se placera
            // derriere lui des que son monde sera la.
            _ => v.placer = Some(0.0),
        }
        self.relecture_placer();
    }

    /// Place la camera derriere le joueur enregistre, a quelques pas, dans l'air libre, tournee vers lui ; au bout de
    /// cinq secondes sans y parvenir (rien n'est charge), elle reste ou elle est.
    fn relecture_placer(&mut self) {
        let Some(v) = self.relecture.as_mut() else { return };
        let Some(t) = v.placer.as_mut() else { return };
        *t += 1.0 / 60.0;
        if *t > 5.0 {
            v.placer = None;
            return;
        }
        let Some(r) = self.others.values().find(|r| r.name == v.joueur && r.shown != Vec3::ZERO) else { return };
        let (at, yaw) = (r.shown, r.yaw);
        let free = |p: Vec3| {
            let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
            self.world.chunks.contains_key(&crate::chunk_of(p)) && !(0..2).any(|dy| {
                let (b, m) = self.world.block(x, y - dy, z);
                shared::blocks::solid(b, m)
            })
        };
        if !self.world.chunks.contains_key(&crate::chunk_of(at)) {
            return;
        }
        let eye = at + Vec3::Y * 1.6;
        // Derriere lui d'abord, puis un peu de cote, puis devant ; a defaut, au-dessus de lui.
        let mut spots = Vec::new();
        for turn in [0.0f32, 0.6, -0.6, 1.3, -1.3, std::f32::consts::PI] {
            let dir = Vec3::new((yaw + turn).sin(), 0.0, (yaw + turn).cos());
            for d in [4.0f32, 3.0, 2.0] {
                for up in [0.8f32, 2.0] {
                    spots.push(eye - dir * d + Vec3::Y * up);
                }
            }
        }
        let spot = spots.into_iter().find(|p| free(*p)).unwrap_or(eye + Vec3::Y * 2.5);
        let to = eye - spot;
        self.pos = spot - Vec3::Y * self.eye_h();
        self.yaw = to.x.atan2(to.z);
        self.pitch = (to.y / to.length().max(1e-3)).asin().clamp(-1.5, 1.5);
        if let Some(v) = self.relecture.as_mut() {
            v.placer = None;
        }
    }

    /// Une image de relecture : les touches du lecteur, le regard et la camera libre. Rend vrai pour la pause (Echap).
    pub(crate) fn relecture_frame(&mut self, dt: f32, inp: &Input, grabbed: bool, st: &crate::Settings) -> bool {
        use crate::controls::Act;
        let Some(v) = self.relecture.as_mut() else { return false };
        let pause = inp.pressed.contains(&KeyCode::Escape);
        let had = |k: KeyCode| inp.pressed.contains(&k);
        if had(KeyCode::Tab) {
            v.souris_libre = !v.souris_libre;
        }
        if had(KeyCode::KeyH) {
            v.cache = !v.cache;
        }
        if had(KeyCode::KeyN) {
            v.nuit = !v.nuit;
        }
        let mut saut: Option<i64> = None;
        if let Ok(mut c) = v.pilote.lock() {
            if had(KeyCode::Space) || had(KeyCode::KeyK) {
                // A la fin, la lecture repart du debut.
                if c.fin && c.pause {
                    saut = Some(-(c.temps as i64));
                    c.pause = false;
                } else {
                    c.pause = !c.pause;
                }
            }
            if had(KeyCode::ArrowUp) || had(KeyCode::Equal) || had(KeyCode::NumpadAdd) {
                c.vitesse = vitesse_suivante(c.vitesse, true);
            }
            if had(KeyCode::ArrowDown) || had(KeyCode::Minus) || had(KeyCode::NumpadSubtract) {
                c.vitesse = vitesse_suivante(c.vitesse, false);
            }
            if had(KeyCode::ArrowLeft) {
                saut = Some(-10_000);
            }
            if had(KeyCode::ArrowRight) {
                saut = Some(10_000);
            }
            if had(KeyCode::Home) {
                saut = Some(-(c.temps as i64) - 1);
            }
            // La fin atteinte : la lecture se met en pause.
            if c.fin && !c.pause {
                c.pause = true;
            }
        }
        if let Some(d) = saut {
            let now = v.pilote.lock().map_or(0, |c| c.temps);
            self.relecture_aller((now as i64 + d).max(0) as u64);
        }
        let Some(v) = self.relecture.as_mut() else { return pause };
        // La molette regle la vitesse de la camera.
        if inp.scroll != 0.0 && !v.souris_libre {
            v.vitesse_cam = (v.vitesse_cam * 1.25f32.powf(inp.scroll.signum())).clamp(0.5, 120.0);
        }
        let speed = v.vitesse_cam;
        if grabbed {
            let sens = st.sens;
            let dx = if st.invert_x { -inp.dx } else { inp.dx };
            let dy = if st.invert_y { -inp.dy } else { inp.dy };
            self.yaw -= dx * 0.0025 * sens;
            self.pitch = (self.pitch - dy * 0.0025 * sens).clamp(-1.55, 1.55);
        }
        let k = &self.keys;
        let look = Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos());
        let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
        let up = inp.down(KeyCode::KeyE) as i32 as f32 - inp.down(k.key(Act::Down)) as i32 as f32;
        let mut wish = look * inp.axis(k.key(Act::Forward), k.key(Act::Back)) + right * inp.axis(k.key(Act::Right), k.key(Act::Left)) + Vec3::Y * up;
        if let Some((sx, sy)) = inp.stick {
            wish += look * sy + right * sx;
        }
        let fast = if inp.down(k.key(Act::Sprint)) { 3.0 } else { 1.0 };
        self.pos += wish.normalize_or_zero() * speed * fast * dt;
        pause
    }

    /// Aller a cette heure de la relecture : plus loin, on y court ; en arriere, tout reprend du debut.
    pub(crate) fn relecture_aller(&mut self, cible: u64) {
        let Some(v) = self.relecture.as_mut() else { return };
        let Ok(mut c) = v.pilote.lock() else { return };
        let cible = cible.min(c.duree);
        match (Horloge { t: c.temps as f64 }).viser(cible) {
            Saut::Avance(t) => {
                c.aller = Some(t);
                c.rattrape = true;
            }
            Saut::Recommence(t) => {
                drop(c);
                v.relancer = Some(t);
            }
        }
    }

    /// Ce qu'il faut garder du spectateur pour repartir du debut.
    pub(crate) fn relecture_garde(&self) -> Option<Garde> {
        let v = self.relecture.as_ref()?;
        let c = v.pilote.lock().ok()?;
        Some(Garde { cam: (self.abs(self.pos), self.yaw, self.pitch), vitesse_cam: v.vitesse_cam, pause: c.pause, vitesse: c.vitesse, cache: v.cache, nuit: v.nuit })
    }
}

/// Le petit voyant rouge « REC » en haut a droite (a gauche de la languette des amis), tant que la partie
/// s'enregistre.
pub fn voyant(ui: &mut Ui, s: f32, t: f32) {
    let text = "REC";
    let tw = Ui::text_width(text, s);
    let (x, y) = (ui.w - tw - 70.0 * s, 4.0 * s);
    ui.rect(x - 4.0 * s, y - 2.0 * s, tw + 16.0 * s, 12.0 * s, [0.0, 0.0, 0.0, 0.45]);
    if (t * 1.5).fract() < 0.6 {
        ui.rect(x - 1.0 * s, y + 1.0 * s, 5.0 * s, 5.0 * s, [0.95, 0.12, 0.1, 1.0]);
    }
    ui.text(x + 6.0 * s, y, s, text, [1.0, 0.25, 0.2, 1.0]);
}

/// Les commandes de la relecture, par-dessus le monde : la frise, le temps, la vitesse, l'aide.
pub fn dessiner(g: &mut App, ui: &mut Ui, inp: &Input, s: f32) {
    let Some(v) = g.relecture.as_mut() else { return };
    let (w, h) = (ui.w, ui.h);
    let (temps_ms, duree, pause, vitesse, fin, rattrape) = match v.pilote.lock() {
        Ok(c) => (c.temps, c.duree.max(1), c.pause, c.vitesse, c.fin, c.rattrape || c.aller.is_some()),
        Err(_) => return,
    };
    let white = [1.0, 1.0, 1.0, 1.0];
    let grey = [0.72, 0.74, 0.8, 1.0];
    let gold = [1.0, 0.86, 0.36, 1.0];
    if v.cache {
        return;
    }
    // En haut a gauche : le nom et l'aide.
    let aide = [
        format!("Relecture : {}", v.nom),
        "Espace : lecture/pause   Haut/Bas : vitesse   Gauche/Droite : -10 s/+10 s   Début : au début".to_string(),
        format!("Souris : regarder   Molette : vitesse de la caméra ({:.0} blocs/s)   E/Maj : monter/descendre", v.vitesse_cam),
        "Tab : libérer la souris (frise)   N : vision nocturne   H : masquer   Échap : menu".to_string(),
    ];
    let aw = aide.iter().map(|l| Ui::text_width(l, s)).fold(0.0, f32::max);
    ui.rect(2.0 * s, 2.0 * s, aw + 8.0 * s, (4.0 + 10.0 * aide.len() as f32) * s, [0.0, 0.0, 0.0, 0.45]);
    for (k, l) in aide.iter().enumerate() {
        ui.text(6.0 * s, 4.0 * s + k as f32 * 10.0 * s, s, l, if k == 0 { gold } else { grey });
    }
    if rattrape || g.inbox.len() > 256 {
        let t = "Avance rapide...";
        ui.text(((w - Ui::text_width(t, 2.0 * s)) / 2.0).floor(), (h * 0.4).floor(), 2.0 * s, t, gold);
    } else if fin {
        let t = "Fin de la relecture : Espace pour la revoir";
        ui.text(((w - Ui::text_width(t, s)) / 2.0).floor(), (h * 0.4).floor(), s, t, gold);
    }
    // En bas : le bouton lecture/pause, le temps, la vitesse et la frise.
    let bh = 18.0 * s;
    let y = h - bh - 6.0 * s;
    ui.rect(0.0, y - 4.0 * s, w, bh + 10.0 * s, [0.0, 0.0, 0.0, 0.55]);
    let libre = v.souris_libre;
    let over = |x: f32, yy: f32, ww: f32, hh: f32| libre && inp.mouse.0 >= x && inp.mouse.0 < x + ww && inp.mouse.1 >= yy && inp.mouse.1 < yy + hh;
    let click = libre && inp.lmb_click;
    let mut x = 6.0 * s;
    // Lecture / pause.
    let hot = over(x, y, bh, bh);
    ui.bevel(x, y, bh, bh, s, if hot { [0.85, 0.65, 0.16, 1.0] } else { [0.72, 0.2, 0.165, 1.0] }, [0.91, 0.42, 0.29, 1.0], [0.3, 0.07, 0.07, 1.0]);
    if pause {
        // Un triangle, en marches.
        for k in 0..5 {
            let kk = k as f32;
            ui.rect(x + 6.0 * s + kk * s, y + 4.0 * s + kk * s, s, bh - 8.0 * s - 2.0 * kk * s, white);
        }
    } else {
        ui.rect(x + 6.0 * s, y + 4.0 * s, 2.0 * s, bh - 8.0 * s, white);
        ui.rect(x + 10.0 * s, y + 4.0 * s, 2.0 * s, bh - 8.0 * s, white);
    }
    let jouer = hot && click;
    x += bh + 6.0 * s;
    // La vitesse : moins, la valeur, plus.
    let mut vit = None;
    for (k, label) in ["-", "+"].iter().enumerate() {
        let bx = x + k as f32 * (bh + 36.0 * s);
        let hot = over(bx, y, bh, bh);
        ui.bevel(bx, y, bh, bh, s, if hot { [0.85, 0.65, 0.16, 1.0] } else { [0.16, 0.16, 0.22, 1.0] }, [0.4, 0.4, 0.5, 1.0], [0.06, 0.06, 0.09, 1.0]);
        ui.text(bx + ((bh - Ui::text_width(label, s)) / 2.0).floor(), y + 5.0 * s, s, label, white);
        if hot && click {
            vit = Some(k == 1);
        }
    }
    let vt = vitesse_texte(vitesse);
    ui.text(x + bh + ((36.0 * s - Ui::text_width(&vt, s)) / 2.0).floor(), y + 5.0 * s, s, &vt, white);
    x += 2.0 * bh + 42.0 * s;
    let label = format!("{} / {}", temps(temps_ms), temps(duree));
    ui.text(x, y + 5.0 * s, s, &label, white);
    x += Ui::text_width("0:00:00 / 0:00:00", s) + 8.0 * s;
    // La frise.
    let (fx, fw) = (x, (w - x - 8.0 * s).max(20.0 * s));
    let (fy, fh) = (y + 6.0 * s, 6.0 * s);
    let k = (temps_ms as f32 / duree as f32).clamp(0.0, 1.0);
    ui.rect(fx, fy, fw, fh, [0.12, 0.12, 0.16, 1.0]);
    ui.rect(fx, fy, fw * k, fh, [0.72, 0.2, 0.165, 1.0]);
    let sur = over(fx - 4.0 * s, y, fw + 8.0 * s, bh);
    if sur && click {
        v.glisse = Some(0.0);
    }
    if !libre || !inp.lmb {
        if let Some(f) = v.glisse.take().filter(|_| libre) {
            let cible = (f * duree as f32) as u64;
            g.relecture_aller(cible);
        }
    }
    let Some(v) = g.relecture.as_mut() else { return };
    if v.glisse.is_some() {
        v.glisse = Some(((inp.mouse.0 - fx) / fw).clamp(0.0, 1.0));
    }
    let shown = v.glisse.unwrap_or(k);
    ui.rect(fx + fw * shown - 1.5 * s, fy - 3.0 * s, 3.0 * s, fh + 6.0 * s, if v.glisse.is_some() { gold } else { white });
    // Le survol de la frise dit l'heure visee.
    if sur || v.glisse.is_some() {
        let f = v.glisse.unwrap_or(((inp.mouse.0 - fx) / fw).clamp(0.0, 1.0));
        let t = temps((f * duree as f32) as u64);
        let tx = (fx + fw * f - Ui::text_width(&t, s) / 2.0).clamp(0.0, w - Ui::text_width(&t, s));
        ui.rect(tx - 2.0 * s, fy - 15.0 * s, Ui::text_width(&t, s) + 4.0 * s, 10.0 * s, [0.0, 0.0, 0.0, 0.7]);
        ui.text(tx, fy - 14.0 * s, s, &t, white);
    }
    if !libre {
        let t = "Tab : souris";
        ui.text(fx + fw - Ui::text_width(t, s), y - 13.0 * s, s, t, grey);
    }
    if let (Some(plus), Ok(mut c)) = (vit, v.pilote.lock()) {
        c.vitesse = vitesse_suivante(c.vitesse, plus);
        crate::audio::play("clic", 0.6);
    }
    if jouer {
        crate::audio::play("clic", 0.6);
        let mut repart = false;
        if let Ok(mut c) = v.pilote.lock() {
            if c.fin && c.pause {
                repart = true;
                c.pause = false;
            } else {
                c.pause = !c.pause;
            }
        }
        if repart {
            g.relecture_aller(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn entete() -> Entete {
        Entete { protocole: PROTOCOL_VERSION, debut: 1_766_000_000, duree_ms: 0, joueur: "Aiko".into(), lieu: "Partie locale".into() }
    }

    fn msg_bytes(m: &ServerMsg) -> Vec<u8> {
        let mut v = Vec::new();
        queue_msg(&mut v, m).unwrap();
        v
    }

    #[test]
    fn une_relecture_se_relit_telle_quelle() {
        let mut ec = Ecrivain::new(Cursor::new(Vec::new()), &entete()).unwrap();
        let moi = Moi { pos: [1.5, 70.0, -3.25], yaw: 0.5, pitch: -0.2, drapeaux: drapeau::ACCROUPI, tenu: 12, second: 3, armure: [1, 2, 3, 4], motifs: [7, 9] };
        let welcome = ServerMsg::Welcome { id: 5, seed: 42, spawn: [0.0, 64.0, 0.0], time: 0.25, dim: 0, gen: 3 };
        ec.ajouter(0, sorte::SKIN, b"skin").unwrap();
        ec.ajouter(10, sorte::SERVEUR, &msg_bytes(&welcome)).unwrap();
        // Assez d'entrees pour remplir plusieurs blocs (par la taille, puis par le temps).
        let gros = vec![0xABu8; 100_000];
        for k in 0..6u32 {
            ec.ajouter(20 + k * 10, sorte::SERVEUR, &msg_bytes(&ServerMsg::Chunk { cx: k as i32, cz: 0, data: gros.clone() })).unwrap();
        }
        ec.ajouter(9_000, sorte::MOI, &moi.encode()).unwrap();
        // Une heure qui recule (deux fils) est ramenee a la derniere.
        ec.ajouter(8_000, sorte::MOI, &moi.encode()).unwrap();
        let bytes = ec.finir().unwrap().into_inner();

        let (e, mut l) = Lecteur::ouvrir(Cursor::new(bytes.clone())).unwrap();
        assert_eq!(e.joueur, "Aiko");
        assert_eq!(e.lieu, "Partie locale");
        assert_eq!(e.duree_ms, 9_000);
        let all: Vec<Entree> = std::iter::from_fn(|| l.suivante()).collect();
        assert_eq!(all.len(), 10);
        assert_eq!(all[0], Entree { t: 0, sorte: sorte::SKIN, data: b"skin".to_vec() });
        assert!(matches!(read_msg::<_, ServerMsg>(&mut &all[1].data[..]), Ok(ServerMsg::Welcome { id: 5, seed: 42, .. })));
        match read_msg::<_, ServerMsg>(&mut &all[5].data[..]) {
            Ok(ServerMsg::Chunk { cx: 3, data, .. }) => assert_eq!(data, gros),
            other => panic!("{other:?}"),
        }
        assert_eq!(Moi::decode(&all[8].data), Some(moi));
        assert_eq!(all[9].t, 9_000);
        // Les heures ne reculent jamais.
        assert!(all.windows(2).all(|p| p[0].t <= p[1].t));
        // Plusieurs blocs, compresses : le fichier est bien plus petit que ce qu'il contient.
        assert!(bytes.len() < 100_000, "{} octets", bytes.len());
        // La duree se retrouve aussi dans les blocs (une partie mal terminee).
        let mut r = Cursor::new(bytes);
        Entete::lire(&mut r).unwrap();
        assert_eq!(duree_par_blocs(&mut r), 9_000);
    }

    #[test]
    fn une_autre_version_est_refusee() {
        let mut e = entete();
        e.protocole = PROTOCOL_VERSION - 1;
        let mut v = Vec::new();
        e.ecrire(&mut v).unwrap();
        let err = Entete::lire(&mut &v[..]).unwrap_err();
        assert_eq!(err, Erreur::Version(PROTOCOL_VERSION - 1));
        assert!(err.to_string().contains("autre version du jeu"));
        assert!(matches!(Entete::lire(&mut &b"PNG pas une relecture"[..]), Err(Erreur::Illisible(_))));
        assert!(matches!(Entete::lire(&mut &b"EP"[..]), Err(Erreur::Illisible(_))));
    }

    #[test]
    fn un_fichier_coupe_se_lit_jusqu_a_la_coupure() {
        let mut ec = Ecrivain::new(Cursor::new(Vec::new()), &entete()).unwrap();
        for k in 0..3u32 {
            ec.ajouter(k * 6_000, sorte::MOI, &Moi::default().encode()).unwrap();
        }
        let mut bytes = ec.finir().unwrap().into_inner();
        // La partie s'est arretee net au milieu du dernier bloc, sans duree dans l'entete.
        bytes.truncate(bytes.len() - 5);
        bytes[OFF_DUREE as usize..OFF_DUREE as usize + 8].copy_from_slice(&0u64.to_le_bytes());
        let (e, mut l) = Lecteur::ouvrir(Cursor::new(bytes.clone())).unwrap();
        assert_eq!(e.duree_ms, 0);
        let n = std::iter::from_fn(|| l.suivante()).count();
        assert_eq!(n, 2);
        let mut r = Cursor::new(bytes);
        Entete::lire(&mut r).unwrap();
        assert_eq!(duree_par_blocs(&mut r), 6_000);
    }

    #[test]
    fn l_horloge_suit_la_vitesse_et_les_sauts() {
        let mut h = Horloge::default();
        h.avancer(1000.0, false, 1.0, None);
        assert_eq!(h.t, 1000.0);
        h.avancer(1000.0, false, 8.0, None);
        assert_eq!(h.t, 9000.0);
        h.avancer(1000.0, true, 8.0, None);
        assert_eq!(h.t, 9000.0);
        h.avancer(1000.0, false, 0.25, None);
        assert_eq!(h.t, 9250.0);
        // La fin connue : on ne la depasse pas.
        h.avancer(10_000.0, false, 1.0, Some(12_000));
        assert_eq!(h.t, 12_000.0);
        assert_eq!(h.viser(15_000), Saut::Avance(15_000));
        assert_eq!(h.viser(12_000), Saut::Avance(12_000));
        assert_eq!(h.viser(3_000), Saut::Recommence(3_000));
        assert_eq!(vitesse_suivante(1.0, true), 2.0);
        assert_eq!(vitesse_suivante(8.0, true), 8.0);
        assert_eq!(vitesse_suivante(0.25, false), 0.25);
        assert_eq!(vitesse_suivante(0.5, false), 0.25);
        assert_eq!(vitesse_texte(0.25), "x0,25");
        assert_eq!(temps(65_000), "1:05");
        assert_eq!(temps(3_723_000), "1:02:03");
        assert_eq!(taille(2048), "2 Ko");
        assert_eq!(taille(13 * 1024 * 1024 / 10), "1,3 Mo");
    }

    #[test]
    fn le_joueur_enregistre_devient_un_autre_joueur() {
        let mut tr = Traduction::new("Aiko");
        let mut out = Vec::new();
        tr.traduire(&Entree { t: 0, sorte: sorte::SKIN, data: vec![1, 2, 3] }, &mut out);
        assert!(out.is_empty());
        let welcome = ServerMsg::Welcome { id: 5, seed: 42, spawn: [0.0, 64.0, 0.0], time: 0.25, dim: 0, gen: 3 };
        tr.traduire(&Entree { t: 1, sorte: sorte::SERVEUR, data: msg_bytes(&welcome) }, &mut out);
        assert!(matches!(out[0], ServerMsg::Welcome { id: SPECTATEUR, seed: 42, .. }));
        assert!(matches!(&out[1], ServerMsg::PlayerJoin { id: 5, name, .. } if name == "Aiko"));
        assert!(matches!(&out[2], ServerMsg::PlayerSkin { id: 5, data } if data == &vec![1, 2, 3]));
        out.clear();
        // Ce qui ne regarde que le joueur enregistre est ecarte.
        for m in [ServerMsg::Teleport { pos: [0.0; 3] }, ServerMsg::Window { kind: shared::proto::WindowKind::Inventory }, ServerMsg::Ping { n: 1 }] {
            tr.traduire(&Entree { t: 2, sorte: sorte::SERVEUR, data: msg_bytes(&m) }, &mut out);
        }
        assert!(out.is_empty());
        tr.traduire(&Entree { t: 2, sorte: sorte::SERVEUR, data: msg_bytes(&ServerMsg::Time { time: 0.5, day: 3, echelle: 1.0, court: true }) }, &mut out);
        assert!(matches!(out[0], ServerMsg::Time { day: 3, .. }));
        out.clear();
        // Son etat : sa position, sa tenue (une fois), ses gestes.
        let m = Moi { pos: [1.0, 2.0, 3.0], yaw: 0.5, pitch: 0.1, drapeaux: drapeau::ACCROUPI | drapeau::BRAS, tenu: 7, ..Default::default() };
        tr.traduire(&Entree { t: 3, sorte: sorte::MOI, data: m.encode() }, &mut out);
        assert!(matches!(out[0], ServerMsg::PlayerPos { id: 5, pos: [1.0, 2.0, 3.0], .. }));
        assert!(matches!(out[1], ServerMsg::Gear { id: 5, held: 7, .. }));
        assert!(matches!(out[2], ServerMsg::PlayerAct { id: 5, act: act::SNEAK }));
        assert!(matches!(out[3], ServerMsg::PlayerAct { id: 5, act: act::SWING }));
        assert_eq!(out.len(), 4);
        out.clear();
        let m2 = Moi { drapeaux: 0, ..m };
        tr.traduire(&Entree { t: 4, sorte: sorte::MOI, data: m2.encode() }, &mut out);
        assert_eq!(out.len(), 2);
        assert!(matches!(out[1], ServerMsg::PlayerAct { id: 5, act: act::STAND }));
    }

    #[test]
    fn les_noms_restent_dans_le_dossier() {
        assert_eq!(nom_propre("  ../../etc/passwd "), "etcpasswd");
        assert_eq!(nom_propre("Ma partie : le pont"), "Ma partie  le pont");
        assert_eq!(nom_propre("..."), "");
        let dir = std::env::temp_dir().join(format!("epicube-relectures-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut ec = Ecrivain::new(std::fs::File::create(dir.join(format!("a.{EXT}"))).unwrap(), &entete()).unwrap();
        ec.ajouter(1500, sorte::MOI, &Moi::default().encode()).unwrap();
        ec.finir().unwrap();
        std::fs::write(dir.join(format!("vieux.{EXT}")), b"EPICREL\0\x01\x00\x01\x00\x00\x00").unwrap();
        std::fs::write(dir.join("autre.txt"), b"rien").unwrap();
        let l = lister_dans(&dir);
        assert_eq!(l.len(), 2);
        let a = l.iter().find(|f| f.nom == "a").unwrap();
        assert_eq!(a.entete.as_ref().map(|e| e.duree_ms), Some(1500));
        let vieux = l.iter().find(|f| f.nom == "vieux").unwrap();
        assert!(vieux.erreur.as_deref().is_some_and(|e| e.contains("protocole 1")));
        assert!(renommer(&a.chemin, "Le pont").is_ok());
        assert!(dir.join(format!("Le pont.{EXT}")).exists());
        assert!(renommer(&vieux.chemin, "Le pont").is_err());
        assert!(supprimer(&dir.join(format!("Le pont.{EXT}"))));
        assert!(!supprimer(&dir.join("autre.txt")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
