//! Le son du jeu : bruitages places dans l'espace, boucles d'ambiance et musique.
//!
//! Les fichiers sont dans le dossier `audio/` (tous libres de droits, voir audio/CREDITS.md) :
//! - `sfx/<nom>_<n>.*` : bruitages ; plusieurs variantes d'un meme nom sont tirees au hasard ;
//! - `ambiance/<nom>.*` : boucles (oiseaux, grillons, grotte, feu, eau...) dont on regle le niveau ;
//! - `musique/<lieu>_<n>.*` : morceaux, choisis selon l'endroit ou l'on se trouve.
//!
//! Tout passe par des fonctions libres (`audio::play`, `audio::ambience`...) : la sortie audio vit
//! dans le fil principal, et le jeu reste simplement muet si elle manque ou si le dossier est absent.
use glam::Vec3;
use rodio::buffer::SamplesBuffer;
use rodio::source::ChannelVolume;
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::cell::RefCell;
use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::fs::File;
#[cfg(not(target_arch = "wasm32"))]
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use web_time::Instant;

pub const DIR: &str = "audio";
const RATE: u32 = 44_100;
/// Portee par defaut d'un bruitage, en blocs : comme dans Minecraft, il s'eteint en ligne droite sur 16 blocs.
pub const RANGE: f32 = 16.0;

/// Les categories de bruitages, chacune son curseur (les sound sources de Minecraft) : la cle dans les parametres et
/// le nom a l'ecran. La musique, l'ambiance et les voix ont leur propre curseur.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cat {
    Records,
    Weather,
    Blocks,
    Hostile,
    Neutral,
    Players,
    Ui,
    Ambient,
}

pub const CATS: [(Cat, &str, &str); 7] = [
    (Cat::Records, "disques", "Rekōdo et taiko"),
    (Cat::Weather, "meteo", "Météo"),
    (Cat::Blocks, "blocs", "Blocs"),
    (Cat::Hostile, "hostiles", "Créatures hostiles"),
    (Cat::Neutral, "amicales", "Créatures amicales"),
    (Cat::Players, "joueurs", "Joueurs"),
    (Cat::Ui, "interface_son", "Interface"),
];

/// La categorie d'un bruitage d'apres son nom (les cris des creatures passent par `play_as`, qui la donne).
pub fn category(name: &str) -> Cat {
    let g = name.rsplit(':').next().unwrap_or(name);
    match g {
        "tonnerre" | "pluie" => Cat::Weather,
        "oni" | "squelette" | "araignee" | "yurei" | "wanyudo" | "ryujin" => Cat::Hostile,
        "abeille" | "cerf" | "sanglier" | "tanuki" | "grue" | "villageois" => Cat::Neutral,
        "clic" | "bouton_clic" | "case" | "exploit" | "epreuve" => Cat::Ui,
        "grotte_echo" | "grotte_presence" => Cat::Ambient,
        "blessure" | "mange" | "ramasse" | "frappe" | "lame" | "tir" | "parade" | "plouf" | "fleche" | "pieces" => Cat::Players,
        g if g.starts_with("pas_") => Cat::Players,
        _ => Cat::Blocks,
    }
}

/// Le sous-titre d'un bruitage (rien pour l'interface).
pub fn caption(name: &str) -> Option<&'static str> {
    let g = name.rsplit(':').next().unwrap_or(name);
    Some(match g {
        g if g.starts_with("pas_") => "Pas",
        "casse_bois" => "Bois brisé",
        "casse_pierre" => "Pierre brisée",
        "casse_terre" => "Terre creusée",
        "casse_metal" => "Métal brisé",
        "casse_tissu" => "Étoffe déchirée",
        "casse_verre" => "Verre brisé",
        "casse_outil" => "Outil brisé",
        "coup_bois" => "Bois qui cogne",
        "coup_pierre" => "Pierre qui cogne",
        "coup_terre" => "Terre remuée",
        "coup_metal" => "Métal qui tinte",
        "coup_tissu" => "Froissement",
        "coup_verre" => "Verre qui tinte",
        "pose" => "Bloc posé",
        "bouton" => "Bouton pressé",
        "levier" => "Levier actionné",
        "piston" => "Piston",
        "coffre_ouvre" => "Coffre ouvert",
        "coffre_ferme" => "Coffre fermé",
        "ouvre" => "Ouverture",
        "ferme" => "Fermeture",
        "distributeur" => "Distributeur",
        "explosion" => "Explosion",
        "tonnerre" => "Tonnerre",
        "gong" => "Gong",
        "grincement" => "Grincement",
        "lanterne" => "Tintement",
        "plouf" => "Éclaboussure",
        "blessure" => "Blessure",
        "mange" => "On mange",
        "ramasse" => "Objet ramassé",
        "frappe" => "Coup",
        "lame" => "Coup de lame",
        "parade" => "Coup paré",
        "tir" => "Tir",
        "fleche" => "Flèche",
        "pieces" => "Tintement de pièces",
        "fabrique" => "Fabrication",
        "grotte_echo" | "grotte_presence" => "Bruits inquiétants",
        "abeille" => "Bourdonnement",
        g => return crate::sounds::sous_titre(g),
    })
}

/// Le titre d'un morceau, pour l'annonce (« ♪ titre — auteur »), d'apres audio/CREDITS.md.
pub fn track_title(path: &Path) -> String {
    if let Some(t) = crate::kyoku::title(path) {
        return t;
    }
    let n = path.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if let Some(t) = crate::sounds::titre_musique(&n) {
        return format!("{t} — Epicube");
    }
    match n.as_str() {
        "menu_1" => "Treacherous Path — beardalaxy",
        "ciel_1" => "Zen Theme — beardalaxy",
        "yomi_1" => "Dark Zen — Tsorthan Grove",
        "boss_1" => "Bosskoto — G_P",
        "mort_1" => "Death of a Ninja — Joth",
        "jour_5" => "Hot Spring Town — Kistol",
        n if n.starts_with("jour_") => "Airs de la surface — Tozan",
        _ => return n,
    }
    .to_string()
}

/// Les bruits des grottes (fabriques par le programme) : un souffle grave qui glisse, des echos.
/// Le son d'un exploit, fabrique : deux cordes de koto pincees (une quinte) ; pour une epreuve, trois cordes
/// montantes et un coup de rin (petite cloche de temple) qui tient.
pub fn exploit_samples(challenge: bool) -> Vec<f32> {
    let rate = 22_050.0f32;
    let dur = if challenge { 2.6 } else { 1.4 };
    let n = (rate * dur) as usize;
    let mut out = vec![0.0f32; n];
    // Gamme hirajoshi : la, si, do, mi, fa.
    let notes: &[(f32, f32)] = if challenge { &[(440.0, 0.0), (523.25, 0.12), (659.25, 0.24), (880.0, 0.36)] } else { &[(523.25, 0.0), (783.99, 0.11)] };
    for (f, at) in notes {
        let start = (at * rate) as usize;
        for i in start..n {
            let t = (i - start) as f32 / rate;
            // Une corde : la fondamentale, deux harmoniques qui s'eteignent plus vite, une attaque seche.
            let env = (t / 0.004).min(1.0) * (-t * 3.2).exp();
            let w = std::f32::consts::TAU * f * t;
            out[i] += (w.sin() + 0.45 * (2.0 * w).sin() * (-t * 6.0).exp() + 0.2 * (3.0 * w).sin() * (-t * 9.0).exp()) * env * 0.22;
        }
    }
    if challenge {
        // Le rin : partiels inharmoniques, longue tenue.
        let start = (0.5 * rate) as usize;
        for i in start..n {
            let t = (i - start) as f32 / rate;
            let env = (t / 0.003).min(1.0) * (-t * 1.3).exp();
            let w = std::f32::consts::TAU * 1318.5 * t;
            out[i] += (w.sin() + 0.5 * (w * 2.76).sin() + 0.25 * (w * 5.4).sin()) * env * 0.12;
        }
    }
    out
}

pub fn cave_samples(v: u32) -> Vec<f32> {
    let rate = 22_050.0f32;
    let dur = 3.2f32;
    let n = (rate * dur) as usize;
    let mut out = vec![0.0f32; n];
    let mut seed = 0x9e37_79b9u32.wrapping_mul(v + 1) | 1;
    let f0 = [55.0, 62.0, 49.0, 73.0][v as usize % 4];
    let (mut ph, mut lp) = (0.0f32, 0.0f32);
    for (i, o) in out.iter_mut().enumerate() {
        let t = i as f32 / rate;
        let env = (t / 0.6).min(1.0) * (-(t - 0.6).max(0.0) * 1.1).exp();
        ph += std::f32::consts::TAU * f0 * (1.0 - 0.18 * t / dur) / rate;
        let tone = ph.sin() * 0.5 + (ph * 1.5 + (t * 3.0).sin()).sin() * 0.25 + (ph * 2.01).sin() * 0.15;
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let white = (seed >> 8) as f32 / (1u32 << 23) as f32 - 1.0;
        lp += (white - lp) * 0.02;
        *o = (tone * 0.6 + lp * 1.5 * (0.5 + 0.5 * (t * 1.7).sin())) * env * 0.5;
    }
    for d in [0.23f32, 0.41] {
        let k = (d * rate) as usize;
        for i in (k..n).rev() {
            out[i] += out[i - k] * 0.35;
        }
    }
    out.iter_mut().for_each(|x| *x = x.clamp(-1.0, 1.0));
    out
}

/// Ce que la musique doit accompagner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood {
    Silence,
    Menu,
    Day,
    Sky,
    Yomi,
    Boss,
    Death,
    /// Sous l'eau, dans une mer ou une riviere ; en mode creatif a la surface.
    Water,
    Creative,
    /// Le generique de fin, apres le dragon.
    Credits,
}

impl Mood {
    /// Prefixe des fichiers de musique de ce lieu.
    fn prefix(self) -> &'static str {
        match self {
            Mood::Silence => "",
            Mood::Menu => "menu",
            Mood::Day => "jour",
            Mood::Sky => "ciel",
            Mood::Yomi => "yomi",
            Mood::Boss => "boss",
            Mood::Death => "mort",
            Mood::Water => "sous_eau",
            Mood::Creative => "creatif",
            Mood::Credits => "generique",
        }
    }

    /// Les morceaux de ce lieu, du nom des musiques ElevenLabs a l'ancien : le premier qui a des fichiers joue.
    fn prefixes(self) -> &'static [&'static str] {
        match self {
            Mood::Sky => &["takamagahara", "ciel"],
            Mood::Yomi => &["yomi_braise", "yomi"],
            Mood::Boss => &["ryujin", "boss"],
            Mood::Silence => &[""],
            Mood::Menu => &["menu"],
            Mood::Day => &["jour"],
            Mood::Death => &["mort"],
            Mood::Water => &["sous_eau"],
            Mood::Creative => &["creatif"],
            Mood::Credits => &["generique"],
        }
    }

    /// Le lieu dont on reprend les morceaux quand celui-ci n'en a pas.
    fn fallback(self) -> &'static str {
        match self {
            Mood::Water | Mood::Creative => "jour",
            m => m.prefix(),
        }
    }

    /// Le morceau reprend-il aussitot fini ? Sinon un silence separe les morceaux, et la mort ne joue qu'une fois.
    fn loops(self) -> bool {
        matches!(self, Mood::Menu | Mood::Boss | Mood::Credits)
    }
}

/// Les musiques ElevenLabs de chaque contree (son nom dans le jeu, en minuscules) : celles de Minecraft, au theme
/// d'Epicube. Une contree sans musique a elle prend celles du jour.
fn region_music(region: &str) -> &str {
    match region {
        "plains" | "sunflowerplains" | "savanna" | "savannaplateau" | "windsweptsavanna" | "windswepthills" | "windsweptgravellyhills" => "plaine",
        "forest" | "birchforest" | "oldgrowthbirchforest" | "darkforest" | "dappledforest" | "windsweptforest" | "palegarden" => "foret",
        "flowerforest" => "fleurs",
        "cherrygrove" => "sakura",
        "meadow" => "prairie",
        "grove" | "snowyplains" | "icespikes" => "bosquet",
        "snowyslopes" => "pentes",
        "frozenpeaks" | "jaggedpeaks" | "stonypeaks" => "cimes",
        "desert" => "desert",
        "badlands" | "erodedbadlands" | "woodedbadlands" => "badlands",
        "jungle" => "jungle",
        "sparsejungle" => "lisiere",
        "bamboojungle" => "bambou",
        "swamp" | "mangroveswamp" => "marais",
        "taiga" | "snowytaiga" | "oldgrowthpinetaiga" | "oldgrowthsprucetaiga" => "taiga",
        "wastes" => "yomi_braise",
        "crimson" => "yomi_higan",
        "warped" => "yomi_aoi",
        "souls" => "yomi_ames",
        "basalt" => "yomi_basalte",
        r => r,
    }
}

/// Niveaux regles par le joueur, de 0 a 1.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Volumes {
    /// Voix des autres joueurs.
    pub voice: f32,
    pub master: f32,
    /// Les categories de bruitages, dans l'ordre de `CATS`.
    pub cats: [f32; 7],
    pub ambience: f32,
    pub music: f32,
    /// Les sous-titres ; la frequence de la musique (0 ordinaire, 1 frequente, 2 continue).
    pub subtitles: bool,
    pub music_freq: u8,
    /// G104 : l'audio directionnel (le rendu binaural, la HRTF de Minecraft).
    pub directional: bool,
}

impl Volumes {
    /// Le niveau d'une categorie (sans le volume general).
    pub fn of(&self, c: Cat) -> f32 {
        match c {
            Cat::Ambient => self.ambience,
            c => self.cats[c as usize],
        }
    }
}

/// Un sous-titre affiche : le texte, d'ou vient le son, quand il a sonne pour la derniere fois.
struct Sub {
    text: String,
    at: Option<Vec3>,
    t: Instant,
}

/// Bruitage decode, en mono.
struct Clip {
    rate: u32,
    data: Vec<f32>,
}

struct Loop {
    sink: Sink,
    /// Niveau entendu et niveau vise : le premier rejoint le second en douceur.
    cur: f32,
    target: f32,
}

/// Voix d'un joueur en cours de lecture : ce qui reste a jouer, et son placement.
#[derive(Default)]
struct VoiceState {
    queue: std::collections::VecDeque<f32>,
    /// Gains gauche et droite, regles a chaque image selon la position de celui qui parle.
    gain: (f32, f32),
    /// La lecture attend d'avoir un peu d'avance, pour absorber les irregularites du reseau.
    playing: bool,
    done: bool,
}

/// Source audio d'une voix : stereo, 16 kHz, silencieuse quand il n'y a rien a dire.
struct VoiceOut {
    state: Arc<Mutex<VoiceState>>,
    right: bool,
    cur: f32,
}

/// Avance prise avant de commencer a jouer une voix (60 ms), et retard maximal tolere (0,5 s).
const VOICE_LEAD: usize = shared::voice::FRAME * 3;
const VOICE_LATE: usize = shared::voice::RATE as usize / 2;

impl Iterator for VoiceOut {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let mut s = self.state.lock().ok()?;
        if s.done {
            return None;
        }
        let side = self.right;
        self.right = !self.right;
        if !side {
            // Nouvel instant : un echantillon de plus, pour l'oreille gauche puis la droite.
            if !s.playing && s.queue.len() >= VOICE_LEAD {
                s.playing = true;
            }
            // Tant que l'avance n'est pas prise, on garde tout ce qui arrive.
            let next = if s.playing { s.queue.pop_front() } else { None };
            self.cur = match next {
                Some(x) => x,
                None => {
                    s.playing = false;
                    0.0
                }
            };
            Some(self.cur * s.gain.0)
        } else {
            Some(self.cur * s.gain.1)
        }
    }
}

impl Source for VoiceOut {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        shared::voice::RATE
    }
    fn total_duration(&self) -> Option<std::time::Duration> {
        None
    }
}

struct Audio {
    /// G12 : les bruits en cours (nom, categorie, fin prevue, signal d'arret), pour `/arreter_son`.
    live: Vec<(String, Cat, Instant, Arc<std::sync::atomic::AtomicBool>)>,
    voices: HashMap<u32, Arc<Mutex<VoiceState>>>,
    /// La sortie doit vivre aussi longtemps que les sons.
    _stream: OutputStream,
    handle: OutputStreamHandle,
    clips: HashMap<String, Vec<Clip>>,
    /// Les fichiers de chaque bruitage, pas encore decodes : on les lit la premiere fois qu'il joue (il y en a des
    /// milliers ; tous decodes d'avance, ils prendraient plus d'un gigaoctet).
    files: HashMap<String, Vec<PathBuf>>,
    loops: HashMap<String, Loop>,
    tracks: HashMap<String, Vec<PathBuf>>,
    music: Option<Sink>,
    mood: Mood,
    /// Lieu du morceau en cours, niveau du fondu, silence restant avant le prochain morceau.
    playing: Mood,
    fade: f32,
    gap: f32,
    last_track: Option<PathBuf>,
    /// Le prochain morceau, tire au sort (sur le site, on attend qu'il arrive).
    queued: Option<PathBuf>,
    vol: Volumes,
    ear: Vec3,
    right: Vec3,
    seed: u32,
    recent: HashMap<String, Instant>,
    subs: Vec<Sub>,
    /// La contree ou l'on se trouve (son nom de fichier de musique).
    region: Option<String>,
    /// Le morceau qui joue, et quand il a commence.
    now: Option<(String, Instant)>,
}

thread_local! {
    static AUDIO: RefCell<Option<Audio>> = const { RefCell::new(None) };
}

/// Nom d'un fichier sans son extension ni son numero de variante : "pas_herbe_3.ogg" -> "pas_herbe".
pub fn group(file: &str) -> &str {
    let stem = file.rsplit_once('.').map_or(file, |x| x.0);
    match stem.rsplit_once('_') {
        Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => stem,
    }
}

fn audio_files(dir: &Path) -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("ogg" | "wav" | "mp3" | "flac")))
        .collect();
    v.sort();
    v
}

fn name_of(p: &Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

/// Decode un fichier entier en mono.
#[cfg(not(target_arch = "wasm32"))]
fn decode(path: &Path) -> Option<Clip> {
    let src = Decoder::new(BufReader::new(File::open(path).ok()?)).ok()?;
    let (ch, rate) = (src.channels().max(1) as usize, src.sample_rate());
    let all: Vec<f32> = src.convert_samples().collect();
    let data = all.chunks(ch).map(|c| c.iter().sum::<f32>() / ch as f32).collect();
    Some(Clip { rate, data })
}

/// Ajoute le bruitage d'un mod, lu dans son archive. Son nom est « mod:fichier », sans extension.
pub fn add_clip(name: &str, bytes: Vec<u8>) -> bool {
    let Ok(src) = Decoder::new(std::io::Cursor::new(bytes)) else { return false };
    let (ch, rate) = (src.channels().max(1) as usize, src.sample_rate());
    // Un bruitage, pas un morceau : une minute au plus.
    let all: Vec<f32> = src.convert_samples().take(rate as usize * ch * 60).collect();
    let data = all.chunks(ch).map(|c| c.iter().sum::<f32>() / ch as f32).collect();
    with(|a| a.clips.entry(name.to_string()).or_default().push(Clip { rate, data })).is_some()
}

/// G21 : la sortie du son choisie (son nom), sinon celle du systeme.
fn open_output(device: &str) -> Option<(OutputStream, OutputStreamHandle)> {
    #[cfg(not(target_arch = "wasm32"))]
    if !device.is_empty() {
        use rodio::cpal::traits::{DeviceTrait, HostTrait};
        let found = rodio::cpal::default_host().output_devices().ok().and_then(|mut all| all.find(|d| d.name().is_ok_and(|n| n == device)));
        if let Some(stream) = found.and_then(|d| OutputStream::try_from_device(&d).ok()) {
            return Some(stream);
        }
    }
    let _ = device;
    OutputStream::try_default().ok()
}

/// G21 : les sorties du son de la machine, par leur nom.
pub fn devices() -> Vec<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use rodio::cpal::traits::{DeviceTrait, HostTrait};
        rodio::cpal::default_host().output_devices().map(|all| all.filter_map(|d| d.name().ok()).collect()).unwrap_or_default()
    }
    #[cfg(target_arch = "wasm32")]
    {
        Vec::new()
    }
}

/// Retire les bruitages des mods (leur nom contient « : »).
pub fn drop_mod_clips() {
    with(|a| a.clips.retain(|name, _| !name.contains(':')));
}

/// Ouvre la sortie audio et charge le dossier `dir`. Renvoie un compte rendu, ou None si la machine est muette.
pub fn init(dir: &Path, vol: Volumes, device: &str) -> Option<String> {
    let (stream, handle) = open_output(device)?;
    let mut clips: HashMap<String, Vec<Clip>> = HashMap::new();
    let mut files: HashMap<String, Vec<PathBuf>> = HashMap::new();
    #[cfg(not(target_arch = "wasm32"))]
    for p in audio_files(&dir.join("sfx")) {
        files.entry(group(&name_of(&p)).to_string()).or_default().push(p);
    }
    for v in 0..4 {
        clips.entry("grotte_echo".to_string()).or_default().push(Clip { rate: 22_050, data: cave_samples(v) });
    }
    clips.entry("exploit".to_string()).or_default().push(Clip { rate: 22_050, data: exploit_samples(false) });
    clips.entry("epreuve".to_string()).or_default().push(Clip { rate: 22_050, data: exploit_samples(true) });
    let mut loops = HashMap::new();
    #[cfg(not(target_arch = "wasm32"))]
    for p in audio_files(&dir.join("ambiance")) {
        let Ok(file) = File::open(&p) else { continue };
        let (Ok(src), Ok(sink)) = (Decoder::new_looped(BufReader::new(file)), Sink::try_new(&handle)) else { continue };
        sink.set_volume(0.0);
        sink.append(src);
        sink.pause();
        loops.insert(group(&name_of(&p)).to_string(), Loop { sink, cur: 0.0, target: 0.0 });
    }
    let mut tracks: HashMap<String, Vec<PathBuf>> = HashMap::new();
    for p in audio_files(&dir.join("musique")) {
        tracks.entry(group(&name_of(&p)).to_string()).or_default().push(p);
    }
    let report = format!(
        "Son : {} bruitages, {} ambiances, {} musiques",
        clips.values().map(|v| v.len()).sum::<usize>() + files.values().map(|v| v.len()).sum::<usize>(),
        loops.len(),
        tracks.values().map(|v| v.len()).sum::<usize>()
    );
    let seed = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(7, |d| d.subsec_nanos()) | 1;
    AUDIO.with(|a| {
        *a.borrow_mut() = Some(Audio {
            live: Vec::new(),
            voices: HashMap::new(),
            _stream: stream,
            handle,
            clips,
            files,
            loops,
            tracks,
            music: None,
            mood: Mood::Silence,
            playing: Mood::Silence,
            fade: 0.0,
            gap: 0.0,
            last_track: None,
            queued: None,
            vol,
            ear: Vec3::ZERO,
            right: Vec3::X,
            seed,
            recent: HashMap::new(),
            subs: Vec::new(),
            region: None,
            now: None,
        });
    });
    Some(report)
}

fn with<R>(f: impl FnOnce(&mut Audio) -> R) -> Option<R> {
    AUDIO.with(|a| a.borrow_mut().as_mut().map(f))
}

/// G104 : le rendu binaural d'un son mono emis en `at` pour une tete en `ear` dont la droite est `right`
/// (l'« Audio directionnel » de Minecraft, la HRTF d'OpenAL) : l'oreille lointaine l'entend plus tard (l'ecart
/// interaural de Woodworth, une tete de 8,75 cm, au plus 0,66 ms), plus bas et plus sourd (l'ombre de la tete, un
/// filtre qui descend jusqu'a 1,2 kHz) ; venu de derriere, il s'assourdit aux deux oreilles (le pavillon, jusqu'a
/// 5 kHz). Rend les echantillons entrelaces (gauche, droite).
pub fn binaural(mono: &[f32], rate: u32, ear: Vec3, right: Vec3, at: Vec3) -> Vec<f32> {
    let to = at - ear;
    let d = to.length();
    if d < 0.5 {
        return mono.iter().flat_map(|x| [*x, *x]).collect();
    }
    let dir = to / d;
    let fwd = Vec3::Y.cross(right).normalize_or_zero();
    let lat = dir.dot(right).clamp(-1.0, 1.0);
    let front = dir.dot(fwd);
    let theta = lat.abs().asin();
    let delay = 0.0875 / 343.0 * (theta + theta.sin()) * rate as f32;
    // Un filtre a un pole ; ouvert a 20 kHz (ou au-dela de la moitie de l'echantillonnage), il laisse tout passer.
    let alpha = |fc: f32| if fc >= 20_000.0f32.min(rate as f32 / 2.0) { 1.0 } else { 1.0 - (-std::f32::consts::TAU * fc / rate as f32).exp() };
    let back = alpha(if front < 0.0 { 20_000.0 * (5_000.0f32 / 20_000.0).powf(-front) } else { 20_000.0 });
    let shadow = alpha(20_000.0 * (1_200.0f32 / 20_000.0).powf(lat.abs()));
    let (near_gain, far_gain) = (1.0 + 0.15 * lat.abs(), 1.0 - 0.35 * lat.abs());
    let len = mono.len() + delay.ceil() as usize + 1;
    let at_time = |t: f32| -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        let (k, f) = (t.floor() as usize, t.fract());
        mono.get(k).copied().unwrap_or(0.0) * (1.0 - f) + mono.get(k + 1).copied().unwrap_or(0.0) * f
    };
    let mut out = Vec::with_capacity(len * 2);
    let (mut near_b, mut far_b, mut far_s) = (0.0f32, 0.0f32, 0.0f32);
    for n in 0..len {
        near_b += back * (at_time(n as f32) - near_b);
        far_b += back * (at_time(n as f32 - delay) - far_b);
        far_s += shadow * (far_b - far_s);
        let (near, far) = (near_b * near_gain, far_s * far_gain);
        if lat >= 0.0 {
            out.extend([far, near]);
        } else {
            out.extend([near, far]);
        }
    }
    out
}

/// Gains (gauche, droite) d'un son emis en `at` pour une oreille en `ear` dont la droite est `right`.
pub fn spatial(ear: Vec3, right: Vec3, at: Vec3, range: f32) -> (f32, f32) {
    let to = at - ear;
    let d = to.length();
    let gain = (1.0 - d / range).clamp(0.0, 1.0);
    let pan = if d > 0.5 { (to / d).dot(right) } else { 0.0 };
    (gain * (1.0 - 0.65 * pan.max(0.0)), gain * (1.0 + 0.65 * pan.min(0.0)))
}

impl Audio {
    fn rand(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        (self.seed >> 8) as f32 / (1u32 << 24) as f32
    }

    fn emit(&mut self, name: &str, at: Option<Vec3>, volume: f32, pitch: f32, range: f32, cat: Cat, sub: Option<String>) {
        let (mut l, mut r) = at.map_or((1.0, 1.0), |p| spatial(self.ear, self.right, p, range));
        let k = volume * self.vol.master * self.vol.of(cat);
        l *= k;
        r *= k;
        if l.max(r) < 0.004 {
            return;
        }
        // Le meme bruit lance dix fois dans le meme instant (une explosion qui casse dix blocs) ne joue qu'une fois.
        let now = Instant::now();
        if self.recent.get(name).is_some_and(|t| now.duration_since(*t).as_millis() < 45) {
            return;
        }
        let (pick, jitter) = (self.rand(), self.rand());
        #[cfg(not(target_arch = "wasm32"))]
        if !self.clips.contains_key(name) {
            if let Some(paths) = self.files.remove(name) {
                self.clips.insert(name.to_string(), paths.iter().filter_map(|p| decode(p)).collect());
            }
        }
        let Some(list) = self.clips.get(name).filter(|l| !l.is_empty()) else { return };
        let clip = &list[((pick * list.len() as f32) as usize).min(list.len() - 1)];
        let speed = (pitch * (0.94 + 0.12 * jitter)).clamp(0.3, 3.0);
        let span = clip.data.len() as f32 / clip.rate.max(1) as f32 / speed;
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = stop.clone();
        // G104 : en audio directionnel, la tete fait le placement ; le niveau ne garde que la distance.
        let (channels, data, gains) = match at.filter(|_| self.vol.directional) {
            Some(p) => {
                let g = (1.0 - (p - self.ear).length() / range).clamp(0.0, 1.0) * k;
                (2, binaural(&clip.data, clip.rate, self.ear, self.right, p), vec![g.min(1.5), g.min(1.5)])
            }
            None => (1, clip.data.clone(), vec![l.min(1.5), r.min(1.5)]),
        };
        let src = SamplesBuffer::new(channels, clip.rate, data).speed(speed).stoppable().periodic_access(std::time::Duration::from_millis(25), move |s| {
            if flag.load(std::sync::atomic::Ordering::Relaxed) {
                s.stop();
            }
        });
        let _ = self.handle.play_raw(ChannelVolume::new(src, gains));
        self.live.retain(|v| v.2 > now);
        self.live.push((name.to_string(), cat, now + std::time::Duration::from_secs_f32(span + 0.1), stop));
        self.recent.insert(name.to_string(), now);
        if let Some(text) = sub.or_else(|| caption(name).map(str::to_string)) {
            self.subtitle(text, at);
        }
    }

    /// Note un sous-titre (le meme texte deja affiche reprend sa place et son temps).
    fn subtitle(&mut self, text: String, at: Option<Vec3>) {
        if !self.vol.subtitles {
            return;
        }
        let now = Instant::now();
        self.subs.retain(|s| now.duration_since(s.t).as_secs_f32() < SUB_TIME);
        match self.subs.iter_mut().find(|s| s.text == text) {
            Some(s) => (s.at, s.t) = (at, now),
            None => self.subs.push(Sub { text, at, t: now }),
        }
        if self.subs.len() > 12 {
            self.subs.remove(0);
        }
    }

    fn next_track(&mut self) -> Option<PathBuf> {
        let pick = self.rand();
        let coin = self.rand();
        // Les morceaux de la contree s'il y en a (musique/<contree>_<n>) ; sinon, deux fois sur trois, ceux que le jeu
        // compose pour elle (comme les musiques des biomes), et ceux du lieu le reste du temps. Sous l'eau, en creatif
        // et au generique, les morceaux composes pour eux.
        let region = self.region.as_ref().filter(|_| matches!(self.mood, Mood::Day | Mood::Yomi | Mood::Sky));
        let files = region.and_then(|r| self.tracks.get(region_music(r)).or_else(|| self.tracks.get(r)));
        let made = region.and_then(|r| crate::kyoku::for_region(r)).or_else(|| crate::kyoku::for_mood(self.mood.prefix()));
        let own = self.mood.prefixes().iter().find_map(|p| self.tracks.get(*p)).or_else(|| self.tracks.get(self.mood.fallback()));
        let gen;
        let list: &Vec<PathBuf> = match (files, made) {
            (Some(f), _) => f,
            (None, Some(s)) if coin < 0.67 || own.is_none() => {
                gen = crate::kyoku::paths(s);
                &gen
            }
            _ => own?,
        };
        let fresh: Vec<&PathBuf> = list.iter().filter(|p| list.len() == 1 || Some(*p) != self.last_track.as_ref()).collect();
        fresh.get(((pick * fresh.len() as f32) as usize).min(fresh.len().saturating_sub(1))).map(|p| (*p).clone())
    }

    fn update(&mut self, dt: f32) {
        // Ambiances : chaque boucle glisse vers son niveau, et se tait tout a fait a zero. La pluie est de la meteo.
        for (name, l) in self.loops.iter_mut() {
            let k = self.vol.master * self.vol.of(if name == "pluie" { Cat::Weather } else { Cat::Ambient });
            let step = dt / 1.2;
            l.cur = if l.cur < l.target { (l.cur + step).min(l.target) } else { (l.cur - step).max(l.target) };
            if l.cur * k > 0.001 {
                l.sink.set_volume(l.cur * k);
                if l.sink.is_paused() {
                    l.sink.play();
                }
            } else if !l.sink.is_paused() {
                l.sink.pause();
            }
        }
        // Musique : fondu de sortie quand le lieu change, puis le morceau du nouveau lieu.
        let level = self.vol.master * self.vol.music;
        if self.playing != self.mood {
            self.fade = (self.fade - dt / 1.5).max(0.0);
            if self.fade <= 0.0 || self.music.as_ref().is_none_or(|s| s.empty()) {
                if let Some(s) = self.music.take() {
                    s.stop();
                }
                self.playing = self.mood;
                self.gap = if self.mood == Mood::Day { 4.0 } else { 0.5 };
                self.last_track = None;
                self.queued = None;
            }
        } else if self.mood != Mood::Silence {
            self.fade = (self.fade + dt / 2.0).min(1.0);
            if self.music.as_ref().is_none_or(|s| s.empty()) {
                self.gap -= dt;
                let once_done = self.mood == Mood::Death && self.last_track.is_some();
                if self.gap <= 0.0 && !once_done && level > 0.001 {
                    if self.queued.is_none() {
                        self.queued = self.next_track();
                    }
                    // Un morceau compose par le jeu se joue aussitot ; un fichier, sur le site, doit d'abord arriver.
                    let made = self.queued.as_deref().and_then(crate::kyoku::parse);
                    #[cfg(target_arch = "wasm32")]
                    let ready = made.is_some() || self.queued.as_deref().is_none_or(web::track_ready);
                    #[cfg(not(target_arch = "wasm32"))]
                    let ready = true;
                    if !ready {
                        // Le morceau arrive du site : on reessaiera a la prochaine image.
                        return;
                    }
                    if let Some(path) = self.queued.take() {
                        if let Ok(sink) = Sink::try_new(&self.handle) {
                            sink.set_volume(0.0);
                            if let Some((style, n)) = made {
                                sink.append(crate::kyoku::Piece::new(style, n));
                            } else {
                                #[cfg(not(target_arch = "wasm32"))]
                                let src = File::open(&path).ok().and_then(|f| Decoder::new(BufReader::new(f)).ok());
                                #[cfg(target_arch = "wasm32")]
                                let src = web::take_track(&path).and_then(|b| Decoder::new(std::io::Cursor::new(b)).ok());
                                // Le morceau n'est pas arrive (connexion coupee) : on attend avant d'en redemander un.
                                #[cfg(target_arch = "wasm32")]
                                if src.is_none() {
                                    self.gap = 30.0;
                                    return;
                                }
                                if let Some(src) = src {
                                    sink.append(src);
                                }
                            }
                            self.music = Some(sink);
                            self.fade = 0.0;
                        }
                        self.now = Some((track_title(&path), Instant::now()));
                        self.last_track = Some(path);
                    }
                    // Entre deux morceaux, un long silence : la musique vient et repart, comme le vent. Plus court si
                    // le joueur la veut frequente, aucun s'il la veut continue.
                    let freq = [1.0, 0.5, 0.0][self.vol.music_freq.min(2) as usize];
                    self.gap = if self.mood.loops() { 0.0 } else { (40.0 + 80.0 * self.rand()) * freq };
                }
            }
        }
        if let Some(s) = &self.music {
            s.set_volume(self.fade * level * 0.6);
        }
        if self.recent.len() > 64 {
            self.recent.clear();
        }
    }
}

/// Combien de temps un sous-titre reste a l'ecran (il palit sur la fin).
pub const SUB_TIME: f32 = 3.0;

/// Le bruitage existe-t-il (un fichier du dossier audio, ou deja charge) ?
pub fn has(name: &str) -> bool {
    with(|a| a.clips.contains_key(name) || a.files.contains_key(name)).unwrap_or(false)
}

/// Bruitage sans position (interface, sons du joueur lui-meme).
pub fn play(name: &str, volume: f32) {
    // Le clic de l'interface : celui d'ElevenLabs s'il existe.
    let name = if name == "clic" { crate::sounds::mc("ui.button.click").unwrap_or(name) } else { name };
    with(|a| a.emit(name, None, volume, 1.0, RANGE, category(name), None));
}

/// Bruitage emis a un endroit du monde.
pub fn play_at(name: &str, at: Vec3, volume: f32) {
    with(|a| a.emit(name, Some(at), volume, 1.0, RANGE, category(name), None));
}

/// Comme `play_at`, avec la hauteur (1 = normale) et la portee choisies.
pub fn play_tuned(name: &str, at: Option<Vec3>, volume: f32, pitch: f32, range: f32) {
    with(|a| a.emit(name, at, volume, pitch, range, category(name), None));
}

/// Comme `play_tuned`, dans la categorie et avec le sous-titre donnes (le cri d'une creature).
pub fn play_as(name: &str, at: Vec3, volume: f32, pitch: f32, range: f32, cat: Cat, sub: String) {
    with(|a| a.emit(name, Some(at), volume, pitch, range, cat, Some(sub)));
}

/// Les sous-titres a afficher, du plus ancien au plus recent : le texte, le cote d'ou vient le son (-1 a gauche,
/// 1 a droite, 0 devant, derriere ou sans lieu) et son age en secondes.
pub fn subtitles() -> Vec<(String, i8, f32)> {
    with(|a| {
        let now = Instant::now();
        a.subs.retain(|s| now.duration_since(s.t).as_secs_f32() < SUB_TIME);
        if !a.vol.subtitles {
            a.subs.clear();
        }
        a.subs
            .iter()
            .map(|s| {
                let side = s.at.map_or(0, |p| {
                    let to = p - a.ear;
                    let d = if to.length() > 0.5 { to.normalize().dot(a.right) } else { 0.0 };
                    if d > 0.5 {
                        1
                    } else if d < -0.5 {
                        -1
                    } else {
                        0
                    }
                });
                (s.text.clone(), side, now.duration_since(s.t).as_secs_f32())
            })
            .collect()
    })
    .unwrap_or_default()
}

/// Note un sous-titre sans jouer de son (vitrines).
pub fn show_subtitle(text: &str, at: Option<Vec3>) {
    with(|a| a.subtitle(text.to_string(), at));
}

/// Le morceau qui joue (« titre — auteur ») et depuis combien de secondes.
pub fn now_playing() -> Option<(String, f32)> {
    with(|a| {
        let playing = a.music.as_ref().is_some_and(|s| !s.empty());
        a.now.as_ref().filter(|_| playing).map(|(t, at)| (t.clone(), at.elapsed().as_secs_f32()))
    })
    .flatten()
}

/// Place l'oreille : la position des yeux et la direction de la droite.
pub fn listener(ear: Vec3, right: Vec3) {
    with(|a| (a.ear, a.right) = (ear, right));
}

/// Regle le niveau vise d'une boucle d'ambiance, de 0 a 1.
pub fn ambience(name: &str, level: f32) {
    with(|a| {
        if let Some(l) = a.loops.get_mut(name) {
            l.target = level.clamp(0.0, 1.0);
        }
    });
}

/// G12 : arrete les bruits en cours, tous, d'une categorie ou d'un nom (`/arreter_son`).
pub fn stop(cat: Option<Cat>, name: Option<&str>) {
    with(|a| {
        for v in a.live.iter().filter(|v| cat.is_none_or(|c| c == v.1) && name.is_none_or(|n| n == v.0)) {
            v.3.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    });
}

/// Fait taire toutes les ambiances (retour au menu).
pub fn hush() {
    with(|a| a.loops.values_mut().for_each(|l| l.target = 0.0));
}

pub fn music(mood: Mood) {
    // Sans morceau a lui (sous l'eau, en creatif), le lieu garde la musique de la surface sans la couper.
    with(|a| {
        a.mood = if mood.prefixes().iter().any(|p| a.tracks.contains_key(*p)) || mood.fallback() == mood.prefix() || crate::kyoku::for_mood(mood.prefix()).is_some() { mood } else { Mood::Day }
    });
}

/// La contree ou l'on se trouve : ses morceaux passent avant ceux du lieu (comme les musiques des biomes).
pub fn music_region(region: Option<String>) {
    with(|a| a.region = region);
}

pub fn volumes(vol: Volumes) {
    with(|a| a.vol = vol);
}

/// A appeler a chaque image : fondus des ambiances et enchainement des musiques.
pub fn update(dt: f32) {
    #[cfg(target_arch = "wasm32")]
    with(web::unpack);
    with(|a| a.update(dt.min(0.25)));
}

/// Dans un navigateur, les sons ne sont pas dans un dossier : ils arrivent du site, en fond, une fois la
/// sortie audio ouverte (au premier geste du joueur, le navigateur l'exige).
#[cfg(target_arch = "wasm32")]
pub use web::start as web_start;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::*;
    use crate::plat::Req;

    thread_local! {
        /// Fichiers arrives et pas encore decodes : (dossier, nom, contenu).
        static INBOX: RefCell<Vec<(&'static str, String, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
        /// Le prochain morceau de musique : son nom, et son contenu une fois arrive.
        static TRACK: RefCell<Option<(PathBuf, Option<Vec<u8>>)>> = const { RefCell::new(None) };
        static STARTED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Une archive toute simple : pour chaque fichier, la longueur de son nom (2 octets), son nom, sa
    /// longueur (4 octets), son contenu.
    fn unpak(data: &[u8]) -> Vec<(String, Vec<u8>)> {
        let (mut out, mut at) = (Vec::new(), 0usize);
        while at + 2 <= data.len() {
            let n = u16::from_le_bytes([data[at], data[at + 1]]) as usize;
            at += 2;
            let Some(name) = data.get(at..at + n).and_then(|b| std::str::from_utf8(b).ok()) else { break };
            at += n;
            let Some(len) = data.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize) else { break };
            at += 4;
            let Some(body) = data.get(at..at + len) else { break };
            at += len;
            out.push((name.to_string(), body.to_vec()));
        }
        out
    }

    pub fn start(vol: Volumes) {
        if STARTED.with(|s| s.replace(true)) {
            return;
        }
        if init(Path::new(DIR), vol, "").is_none() {
            return;
        }
        crate::plat::spawn(async {
            if let Ok(r) = Req::get("audio/musique.txt").call().await {
                let names = String::from_utf8_lossy(&r.body).lines().map(|l| ("musique", l.trim().to_string(), Vec::new())).filter(|l| !l.1.is_empty()).collect::<Vec<_>>();
                INBOX.with(|i| i.borrow_mut().extend(names));
            }
            for (dir, file) in [("sfx", "audio/sfx.pak"), ("ambiance", "audio/ambiance.pak")] {
                if let Ok(r) = Req::get(file).timeout(120).call().await {
                    let files = unpak(&r.body).into_iter().map(|(n, b)| (dir, n, b)).collect::<Vec<_>>();
                    INBOX.with(|i| i.borrow_mut().extend(files));
                }
            }
        });
    }

    /// A chaque image, quelques fichiers arrives sont decodes : tout d'un coup figerait le jeu.
    pub fn unpack(a: &mut Audio) {
        for _ in 0..3 {
            let Some((dir, name, bytes)) = INBOX.with(|i| i.borrow_mut().pop()) else { return };
            let key = group(&name).to_string();
            match dir {
                "musique" => a.tracks.entry(key).or_default().push(PathBuf::from(name)),
                "sfx" => {
                    if let Ok(src) = Decoder::new(std::io::Cursor::new(bytes)) {
                        let (ch, rate) = (src.channels().max(1) as usize, src.sample_rate());
                        let all: Vec<f32> = src.convert_samples().collect();
                        let data = all.chunks(ch).map(|c| c.iter().sum::<f32>() / ch as f32).collect();
                        a.clips.entry(key).or_default().push(Clip { rate, data });
                    }
                }
                _ => {
                    let (Ok(src), Ok(sink)) = (Decoder::new_looped(std::io::Cursor::new(bytes)), Sink::try_new(&a.handle)) else { continue };
                    sink.set_volume(0.0);
                    sink.append(src);
                    sink.pause();
                    a.loops.insert(key, Loop { sink, cur: 0.0, target: 0.0 });
                }
            }
        }
    }

    /// Le morceau a jouer est-il arrive ? Sinon on le demande au site, une fois.
    pub fn track_ready(path: &Path) -> bool {
        match TRACK.with(|t| t.borrow().as_ref().map(|(_, b)| b.is_some())) {
            Some(ready) => ready,
            None => {
                let path = path.to_path_buf();
                TRACK.with(|t| *t.borrow_mut() = Some((path.clone(), None)));
                crate::plat::spawn(async move {
                    let got = Req::get(&format!("audio/musique/{}", path.display())).timeout(120).call().await.map(|r| r.body).unwrap_or_default();
                    TRACK.with(|t| *t.borrow_mut() = Some((path, Some(got))));
                });
                false
            }
        }
    }

    /// Le morceau telecharge. Il a ete tire au sort a la demande : c'est lui que l'on joue.
    pub fn take_track(_wanted: &Path) -> Option<Vec<u8>> {
        TRACK.with(|t| t.borrow_mut().take()).and_then(|(_, b)| b).filter(|b| !b.is_empty())
    }
}

/// Ajoute de la voix a jouer pour le joueur `id` (mono, 16 kHz).
pub fn voice_feed(id: u32, samples: &[f32]) {
    with(|a| {
        let state = a.voices.entry(id).or_insert_with(|| {
            let state = Arc::new(Mutex::new(VoiceState::default()));
            let _ = a.handle.play_raw(VoiceOut { state: state.clone(), right: false, cur: 0.0 });
            state
        });
        if let Ok(mut s) = state.lock() {
            s.queue.extend(samples.iter().copied());
            // Trop de retard accumule : on saute a l'instant present plutot que de trainer.
            while s.queue.len() > VOICE_LATE {
                s.queue.pop_front();
            }
        }
    });
}

/// Place la voix du joueur `id` : a un endroit du monde, ou droit dans les oreilles (None).
pub fn voice_place(id: u32, at: Option<Vec3>) {
    with(|a| {
        let (l, r) = at.map_or((1.0, 1.0), |p| spatial(a.ear, a.right, p, shared::voice::RANGE as f32));
        let k = a.vol.master * a.vol.voice;
        if let Some(Ok(mut s)) = a.voices.get(&id).map(|s| s.lock()) {
            s.gain = (l * k, r * k);
        }
    });
}

/// Oublie la voix d'un joueur parti.
pub fn voice_drop(id: u32) {
    with(|a| {
        if let Some(Ok(mut s)) = a.voices.remove(&id).as_ref().map(|s| s.lock()) {
            s.done = true;
        }
    });
}

/// Coup de tambour taiko. `pitch` : de 0 a 24 demi-tons au-dessus de la note grave.
pub fn drum(pitch: u8, at: Vec3) {
    with(|a| {
        let (l, r) = spatial(a.ear, a.right, at, 32.0);
        let k = a.vol.master * a.vol.of(Cat::Records);
        if (l.max(r)) * k > 0.01 {
            let src = SamplesBuffer::new(1, RATE, drum_samples(pitch, 1.0));
            let _ = a.handle.play_raw(ChannelVolume::new(src, vec![l * k, r * k]));
            a.subtitle("Taiko".to_string(), Some(at));
        }
    });
}

/// Une note d'un tambour taiko pose sur un autre bloc : l'instrument (voir `shared::proto::sound::NOTE`) et sa
/// hauteur, de 0 a 24 demi-tons.
pub fn note(instrument: u8, pitch: u8, at: Vec3) {
    with(|a| {
        let (l, r) = spatial(a.ear, a.right, at, 48.0);
        let k = a.vol.master * a.vol.of(Cat::Records);
        if (l.max(r)) * k > 0.01 {
            let src = SamplesBuffer::new(1, RATE, note_samples(instrument, pitch));
            let _ = a.handle.play_raw(ChannelVolume::new(src, vec![l * k, r * k]));
            a.subtitle("Note de taiko".to_string(), Some(at));
        }
    });
}

/// Une note d'une rekōdo jouee par un chikuonki (voir `chikuonki`) : l'instrument, la hauteur, sa force (0 a 1),
/// entendue a `range` blocs. Les timbres deja fabriques se gardent.
pub fn song_note(instrument: u8, pitch: u8, at: Vec3, volume: f32, range: f32) {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static MADE: OnceLock<Mutex<HashMap<(u8, u8), Vec<f32>>>> = OnceLock::new();
    with(|a| {
        let (l, r) = spatial(a.ear, a.right, at, range);
        let k = a.vol.master * a.vol.of(Cat::Records) * volume;
        if (l.max(r)) * k > 0.01 {
            let samples = {
                let mut made = MADE.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|e| e.into_inner());
                made.entry((instrument, pitch)).or_insert_with(|| note_samples(instrument, pitch)).clone()
            };
            let src = SamplesBuffer::new(1, RATE, samples);
            let _ = a.handle.play_raw(ChannelVolume::new(src, vec![l * k, r * k]));
            a.subtitle("Rekōdo qui joue".to_string(), Some(at));
        }
    });
}

/// Les seize timbres du tambour taiko, fabriques par le programme (les instruments du bloc musical de
/// Minecraft, a la japonaise) : 0 koto, 1 taiko, 2 kakko (caisse claire), 3 hyoshigi (claquoirs), 4 shamisen
/// grave, 5 shakuhachi (flute de bambou), 6 kane (cloche), 7 shamisen, 8 furin (clochette de vent), 9 mokkin
/// (xylophone de bois), 10 tekkin (de fer), 11 petite cloche, 12 horagai (conque), 13 puce (signal carre),
/// 14 biwa, 15 tintement de ki, 16 a 19 rappa (la trompette d'akagane, plus voilee a chaque patine).
pub fn note_samples(instrument: u8, pitch: u8) -> Vec<f32> {
    use std::f32::consts::TAU;
    if instrument == 1 {
        return drum_samples(pitch, 1.0);
    }
    // Comme Minecraft : la hauteur va de fa diese a fa diese deux octaves plus haut ; chaque instrument a
    // son octave (grave pour le shamisen grave et la conque, aigue pour les cloches).
    let octave = match instrument {
        4 | 12 => -2.0,
        7 | 14 => -1.0,
        5 => 1.0,
        6 | 8 | 9 | 10 => 2.0,
        _ => 0.0,
    };
    let f = 185.0 * 2f32.powf((pitch.min(24) as f32 - 12.0) / 12.0 + octave);
    let len = match instrument {
        2 | 3 => 0.25,
        6 | 8 | 10 => 1.6,
        5 | 12 => 0.9,
        16..=19 => 1.2,
        _ => 1.0,
    };
    let n = (RATE as f32 * len) as usize;
    let mut seed = 0x9E37_79B9u32 ^ (instrument as u32 * 7919 + pitch as u32);
    let mut noise = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 9) as f32 / (1u32 << 22) as f32 - 1.0
    };
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let s = |k: f32| (t * f * k * TAU).sin();
            let v = match instrument {
                // Cordes pincees : des harmoniques qui s'eteignent d'autant plus vite qu'elles sont hautes.
                0 | 4 | 7 | 14 => {
                    let buzz = if instrument == 7 || instrument == 14 { 0.25 } else { 0.1 };
                    (s(1.0) * (-t * 3.0).exp() + 0.5 * s(2.0) * (-t * 5.0).exp() + 0.3 * s(3.0) * (-t * 8.0).exp() + buzz * s(5.0) * (-t * 14.0).exp()) * 0.55
                }
                // Caisse claire, claquoirs : du bruit bref, plus sec et plus aigu pour les claquoirs.
                2 => (noise() * 0.8 + 0.4 * s(1.0)) * (-t * 22.0).exp() * 0.7,
                3 => noise() * (-t * 60.0).exp() * 0.8,
                // Flute de bambou : souffle et son qui montent doucement.
                5 => ((s(1.0) + 0.2 * s(2.0)) * 0.6 + noise() * 0.06) * (1.0 - (-t * 18.0).exp()) * (-t * 3.2).exp(),
                // Cloches : des partiels qui ne sont pas des multiples exacts, longs a s'eteindre.
                6 | 8 | 11 => {
                    let k = if instrument == 11 { 6.0 } else { 1.6 };
                    (s(1.0) + 0.6 * s(2.76) + 0.4 * s(5.4) + 0.25 * s(8.93)) * (-t * k).exp() * 0.35
                }
                // Xylophones : bois sec ou fer qui sonne plus longtemps.
                9 => (s(1.0) + 0.3 * s(3.9)) * (-t * 9.0).exp() * 0.6,
                10 => (s(1.0) + 0.4 * s(2.0) + 0.2 * s(3.0)) * (-t * 3.0).exp() * 0.5,
                // Conque : un bourdon grave et rauque.
                12 => ((t * f).fract() * 2.0 - 1.0) * (1.0 - (-t * 12.0).exp()) * (-t * 2.5).exp() * 0.45,
                // Signal carre de console.
                13 => (if s(1.0) >= 0.0 { 0.3 } else { -0.3 }) * (-t * 4.0).exp(),
                // Rappa : un cuivre qui s'enfle puis tient, riche en harmoniques ; chaque patine en eteint les plus
                // hautes et le rend plus sourd.
                16..=19 => {
                    let dull = (instrument - 16) as f32;
                    let swell = 1.0 - (-t * 25.0).exp();
                    let body: f32 = (1..=6).map(|h| s(h as f32) * (0.85f32 - 0.12 * dull).max(0.2).powi(h - 1) / h as f32).sum();
                    (body * swell * (-t * (2.6 + dull * 0.8)).exp() + noise() * 0.03 * dull * (-t * 6.0).exp()) * 0.55
                }
                // Tintement de ki : une sinusoide claire, vite eteinte.
                _ => (s(1.0) + 0.2 * s(4.0)) * (-t * 5.0).exp() * 0.6,
            };
            v.clamp(-1.0, 1.0)
        })
        .collect()
}

/// Peau frappee : une note grave dont la hauteur retombe vite, plus le claquement de la baguette.
pub fn drum_samples(pitch: u8, volume: f32) -> Vec<f32> {
    let base = 62.0 * 2f32.powf(pitch.min(24) as f32 / 12.0);
    let n = (RATE as f32 * 0.7) as usize;
    let mut phase = 0.0f32;
    let mut seed = 0x2545_F491u32;
    (0..n)
        .map(|i| {
            let t = i as f32 / RATE as f32;
            let freq = base * (1.0 + 1.4 * (-t * 28.0).exp());
            phase += freq / RATE as f32;
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 9) as f32 / (1u32 << 22) as f32 - 1.0;
            let tone = (phase * std::f32::consts::TAU).sin() + 0.35 * (phase * 2.0 * std::f32::consts::TAU).sin();
            (tone * (-t * 6.5).exp() * 0.7 + noise * (-t * 70.0).exp() * 0.5) * volume.min(1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G104 : le son venu de droite arrive d'abord et plus fort a droite, l'oreille gauche l'entend 0,66 ms plus
    /// tard ; de face, les deux oreilles pareil ; de derriere, plus sourd.
    #[test]
    fn directional_audio_like_hrtf() {
        let rate = 44_100;
        let mut click = vec![0.0f32; 400];
        click[10] = 1.0;
        let (ear, right) = (Vec3::ZERO, Vec3::X);
        let peak = |s: &[f32], ch: usize| s.chunks(2).enumerate().fold((0, 0.0f32), |m, (n, f)| if f[ch].abs() > m.1 { (n, f[ch].abs()) } else { m });
        let side = binaural(&click, rate, ear, right, Vec3::new(5.0, 0.0, 0.0));
        let ((nl, al), (nr, ar)) = (peak(&side, 0), peak(&side, 1));
        assert!(nr < nl && ar > al, "droite {nr} {ar}, gauche {nl} {al}");
        assert!((26..=33).contains(&(nl - nr)), "ecart {}", nl - nr);
        let ahead = binaural(&click, rate, ear, right, Vec3::new(0.0, 0.0, -5.0));
        assert!(ahead.chunks(2).all(|f| (f[0] - f[1]).abs() < 1e-6));
        let tone: Vec<f32> = (0..4410).map(|n| (n as f32 * std::f32::consts::TAU * 8_000.0 / rate as f32).sin()).collect();
        let energy = |s: &[f32]| s.iter().skip(400).map(|x| x * x).sum::<f32>();
        let front = binaural(&tone, rate, ear, right, Vec3::new(0.0, 0.0, -5.0));
        let behind = binaural(&tone, rate, ear, right, Vec3::new(0.0, 0.0, 5.0));
        assert!(energy(&behind) < energy(&front) * 0.8);
        // Tout pres, rien ne change.
        assert_eq!(binaural(&click, rate, ear, right, Vec3::new(0.1, 0.0, 0.0)).len(), click.len() * 2);
    }

    #[test]
    fn every_note_instrument_sounds_and_fades() {
        for inst in 0..20u8 {
            let s = note_samples(inst, 12);
            let peak = |r: std::ops::Range<usize>| s[r].iter().fold(0.0f32, |a, x| a.max(x.abs()));
            assert!(peak(0..6000.min(s.len())) > 0.1, "l'instrument {inst} s'entend");
            assert!(peak(s.len() - 1000..s.len()) < 0.1, "l'instrument {inst} s'eteint");
        }
    }

    #[test]
    fn drum_is_audible_and_fades() {
        let s = drum_samples(12, 1.0);
        let peak = |r: std::ops::Range<usize>| s[r].iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(peak(0..4000) > 0.4, "l'attaque s'entend");
        assert!(peak(s.len() - 2000..s.len()) < 0.05, "le son s'eteint");
        assert!(s.iter().all(|x| x.abs() <= 1.3));
    }

    #[test]
    fn voices_wait_for_a_little_lead_then_play_in_stereo() {
        let state = Arc::new(Mutex::new(VoiceState { gain: (1.0, 0.25), ..Default::default() }));
        let mut out = VoiceOut { state: state.clone(), right: false, cur: 0.0 };
        // Pas assez d'avance : silence, et rien n'est consomme.
        state.lock().unwrap().queue.extend(vec![0.5; VOICE_LEAD - 1]);
        assert!((0..40).all(|_| out.next() == Some(0.0)));
        assert_eq!(state.lock().unwrap().queue.len(), VOICE_LEAD - 1);
        // L'avance est la : chaque echantillon sort a gauche puis a droite, avec le gain de chaque oreille.
        state.lock().unwrap().queue.push_back(0.5);
        assert_eq!((out.next(), out.next()), (Some(0.5), Some(0.125)));
        // La file se vide : retour au silence, sans s'arreter.
        for _ in 0..VOICE_LEAD * 2 {
            out.next();
        }
        assert_eq!(out.next(), Some(0.0));
        assert!(!state.lock().unwrap().playing);
        // Le joueur est parti : la source s'eteint.
        state.lock().unwrap().done = true;
        assert_eq!(out.next(), None);
        assert_eq!((out.channels(), out.sample_rate()), (2, shared::voice::RATE));
    }

    #[test]
    fn variants_share_a_name() {
        assert_eq!(group("pas_herbe_3.ogg"), "pas_herbe");
        assert_eq!(group("jour.wav"), "jour");
        assert_eq!(group("sous_eau.ogg"), "sous_eau");
        assert_eq!(group("boss_1.mp3"), "boss");
    }

    #[test]
    fn sounds_fade_with_distance_and_pan() {
        let (ear, right) = (Vec3::ZERO, Vec3::X);
        let (l, r) = spatial(ear, right, Vec3::new(0.0, 0.0, -2.0), RANGE);
        assert!((l - r).abs() < 1e-5 && l > 0.8, "devant : centre et fort");
        let (l, r) = spatial(ear, right, Vec3::new(6.0, 0.0, 0.0), RANGE);
        assert!(r > l * 2.0, "a droite : surtout dans l'oreille droite ({l}, {r})");
        // En ligne droite sur 16 blocs, comme dans Minecraft : la moitie a 8 blocs.
        let far = spatial(ear, right, Vec3::new(0.0, 0.0, 12.0), RANGE).0;
        let half = spatial(ear, right, Vec3::new(0.0, 0.0, 8.0), RANGE).0;
        assert!((half - 0.5).abs() < 1e-5 && far < half && far > 0.0);
        assert_eq!(spatial(ear, right, Vec3::new(0.0, 0.0, 17.0), RANGE), (0.0, 0.0));
        assert_eq!(spatial(ear, right, Vec3::new(0.0, 0.0, 30.0), RANGE), (0.0, 0.0), "hors de portee : silence");
    }

    /// F3 : chaque bruitage a sa categorie, les sons du monde ont un sous-titre, les bruits des grottes s'entendent.
    #[test]
    fn categories_captions_and_cave_sounds() {
        assert_eq!((category("tonnerre"), category("oni"), category("cerf"), category("clic")), (Cat::Weather, Cat::Hostile, Cat::Neutral, Cat::Ui));
        assert_eq!((category("pas_herbe"), category("casse_pierre"), category("mod:truc")), (Cat::Players, Cat::Blocks, Cat::Blocks));
        for name in crate::sounds::SFX {
            assert!(caption(name).is_some() || category(name) == Cat::Ui || matches!(category(name), Cat::Hostile | Cat::Neutral), "sans sous-titre : {name}");
        }
        let v = Volumes { voice: 1.0, master: 1.0, cats: [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7], ambience: 0.8, music: 1.0, subtitles: true, music_freq: 0, directional: false };
        assert_eq!((v.of(Cat::Records), v.of(Cat::Ui), v.of(Cat::Ambient)), (0.1, 0.7, 0.8));
        let c = cave_samples(1);
        let peak = c.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.05 && peak <= 1.0 && c[c.len() - 1].abs() < peak * 0.2, "pic {peak}");
        assert_eq!(track_title(Path::new("musique/jour_5.ogg")), "Hot Spring Town — Kistol");
    }

    /// Tous les sons que le jeu demande existent dans le dossier audio, et se decodent.
    #[test]
    fn every_sound_the_game_uses_exists() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(DIR);
        let have = |sub: &str| -> std::collections::HashSet<String> { audio_files(&dir.join(sub)).iter().map(|p| group(&name_of(p)).to_string()).collect() };
        let (sfx, amb, mus) = (have("sfx"), have("ambiance"), have("musique"));
        for name in crate::sounds::SFX {
            assert!(sfx.contains(*name), "bruitage manquant : {name}");
        }
        for name in crate::sounds::AMBIENCES {
            assert!(amb.contains(*name), "ambiance manquante : {name}");
        }
        for mood in [Mood::Menu, Mood::Day, Mood::Sky, Mood::Yomi, Mood::Boss, Mood::Death] {
            assert!(mood.prefixes().iter().any(|p| mus.contains(*p)), "musique manquante : {}", mood.prefix());
        }
        for p in audio_files(&dir.join("sfx")) {
            let c = decode(&p).unwrap_or_else(|| panic!("{} illisible", p.display()));
            assert!(!c.data.is_empty() && c.data.len() < c.rate as usize * 12, "{} : duree anormale", p.display());
        }
    }
}

/// Outil : les sons de l'experience Roblox. Roblox limite le nombre de sons que l'on peut lui envoyer :
/// les bruitages du jeu sont mis bout a bout dans un seul fichier (dist/roblox/sons/bruitages.wav, mono,
/// 22 050 Hz), dont l'experience joue chaque fois le bon morceau ; les ambiances et les musiques sont
/// copiees telles quelles. roblox/src/commun/Sons.luau dit ou est chaque bruitage, et la matiere de
/// chaque bloc (pas, casse). A relancer quand un son change :
/// cargo test -p client --lib ecrire_les_sons_roblox -- --ignored
#[cfg(all(test, not(target_arch = "wasm32")))]
mod sons_roblox {
    use super::*;

    /// Un fichier WAV mono, 16 bits.
    fn wav_of(samples: &[i16], rate: u32) -> Vec<u8> {
        let mut wav = Vec::with_capacity(44 + samples.len() * 2);
        let data_len = (samples.len() * 2) as u32;
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data_len).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * 2).to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data_len.to_le_bytes());
        for s in samples {
            wav.extend_from_slice(&s.to_le_bytes());
        }
        wav
    }

    #[test]
    #[ignore]
    fn ecrire_les_sons_roblox() {
        const RATE: u32 = 22_050;
        let root = Path::new("../audio");
        let out = Path::new("../dist/roblox/sons");
        let _ = std::fs::remove_dir_all(out);
        std::fs::create_dir_all(out).unwrap();
        let mut samples: Vec<i16> = Vec::new();
        let mut groups: std::collections::BTreeMap<String, Vec<(f64, f64)>> = Default::default();
        for path in audio_files(&root.join("sfx")) {
            let Some(clip) = decode(&path) else { continue };
            let start = samples.len() as f64 / RATE as f64;
            // Reechantillonnage lineaire vers 22 050 Hz.
            let n = (clip.data.len() as f64 * RATE as f64 / clip.rate as f64) as usize;
            for i in 0..n {
                let x = i as f64 * clip.rate as f64 / RATE as f64;
                let (a, k) = (x.floor() as usize, x.fract() as f32);
                let s0 = clip.data.get(a).copied().unwrap_or(0.0);
                let s1 = clip.data.get(a + 1).copied().unwrap_or(s0);
                samples.push(((s0 + (s1 - s0) * k).clamp(-1.0, 1.0) * 32767.0) as i16);
            }
            let len = n as f64 / RATE as f64;
            groups.entry(group(&name_of(&path)).to_string()).or_default().push((start, len));
            // Un dixieme de seconde de silence entre deux bruitages.
            samples.extend(std::iter::repeat(0).take(RATE as usize / 10));
        }
        // Le tambour taiko, que le jeu fabrique au lieu de le lire : un coup a chacune de ses 25 hauteurs.
        for pitch in 0..=24u8 {
            let clip = super::drum_samples(pitch, 1.0);
            let start = samples.len() as f64 / RATE as f64;
            let n = (clip.len() as f64 * RATE as f64 / super::RATE as f64) as usize;
            for i in 0..n {
                let x = i as f64 * super::RATE as f64 / RATE as f64;
                let (a, k) = (x.floor() as usize, x.fract() as f32);
                let s0 = clip.get(a).copied().unwrap_or(0.0);
                let s1 = clip.get(a + 1).copied().unwrap_or(s0);
                samples.push(((s0 + (s1 - s0) * k).clamp(-1.0, 1.0) * 32767.0) as i16);
            }
            groups.entry(format!("taiko_{pitch}")).or_default().push((start, n as f64 / RATE as f64));
            samples.extend(std::iter::repeat(0).take(RATE as usize / 10));
        }
        std::fs::write(out.join("bruitages.wav"), wav_of(&samples, RATE)).unwrap();
        let mut lua = String::from("-- Fichier ecrit par un outil (client : test `ecrire_les_sons_roblox`). Ne pas modifier a la main.\n-- Les sons du jeu. Chaque bruitage est un morceau de bruitages.wav : { debut, duree } en secondes, une\n-- entree par variante (le jeu en tire une au hasard).\nlocal Sons = {}\n\nSons.bruitages = {\n");
        for (name, parts) in &groups {
            let v: Vec<String> = parts.iter().map(|(a, l)| format!("{{ {:.3}, {:.3} }}", a, l)).collect();
            lua += &format!("\t{name} = {{ {} }},\n", v.join(", "));
        }
        lua += "}\n";
        for (dir, key) in [("ambiance", "ambiances"), ("musique", "musiques")] {
            lua += &format!("\n-- Les {key}, chacune dans son fichier (sons/<nom>.<ext>).\nSons.{key} = {{\n");
            for path in audio_files(&root.join(dir)) {
                let mut file = name_of(&path);
                let stem = file.rsplit_once('.').map_or(file.as_str(), |x| x.0).to_string();
                // Roblox refuse les fichiers de plus de 20 Mo : ceux-la passent en mono, a 22 050 Hz.
                if std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0) > 19_000_000 {
                    let clip = decode(&path).unwrap();
                    let n = (clip.data.len() as f64 * RATE as f64 / clip.rate as f64) as usize;
                    let pcm: Vec<i16> = (0..n).map(|i| (clip.data.get((i as f64 * clip.rate as f64 / RATE as f64) as usize).copied().unwrap_or(0.0).clamp(-1.0, 1.0) * 32767.0) as i16).collect();
                    file = format!("{stem}.wav");
                    std::fs::write(out.join(&file), wav_of(&pcm, RATE)).unwrap();
                } else {
                    std::fs::copy(&path, out.join(&file)).unwrap();
                }
                lua += &format!("\t{stem} = \"{file}\",\n");
            }
            lua += "}\n";
        }
        // La matiere de chaque bloc : le son des pas, et celui de la casse.
        lua += "\n-- Pour chaque bloc : { pas, casse } (client/src/sounds.rs, material).\nSons.matieres = {\n";
        for b in shared::blocks::base_ids() {
            let (pas, casse) = crate::sounds::material(b);
            lua += &format!("\t[{b}] = {{ \"{pas}\", \"{casse}\" }},\n");
        }
        // Les blocs qui ne font aucun bruit en apparaissant ou en disparaissant (sounds::block_changed).
        use shared::blocks::{AIR, LAVA, PISTON_HEAD, TRIPWIRE, WATER, WIRE};
        lua += &format!("}}\n\n-- Blocs muets quand ils apparaissent ou disparaissent.\nSons.calmes = {{ [{AIR}] = true, [{WATER}] = true, [{LAVA}] = true, [{PISTON_HEAD}] = true, [{WIRE}] = true, [{TRIPWIRE}] = true }}\n\nreturn Sons\n");
        std::fs::write("../roblox/src/commun/Sons.luau", lua).unwrap();
        println!("{} bruitages, {:.0} secondes", groups.len(), samples.len() as f64 / RATE as f64);
    }
}
